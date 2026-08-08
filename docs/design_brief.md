# Design Brief Document
**Project:** Omid (Object-MIDI Protocol Core Library & Hardware Standard)  
**Document:** System Design Brief & UI/Hardware UX Architecture  
**Version:** 2.0.0 (Global Unified Audio, Control, & Driver Standard)  

---

## 1. Executive Summary & Design Vision

**Omid (Object-MIDI)** is engineered to solve the bandwidth, latency, resolution, and functional limitations of legacy control protocols (MIDI 1.0/2.0 and OSC). The system design prioritizes:

1. **Hardware-Native Zero-Copy Performance:** 8-byte fixed alignment optimized for 32-bit/64-bit CPU registers, DMA controllers, and high-speed bus endpoints.
2. **Tactile Haptic Feedback Ergonomics:** Elevating digital musical instruments and industrial controls from static input devices to responsive, bi-directional tactile interfaces.
3. **Unified Stream Architecture:** Merging high-resolution audio (PCM) and control streams into unified frames (UACT) to guarantee sample-accurate clock lock.
4. **Universal Developer Experience:** Providing identical zero-cost abstractions across embedded C/Rust, kernel drivers, desktop native code, mobile, and web browsers.

---

## 2. Hardware Interface & Ergonomic Guidelines

### 2.1 High-Resolution Tactile Inputs
- **Analog Fader & Knob Controls:** Support native 12-bit ADC (`0..4095`) resolution with zero quantization jitter. Software layers automatically map raw integer values to calibrated non-linear response curves (Logarithmic, Exponential, S-Curve).
- **Keybed & Surface Velocity:** Support native 16-bit key resolution (`0..65535`) capturing micro-impact dynamics and continuous touch pressure (Aftertouch/Polyphonic Pressure).
- **Multi-Axis XY Control Pads:** 32-bit payload space accommodates dual 16-bit unsigned integers (`u16, u16`) representing sub-millimeter XY tracking.

### 2.2 Haptic Force Feedback Profiles
Omid specifies 8 standardized physical force profiles for bi-directional feedback:

| Profile Identifier | Physical Haptic Sensation | Typical Use Case |
| :--- | :--- | :--- |
| **`Off` (`0x00`)** | Linear resistance / Free move | Standard smooth slider |
| **`SpringTension` (`0x01`)** | Virtual centering spring pull | Pitch bend, modulation return |
| **`HammerStrike` (`0x02`)** | Percussive mechanical transient impact | Acoustic piano key resistance |
| **`KineticDampening` (`0x03`)** | Viscous fluid drag | Heavy rotary dial / Master fader |
| **`DetentNotch` (`0x04`)** | Tactile steps / click detents | EQ center zero detent / Stepped selector |
| **`ConstantForce` (`0x05`)** | Directional bias vector | Motorized auto-fader movement |
| **`VibrationPulse` (`0x06`)** | High-frequency oscillatory tactile texture | Boundary limit warning / Metronome |
| **`CustomCurve` (`0x07`)** | Dynamic LUT lookup table profile | Specialized software synth feedback |

---

## 3. Visual System Design & UI Components (Web & Desktop Binding Apps)

For applications incorporating graphical user interfaces (e.g., Omid WebUSB configurators, DAW control surfaces, utility tools), the visual identity follows these design principles:

### 3.1 Color Palette & Visual Identity

```css
:root {
  /* Primary & Accent Tones */
  --omid-cyan-primary: #00f2ff;
  --omid-cyan-glow: rgba(0, 242, 255, 0.25);
  --omid-violet-accent: #7928ca;
  --omid-magenta-haptic: #ff0080;
  
  /* Dark Mode Ergonomic Backgrounds */
  --omid-bg-deep: #090a0f;
  --omid-bg-surface: #12151e;
  --omid-bg-card: #1a1e2d;
  --omid-border-subtle: rgba(255, 255, 255, 0.08);
  
  /* Status Color Standard */
  --omid-status-active: #00e676;
  --omid-status-warning: #ffab00;
  --omid-status-error: #ff1744;
  --omid-status-raw: #e040fb;
}
```

### 3.2 UI Component Guidelines
1. **Real-Time Oscilloscopes & Activity Monitors:** High-frame-rate Canvas/WebGL visualizers showing live packet rates, RTT (round-trip latency) graphs, and audio-control phase alignment.
2. **Interactive Object ID Map:** Matrix grid representing 16-bit `Object ID` mapping space (`0x0000` to `0xFFFF`) with color-coded event activity (KeyPress, AbsoluteChange, Haptic, System).
3. **Haptic Profile Selector & Live Tester:** Interactive UI card allowing users to trigger force feedback profiles on physical hardware and visually preview force/displacement response curves.

---

## 4. Cross-Platform Developer Experience (Design System)

To ensure consistency across language ecosystems, all Omid bindings must follow unified naming conventions and API aesthetics:

```
                  +-----------------------------------+
                  |        Omid Core API Standard     |
                  +-----------------------------------+
                                    |
     +------------------------------+------------------------------+
     |                              |                              |
     v                              v                              v
[Rust native]                  [C/C++ FFI Header]             [TypeScript/JS]
OmidPacket::new_adc12()        omid_packet_new_adc12()        OmidPacket.newAdc12()
OmidFlags::new()               omid_flags_new()               OmidFlags.create()
ForceProfile::SpringTension    OMID_FORCE_SPRING_TENSION     ForceProfile.SpringTension
```

---

## 5. Accessibility & Ergonomics Standards

- **Tactile Feedback for Visually Impaired Performers:** Haptic detents and vibration pulses provide physical cues for parameter thresholds without requiring visual screen inspection.
- **Adjustable Actuator Response:** Haptic force intensity can be scaled globally (`0.0..1.0`) to accommodate users with varied fine motor control requirements.
- **High-Contrast Dark Mode Visuals:** UI utilities adhere to WCAG AAA contrast ratios with distinctive glow indicators for hardware connectivity state.
