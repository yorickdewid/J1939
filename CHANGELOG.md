# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.4.3] - 2026-12-31

### Added
- **New PGN & Diagnostic Decoders (`src/pgn.rs`, `src/spn.rs`, `src/diagnostic.rs`):**
  - Electronic Retarder Controller 1 (`ERC1`, PGN 61440 / `0xF000`) — `ElectronicRetarderController1Message` (PR #23).
  - High Resolution Fuel Consumption (`HRLFC`, PGN 64777 / `0xFD09`) — `HighResolutionFuelConsumptionMessage` (PR #23).
  - ECU Identification Information (`ECUID`, PGN 64965 / `0xFDC5`) — zero-allocation `*`-delimited `ECUIdentificationMessage<'a>` (PR #23).
  - Wheel Speed Information (`EBC2`, PGN 65215 / `0xFEBF`) — `WheelSpeedInformationMessage` (PR #23).
  - Service Information (`SERV`, PGN 65216 / `0xFEC0`) — `ServiceInformationMessage` (PR #23).
  - Diagnostic Readiness 1 (`DM5`, PGN 65230 / `0xFECE`) — `DiagnosticReadiness1` (PR #23).
  - Idle Operation (`IO`, PGN 65244 / `0xFEDC`) — `IdleOperationMessage` (PR #23).
  - Vehicle Weight (`VW`, PGN 65258 / `0xFEEA`) — `VehicleWeightMessage` (PR #23).
  - Brakes (`B`, PGN 65274 / `0xFEFA`) — `BrakesMessage` (PR #23).
  - Water in Fuel Indicator (`WFI`, PGN 65279 / `0xFEFF`) — `WaterInFuelIndicatorMessage` (PR #23).
- **Additive SPN Helpers on Existing PGNs (`src/spn.rs`):**
  - `EEC1`: SPN 2432 (`engine_demand_percent_torque_from_pdu`) and SPN 4154 (`actual_torque_high_res_from_pdu`) (PR #23).
  - `EEC2`: SPN 29 (`accelerator_pedal_position2_from_pdu`) and SPN 3357 (`actual_max_available_percent_torque_from_pdu`) (PR #23).
  - `TI1`: SPN 3031 (`catalyst_tank_temperature_from_pdu`) (PR #23).
  - `TSC1`: SPNs 4206/4207 rolling-counter and checksum (`compute_checksum`, `to_pdu_with_checksum`, `verify_checksum`) (PR #23).
- **SAE J1939-81 Address Claiming (`src/address_claim.rs`):** zero-allocation `AddressClaimManager` with 250 ms contention timer, NAME priority arbitration, Request-for-AC responses, 120-bit arbitrary address tracking (`128..=247`), and Cannot Claim (`0xFE`) (PR #23).
- **Lossless Fixed-Point Precision Slots (`src/slots.rs`):** `slots::precision` `const fn` decoders returning `Signal<T>` (`Valid`, `Error`, `OutOfRange`, `NotAvailable`) for RPM, temperature, velocity, voltage, position/percentage, pressure, and altitude (PR #23).
- **Embedded Ecosystem Cargo Features (`Cargo.toml`, `src/lib.rs`):**
  - `embedded-can`: `Id` ↔ `embedded_can::ExtendedId` conversions and `embedded_can::Frame` for `Frame` (PR #23).
  - `defmt`: `defmt::Format` derives across core types, PGNs, diagnostics, address-claim states, and transport types (PR #23).
- **CLI, Fuzzers & Docs:** wired all new PGNs, DM5, DM12, SPN helpers, and `AddressClaimManager` into `examples/j1939decode.rs` and `fuzz/`, added crate-level doctests, and configured `[package.metadata.docs.rs]` with `all-features = true` (PR #23).

## [0.4.2] - 2026-12-31

### Fixed
- **Transport Protocol (`src/transport.rs`):**
  - Persisted `negotiated_max_packets_per_cts` from `TP.CM_RTS` across all subsequent CTS windows, fixing a multi-window deadlock when `sender.max_packets_per_cts < receiver.max_packets_per_cts` (PR #21).
  - Fixed `PeerTransport::with_max_retransmits(255)` `u8` saturation so the 256th retransmit aborts with `AbortReason::MaxRetransmit` (PR #21).
  - Clamped `BroadcastTransport::from_frame` copy length to `data_length` rather than `EFFECTIVE_CAP` (PR #21).
- **Core Trait Invariants (`src/lib.rs`, `src/name.rs`):**
  - Implemented `PartialEq`, `Eq`, and `Hash` on `Frame` using only active `pdu()` bytes and cleared trailing bytes in `FrameBuilder::set_len` and `serde::Deserialize` (PR #21).
  - Implemented `PartialEq` and `Hash` on `Name` via canonical `to_u64()` to stay coherent with `Ord` (PR #21).
- **Slots, SPNs, and CLI (`src/slots.rs`, `src/spn.rs`, `examples/j1939decode.rs`):**
  - Fixed `EngineTorqueMode::Other` encoding (`0b1110` instead of `0b1111` Not Available) so it round-trips cleanly (PR #21).
  - Switched `position_level::enc` to `.div_ceil(2)` so all `0..=100%` (including odd percentages) round-trip losslessly (PR #21).
  - Widened `position_level3` (EEC2 SPN 92 `percent_load_at_current_speed`) to the full SAE J1939-71 range `0..=250%` (PR #21).
  - Fixed `SoftwareIdentificationMessage::fields()` phantom trailing empty field and `ComponentIdentificationMessage::try_from_pdu` handling of trailing non-UTF-8 bytes after the 4th `*` delimiter (PR #21).
  - Clamped `TimeDate::to_pdu` fields within valid J1939 operational byte ranges and fixed `FanDriveMessage` `Display` for `None` (PR #21).
  - Wired `TransmissionFluids`, `VehicleHours`, and `VehicleDirectionSpeed` into `examples/j1939decode.rs` (PR #21).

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
