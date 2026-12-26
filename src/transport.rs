use crate::{Frame, FrameBuilder, IdBuilder, PDU_NOT_AVAILABLE, PGN};

/// Maximum number of data bytes
pub const DATA_MAX_LENGTH: usize = 1785;
/// Maximum number of data bytes per frame
pub const DATA_FRAME_SIZE: usize = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionManagement {
    RequestToSend = 0x10,
    ClearToSend = 0x11,
    EndOfMessageAcknowledgment = 0x13,
    BroadcastAnnounceMessage = 0x20,
    Abort = 0xff,
}

impl TryFrom<u8> for ConnectionManagement {
    type Error = u8;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0x10 => Ok(ConnectionManagement::RequestToSend),
            0x11 => Ok(ConnectionManagement::ClearToSend),
            0x13 => Ok(ConnectionManagement::EndOfMessageAcknowledgment),
            0x20 => Ok(ConnectionManagement::BroadcastAnnounceMessage),
            0xff => Ok(ConnectionManagement::Abort),
            _ => Err(value),
        }
    }
}

pub enum BroadcastTransportState {
    ConnectionManagement,
    DataTransfer(u8),
}

pub struct BroadcastTransport {
    sa: u8,
    pgn: PGN,
    data: [u8; DATA_MAX_LENGTH],
    data_length: usize,
    tail: usize,
    expected_packets: u8,
    received_packets: [u8; 32],
    state: BroadcastTransportState,
}

impl BroadcastTransport {
    #[must_use]
    pub fn new(sa: u8, pgn: PGN) -> Self {
        Self {
            sa,
            pgn,
            data: [PDU_NOT_AVAILABLE; DATA_MAX_LENGTH],
            data_length: 0,
            tail: 0,
            expected_packets: 0,
            received_packets: [0; 32],
            state: BroadcastTransportState::ConnectionManagement,
        }
    }

    #[must_use]
    pub fn with_data(mut self, data: &[u8]) -> Self {
        let len = data.len().min(DATA_MAX_LENGTH);
        self.data.fill(PDU_NOT_AVAILABLE);
        self.data[..len].copy_from_slice(&data[..len]);
        self.data_length = len;
        self.tail = len;
        #[allow(clippy::cast_possible_truncation)]
        {
            self.expected_packets = self.packet_count() as u8;
        }
        self.received_packets.fill(0);
        for seq in 1..=self.expected_packets {
            self.mark_packet_received(seq);
        }
        self
    }

    /// Returns the source address associated with this transport session.
    #[inline]
    #[must_use]
    pub fn sa(&self) -> u8 {
        self.sa
    }

    /// Returns the PGN associated with this transport session.
    #[inline]
    #[must_use]
    pub fn pgn(&self) -> PGN {
        self.pgn
    }

    /// Returns `true` if all announced BAM packets have been received.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        if self.data_length == 0 || self.expected_packets == 0 {
            return false;
        }
        (1..=self.expected_packets).all(|seq| self.is_packet_received(seq))
    }

    fn mark_packet_received(&mut self, sequence: u8) {
        let idx = usize::from(sequence - 1);
        self.received_packets[idx / 8] |= 1 << (idx % 8);
    }

    fn is_packet_received(&self, sequence: u8) -> bool {
        let idx = usize::from(sequence - 1);
        (self.received_packets[idx / 8] & (1 << (idx % 8))) != 0
    }

    /// Returns a slice of the transport data.
    #[must_use]
    pub fn data(&self) -> &[u8] {
        &self.data[..self.tail]
    }

    /// Returns the length of the transport data.
    #[inline]
    #[must_use]
    pub fn len(&self) -> usize {
        self.tail
    }

    /// Returns `true` if the transport data is empty.
    #[inline]
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.tail == 0
    }

    #[must_use]
    pub fn packet_count(&self) -> usize {
        let quotient = self.data_length / DATA_FRAME_SIZE;
        let remainder = self.data_length % DATA_FRAME_SIZE;

        if remainder > 0 {
            quotient + 1
        } else {
            quotient
        }
    }

    pub fn next_frame(&mut self) -> Frame {
        match self.state {
            BroadcastTransportState::ConnectionManagement => {
                #[allow(clippy::cast_possible_truncation)]
                let data_length = (self.data_length as u16).to_le_bytes();
                #[allow(clippy::cast_possible_truncation)]
                let packets = self.packet_count() as u8;
                let byte_array = self.pgn.to_le_bytes();

                let frame = FrameBuilder::new(
                    IdBuilder::from_pgn(PGN::TransportProtocolConnectionManagement)
                        .priority(7)
                        .sa(self.sa)
                        .da(0xff)
                        .build(),
                )
                .copy_from_slice(&[
                    ConnectionManagement::BroadcastAnnounceMessage as u8,
                    data_length[0],
                    data_length[1],
                    packets,
                    PDU_NOT_AVAILABLE,
                    byte_array[0],
                    byte_array[1],
                    byte_array[2],
                ])
                .build();

                self.state = BroadcastTransportState::DataTransfer(0);

                frame
            }
            BroadcastTransportState::DataTransfer(packet) => {
                let start = packet as usize * DATA_FRAME_SIZE;

                // Return a padding frame if called beyond the data boundary
                if start >= self.data_length {
                    return FrameBuilder::new(
                        IdBuilder::from_pgn(PGN::TransportProtocolDataTransfer)
                            .priority(7)
                            .sa(self.sa)
                            .da(0xff)
                            .build(),
                    )
                    .set_len(8)
                    .build();
                }

                let sequence = packet + 1;
                let end = (start + DATA_FRAME_SIZE).min(self.data_length);

                let mut frame_builder = FrameBuilder::new(
                    IdBuilder::from_pgn(PGN::TransportProtocolDataTransfer)
                        .priority(7)
                        .sa(self.sa)
                        .da(0xff)
                        .build(),
                );

                let payload = frame_builder.as_mut();
                payload[0] = sequence;

                let data_chunk = &self.data[start..end];
                payload[1..=data_chunk.len()].copy_from_slice(data_chunk);

                let frame = frame_builder.set_len(8).build();

                self.state = BroadcastTransportState::DataTransfer(sequence);

                frame
            }
        }
    }

    pub fn from_frame(&mut self, frame: &Frame) {
        if frame.id().source_address() != self.sa || frame.id().destination_address() != Some(0xff)
        {
            return;
        }

        let pgn = frame.id().pgn();
        if pgn == PGN::TransportProtocolConnectionManagement {
            let data = frame.as_ref();
            if data.len() < 8 {
                return; // Malformed CM frame
            }
            let data_length = u16::from_le_bytes([data[1], data[2]]) as usize;

            if data[0] == ConnectionManagement::BroadcastAnnounceMessage as u8 {
                self.pgn = PGN::from_le_bytes([data[5], data[6], data[7]]);
                self.data_length = data_length.min(DATA_MAX_LENGTH);
                self.tail = 0;
                self.data.fill(PDU_NOT_AVAILABLE);
                self.received_packets.fill(0);
                #[allow(clippy::cast_possible_truncation)]
                let max_packets = self.packet_count() as u8;
                self.expected_packets = data[3].min(max_packets);
                self.state = BroadcastTransportState::DataTransfer(0);
            }
        } else if pgn == PGN::TransportProtocolDataTransfer {
            let data = frame.as_ref();
            if data.len() < 2 {
                return; // Malformed DT frame
            }
            let sequence = data[0];

            // Validate sequence number: must be 1..=packet_count
            if sequence == 0 || usize::from(sequence) > self.packet_count() {
                return; // Invalid sequence
            }

            let data_chunk = &data[1..];
            let start = (usize::from(sequence) - 1) * DATA_FRAME_SIZE;
            let end = start + data_chunk.len();

            // Bounds check: ensure we don't write beyond DATA_MAX_LENGTH
            if end > DATA_MAX_LENGTH {
                return; // Out of bounds
            }

            self.data[start..end].copy_from_slice(data_chunk);
            self.tail = self.tail.max(self.data_length.min(end));
            self.mark_packet_received(sequence);
        }
    }
}

impl AsRef<[u8]> for BroadcastTransport {
    fn as_ref(&self) -> &[u8] {
        &self.data[..self.tail]
    }
}

#[cfg(test)]
mod tests {
    use crate::Id;

    use super::*;

    #[test]
    fn test_broadcast_transport() {
        let data = [0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09];

        let mut transport = BroadcastTransport::new(0x01, PGN::AddressClaimed).with_data(&data);

        let frame = transport.next_frame();
        assert_eq!(frame.id().as_raw(), 0x1CEC_FF01);
        assert_eq!(frame.len(), 8);
        assert_eq!(
            frame.as_ref(),
            &[0x20, 0x09, 0x00, 0x02, 0xFF, 0x00, 0xEE, 0x00]
        );

        let frame = transport.next_frame();
        assert_eq!(frame.id().as_raw(), 0x1CEB_FF01);
        assert_eq!(frame.len(), 8);
        assert_eq!(
            frame.as_ref(),
            &[0x01, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07]
        );

        let frame = transport.next_frame();
        assert_eq!(frame.id().as_raw(), 0x1CEB_FF01);
        assert_eq!(frame.len(), 8);
        assert_eq!(
            frame.as_ref(),
            &[0x02, 0x08, 0x09, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]
        );
    }

    #[test]
    fn test_broadcast_transport2() {
        let frame1 = [0x20, 0x09, 0x00, 0x02, 0xFF, 0x00, 0xEE, 0x00];
        let frame2 = [0x01, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07];
        let frame3 = [0x02, 0x08, 0x09, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF];

        let mut transport = BroadcastTransport::new(0x01, PGN::AddressClaimed);

        transport.from_frame(
            &FrameBuilder::new(Id::new(0x1CEC_FF01))
                .copy_from_slice(&frame1)
                .build(),
        );
        assert_eq!(transport.len(), 0);
        assert_eq!(transport.packet_count(), 2);

        transport.from_frame(
            &FrameBuilder::new(Id::new(0x1CEB_FF01))
                .copy_from_slice(&frame2)
                .build(),
        );
        transport.from_frame(
            &FrameBuilder::new(Id::new(0x1CEB_FF01))
                .copy_from_slice(&frame3)
                .build(),
        );
        assert_eq!(transport.len(), 9);
        assert_eq!(
            transport.data(),
            &[0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09]
        );
    }

    #[test]
    fn test_oversized_data() {
        // Test that oversized data is clamped to DATA_MAX_LENGTH (1785 bytes)
        let large_data = [0xAB; DATA_MAX_LENGTH + 100];
        let transport = BroadcastTransport::new(0x01, PGN::AddressClaimed).with_data(&large_data);

        // Should clamp to DATA_MAX_LENGTH
        assert_eq!(transport.len(), DATA_MAX_LENGTH);
        assert_eq!(transport.data().len(), DATA_MAX_LENGTH);
        assert!(transport.data().iter().all(|&b| b == 0xAB));
    }

    #[test]
    fn test_invalid_sequence_zero() {
        // Test that sequence number 0 is rejected (should be 1-255)
        let mut transport = BroadcastTransport::new(0x01, PGN::AddressClaimed);

        // First, receive the connection management frame announcing 9 bytes
        let cm_frame = [0x20, 0x09, 0x00, 0x02, 0xFF, 0x00, 0xEE, 0x00];
        transport.from_frame(
            &FrameBuilder::new(Id::new(0x1CEC_FF01))
                .copy_from_slice(&cm_frame)
                .build(),
        );

        // Verify CM was processed
        assert_eq!(transport.data_length, 9);

        // Now try to receive a data frame with sequence 0 (invalid)
        let invalid_frame = [0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07];
        transport.from_frame(
            &FrameBuilder::new(Id::new(0x1CEB_FF01))
                .copy_from_slice(&invalid_frame)
                .build(),
        );

        // tail should still be 0 (frame rejected due to invalid sequence)
        assert_eq!(transport.tail, 0);
    }

    #[test]
    fn test_max_packets() {
        // Test with maximum packet count (255 packets * 7 bytes = 1785 bytes)
        let max_data = [0xCC; DATA_MAX_LENGTH];
        let transport = BroadcastTransport::new(0x01, PGN::ProprietaryA).with_data(&max_data);

        let expected_packets = DATA_MAX_LENGTH.div_ceil(DATA_FRAME_SIZE);
        assert_eq!(transport.packet_count(), expected_packets);
        assert_eq!(transport.len(), DATA_MAX_LENGTH);

        // Verify all data is present
        assert_eq!(transport.data(), &max_data[..]);
    }

    #[test]
    fn test_empty_transport() {
        // Test transport with no data
        let transport = BroadcastTransport::new(0x01, PGN::Request);

        assert_eq!(transport.len(), 0);
        assert!(transport.is_empty());
        assert_eq!(transport.packet_count(), 0);
        assert!(!transport.is_complete());
    }

    #[test]
    fn test_out_of_order_and_completion() {
        let cm = [0x20, 0x09, 0x00, 0x02, 0xFF, 0x00, 0xEE, 0x00];
        let dt1 = [0x01, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07];
        let dt2 = [0x02, 0x08, 0x09, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF];

        let mut transport = BroadcastTransport::new(0x01, PGN::Request);
        transport.from_frame(
            &FrameBuilder::new(Id::new(0x1CEC_FF01))
                .copy_from_slice(&cm)
                .build(),
        );
        assert!(!transport.is_complete());
        assert_eq!(transport.pgn(), PGN::AddressClaimed);

        // Deliver packet 2 before packet 1
        transport.from_frame(
            &FrameBuilder::new(Id::new(0x1CEB_FF01))
                .copy_from_slice(&dt2)
                .build(),
        );
        assert!(!transport.is_complete());
        assert_eq!(transport.len(), 9);

        // Deliver packet 1: tail must NOT shrink back to 7
        transport.from_frame(
            &FrameBuilder::new(Id::new(0x1CEB_FF01))
                .copy_from_slice(&dt1)
                .build(),
        );
        assert!(transport.is_complete());
        assert_eq!(transport.len(), 9);
        assert_eq!(
            transport.data(),
            &[0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09]
        );
    }

    #[test]
    fn test_bam_reset_and_sa_filter() {
        let cm1 = [0x20, 0x09, 0x00, 0x02, 0xFF, 0x00, 0xEE, 0x00];
        let dt1 = [0x01, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77];
        let dt2 = [0x02, 0x88, 0x99, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF];

        let mut transport = BroadcastTransport::new(0x01, PGN::Request);
        transport.from_frame(
            &FrameBuilder::new(Id::new(0x1CEC_FF01))
                .copy_from_slice(&cm1)
                .build(),
        );
        // Frame from a different SA (0x02) must be ignored
        transport.from_frame(
            &FrameBuilder::new(Id::new(0x1CEB_FF02))
                .copy_from_slice(&dt1)
                .build(),
        );
        assert_eq!(transport.len(), 0);

        transport.from_frame(
            &FrameBuilder::new(Id::new(0x1CEB_FF01))
                .copy_from_slice(&dt1)
                .build(),
        );
        transport.from_frame(
            &FrameBuilder::new(Id::new(0x1CEB_FF01))
                .copy_from_slice(&dt2)
                .build(),
        );
        assert!(transport.is_complete());

        // Starting a new BAM must reset tail and completion state
        let cm2 = [0x20, 0x07, 0x00, 0x01, 0xFF, 0xCA, 0xFE, 0x00];
        transport.from_frame(
            &FrameBuilder::new(Id::new(0x1CEC_FF01))
                .copy_from_slice(&cm2)
                .build(),
        );
        assert_eq!(transport.len(), 0);
        assert!(!transport.is_complete());
        assert_eq!(transport.pgn(), PGN::DiagnosticMessage1);
    }

    #[test]
    fn test_connection_management_try_from() {
        assert_eq!(
            ConnectionManagement::try_from(0x10),
            Ok(ConnectionManagement::RequestToSend)
        );
        assert_eq!(
            ConnectionManagement::try_from(0x11),
            Ok(ConnectionManagement::ClearToSend)
        );
        assert_eq!(
            ConnectionManagement::try_from(0x13),
            Ok(ConnectionManagement::EndOfMessageAcknowledgment)
        );
        assert_eq!(
            ConnectionManagement::try_from(0x20),
            Ok(ConnectionManagement::BroadcastAnnounceMessage)
        );
        assert_eq!(
            ConnectionManagement::try_from(0xFF),
            Ok(ConnectionManagement::Abort)
        );
        assert_eq!(ConnectionManagement::try_from(0x00), Err(0x00));
        assert_eq!(ConnectionManagement::try_from(0x12), Err(0x12));
    }

    #[test]
    fn test_full_max_size_bam_tx_rx_roundtrip() {
        // 1785 bytes = 255 DT packets + 1 CM packet (maximum SAE J1939 BAM payload)
        let mut payload = [0u8; DATA_MAX_LENGTH];
        for (i, byte) in payload.iter_mut().enumerate() {
            #[allow(clippy::cast_possible_truncation)]
            {
                *byte = (i.wrapping_mul(37) ^ 0xA5) as u8;
            }
        }

        let mut tx = BroadcastTransport::new(0x17, PGN::DiagnosticMessage1).with_data(&payload);
        assert_eq!(tx.sa(), 0x17);
        assert_eq!(tx.pgn(), PGN::DiagnosticMessage1);
        assert_eq!(tx.packet_count(), 255);
        assert!(tx.is_complete());

        let mut rx = BroadcastTransport::new(0x17, PGN::Request);
        // 1 CM frame + 255 DT frames
        for _ in 0..=255 {
            let frame = tx.next_frame();
            rx.from_frame(&frame);
        }

        assert!(rx.is_complete());
        assert_eq!(rx.pgn(), PGN::DiagnosticMessage1);
        assert_eq!(rx.len(), DATA_MAX_LENGTH);
        assert_eq!(rx.data(), &payload[..]);

        // Extra next_frame() past the end must safely return a padding frame without panic/overflow
        let extra = tx.next_frame();
        assert_eq!(extra.id().pgn(), PGN::TransportProtocolDataTransfer);
        assert_eq!(extra.pdu(), &[PDU_NOT_AVAILABLE; 8]);
    }

    #[test]
    fn test_malformed_and_non_bam_frames_ignored() {
        let mut rx = BroadcastTransport::new(0x01, PGN::Request);

        // Short CM frame (< 8 bytes)
        rx.from_frame(
            &FrameBuilder::new(Id::new(0x1CEC_FF01))
                .copy_from_slice(&[0x20, 0x09, 0x00])
                .build(),
        );
        assert_eq!(rx.packet_count(), 0);

        // Non-BAM CM frame (RTS 0x10)
        rx.from_frame(
            &FrameBuilder::new(Id::new(0x1CEC_FF01))
                .copy_from_slice(&[0x10, 0x09, 0x00, 0x02, 0xFF, 0x00, 0xEE, 0x00])
                .build(),
        );
        assert_eq!(rx.packet_count(), 0);

        // Peer-to-peer BAM (DA != 0xFF)
        rx.from_frame(
            &FrameBuilder::new(Id::new(0x1CEC_2001))
                .copy_from_slice(&[0x20, 0x09, 0x00, 0x02, 0xFF, 0x00, 0xEE, 0x00])
                .build(),
        );
        assert_eq!(rx.packet_count(), 0);

        // Valid BAM announcing 9 bytes (2 packets)
        rx.from_frame(
            &FrameBuilder::new(Id::new(0x1CEC_FF01))
                .copy_from_slice(&[0x20, 0x09, 0x00, 0x02, 0xFF, 0x00, 0xEE, 0x00])
                .build(),
        );
        assert_eq!(rx.packet_count(), 2);

        // Short DT frame (< 2 bytes)
        rx.from_frame(
            &FrameBuilder::new(Id::new(0x1CEB_FF01))
                .copy_from_slice(&[0x01])
                .build(),
        );
        assert_eq!(rx.len(), 0);

        // Sequence number exceeding announced packet count (3 > 2)
        rx.from_frame(
            &FrameBuilder::new(Id::new(0x1CEB_FF01))
                .copy_from_slice(&[0x03, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF, 0x00])
                .build(),
        );
        assert_eq!(rx.len(), 0);
        assert!(!rx.is_complete());
    }
}
