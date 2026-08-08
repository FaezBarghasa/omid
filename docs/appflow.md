# Application Flow Document (App Flow)
**Project:** Omid (Object-MIDI Core Architecture & Unified Hardware Protocol)  
**Version:** 2.0.0 (Global Unified Audio, Control, & Driver Standard)  
**Status:** Active Specifications & Core Standard  

---

## 1. Overview & System Lifecycles

The **Omid Protocol System** operates as a zero-copy, high-frequency event flow bridging microcontrollers, bare-metal hardware endpoints, operating system kernel drivers, legacy MIDI systems, and host DAWs/DSP applications.

```mermaid
graph TD
    A[Hardware Sensors / ADC / Haptic Feedback] -->|Raw DMA / SPI / USB| B[Omid embedded Core no_std]
    B -->|UACT Frames 8-byte Packets| C[Hardware Transports / Drivers]
    C -->|USB / PCIe / BLE / Sockets| D[Host Platform Drivers Linux / Win / macOS / WebUSB]
    D -->|SPMC Lock-Free Queue| E[Omid Parallel Host Dispatcher]
    E -->|Affinity Pinned Worker Threads| F[Real-Time DSP Engine / Audio Engine]
    D -->|MIDI 1.0/2.0 UMP Translator| G[Legacy MIDI Applications / VST Plugins / DAWs]
    G -->|Bi-directional Feedback| D
    F -->|Haptic / Force Commands| D
    D -->|DMA Return Flow| A
```

---

## 2. Component Data & Control Flow State Machine

The Omid lifecycle consists of 5 distinct control planes:

```
+-----------------------------------------------------------------------------------+
| 1. HARDWARE INGEST (ADC / Encoder / Touch sensor / mon_timer)                     |
|    - 12-bit / 16-bit Raw ADC sampling at up to 192 kHz                            |
|    - Sub-sample tick timestamping via 122.88 MHz PLL                              |
+-----------------------------------------------------------------------------------+
                                          |
                                          v
+-----------------------------------------------------------------------------------+
| 2. PACKETIZATION & ENCODING (OmidPacket 8-byte layout)                            |
|    - Byte 0..1: Object ID (16-bit)                                                |
|    - Byte 2: Event Type (KeyPress, AbsoluteChange, HapticFeedback, etc.)          |
|    - Byte 3: Bitfield Flags (Touch, Raw, Direction, Subsample Offset)             |
|    - Byte 4..7: 32-bit Payload (f32, ADC12, ADC16, XY Coordinates)                |
+-----------------------------------------------------------------------------------+
                                          |
                                          v
+-----------------------------------------------------------------------------------+
| 3. TRANSPORT & FRAMING (UACT Unified Audio & Control Transport)                   |
|    - Interleaves PCM audio streams with Omid control packets                      |
|    - Frame alignment for USB endpoint DMA / PCIe circular buffers                 |
+-----------------------------------------------------------------------------------+
                                          |
                                          v
+-----------------------------------------------------------------------------------+
| 4. DISPATCHING & QUEUING (Host Kernel / User-space Daemon)                        |
|    - Single-Producer Multi-Consumer (SPMC) ring buffer                           |
|    - Zero-lock lock-free SPSC / SPMC queues with power-of-two masking             |
+-----------------------------------------------------------------------------------+
                                          |
                                          v
+-----------------------------------------------------------------------------------+
| 5. APPLICATION INTERACTION & TRANSLATION                                          |
|    - Parallel real-time audio thread execution                                    |
|    - Bidirectional MIDI 1.0 (CC/Note) & MIDI 2.0 (UMP Sysex8) translation         |
|    - Haptic Force Feedback playback loop                                          |
+-----------------------------------------------------------------------------------+
```

---

## 3. End-to-End User & Event User Journeys

### Journey 1: Ultra-Low Latency Fader/Key Control to DSP
1. **User Action:** High-precision physical adjustment on a 12-bit analog fader or 16-bit key touch sensor.
2. **Sensor Sampling:** Microcontroller ADC captures 12-bit resolution (`0..4095`) or 16-bit resolution (`0..65535`).
3. **Packet Construction:** `OmidPacket::new_adc12()` constructs an 8-byte, cache-aligned struct setting `RAW_DATA = 1`.
4. **Transport Framing:** Packet is multiplexed into a `UactFrame` alongside 24-bit/192kHz PCM audio streams.
5. **Driver Transfer:** Packets stream over custom platform drivers (`/dev/omid0` usbfs on Linux, WebUSB on Web, BLE GATT on mobile).
6. **Host Dispatching:** `OmidHostDispatcher` receives the frame, evaluates sub-sample offset, and routes to pinned DSP worker threads.
7. **Processing:** DSP Engine processes parameter change with sample-accurate placement within the current audio block buffer.

### Journey 2: Haptic Force Feedback Loop
1. **Host/DSP Event:** DAW triggers an interactive resistance event (e.g. spring tension, detent bump, dynamic friction).
2. **Feedback Packet Generation:** Host creates `OmidPacket::new_haptic()` with a target `ForceProfile` (e.g., `SpringTension`, `HammerStrike`, `KineticDampening`) and dynamic intensity `0.0..1.0`.
3. **Downstream Flow:** Driver dispatches packet to micro-actuator driver over endpoint DMA.
4. **Hardware Actuation:** Haptic motor driver applies PWM/current adjustment to electromagnetic actuator to physically exert dynamic resistance to user's fingertips.

### Journey 3: Bidirectional Legacy MIDI Translation
1. **Legacy Device Event:** Legacy MIDI controller sends Note On / CC message over USB MIDI.
2. **Bridge Activation:** `omid-bridge` daemon intercepts raw MIDI 1.0 byte or MIDI 2.0 Universal MIDI Packet (UMP 128-bit Sysex8).
3. **Mapping Engine:** Bridge maps MIDI Channel/Control to Omid 16-bit `Object ID` and normalizes 7-bit/14-bit integer values to Omid 32-bit floating-point payload.
4. **Sub-system Broadcast:** Omid subscribers execute actions transparently as if receiving native Omid hardware events.

---

## 4. UI / Interface Routing & User Navigation State Diagram

```mermaid
stateDiagram-v8
    [*] --> IdleDisconnected
    IdleDisconnected --> DeviceEnumeration: Interface Connect (USB/BLE/Socket)
    DeviceEnumeration --> Ready: Handshake & Capability Exchange
    
    state Ready {
        [*] --> StandardControlMode
        StandardControlMode --> RawAdcStreaming: Raw Flag Active
        RawAdcStreaming --> StandardControlMode: Normalized Mode Requested
        StandardControlMode --> HapticActive: Force Feedback Command Received
        HapticActive --> StandardControlMode: Actuation Complete
        StandardControlMode --> UactAudioControlStream: UACT PCM Channel Synced
        UactAudioControlStream --> StandardControlMode: Stream Stop
    }
    
    Ready --> MidiBridgeActive: Bridge Daemon Enabled
    MidiBridgeActive --> Ready: Bridge Daemon Disabled
    Ready --> IdleDisconnected: Device Disconnect / Fault Exception
```

---

## 5. Non-Functional App Flow Requirements

- **Latency Target:** Sub-millisecond (< 1.0ms RTT) hardware-to-host dispatching.
- **Allocation Guarantee:** Zero heap allocation (`no_std`) across all data paths.
- **Throughput Capability:** Up to 1,000,000 packets/sec over DMA hardware channels.
- **Synchronization Accuracy:** Clock synchronization accuracy within single-digit sample offsets at 192 kHz audio sampling rate using sub-sample PLL timestamps.
