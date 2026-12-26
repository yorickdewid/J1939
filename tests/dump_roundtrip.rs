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
