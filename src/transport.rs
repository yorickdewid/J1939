use crate::{DecodeError, Frame, FrameBuilder, IdBuilder, PDU_NOT_AVAILABLE, PGN};

/// Maximum number of data bytes in a single SAE J1939-21 Transport Protocol transfer.
pub const DATA_MAX_LENGTH: usize = 1785;
/// Maximum number of data bytes per `TP.DT` frame.
pub const DATA_FRAME_SIZE: usize = 7;

/// SAE J1939-21 §5.10.2.4 response time (`Tr` = 200 ms).
pub const TIMEOUT_TR_MS: u32 = 200;
/// SAE J1939-21 §5.10.2.4 hold CTS repetition interval (`Th` = 500 ms).
pub const TIMEOUT_TH_MS: u32 = 500;
/// SAE J1939-21 §5.10.2.4 inter-packet `TP.DT` timeout (`T1` = 750 ms).
pub const TIMEOUT_T1_MS: u32 = 750;
/// SAE J1939-21 §5.10.2.4 receiver timeout waiting for first `TP.DT` after `CTS` (`T2` = 1250 ms).
pub const TIMEOUT_T2_MS: u32 = 1250;
/// SAE J1939-21 §5.10.2.4 sender timeout waiting for `CTS` or `EOM_ACK` (`T3` = 1250 ms).
pub const TIMEOUT_T3_MS: u32 = 1250;
/// SAE J1939-21 §5.10.2.4 sender timeout waiting for `CTS` after a `CTS` Hold (`T4` = 1050 ms).
pub const TIMEOUT_T4_MS: u32 = 1050;
/// Default maximum number of repeated CTS retransmit requests before aborting with `MaxRetransmit`.
pub const DEFAULT_MAX_RETRANSMITS: u8 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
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

/// SAE J1939-21 Table 6 Transport Protocol Connection Abort reason codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum AbortReason {
    /// Already in one or more connection managed sessions and cannot support another.
    AlreadyInSession,
    /// System resources were needed for another task so this session was terminated.
    SystemResources,
    /// A timeout occurred and this is the connection abort to close the session.
    Timeout,
    /// CTS messages received when data transfer is in progress.
    CtsDuringTransfer,
    /// Maximum retransmit request limit reached.
    MaxRetransmit,
    /// Unexpected data transfer packet.
    UnexpectedDt,
    /// Bad sequence number (and software is not able to recover).
    BadSequence,
    /// Duplicate sequence number (and software is not able to recover).
    DuplicateSequence,
    /// Total message size is greater than 1785 bytes.
    TotalSizeTooLarge,
    /// Other / reserved / OEM abort reason code.
    Other(u8),
}

impl From<u8> for AbortReason {
    fn from(value: u8) -> Self {
        match value {
            1 => Self::AlreadyInSession,
            2 => Self::SystemResources,
            3 => Self::Timeout,
            4 => Self::CtsDuringTransfer,
            5 => Self::MaxRetransmit,
            6 => Self::UnexpectedDt,
            7 => Self::BadSequence,
            8 => Self::DuplicateSequence,
            9 => Self::TotalSizeTooLarge,
            other => Self::Other(other),
        }
    }
}

impl From<AbortReason> for u8 {
    fn from(reason: AbortReason) -> Self {
        match reason {
            AbortReason::AlreadyInSession => 1,
            AbortReason::SystemResources => 2,
            AbortReason::Timeout => 3,
            AbortReason::CtsDuringTransfer => 4,
            AbortReason::MaxRetransmit => 5,
            AbortReason::UnexpectedDt => 6,
            AbortReason::BadSequence => 7,
            AbortReason::DuplicateSequence => 8,
            AbortReason::TotalSizeTooLarge => 9,
            AbortReason::Other(v) => v,
        }
    }
}

/// Decoded SAE J1939-21 TP.CM (PGN 60416) Connection Management payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ConnectionManagementMessage {
    /// `TP.CM_RTS` (0x10) — peer-to-peer Request To Send.
    RequestToSend {
        message_size: u16,
        total_packets: u8,
        max_packets_per_cts: u8,
        pgn: PGN,
    },
    /// `TP.CM_CTS` (0x11) — peer-to-peer Clear To Send.
    ClearToSend {
        packets_to_send: u8,
        next_packet_number: u8,
        pgn: PGN,
    },
    /// `TP.CM_EndOfMsgACK` (0x13) — peer-to-peer End of Message Acknowledgment.
    EndOfMessageAcknowledgment {
        message_size: u16,
        total_packets: u8,
        pgn: PGN,
    },
    /// `TP.CM_BAM` (0x20) — Broadcast Announce Message.
    BroadcastAnnounceMessage {
        message_size: u16,
        total_packets: u8,
        pgn: PGN,
    },
    /// `TP.Conn_Abort` (0xFF) — Connection Abort.
    Abort { reason: AbortReason, pgn: PGN },
}

impl ConnectionManagementMessage {
    /// Decode a TP.CM PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes, or
    /// [`DecodeError::InvalidData`] if the control byte is unknown.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        let &[b0, b1, b2, b3, b4, b5, b6, b7, ..] = pdu else {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        };
        let pgn = PGN::from_le_bytes([b5, b6, b7]);
        let cm = ConnectionManagement::try_from(b0).map_err(|_| DecodeError::InvalidData)?;
        Ok(match cm {
            ConnectionManagement::RequestToSend => Self::RequestToSend {
                message_size: u16::from_le_bytes([b1, b2]),
                total_packets: b3,
                max_packets_per_cts: b4,
                pgn,
            },
            ConnectionManagement::ClearToSend => Self::ClearToSend {
                packets_to_send: b1,
                next_packet_number: b2,
                pgn,
            },
            ConnectionManagement::EndOfMessageAcknowledgment => Self::EndOfMessageAcknowledgment {
                message_size: u16::from_le_bytes([b1, b2]),
                total_packets: b3,
                pgn,
            },
            ConnectionManagement::BroadcastAnnounceMessage => Self::BroadcastAnnounceMessage {
                message_size: u16::from_le_bytes([b1, b2]),
                total_packets: b3,
                pgn,
            },
            ConnectionManagement::Abort => Self::Abort {
                reason: AbortReason::from(b1),
                pgn,
            },
        })
    }

    /// Encode this TP.CM message into an 8-byte PDU.
    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        match *self {
            Self::RequestToSend {
                message_size,
                total_packets,
                max_packets_per_cts,
                pgn,
            } => {
                let sz = message_size.to_le_bytes();
                let p = pgn.to_le_bytes();
                [
                    ConnectionManagement::RequestToSend as u8,
                    sz[0],
                    sz[1],
                    total_packets,
                    max_packets_per_cts,
                    p[0],
                    p[1],
                    p[2],
                ]
            }
            Self::ClearToSend {
                packets_to_send,
                next_packet_number,
                pgn,
            } => {
                let p = pgn.to_le_bytes();
                [
                    ConnectionManagement::ClearToSend as u8,
                    packets_to_send,
                    next_packet_number,
                    PDU_NOT_AVAILABLE,
                    PDU_NOT_AVAILABLE,
                    p[0],
                    p[1],
                    p[2],
                ]
            }
            Self::EndOfMessageAcknowledgment {
                message_size,
                total_packets,
                pgn,
            } => {
                let sz = message_size.to_le_bytes();
                let p = pgn.to_le_bytes();
                [
                    ConnectionManagement::EndOfMessageAcknowledgment as u8,
                    sz[0],
                    sz[1],
                    total_packets,
                    PDU_NOT_AVAILABLE,
                    p[0],
                    p[1],
                    p[2],
                ]
            }
            Self::BroadcastAnnounceMessage {
                message_size,
                total_packets,
                pgn,
            } => {
                let sz = message_size.to_le_bytes();
                let p = pgn.to_le_bytes();
                [
                    ConnectionManagement::BroadcastAnnounceMessage as u8,
                    sz[0],
                    sz[1],
                    total_packets,
                    PDU_NOT_AVAILABLE,
                    p[0],
                    p[1],
                    p[2],
                ]
            }
            Self::Abort { reason, pgn } => {
                let p = pgn.to_le_bytes();
                [
                    ConnectionManagement::Abort as u8,
                    u8::from(reason),
                    PDU_NOT_AVAILABLE,
                    PDU_NOT_AVAILABLE,
                    PDU_NOT_AVAILABLE,
                    p[0],
                    p[1],
                    p[2],
                ]
            }
        }
    }
}

impl core::fmt::Display for ConnectionManagementMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::RequestToSend {
                message_size,
                total_packets,
                max_packets_per_cts,
                pgn,
            } => write!(
                f,
                "TP.CM_RTS: size={message_size} packets={total_packets} max_cts={max_packets_per_cts} PGN={pgn:?}"
            ),
            Self::ClearToSend {
                packets_to_send,
                next_packet_number,
                pgn,
            } => write!(
                f,
                "TP.CM_CTS: count={packets_to_send} next={next_packet_number} PGN={pgn:?}"
            ),
            Self::EndOfMessageAcknowledgment {
                message_size,
                total_packets,
                pgn,
            } => write!(
                f,
                "TP.CM_EndOfMsgACK: size={message_size} packets={total_packets} PGN={pgn:?}"
            ),
            Self::BroadcastAnnounceMessage {
                message_size,
                total_packets,
                pgn,
            } => write!(
                f,
                "TP.CM_BAM: size={message_size} packets={total_packets} PGN={pgn:?}"
            ),
            Self::Abort { reason, pgn } => {
                write!(f, "TP.Conn_Abort: reason={reason:?} PGN={pgn:?}")
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum BroadcastTransportState {
    ConnectionManagement,
    DataTransfer(u8),
}

/// Broadcast Announce Message (BAM) multi-frame transport session (`TP.CM_BAM` + `TP.DT`).
///
/// The buffer capacity defaults to [`DATA_MAX_LENGTH`] (1785 bytes) for full SAE J1939-21
/// compliance, or can be sized smaller via [`BroadcastTransport::new_with_capacity`] on
/// SRAM-constrained MCUs (e.g., `BroadcastTransport::<64>`).
pub struct BroadcastTransport<const N: usize = DATA_MAX_LENGTH> {
    sa: u8,
    pgn: PGN,
    data: [u8; N],
    data_length: usize,
    tail: usize,
    expected_packets: u8,
    received_packets: [u8; 32],
    state: BroadcastTransportState,
    receiving: bool,
    rx_elapsed_ms: u32,
    timed_out: bool,
}

impl BroadcastTransport<DATA_MAX_LENGTH> {
    /// Create a new BAM session with the full 1785-byte SAE J1939-21 buffer.
    #[must_use]
    pub fn new(sa: u8, pgn: PGN) -> Self {
        Self::new_with_capacity(sa, pgn)
    }
}

impl<const N: usize> BroadcastTransport<N> {
    const EFFECTIVE_CAP: usize = if N > DATA_MAX_LENGTH {
        DATA_MAX_LENGTH
    } else {
        N
    };

    /// Create a new BAM session with custom buffer capacity `N` (capped at [`DATA_MAX_LENGTH`]).
    #[must_use]
    pub fn new_with_capacity(sa: u8, pgn: PGN) -> Self {
        Self {
            sa,
            pgn,
            data: [PDU_NOT_AVAILABLE; N],
            data_length: 0,
            tail: 0,
            expected_packets: 0,
            received_packets: [0; 32],
            state: BroadcastTransportState::ConnectionManagement,
            receiving: false,
            rx_elapsed_ms: 0,
            timed_out: false,
        }
    }

    /// Populate this BAM session with payload bytes, clamping to the buffer capacity.
    #[must_use]
    pub fn with_data(mut self, data: &[u8]) -> Self {
        let len = data.len().min(Self::EFFECTIVE_CAP);
        self.set_tx_data(&data[..len]);
        self
    }

    /// Populate this BAM session with payload bytes, rejecting oversized slices instead of
    /// silently truncating them.
    ///
    /// # Errors
    /// Returns [`DecodeError::BufferTooSmall`] if `data.len()` exceeds this transport's capacity.
    pub fn try_with_data(mut self, data: &[u8]) -> Result<Self, DecodeError> {
        if data.len() > Self::EFFECTIVE_CAP {
            return Err(DecodeError::BufferTooSmall {
                required: data.len(),
                available: Self::EFFECTIVE_CAP,
            });
        }
        self.set_tx_data(data);
        Ok(self)
    }

    fn set_tx_data(&mut self, data: &[u8]) {
        let len = data.len().min(Self::EFFECTIVE_CAP);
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
        self.state = BroadcastTransportState::ConnectionManagement;
        self.receiving = false;
        self.rx_elapsed_ms = 0;
        self.timed_out = false;
    }

    /// Reset this transport session in-place so the static buffer can be reused without reallocation.
    pub fn reset(&mut self) {
        self.data.fill(PDU_NOT_AVAILABLE);
        self.data_length = 0;
        self.tail = 0;
        self.expected_packets = 0;
        self.received_packets.fill(0);
        self.state = BroadcastTransportState::ConnectionManagement;
        self.receiving = false;
        self.rx_elapsed_ms = 0;
        self.timed_out = false;
    }

    /// Returns the maximum payload capacity supported by this instance.
    #[inline]
    #[must_use]
    pub const fn capacity(&self) -> usize {
        Self::EFFECTIVE_CAP
    }

    /// Returns the source address associated with this transport session.
    #[inline]
    #[must_use]
    pub const fn sa(&self) -> u8 {
        self.sa
    }

    /// Returns the PGN associated with this transport session.
    #[inline]
    #[must_use]
    pub const fn pgn(&self) -> PGN {
        self.pgn
    }

    /// Returns `true` if a BAM reception is currently in progress (waiting for remaining `TP.DT` frames).
    #[inline]
    #[must_use]
    pub const fn is_in_progress(&self) -> bool {
        self.receiving
    }

    /// Returns `true` if the most recent BAM reception timed out via [`Self::tick`].
    #[inline]
    #[must_use]
    pub const fn has_timed_out(&self) -> bool {
        self.timed_out
    }

    /// Advance the BAM inter-packet timeout clock by `elapsed_ms` milliseconds.
    ///
    /// If a BAM reception is in progress and reaches [`TIMEOUT_T1_MS`] (750 ms) without
    /// receiving a valid `TP.DT` packet, the partial session is discarded and `true` is returned.
    pub fn tick(&mut self, elapsed_ms: u32) -> bool {
        if !self.receiving {
            return false;
        }
        self.rx_elapsed_ms = self.rx_elapsed_ms.saturating_add(elapsed_ms);
        if self.rx_elapsed_ms >= TIMEOUT_T1_MS {
            self.reset();
            self.timed_out = true;
            return true;
        }
        false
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
        if sequence == 0 {
            return;
        }
        let idx = usize::from(sequence - 1);
        if let Some(slot) = self.received_packets.get_mut(idx / 8) {
            *slot |= 1 << (idx % 8);
        }
    }

    fn is_packet_received(&self, sequence: u8) -> bool {
        if sequence == 0 {
            return false;
        }
        let idx = usize::from(sequence - 1);
        self.received_packets
            .get(idx / 8)
            .is_some_and(|&slot| (slot & (1 << (idx % 8))) != 0)
    }

    /// Returns a slice of the transport data.
    #[must_use]
    pub fn data(&self) -> &[u8] {
        &self.data[..self.tail.min(Self::EFFECTIVE_CAP)]
    }

    /// Returns the length of the transport data.
    #[inline]
    #[must_use]
    pub const fn len(&self) -> usize {
        self.tail
    }

    /// Returns `true` if the transport data is empty.
    #[inline]
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.tail == 0
    }

    #[must_use]
    pub const fn packet_count(&self) -> usize {
        self.data_length.div_ceil(DATA_FRAME_SIZE)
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
                let start = usize::from(packet) * DATA_FRAME_SIZE;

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

                let sequence = packet.saturating_add(1);
                let end = start.saturating_add(DATA_FRAME_SIZE).min(self.data_length);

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
            let &[b0, b1, b2, b3, _, b5, b6, b7, ..] = frame.as_ref() else {
                return; // Malformed CM frame
            };
            if b0 != ConnectionManagement::BroadcastAnnounceMessage as u8 {
                return;
            }
            let data_length = usize::from(u16::from_le_bytes([b1, b2]));
            let announced_packets = b3;
            let required_packets = data_length.div_ceil(DATA_FRAME_SIZE);
            if data_length == 0
                || data_length > Self::EFFECTIVE_CAP
                || announced_packets == 0
                || usize::from(announced_packets) != required_packets
            {
                return; // Invalid size or mismatched packet count
            }

            self.pgn = PGN::from_le_bytes([b5, b6, b7]);
            self.data_length = data_length;
            self.tail = 0;
            self.data.fill(PDU_NOT_AVAILABLE);
            self.received_packets.fill(0);
            self.expected_packets = announced_packets;
            self.state = BroadcastTransportState::DataTransfer(0);
            self.receiving = true;
            self.rx_elapsed_ms = 0;
            self.timed_out = false;
        } else if pgn == PGN::TransportProtocolDataTransfer {
            if !self.receiving {
                return; // Stray DT without an active BAM session
            }
            let &[sequence, ref data_chunk @ ..] = frame.as_ref() else {
                return; // Malformed DT frame
            };
            if data_chunk.is_empty() {
                return;
            }

            // Validate sequence number: must be 1..=expected_packets
            if sequence == 0 || sequence > self.expected_packets {
                return; // Invalid sequence
            }

            let start = usize::from(sequence - 1) * DATA_FRAME_SIZE;
            let needed = self.data_length.saturating_sub(start).min(DATA_FRAME_SIZE);
            if data_chunk.len() < needed {
                return; // Truncated DT frame
            }

            let copy_len = data_chunk.len().min(self.data_length.saturating_sub(start));
            let end = start + copy_len;

            self.data[start..end].copy_from_slice(&data_chunk[..copy_len]);
            self.tail = self.tail.max(end);
            self.mark_packet_received(sequence);
            self.rx_elapsed_ms = 0;
            if self.is_complete() {
                self.receiving = false;
            }
        }
    }
}

impl<const N: usize> AsRef<[u8]> for BroadcastTransport<N> {
    fn as_ref(&self) -> &[u8] {
        self.data()
    }
}

impl<const N: usize> Iterator for BroadcastTransport<N> {
    type Item = Frame;

    fn next(&mut self) -> Option<Self::Item> {
        if self.data_length == 0 {
            return None;
        }
        match self.state {
            BroadcastTransportState::ConnectionManagement => Some(self.next_frame()),
            BroadcastTransportState::DataTransfer(packet) => {
                if usize::from(packet) * DATA_FRAME_SIZE >= self.data_length {
                    None
                } else {
                    Some(self.next_frame())
                }
            }
        }
    }
}

/// Lifecycle state of a peer-to-peer SAE J1939-21 RTS/CTS transport session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum PeerTransportState {
    /// Session created, no RTS sent/received yet.
    Idle,
    /// Sender is waiting for CTS (or CTS hold) / `EOM_ACK` from the receiver.
    WaitingForCts,
    /// Sender is actively transmitting TP.DT frames in the current CTS window.
    SendingData,
    /// Receiver is actively collecting TP.DT frames in the current CTS window.
    ReceivingData,
    /// Transfer finished successfully (`EOM_ACK` sent or received).
    Completed,
    /// Transfer aborted with the given reason.
    Aborted(AbortReason),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PeerRole {
    Sender,
    Receiver,
}

/// Peer-to-peer SAE J1939-21 Transport Protocol (RTS / CTS / DT / `EOM_ACK` / Abort).
///
/// Works in `no_std` environments with a static buffer (default [`DATA_MAX_LENGTH`] = 1785 bytes,
/// or custom capacity via [`PeerTransport::try_new_sender`] /
/// [`PeerTransport::new_receiver_with_capacity`]).
pub struct PeerTransport<const N: usize = DATA_MAX_LENGTH> {
    role: PeerRole,
    local_sa: u8,
    peer_sa: u8,
    pgn: PGN,
    data: [u8; N],
    data_length: usize,
    total_packets: u8,
    max_packets_per_cts: u8,
    negotiated_max_packets_per_cts: u8,
    max_retransmits: u8,
    retransmit_count: u8,
    highest_seq_sent: u8,
    next_seq: u8,
    window_remaining: u8,
    on_hold: bool,
    awaiting_window_start: bool,
    elapsed_ms: u32,
    state: PeerTransportState,
}

impl PeerTransport<DATA_MAX_LENGTH> {
    /// Create a peer-to-peer sender session for transmitting `data` to `da` with full 1785-byte capacity.
    #[must_use]
    pub fn new_sender(sa: u8, da: u8, pgn: PGN, data: &[u8]) -> Self {
        let len = data.len().min(DATA_MAX_LENGTH);
        let mut buf = [PDU_NOT_AVAILABLE; DATA_MAX_LENGTH];
        buf[..len].copy_from_slice(&data[..len]);
        #[allow(clippy::cast_possible_truncation)]
        let total_packets = len.div_ceil(DATA_FRAME_SIZE) as u8;
        Self {
            role: PeerRole::Sender,
            local_sa: sa,
            peer_sa: da,
            pgn,
            data: buf,
            data_length: len,
            total_packets,
            max_packets_per_cts: PDU_NOT_AVAILABLE,
            negotiated_max_packets_per_cts: PDU_NOT_AVAILABLE,
            max_retransmits: DEFAULT_MAX_RETRANSMITS,
            retransmit_count: 0,
            highest_seq_sent: 0,
            next_seq: 1,
            window_remaining: 0,
            on_hold: false,
            awaiting_window_start: false,
            elapsed_ms: 0,
            state: PeerTransportState::Idle,
        }
    }

    /// Create a peer-to-peer receiver session expecting a transfer from `peer_sa` to `local_sa`
    /// with full 1785-byte capacity.
    #[must_use]
    pub fn new_receiver(local_sa: u8, peer_sa: u8) -> Self {
        Self::new_receiver_with_capacity(local_sa, peer_sa)
    }
}

impl<const N: usize> PeerTransport<N> {
    const EFFECTIVE_CAP: usize = if N > DATA_MAX_LENGTH {
        DATA_MAX_LENGTH
    } else {
        N
    };

    /// Create a peer-to-peer sender session with custom buffer capacity `N`, rejecting empty or
    /// oversized payloads instead of silently truncating them.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `data` is empty, or
    /// [`DecodeError::BufferTooSmall`] if `data.len()` exceeds this instance's capacity.
    pub fn try_new_sender(sa: u8, da: u8, pgn: PGN, data: &[u8]) -> Result<Self, DecodeError> {
        if data.is_empty() {
            return Err(DecodeError::InvalidLength {
                expected: 1,
                actual: 0,
            });
        }
        if data.len() > Self::EFFECTIVE_CAP {
            return Err(DecodeError::BufferTooSmall {
                required: data.len(),
                available: Self::EFFECTIVE_CAP,
            });
        }
        let mut buf = [PDU_NOT_AVAILABLE; N];
        buf[..data.len()].copy_from_slice(data);
        #[allow(clippy::cast_possible_truncation)]
        let total_packets = data.len().div_ceil(DATA_FRAME_SIZE) as u8;
        Ok(Self {
            role: PeerRole::Sender,
            local_sa: sa,
            peer_sa: da,
            pgn,
            data: buf,
            data_length: data.len(),
            total_packets,
            max_packets_per_cts: PDU_NOT_AVAILABLE,
            negotiated_max_packets_per_cts: PDU_NOT_AVAILABLE,
            max_retransmits: DEFAULT_MAX_RETRANSMITS,
            retransmit_count: 0,
            highest_seq_sent: 0,
            next_seq: 1,
            window_remaining: 0,
            on_hold: false,
            awaiting_window_start: false,
            elapsed_ms: 0,
            state: PeerTransportState::Idle,
        })
    }

    /// Create a peer-to-peer receiver session with custom buffer capacity `N`
    /// (capped at [`DATA_MAX_LENGTH`]).
    #[must_use]
    pub fn new_receiver_with_capacity(local_sa: u8, peer_sa: u8) -> Self {
        Self {
            role: PeerRole::Receiver,
            local_sa,
            peer_sa,
            pgn: PGN::Other(0),
            data: [PDU_NOT_AVAILABLE; N],
            data_length: 0,
            total_packets: 0,
            max_packets_per_cts: PDU_NOT_AVAILABLE,
            negotiated_max_packets_per_cts: PDU_NOT_AVAILABLE,
            max_retransmits: DEFAULT_MAX_RETRANSMITS,
            retransmit_count: 0,
            highest_seq_sent: 0,
            next_seq: 1,
            window_remaining: 0,
            on_hold: false,
            awaiting_window_start: false,
            elapsed_ms: 0,
            state: PeerTransportState::Idle,
        }
    }

    /// Limit the maximum number of packets requested or allowed per CTS window (`1..=255`).
    #[must_use]
    pub const fn with_max_packets_per_cts(mut self, max_packets: u8) -> Self {
        self.max_packets_per_cts = if max_packets == 0 { 1 } else { max_packets };
        self
    }

    /// Configure the maximum number of CTS retransmit requests tolerated before aborting with
    /// [`AbortReason::MaxRetransmit`].
    #[must_use]
    pub const fn with_max_retransmits(mut self, max_retransmits: u8) -> Self {
        self.max_retransmits = max_retransmits;
        self
    }

    /// Reset this session back to [`PeerTransportState::Idle`] in-place so the static buffer
    /// can be reused across transfers.
    pub fn reset(&mut self) {
        if self.role == PeerRole::Receiver {
            self.data.fill(PDU_NOT_AVAILABLE);
            self.data_length = 0;
            self.total_packets = 0;
            self.pgn = PGN::Other(0);
        }
        self.negotiated_max_packets_per_cts = self.max_packets_per_cts;
        self.retransmit_count = 0;
        self.highest_seq_sent = 0;
        self.next_seq = 1;
        self.window_remaining = 0;
        self.on_hold = false;
        self.awaiting_window_start = false;
        self.elapsed_ms = 0;
        self.state = PeerTransportState::Idle;
    }

    /// Returns the maximum payload capacity supported by this instance.
    #[inline]
    #[must_use]
    pub const fn capacity(&self) -> usize {
        Self::EFFECTIVE_CAP
    }

    /// Returns the current session state.
    #[inline]
    #[must_use]
    pub const fn state(&self) -> PeerTransportState {
        self.state
    }

    /// Returns `true` if the transfer completed successfully.
    #[inline]
    #[must_use]
    pub const fn is_complete(&self) -> bool {
        matches!(self.state, PeerTransportState::Completed)
    }

    /// Returns the PGN transferred in this session.
    #[inline]
    #[must_use]
    pub const fn pgn(&self) -> PGN {
        self.pgn
    }

    /// Returns the payload bytes (full payload once [`Self::is_complete`] is `true`).
    #[must_use]
    pub fn data(&self) -> &[u8] {
        &self.data[..self.data_length.min(Self::EFFECTIVE_CAP)]
    }

    /// Returns the message length in bytes.
    #[inline]
    #[must_use]
    pub const fn len(&self) -> usize {
        self.data_length
    }

    /// Returns `true` if the message has zero bytes.
    #[inline]
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.data_length == 0
    }

    /// Advance the SAE J1939-21 protocol timer by `elapsed_ms` milliseconds.
    ///
    /// Enforces `T1` (750 ms inter-packet DT), `T2` (1250 ms first DT after CTS),
    /// `T3` (1250 ms waiting for CTS/`EOM_ACK`), and `T4` (1050 ms waiting for CTS after CTS Hold).
    /// When a timeout fires, the session transitions to [`PeerTransportState::Aborted`] with
    /// [`AbortReason::Timeout`] and returns the `TP.Conn_Abort` frame to transmit.
    pub fn tick(&mut self, elapsed_ms: u32) -> Option<Frame> {
        let deadline = match (self.role, self.state) {
            (PeerRole::Sender, PeerTransportState::WaitingForCts) => {
                if self.on_hold {
                    TIMEOUT_T4_MS
                } else {
                    TIMEOUT_T3_MS
                }
            }
            (PeerRole::Receiver, PeerTransportState::ReceivingData) => {
                if self.awaiting_window_start {
                    TIMEOUT_T2_MS
                } else {
                    TIMEOUT_T1_MS
                }
            }
            _ => return None,
        };

        self.elapsed_ms = self.elapsed_ms.saturating_add(elapsed_ms);
        if self.elapsed_ms >= deadline {
            return Some(self.abort_frame(AbortReason::Timeout));
        }
        None
    }

    fn build_cm_frame(&self, cm: ConnectionManagementMessage) -> Frame {
        FrameBuilder::new(
            IdBuilder::from_pgn(PGN::TransportProtocolConnectionManagement)
                .priority(7)
                .sa(self.local_sa)
                .da(self.peer_sa)
                .build(),
        )
        .copy_from_slice(&cm.to_pdu())
        .build()
    }

    /// Build the initial `TP.CM_RTS` frame (sender role) and transition to `WaitingForCts`.
    ///
    /// If the sender has zero bytes to send, transitions to `Aborted(TotalSizeTooLarge)` and
    /// returns an abort frame instead of emitting an invalid 0-byte RTS.
    pub fn rts_frame(&mut self) -> Frame {
        if self.data_length == 0 || self.total_packets == 0 {
            return self.abort_frame(AbortReason::TotalSizeTooLarge);
        }
        self.state = PeerTransportState::WaitingForCts;
        self.elapsed_ms = 0;
        self.on_hold = false;
        self.retransmit_count = 0;
        self.highest_seq_sent = 0;
        self.next_seq = 1;
        #[allow(clippy::cast_possible_truncation)]
        let message_size = self.data_length as u16;
        self.build_cm_frame(ConnectionManagementMessage::RequestToSend {
            message_size,
            total_packets: self.total_packets,
            max_packets_per_cts: self.max_packets_per_cts,
            pgn: self.pgn,
        })
    }

    /// Abort the session locally and return the `TP.Conn_Abort` frame to send to the peer.
    pub fn abort_frame(&mut self, reason: AbortReason) -> Frame {
        self.state = PeerTransportState::Aborted(reason);
        self.elapsed_ms = 0;
        self.build_cm_frame(ConnectionManagementMessage::Abort {
            reason,
            pgn: self.pgn,
        })
    }

    /// Produce the next TP.DT frame allowed by the active CTS window (sender role).
    ///
    /// Returns `None` once the current CTS window is exhausted (transitioning back to
    /// [`PeerTransportState::WaitingForCts`]) or when not in [`PeerTransportState::SendingData`].
    pub fn next_data_frame(&mut self) -> Option<Frame> {
        if self.role != PeerRole::Sender || self.state != PeerTransportState::SendingData {
            return None;
        }
        if self.window_remaining == 0 || self.next_seq == 0 || self.next_seq > self.total_packets {
            self.state = PeerTransportState::WaitingForCts;
            self.elapsed_ms = 0;
            return None;
        }

        let seq = self.next_seq;
        let start = usize::from(seq - 1) * DATA_FRAME_SIZE;
        let end = start.saturating_add(DATA_FRAME_SIZE).min(self.data_length);

        let mut builder = FrameBuilder::new(
            IdBuilder::from_pgn(PGN::TransportProtocolDataTransfer)
                .priority(7)
                .sa(self.local_sa)
                .da(self.peer_sa)
                .build(),
        );
        let payload = builder.as_mut();
        payload[0] = seq;
        let chunk = &self.data[start..end];
        payload[1..=chunk.len()].copy_from_slice(chunk);

        // Compare the sent sequence directly: with 255 packets `next_seq` is a `u8` and
        // saturates at 255, so `next_seq > total_packets` would never become true.
        let is_last_packet = seq >= self.total_packets;
        self.highest_seq_sent = self.highest_seq_sent.max(seq);
        self.next_seq = self.next_seq.saturating_add(1);
        self.window_remaining -= 1;
        if self.window_remaining == 0 || is_last_packet || self.next_seq > self.total_packets {
            self.state = PeerTransportState::WaitingForCts;
            self.elapsed_ms = 0;
        }

        Some(builder.set_len(8).build())
    }

    /// Process an incoming TP.CM or TP.DT frame from the peer.
    ///
    /// Returns `Some(frame)` when the protocol requires sending an immediate response
    /// (`CTS`, `EndOfMessageAcknowledgment`, or `Abort`).
    pub fn on_frame(&mut self, frame: &Frame) -> Option<Frame> {
        if frame.id().source_address() != self.peer_sa
            || frame.id().destination_address() != Some(self.local_sa)
        {
            return None;
        }

        match self.role {
            PeerRole::Sender => self.handle_sender_frame(frame),
            PeerRole::Receiver => self.handle_receiver_frame(frame),
        }
    }

    fn handle_sender_frame(&mut self, frame: &Frame) -> Option<Frame> {
        if frame.id().pgn() != PGN::TransportProtocolConnectionManagement {
            return None;
        }
        if !matches!(
            self.state,
            PeerTransportState::WaitingForCts | PeerTransportState::SendingData
        ) {
            return None;
        }
        let cm = ConnectionManagementMessage::try_from_pdu(frame.as_ref()).ok()?;
        match cm {
            ConnectionManagementMessage::ClearToSend {
                packets_to_send,
                next_packet_number,
                pgn,
            } => {
                if pgn != self.pgn {
                    return None;
                }
                if self.state == PeerTransportState::SendingData {
                    return Some(self.abort_frame(AbortReason::CtsDuringTransfer));
                }
                if packets_to_send == 0 {
                    // CTS Hold: stay in WaitingForCts with T4 timer
                    self.state = PeerTransportState::WaitingForCts;
                    self.on_hold = true;
                    self.elapsed_ms = 0;
                    return None;
                }
                if next_packet_number == 0 || next_packet_number > self.total_packets {
                    return Some(self.abort_frame(AbortReason::BadSequence));
                }
                if next_packet_number <= self.highest_seq_sent {
                    if self.retransmit_count >= self.max_retransmits {
                        return Some(self.abort_frame(AbortReason::MaxRetransmit));
                    }
                    self.retransmit_count += 1;
                }
                self.next_seq = next_packet_number;
                self.window_remaining = packets_to_send.min(self.max_packets_per_cts);
                self.on_hold = false;
                self.elapsed_ms = 0;
                self.state = PeerTransportState::SendingData;
                None
            }
            ConnectionManagementMessage::EndOfMessageAcknowledgment {
                message_size,
                total_packets,
                pgn,
            } => {
                if pgn == self.pgn
                    && usize::from(message_size) == self.data_length
                    && total_packets == self.total_packets
                {
                    self.state = PeerTransportState::Completed;
                    self.elapsed_ms = 0;
                }
                None
            }
            ConnectionManagementMessage::Abort { reason, pgn } => {
                if pgn == self.pgn {
                    self.state = PeerTransportState::Aborted(reason);
                    self.elapsed_ms = 0;
                }
                None
            }
            _ => None,
        }
    }

    fn handle_receiver_frame(&mut self, frame: &Frame) -> Option<Frame> {
        match frame.id().pgn() {
            PGN::TransportProtocolConnectionManagement => self.handle_receiver_cm(frame),
            PGN::TransportProtocolDataTransfer => self.handle_receiver_dt(frame),
            _ => None,
        }
    }

    fn handle_receiver_cm(&mut self, frame: &Frame) -> Option<Frame> {
        let cm = ConnectionManagementMessage::try_from_pdu(frame.as_ref()).ok()?;
        match cm {
            ConnectionManagementMessage::RequestToSend {
                message_size,
                total_packets,
                max_packets_per_cts,
                pgn,
            } => {
                if self.state == PeerTransportState::ReceivingData {
                    return Some(self.abort_frame(AbortReason::AlreadyInSession));
                }
                self.pgn = pgn;
                let size = usize::from(message_size);
                let required_packets = size.div_ceil(DATA_FRAME_SIZE);
                if size == 0
                    || size > Self::EFFECTIVE_CAP
                    || total_packets == 0
                    || usize::from(total_packets) != required_packets
                {
                    return Some(self.abort_frame(AbortReason::TotalSizeTooLarge));
                }
                self.data.fill(PDU_NOT_AVAILABLE);
                self.data_length = size;
                self.total_packets = total_packets;
                self.next_seq = 1;
                let sender_cap = if max_packets_per_cts == 0 {
                    total_packets
                } else {
                    max_packets_per_cts
                };
                self.negotiated_max_packets_per_cts =
                    self.max_packets_per_cts.min(sender_cap).max(1);
                let window = self
                    .negotiated_max_packets_per_cts
                    .min(total_packets)
                    .max(1);
                self.window_remaining = window;
                self.awaiting_window_start = true;
                self.elapsed_ms = 0;
                self.state = PeerTransportState::ReceivingData;
                Some(
                    self.build_cm_frame(ConnectionManagementMessage::ClearToSend {
                        packets_to_send: window,
                        next_packet_number: 1,
                        pgn: self.pgn,
                    }),
                )
            }
            ConnectionManagementMessage::Abort { reason, pgn } => {
                if self.state == PeerTransportState::ReceivingData && pgn == self.pgn {
                    self.state = PeerTransportState::Aborted(reason);
                    self.elapsed_ms = 0;
                }
                None
            }
            _ => None,
        }
    }

    fn handle_receiver_dt(&mut self, frame: &Frame) -> Option<Frame> {
        if self.state != PeerTransportState::ReceivingData {
            return Some(self.abort_frame(AbortReason::UnexpectedDt));
        }
        let &[seq, ref chunk @ ..] = frame.as_ref() else {
            return Some(self.abort_frame(AbortReason::BadSequence));
        };
        if chunk.is_empty() {
            return Some(self.abort_frame(AbortReason::BadSequence));
        }
        if seq != self.next_seq {
            let reason = if seq < self.next_seq {
                AbortReason::DuplicateSequence
            } else {
                AbortReason::BadSequence
            };
            return Some(self.abort_frame(reason));
        }

        let start = usize::from(seq.saturating_sub(1)) * DATA_FRAME_SIZE;
        let needed = self.data_length.saturating_sub(start).min(DATA_FRAME_SIZE);
        if chunk.len() < needed {
            return Some(self.abort_frame(AbortReason::BadSequence));
        }
        let end = start.saturating_add(chunk.len()).min(self.data_length);
        let copy_len = end.saturating_sub(start);
        self.data[start..end].copy_from_slice(&chunk[..copy_len]);

        // `next_seq` is a `u8`; on a full 255-packet message it saturates at 255 instead of
        // becoming 256, so check the received sequence number as well.
        let is_last_packet = seq >= self.total_packets;
        self.next_seq = self.next_seq.saturating_add(1);
        self.window_remaining = self.window_remaining.saturating_sub(1);
        self.awaiting_window_start = false;
        self.elapsed_ms = 0;

        if is_last_packet || self.next_seq > self.total_packets {
            self.state = PeerTransportState::Completed;
            #[allow(clippy::cast_possible_truncation)]
            let message_size = self.data_length as u16;
            return Some(self.build_cm_frame(
                ConnectionManagementMessage::EndOfMessageAcknowledgment {
                    message_size,
                    total_packets: self.total_packets,
                    pgn: self.pgn,
                },
            ));
        }

        if self.window_remaining == 0 {
            let remaining = self
                .total_packets
                .saturating_sub(self.next_seq)
                .saturating_add(1);
            let window = self.negotiated_max_packets_per_cts.min(remaining).max(1);
            self.window_remaining = window;
            self.awaiting_window_start = true;
            return Some(
                self.build_cm_frame(ConnectionManagementMessage::ClearToSend {
                    packets_to_send: window,
                    next_packet_number: self.next_seq,
                    pgn: self.pgn,
                }),
            );
        }
        None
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

    #[test]
    fn test_broadcast_transport_iterator() {
        let data = [0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09];
        let tx = BroadcastTransport::new(0x01, PGN::AddressClaimed).with_data(&data);
        let mut rx = BroadcastTransport::new(0x01, PGN::Request);

        let mut count = 0usize;
        for frame in tx {
            rx.from_frame(&frame);
            count += 1;
        }
        assert_eq!(count, 3); // 1 BAM CM + 2 DT
        assert!(rx.is_complete());
        assert_eq!(rx.pgn(), PGN::AddressClaimed);
        assert_eq!(rx.data(), &data);

        // Empty transport yields 0 frames
        let mut empty = BroadcastTransport::new(0x01, PGN::Request);
        assert!(empty.next().is_none());
    }

    #[test]
    fn test_abort_reason_roundtrip() {
        let known = [
            (1, AbortReason::AlreadyInSession),
            (2, AbortReason::SystemResources),
            (3, AbortReason::Timeout),
            (4, AbortReason::CtsDuringTransfer),
            (5, AbortReason::MaxRetransmit),
            (6, AbortReason::UnexpectedDt),
            (7, AbortReason::BadSequence),
            (8, AbortReason::DuplicateSequence),
            (9, AbortReason::TotalSizeTooLarge),
        ];
        for (code, reason) in known {
            assert_eq!(AbortReason::from(code), reason);
            assert_eq!(u8::from(reason), code);
        }
        assert_eq!(AbortReason::from(0x42), AbortReason::Other(0x42));
        assert_eq!(u8::from(AbortReason::Other(0x42)), 0x42);
    }

    #[test]
    fn test_connection_management_message_roundtrip_and_errors() {
        let cases = [
            ConnectionManagementMessage::RequestToSend {
                message_size: 30,
                total_packets: 5,
                max_packets_per_cts: 2,
                pgn: PGN::VehicleIdentification,
            },
            ConnectionManagementMessage::ClearToSend {
                packets_to_send: 2,
                next_packet_number: 3,
                pgn: PGN::VehicleIdentification,
            },
            ConnectionManagementMessage::EndOfMessageAcknowledgment {
                message_size: 30,
                total_packets: 5,
                pgn: PGN::VehicleIdentification,
            },
            ConnectionManagementMessage::BroadcastAnnounceMessage {
                message_size: 14,
                total_packets: 2,
                pgn: PGN::DiagnosticMessage1,
            },
            ConnectionManagementMessage::Abort {
                reason: AbortReason::Timeout,
                pgn: PGN::ComponentIdentification,
            },
        ];

        for msg in cases {
            let pdu = msg.to_pdu();
            let parsed = ConnectionManagementMessage::try_from_pdu(&pdu).expect("valid CM PDU");
            assert_eq!(parsed, msg);
        }

        assert_eq!(
            ConnectionManagementMessage::try_from_pdu(&[0x20, 0x09, 0x00]),
            Err(DecodeError::InvalidLength {
                expected: 8,
                actual: 3,
            })
        );
        assert_eq!(
            ConnectionManagementMessage::try_from_pdu(&[0x99, 0, 0, 0, 0, 0, 0, 0]),
            Err(DecodeError::InvalidData)
        );
    }

    #[test]
    fn test_peer_transport_multi_window_rts_cts_roundtrip() {
        let mut payload = [0u8; 30];
        for (i, b) in payload.iter_mut().enumerate() {
            #[allow(clippy::cast_possible_truncation)]
            {
                *b = (i as u8).wrapping_add(0x10);
            }
        }

        let mut sender =
            PeerTransport::new_sender(0x10, 0x20, PGN::VehicleIdentification, &payload)
                .with_max_packets_per_cts(2);
        let mut receiver = PeerTransport::new_receiver(0x20, 0x10).with_max_packets_per_cts(2);

        assert_eq!(sender.state(), PeerTransportState::Idle);
        assert_eq!(receiver.state(), PeerTransportState::Idle);

        // Sender initiates RTS
        let rts = sender.rts_frame();
        assert_eq!(sender.state(), PeerTransportState::WaitingForCts);

        // Receiver responds with CTS(2, next=1)
        let cts1 = receiver.on_frame(&rts).expect("CTS 1");
        assert_eq!(receiver.state(), PeerTransportState::ReceivingData);
        assert_eq!(
            ConnectionManagementMessage::try_from_pdu(cts1.as_ref()).expect("valid CTS"),
            ConnectionManagementMessage::ClearToSend {
                packets_to_send: 2,
                next_packet_number: 1,
                pgn: PGN::VehicleIdentification,
            }
        );

        // Sender handles CTS 1 -> sends packets 1 and 2
        assert!(sender.on_frame(&cts1).is_none());
        assert_eq!(sender.state(), PeerTransportState::SendingData);

        let dt1 = sender.next_data_frame().expect("DT 1");
        assert_eq!(dt1.as_ref()[0], 1);
        assert!(receiver.on_frame(&dt1).is_none());

        let dt2 = sender.next_data_frame().expect("DT 2");
        assert_eq!(dt2.as_ref()[0], 2);
        assert_eq!(sender.state(), PeerTransportState::WaitingForCts);
        assert!(sender.next_data_frame().is_none());

        // Receiver responds with CTS(2, next=3)
        let cts2 = receiver.on_frame(&dt2).expect("CTS 2");
        assert_eq!(
            ConnectionManagementMessage::try_from_pdu(cts2.as_ref()).expect("valid CTS"),
            ConnectionManagementMessage::ClearToSend {
                packets_to_send: 2,
                next_packet_number: 3,
                pgn: PGN::VehicleIdentification,
            }
        );

        // Sender handles CTS 2 -> sends packets 3 and 4
        assert!(sender.on_frame(&cts2).is_none());
        let dt3 = sender.next_data_frame().expect("DT 3");
        assert!(receiver.on_frame(&dt3).is_none());
        let dt4 = sender.next_data_frame().expect("DT 4");
        let cts3 = receiver.on_frame(&dt4).expect("CTS 3");
        assert_eq!(
            ConnectionManagementMessage::try_from_pdu(cts3.as_ref()).expect("valid CTS"),
            ConnectionManagementMessage::ClearToSend {
                packets_to_send: 1,
                next_packet_number: 5,
                pgn: PGN::VehicleIdentification,
            }
        );

        // Sender handles CTS 3 -> sends final packet 5
        assert!(sender.on_frame(&cts3).is_none());
        let dt5 = sender.next_data_frame().expect("DT 5");
        assert_eq!(dt5.as_ref()[0], 5);

        // Receiver completes and sends EOM_ACK
        let eom = receiver.on_frame(&dt5).expect("EOM_ACK");
        assert!(receiver.is_complete());
        assert_eq!(receiver.pgn(), PGN::VehicleIdentification);
        assert_eq!(receiver.len(), 30);
        assert_eq!(receiver.data(), &payload);

        // Sender processes EOM_ACK and completes
        assert!(sender.on_frame(&eom).is_none());
        assert!(sender.is_complete());
    }

    #[test]
    fn test_peer_transport_cts_hold_and_retransmit() {
        let payload = [0xAA; 16]; // 3 packets
        let mut sender =
            PeerTransport::new_sender(0x10, 0x20, PGN::ComponentIdentification, &payload);
        let _rts = sender.rts_frame();

        // CTS Hold (packets_to_send == 0) keeps sender in WaitingForCts
        let hold_frame = FrameBuilder::new(
            IdBuilder::from_pgn(PGN::TransportProtocolConnectionManagement)
                .priority(7)
                .sa(0x20)
                .da(0x10)
                .build(),
        )
        .copy_from_slice(
            &ConnectionManagementMessage::ClearToSend {
                packets_to_send: 0,
                next_packet_number: 0xFF,
                pgn: PGN::ComponentIdentification,
            }
            .to_pdu(),
        )
        .build();
        assert!(sender.on_frame(&hold_frame).is_none());
        assert_eq!(sender.state(), PeerTransportState::WaitingForCts);
        assert!(sender.next_data_frame().is_none());

        // Resume with CTS(2, next=1)
        let cts1 = FrameBuilder::new(
            IdBuilder::from_pgn(PGN::TransportProtocolConnectionManagement)
                .priority(7)
                .sa(0x20)
                .da(0x10)
                .build(),
        )
        .copy_from_slice(
            &ConnectionManagementMessage::ClearToSend {
                packets_to_send: 2,
                next_packet_number: 1,
                pgn: PGN::ComponentIdentification,
            }
            .to_pdu(),
        )
        .build();
        assert!(sender.on_frame(&cts1).is_none());
        assert_eq!(sender.next_data_frame().expect("DT 1").as_ref()[0], 1);
        assert_eq!(sender.next_data_frame().expect("DT 2").as_ref()[0], 2);
        assert_eq!(sender.state(), PeerTransportState::WaitingForCts);

        // Request retransmit starting from packet 2
        let cts_retx = FrameBuilder::new(
            IdBuilder::from_pgn(PGN::TransportProtocolConnectionManagement)
                .priority(7)
                .sa(0x20)
                .da(0x10)
                .build(),
        )
        .copy_from_slice(
            &ConnectionManagementMessage::ClearToSend {
                packets_to_send: 2,
                next_packet_number: 2,
                pgn: PGN::ComponentIdentification,
            }
            .to_pdu(),
        )
        .build();
        assert!(sender.on_frame(&cts_retx).is_none());
        assert_eq!(sender.next_data_frame().expect("DT 2 retx").as_ref()[0], 2);
        assert_eq!(sender.next_data_frame().expect("DT 3").as_ref()[0], 3);
    }

    #[test]
    fn test_peer_transport_aborts_and_filtering() {
        // 1. Peer filtering: wrong SA/DA ignored
        let mut rx = PeerTransport::new_receiver(0x20, 0x10);
        let wrong_sa_rts = FrameBuilder::new(
            IdBuilder::from_pgn(PGN::TransportProtocolConnectionManagement)
                .sa(0x99)
                .da(0x20)
                .build(),
        )
        .copy_from_slice(
            &ConnectionManagementMessage::RequestToSend {
                message_size: 14,
                total_packets: 2,
                max_packets_per_cts: 2,
                pgn: PGN::VehicleIdentification,
            }
            .to_pdu(),
        )
        .build();
        assert!(rx.on_frame(&wrong_sa_rts).is_none());
        assert_eq!(rx.state(), PeerTransportState::Idle);

        // 2. Oversized RTS -> TotalSizeTooLarge abort
        let huge_rts = FrameBuilder::new(
            IdBuilder::from_pgn(PGN::TransportProtocolConnectionManagement)
                .sa(0x10)
                .da(0x20)
                .build(),
        )
        .copy_from_slice(
            &ConnectionManagementMessage::RequestToSend {
                message_size: 2000,
                total_packets: 255,
                max_packets_per_cts: 255,
                pgn: PGN::VehicleIdentification,
            }
            .to_pdu(),
        )
        .build();
        let abort = rx.on_frame(&huge_rts).expect("abort frame");
        assert_eq!(
            rx.state(),
            PeerTransportState::Aborted(AbortReason::TotalSizeTooLarge)
        );
        assert_eq!(
            ConnectionManagementMessage::try_from_pdu(abort.as_ref()).expect("valid abort"),
            ConnectionManagementMessage::Abort {
                reason: AbortReason::TotalSizeTooLarge,
                pgn: PGN::VehicleIdentification,
            }
        );

        // 3. Receiver unexpected DT while Idle -> UnexpectedDt abort
        let mut rx2 = PeerTransport::new_receiver(0x20, 0x10);
        let dt1 = FrameBuilder::new(
            IdBuilder::from_pgn(PGN::TransportProtocolDataTransfer)
                .sa(0x10)
                .da(0x20)
                .build(),
        )
        .copy_from_slice(&[1, 0, 0, 0, 0, 0, 0, 0])
        .build();
        let _ = rx2.on_frame(&dt1).expect("unexpected DT abort");
        assert_eq!(
            rx2.state(),
            PeerTransportState::Aborted(AbortReason::UnexpectedDt)
        );

        // 4. Receiver bad sequence (gap) and duplicate sequence
        let mut rx3 = PeerTransport::new_receiver(0x20, 0x10);
        let valid_rts = FrameBuilder::new(
            IdBuilder::from_pgn(PGN::TransportProtocolConnectionManagement)
                .sa(0x10)
                .da(0x20)
                .build(),
        )
        .copy_from_slice(
            &ConnectionManagementMessage::RequestToSend {
                message_size: 21,
                total_packets: 3,
                max_packets_per_cts: 3,
                pgn: PGN::VehicleIdentification,
            }
            .to_pdu(),
        )
        .build();
        let _ = rx3.on_frame(&valid_rts).expect("CTS");
        let dt2 = FrameBuilder::new(
            IdBuilder::from_pgn(PGN::TransportProtocolDataTransfer)
                .sa(0x10)
                .da(0x20)
                .build(),
        )
        .copy_from_slice(&[2, 0, 0, 0, 0, 0, 0, 0])
        .build();
        let _ = rx3.on_frame(&dt2).expect("bad seq abort");
        assert_eq!(
            rx3.state(),
            PeerTransportState::Aborted(AbortReason::BadSequence)
        );

        let mut rx4 = PeerTransport::new_receiver(0x20, 0x10);
        let _ = rx4.on_frame(&valid_rts).expect("CTS");
        assert!(rx4.on_frame(&dt1).is_none());
        let _ = rx4.on_frame(&dt1).expect("dup seq abort");
        assert_eq!(
            rx4.state(),
            PeerTransportState::Aborted(AbortReason::DuplicateSequence)
        );
    }

    #[test]
    fn test_peer_transport_sender_aborts() {
        // CTS during transfer -> CtsDuringTransfer; invalid seq -> BadSequence; peer Abort -> Aborted
        let mut tx = PeerTransport::new_sender(0x10, 0x20, PGN::VehicleIdentification, &[0x55; 14]);
        let _ = tx.rts_frame();
        let cts = FrameBuilder::new(
            IdBuilder::from_pgn(PGN::TransportProtocolConnectionManagement)
                .sa(0x20)
                .da(0x10)
                .build(),
        )
        .copy_from_slice(
            &ConnectionManagementMessage::ClearToSend {
                packets_to_send: 2,
                next_packet_number: 1,
                pgn: PGN::VehicleIdentification,
            }
            .to_pdu(),
        )
        .build();
        assert!(tx.on_frame(&cts).is_none());
        assert_eq!(tx.state(), PeerTransportState::SendingData);
        let _ = tx.on_frame(&cts).expect("CTS during transfer abort");
        assert_eq!(
            tx.state(),
            PeerTransportState::Aborted(AbortReason::CtsDuringTransfer)
        );

        let mut tx2 =
            PeerTransport::new_sender(0x10, 0x20, PGN::VehicleIdentification, &[0x55; 14]);
        let _ = tx2.rts_frame();
        let bad_cts = FrameBuilder::new(
            IdBuilder::from_pgn(PGN::TransportProtocolConnectionManagement)
                .sa(0x20)
                .da(0x10)
                .build(),
        )
        .copy_from_slice(
            &ConnectionManagementMessage::ClearToSend {
                packets_to_send: 1,
                next_packet_number: 99,
                pgn: PGN::VehicleIdentification,
            }
            .to_pdu(),
        )
        .build();
        let _ = tx2.on_frame(&bad_cts).expect("bad seq abort");
        assert_eq!(
            tx2.state(),
            PeerTransportState::Aborted(AbortReason::BadSequence)
        );

        let mut tx3 =
            PeerTransport::new_sender(0x10, 0x20, PGN::VehicleIdentification, &[0x55; 14]);
        let _ = tx3.rts_frame();
        let peer_abort = FrameBuilder::new(
            IdBuilder::from_pgn(PGN::TransportProtocolConnectionManagement)
                .sa(0x20)
                .da(0x10)
                .build(),
        )
        .copy_from_slice(
            &ConnectionManagementMessage::Abort {
                reason: AbortReason::SystemResources,
                pgn: PGN::VehicleIdentification,
            }
            .to_pdu(),
        )
        .build();
        assert!(tx3.on_frame(&peer_abort).is_none());
        assert_eq!(
            tx3.state(),
            PeerTransportState::Aborted(AbortReason::SystemResources)
        );
    }
}
