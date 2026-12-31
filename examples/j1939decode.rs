use std::collections::HashMap;
use std::env;
use std::fmt::Write as _;
use std::io::{self, BufRead, IsTerminal};

const ID_29_BIT_MAX: u32 = 0x1FFF_FFFF;

use j1939::diagnostic::{DiagnosticMessage, DiagnosticReadiness1, FailureModeIdentifier};
use j1939::spn::{
    AcknowledgmentMessage, AmbientConditionsMessage, BrakesMessage, CabIlluminationMessage,
    ComponentIdentificationMessage, CruiseControlVehicleSpeedMessage, DashDisplayMessage,
    ECUHistoryMessage, ECUIdentificationMessage, ElectronicBrakeController1Message,
    ElectronicEngineController1Message, ElectronicEngineController2Message,
    ElectronicEngineController3Message, ElectronicRetarderController1Message,
    ElectronicTransmissionController1Message, ElectronicTransmissionController2Message,
    EngineFluidLevelPressure1Message, EngineFluidLevelPressure2Message,
    EngineHoursRevolutionsMessage, EngineTemperature1Message, FanDriveMessage,
    FuelConsumptionMessage, FuelEconomyMessage, HighResolutionFuelConsumptionMessage,
    HighResolutionVehicleDistanceMessage, IdleOperationMessage, InletExhaustConditions1Message,
    PowerTakeoffInformationMessage, ResetMessage, ServiceInformationMessage, ShutdownMessage,
    SoftwareIdentificationMessage, TachographMessage, TankInformation1Message, TimeDate,
    TorqueSpeedControl1Message, TransmissionFluidsMessage, VehicleDirectionSpeedMessage,
    VehicleDistanceMessage, VehicleElectricalPowerMessage, VehicleHoursMessage,
    VehicleIdentificationMessage, VehiclePositionMessage, VehicleWeightMessage,
    WaterInFuelIndicatorMessage, WheelSpeedInformationMessage,
};
use j1939::transport::{BroadcastTransport, ConnectionManagementMessage};
use j1939::{DecodeError, FrameBuilder, Id, Name, PGN, protocol};

fn strip_hex_prefix(s: &str) -> &str {
    s.strip_prefix("0x")
        .or_else(|| s.strip_prefix("0X"))
        .unwrap_or(s)
}

fn parse_hex_bytes(data_str: &str) -> Result<Vec<u8>, &'static str> {
    if data_str.len() % 2 != 0 {
        return Err("hex string must have an even number of characters");
    }
    let mut data = Vec::with_capacity(data_str.len() / 2);
    for i in (0..data_str.len()).step_by(2) {
        let byte = u8::from_str_radix(&data_str[i..i + 2], 16)
            .map_err(|_| "expected hex bytes (e.g. 243412024029837D)")?;
        data.push(byte);
    }
    Ok(data)
}

fn usage() {
    println!("Usage: j1939decode <input>");
    println!("       j1939decode [-d|--decode] < dump.log");
    println!();
    println!("Options:");
    println!("  <input>          29-bit CAN ID in hexadecimal format (0x18EAFF00)");
    println!(
        "                   or CAN ID and data separated by '#' (0x18FEE6EE#243412024029837D)"
    );
    println!("  -d, --decode     Decode known PGNs and reassemble multi-frame BAM transfers");
    println!("                   when reading piped frames from stdin");
    println!();
    println!("With no frame argument and stdin piped, reads one frame per line and prints");
    println!("a one-line summary. The last whitespace-separated token of each line is");
    println!("parsed as <id>#<data>, so candump -L output works directly.");
}

fn format_diagnostic_message(data: &[u8]) -> Result<String, DecodeError> {
    let dm = DiagnosticMessage::try_from_pdu(data)?;
    let lamps = dm.lamps();
    let mut out = format!(
        "MIL={:?} RSL={:?} AWL={:?} PL={:?}",
        lamps.malfunction_indicator_lamp,
        lamps.red_stop_lamp,
        lamps.amber_warning_lamp,
        lamps.protect_lamp,
    );
    let mut count = 0usize;
    for dtc in dm.active_dtcs() {
        let fmi = FailureModeIdentifier::from(dtc.fmi);
        let _ = write!(
            out,
            "; DTC(SPN={}, FMI={} [{}], OC={})",
            dtc.spn,
            dtc.fmi,
            fmi.description(),
            dtc.occurrence_count
        );
        count += 1;
    }
    if count == 0 {
        out.push_str("; No active DTCs");
    }
    Ok(out)
}

fn format_engine_and_chassis_pgn(pgn: PGN, data: &[u8]) -> Result<Option<String>, DecodeError> {
    let decoded = match pgn {
        PGN::TorqueSpeedControl1 => TorqueSpeedControl1Message::try_from_pdu(data)?.to_string(),
        PGN::ElectronicEngineController1 => {
            ElectronicEngineController1Message::try_from_pdu(data)?.to_string()
        }
        PGN::ElectronicEngineController2 => {
            ElectronicEngineController2Message::try_from_pdu(data)?.to_string()
        }
        PGN::ElectronicEngineController3 => {
            ElectronicEngineController3Message::try_from_pdu(data)?.to_string()
        }
        PGN::ElectronicBrakeController1 => {
            ElectronicBrakeController1Message::try_from_pdu(data)?.to_string()
        }
        PGN::ElectronicTransmissionController1 => {
            ElectronicTransmissionController1Message::try_from_pdu(data)?.to_string()
        }
        PGN::ElectronicTransmissionController2 => {
            ElectronicTransmissionController2Message::try_from_pdu(data)?.to_string()
        }
        PGN::TransmissionFluids => TransmissionFluidsMessage::try_from_pdu(data)?.to_string(),
        PGN::CruiseControlVehicleSpeed => {
            CruiseControlVehicleSpeedMessage::try_from_pdu(data)?.to_string()
        }
        PGN::DashDisplay => DashDisplayMessage::try_from_pdu(data)?.to_string(),
        PGN::EngineHoursRevolutions => {
            EngineHoursRevolutionsMessage::try_from_pdu(data)?.to_string()
        }
        PGN::VehicleHours => VehicleHoursMessage::try_from_pdu(data)?.to_string(),
        PGN::VehicleDirectionSpeed => VehicleDirectionSpeedMessage::try_from_pdu(data)?.to_string(),
        PGN::AmbientConditions => AmbientConditionsMessage::try_from_pdu(data)?.to_string(),
        PGN::VehiclePosition => VehiclePositionMessage::try_from_pdu(data)?.to_string(),
        PGN::FuelEconomy => FuelEconomyMessage::try_from_pdu(data)?.to_string(),
        PGN::EngineFluidLevelPressure1 => {
            EngineFluidLevelPressure1Message::try_from_pdu(data)?.to_string()
        }
        PGN::FuelConsumption => FuelConsumptionMessage::try_from_pdu(data)?.to_string(),
        PGN::VehicleDistance => VehicleDistanceMessage::try_from_pdu(data)?.to_string(),
        PGN::HighResolutionVehicleDistance => {
            HighResolutionVehicleDistanceMessage::try_from_pdu(data)?.to_string()
        }
        PGN::FanDrive => FanDriveMessage::try_from_pdu(data)?.to_string(),
        PGN::Shutdown => ShutdownMessage::try_from_pdu(data)?.to_string(),
        PGN::EngineTemperature1 => EngineTemperature1Message::try_from_pdu(data)?.to_string(),
        PGN::InletExhaustConditions1 => {
            InletExhaustConditions1Message::try_from_pdu(data)?.to_string()
        }
        PGN::VehicleElectricalPower1 => {
            VehicleElectricalPowerMessage::try_from_pdu(data)?.to_string()
        }
        PGN::EngineFluidLevelPressure2 => {
            EngineFluidLevelPressure2Message::try_from_pdu(data)?.to_string()
        }
        PGN::IdleOperation => IdleOperationMessage::try_from_pdu(data)?.to_string(),
        PGN::Brakes => BrakesMessage::try_from_pdu(data)?.to_string(),
        PGN::WaterInFuelIndicator => WaterInFuelIndicatorMessage::try_from_pdu(data)?.to_string(),
        PGN::VehicleWeight => VehicleWeightMessage::try_from_pdu(data)?.to_string(),
        PGN::ElectronicRetarderController1 => {
            ElectronicRetarderController1Message::try_from_pdu(data)?.to_string()
        }
        PGN::WheelSpeedInformation => WheelSpeedInformationMessage::try_from_pdu(data)?.to_string(),
        PGN::ServiceInformation => ServiceInformationMessage::try_from_pdu(data)?.to_string(),
        PGN::HighResolutionFuelConsumption => {
            HighResolutionFuelConsumptionMessage::try_from_pdu(data)?.to_string()
        }
        _ => return Ok(None),
    };
    Ok(Some(decoded))
}

fn format_decoded_data(pgn: PGN, data: &[u8]) -> Result<Option<String>, DecodeError> {
    if let Some(decoded) = format_engine_and_chassis_pgn(pgn, data)? {
        return Ok(Some(decoded));
    }
    let decoded = match pgn {
        PGN::CabIlluminationMessage => CabIlluminationMessage::try_from_pdu(data)?.to_string(),
        PGN::Reset => ResetMessage::try_from_pdu(data)?.to_string(),
        PGN::AcknowledgmentMessage => AcknowledgmentMessage::try_from_pdu(data)?.to_string(),
        PGN::AddressClaimed => Name::try_from_bytes(data)?.to_string(),
        PGN::ECUHistory => ECUHistoryMessage::try_from_pdu(data)?.to_string(),
        PGN::TANKInformation1 => TankInformation1Message::try_from_pdu(data)?.to_string(),
        PGN::Tachograph => TachographMessage::try_from_pdu(data)?.to_string(),
        PGN::PowerTakeoffInformation => {
            PowerTakeoffInformationMessage::try_from_pdu(data)?.to_string()
        }
        PGN::VehicleIdentification => VehicleIdentificationMessage::try_from_pdu(data)?.to_string(),
        PGN::ComponentIdentification => {
            ComponentIdentificationMessage::try_from_pdu(data)?.to_string()
        }
        PGN::SoftwareIdentification => {
            SoftwareIdentificationMessage::try_from_pdu(data)?.to_string()
        }
        PGN::ECUIdentificationInformation => {
            ECUIdentificationMessage::try_from_pdu(data)?.to_string()
        }
        PGN::TransportProtocolConnectionManagement => {
            ConnectionManagementMessage::try_from_pdu(data)?.to_string()
        }
        PGN::DiagnosticMessage1 | PGN::DiagnosticMessage2 | PGN::DiagnosticMessage12 => {
            format_diagnostic_message(data)?
        }
        PGN::DiagnosticMessage5 => DiagnosticReadiness1::try_from_pdu(data)?.to_string(),
        PGN::Request => format!("Request PGN: {:?}", protocol::try_request_from_pdu(data)?),
        PGN::TimeDate => TimeDate::try_from_pdu(data)?.to_string(),
        _ => return Ok(None),
    };
    Ok(Some(decoded))
}

fn process_stream_line(
    line: &str,
    decode: bool,
    bam_sessions: &mut HashMap<u8, BroadcastTransport>,
) {
    let Some(token) = line.split_whitespace().next_back() else {
        return;
    };
    let (id_str, data_str) = match token.split_once('#') {
        Some((id, data)) => (id, Some(data)),
        None => (token, None),
    };
    let id_hex = strip_hex_prefix(id_str);
    let Ok(id_raw) = u32::from_str_radix(id_hex, 16) else {
        eprintln!("skip: invalid ID `{id_str}`");
        return;
    };
    if id_raw > ID_29_BIT_MAX {
        eprintln!(
            "warn: ID 0x{id_raw:X} exceeds 29 bits, masking to 0x{:X}",
            id_raw & ID_29_BIT_MAX
        );
    }

    let id = Id::new(id_raw);
    let mut out = format!(
        "0x{:08X} pri={} PGN={:?}(0x{:04X}) SA=0x{:02X}",
        id.as_raw(),
        id.priority(),
        id.pgn(),
        id.pgn_raw(),
        id.source_address(),
    );
    if let Some(da) = id.destination_address() {
        let _ = write!(out, " DA=0x{da:02X}");
    } else if let Some(ge) = id.group_extension() {
        let _ = write!(out, " GE=0x{ge:02X}");
    }

    let parsed_bytes = data_str
        .filter(|d| !d.is_empty())
        .map(|data| {
            let _ = write!(out, " DATA={}", data.to_uppercase());
            parse_hex_bytes(data)
        })
        .transpose();

    let bytes = match parsed_bytes {
        Ok(b) => b,
        Err(err) => {
            println!("{out}");
            eprintln!("skip data: {err}");
            return;
        }
    };

    if decode && let Some(ref payload) = bytes {
        match format_decoded_data(id.pgn(), payload) {
            Ok(Some(text)) => {
                let _ = write!(out, " | {text}");
            }
            Ok(None) => {}
            Err(err) => {
                let _ = write!(out, " | [decode error: {err}]");
            }
        }
    }
    println!("{out}");

    if decode
        && id.is_broadcast()
        && matches!(
            id.pgn(),
            PGN::TransportProtocolConnectionManagement | PGN::TransportProtocolDataTransfer
        )
        && let Some(payload) = bytes
    {
        let sa = id.source_address();
        let frame = FrameBuilder::new(id).copy_from_slice(&payload).build();
        let session = bam_sessions
            .entry(sa)
            .or_insert_with(|| BroadcastTransport::new(sa, PGN::Request));
        let was_complete = session.is_complete();
        session.from_frame(&frame);
        if id.pgn() == PGN::TransportProtocolDataTransfer && !was_complete && session.is_complete()
        {
            let target_pgn = session.pgn();
            let raw_pgn: u32 = target_pgn.into();
            match format_decoded_data(target_pgn, session.data()) {
                Ok(Some(text)) => {
                    println!(
                        "  [BAM SA=0x{sa:02X} PGN={target_pgn:?}(0x{raw_pgn:04X}) len={}] {text}",
                        session.len()
                    );
                }
                Ok(None) => {
                    println!(
                        "  [BAM SA=0x{sa:02X} PGN={target_pgn:?}(0x{raw_pgn:04X}) len={}] {:02X?}",
                        session.len(),
                        session.data()
                    );
                }
                Err(err) => {
                    eprintln!(
                        "  [BAM SA=0x{sa:02X} PGN={target_pgn:?}(0x{raw_pgn:04X}) decode error: {err}]"
                    );
                }
            }
        }
    }
}

fn decode_single_frame(input_str: &str) {
    let parts: Vec<&str> = input_str.split('#').collect();

    let id_str = parts[0];
    let id_hex = strip_hex_prefix(id_str);
    let Ok(id_raw) = u32::from_str_radix(id_hex, 16) else {
        eprintln!("Invalid ID: expected 29-bit CAN ID in hexadecimal (e.g. 0x18EAFF00)");
        usage();
        return;
    };
    if id_raw > ID_29_BIT_MAX {
        eprintln!(
            "Warning: ID 0x{id_raw:X} exceeds 29 bits, masking to 0x{:X}",
            id_raw & ID_29_BIT_MAX,
        );
    }

    let id = Id::new(id_raw);

    println!("ID");
    println!(" Hex: 0x{:08X}", id.as_raw());
    println!(" Dec: {}", id.as_raw());
    println!(" Bin: {:029b}", id.as_raw());
    println!("Priority: {}", id.priority());
    println!("Extended Data Page (EDP): {}", id.extended_data_page());
    println!("Data Page (DP): {}", id.data_page());
    println!("Parameter Group Number (PGN): {:?}", id.pgn());
    println!(" Hex: 0x{:04X}", id.pgn_raw());
    println!(" Dec: {}", id.pgn_raw());
    println!("PDU Format: {:?}", id.pdu_format());
    println!("Broadcast: {}", id.is_broadcast());

    if let Some(ge) = id.group_extension() {
        println!("Group Extension (GE)/PDU Specific (PS): 0x{ge:02X} ({ge})");
    }

    if let Some(da) = id.destination_address() {
        println!("Destination Address (DA): 0x{da:02X} ({da})");
    }

    let sa = id.source_address();
    println!("Source Address (SA): 0x{sa:02X} ({sa})");

    if parts.len() > 1 {
        let data = match parse_hex_bytes(parts[1]) {
            Ok(bytes) => bytes,
            Err(err) => {
                eprintln!("Invalid data: {err}");
                return;
            }
        };
        println!();
        println!("Data Hex: {data:02X?}");
        if !data.is_empty() {
            println!("Data Decoded:");
            match format_decoded_data(id.pgn(), &data) {
                Ok(Some(text)) => println!("  {text}"),
                Ok(None) => println!("  Unknown PGN for data decoding."),
                Err(err) => eprintln!("Decode failed: {err}"),
            }
        }
    }
}

fn main() {
    let mut decode_stream = false;
    let mut input_arg: Option<String> = None;

    for arg in env::args().skip(1) {
        match arg.as_str() {
            "-h" | "--help" => {
                usage();
                return;
            }
            "-d" | "--decode" => {
                decode_stream = true;
            }
            _ => {
                input_arg = Some(arg);
            }
        }
    }

    if let Some(input_str) = input_arg {
        decode_single_frame(&input_str);
        return;
    }

    if io::stdin().is_terminal() {
        usage();
        return;
    }

    let stdin = io::stdin();
    let mut bam_sessions = HashMap::new();
    for line in stdin.lock().lines().map_while(Result::ok) {
        if !line.trim().is_empty() {
            process_stream_line(&line, decode_stream, &mut bam_sessions);
        }
    }
}
