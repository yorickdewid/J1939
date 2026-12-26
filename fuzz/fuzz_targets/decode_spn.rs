#![no_main]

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
    TorqueSpeedControl1Message, TransmissionFluidsMessage, VehicleDirectionSpeedMessage,
    VehicleDistanceMessage, VehicleElectricalPowerMessage, VehicleHoursMessage,
    VehicleIdentificationMessage, VehiclePositionMessage,
};
use j1939::{Frame, Id, Name, PGN};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if data.len() >= 4 {
        let raw_id = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
        let id = Id::new(raw_id);
        let _ = Id::try_new(raw_id);
        let _ = id.priority();
        let _ = id.pgn_raw();
        let _ = id.pgn();
        let _ = id.source_address();
        let _ = id.destination_address();
        let _ = PGN::from(raw_id);
        let _ = Frame::try_from_slice(id, &data[4..]);
    }

    let _ = Name::try_from_bytes(data);
    let _ = protocol::try_request_from_pdu(data);

    let mut enc_buf = [0u8; 64];

    if let Ok(m) = TimeDate::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = ElectronicEngineController1Message::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = ElectronicEngineController2Message::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = ElectronicEngineController3Message::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = TorqueSpeedControl1Message::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = AmbientConditionsMessage::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = VehiclePositionMessage::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = FuelEconomyMessage::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = EngineFluidLevelPressure1Message::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = FuelConsumptionMessage::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = VehicleDistanceMessage::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = ECUHistoryMessage::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = HighResolutionVehicleDistanceMessage::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = TachographMessage::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = CabIlluminationMessage::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = FanDriveMessage::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = ShutdownMessage::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = PowerTakeoffInformationMessage::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = EngineTemperature1Message::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = InletExhaustConditions1Message::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = ElectronicBrakeController1Message::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = TankInformation1Message::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = VehicleElectricalPowerMessage::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = EngineFluidLevelPressure2Message::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = ResetMessage::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = AcknowledgmentMessage::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = CruiseControlVehicleSpeedMessage::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = DashDisplayMessage::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = EngineHoursRevolutionsMessage::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = ElectronicTransmissionController1Message::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = ElectronicTransmissionController2Message::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = TransmissionFluidsMessage::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = VehicleHoursMessage::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = VehicleDirectionSpeedMessage::try_from_pdu(data) {
        let _ = m.to_pdu();
    }
    if let Ok(m) = VehicleIdentificationMessage::try_from_pdu(data) {
        let _ = m.encode_into(&mut enc_buf);
    }
    if let Ok(m) = ComponentIdentificationMessage::try_from_pdu(data) {
        let _ = m.encode_into(&mut enc_buf);
    }
    if let Ok(m) = SoftwareIdentificationMessage::try_from_pdu(data) {
        let _ = m.fields().count();
    }
});
