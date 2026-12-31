# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.4.1] - 2026-12-31

### Fixed
- Fixed `PeerTransport` failing to complete full 255-packet transfers (1779–1785 bytes, including `DATA_MAX_LENGTH = 1785`) where `next_seq: u8` saturated at 255 in `next_data_frame` and `handle_receiver_dt` (PR #19, Fixes #18).

## [0.4.0] - 2026-12-26

### Added
- **Non-panicking decoding API:** `DecodeError` (implementing `core::error::Error`), `Signal<T>`, and `try_from_pdu` / `try_from_slice` / `try_new` methods across identifiers, frames, protocol helpers, diagnostics, and SPN decoders.
- **Optional `serde` support:** `#[cfg_attr(feature = "serde", derive(...))]` with custom `Deserialize` validation/clamping for `Id` and `Frame`.
- **Diagnostics (SAE J1939-73):** `FailureModeIdentifier`, `LampStatuses`, `DiagnosticTroubleCode`, multi-DTC `DiagnosticMessage` / `DtcIter`, checked `encode_into`, and DM3/DM11 clear helpers.
- **Transport Protocol (SAE J1939-21):**
  - `BroadcastTransport<const N = 1785>` with `new_with_capacity`, `try_with_data`, `reset`, `tick`, `is_in_progress`, `has_timed_out`, and strict BAM validation.
  - `PeerTransport<const N = 1785>` RTS/CTS sender/receiver state machine with `try_new_sender`, `new_receiver_with_capacity`, `with_max_retransmits`, `reset`, `tick` (T1–T4 timeouts), and `EOM_ACK` validation.
  - Standard timeout constants: `TIMEOUT_TR_MS`, `TIMEOUT_TH_MS`, `TIMEOUT_T1_MS`, `TIMEOUT_T2_MS`, `TIMEOUT_T3_MS`, `TIMEOUT_T4_MS`, and `DEFAULT_MAX_RETRANSMITS`.
- **New PGN decoders (`src/spn.rs`):**
  - Cruise Control/Vehicle Speed (`CCVS`, PGN 65265)
  - Dash Display (`DD`, PGN 65276)
  - Engine Hours, Revolutions (`HOURS`, PGN 65253)
  - Electronic Transmission Controller 1 (`ETC1`, PGN 61442)
  - Electronic Transmission Controller 2 (`ETC2`, PGN 61445)
  - Vehicle Identification (`VI`, PGN 65260)
  - Component Identification (`CI`, PGN 65259)
  - Software Identification (`SOFT`, PGN 65242)
  - Transmission Fluids (`TF`, PGN 65272)
  - Vehicle Hours (`VH`, PGN 65255)
  - Vehicle Direction/Speed (`VDS`, PGN 65256)
- **New integer-only slot helpers (`src/slots.rs`):** `velocity_1kmh`, `revolutions`, `gear_ratio`, `pressure16`, `bearing_deg`, `pitch_deg`, and `altitude_m`.
- **CLI example (`examples/j1939decode.rs`):** added `-d`/`--decode` streaming mode with per-source-address BAM reassembly and fallible decoding everywhere.
- **Embedded CI matrix:** GitHub Actions checks `--no-default-features --lib` on `thumbv6m-none-eabi`, `thumbv7em-none-eabihf`, and `riscv32imc-unknown-none-elf`.
- **Tests:** added adversarial/hardening integration tests (`tests/hardening.rs`), exhaustive 18-bit PGN and source address tests, malformed-frame tests, and roundtrip tests for all new decoders.

### Changed
- **MCU hardening:** rewrote integer slot conversions with exact integer arithmetic (eliminating floating-point rounding in integer slots), added `NaN`/`Inf` guards and raw cap enforcement (`0xFAFF` / `0xFAFF_FFFF`) on floating-point encoders so valid encodes never emit J1939 out-of-range/error/not-available sentinels.
- **`const fn` expansion:** made `Id`, `IdBuilder`, `Frame`, `FrameBuilder`, and `Name` constructors and byte conversions `const fn` where possible.
- **Documentation:** updated `README.md` with installation, fallible APIs, diagnostics, transport protocol examples, and MCU hardening guidance.

### Fixed
- Resolved SAE J1939 spec mismatches, slot truncation bugs, and transport protocol edge cases (PR #11).
- Fixed `FrameBuilder::copy_from_slice` tail padding (`0xFF`) and delimiter/overflow checks in ASCII identification encoders.
- Cleaned up formatting, clippy warnings, and documentation typos (PR #10).

## [0.3.0]

### Added
- Reset (PGN 56832) and Acknowledgment (PGN 59392) message decoders (PR #9).
- Stdin streaming mode, `--help`/`-h` handling, and input hardening for `j1939decode`.

### Changed
- Improved API consistency and derived traits.

### Fixed
- Fixed panic paths in transport protocol and `request_from_pdu`.
- Resolved clippy warnings across library, examples, and tests.
