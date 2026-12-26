use crate::{
    DecodeError, Frame, FrameBuilder, IdBuilder, Name, PDU_NOT_AVAILABLE, PGN,
    spn::{AcknowledgmentMessage, AcknowledgmentType},
    transport::BroadcastTransport,
};

/// Create PGN request frame.
#[must_use]
pub fn request(da: u8, sa: u8, pgn: PGN) -> Frame {
    let pgn_bytes = pgn.to_le_bytes();

    let id = IdBuilder::from_pgn(PGN::Request).sa(sa).da(da).build();

    FrameBuilder::new(id)
        .copy_from_slice(&[pgn_bytes[0], pgn_bytes[1], pgn_bytes[2]])
        .build()
}

/// Extract requested PGN from a Request (PGN 59904) PDU without panicking.
///
/// # Errors
/// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 3 bytes.
pub fn try_request_from_pdu(pdu: &[u8]) -> Result<PGN, DecodeError> {
    let &[b0, b1, b2, ..] = pdu else {
        return Err(DecodeError::InvalidLength {
            expected: 3,
            actual: pdu.len(),
        });
    };
    Ok(PGN::from_le_bytes([b0, b1, b2]))
}

/// Extract PGN from PDU.
///
/// # Panics
/// Panics if `pdu` has fewer than 3 bytes.
#[must_use]
pub fn request_from_pdu(pdu: &[u8]) -> PGN {
    try_request_from_pdu(pdu).unwrap_or_else(|_| {
        panic!(
            "request_from_pdu requires at least 3 bytes, got {}",
            pdu.len()
        )
    })
}

/// Create DM3 (PGN 65228) request to clear/reset previously active DTCs.
#[must_use]
pub fn clear_previously_active_dtcs(da: u8, sa: u8) -> Frame {
    request(da, sa, PGN::DiagnosticMessage3)
}

/// Create DM11 (PGN 65235) request to clear/reset active DTCs.
#[must_use]
pub fn clear_active_dtcs(da: u8, sa: u8) -> Frame {
    request(da, sa, PGN::DiagnosticMessage11)
}

/// Create address claimed frame.
#[must_use]
pub fn address_claimed(sa: u8, name: &Name) -> Frame {
    let id = IdBuilder::from_pgn(PGN::AddressClaimed)
        .sa(sa)
        .da(PDU_NOT_AVAILABLE)
        .build();

    FrameBuilder::new(id)
        .copy_from_slice(&name.to_bytes()[..])
        .build()
}

/// Create a Cannot Claim Address frame (SAE J1939-81: Address Claimed with `SA = 0xFE` Null Address).
#[must_use]
pub fn cannot_claim_address(name: &Name) -> Frame {
    address_claimed(crate::PDU_ERROR, name)
}

/// Create acknowledgment frame (PGN 59392).
#[must_use]
pub fn acknowledgement(
    sa: u8,
    ack_type: AcknowledgmentType,
    address_acknowledged: u8,
    pgn: PGN,
) -> Frame {
    let id = IdBuilder::from_pgn(PGN::AcknowledgmentMessage)
        .sa(sa)
        .da(PDU_NOT_AVAILABLE)
        .build();

    let msg = AcknowledgmentMessage {
        control_byte: Some(ack_type),
        group_function_value: PDU_NOT_AVAILABLE,
        address_acknowledged,
        pgn,
    };

    FrameBuilder::new(id).copy_from_slice(&msg.to_pdu()).build()
}

/// Assign address to node.
#[must_use]
pub fn commanded_address(sa: u8, name: &Name, address: u8) -> [Frame; 3] {
    let name_bytes = name.to_bytes();

    let data = [
        name_bytes[0],
        name_bytes[1],
        name_bytes[2],
        name_bytes[3],
        name_bytes[4],
        name_bytes[5],
        name_bytes[6],
        name_bytes[7],
        address,
    ];

    let mut transport = BroadcastTransport::new(sa, PGN::CommandedAddress).with_data(&data);

    let frame0 = transport.next_frame();
    let frame1 = transport.next_frame();
    let frame2 = transport.next_frame();

    [frame0, frame1, frame2]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::NameBuilder;

    #[test]
    fn request_roundtrip() {
        let frame = request(0xFF, 0x28, PGN::AddressClaimed);
        assert_eq!(frame.id().pgn(), PGN::Request);
        assert_eq!(frame.id().source_address(), 0x28);
        assert_eq!(frame.id().destination_address(), Some(0xFF));
        assert_eq!(request_from_pdu(frame.pdu()), PGN::AddressClaimed);
    }

    #[test]
    fn acknowledgement_types() {
        let ack = acknowledgement(0x10, AcknowledgmentType::Positive, 0x28, PGN::TimeDate);
        assert_eq!(ack.id().pgn(), PGN::AcknowledgmentMessage);
        assert_eq!(ack.id().source_address(), 0x10);
        let parsed = AcknowledgmentMessage::from_pdu(ack.pdu());
        assert_eq!(parsed.control_byte, Some(AcknowledgmentType::Positive));
        assert_eq!(parsed.address_acknowledged, 0x28);
        assert_eq!(parsed.pgn, PGN::TimeDate);

        let nack = acknowledgement(
            0x10,
            AcknowledgmentType::Negative,
            PDU_NOT_AVAILABLE,
            PGN::Reset,
        );
        let parsed_nack = AcknowledgmentMessage::from_pdu(nack.pdu());
        assert_eq!(parsed_nack.control_byte, Some(AcknowledgmentType::Negative));
        assert_eq!(parsed_nack.address_acknowledged, PDU_NOT_AVAILABLE);
        assert_eq!(parsed_nack.pgn, PGN::Reset);
    }

    #[test]
    fn address_claimed_and_commanded_address() {
        let name = NameBuilder::default()
            .identity_number(0x12345)
            .manufacturer_code(0x122)
            .build();

        let ac = address_claimed(0x30, &name);
        assert_eq!(ac.id().pgn(), PGN::AddressClaimed);
        assert_eq!(ac.id().source_address(), 0x30);
        assert_eq!(ac.pdu(), &name.to_bytes());

        let frames = commanded_address(0x00, &name, 0x42);
        let mut rx = BroadcastTransport::new(0x00, PGN::Request);
        for f in &frames {
            rx.from_frame(f);
        }
        assert!(rx.is_complete());
        assert_eq!(rx.pgn(), PGN::CommandedAddress);
        assert_eq!(&rx.data()[..8], &name.to_bytes());
        assert_eq!(rx.data()[8], 0x42);
    }

    #[test]
    fn request_dp1_and_padded_pdu() {
        let pgn = PGN::Other(126_720);
        let frame = request(0x10, 0x20, pgn);
        assert_eq!(request_from_pdu(frame.pdu()), pgn);

        // Trailing padding bytes should be ignored
        let mut padded = [PDU_NOT_AVAILABLE; 8];
        padded[..3].copy_from_slice(&pgn.to_le_bytes());
        assert_eq!(request_from_pdu(&padded), pgn);
    }

    #[test]
    fn acknowledgement_all_control_types() {
        for ack_type in [
            AcknowledgmentType::Positive,
            AcknowledgmentType::Negative,
            AcknowledgmentType::AccessDenied,
            AcknowledgmentType::Busy,
        ] {
            let frame = acknowledgement(0x00, ack_type, 0xF9, PGN::VehicleIdentification);
            let parsed = AcknowledgmentMessage::from_pdu(frame.pdu());
            assert_eq!(parsed.control_byte, Some(ack_type));
            assert_eq!(parsed.address_acknowledged, 0xF9);
            assert_eq!(parsed.pgn, PGN::VehicleIdentification);
        }
    }

    #[test]
    #[should_panic(expected = "request_from_pdu requires at least 3 bytes")]
    fn request_from_pdu_short_panics() {
        let _ = request_from_pdu(&[0x00, 0xEE]);
    }

    #[test]
    fn try_request_and_dm3_dm11_helpers() {
        assert_eq!(
            try_request_from_pdu(&[0x00, 0xEE]),
            Err(DecodeError::InvalidLength {
                expected: 3,
                actual: 2,
            })
        );
        assert_eq!(
            try_request_from_pdu(&[0x00, 0xEE, 0x00]),
            Ok(PGN::AddressClaimed)
        );

        let dm3 = clear_previously_active_dtcs(0x00, 0xF9);
        assert_eq!(dm3.id().pgn(), PGN::Request);
        assert_eq!(try_request_from_pdu(dm3.pdu()), Ok(PGN::DiagnosticMessage3));

        let dm11 = clear_active_dtcs(0xFF, 0xF9);
        assert_eq!(dm11.id().pgn(), PGN::Request);
        assert_eq!(
            try_request_from_pdu(dm11.pdu()),
            Ok(PGN::DiagnosticMessage11)
        );
    }
}
