# Technical Design Document (TDD)
**Project:** Omid (Object-MIDI Protocol Core Library & Driver Standard)  
**Document:** Technical Architecture, Module Specifications, & Performance Implementation  
**Version:** 2.0.0 (Global Unified Audio, Control, & Driver Standard)  

---

## 1. System Architecture & Crate Structure

The Omid codebase is structured into zero-dependency core modules (`no_std`), driver interfaces, queue concurrency engines, and multi-language FFI bindings.

```
                    +----------------------------------------+
                    |             libomid (Core)             |
                    |             no_std | std               |
                    +----------------------------------------+
                                        |
     +----------------------------------+----------------------------------+
     |                                  |                                  |
     v                                  v                                  v
[packet / payload]               [uact / demuxer]                   [queue / SPMC]
OmidPacket Bitfield Structs       Streaming Audio/Control            Lock-Free Core Queues
     |                                  |                                  |
     +----------------------------------+----------------------------------+
                                        |
                                        v
                    +----------------------------------------+
                    |          Driver Layer (drivers/)       |
                    | Linux usbfs / BLE GATT / WebUSB / Wifi |
                    +----------------------------------------+
                                        |
                                        v
                    +----------------------------------------+
                    |        Multi-Language FFI API          |
                    | cbindgen C Header / C++ / Py / TS / Dart |
                    +----------------------------------------+
```

---

## 2. Core Module Implementation Details

### 2.1 `packet.rs`: Zero-Copy 8-Byte Representation
- **Bitfield Manipulation:** Utilizes direct bit-shifting operations to pack/unpack `OmidFlags` (Bit 7: Touch, Bit 6: Raw Data, Bit 5: Direction, Bits 0..4: Subsample Offset) without intermediate allocation.
- **Conversion Methods:**
  - `payload_as_f32()`: Casts 4 payload bytes directly to native `f32` via IEEE-754 representation (`f32::from_bits`).
  - `payload_as_adc12()`: Extracts 12-bit integer (`0..4095`) from lower 2 payload bytes when `RAW_DATA` is set.
  - `payload_as_adc16()`: Extracts 16-bit integer (`0..65535`) from lower 2 payload bytes.

### 2.2 `uact.rs`: Stream Demultiplexing & Clock Lock
- **`UactDemuxer<CHANNELS>`:** Ring-buffer parser processing continuous hardware byte streams without allocation.
- **`ClockSynchronizer`:** Converts sub-sample offsets (`0..31`) into precise sample fractions at audio clock rates:
  $$\text{Sample Offset} = \frac{\text{Subsample Tick}}{32} \times \left(\frac{\text{Sample Rate}}{\text{PLL Clock Frequency}}\right)$$

### 2.3 `queue.rs`: Cache-Aligned Concurrency
- **SPSC Queue:** Implements Single-Producer Single-Consumer queue using `AtomicUsize` head/tail pointers padded to 128 bytes to prevent CPU L1/L2 cache thrashing.
- **SPMC Dispatcher:** Implements Single-Producer Multi-Consumer fanout engine mapping `object_id` ranges to real-time DSP worker threads pinned to specific CPU cores (`sched_setaffinity`).

---

## 3. Platform Driver Interfaces (`drivers/`)

Omid abstracts low-level transport mechanisms behind uniform trait interfaces:

| Driver Module | Target Platform | Interface Mechanics |
| :--- | :--- | :--- |
| `LinuxDriver` | Linux / Embedded Linux | Interacts directly with `/dev/omid0` usbfs endpoint files. |
| `BleDriver` | Embedded IoT / Mobile | Encapsulates Omid packets into Bluetooth LE GATT Characteristics. |
| `WifiDriver` | Network Audio / IoT | UDP multicast broadcast over standard IEEE 802.11 sockets. |
| `WebUsbDriver` | Web Browsers (WASM) | WebUSB API binding via JavaScript/Wasm interop layer. |

---

## 4. Multi-Language FFI Architecture

Omid exports dynamic system libraries (`libomid.so`, `omid.dll`, `libomid.dylib`) generated via `cbindgen`:

```c
// include/omid.h (Automated C Header Export)
typedef struct {
    uint16_t object_id;
    uint8_t event_type;
    uint8_t flags;
    uint32_t payload;
} OmidPacket;

OMID_EXPORT OmidPacket omid_packet_new_adc12(uint16_t object_id, uint8_t event_type, uint8_t flags, uint16_t raw_value);
OMID_EXPORT bool omid_packet_is_raw_data(const OmidPacket* packet);
OMID_EXPORT float omid_packet_payload_as_normalized_f32(const OmidPacket* packet, uint8_t bit_depth);
```

---

## 5. Verification & Testing Strategy

### 5.1 Unit & Integration Test Suites
- **Packet Bitfield Packing:** Validates bit operations for `TOUCHED`, `RAW_DATA`, `DIRECTION`, and `SUBSAMPLE_OFFSET`.
- **ADC Normalization:** Verifies 12-bit (`2048 -> 0.5f`) and 16-bit (`32768 -> 0.5f`) floating-point conversions.
- **Haptic Profile Encoding:** Verifies roundtrip serialization of force feedback profiles.
- **Lock-Free Queue Concurrency:** High-concurrency multi-threaded stress tests verifying zero data loss under 1,000,000 push/pop cycles.
- **FFI Boundary Testing:** Tests C/C++, Python, and TypeScript FFI bindings against native Rust library outputs.

### 5.2 Automated Verification Commands
```bash
# Run unit & integration test suite
cargo test --all-features

# Verify no_std bare-metal compilation
cargo build --no-default-features --target thumbv7em-none-eabihf

# Run FFI binding generation check
cargo build --release --features bridge
```
