//! A `#![no_std]`, zero-allocation, `#![deny(unsafe_code)]` Rust crate for the SAE J1939
//! automotive and heavy-duty CAN protocol.
//!
//! # Quick Start
//!
//! ```
//! use j1939::{Frame, Id, PGN};
//! use j1939::spn::ElectronicEngineController1Message;
//!
//! let id = Id::try_new(0x0CF0_0400).expect("valid 29-bit CAN ID");
//! let frame = Frame::try_from_slice(id, &[0xF0, 0x7D, 0x7D, 0x80, 0x19, 0x00, 0xF0, 0xFF])
//!     .expect("valid 8-byte frame");
//!
//! assert_eq!(frame.id().pgn(), PGN::ElectronicEngineController1);
//! let eec1 = ElectronicEngineController1Message::try_from_pdu(frame.pdu())
//!     .expect("valid EEC1 PDU");
//! assert_eq!(eec1.rpm, Some(816));
//! ```
//!
//! # Address Claiming (SAE J1939-81)
//!
//! ```
//! use j1939::{AddressClaimManager, NameBuilder};
//!
//! let name = NameBuilder::default()
//!     .identity_number(42)
//!     .manufacturer_code(100)
//!     .arbitrary_address(true)
//!     .build();
//!
//! let mut mgr = AddressClaimManager::new(name, 0x80);
//! let _initial_claim = mgr.start();
//! assert!(mgr.tick(250));
//! assert_eq!(mgr.claimed_address(), Some(0x80));
//! ```
//!
//! # Lossless Fixed-Point Decoding
//!
//! ```
//! use j1939::{Signal, slots::precision};
//!
//! // 1500.375 RPM = raw 12003 (0.125 rpm/bit)
//! assert_eq!(
//!     precision::rotational_velocity_milli_rpm(12_003u16.to_le_bytes()),
//!     Signal::Valid(1_500_375)
//! );
//! assert_eq!(
//!     precision::rotational_velocity_milli_rpm([0x00, 0xFE]),
//!     Signal::Error
//! );
//! ```

#![deny(unsafe_code)]
#![no_std]

pub mod address_claim;
pub mod diagnostic;
mod error;
mod name;
mod pgn;
pub mod protocol;
mod sa;
pub mod slots;
pub mod spn;
pub mod transport;

pub use address_claim::*;
pub use error::*;
pub use name::*;
pub use pgn::*;
pub use sa::*;

/// Maximum number of bytes in a PGN.
pub const PGN_MAX_LENGTH: usize = 3;
/// Maximum number of bytes in a PDU.
pub const PDU_MAX_LENGTH: usize = 8;

/// PDU error byte.
pub const PDU_ERROR: u8 = 0xfe;
/// PDU not available byte.
pub const PDU_NOT_AVAILABLE: u8 = 0xff;

/// ASCII delimiter for variable length fields.
pub const FIELD_DELIMITER: u8 = b'*';

/// 29-bit identifier mask.
pub const ID_BIT_MASK: u32 = 0x1fff_ffff;

/// Protocol Data Unit Format.
///
/// There are two different PDU formats. PDU1 format is used for sending messages with a specific
/// destination address. PDU2 format can only sent broadcasts. The PDU format byte in the identifier
/// determines the message format. If the PDU format byte is less than 240 (0xF0) then the format is
/// PDU1 and if it is greater than 239 it is PDU2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum PDUFormat {
    PDU1(u8),
    PDU2(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Id(u32);

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Id {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = u32::deserialize(deserializer)?;
        Ok(Self::new(raw))
    }
}

#[cfg(feature = "embedded-can")]
impl From<Id> for embedded_can::ExtendedId {
    fn from(id: Id) -> Self {
        Self::new(id.as_raw()).unwrap_or(Self::ZERO)
    }
}

#[cfg(feature = "embedded-can")]
impl From<embedded_can::ExtendedId> for Id {
    fn from(id: embedded_can::ExtendedId) -> Self {
        Self::new(id.as_raw())
    }
}

/// Frame ID
impl Id {
    /// Construct new Frame ID from raw integer.
    ///
    /// The ID is masked to 29 bits to ensure that the ID is within the valid range.
    #[must_use]
    pub const fn new(id: u32) -> Self {
        Self(id & ID_BIT_MASK)
    }

    /// Construct new Frame ID from a raw 29-bit CAN identifier, rejecting bits above bit 28.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidData`] if `id > ID_BIT_MASK` (`0x1FFF_FFFF`).
    pub const fn try_new(id: u32) -> Result<Self, DecodeError> {
        if id > ID_BIT_MASK {
            return Err(DecodeError::InvalidData);
        }
        Ok(Self(id))
    }

    /// Return ID as raw integer.
    #[inline]
    #[must_use]
    pub const fn as_raw(&self) -> u32 {
        self.0
    }

    /// Frame priority
    ///
    /// The priority ranges from 0 to 7, where 0 is the highest priority and 7 the lowest priority.
    ///
    /// Default priority for informational, proprietary, request and acknowledgement frames is 6.
    /// Default priority for control frames (e.g., speeding up or slowing down the vehicle) is 3.
    #[inline]
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub const fn priority(&self) -> u8 {
        ((self.0 >> 26) & 0x7) as u8
    }

    /// Extended data page (EDP)
    ///
    /// Returns the extended data page bit of the frame ID.
    #[inline]
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub const fn extended_data_page(&self) -> u8 {
        ((self.0 >> 25) & 0x1) as u8
    }

    /// Data page (DP)
    ///
    /// Returns the data page bit of the frame ID.
    #[inline]
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub const fn data_page(&self) -> u8 {
        ((self.0 >> 24) & 0x1) as u8
    }

    /// Parameter Group Number (PGN)
    ///
    /// Returns the parameter group number of the frame ID.
    #[must_use]
    pub fn pgn(&self) -> PGN {
        self.pgn_raw().into()
    }

    /// Parameter Group Number
    ///
    /// Returns the raw 18-bit parameter group number of the frame ID, including the
    /// Extended Data Page (EDP) and Data Page (DP) bits.
    #[inline]
    #[must_use]
    pub const fn pgn_raw(&self) -> u32 {
        match self.pdu_format() {
            PDUFormat::PDU1(_) => (self.0 >> 8) & 0x3_ff00,
            PDUFormat::PDU2(_) => (self.0 >> 8) & 0x3_ffff,
        }
    }

    /// PDU Format (PF)
    ///
    /// Returns the PDU format of the frame ID.
    #[inline]
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub const fn pdu_format(&self) -> PDUFormat {
        let format: u8 = ((self.0 >> 16) & 0xff) as u8;
        if format < 0xf0 {
            PDUFormat::PDU1(format)
        } else {
            PDUFormat::PDU2(format)
        }
    }

    /// Test if the frame is a broadcast frame
    ///
    /// Returns true if the frame is a broadcast frame, false otherwise.
    #[inline]
    #[must_use]
    pub const fn is_broadcast(&self) -> bool {
        match self.pdu_format() {
            PDUFormat::PDU1(_) => self.pdu_specific() == 0xff,
            PDUFormat::PDU2(_) => true,
        }
    }

    /// Frame Destination Address (DA)
    ///
    /// Returns the destination address of the frame ID.
    ///
    /// The destination address is only available on PDU1 frames.
    #[inline]
    #[must_use]
    pub const fn destination_address(&self) -> Option<u8> {
        match self.pdu_format() {
            PDUFormat::PDU1(_) => Some(self.pdu_specific()),
            PDUFormat::PDU2(_) => None,
        }
    }

    /// Frame Group Extension (GE)
    ///
    /// Returns the group extension of the frame ID.
    ///
    /// The group extension is only available on PDU2 frames.
    #[inline]
    #[must_use]
    pub const fn group_extension(&self) -> Option<u8> {
        match self.pdu_format() {
            PDUFormat::PDU2(_) => Some(self.pdu_specific()),
            PDUFormat::PDU1(_) => None,
        }
    }

    /// PDU Specific (PS)
    ///
    /// Returns the PDU specific value of the frame ID.
    #[inline]
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub const fn pdu_specific(&self) -> u8 {
        ((self.0 >> 8) & 0xff) as u8
    }

    /// Device Source Address (SA)
    ///
    /// Returns the source address of the frame ID.
    #[inline]
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub const fn source_address(&self) -> u8 {
        (self.0 & 0xff) as u8
    }

    /// Returns `true` if the source address is the SAE J1939-81 Null Address (`0xFE`).
    #[inline]
    #[must_use]
    pub const fn is_null_source(&self) -> bool {
        self.source_address() == PDU_ERROR
    }

    /// Returns `true` if the source address is the invalid Global Address (`0xFF`).
    #[inline]
    #[must_use]
    pub const fn is_global_source(&self) -> bool {
        self.source_address() == PDU_NOT_AVAILABLE
    }
}

impl core::fmt::Display for Id {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(da) = self.destination_address() {
            write!(
                f,
                "[{:08X?}] Prio: {} PGN: {} DA: 0x{:X?}",
                self.as_raw(),
                self.priority(),
                self.pgn_raw(),
                da
            )
        } else {
            write!(
                f,
                "[{:08X?}] Prio: {} PGN: {}",
                self.as_raw(),
                self.priority(),
                self.pgn_raw()
            )
        }
    }
}

pub struct IdBuilder {
    /// Message priority.
    priority: u8,
    /// Parameter group number.
    pgn: u32,
    /// Source address.
    source_address: u8,
    /// Destination address.
    destination_address: u8,
}

impl IdBuilder {
    /// Construct ID builder from PGN.
    #[must_use]
    pub fn from_pgn(pgn: PGN) -> Self {
        Self::from_pgn_raw(pgn.into())
    }

    /// Construct ID builder from a raw 18-bit PGN in `const` contexts.
    #[inline]
    #[must_use]
    pub const fn from_pgn_raw(pgn: u32) -> Self {
        Self {
            priority: 6,
            pgn: pgn & 0x3_ffff,
            source_address: 0,
            destination_address: 0,
        }
    }

    /// Set the priority (clamped to `0..=7`).
    #[inline]
    #[must_use]
    pub const fn priority(mut self, priority: u8) -> Self {
        self.priority = if priority > 7 { 7 } else { priority };
        self
    }

    // TODO: Rename to 'source_address'
    /// Set the sender address.
    #[inline]
    #[must_use]
    pub const fn sa(mut self, address: u8) -> Self {
        self.source_address = address;
        self
    }

    // TODO: Rename to 'destination_address'
    /// Set the destination address.
    #[inline]
    #[must_use]
    pub const fn da(mut self, address: u8) -> Self {
        self.destination_address = address;
        self
    }

    /// Build frame ID.
    #[inline]
    #[must_use]
    pub const fn build(self) -> Id {
        let pgn = self.pgn & 0x3_ffff;
        let mut id = ((self.priority as u32) << 26) | (pgn << 8) | (self.source_address as u32);

        if let PDUFormat::PDU1(_) = Id::new(id).pdu_format() {
            id = (id & !0x0000_ff00) | ((self.destination_address as u32) << 8);
        }

        Id::new(id)
    }
}

/// Data frame.
#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Frame {
    /// Frame ID.
    id: Id,
    /// PDU.
    pdu: [u8; PDU_MAX_LENGTH],
    /// PDU length (`0..=8`).
    pdu_length: u8,
}

impl PartialEq for Frame {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.pdu() == other.pdu()
    }
}

impl Eq for Frame {}

impl core::hash::Hash for Frame {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.id.hash(state);
        self.pdu().hash(state);
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Frame {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        struct RawFrame {
            id: Id,
            pdu: [u8; PDU_MAX_LENGTH],
            pdu_length: u8,
        }
        let mut raw = RawFrame::deserialize(deserializer)?;
        #[allow(clippy::cast_possible_truncation)]
        let max_len = PDU_MAX_LENGTH as u8;
        let pdu_length = raw.pdu_length.min(max_len);
        raw.pdu[usize::from(pdu_length)..].fill(PDU_NOT_AVAILABLE);
        Ok(Self {
            id: raw.id,
            pdu: raw.pdu,
            pdu_length,
        })
    }
}

impl Frame {
    /// Construct a new frame.
    ///
    /// # Arguments
    ///
    /// * `id` - The ID of the frame.
    /// * `pdu` - The Protocol Data Unit (PDU) of the frame.
    ///
    /// # Returns
    ///
    /// A new `Frame` instance.
    #[inline]
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub const fn new(id: Id, pdu: [u8; PDU_MAX_LENGTH]) -> Self {
        Self {
            id,
            pdu,
            pdu_length: PDU_MAX_LENGTH as u8,
        }
    }

    /// Construct a new frame from raw ID and PDU.
    ///
    /// # Arguments
    ///
    /// * `id` - The raw ID of the frame.
    /// * `pdu` - The Protocol Data Unit (PDU) of the frame.
    ///
    /// # Returns
    ///
    /// A new `Frame` instance.
    #[inline]
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub const fn from_raw(id: u32, pdu: [u8; PDU_MAX_LENGTH]) -> Self {
        Self {
            id: Id::new(id),
            pdu,
            pdu_length: PDU_MAX_LENGTH as u8,
        }
    }

    /// Construct a frame from an [`Id`] and a variable-length slice (`0..=8` bytes),
    /// rejecting oversized slices instead of silently truncating them.
    ///
    /// Unused bytes beyond `data.len()` are initialized to [`PDU_NOT_AVAILABLE`] (`0xFF`).
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `data.len() > PDU_MAX_LENGTH` (8).
    #[allow(clippy::cast_possible_truncation)]
    pub fn try_from_slice(id: Id, data: &[u8]) -> Result<Self, DecodeError> {
        if data.len() > PDU_MAX_LENGTH {
            return Err(DecodeError::InvalidLength {
                expected: PDU_MAX_LENGTH,
                actual: data.len(),
            });
        }
        let mut pdu = [PDU_NOT_AVAILABLE; PDU_MAX_LENGTH];
        pdu[..data.len()].copy_from_slice(data);
        Ok(Self {
            id,
            pdu,
            pdu_length: data.len() as u8,
        })
    }

    /// Get the ID of the frame.
    ///
    /// # Returns
    ///
    /// A reference to the `Id` of the frame.
    #[inline]
    #[must_use]
    pub const fn id(&self) -> &Id {
        &self.id
    }

    /// Returns a slice of the PDU data.
    ///
    /// # Returns
    ///
    /// A slice of the PDU data.
    #[inline]
    #[must_use]
    pub fn pdu(&self) -> &[u8] {
        &self.pdu[..self.len()]
    }

    /// Returns the length of the PDU data (`0..=8`).
    ///
    /// # Returns
    ///
    /// The length of the PDU data.
    #[inline]
    #[must_use]
    pub const fn len(&self) -> usize {
        let len = self.pdu_length as usize;
        if len > PDU_MAX_LENGTH {
            PDU_MAX_LENGTH
        } else {
            len
        }
    }

    /// Returns `true` if the PDU data is empty.
    ///
    /// # Returns
    ///
    /// `true` if the PDU data is empty, `false` otherwise.
    #[inline]
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.pdu_length == 0
    }
}

impl core::fmt::Display for Frame {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}    {:02X?}", self.id(), self.pdu())
    }
}

impl AsRef<[u8]> for Frame {
    fn as_ref(&self) -> &[u8] {
        self.pdu()
    }
}

#[cfg(feature = "embedded-can")]
impl embedded_can::Frame for Frame {
    fn new(id: impl Into<embedded_can::Id>, data: &[u8]) -> Option<Self> {
        match id.into() {
            embedded_can::Id::Extended(ext) => Self::try_from_slice(ext.into(), data).ok(),
            embedded_can::Id::Standard(_) => None,
        }
    }

    fn new_remote(_id: impl Into<embedded_can::Id>, _dlc: usize) -> Option<Self> {
        None
    }

    fn is_extended(&self) -> bool {
        true
    }

    fn is_remote_frame(&self) -> bool {
        false
    }

    fn id(&self) -> embedded_can::Id {
        embedded_can::Id::Extended(self.id.into())
    }

    fn dlc(&self) -> usize {
        self.len()
    }

    fn data(&self) -> &[u8] {
        self.pdu()
    }
}

pub struct FrameBuilder {
    /// Frame ID.
    id: Id,
    /// Protocol Data Unit.
    pdu: [u8; PDU_MAX_LENGTH],
    /// PDU length (`0..=8`).
    pdu_length: u8,
}

impl Default for FrameBuilder {
    fn default() -> Self {
        Self {
            id: Id::new(0),
            pdu: [PDU_NOT_AVAILABLE; PDU_MAX_LENGTH],
            pdu_length: 0,
        }
    }
}

impl FrameBuilder {
    /// Construct new frame builder.
    #[must_use]
    pub fn new(id: Id) -> Self {
        Self::default().id(id)
    }

    /// Set the frame ID.
    #[inline]
    #[must_use]
    pub const fn id(mut self, id: Id) -> Self {
        self.id = id;
        self
    }

    /// Copy PDU data from slice.
    ///
    /// If the source slice is larger than `PDU_MAX_LENGTH` (8 bytes),
    /// only the first 8 bytes will be copied. Unused trailing bytes are filled
    /// with [`PDU_NOT_AVAILABLE`] (`0xFF`).
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub fn copy_from_slice(mut self, src: &[u8]) -> Self {
        let pdu_length = src.len().min(PDU_MAX_LENGTH);
        self.pdu[..pdu_length].copy_from_slice(&src[..pdu_length]);
        self.pdu[pdu_length..].fill(PDU_NOT_AVAILABLE);
        self.pdu_length = pdu_length as u8;
        self
    }

    /// Set PDU length (clamped to `0..=8`).
    ///
    /// Unused trailing bytes beyond the new length are cleared to [`PDU_NOT_AVAILABLE`] (`0xFF`).
    #[inline]
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub const fn set_len(mut self, len: usize) -> Self {
        let clamped = if len > PDU_MAX_LENGTH {
            PDU_MAX_LENGTH
        } else {
            len
        };
        let mut i = clamped;
        while i < PDU_MAX_LENGTH {
            self.pdu[i] = PDU_NOT_AVAILABLE;
            i += 1;
        }
        self.pdu_length = clamped as u8;
        self
    }

    /// Construct frame.
    #[inline]
    #[must_use]
    pub const fn build(self) -> Frame {
        Frame {
            id: self.id,
            pdu: self.pdu,
            pdu_length: self.pdu_length,
        }
    }
}

impl AsMut<[u8]> for FrameBuilder {
    fn as_mut(&mut self) -> &mut [u8] {
        &mut self.pdu
    }
}

#[cfg(test)]
mod tests {
    use crate::{FrameBuilder, Id, IdBuilder, PDU_MAX_LENGTH, PDU_NOT_AVAILABLE, PDUFormat, PGN};

    #[test]
    fn id_decode_1() {
        let id = Id::new(0x18EA_FF00);

        assert_eq!(id.as_raw(), 0x18EA_FF00);
        assert_eq!(id.priority(), 6);
        assert_eq!(id.data_page(), 0);
        assert_eq!(id.pgn_raw(), 59904);
        assert_eq!(id.pgn(), PGN::Request);
        assert_eq!(id.pdu_format(), PDUFormat::PDU1(234));
        assert!(id.is_broadcast());
        assert_eq!(id.pdu_specific(), 255);
        assert_eq!(id.destination_address(), Some(255));
        assert_eq!(id.group_extension(), None);
        assert_eq!(id.source_address(), 0);
    }

    #[test]
    fn id_decode_2() {
        let id = Id::new(0x18EA_687A);

        assert_eq!(id.as_raw(), 0x18EA_687A);
        assert_eq!(id.priority(), 6);
        assert_eq!(id.data_page(), 0);
        assert_eq!(id.pgn_raw(), 59904);
        assert_eq!(id.pgn(), PGN::Request);
        assert_eq!(id.pdu_format(), PDUFormat::PDU1(234));
        assert!(!id.is_broadcast());
        assert_eq!(id.pdu_specific(), 104);
        assert_eq!(id.destination_address(), Some(0x68));
        assert_eq!(id.group_extension(), None);
        assert_eq!(id.source_address(), 0x7A);
    }

    #[test]
    fn id_decode_3() {
        let id = Id::new(0x0CFE_6CEE);

        assert_eq!(id.as_raw(), 0x0CFE_6CEE);
        assert_eq!(id.priority(), 3);
        assert_eq!(id.data_page(), 0);
        assert_eq!(id.pgn_raw(), 65132);
        assert_eq!(id.pdu_format(), PDUFormat::PDU2(254));
        assert!(id.is_broadcast());
        assert_eq!(id.pdu_specific(), 108);
        assert_eq!(id.destination_address(), None);
        assert_eq!(id.group_extension(), Some(108));
        assert_eq!(id.source_address(), 238);
    }

    #[test]
    fn id_decode_4() {
        let id = Id::new(0x0DFE_6CEE);

        assert_eq!(id.as_raw(), 0x0DFE_6CEE);
        assert_eq!(id.priority(), 3);
        assert_eq!(id.extended_data_page(), 0);
        assert_eq!(id.data_page(), 1);
        assert_eq!(id.pgn_raw(), 130_668);
        assert_eq!(id.pdu_format(), PDUFormat::PDU2(254));
        assert!(id.is_broadcast());
        assert_eq!(id.pdu_specific(), 108);
        assert_eq!(id.destination_address(), None);
        assert_eq!(id.group_extension(), Some(108));
        assert_eq!(id.source_address(), 238);
    }

    #[test]
    fn id_build_1() {
        let id = IdBuilder::from_pgn(PGN::Transfer)
            .priority(3)
            .sa(139)
            .build();

        assert_eq!(id, Id::new(0x0CCA_008B));
    }

    #[test]
    fn id_build_2() {
        let id = IdBuilder::from_pgn(PGN::Transfer)
            .priority(3)
            .da(0x34)
            .sa(139)
            .build();

        assert_eq!(id, Id::new(0x0CCA_348B));
    }

    #[test]
    fn id_build_3() {
        let id = IdBuilder::from_pgn(PGN::ElectronicEngineController1)
            .priority(3)
            .da(0)
            .sa(12)
            .build();

        assert_eq!(id, Id::new(0x0CF0_040C));
        assert_eq!(id.pgn_raw(), 61444);
    }

    #[test]
    fn id_build_4() {
        let id = IdBuilder::from_pgn(PGN::VehicleElectricalPower1)
            .sa(234)
            .build();

        assert_eq!(id, Id::new(0x18FE_F7EA));
    }

    #[test]
    fn id_build_5() {
        let id = IdBuilder::from_pgn(PGN::Other(126_720)).sa(234).build();

        assert_eq!(id, Id::new(0x19EF_00EA));
        assert_eq!(id.data_page(), 1);
        assert_eq!(id.extended_data_page(), 0);
        assert_eq!(id.pgn_raw(), 126_720);
        assert_eq!(id.pgn(), PGN::Other(126_720));
    }

    #[test]
    fn id_edp_roundtrip() {
        let pgn = 0x2_F004;
        let id = IdBuilder::from_pgn(PGN::Other(pgn))
            .priority(3)
            .sa(0x10)
            .build();

        assert_eq!(id.extended_data_page(), 1);
        assert_eq!(id.data_page(), 0);
        assert_eq!(id.pgn_raw(), pgn);
        assert_eq!(id.pgn(), PGN::Other(pgn));
    }

    #[test]
    fn id_builder_pdu1_replaces_stray_ps() {
        let id = IdBuilder::from_pgn(PGN::Other(0xEA55))
            .da(0x20)
            .sa(0x10)
            .build();

        assert_eq!(id.destination_address(), Some(0x20));
        assert_eq!(id.pgn(), PGN::Request);
        assert_eq!(id.as_raw(), 0x18EA_2010);
    }

    #[test]
    fn frame_build_1() {
        let frame = FrameBuilder::new(IdBuilder::from_pgn(PGN::Request).da(0x20).sa(0x10).build())
            .copy_from_slice(&[0x1, 0x2, 0x3])
            .build();

        assert_eq!(frame.id(), &Id::new(0x18EA_2010));
        assert_eq!(frame.pdu(), &[0x1, 0x2, 0x3]);
        assert_eq!(frame.len(), 3);
        assert!(!frame.is_empty());
    }

    #[test]
    fn frame_build_2() {
        let frame = FrameBuilder::new(
            IdBuilder::from_pgn(PGN::AddressClaimed)
                .priority(3)
                .sa(0x10)
                .build(),
        )
        .copy_from_slice(&[PDU_NOT_AVAILABLE; PDU_MAX_LENGTH])
        .build();

        assert_eq!(frame.id(), &Id::new(0x0CEE_0010));
        assert_eq!(frame.pdu(), &[PDU_NOT_AVAILABLE; PDU_MAX_LENGTH]);
        assert_eq!(frame.len(), PDU_MAX_LENGTH);
        assert!(!frame.is_empty());
    }

    #[test]
    fn frame_build_3() {
        let frame = FrameBuilder::new(IdBuilder::from_pgn(PGN::Transfer).build()).build();

        assert_eq!(frame.id(), &Id::new(0x18CA_0000));
        assert_eq!(frame.pdu(), &[]);
        assert_eq!(frame.len(), 0);
        assert!(frame.is_empty());
    }

    #[test]
    fn frame_build_4() {
        let mut frame_builder =
            FrameBuilder::default().id(IdBuilder::from_pgn(PGN::Transfer).build());

        frame_builder
            .as_mut()
            .copy_from_slice(&[0x8, 0x7, 0x6, 0x5, 0x4, 0x3, 0x2, 0x1]);

        frame_builder = frame_builder.set_len(8);

        let frame = frame_builder.build();

        assert_eq!(frame.id(), &Id::new(0x18CA_0000));
        assert_eq!(frame.pdu(), &[0x8, 0x7, 0x6, 0x5, 0x4, 0x3, 0x2, 0x1]);
        assert_eq!(frame.len(), PDU_MAX_LENGTH);
        assert!(!frame.is_empty());
    }

    #[test]
    fn frame_build_5() {
        let frame = FrameBuilder::default()
            .id(IdBuilder::from_pgn(PGN::ElectronicEngineController2).build())
            .set_len(8)
            .build();

        assert_eq!(frame.pdu(), &[PDU_NOT_AVAILABLE; PDU_MAX_LENGTH]);
        assert_eq!(frame.len(), PDU_MAX_LENGTH);
        assert!(!frame.is_empty());
    }

    #[test]
    fn pdu_format_boundary() {
        // Test PDU1/PDU2 boundary at PF=240 (0xF0)
        let pdu1_max = Id::new(0x0CEF_FF00); // PF=239 (0xEF) - should be PDU1
        let pdu2_min = Id::new(0x0CF0_0000); // PF=240 (0xF0) - should be PDU2

        assert!(matches!(pdu1_max.pdu_format(), PDUFormat::PDU1(_)));
        assert!(matches!(pdu2_min.pdu_format(), PDUFormat::PDU2(_)));

        // Verify destination address only on PDU1
        assert!(pdu1_max.destination_address().is_some());
        assert!(pdu2_min.destination_address().is_none());

        // Verify group extension only on PDU2
        assert!(pdu1_max.group_extension().is_none());
        assert!(pdu2_min.group_extension().is_some());
    }

    #[test]
    fn id_29bit_mask() {
        // Test that IDs are properly masked to 29 bits
        let over_29bits = 0xFFFF_FFFF;
        let id = Id::new(over_29bits);

        assert_eq!(id.as_raw(), 0x1FFF_FFFF); // Should be masked to 29 bits
        assert!(id.as_raw() <= 0x1FFF_FFFF);
    }

    #[test]
    fn priority_range() {
        // Test priority is clamped to 0-7
        let id = IdBuilder::from_pgn(PGN::Request)
            .priority(255) // Invalid priority
            .sa(0x10)
            .build();

        assert_eq!(id.priority(), 7); // Should be clamped to max value 7
    }

    #[test]
    fn frame_empty() {
        // Test empty frame handling
        let frame = FrameBuilder::new(Id::new(0)).build();

        assert!(frame.is_empty());
        assert_eq!(frame.len(), 0);
        assert_eq!(frame.pdu(), &[]);
    }

    #[test]
    fn frame_zero_length_slice() {
        // Test copying empty slice
        let frame = FrameBuilder::new(Id::new(0x18EA_0000))
            .copy_from_slice(&[])
            .build();

        assert!(frame.is_empty());
        assert_eq!(frame.len(), 0);
    }

    #[test]
    fn pgn_extraction_pdu1_zeros_ps() {
        // Test that PGN extraction zeros out PS byte for PDU1
        let id = Id::new(0x0CEA_5500); // PF=EA (234, PDU1), PS=55, SA=00

        // For PDU1, PS is destination address, not part of PGN
        assert_eq!(id.pgn_raw(), 0xEA00); // Should have PS=00
        assert!(id.pgn_raw().trailing_zeros() >= 8); // Low byte should be zero
    }

    #[test]
    fn pgn_extraction_pdu2_includes_ps() {
        // Test that PGN extraction includes PS byte for PDU2
        let id = Id::new(0x0CFE_6C00); // PF=FE (254, PDU2), PS=6C, SA=00

        // For PDU2, PS is group extension, part of PGN
        assert_eq!(id.pgn_raw(), 0xFE6C);
        assert!(id.pgn_raw() & 0xFF != 0); // Low byte should be non-zero
    }

    #[test]
    fn frame_new_and_from_raw() {
        let pdu = [1, 2, 3, 4, 5, 6, 7, 8];
        let frame = crate::Frame::new(Id::new(0x0CF0_0400), pdu);
        assert_eq!(frame.id().pgn(), PGN::ElectronicEngineController1);
        assert_eq!(frame.pdu(), &pdu);
        assert_eq!(frame.as_ref(), &pdu);
        assert_eq!(frame.len(), 8);
        assert!(!frame.is_empty());

        // Top 3 bits beyond 29 bits must be masked off
        let raw_frame = crate::Frame::from_raw(0xE0CF_0400, pdu);
        assert_eq!(raw_frame.id().as_raw(), 0x00CF_0400);
    }

    #[test]
    fn frame_builder_clamps_oversized_slice_and_len() {
        let oversized = [0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xAA];
        let frame = FrameBuilder::new(Id::new(0x18FE_F700))
            .copy_from_slice(&oversized)
            .build();
        assert_eq!(frame.len(), PDU_MAX_LENGTH);
        assert_eq!(frame.pdu(), &oversized[..PDU_MAX_LENGTH]);

        let clamped_len = FrameBuilder::new(Id::new(0x18FE_F700)).set_len(64).build();
        assert_eq!(clamped_len.len(), PDU_MAX_LENGTH);
    }

    #[test]
    fn id_builder_all_priorities_and_pdu2_ignores_da() {
        for prio in 0u8..=7 {
            let id = IdBuilder::from_pgn(PGN::ElectronicEngineController1)
                .priority(prio)
                .da(0x42) // Must be ignored for PDU2
                .sa(0x00)
                .build();
            assert_eq!(id.priority(), prio);
            assert_eq!(id.pgn(), PGN::ElectronicEngineController1);
            assert_eq!(id.group_extension(), Some(0x04));
            assert_eq!(id.destination_address(), None);
            assert!(id.is_broadcast());
        }
    }

    #[cfg(feature = "embedded-can")]
    #[test]
    fn embedded_can_conversions_and_frame_trait() {
        use embedded_can::{ExtendedId, Frame as EmbeddedFrame, Id as EmbeddedId, StandardId};

        let id = Id::new(0x0CF0_0400);
        let ext: ExtendedId = id.into();
        assert_eq!(ext.as_raw(), 0x0CF0_0400);
        assert_eq!(Id::from(ext), id);

        let payload = [0x11, 0x22, 0x33, 0x44, 0x55];
        let frame = <crate::Frame as EmbeddedFrame>::new(EmbeddedId::Extended(ext), &payload)
            .expect("valid extended frame");
        assert!(frame.is_extended());
        assert!(!frame.is_remote_frame());
        assert_eq!(EmbeddedFrame::id(&frame), EmbeddedId::Extended(ext));
        assert_eq!(frame.dlc(), 5);
        assert_eq!(frame.data(), &payload);

        // Standard 11-bit IDs, remote frames, and >8-byte payloads must be rejected
        let std_id = StandardId::new(0x123).expect("valid 11-bit ID");
        assert!(
            <crate::Frame as EmbeddedFrame>::new(EmbeddedId::Standard(std_id), &payload).is_none()
        );
        assert!(
            <crate::Frame as EmbeddedFrame>::new(EmbeddedId::Extended(ext), &[0u8; 9]).is_none()
        );
        assert!(
            <crate::Frame as EmbeddedFrame>::new_remote(EmbeddedId::Extended(ext), 4).is_none()
        );
    }
}
