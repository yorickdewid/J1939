#![no_main]

use j1939::diagnostic::{
    DiagnosticMessage, DiagnosticReadiness1, DiagnosticTroubleCode, FailureModeIdentifier, Message1,
};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(dm) = DiagnosticMessage::try_from_pdu(data) {
        let mut dtcs = [DiagnosticTroubleCode::from_bytes([0; 4]); 8];
        let mut count = 0usize;
        for dtc in dm.dtcs() {
            let _ = FailureModeIdentifier::from(dtc.fmi).description();
            if count < dtcs.len() {
                dtcs[count] = dtc;
                count += 1;
            }
        }
        let mut buf = [0u8; 64];
        let _ = DiagnosticMessage::encode_into(dm.lamps(), &dtcs[..count], &mut buf);
    }

    if let Ok(m1) = Message1::try_from_pdu(data) {
        let _ = m1.to_pdu();
    }

    if let Ok(dm5) = DiagnosticReadiness1::try_from_pdu(data) {
        let _ = dm5.to_pdu();
    }

    if let Ok(dtc) = DiagnosticTroubleCode::try_from_bytes(data) {
        let _ = dtc.to_bytes();
    }
});
