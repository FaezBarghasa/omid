# Backend & Data Schema Document
**Project:** Omid (Object-MIDI Protocol Core Library & Driver Standard)  
**Document:** Low-Level Binary Specification, Data Structures, & Wire Schemas  
**Version:** 2.0.0 (Global Unified Audio, Control, & Driver Standard)  

---

## 1. Physical Memory Layout (`OmidPacket`)

Every `OmidPacket` is strictly an 8-byte (64-bit) fixed-size binary structure formatted as `repr(C, packed)` for direct hardware DMA transfers and SIMD vectorization.

### 1.1 Memory Map & Byte Boundaries

```
 0                   1                   2                   3
 0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|          Object ID            |  Event Type   |     Flags     |
|          (16-bit)             |   (8-bit)     |    (8-bit)    |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|                            Payload                            |
|                            (32-bit)                           |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
```

| Byte Offset | Field Name | Data Type | Description |
| :--- | :--- | :--- | :--- |
| `0..=1` | `object_id` | `u16` (little-endian) | Unique target control/sensor ID (`0x0000..0xFFFF`). |
| `2` | `event_type` | `u8` (enum) | Event classification opcode. |
| `3` | `flags` | `u8` (bitfield) | State modifiers and sub-sample timing. |
| `4..=7` | `payload` | `[u8; 4]` / `u32` / `f32` | 32-bit dynamic payload value space. |

---

## 2. Enumerations & Field Schemas

### 2.1 Event Types (`EventType` - `u8`)

| Value (`Hex`) | Enum Name | Description / Payload Interpretation |
| :--- | :--- | :--- |
| `0x00` | `None` | Null / Heartbeat padding packet. |
| `0x01` | `AbsoluteChange` | Continuous position update (`f32` or 12/16-bit raw ADC). |
| `0x02` | `RelativeChange` | Increments/decrements from rotary encoders (signed `i32`). |
| `0x03` | `KeyPress` | Note/button pressed (`f32` normalized velocity / `u16` ADC velocity). |
| `0x04` | `KeyRelease` | Note/button released (`f32` release velocity). |
| `0x05` | `HapticFeedback` | Command requesting haptic actuation force profile. |
| `0x06` | `StreamAudioSync` | Clock sync & frame count payload for UACT streams. |
| `0x07` | `SystemConfig` | Parameter config & handshake setup packets. |

### 2.2 Flags Bitfield Structure (`OmidFlags` - `u8`)

```
 Bit 7       Bit 6       Bit 5       Bits 4..0
+-----------+-----------+-----------+-----------------------+
| TOUCHED   | RAW_DATA  | DIRECTION | SUBSAMPLE_OFFSET      |
| (1 bit)   | (1 bit)   | (1 bit)   | (5 bits, 0..31 ticks) |
+-----------+-----------+-----------+-----------------------+
```

- **`TOUCHED` (Bit 7):** `1` if capacitive touch sensor is engaged; `0` if released.
- **`RAW_DATA` (Bit 6):** `1` if payload contains un-normalized hardware integer ADC (`u16`); `0` if payload is a standard 32-bit float (`f32`).
- **`DIRECTION` (Bit 5):** `0` for forward/positive movement; `1` for reverse/negative movement.
- **`SUBSAMPLE_OFFSET` (Bits 4..0):** 5-bit sub-sample timing tick (`0..31`), referencing sub-buffer alignment within audio frame blocks.

### 2.3 Force Profile Enum (`ForceProfile` - `u8`)

Used in `HapticFeedback` events to select the electromagnetic force response:
- `0x00`: `Off`
- `0x01`: `SpringTension`
- `0x02`: `HammerStrike`
- `0x03`: `KineticDampening`
- `0x04`: `DetentNotch`
- `0x05`: `ConstantForce`
- `0x06`: `VibrationPulse`
- `0x07`: `CustomCurve`

---

## 3. UACT Stream Frame Schema (`UactFrame`)

For high-speed Unified Audio & Control Transport over DMA, Omid frames bundle multi-channel 24-bit PCM audio samples with synchronized 8-byte `OmidPacket` instances into continuous cache-locked blocks:

```rust
#[repr(C, packed)]
pub struct UactFrame<const CHANNELS: usize> {
    pub audio: [[u8; 3]; CHANNELS], // CHANNELS x 24-bit PCM audio samples
    pub control: OmidPacket,        // 8-byte Omid control packet
}
```

### 3.1 2-Channel Stereo + Control UACT Frame (14 Bytes Total)
```
Byte Offset | Contents
------------|---------------------------------------------
0..=2       | Channel 0: 24-bit PCM Audio Sample L (3 bytes)
3..=5       | Channel 1: 24-bit PCM Audio Sample R (3 bytes)
6..=13      | Omid Control Packet (8 bytes)
```

---

## 4. MIDI 1.0 & MIDI 2.0 UMP Translation Schemas

### 4.1 MIDI 1.0 Mapping Matrix
- **Note On:** `EventType::KeyPress` $\leftrightarrow$ MIDI Note On (`0x90`, Note = `object_id & 0x7F`, Velocity = `payload * 127`).
- **Control Change (CC):** `EventType::AbsoluteChange` $\leftrightarrow$ MIDI CC (`0xB0`, CC Number = `object_id & 0x7F`, Value = `payload * 127`).
- **Pitch Bend:** `object_id == 0xFFFF` $\leftrightarrow$ MIDI Pitch Bend (`0xE0`, 14-bit integer mapped payload).

### 4.2 MIDI 2.0 UMP (128-bit Sysex8 Packet)
Omid packets are encapsulated into Universal MIDI Packets (UMP) using Sysex8 (MessageType `0x5`):

```
Word 0: [ 0x50 | Group (4-bit) | Status (4-bit) | Stream Header ]
Word 1: [ Omid Header (Object ID: 16-bit | Event Type: 8-bit | Flags: 8-bit) ]
Word 2: [ Omid Payload (32-bit float or raw ADC integer) ]
Word 3: [ Monotonic RTT Timestamp / Checksum (32-bit) ]
```

---

## 5. Ring Buffer Memory Schema (`SpscQueue` & `SpmcQueue`)

The low-latency ring buffer uses cache-line aligned write and read indexes (`128-byte` padding) to eliminate false sharing across CPU cores:

```rust
#[repr(C, align(128))]
pub struct SpscQueue<T, const N: usize> {
    head: AtomicUsize, // Write index (128-byte cache-line aligned)
    _pad1: [u8; 120],
    tail: AtomicUsize, // Read index (128-byte cache-line aligned)
    _pad2: [u8; 120],
    buffer: [UnsafeCell<MaybeUninit<T>>; N], // Capacity N (must be power of two)
}
```
- **Capacity Constraint:** $N = 2^k$ (power of two), allowing fast bitwise wrapping mask (`index & (N - 1)`).
