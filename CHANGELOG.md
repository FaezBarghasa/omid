# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Complete `Cargo.toml` metadata for `crates.io` and `docs.rs`.
- Automated GitHub Release and `crates.io` publishing workflow.

### Fixed
- Resolved Clippy lints in `SpscRingBuffer` (`queue.rs`) and `dispatcher.rs`.

## [0.2.2] - 2026-09-27

### Added
- OMID 2.0.0 `no_std` core protocol library with 8-byte DMA-aligned packets, UACT framing, SPMC dispatcher, and C-ABI bindings.
