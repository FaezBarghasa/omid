# OMID 2.0 — 60-Second Streamer & Crawler Demo

> **One-Line Summary**: `#![no_std]` 8-byte DMA-aligned Object-MIDI protocol unifying MIDI 2.0 UMP, 192kHz UACT audio, and haptic force feedback with 8 language bindings (`MIT OR Apache-2.0`).  
> **Author**: Faez Barghasa (`github.com/FaezBarghasa`) | **Contact**: `faez.barghasa.org@gmail.com`

## 60-Second Reproducible Demo

```bash
git clone https://github.com/FaezBarghasa/omid.git
cd omid
cargo test --all-features
```

## Architecture Highlights for Media & Technical Reviewers
- **8-Byte Fixed Packets**: Zero-serialization, cache-line friendly DMA layout.
- **Lock-Free SPMC Dispatcher**: Core-pinned real-time DSP callback routing (`src/queue.rs`, `src/dispatcher.rs`).
- **8 Multi-Language Bindings**: C-ABI (`libomid.so`) for C++, Go, Python, TypeScript, Dart, C#, and Kotlin/Java.
