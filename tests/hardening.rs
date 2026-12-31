use core::mem::size_of;

use j1939::diagnostic::{DiagnosticMessage, DiagnosticTroubleCode, Message1};
use j1939::protocol;
use j1939::spn::{
    AcknowledgmentMessage, AmbientConditionsMessage, CabIlluminationMessage,
    ComponentIdentificationMessage, CruiseControlVehicleSpeedMessage, DashDisplayMessage,
    ECUHistoryMessage, ElectronicBrakeController1Message, ElectronicEngineController1Message,
    ElectronicEngineController2Message, ElectronicEngineController3Message,
    ElectronicTransmissionController1Message, ElectronicTransmissionController2Message,
    EngineFluidLevelPressure1Message, EngineFluidLevelPressure2Message,
    EngineHoursRevolutionsMessage, EngineTemperature1Message, FanDriveMessage,
    FuelConsumptionMessage, FuelEconomyMessage, HighResolutionVehicleDistanceMessage,
    InletExhaustConditions1Message, PowerTakeoffInformationMessage, ResetMessage, ShutdownMessage,
    SoftwareIdentificationMessage, TachographMessage, TankInformation1Message, TimeDate,
    TorqueSpeedControl1Message, VehicleDistanceMessage, VehicleElectricalPowerMessage,
    VehicleIdentificationMessage, VehiclePositionMessage,
};
use j1939::transport::{
    AbortReason, BroadcastTransport, ConnectionManagementMessage, PeerTransport,
    PeerTransportState, TIMEOUT_T1_MS, TIMEOUT_T2_MS, TIMEOUT_T3_MS, TIMEOUT_T4_MS,
};
use j1939::{
    DecodeError, Frame, FrameBuilder, ID_BIT_MASK, Id, IdBuilder, Name, PDU_NOT_AVAILABLE, PGN,
};

struct XorShift64(u64);

impl XorShift64 {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn fill(&mut self, buf: &mut [u8]) {
        for b in buf.iter_mut() {
            #[allow(clippy::cast_possible_truncation)]
            {
                *b = self.next_u64() as u8;
            }
        }
    }
}

fn cm_frame(sa: u8, da: u8, cm: ConnectionManagementMessage) -> Frame {
    FrameBuilder::new(
        IdBuilder::from_pgn(PGN::TransportProtocolConnectionManagement)
            .priority(7)
            .sa(sa)
            .da(da)
            .build(),
    )
    .copy_from_slice(&cm.to_pdu())
    .build()
}

fn dt_frame(sa: u8, da: u8, payload: &[u8]) -> Frame {
    FrameBuilder::new(
        IdBuilder::from_pgn(PGN::TransportProtocolDataTransfer)
            .priority(7)
            .sa(sa)
            .da(da)
            .build(),
    )
    .copy_from_slice(payload)
    .build()
}

#[test]
fn mcu_memory_footprint_and_const_evaluation() {
    // Compile-time const construction (zero runtime overhead in .rodata flash)
    const ENGINE_ID: Id = IdBuilder::from_pgn_raw(61_444).priority(3).sa(0x00).build();
    const CONST_FRAME: Frame = Frame::new(ENGINE_ID, [0xFF; 8]);
    const NULL_ID: Id = Id::new(0x18EE_FFFE);
    const GLOBAL_SA_ID: Id = Id::new(0x18EE_FFFF);
    const CONST_NAME: Name = Name::from_u64(0x1234_5678_9ABC_DEF0);
    const NAME_BYTES: [u8; 8] = CONST_NAME.to_bytes();

    // Compact memory footprint suitable for CAN ring buffers in MCU SRAM
    assert_eq!(size_of::<Id>(), 4);
    assert_eq!(size_of::<Frame>(), 16);
    assert!(size_of::<BroadcastTransport<64>>() < 256);
    assert!(size_of::<PeerTransport<64>>() < 256);

    assert_eq!(ENGINE_ID.as_raw(), 0x0CF0_0400);
    assert_eq!(ENGINE_ID.priority(), 3);
    assert_eq!(ENGINE_ID.pgn_raw(), 61_444);
    assert_eq!(CONST_FRAME.len(), 8);
    assert!(NULL_ID.is_null_source());
    assert!(!NULL_ID.is_global_source());
    assert!(GLOBAL_SA_ID.is_global_source());
    assert_eq!(Name::try_from_bytes(&NAME_BYTES), Ok(CONST_NAME));
}

#[test]
fn frame_and_id_invariants_and_fallible_constructors() {
    assert_eq!(Id::try_new(ID_BIT_MASK), Ok(Id::new(ID_BIT_MASK)));
    assert_eq!(Id::try_new(ID_BIT_MASK + 1), Err(DecodeError::InvalidData));
    assert_eq!(Id::try_new(u32::MAX), Err(DecodeError::InvalidData));

    let id = Id::new(0x0CF0_0400);
    let ok_frame = Frame::try_from_slice(id, &[1, 2, 3]).expect("valid 3-byte frame");
    assert_eq!(ok_frame.pdu(), &[1, 2, 3]);
    assert_eq!(
        Frame::try_from_slice(id, &[0; 9]),
        Err(DecodeError::InvalidLength {
            expected: 8,
            actual: 9,
        })
    );

    // FrameBuilder::copy_from_slice must clear stale tail bytes to 0xFF
    let reused = FrameBuilder::new(id)
        .copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8])
        .copy_from_slice(&[0xAA, 0xBB])
        .set_len(8)
        .build();
    assert_eq!(
        reused.pdu(),
        &[0xAA, 0xBB, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]
    );

    // SAE J1939-81 Cannot Claim Address helper
    let name = Name::from_u64(0x0102_0304_0506_0708);
    let cannot_claim = protocol::cannot_claim_address(&name);
    assert_eq!(cannot_claim.id().pgn(), PGN::AddressClaimed);
    assert!(cannot_claim.id().is_null_source());
    assert!(cannot_claim.id().is_broadcast());
    assert_eq!(cannot_claim.pdu(), &name.to_bytes());
}

#[test]
fn float_encoders_reject_nan_and_infinity() {
    for bad64 in [f64::NAN, -f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let vp = VehiclePositionMessage {
            latitude: Some(bad64),
            longitude: Some(bad64),
        };
        assert_eq!(vp.to_pdu(), [PDU_NOT_AVAILABLE; 8]);
        let decoded = VehiclePositionMessage::try_from_pdu(&vp.to_pdu()).expect("decode VP");
        assert_eq!(decoded.latitude, None);
        assert_eq!(decoded.longitude, None);
    }

    for bad32 in [f32::NAN, -f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let fe = FuelEconomyMessage {
            fuel_rate: Some(bad32),
            instantaneous_fuel_economy: Some(bad32),
            average_fuel_economy: Some(bad32),
            throttle_position: None,
        };
        assert_eq!(fe.to_pdu(), [PDU_NOT_AVAILABLE; 8]);

        let etc2 = ElectronicTransmissionController2Message {
            selected_gear: None,
            actual_gear_ratio: Some(bad32),
            current_gear: None,
            requested_range: [PDU_NOT_AVAILABLE; 2],
            current_range: [PDU_NOT_AVAILABLE; 2],
        };
        assert_eq!(etc2.to_pdu(), [PDU_NOT_AVAILABLE; 8]);
    }

    // Extreme finite floats must clamp cleanly inside valid J1939 ranges (never producing 0xFF)
    let vp_extreme = VehiclePositionMessage {
        latitude: Some(f64::MAX),
        longitude: Some(f64::MIN),
    };
    let vp_dec = VehiclePositionMessage::try_from_pdu(&vp_extreme.to_pdu()).expect("decode VP");
    assert!(vp_dec.latitude.is_some());
    assert!(vp_dec.longitude.is_some());

    let fe_extreme = FuelEconomyMessage {
        fuel_rate: Some(f32::MAX),
        instantaneous_fuel_economy: Some(f32::MIN),
        average_fuel_economy: Some(f32::MAX),
        throttle_position: Some(u8::MAX),
    };
    let fe_dec = FuelEconomyMessage::try_from_pdu(&fe_extreme.to_pdu()).expect("decode FE");
    assert!(fe_dec.fuel_rate.is_some());
    assert!(fe_dec.instantaneous_fuel_economy.is_some());
    assert!(fe_dec.average_fuel_economy.is_some());
    assert_eq!(fe_dec.throttle_position, Some(100));
}

#[test]
fn ascii_id_encoders_reject_delimiter_injection() {
    let mut buf = [0u8; 64];

    let bad_vin = VehicleIdentificationMessage { vin: "1M8GDM*BAD" };
    assert_eq!(bad_vin.encode_into(&mut buf), Err(DecodeError::InvalidData));

    let bad_component = ComponentIdentificationMessage {
        make: "MAKE",
        model: "MOD*EL",
        serial_number: "SN1",
        unit_number: "U1",
    };
    assert_eq!(
        bad_component.encode_into(&mut buf),
        Err(DecodeError::InvalidData)
    );

    assert_eq!(
        SoftwareIdentificationMessage::encode_into(&["OK", "BAD*FIELD"], &mut buf),
        Err(DecodeError::InvalidData)
    );
}

fn hammer_powertrain_decoders(pdu: &[u8]) {
    if let Ok(m) = TimeDate::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = ElectronicEngineController1Message::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = ElectronicEngineController2Message::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = ElectronicEngineController3Message::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = TorqueSpeedControl1Message::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = AmbientConditionsMessage::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = VehiclePositionMessage::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = FuelEconomyMessage::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = EngineFluidLevelPressure1Message::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = FuelConsumptionMessage::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = VehicleDistanceMessage::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = ECUHistoryMessage::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = HighResolutionVehicleDistanceMessage::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = TachographMessage::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
}

fn hammer_all_decoders(pdu: &[u8]) {
    hammer_powertrain_decoders(pdu);
    if let Ok(m) = CabIlluminationMessage::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = FanDriveMessage::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = ShutdownMessage::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = PowerTakeoffInformationMessage::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = EngineTemperature1Message::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = InletExhaustConditions1Message::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = ElectronicBrakeController1Message::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = TankInformation1Message::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = VehicleElectricalPowerMessage::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = EngineFluidLevelPressure2Message::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = ResetMessage::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = AcknowledgmentMessage::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = CruiseControlVehicleSpeedMessage::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = DashDisplayMessage::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = EngineHoursRevolutionsMessage::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = ElectronicTransmissionController1Message::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = ElectronicTransmissionController2Message::try_from_pdu(pdu) {
        let _ = m.to_pdu();
    }
    let _ = VehicleIdentificationMessage::try_from_pdu(pdu);
    let _ = ComponentIdentificationMessage::try_from_pdu(pdu);
    if let Ok(s) = SoftwareIdentificationMessage::try_from_pdu(pdu) {
        let _ = s.fields().count();
    }
    let _ = Name::try_from_bytes(pdu);
    let _ = protocol::try_request_from_pdu(pdu);
    let _ = ConnectionManagementMessage::try_from_pdu(pdu);
    let _ = Message1::try_from_pdu(pdu);
    let _ = DiagnosticTroubleCode::try_from_bytes(pdu);
    if let Ok(dm) = DiagnosticMessage::try_from_pdu(pdu) {
        let _ = dm.lamps();
        let _ = dm.active_dtcs().count();
    }
}

#[test]
fn adversarial_fuzz_all_decoders_never_panic() {
    // 1. All boundary byte fills across lengths 0..=16
    for fill in [
        0x00, 0x01, 0x2A, 0x55, 0x7F, 0x80, 0xAA, 0xFA, 0xFB, 0xFC, 0xFD, 0xFE, 0xFF,
    ] {
        let buf = [fill; 16];
        for len in 0..=16 {
            hammer_all_decoders(&buf[..len]);
        }
    }

    // 2. 2,048 deterministic pseudo-random payloads across lengths 0..=16
    let mut rng = XorShift64(0xDEAD_BEEF_CAFE_BABEu64);
    let mut buf = [0u8; 16];
    for i in 0..2048usize {
        rng.fill(&mut buf);
        let len = i % 17;
        hammer_all_decoders(&buf[..len]);
    }
}

#[test]
fn bam_hostile_bus_custom_capacity_and_timeout() {
    // Custom small SRAM buffer (64 bytes)
    let mut rx = BroadcastTransport::<64>::new_with_capacity(0x10, PGN::Request);
    assert_eq!(rx.capacity(), 64);

    // try_with_data rejects oversized payload instead of truncating
    assert_eq!(
        BroadcastTransport::<16>::new_with_capacity(0x10, PGN::VehicleIdentification)
            .try_with_data(&[0x41; 17])
            .err(),
        Some(DecodeError::BufferTooSmall {
            required: 17,
            available: 16,
        })
    );

    // Reject BAM with mismatched packet count (20 bytes requires 3 packets, not 1)
    let bad_count = cm_frame(
        0x10,
        0xFF,
        ConnectionManagementMessage::BroadcastAnnounceMessage {
            message_size: 20,
            total_packets: 1,
            pgn: PGN::VehicleIdentification,
        },
    );
    rx.from_frame(&bad_count);
    assert!(!rx.is_in_progress());
    assert!(!rx.is_complete());

    // Reject BAM exceeding buffer capacity (65 > 64)
    let too_big = cm_frame(
        0x10,
        0xFF,
        ConnectionManagementMessage::BroadcastAnnounceMessage {
            message_size: 65,
            total_packets: 10,
            pgn: PGN::VehicleIdentification,
        },
    );
    rx.from_frame(&too_big);
    assert!(!rx.is_in_progress());

    // Valid 14-byte BAM (2 packets)
    let valid_bam = cm_frame(
        0x10,
        0xFF,
        ConnectionManagementMessage::BroadcastAnnounceMessage {
            message_size: 14,
            total_packets: 2,
            pgn: PGN::VehicleIdentification,
        },
    );
    rx.from_frame(&valid_bam);
    assert!(rx.is_in_progress());

    // Truncated DT packet 1 (only 4 data bytes instead of 7) must be rejected
    rx.from_frame(&dt_frame(0x10, 0xFF, &[1, 0x41, 0x42, 0x43, 0x44]));
    assert_eq!(rx.len(), 0);

    // Valid packet 1 resets the T1 timer
    assert!(!rx.tick(TIMEOUT_T1_MS - 1));
    rx.from_frame(&dt_frame(0x10, 0xFF, &[1, 1, 2, 3, 4, 5, 6, 7]));
    assert_eq!(rx.len(), 7);
    assert!(!rx.tick(TIMEOUT_T1_MS - 1));
    assert!(rx.is_in_progress());

    // Exceeding T1 timeout (including huge u32::MAX delta) discards partial session cleanly
    assert!(rx.tick(u32::MAX));
    assert!(rx.has_timed_out());
    assert!(!rx.is_in_progress());
    assert!(!rx.is_complete());
    assert_eq!(rx.len(), 0);

    // Stray DT after timeout must be ignored
    rx.from_frame(&dt_frame(0x10, 0xFF, &[2, 8, 9, 10, 11, 12, 13, 14]));
    assert_eq!(rx.len(), 0);

    // Reset and complete a clean transfer in the same buffer
    rx.reset();
    assert!(!rx.has_timed_out());
    let tx = BroadcastTransport::<64>::new_with_capacity(0x10, PGN::VehicleIdentification)
        .try_with_data(b"1M8GDM9AXKP042788*")
        .expect("fits in 64 bytes");
    for frame in tx {
        rx.from_frame(&frame);
    }
    assert!(rx.is_complete());
    assert_eq!(rx.data(), b"1M8GDM9AXKP042788*");
}

#[test]
fn peer_transport_hostile_bus_timeouts_retransmit_and_reset() {
    // 1. try_new_sender validates empty & oversized payloads
    assert_eq!(
        PeerTransport::<32>::try_new_sender(0x10, 0x20, PGN::VehicleIdentification, &[]).err(),
        Some(DecodeError::InvalidLength {
            expected: 1,
            actual: 0,
        })
    );
    assert_eq!(
        PeerTransport::<32>::try_new_sender(0x10, 0x20, PGN::VehicleIdentification, &[0x55; 33])
            .err(),
        Some(DecodeError::BufferTooSmall {
            required: 33,
            available: 32,
        })
    );

    // 2. Receiver rejects mismatched RTS packet count, duplicate RTS, and truncated DT
    let mut rx = PeerTransport::<32>::new_receiver_with_capacity(0x20, 0x10);
    let bad_rts = cm_frame(
        0x10,
        0x20,
        ConnectionManagementMessage::RequestToSend {
            message_size: 20,
            total_packets: 1,
            max_packets_per_cts: 1,
            pgn: PGN::VehicleIdentification,
        },
    );
    let _ = rx.on_frame(&bad_rts).expect("abort mismatched RTS");
    assert_eq!(
        rx.state(),
        PeerTransportState::Aborted(AbortReason::TotalSizeTooLarge)
    );

    rx.reset();
    let valid_rts = cm_frame(
        0x10,
        0x20,
        ConnectionManagementMessage::RequestToSend {
            message_size: 14,
            total_packets: 2,
            max_packets_per_cts: 2,
            pgn: PGN::VehicleIdentification,
        },
    );
    let _ = rx.on_frame(&valid_rts).expect("CTS");
    // Second RTS while active -> AlreadyInSession abort
    let _ = rx.on_frame(&valid_rts).expect("AlreadyInSession abort");
    assert_eq!(
        rx.state(),
        PeerTransportState::Aborted(AbortReason::AlreadyInSession)
    );

    // Truncated DT -> BadSequence abort
    rx.reset();
    let _ = rx.on_frame(&valid_rts).expect("CTS");
    let _ = rx
        .on_frame(&dt_frame(0x10, 0x20, &[1, 0xAA, 0xBB]))
        .expect("truncated DT abort");
    assert_eq!(
        rx.state(),
        PeerTransportState::Aborted(AbortReason::BadSequence)
    );

    // 3. Receiver T2 (before first DT) and T1 (between DTs) timeouts
    rx.reset();
    let _ = rx.on_frame(&valid_rts).expect("CTS");
    assert!(rx.tick(TIMEOUT_T2_MS - 1).is_none());
    let _ = rx.tick(1).expect("T2 timeout abort");
    assert_eq!(
        rx.state(),
        PeerTransportState::Aborted(AbortReason::Timeout)
    );

    rx.reset();
    let _ = rx.on_frame(&valid_rts).expect("CTS");
    assert!(
        rx.on_frame(&dt_frame(0x10, 0x20, &[1, 1, 2, 3, 4, 5, 6, 7]))
            .is_none()
    );
    assert!(rx.tick(TIMEOUT_T1_MS - 1).is_none());
    let _ = rx.tick(1).expect("T1 timeout abort");
    assert_eq!(
        rx.state(),
        PeerTransportState::Aborted(AbortReason::Timeout)
    );
}

#[test]
fn peer_transport_sender_timeouts_retransmit_and_reset() {
    // Sender T3 timeout, T4 hold timeout, and MaxRetransmit cap
    let mut tx =
        PeerTransport::<32>::try_new_sender(0x10, 0x20, PGN::VehicleIdentification, &[0x42; 14])
            .expect("valid sender")
            .with_max_retransmits(2);
    let _ = tx.rts_frame();
    assert!(tx.tick(TIMEOUT_T3_MS - 1).is_none());
    let _ = tx.tick(1).expect("T3 timeout abort");
    assert_eq!(
        tx.state(),
        PeerTransportState::Aborted(AbortReason::Timeout)
    );

    // Reset and test T4 hold timeout
    tx.reset();
    let _ = tx.rts_frame();
    let hold = cm_frame(
        0x20,
        0x10,
        ConnectionManagementMessage::ClearToSend {
            packets_to_send: 0,
            next_packet_number: 0xFF,
            pgn: PGN::VehicleIdentification,
        },
    );
    assert!(tx.on_frame(&hold).is_none());
    assert!(tx.tick(TIMEOUT_T4_MS - 1).is_none());
    let _ = tx.tick(1).expect("T4 timeout abort");
    assert_eq!(
        tx.state(),
        PeerTransportState::Aborted(AbortReason::Timeout)
    );

    // Reset and test MaxRetransmit storm protection (cap = 2 -> 3rd retransmit aborts)
    tx.reset();
    let _ = tx.rts_frame();
    let cts_seq1 = cm_frame(
        0x20,
        0x10,
        ConnectionManagementMessage::ClearToSend {
            packets_to_send: 1,
            next_packet_number: 1,
            pgn: PGN::VehicleIdentification,
        },
    );
    // Initial transmission of packet 1
    assert!(tx.on_frame(&cts_seq1).is_none());
    assert!(tx.next_data_frame().is_some());
    // Retransmit #1 and #2 allowed
    for _ in 0..2 {
        assert!(tx.on_frame(&cts_seq1).is_none());
        assert!(tx.next_data_frame().is_some());
    }
    // Retransmit #3 exceeds cap -> MaxRetransmit abort
    let _ = tx.on_frame(&cts_seq1).expect("MaxRetransmit abort");
    assert_eq!(
        tx.state(),
        PeerTransportState::Aborted(AbortReason::MaxRetransmit)
    );
}

#[test]
fn peer_transport_completes_255_packet_and_254_packet_transfers() {
    use j1939::transport::DATA_MAX_LENGTH;

    for payload_len in [254 * 7, DATA_MAX_LENGTH] {
        let payload: Vec<u8> = (0..payload_len)
            .map(|i| u8::try_from(i % 251).unwrap_or(0))
            .collect();
        let mut sender = PeerTransport::new_sender(0x10, 0x20, PGN::ProprietaryA, &payload)
            .with_max_packets_per_cts(255);
        let mut receiver = PeerTransport::new_receiver(0x20, 0x10).with_max_packets_per_cts(255);

        let rts = sender.rts_frame();
        let mut reply = receiver.on_frame(&rts);
        let mut completed = false;

        for _ in 0..20 {
            if let Some(cm) = reply.take() {
                if let Some(abort) = sender.on_frame(&cm) {
                    receiver.on_frame(&abort);
                    break;
                }
            }
            while let Some(dt) = sender.next_data_frame() {
                if let Some(cm) = receiver.on_frame(&dt) {
                    reply = Some(cm);
                    break;
                }
            }
            if sender.is_complete() && receiver.is_complete() {
                completed = true;
                break;
            }
        }

        assert!(
            completed,
            "transfer of {payload_len} bytes did not complete"
        );
        assert_eq!(sender.state(), PeerTransportState::Completed);
        assert_eq!(receiver.state(), PeerTransportState::Completed);
        assert_eq!(receiver.data(), payload.as_slice());
    }
}

#[test]
fn peer_transport_asymmetric_cts_window_completes() {
    let payload: Vec<u8> = (0..70u8).collect(); // 10 packets
    let mut sender = PeerTransport::new_sender(0x10, 0x20, PGN::ProprietaryA, &payload)
        .with_max_packets_per_cts(3);
    // Receiver has larger default CTS window (255) than sender (3).
    let mut receiver = PeerTransport::new_receiver(0x20, 0x10);

    let rts = sender.rts_frame();
    let mut reply = receiver.on_frame(&rts);
    let mut completed = false;

    for _ in 0..20 {
        if let Some(cm) = reply.take()
            && let Some(abort) = sender.on_frame(&cm)
        {
            receiver.on_frame(&abort);
            break;
        }
        while let Some(dt) = sender.next_data_frame() {
            if let Some(cm) = receiver.on_frame(&dt) {
                reply = Some(cm);
                break;
            }
        }
        if sender.is_complete() && receiver.is_complete() {
            completed = true;
            break;
        }
    }

    assert!(completed, "asymmetric CTS window transfer stalled");
    assert_eq!(sender.state(), PeerTransportState::Completed);
    assert_eq!(receiver.state(), PeerTransportState::Completed);
    assert_eq!(receiver.data(), payload.as_slice());
}

#[test]
fn peer_transport_max_retransmits_u8_max_aborts() {
    let mut tx =
        PeerTransport::<32>::try_new_sender(0x10, 0x20, PGN::VehicleIdentification, &[0x42; 14])
            .expect("valid sender")
            .with_max_retransmits(u8::MAX);
    let _ = tx.rts_frame();

    let cts = cm_frame(
        0x20,
        0x10,
        ConnectionManagementMessage::ClearToSend {
            packets_to_send: 1,
            next_packet_number: 1,
            pgn: PGN::VehicleIdentification,
        },
    );

    // Initial transmission of packet 1
    assert!(tx.on_frame(&cts).is_none());
    assert!(tx.next_data_frame().is_some());

    // 255 retransmissions allowed
    for _ in 0..usize::from(u8::MAX) {
        assert!(tx.on_frame(&cts).is_none());
        assert!(tx.next_data_frame().is_some());
    }

    // 256th retransmission must abort rather than saturate forever
    let _ = tx.on_frame(&cts).expect("MaxRetransmit abort");
    assert_eq!(
        tx.state(),
        PeerTransportState::Aborted(AbortReason::MaxRetransmit)
    );
}

#[test]
fn frame_and_name_eq_hash_ord_invariants() {
    use core::cmp::Ordering;
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    fn hash_of<T: Hash>(value: &T) -> u64 {
        let mut hasher = DefaultHasher::new();
        value.hash(&mut hasher);
        hasher.finish()
    }

    let id = Id::new(0x18EA_FF00);
    let trimmed = FrameBuilder::new(id)
        .copy_from_slice(&[1, 2, 3, 4])
        .set_len(2)
        .build();
    let short = FrameBuilder::new(id).copy_from_slice(&[1, 2]).build();
    assert_eq!(trimmed, short);
    assert_eq!(hash_of(&trimmed), hash_of(&short));

    // Expanding back after set_len(2) must not resurrect stale bytes [3, 4]
    let expanded = FrameBuilder::new(id)
        .copy_from_slice(&[1, 2, 3, 4])
        .set_len(2)
        .set_len(4)
        .build();
    assert_eq!(
        expanded.pdu(),
        &[1, 2, PDU_NOT_AVAILABLE, PDU_NOT_AVAILABLE]
    );

    // Name Eq, Hash, and Ord must agree even with unmasked upper bits
    let canonical = Name::from_u64(0);
    let unmasked = Name {
        identity_number: 1 << 21,
        manufacturer_code: 1 << 11,
        function_instance: 1 << 5,
        ecu_instance: 1 << 3,
        function: 0,
        vehicle_system: 1 << 7,
        vehicle_system_instance: 1 << 4,
        industry_group: 1 << 3,
        arbitrary_address: false,
    };
    assert_eq!(canonical.cmp(&unmasked), Ordering::Equal);
    assert_eq!(canonical, unmasked);
    assert_eq!(hash_of(&canonical), hash_of(&unmasked));
}

#[test]
fn spn_regression_fixes_roundtrip_and_edge_cases() {
    use j1939::spn::EngineTorqueMode;

    // EngineTorqueMode::Other must not encode as 0b1111 (Not Available)
    let eec1 = ElectronicEngineController1Message {
        engine_torque_mode: Some(EngineTorqueMode::Other),
        driver_demand: Some(50),
        actual_engine: Some(45),
        rpm: Some(1200),
        source_addr: Some(0x00),
        starter_mode: None,
    };
    let eec1_dec =
        ElectronicEngineController1Message::try_from_pdu(&eec1.to_pdu()).expect("decode EEC1");
    assert_eq!(eec1_dec.engine_torque_mode, Some(EngineTorqueMode::Other));

    // Every percentage 0..=100 (including odd percentages) must round-trip losslessly
    for pct in 0..=100u8 {
        let cab = CabIlluminationMessage {
            illumination_brightness_percent: Some(pct),
        };
        let dec = CabIlluminationMessage::try_from_pdu(&cab.to_pdu()).expect("decode CL");
        assert_eq!(dec.illumination_brightness_percent, Some(pct));
    }

    // EEC2 percent load supports full SAE J1939-71 SPN 92 range 0..=250%
    let eec2 = ElectronicEngineController2Message {
        accelerator_pedal1_low_idle_switch: None,
        accelerator_pedal_kickdown_switch: None,
        road_speed_limit_status: None,
        accelerator_pedal_position1: Some(75),
        percent_load_at_current_speed: Some(180),
        remote_accelerator_pedal_position: Some(99),
    };
    let eec2_dec =
        ElectronicEngineController2Message::try_from_pdu(&eec2.to_pdu()).expect("decode EEC2");
    assert_eq!(eec2_dec.accelerator_pedal_position1, Some(75));
    assert_eq!(eec2_dec.percent_load_at_current_speed, Some(180));
    assert_eq!(eec2_dec.remote_accelerator_pedal_position, Some(99));

    // TimeDate::to_pdu clamps out-of-range fields inside valid J1939 bytes (never 0xFB..=0xFF)
    let td = TimeDate {
        year: 3000,
        month: 99,
        day: 99,
        hour: 99,
        minute: 99,
        second: 99,
        local_minute_offset: None,
        local_hour_offset: None,
    };
    let td_pdu = td.to_pdu();
    for &b in &td_pdu[..6] {
        assert!(
            b <= 0xFA,
            "TimeDate byte {b:#X} leaked into indicator range"
        );
    }

    // FanDriveMessage Display must show None when state is unavailable
    let fd = FanDriveMessage {
        estimated_percent_fan_speed: None,
        fan_drive_state: None,
        fan_speed: None,
    };
    assert!(fd.to_string().contains("Fan drive state: None"));

    // CI ignores non-UTF-8 garbage after the 4th '*' delimiter
    let ci_pdu = b"CMMNS*ISX15*SN1*U1*\xFF\x00\xFE";
    let ci = ComponentIdentificationMessage::try_from_pdu(ci_pdu).expect("decode CI");
    assert_eq!(ci.make, "CMMNS");
    assert_eq!(ci.model, "ISX15");
    assert_eq!(ci.serial_number, "SN1");
    assert_eq!(ci.unit_number, "U1");

    // SOFT does not produce a phantom trailing empty field when count > present or 0xFF
    let soft_over = SoftwareIdentificationMessage::try_from_pdu(b"\x03SW1*SW2*").expect("SOFT");
    let fields_over: Vec<&str> = soft_over.fields().collect();
    assert_eq!(fields_over, vec!["SW1", "SW2"]);

    let soft_na = SoftwareIdentificationMessage::try_from_pdu(b"\xFFSW1*").expect("SOFT N/A");
    let fields_na: Vec<&str> = soft_na.fields().collect();
    assert_eq!(fields_na, vec!["SW1"]);

    // Genuine empty fields are preserved
    let soft_empty = SoftwareIdentificationMessage::try_from_pdu(b"\x01*").expect("SOFT empty");
    let fields_empty: Vec<&str> = soft_empty.fields().collect();
    assert_eq!(fields_empty, vec![""]);
}

#[test]
fn multi_ecu_address_claim_bus_arbitration_and_saturation() {
    use j1939::{AddressClaimManager, AddressClaimState, NameBuilder};

    let name_high_prio = NameBuilder::default()
        .identity_number(10)
        .manufacturer_code(1)
        .arbitrary_address(false)
        .build();
    let name_mid_prio = NameBuilder::default()
        .identity_number(20)
        .manufacturer_code(1)
        .arbitrary_address(true)
        .build();
    let name_fixed_low_prio = NameBuilder::default()
        .identity_number(30)
        .manufacturer_code(1)
        .arbitrary_address(false)
        .build();

    let mut ecus = [
        AddressClaimManager::new(name_high_prio, 0x80),
        AddressClaimManager::new(name_mid_prio, 0x80),
        AddressClaimManager::new(name_fixed_low_prio, 0x80),
    ];

    // All three ECUs broadcast their initial claim on the shared virtual bus
    let mut bus: Vec<Frame> = ecus.iter_mut().map(AddressClaimManager::start).collect();
    let mut idx = 0;
    while idx < bus.len() {
        let frame = bus[idx];
        for ecu in &mut ecus {
            // Skip self-originated frames with identical NAME
            if frame.pdu() == ecu.name().to_bytes() {
                continue;
            }
            if let Some(reply) = ecu.on_frame(&frame) {
                bus.push(reply);
            }
        }
        idx += 1;
        assert!(bus.len() < 32, "address claim arbitration did not converge");
    }

    // Advance timer (including u32::MAX saturation check)
    assert!(ecus[0].tick(u32::MAX));
    assert!(ecus[1].tick(250));
    assert!(!ecus[2].tick(250));

    assert_eq!(ecus[0].claimed_address(), Some(0x80));
    assert_eq!(ecus[1].claimed_address(), Some(0x81));
    assert_eq!(ecus[2].state(), AddressClaimState::CannotClaim);
    assert_eq!(ecus[2].claimed_address(), None);

    // Malformed / short AddressClaimed frame must be ignored without panicking
    let short_ac = FrameBuilder::new(
        IdBuilder::from_pgn(PGN::AddressClaimed)
            .sa(0x80)
            .da(0xFF)
            .build(),
    )
    .copy_from_slice(&[0x01, 0x02])
    .build();
    assert!(ecus[0].on_frame(&short_ac).is_none());
    assert_eq!(ecus[0].claimed_address(), Some(0x80));
}

#[test]
fn new_pgns_const_eval_clamping_and_ecuid_edge_cases() {
    use j1939::slots::precision;
    use j1939::spn::{ECUIdentificationMessage, WheelSpeedInformationMessage};
    use j1939::{AddressClaimManager, Signal};

    // Const evaluation of lossless fixed-point precision decoders
    const CONST_RPM: Signal<u32> = precision::rotational_velocity_milli_rpm([0x00, 0x3E]);
    const CONST_TEMP: Signal<i32> = precision::temperature_milli_c([0x00, 0x25]);
    const CONST_VOLT: Signal<u32> = precision::voltage_milli_v([0xE0, 0x01]);
    const CONST_ALT: Signal<i32> = precision::altitude_mm([0x20, 0x4E]);
    assert!(CONST_RPM.is_valid());
    assert!(CONST_TEMP.is_valid());
    assert!(CONST_VOLT.is_valid());
    assert!(CONST_ALT.is_valid());
    assert!(size_of::<AddressClaimManager>() <= 48);

    // EBC2 rejects NaN/Inf and clamps out-of-range finite wheel speeds cleanly
    for bad in [f32::NAN, -f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let ebc2 = WheelSpeedInformationMessage {
            front_axle_speed: None,
            relative_speed_front_left: Some(bad),
            relative_speed_front_right: Some(bad),
            relative_speed_rear1_left: Some(bad),
            relative_speed_rear1_right: Some(bad),
            relative_speed_rear2_left: Some(bad),
            relative_speed_rear2_right: Some(bad),
        };
        assert_eq!(ebc2.to_pdu(), [PDU_NOT_AVAILABLE; 8]);
    }
    let ebc2_extreme = WheelSpeedInformationMessage {
        front_axle_speed: Some(u16::MAX),
        relative_speed_front_left: Some(999.0),
        relative_speed_front_right: Some(-999.0),
        relative_speed_rear1_left: Some(0.0),
        relative_speed_rear1_right: None,
        relative_speed_rear2_left: None,
        relative_speed_rear2_right: None,
    };
    let ebc2_dec =
        WheelSpeedInformationMessage::try_from_pdu(&ebc2_extreme.to_pdu()).expect("decode EBC2");
    assert_eq!(ebc2_dec.front_axle_speed, Some(250));
    assert_eq!(ebc2_dec.relative_speed_front_left, Some(7.8125));
    assert_eq!(ebc2_dec.relative_speed_front_right, Some(-7.8125));

    // ECUID rejects invalid UTF-8 and ignores trailing garbage after the 5th '*'
    assert_eq!(
        ECUIdentificationMessage::try_from_pdu(b"\xFF\xFE*SN*LOC*TYPE*MFR*"),
        Err(DecodeError::InvalidData)
    );
    let ecuid = ECUIdentificationMessage::try_from_pdu(b"PN1*SN2*LOC3*T4*M5*\xFF\xFE\x00")
        .expect("decode ECUID with trailing padding");
    assert_eq!(ecuid.part_number, "PN1");
    assert_eq!(ecuid.manufacturer_name, "M5");
    assert_ne!(ecuid.to_string(), "");
}

#[test]
fn new_pgns_randomized_panic_freedom_and_display() {
    use j1939::diagnostic::DiagnosticReadiness1;
    use j1939::spn::{
        BrakesMessage, ElectronicRetarderController1Message, HighResolutionFuelConsumptionMessage,
        IdleOperationMessage, ServiceInformationMessage, VehicleWeightMessage,
        WaterInFuelIndicatorMessage, WheelSpeedInformationMessage,
    };

    let mut rng = XorShift64(0xCAFE_BABE_1234_5678);
    let mut buf = [0u8; 32];
    for len in 0..=32 {
        rng.fill(&mut buf[..len]);
        let slice = &buf[..len];
        if let Ok(m) = IdleOperationMessage::try_from_pdu(slice) {
            let _ = m.to_pdu();
            assert_ne!(m.to_string(), "");
        }
        if let Ok(m) = BrakesMessage::try_from_pdu(slice) {
            let _ = m.to_pdu();
            assert_ne!(m.to_string(), "");
        }
        if let Ok(m) = WaterInFuelIndicatorMessage::try_from_pdu(slice) {
            let _ = m.to_pdu();
            assert_ne!(m.to_string(), "");
        }
        if let Ok(m) = VehicleWeightMessage::try_from_pdu(slice) {
            let _ = m.to_pdu();
            assert_ne!(m.to_string(), "");
        }
        if let Ok(m) = ElectronicRetarderController1Message::try_from_pdu(slice) {
            let _ = m.to_pdu();
            assert_ne!(m.to_string(), "");
        }
        if let Ok(m) = WheelSpeedInformationMessage::try_from_pdu(slice) {
            let _ = m.to_pdu();
            assert_ne!(m.to_string(), "");
        }
        if let Ok(m) = ServiceInformationMessage::try_from_pdu(slice) {
            let _ = m.to_pdu();
            assert_ne!(m.to_string(), "");
        }
        if let Ok(m) = HighResolutionFuelConsumptionMessage::try_from_pdu(slice) {
            let _ = m.to_pdu();
            assert_ne!(m.to_string(), "");
        }
        if let Ok(m) = DiagnosticReadiness1::try_from_pdu(slice) {
            let _ = m.to_pdu();
            assert_ne!(m.to_string(), "");
        }
        let _ = ElectronicEngineController1Message::engine_demand_percent_torque_from_pdu(slice);
        let _ = ElectronicEngineController1Message::actual_torque_high_res_from_pdu(slice);
        let _ = ElectronicEngineController2Message::accelerator_pedal_position2_from_pdu(slice);
        let _ =
            ElectronicEngineController2Message::actual_max_available_percent_torque_from_pdu(slice);
        let _ = TankInformation1Message::catalyst_tank_temperature_from_pdu(slice);
        let _ = TorqueSpeedControl1Message::verify_checksum(Id::new(0x0C00_0003), slice);
    }
}

#[cfg(feature = "serde")]
#[test]
fn all_new_types_implement_serde() {
    use j1939::AddressClaimState;
    use j1939::diagnostic::DiagnosticReadiness1;
    use j1939::spn::{
        BrakesMessage, ECUIdentificationMessage, ElectronicRetarderController1Message,
        HighResolutionFuelConsumptionMessage, IdleOperationMessage, ServiceInformationMessage,
        VehicleWeightMessage, WaterInFuelIndicatorMessage, WheelSpeedInformationMessage,
    };

    fn assert_serde<'de, T: serde::Serialize + serde::Deserialize<'de>>() {}

    assert_serde::<AddressClaimState>();
    assert_serde::<DiagnosticReadiness1>();
    assert_serde::<IdleOperationMessage>();
    assert_serde::<BrakesMessage>();
    assert_serde::<WaterInFuelIndicatorMessage>();
    assert_serde::<VehicleWeightMessage>();
    assert_serde::<ElectronicRetarderController1Message>();
    assert_serde::<WheelSpeedInformationMessage>();
    assert_serde::<ServiceInformationMessage>();
    assert_serde::<HighResolutionFuelConsumptionMessage>();
    assert_serde::<ECUIdentificationMessage<'_>>();
}

#[cfg(feature = "defmt")]
#[test]
fn all_new_types_implement_defmt_format() {
    use j1939::diagnostic::{DiagnosticReadiness1, DiagnosticTroubleCode, Message1};
    use j1939::spn::{
        BrakesMessage, ECUIdentificationMessage, ElectronicEngineController1Message,
        ElectronicRetarderController1Message, HighResolutionFuelConsumptionMessage,
        IdleOperationMessage, ServiceInformationMessage, VehicleWeightMessage,
        WaterInFuelIndicatorMessage, WheelSpeedInformationMessage,
    };
    use j1939::transport::{
        AbortReason, BroadcastTransportState, ConnectionManagementMessage, PeerTransportState,
    };
    use j1939::{AddressClaimState, Signal, SourceAddress};

    fn assert_defmt<T: defmt::Format>() {}

    assert_defmt::<Id>();
    assert_defmt::<Frame>();
    assert_defmt::<Name>();
    assert_defmt::<PGN>();
    assert_defmt::<SourceAddress>();
    assert_defmt::<DecodeError>();
    assert_defmt::<Signal<u32>>();
    assert_defmt::<AddressClaimState>();
    assert_defmt::<DiagnosticReadiness1>();
    assert_defmt::<DiagnosticTroubleCode>();
    assert_defmt::<Message1>();
    assert_defmt::<AbortReason>();
    assert_defmt::<BroadcastTransportState>();
    assert_defmt::<PeerTransportState>();
    assert_defmt::<ConnectionManagementMessage>();
    assert_defmt::<ElectronicEngineController1Message>();
    assert_defmt::<IdleOperationMessage>();
    assert_defmt::<BrakesMessage>();
    assert_defmt::<WaterInFuelIndicatorMessage>();
    assert_defmt::<VehicleWeightMessage>();
    assert_defmt::<ElectronicRetarderController1Message>();
    assert_defmt::<WheelSpeedInformationMessage>();
    assert_defmt::<ServiceInformationMessage>();
    assert_defmt::<HighResolutionFuelConsumptionMessage>();
    assert_defmt::<ECUIdentificationMessage<'_>>();
}
