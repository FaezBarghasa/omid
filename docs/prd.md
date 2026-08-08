# Product Requirements Document (PRD)
**Project:** Omid (Object-MIDI Protocol Core Library & Hardware Standard)  
**Document:** Product Requirements & Specifications  
**Version:** 2.0.0 (Global Unified Audio, Control, & Driver Standard)  

---

## 1. Product Vision & Goals

**Omid (Object-MIDI)** is a next-generation protocol standard designed to replace legacy 1983-era MIDI 1.0 and complex OSC configurations with an open, high-frequency, low-latency, 8-byte fixed protocol. 

### 1.1 Core Objectives
1. **Zero-Copy Memory Efficiency:** Target microcontrollers with minimal RAM (< 16 KB) using `no_std` Rust.
2. **Sub-Millisecond Latency:** Achieve sub-millisecond host round-trip latency (< 1.0ms RTT) over high-speed USB/PCIe/Ethernet.
3. **High-Resolution Physical Controls:** Native support for 12-bit analog faders, 16-bit key touch sensors, and multi-axis tactile controls.
4. **Bi-directional Tactile Feedback:** Standardize 8 haptic force profiles for active motorized and electromagnetic feedback controls.
5. **Unified Audio & Control Transport (UACT):** Synchronize multi-channel 24-bit PCM audio streams and control events within unified clock frames.
6. **Universal Interoperability:** Provide native dynamic bindings (C, C++, Python, TypeScript, Dart, C#, Java, Kotlin) and full MIDI 1.0 / MIDI 2.0 translation capabilities.

---

## 2. Target Persona & User Scenarios

| User Role | Needs & Pain Points | Omid Solution |
| :--- | :--- | :--- |
| **Embedded Hardware Engineer** | Limited RAM, complex DMA setup, low ADC resolution in MIDI 1.0. | Zero-copy `no_std` 8-byte aligned packets with direct ADC12/ADC16 constructor primitives. |
| **Audio Plugin / DAW Developer** | Latency jitter, thread lock contention, lack of sample-accurate event placement. | SPMC lock-free dispatcher with sub-sample clock synchronization hooks (`ClockSynchronizer`). |
| **Haptic Controller Designer** | No standard way to send force feedback curves to physical knobs/sliders. | Built-in `ForceProfile` enum and `HapticFeedback` opcode support. |
| **Web Audio / IoT Developer** | Complex native MIDI driver installation across operating systems. | Native WebUSB driver integration and cross-platform UDP multicast support (`WifiDriver`). |

---

## 3. Detailed Functional Requirements

### 3.1 Packet Architecture Requirements
- **FR-01 (Packet Size):** Every control packet MUST be exactly 8 bytes (64 bits) in memory.
- **FR-02 (Object Identification):** System MUST support up to 65,536 distinct `Object ID` values (`0x0000..0xFFFF`).
- **FR-03 (Raw ADC Mode):** When `RAW_DATA` flag is set (`1`), payload MUST store un-normalized 12-bit or 16-bit integers without converting to float.
- **FR-04 (Normalized Float Mode):** When `RAW_DATA` flag is cleared (`0`), payload MUST represent a standard 32-bit floating-point value (`f32`).

### 3.2 Haptic Feedback Requirements
- **FR-05 (Force Profiles):** System MUST support 8 standardized haptic profiles (`Off`, `SpringTension`, `HammerStrike`, `KineticDampening`, `DetentNotch`, `ConstantForce`, `VibrationPulse`, `CustomCurve`).
- **FR-06 (Force Scaling):** Haptic commands MUST encode force intensity as a normalized float value (`0.0..1.0`).

### 3.3 UACT Stream Requirements
- **FR-07 (Audio-Control Framing):** System MUST multiplex $N$-channel 24-bit PCM audio samples with 8-byte Omid control packets into zero-allocation `UactFrame` structures.
- **FR-08 (Sub-sample Synchronization):** System MUST convert 5-bit sub-sample flags (`0..31`) into fractional sample placement relative to 192 kHz clock rates.

### 3.4 Translation & Bridge Requirements
- **FR-09 (MIDI 1.0 Translation):** Bridge daemon MUST convert bidirectional Note On, Note Off, CC, and Pitch Bend messages to Omid packets.
- **FR-10 (MIDI 2.0 UMP Translation):** System MUST support packing/unpacking Omid packets into 128-bit MIDI 2.0 Sysex8 Universal MIDI Packets.

---

## 4. Non-Functional Requirements (Performance & Compatibility)

- **NFR-01 (Memory Footprint):** Core library MUST compile under `no_std` with zero dynamic memory allocation (`alloc` optional).
- **NFR-02 (Throughput):** Single SPSC queue MUST sustain at least 10,000,000 packet push/pop ops per second on x86_64 / ARM64 architectures.
- **NFR-03 (Cross-Platform FFI):** FFI layer MUST generate C headers (`omid.h`) compatible with GCC, Clang, MSVC, and language FFI wrappers.
- **NFR-04 (License Standards):** Code base MUST be dual-licensed under permissive Open Source terms (`MIT OR Apache-2.0`).

---

## 5. Success Metrics & Roadmap

```
+-----------------------------------------------------------------------------------+
| Milestone 1: Core Protocol & Specification 2.0.0 (COMPLETED)                      |
| - 8-byte layout, Raw ADC12/ADC16, Haptic profiles, UACT framing, SPSC/SPMC queue  |
+-----------------------------------------------------------------------------------+
                                          |
                                          v
+-----------------------------------------------------------------------------------+
| Milestone 2: Driver Expansion & Multi-Language Bindings (COMPLETED)              |
| - Linux usbfs, BLE GATT, WebUSB, C++, Python, TS, Dart, C#, Java/Kotlin FFI       |
+-----------------------------------------------------------------------------------+
                                          |
                                          v
+-----------------------------------------------------------------------------------+
| Milestone 3: Hardware Ecosystem & DAW Integrations (IN PROGRESS)                 |
| - Native VST3/CLAP plugin adapters, embedded STM32/ESP32 reference firmware        |
+-----------------------------------------------------------------------------------+
```
