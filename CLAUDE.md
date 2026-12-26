# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Overview

This is a Rust crate implementing the SAE J1939 automotive protocol, used for CAN bus communication in heavy-duty vehicles. The crate is designed for `no_std` environments and targets embedded systems.

## Key Commands

### Build and Test
```bash
# Build the library
cargo build

# Run all tests
cargo test

# Run a specific test
cargo test test_name

# Run the j1939decode example
cargo run --example j1939decode 0x0CB34A29

# Check code with clippy
cargo clippy

# Format code
cargo fmt
```

### Development Requirements
- Rust 1.85.0 or later
- The crate uses edition 2024
- Optional features: `chrono` (default, for date/time conversions) and `serde` (`no_std`-compatible `Serialize`/`Deserialize` derives)

## Architecture

### Core Types

The crate is organized around the J1939 frame structure:

**Frame ID (`Id`)**: 29-bit CAN identifier containing:
- Priority (bits 26-28): 0-7, where 0 is highest
- Extended Data Page (bit 25)
- Data Page (bit 24)
- PDU Format (bits 16-23): determines PDU1 vs PDU2 format
- PDU Specific (bits 8-15): DA for PDU1, GE for PDU2
- Source Address (bits 0-7)

**Frame (`Frame`)**: Complete J1939 message containing:
- Frame ID
- PDU (Protocol Data Unit): up to 8 bytes of data
- PDU length

### Builder Pattern

The crate uses builder patterns for constructing frames:

```rust
// Build ID first, then frame
let id = IdBuilder::from_pgn(PGN::Request)
    .priority(6)
    .sa(source_address)
    .da(destination_address)
    .build();

let frame = FrameBuilder::new(id)
    .copy_from_slice(&data)
    .build();
```

### PDU Format Types

J1939 has two PDU formats determined by the PF (PDU Format) byte:
- **PDU1** (PF < 240): Peer-to-peer messages with destination address
- **PDU2** (PF ≥ 240): Broadcast messages with group extension

The `Id` type automatically handles the distinction when extracting fields.

### Module Organization

- **`lib.rs`**: Core types (`Id`, `Frame`, builders), PDU format logic
- **`error.rs`**: `DecodeError`, `Signal<T>`, and J1939 indicator classifiers (`classify_2bit`, `classify_u8`, `classify_u16`, `classify_u32`)
- **`pgn.rs`**: Parameter Group Number (PGN) enum with all standard PGNs
- **`protocol.rs`**: Helper functions for common J1939 messages (`request`, `try_request_from_pdu`, `address_claimed`, `acknowledgement`, `commanded_address`, `clear_previously_active_dtcs`, `clear_active_dtcs`)
- **`transport.rs`**: Transport protocol for multi-frame messages (`BroadcastTransport` with `Iterator`, `PeerTransport` RTS/CTS/DT/EOM_ACK/Abort state machine, `ConnectionManagementMessage`, `AbortReason`)
- **`spn.rs`**: Suspect Parameter Numbers - data structures for specific PGN payloads (`TimeDate`, `ElectronicEngineController1Message`, `CruiseControlVehicleSpeedMessage`, `DashDisplayMessage`, `EngineHoursRevolutionsMessage`, `ElectronicTransmissionController1Message`, `ElectronicTransmissionController2Message`, zero-alloc `VehicleIdentificationMessage`, `ComponentIdentificationMessage`, `SoftwareIdentificationMessage`, etc.)
- **`diagnostic.rs`**: Diagnostic message structures (`Message1`, multi-DTC `DiagnosticMessage`, `DiagnosticTroubleCode`, `LampStatuses`, `FailureModeIdentifier`)
- **`name.rs`**: NAME field structure for address claiming (`Name::try_from_bytes`, `to_u64`/`from_u64`, `Ord` arbitration)
- **`sa.rs`**: Source address definitions
- **`slots.rs`**: Bit slot extraction utilities

### Transport Protocol

For messages larger than 8 bytes (up to 1785 bytes, `DATA_MAX_LENGTH`):
- Use `BroadcastTransport` for broadcast BAM transfers (`TP.CM_BAM` + `TP.DT`, implements `Iterator<Item = Frame>`)
- Use `PeerTransport` for peer-to-peer connection-mode transfers (`RTS` / `CTS` / `DT` / `EOM_ACK` / `Abort`)

### Code Quality Constraints

The project enforces strict linting:
- `unsafe_code = "deny"` - no unsafe code allowed
- `clippy::pedantic = "warn"` - pedantic clippy warnings
- `clippy::unwrap_used = "warn"` - avoid `.unwrap()`
- All warnings are denied (`#![deny(warnings)]`)

When making changes, ensure code passes clippy and doesn't introduce warnings.

### Testing

Tests are inline with `#[cfg(test)]` blocks in each module plus integration tests in `tests/dump_roundtrip.rs`. Test coverage includes:
- ID encoding/decoding for both PDU1 and PDU2 formats
- Frame building with various PGNs
- Transport protocol BAM and peer-to-peer RTS/CTS fragmentation and reassembly
- SPN data structure and multi-DTC diagnostic serialization/deserialization

## Common Patterns

### Creating a Standard J1939 Message
Use the `protocol` module helpers for common message types rather than manually constructing frames:
- `protocol::request(da, sa, pgn)` - Request a PGN
- `protocol::address_claimed(sa, name)` - Claim an address
- `protocol::acknowledgement(sa, ack_type, address_acknowledged, pgn)` - Acknowledge a message

### Working with SPNs
Use predefined structures in `spn.rs` when available:
- Prefer `try_from_pdu()` for fallible, non-panicking decoding (`Result<Self, DecodeError>`); `from_pdu()` and `to_pdu()` are also available
- Example: `TimeDate`, `ElectronicEngineController1Message`, `CruiseControlVehicleSpeedMessage`

### Handling Unknown PGNs
The `PGN` enum has variants for undefined PGNs:
- `PGN::ProprietaryB(u32)` - Proprietary B range (65280-65535)
- `PGN::Other(u32)` - Any other PGN
