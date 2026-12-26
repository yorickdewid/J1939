# J1939

[![Rust](https://github.com/yorickdewid/J1939/actions/workflows/rust.yml/badge.svg)](https://github.com/yorickdewid/J1939/actions/workflows/rust.yml)
[![](https://img.shields.io/crates/v/j1939.svg)](https://crates.io/crates/j1939)

A Rust crate for the SAE J1939 automotive protocol.

# Getting Started

Build a J1939 frame with PGN '_address claimed_'.

```rust
let id = j1939::IdBuilder::from_pgn(j1939::PGN::AddressClaimed)
    .priority(3)
    .sa(0x11)
    .da(0xff)
    .build();

let frame = j1939::FrameBuilder::new(id)
    .copy_from_slice(&name.to_bytes()[..])
    .build();
```

**Note** that this is just an example and not the actual '_address claimed_' frame as specified by the SAE J1939 standard.

Some common PGNs have defined data structures. For example the Time/Date PGN is fully implemented.

```rust
let timedate = j1939::spn::TimeDate {
    year: 2024,
    month: 4,
    day: 20,
    hour: 10,
    minute: 1,
    second: 58,
    local_hour_offset: Some(0),
    local_minute_offset: Some(0),
};

let id = j1939::IdBuilder::from_pgn(j1939::PGN::TimeDate)
    .sa(0x28)
    .build();

let frame = j1939::FrameBuilder::new(id)
    .copy_from_slice(&timedate.to_pdu())
    .build();
```

**Example**

```sh
$ cargo run --example j1939decode 0x0CB34A29
```

This runs a J1939 ID decoder on the ID '0x0CB34A29'. Each of the J1939 ID properties can be accessed with this crate.

```sh
$ cargo run --example j1939decode 0x18FEE6EE#243412024029837D
```

This runs a J1939 decoder on the ID '0x18FEE6EE' and the data '243412024029837D' (which is PGN TimeDate).

When invoked without an argument and stdin is piped, the decoder reads one frame per line and prints a one-line summary. The last whitespace-separated token of each line is parsed as `<id>#<data>`, so `candump -L` output works directly. Pass `-d` / `--decode` to also decode known PGNs and reassemble multi-frame BAM transfers live:

```sh
$ candump -L can0 | cargo run --example j1939decode -- --decode
0x18FEE6EE pri=6 PGN=TimeDate(0xFEE6) SA=0xEE GE=0xE6 DATA=243412024029837D | 2026-02-16 18:52:09 UTC+00:06
0x0CF00400 pri=3 PGN=ElectronicEngineController1(0xF004) SA=0x00 GE=0x04 DATA=F07D7D801900F0FF | ...
```

## Features & `no_std` (Embedded / MCU Ready)

This crate is built for automotive embedded controllers and MCUs:
- `#![no_std]` with zero heap allocations and `#![deny(unsafe_code)]`.
- Fallible, panic-free `try_from_pdu` / `try_from_bytes` / `try_from_slice` decoding with no panic-formatting bloat on fallible paths.
- Exact integer arithmetic across all integer SPN slots (zero soft-float `f32`/`f64` overhead on FPU-less MCUs) and `NaN`/`±Inf` protection on float encoders.
- Compact 16-byte `Frame`, `const fn` ID/Frame/Name construction, and const-generic transport buffers (`BroadcastTransport<const N>`, `PeerTransport<const N>`) with SAE J1939-21 timeout clocks (`tick`), retransmit caps, and in-place `reset()`.

Optional Cargo features:
- `chrono` (enabled by default): `chrono::DateTime` / `NaiveDateTime` conversions for `TimeDate`.
- `serde`: `Serialize` / `Deserialize` derives (compatible with `no_std`, enforcing `Id`/`Frame` invariants on deserialization).

# Contribution

All feedback welcome. Feel free to file bugs, requests for documentation and
any other feedback to the [issue tracker][issues].

# License

J1939 is distributed under the terms of GPL-3.0.

See [LICENSE](LICENSE) for details.

[issues]: https://github.com/yorickdewid/J1939/issues
