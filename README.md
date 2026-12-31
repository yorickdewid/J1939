# J1939

[![Rust](https://github.com/yorickdewid/J1939/actions/workflows/rust.yml/badge.svg)](https://github.com/yorickdewid/J1939/actions/workflows/rust.yml)
[![crates.io](https://img.shields.io/crates/v/j1939.svg)](https://crates.io/crates/j1939)
[![docs.rs](https://docs.rs/j1939/badge.svg)](https://docs.rs/j1939)
![MSRV 1.85+](https://img.shields.io/badge/MSRV-1.85+-blue.svg)

A `#![no_std]`, zero-allocation, `#![deny(unsafe_code)]` Rust crate for the SAE J1939 automotive protocol, designed and hardened for embedded controllers and MCUs.

## Installation

For standard targets (includes `chrono` conversions for `TimeDate` by default):

```toml
[dependencies]
j1939 = "0.4"
```

For bare-metal / `no_std` MCUs (zero external dependencies):

```toml
[dependencies]
j1939 = { version = "0.4", default-features = false }
```

Optional Cargo features:
- `chrono` (enabled by default): `chrono::DateTime` / `NaiveDateTime` conversions for `TimeDate`.
- `serde`: `no_std`-compatible `Serialize` / `Deserialize` derives across core types, PGN messages, diagnostics, address-claim states, and transport messages (enforcing `Id` and `Frame` invariants on deserialization).
- `embedded-can`: `embedded_can::ExtendedId` conversions for `Id` and `embedded_can::Frame` implementation for `Frame`.
- `defmt`: `defmt::Format` derives across core types, PGNs, diagnostics, address-claim states, and transport types for zero-overhead embedded logging.

## Getting Started

### Building Frames

Build a J1939 frame using `IdBuilder` and `FrameBuilder` (or `const fn` constructors for `.rodata` flash constants):

```rust
let name = j1939::NameBuilder::default()
    .identity_number(0x12345)
    .manufacturer_code(0x122)
    .build();

let id = j1939::IdBuilder::from_pgn(j1939::PGN::AddressClaimed)
    .priority(6)
    .sa(0x11)
    .da(0xff)
    .build();

let frame = j1939::FrameBuilder::new(id)
    .copy_from_slice(&name.to_bytes())
    .build();
```

Protocol helpers are also available in `j1939::protocol` (`request`, `address_claimed`, `cannot_claim_address`, `acknowledgement`, `commanded_address`, `clear_previously_active_dtcs`, `clear_active_dtcs`).

### Encoding & Fallible, Panic-Free Decoding

Common PGNs have typed structs in `j1939::spn` (including `EEC1`–`EEC3`, `ERC1`, `TSC1` with SPN 4206/4207 checksum verification, `EBC1`–`EBC2`, `B`, `ETC1`–`ETC2`, `TF`, `CCVS1`, `DD1`, `HOURS`, `VH`, `IO`, `VDS`, `VW`, `SERV`, `WFI`, `HRLFC`, `ET1`, `IC1`, `VEP1`, `TCO1`, `VDHR`, `TimeDate`, and zero-allocation `*`-delimited `VI`, `CI`, `SOFT`, and `ECUID`).

Lossless fixed-point integer decoders returning `Signal<T>` (`Valid`, `Error`, `OutOfRange`, `NotAvailable`) are available in `j1939::slots::precision`.

On embedded controllers, prefer the fallible `try_*` APIs (`Id::try_new`, `Frame::try_from_slice`, `try_from_pdu`, `Name::try_from_bytes`) — they return `Result<_, DecodeError>` with zero bounds checks and no panic-formatting branches:

```rust
use j1939::{Frame, Id, PGN};
use j1939::spn::{ElectronicEngineController1Message, TimeDate};

let id = Id::try_new(0x0CF0_0400)?;
let frame = Frame::try_from_slice(id, &[0xF0, 0x7D, 0x7D, 0x80, 0x19, 0x00, 0xF0, 0xFF])?;

if frame.id().pgn() == PGN::ElectronicEngineController1 {
    let eec1 = ElectronicEngineController1Message::try_from_pdu(frame.pdu())?;
    // Out-of-range, error (0xFE), and not-available (0xFF) indicators decode cleanly as None
    let rpm = eec1.rpm; // Some(816)
}

let timedate = TimeDate {
    year: 2024,
    month: 4,
    day: 20,
    hour: 10,
    minute: 1,
    second: 58,
    local_hour_offset: Some(0),
    local_minute_offset: Some(0),
};
let pdu = timedate.to_pdu();
```

### Address Claiming (SAE J1939-81)

Use `AddressClaimManager` to manage the 250 ms post-claim contention window, NAME-priority arbitration, Request-for-Address-Claimed responses, arbitrary address fallback (`128..=247`), and Cannot Claim (`0xFE`):

```rust
use j1939::{AddressClaimManager, NameBuilder};

let name = NameBuilder::default()
    .identity_number(0x12345)
    .manufacturer_code(0x122)
    .arbitrary_address(true)
    .build();

let mut claim = AddressClaimManager::new(name, 0x80);
let initial_tx = claim.start(); // Transmit Address Claimed frame
// Feed incoming CAN frames to claim.on_frame(&rx) and transmit any returned response frame.
// Call claim.tick(elapsed_ms) periodically; once 250 ms pass without losing contention:
if claim.tick(250) {
    let sa = claim.claimed_address(); // Some(0x80)
}
```

### Multi-DTC & Readiness Diagnostics (SAE J1939-73)

Parse single-frame and multi-frame BAM DM1/DM2/DM12 payloads with zero heap allocations, plus DM5 diagnostic readiness (`DiagnosticReadiness1`):

```rust
use j1939::diagnostic::{DiagnosticMessage, DiagnosticReadiness1, FailureModeIdentifier};

let dm1 = DiagnosticMessage::try_from_pdu(payload)?;
let lamps = dm1.lamps();

for dtc in dm1.active_dtcs() {
    let fmi = FailureModeIdentifier::from(dtc.fmi);
    // Access dtc.spn, fmi.description(), dtc.occurrence_count
}

let dm5 = DiagnosticReadiness1::try_from_pdu(dm5_payload)?;
```

### Transport Protocol — BAM & Peer-to-Peer RTS/CTS (SAE J1939-21)

Both `BroadcastTransport` (BAM) and `PeerTransport` (RTS/CTS/DT/EOM_ACK/Abort) default to the full 1785-byte SAE J1939-21 buffer and support const-generic sizing for SRAM-constrained MCUs, clock-agnostic timeout enforcement (`tick`), and in-place `reset()`:

```rust
use j1939::PGN;
use j1939::transport::{BroadcastTransport, PeerTransport};

// 64-byte BAM receiver on an SRAM-constrained MCU
let mut bam = BroadcastTransport::<64>::new_with_capacity(0x00, PGN::Request);
for rx_frame in incoming_frames {
    bam.from_frame(&rx_frame);
    if bam.is_complete() {
        let payload = bam.data();
        bam.reset();
    }
}
// Call periodically from your RTOS/timer tick to enforce T1 (750 ms) timeout:
let _timed_out = bam.tick(10);

// Peer-to-peer RTS/CTS sender with custom capacity and T3/T4 timeout enforcement
let mut tx = PeerTransport::<64>::try_new_sender(0x10, 0x20, PGN::VehicleIdentification, b"1M8GDM9AXKP042788*")?;
let rts = tx.rts_frame();
// Feed peer CTS/EOM_ACK/Abort frames to tx.on_frame(&frame), pull DT frames with tx.next_data_frame(),
// and call tx.tick(elapsed_ms) to emit TP.Conn_Abort on T1–T4 timeouts.
```

## CLI Example (`j1939decode`)

Decode a single 29-bit CAN ID:

```sh
$ cargo run --example j1939decode 0x0CB34A29
```

Decode an ID and payload (`<id>#<hex>`):

```sh
$ cargo run --example j1939decode 0x18FEE6EE#243412024029837D
```

Pipe `candump -L` output directly for live one-line summaries, or pass `-d` / `--decode` to decode known PGNs and reassemble multi-frame BAM transfers live:

```sh
$ candump -L can0 | cargo run --example j1939decode -- --decode
0x18FEE6EE pri=6 PGN=TimeDate(0xFEE6) SA=0xEE GE=0xE6 DATA=243412024029837D | 2026-02-16 18:52:09 UTC+00:06
0x0CF00400 pri=3 PGN=ElectronicEngineController1(0xF004) SA=0x00 GE=0x04 DATA=F07D7D801900F0FF | ...
```

## Embedded & MCU Hardening

- **`#![no_std]`, zero heap allocations, `#![deny(unsafe_code)]`**: Safe for bare-metal microcontrollers and safety-critical firmware (MSRV 1.85.0, Edition 2024).
- **Panic-free fallible APIs**: All `try_from_pdu` / `try_from_bytes` / `try_from_slice` / `encode_into` paths avoid unchecked indexing and panic-formatting bloat.
- **Zero soft-float overhead on integer SPNs**: All integer slots use exact, overflow-free integer arithmetic (no `f32`/`f64` software emulation on FPU-less MCUs such as Cortex-M0/M3 or RV32I).
- **Hostile-input & sensor-fault protection**: Float encoders treat `NaN` and `±Inf` as `PDU_NOT_AVAILABLE` (`0xFF`) and cap raw values below J1939 `OutOfRange` indicators (`0xFB00+`); ASCII ID encoders reject embedded `*` delimiter injection.
- **Compact & `const`-friendly**: `Id` is 4 bytes, `Frame` is 16 bytes, core getters/builders are `const fn`, and transport buffers support custom const-generic capacities (`BroadcastTransport<const N>`, `PeerTransport<const N>`) with SAE J1939-21 `T1`–`T4` timeouts and retransmit-storm caps (`AbortReason::MaxRetransmit`).

## Contribution

All feedback welcome. Feel free to file bugs, requests for documentation, and any other feedback to the [issue tracker][issues].

## License

J1939 is distributed under the terms of GPL-3.0.

See [LICENSE](LICENSE) for details.

[issues]: https://github.com/yorickdewid/J1939/issues
