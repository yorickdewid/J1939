use j1939::diagnostic::{LampStatus, Message1};
use j1939::spn::{
    ECUHistoryMessage, ElectronicEngineController1Message, EngineTemperature1Message,
    FuelEconomyMessage, HighResolutionVehicleDistanceMessage, TachographMessage, TimeDate,
    VehicleElectricalPowerMessage,
};
use j1939::transport::BroadcastTransport;
use j1939::{Frame, Id, NameBuilder, PGN, SourceAddress};

fn hex_to_bytes(s: &str) -> [u8; 8] {
    let mut bytes = [0u8; 8];
    for (i, chunk) in s.as_bytes().chunks(2).enumerate().take(8) {
        let hi = (chunk[0] as char).to_digit(16).expect("invalid hex digit");
        let lo = (chunk[1] as char).to_digit(16).expect("invalid hex digit");
        bytes[i] = u8::try_from((hi << 4) | lo).expect("hex byte fits in u8");
    }
    bytes
}

#[test]
fn time_date_roundtrip_from_dump() {
    // 0x18FEE6EE#243412024029837D (PGN 65254 - Time/Date)
    let data = hex_to_bytes("243412024029837D");
    let msg = TimeDate::from_pdu(&data);
    let encoded = msg.to_pdu();
    assert_eq!(encoded, data);
}

#[test]
fn vdhr_roundtrip_zero() {
    // 0x18FEC1EE#0000000000000000 (PGN 65217 - High Resolution Vehicle Distance)
    let data = [0u8; 8];
    let msg = HighResolutionVehicleDistanceMessage::from_pdu(&data);
    let encoded = msg.to_pdu();
    assert_eq!(encoded, data);
}

#[test]
fn tco1_roundtrip_from_dump() {
    // 0x0CFE6CEE#00FFFFC500000000 (PGN 65132 - Tachograph)
    let data = hex_to_bytes("00FFFFC500000000");
    let msg = TachographMessage::from_pdu(&data);
    let encoded = msg.to_pdu();
    assert_eq!(encoded, data);
}

#[test]
fn eec1_engine_idle_and_braking_from_can_dump() {
    // 0x0CF00400#F07D7D801900F0FF -> Engine #1, 0% torque, 816 RPM (0x1980 = 6528 * 0.125)
    let idle = Frame::from_raw(0x0CF0_0400, hex_to_bytes("F07D7D801900F0FF"));
    assert_eq!(idle.id().priority(), 3);
    assert_eq!(idle.id().pgn(), PGN::ElectronicEngineController1);
    assert_eq!(
        SourceAddress::from(idle.id().source_address()),
        SourceAddress::Engine1
    );
    let msg = ElectronicEngineController1Message::from_pdu(idle.pdu());
    assert_eq!(msg.driver_demand, Some(0));
    assert_eq!(msg.actual_engine, Some(0));
    assert_eq!(msg.rpm, Some(816));
    assert_eq!(msg.to_pdu(), idle.pdu());

    // Engine braking frame: driver demand -20% (105 = 0x69), actual torque -30% (95 = 0x5F), 1024 RPM (0x2000)
    let braking = Frame::from_raw(0x0CF0_0400, hex_to_bytes("F0695F002000F0FF"));
    let msg_b = ElectronicEngineController1Message::from_pdu(braking.pdu());
    assert_eq!(msg_b.driver_demand, Some(-20));
    assert_eq!(msg_b.actual_engine, Some(-30));
    assert_eq!(msg_b.rpm, Some(1024));
    assert_eq!(msg_b.to_pdu(), braking.pdu());
}

#[test]
fn et1_and_vep1_from_can_dump() {
    // PGN 65262 (ET1): coolant 90C (130=0x82), fuel 80C (120=0x78), oil 47C (10240=0x2800), intercooler 70C (110=0x6E), thermostat 100% (250=0xFA)
    let et1_frame = Frame::from_raw(0x18FE_EE00, hex_to_bytes("8278002800286EFA"));
    assert_eq!(et1_frame.id().pgn(), PGN::EngineTemperature1);
    let et1 = EngineTemperature1Message::from_pdu(et1_frame.pdu());
    assert_eq!(et1.engine_coolant_temperature, Some(90));
    assert_eq!(et1.fuel_temperature, Some(80));
    assert_eq!(et1.engine_oil_temperature, Some(47));
    assert_eq!(et1.turbo_oil_temperature, Some(47));
    assert_eq!(et1.engine_intercooler_temperature, Some(70));
    assert_eq!(et1.engine_intercooler_thermostat_opening, Some(100));
    assert_eq!(et1.to_pdu(), et1_frame.pdu());

    // PGN 65271 (VEP1): +10A net (135=0x87), 10A alt (0x0A), 24V (480=0x01E0) across all three potentials
    let vep1_frame = Frame::from_raw(0x18FE_F700, hex_to_bytes("870AE001E001E001"));
    assert_eq!(vep1_frame.id().pgn(), PGN::VehicleElectricalPower1);
    let vep1 = VehicleElectricalPowerMessage::from_pdu(vep1_frame.pdu());
    assert_eq!(vep1.net_battery_current, Some(10));
    assert_eq!(vep1.alternator_current, Some(10));
    assert_eq!(vep1.alternator_potential, Some(24));
    assert_eq!(vep1.electrical_potential, Some(24));
    assert_eq!(vep1.battery_potential, Some(24));
    assert_eq!(vep1.to_pdu(), vep1_frame.pdu());
}

#[test]
fn multi_frame_bam_dm1_reassembly_from_can_dump() {
    // Engine #1 broadcasts 2 active DTCs (10 bytes total = 2 lamp bytes + 2 * 4-byte DTCs) via BAM
    let cm = Frame::from_raw(0x1CEC_FF00, hex_to_bytes("200A0002FFCAFE00"));
    let dt1 = Frame::from_raw(0x1CEB_FF00, hex_to_bytes("0144FF6E00000105"));
    let dt2 = Frame::from_raw(0x1CEB_FF00, hex_to_bytes("02000302FFFFFFFF"));

    let mut bam = BroadcastTransport::new(0x00, PGN::Request);
    bam.from_frame(&cm);
    assert!(!bam.is_complete());
    assert_eq!(bam.pgn(), PGN::DiagnosticMessage1);

    bam.from_frame(&dt1);
    assert!(!bam.is_complete());
    bam.from_frame(&dt2);
    assert!(bam.is_complete());
    assert_eq!(bam.len(), 10);

    // First DTC in the reassembled DM1 payload: MIL=On, Amber=On, SPN=110 (Coolant Temp), FMI=0, OC=1
    let dm1 = Message1::from_pdu(bam.data());
    assert_eq!(dm1.malfunction_indicator_lamp, Some(LampStatus::On));
    assert_eq!(dm1.amber_warning_lamp, Some(LampStatus::On));
    assert_eq!(dm1.suspect_parameter_number, 110);
    assert_eq!(dm1.failure_mode_identifier, 0);
    assert_eq!(dm1.occurrence_count, 1);
}

#[test]
fn display_formatting_units_and_core_types() {
    let pdu1_id = Id::new(0x18EA_FF00);
    assert!(pdu1_id.to_string().contains("DA: 0xFF"));

    let pdu2_id = Id::new(0x0CF0_0400);
    assert!(!pdu2_id.to_string().contains("DA:"));

    let frame = Frame::new(pdu2_id, [0; 8]);
    assert!(frame.to_string().contains("61444"));

    let name = NameBuilder::default().manufacturer_code(0x122).build();
    assert!(name.to_string().contains("Manufacturer code: 0x122"));

    let fe = FuelEconomyMessage {
        fuel_rate: Some(20.0),
        instantaneous_fuel_economy: Some(4.0),
        average_fuel_economy: Some(3.5),
        throttle_position: Some(50),
    };
    let fe_str = fe.to_string();
    assert!(fe_str.contains("km/L"));
    assert!(!fe_str.contains("km/kg"));

    let hist = ECUHistoryMessage {
        total_ecu_distance: Some(100_000),
        total_ecu_run_time: Some(5_000),
    };
    assert!(hist.to_string().ends_with("5000 h"));
}

#[test]
fn multi_dtc_bam_reassembly_with_diagnostic_message() {
    use j1939::diagnostic::{DiagnosticMessage, DiagnosticTroubleCode, FailureModeIdentifier};

    // Same 10-byte BAM DM1 payload: 2 DTCs (SPN 110 FMI 0 OC 1, SPN 5 FMI 3 OC 2)
    let cm = Frame::from_raw(0x1CEC_FF00, hex_to_bytes("200A0002FFCAFE00"));
    let dt1 = Frame::from_raw(0x1CEB_FF00, hex_to_bytes("0144FF6E00000105"));
    let dt2 = Frame::from_raw(0x1CEB_FF00, hex_to_bytes("02000302FFFFFFFF"));

    let mut bam = BroadcastTransport::new(0x00, PGN::Request);
    bam.from_frame(&cm);
    bam.from_frame(&dt1);
    bam.from_frame(&dt2);
    assert!(bam.is_complete());

    let dm1 = DiagnosticMessage::try_from_pdu(bam.data()).expect("valid multi-DTC DM1");
    assert_eq!(dm1.lamps().malfunction_indicator_lamp, Some(LampStatus::On));
    assert_eq!(dm1.lamps().amber_warning_lamp, Some(LampStatus::On));
    let dtcs: Vec<DiagnosticTroubleCode> = dm1.active_dtcs().collect();
    assert_eq!(dtcs.len(), 2);
    assert_eq!(dtcs[0].spn, 110);
    assert_eq!(
        FailureModeIdentifier::from(dtcs[0].fmi),
        FailureModeIdentifier::AboveNormalMostSevere
    );
    assert_eq!(dtcs[1].spn, 5);
    assert_eq!(
        FailureModeIdentifier::from(dtcs[1].fmi),
        FailureModeIdentifier::VoltageAboveNormal
    );
    assert_eq!(dtcs[1].occurrence_count, 2);
}

#[test]
fn peer_transport_vin_roundtrip() {
    use j1939::spn::VehicleIdentificationMessage;
    use j1939::transport::PeerTransport;

    // Transfer a 17-char VIN over PeerTransport (RTS/CTS/DT/EOM_ACK)
    let vin_msg = VehicleIdentificationMessage {
        vin: "1M8GDM9AXKP042788",
    };
    let mut encoded_vin = [0u8; 32];
    let vin_len = vin_msg.encode_into(&mut encoded_vin).expect("encode VIN");

    let mut tx = PeerTransport::new_sender(
        0x00,
        0xF9,
        PGN::VehicleIdentification,
        &encoded_vin[..vin_len],
    )
    .with_max_packets_per_cts(2);
    let mut rx = PeerTransport::new_receiver(0xF9, 0x00).with_max_packets_per_cts(2);

    let rts = tx.rts_frame();
    let mut pending_cm = rx.on_frame(&rts);
    while let Some(cm) = pending_cm.take() {
        assert!(tx.on_frame(&cm).is_none());
        while let Some(dt) = tx.next_data_frame() {
            if let Some(reply) = rx.on_frame(&dt) {
                pending_cm = Some(reply);
                break;
            }
        }
    }
    assert!(tx.is_complete());
    assert!(rx.is_complete());
    assert_eq!(
        VehicleIdentificationMessage::try_from_pdu(rx.data()).expect("decode VIN"),
        vin_msg
    );
}

#[test]
fn new_pgn_decoders_integration() {
    use j1939::spn::{
        ComponentIdentificationMessage, CruiseControlState, CruiseControlVehicleSpeedMessage,
        DashDisplayMessage, ElectronicTransmissionController1Message,
        ElectronicTransmissionController2Message, EngineHoursRevolutionsMessage,
        SoftwareIdentificationMessage,
    };

    // Integration smoke-check on CCVS, DD, HOURS, ETC1, ETC2, CI, SOFT
    let ccvs = CruiseControlVehicleSpeedMessage {
        two_speed_axle_switch: Some(false),
        parking_brake_switch: Some(false),
        cruise_control_pause_switch: None,
        park_brake_release_inhibit_request: None,
        wheel_based_vehicle_speed: Some(80),
        cruise_control_active: Some(true),
        cruise_control_enable_switch: Some(true),
        brake_switch: Some(false),
        clutch_switch: Some(false),
        cruise_control_set_switch: None,
        cruise_control_coast_switch: None,
        cruise_control_resume_switch: None,
        cruise_control_accelerate_switch: None,
        cruise_control_set_speed: Some(80),
        pto_governor_state: Some(0),
        cruise_control_state: Some(CruiseControlState::Hold),
        engine_idle_increment_switch: None,
        engine_idle_decrement_switch: None,
        engine_test_mode_switch: None,
        engine_shutdown_override_switch: None,
    };
    assert_eq!(
        CruiseControlVehicleSpeedMessage::try_from_pdu(&ccvs.to_pdu()).expect("CCVS"),
        ccvs
    );

    let dd = DashDisplayMessage {
        washer_fluid_level: Some(100),
        fuel_level_1: Some(76),
        fuel_filter_differential_pressure: Some(20),
        oil_filter_differential_pressure: Some(15),
        cargo_ambient_temperature: Some(4),
        fuel_level_2: None,
    };
    assert_eq!(
        DashDisplayMessage::try_from_pdu(&dd.to_pdu()).expect("DD"),
        dd
    );

    let hours = EngineHoursRevolutionsMessage {
        total_engine_hours: Some(5432),
        total_engine_revolutions: Some(987_654_000),
    };
    assert_eq!(
        EngineHoursRevolutionsMessage::try_from_pdu(&hours.to_pdu()).expect("HOURS"),
        hours
    );

    let etc1 = ElectronicTransmissionController1Message {
        driveline_engaged: Some(true),
        torque_converter_lockup_engaged: Some(true),
        shift_in_process: Some(false),
        torque_converter_lockup_transition_in_process: Some(false),
        output_shaft_speed: Some(1500),
        percent_clutch_slip: Some(0),
        momentary_engine_overspeed_enable: None,
        progressive_shift_disable: None,
        input_shaft_speed: Some(1500),
        source_address: Some(0x03),
    };
    assert_eq!(
        ElectronicTransmissionController1Message::try_from_pdu(&etc1.to_pdu()).expect("ETC1"),
        etc1
    );

    let etc2 = ElectronicTransmissionController2Message {
        selected_gear: Some(12),
        actual_gear_ratio: Some(1.0),
        current_gear: Some(12),
        requested_range: *b"D ",
        current_range: *b"12",
    };
    assert_eq!(
        ElectronicTransmissionController2Message::try_from_pdu(&etc2.to_pdu()).expect("ETC2"),
        etc2
    );

    let ci = ComponentIdentificationMessage {
        make: "VOLVO",
        model: "D13",
        serial_number: "SN1234",
        unit_number: "U01",
    };
    let mut buf = [0u8; 64];
    let ci_len = ci.encode_into(&mut buf).expect("encode CI");
    assert_eq!(
        ComponentIdentificationMessage::try_from_pdu(&buf[..ci_len]).expect("decode CI"),
        ci
    );

    let soft_len = SoftwareIdentificationMessage::encode_into(&["ECU-1.0", "CAL-2.3"], &mut buf)
        .expect("encode SOFT");
    let soft = SoftwareIdentificationMessage::try_from_pdu(&buf[..soft_len]).expect("decode SOFT");
    assert_eq!(
        soft.fields().collect::<Vec<_>>(),
        vec!["ECU-1.0", "CAL-2.3"]
    );
}

#[cfg(feature = "serde")]
#[test]
fn serde_trait_bounds_implemented() {
    fn assert_serde_owned<T: serde::Serialize + serde::de::DeserializeOwned>() {}
    fn assert_serde_borrowed<'a, T: serde::Serialize + serde::Deserialize<'a>>() {}

    assert_serde_owned::<Id>();
    assert_serde_owned::<Frame>();
    assert_serde_owned::<PGN>();
    assert_serde_owned::<SourceAddress>();
    assert_serde_owned::<j1939::Name>();
    assert_serde_owned::<j1939::DecodeError>();
    assert_serde_owned::<j1939::Signal<u16>>();
    assert_serde_owned::<j1939::diagnostic::DiagnosticTroubleCode>();
    assert_serde_owned::<j1939::diagnostic::FailureModeIdentifier>();
    assert_serde_owned::<j1939::transport::ConnectionManagementMessage>();
    assert_serde_owned::<j1939::transport::AbortReason>();
    assert_serde_owned::<j1939::spn::CruiseControlVehicleSpeedMessage>();
    assert_serde_owned::<j1939::spn::DashDisplayMessage>();
    assert_serde_owned::<j1939::spn::EngineHoursRevolutionsMessage>();
    assert_serde_owned::<j1939::spn::ElectronicTransmissionController1Message>();
    assert_serde_owned::<j1939::spn::ElectronicTransmissionController2Message>();
    assert_serde_borrowed::<j1939::spn::VehicleIdentificationMessage<'_>>();
    assert_serde_borrowed::<j1939::spn::ComponentIdentificationMessage<'_>>();
    assert_serde_borrowed::<j1939::spn::SoftwareIdentificationMessage<'_>>();
}
