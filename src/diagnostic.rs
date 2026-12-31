use crate::{DecodeError, PDU_NOT_AVAILABLE};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum LampStatus {
    Off,
    On,
    Error,
}

impl LampStatus {
    #[must_use]
    pub fn from_value(value: u8) -> Option<Self> {
        match value & 0b11 {
            0b00 => Some(Self::Off),
            0b01 => Some(Self::On),
            0b10 => Some(Self::Error),
            _ => None,
        }
    }

    #[must_use]
    pub fn to_value(mode: Option<Self>) -> u8 {
        match mode {
            Some(Self::Off) => 0b00,
            Some(Self::On) => 0b01,
            Some(Self::Error) => 0b10,
            None => 0b11,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FlashStatus {
    Slow,
    Fast,
    Reserved,
}

impl FlashStatus {
    #[must_use]
    pub fn from_value(value: u8) -> Option<Self> {
        match value & 0b11 {
            0b00 => Some(Self::Slow),
            0b01 => Some(Self::Fast),
            0b10 => Some(Self::Reserved),
            _ => None,
        }
    }

    #[must_use]
    pub fn to_value(mode: Option<Self>) -> u8 {
        match mode {
            Some(Self::Slow) => 0b00,
            Some(Self::Fast) => 0b01,
            Some(Self::Reserved) => 0b10,
            None => 0b11,
        }
    }
}

/// SAE J1939-73 Table 1 Failure Mode Identifier (5-bit value, 0..=31).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum FailureModeIdentifier {
    /// 0 - Data Valid But Above Normal Operational Range - Most Severe Level.
    AboveNormalMostSevere = 0,
    /// 1 - Data Valid But Below Normal Operational Range - Most Severe Level.
    BelowNormalMostSevere = 1,
    /// 2 - Data Erratic, Intermittent Or Incorrect.
    DataErratic = 2,
    /// 3 - Voltage Above Normal, Or Shorted To High Source.
    VoltageAboveNormal = 3,
    /// 4 - Voltage Below Normal, Or Shorted To Low Source.
    VoltageBelowNormal = 4,
    /// 5 - Current Below Normal Or Open Circuit.
    CurrentBelowNormal = 5,
    /// 6 - Current Above Normal Or Grounded Circuit.
    CurrentAboveNormal = 6,
    /// 7 - Mechanical System Not Responding Or Out Of Adjustment.
    MechanicalSystemNotResponding = 7,
    /// 8 - Abnormal Frequency Or Pulse Width Or Period.
    AbnormalFrequency = 8,
    /// 9 - Abnormal Update Rate.
    AbnormalUpdateRate = 9,
    /// 10 - Abnormal Rate Of Change.
    AbnormalRateOfChange = 10,
    /// 11 - Root Cause Not Known.
    RootCauseNotKnown = 11,
    /// 12 - Bad Intelligent Device Or Component.
    BadIntelligentDevice = 12,
    /// 13 - Out Of Calibration.
    OutOfCalibration = 13,
    /// 14 - Special Instructions.
    SpecialInstructions = 14,
    /// 15 - Data Valid But Above Normal Operating Range - Least Severe Level.
    AboveNormalLeastSevere = 15,
    /// 16 - Data Valid But Above Normal Operating Range - Moderately Severe Level.
    AboveNormalModeratelySevere = 16,
    /// 17 - Data Valid But Below Normal Operating Range - Least Severe Level.
    BelowNormalLeastSevere = 17,
    /// 18 - Data Valid But Below Normal Operating Range - Moderately Severe Level.
    BelowNormalModeratelySevere = 18,
    /// 19 - Received Network Data In Error.
    ReceivedNetworkDataInError = 19,
    /// 20 - Data Drifted High.
    DataDriftedHigh = 20,
    /// 21 - Data Drifted Low.
    DataDriftedLow = 21,
    /// 22 - Reserved For SAE Assignment.
    Reserved22 = 22,
    /// 23 - Reserved For SAE Assignment.
    Reserved23 = 23,
    /// 24 - Reserved For SAE Assignment.
    Reserved24 = 24,
    /// 25 - Reserved For SAE Assignment.
    Reserved25 = 25,
    /// 26 - Reserved For SAE Assignment.
    Reserved26 = 26,
    /// 27 - Reserved For SAE Assignment.
    Reserved27 = 27,
    /// 28 - Reserved For SAE Assignment.
    Reserved28 = 28,
    /// 29 - Reserved For SAE Assignment.
    Reserved29 = 29,
    /// 30 - Reserved For SAE Assignment.
    Reserved30 = 30,
    /// 31 - Condition Exists.
    ConditionExists = 31,
}

impl FailureModeIdentifier {
    /// Returns the human-readable SAE J1939-73 description for this FMI.
    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            Self::AboveNormalMostSevere => {
                "Data Valid But Above Normal Operational Range - Most Severe Level"
            }
            Self::BelowNormalMostSevere => {
                "Data Valid But Below Normal Operational Range - Most Severe Level"
            }
            Self::DataErratic => "Data Erratic, Intermittent Or Incorrect",
            Self::VoltageAboveNormal => "Voltage Above Normal, Or Shorted To High Source",
            Self::VoltageBelowNormal => "Voltage Below Normal, Or Shorted To Low Source",
            Self::CurrentBelowNormal => "Current Below Normal Or Open Circuit",
            Self::CurrentAboveNormal => "Current Above Normal Or Grounded Circuit",
            Self::MechanicalSystemNotResponding => {
                "Mechanical System Not Responding Or Out Of Adjustment"
            }
            Self::AbnormalFrequency => "Abnormal Frequency Or Pulse Width Or Period",
            Self::AbnormalUpdateRate => "Abnormal Update Rate",
            Self::AbnormalRateOfChange => "Abnormal Rate Of Change",
            Self::RootCauseNotKnown => "Root Cause Not Known",
            Self::BadIntelligentDevice => "Bad Intelligent Device Or Component",
            Self::OutOfCalibration => "Out Of Calibration",
            Self::SpecialInstructions => "Special Instructions",
            Self::AboveNormalLeastSevere => {
                "Data Valid But Above Normal Operating Range - Least Severe Level"
            }
            Self::AboveNormalModeratelySevere => {
                "Data Valid But Above Normal Operating Range - Moderately Severe Level"
            }
            Self::BelowNormalLeastSevere => {
                "Data Valid But Below Normal Operating Range - Least Severe Level"
            }
            Self::BelowNormalModeratelySevere => {
                "Data Valid But Below Normal Operating Range - Moderately Severe Level"
            }
            Self::ReceivedNetworkDataInError => "Received Network Data In Error",
            Self::DataDriftedHigh => "Data Drifted High",
            Self::DataDriftedLow => "Data Drifted Low",
            Self::Reserved22
            | Self::Reserved23
            | Self::Reserved24
            | Self::Reserved25
            | Self::Reserved26
            | Self::Reserved27
            | Self::Reserved28
            | Self::Reserved29
            | Self::Reserved30 => "Reserved For SAE Assignment",
            Self::ConditionExists => "Condition Exists",
        }
    }
}

impl From<u8> for FailureModeIdentifier {
    fn from(value: u8) -> Self {
        match value & 0x1F {
            0 => Self::AboveNormalMostSevere,
            1 => Self::BelowNormalMostSevere,
            2 => Self::DataErratic,
            3 => Self::VoltageAboveNormal,
            4 => Self::VoltageBelowNormal,
            5 => Self::CurrentBelowNormal,
            6 => Self::CurrentAboveNormal,
            7 => Self::MechanicalSystemNotResponding,
            8 => Self::AbnormalFrequency,
            9 => Self::AbnormalUpdateRate,
            10 => Self::AbnormalRateOfChange,
            11 => Self::RootCauseNotKnown,
            12 => Self::BadIntelligentDevice,
            13 => Self::OutOfCalibration,
            14 => Self::SpecialInstructions,
            15 => Self::AboveNormalLeastSevere,
            16 => Self::AboveNormalModeratelySevere,
            17 => Self::BelowNormalLeastSevere,
            18 => Self::BelowNormalModeratelySevere,
            19 => Self::ReceivedNetworkDataInError,
            20 => Self::DataDriftedHigh,
            21 => Self::DataDriftedLow,
            22 => Self::Reserved22,
            23 => Self::Reserved23,
            24 => Self::Reserved24,
            25 => Self::Reserved25,
            26 => Self::Reserved26,
            27 => Self::Reserved27,
            28 => Self::Reserved28,
            29 => Self::Reserved29,
            30 => Self::Reserved30,
            _ => Self::ConditionExists,
        }
    }
}

impl From<FailureModeIdentifier> for u8 {
    fn from(value: FailureModeIdentifier) -> Self {
        value as u8
    }
}

impl core::fmt::Display for FailureModeIdentifier {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} ({})", *self as u8, self.description())
    }
}

/// Diagnostic lamp and flash statuses carried in the first 2 bytes of DM1 and DM2.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct LampStatuses {
    pub protect_lamp: Option<LampStatus>,
    pub amber_warning_lamp: Option<LampStatus>,
    pub red_stop_lamp: Option<LampStatus>,
    pub malfunction_indicator_lamp: Option<LampStatus>,
    pub protect_lamp_flash: Option<FlashStatus>,
    pub amber_warning_lamp_flash: Option<FlashStatus>,
    pub red_stop_lamp_flash: Option<FlashStatus>,
    pub malfunction_indicator_lamp_flash: Option<FlashStatus>,
}

impl LampStatuses {
    #[must_use]
    pub fn from_bytes(bytes: [u8; 2]) -> Self {
        Self {
            protect_lamp: LampStatus::from_value(bytes[0]),
            amber_warning_lamp: LampStatus::from_value(bytes[0] >> 2),
            red_stop_lamp: LampStatus::from_value(bytes[0] >> 4),
            malfunction_indicator_lamp: LampStatus::from_value(bytes[0] >> 6),
            protect_lamp_flash: FlashStatus::from_value(bytes[1]),
            amber_warning_lamp_flash: FlashStatus::from_value(bytes[1] >> 2),
            red_stop_lamp_flash: FlashStatus::from_value(bytes[1] >> 4),
            malfunction_indicator_lamp_flash: FlashStatus::from_value(bytes[1] >> 6),
        }
    }

    #[must_use]
    pub fn to_bytes(&self) -> [u8; 2] {
        [
            LampStatus::to_value(self.protect_lamp)
                | (LampStatus::to_value(self.amber_warning_lamp) << 2)
                | (LampStatus::to_value(self.red_stop_lamp) << 4)
                | (LampStatus::to_value(self.malfunction_indicator_lamp) << 6),
            FlashStatus::to_value(self.protect_lamp_flash)
                | (FlashStatus::to_value(self.amber_warning_lamp_flash) << 2)
                | (FlashStatus::to_value(self.red_stop_lamp_flash) << 4)
                | (FlashStatus::to_value(self.malfunction_indicator_lamp_flash) << 6),
        ]
    }
}

/// A single 4-byte SAE J1939-73 Diagnostic Trouble Code (DTC).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct DiagnosticTroubleCode {
    /// 19-bit Suspect Parameter Number (SPN).
    pub spn: u32,
    /// 5-bit Failure Mode Identifier (FMI).
    pub fmi: u8,
    /// 1-bit SPN conversion method (0 = Version 4).
    pub spn_conversion_method: u8,
    /// 7-bit occurrence count (0..=126; 127 = not available).
    pub occurrence_count: u8,
}

impl DiagnosticTroubleCode {
    #[must_use]
    pub fn from_bytes(bytes: [u8; 4]) -> Self {
        Self {
            spn: u32::from(bytes[0])
                | (u32::from(bytes[1]) << 8)
                | ((u32::from(bytes[2] >> 5) & 0x7) << 16),
            fmi: bytes[2] & 0x1F,
            spn_conversion_method: bytes[3] >> 7,
            occurrence_count: bytes[3] & 0x7F,
        }
    }

    /// Decode a 4-byte DTC from a slice without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `bytes` has fewer than 4 bytes.
    pub fn try_from_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
        let arr: [u8; 4] =
            bytes
                .get(..4)
                .and_then(|s| s.try_into().ok())
                .ok_or(DecodeError::InvalidLength {
                    expected: 4,
                    actual: bytes.len(),
                })?;
        Ok(Self::from_bytes(arr))
    }

    #[must_use]
    pub fn to_bytes(&self) -> [u8; 4] {
        [
            (self.spn & 0xFF) as u8,
            ((self.spn >> 8) & 0xFF) as u8,
            (((self.spn >> 16) & 0x7) as u8) << 5 | (self.fmi & 0x1F),
            ((self.spn_conversion_method & 0x01) << 7) | (self.occurrence_count & 0x7F),
        ]
    }

    /// Returns the typed [`FailureModeIdentifier`] for this DTC.
    #[must_use]
    pub fn fmi_enum(&self) -> FailureModeIdentifier {
        FailureModeIdentifier::from(self.fmi)
    }

    /// Returns `true` if this is the SAE J1939 "no fault" sentinel (`SPN=0, FMI=0, OC=0`).
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.spn == 0 && self.fmi == 0 && self.occurrence_count == 0
    }
}

impl core::fmt::Display for DiagnosticTroubleCode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "SPN={} FMI={} OC={}",
            self.spn,
            self.fmi_enum(),
            self.occurrence_count
        )
    }
}

/// Zero-allocation multi-DTC parser/encoder for SAE J1939-73 DM1 (PGN 65226) and DM2 (PGN 65227).
///
/// Works on both 8-byte single frames (0 or 1 DTC) and multi-frame BAM payloads (`2 + 4 * N` bytes).
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct DiagnosticMessage<'a> {
    pdu: &'a [u8],
}

impl<'a> DiagnosticMessage<'a> {
    /// Parse a DM1/DM2 PDU without allocating.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 2 bytes (the lamp status header).
    pub fn try_from_pdu(pdu: &'a [u8]) -> Result<Self, DecodeError> {
        if pdu.len() < 2 {
            return Err(DecodeError::InvalidLength {
                expected: 2,
                actual: pdu.len(),
            });
        }
        Ok(Self { pdu })
    }

    /// Returns the diagnostic lamp and flash statuses.
    #[must_use]
    pub fn lamps(&self) -> LampStatuses {
        match *self.pdu {
            [b0, b1, ..] => LampStatuses::from_bytes([b0, b1]),
            _ => LampStatuses::default(),
        }
    }

    /// Returns the number of 4-byte DTC slots present in the PDU.
    #[must_use]
    pub fn dtc_count(&self) -> usize {
        self.pdu.len().saturating_sub(2) / 4
    }

    /// Iterates over all raw 4-byte DTC slots in the PDU (including an all-zero "no fault" slot).
    #[must_use]
    pub fn dtcs(&self) -> DtcIter<'a> {
        let count = self.dtc_count();
        let bytes = self.pdu.get(2..2 + count * 4).unwrap_or(&[]);
        DtcIter { bytes }
    }

    /// Iterates over active/non-empty DTCs (filtering out the all-zero "no fault" sentinel).
    pub fn active_dtcs(&self) -> impl Iterator<Item = DiagnosticTroubleCode> + 'a {
        self.dtcs().filter(|dtc| !dtc.is_empty())
    }

    /// Encodes a DM1/DM2 message into `buf` per SAE J1939-73.
    ///
    /// - 0 DTCs: writes an 8-byte single-frame PDU (`[lamps0, lamps1, 0, 0, 0, 0, 0xFF, 0xFF]`).
    /// - 1 DTC: writes an 8-byte single-frame PDU (`[lamps0, lamps1, dtc0..4, 0xFF, 0xFF]`).
    /// - 2+ DTCs: writes `2 + 4 * dtcs.len()` bytes suitable for [`crate::transport::BroadcastTransport`].
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidData`] if the required length overflows `usize`, or
    /// [`DecodeError::BufferTooSmall`] if `buf` cannot hold the encoded payload.
    pub fn encode_into(
        lamps: LampStatuses,
        dtcs: &[DiagnosticTroubleCode],
        buf: &mut [u8],
    ) -> Result<usize, DecodeError> {
        let required = if dtcs.len() <= 1 {
            8
        } else {
            dtcs.len()
                .checked_mul(4)
                .and_then(|n| n.checked_add(2))
                .ok_or(DecodeError::InvalidData)?
        };
        if buf.len() < required {
            return Err(DecodeError::BufferTooSmall {
                required,
                available: buf.len(),
            });
        }

        let lamp_bytes = lamps.to_bytes();
        buf[0] = lamp_bytes[0];
        buf[1] = lamp_bytes[1];

        if let Some((first, rest)) = dtcs.split_first() {
            if rest.is_empty() {
                buf[2..6].copy_from_slice(&first.to_bytes());
                buf[6] = PDU_NOT_AVAILABLE;
                buf[7] = PDU_NOT_AVAILABLE;
            } else {
                for (i, dtc) in dtcs.iter().enumerate() {
                    let offset = 2 + i * 4;
                    buf[offset..offset + 4].copy_from_slice(&dtc.to_bytes());
                }
            }
        } else {
            buf[2..6].copy_from_slice(&[0, 0, 0, 0]);
            buf[6] = PDU_NOT_AVAILABLE;
            buf[7] = PDU_NOT_AVAILABLE;
        }

        Ok(required)
    }
}

/// Zero-allocation iterator over [`DiagnosticTroubleCode`] entries in a [`DiagnosticMessage`].
#[derive(Debug, Clone)]
pub struct DtcIter<'a> {
    bytes: &'a [u8],
}

impl Iterator for DtcIter<'_> {
    type Item = DiagnosticTroubleCode;

    fn next(&mut self) -> Option<Self::Item> {
        let &[b0, b1, b2, b3, ref rest @ ..] = self.bytes else {
            return None;
        };
        self.bytes = rest;
        Some(DiagnosticTroubleCode::from_bytes([b0, b1, b2, b3]))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.bytes.len() / 4;
        (len, Some(len))
    }
}

impl ExactSizeIterator for DtcIter<'_> {}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Message1 {
    pub protect_lamp: Option<LampStatus>,
    pub amber_warning_lamp: Option<LampStatus>,
    pub red_stop_lamp: Option<LampStatus>,
    pub malfunction_indicator_lamp: Option<LampStatus>,
    pub protect_lamp_flash: Option<FlashStatus>,
    pub amber_warning_lamp_flash: Option<FlashStatus>,
    pub red_stop_lamp_flash: Option<FlashStatus>,
    pub malfunction_indicator_lamp_flash: Option<FlashStatus>,
    pub suspect_parameter_number: u32,
    pub failure_mode_identifier: u8,
    pub spn_conversion_method: u8,
    pub occurrence_count: u8,
}

impl Message1 {
    /// Decode a single-DTC DM1/DM2 message without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 6 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        let &[b0, b1, b2, b3, b4, b5, ..] = pdu else {
            return Err(DecodeError::InvalidLength {
                expected: 6,
                actual: pdu.len(),
            });
        };
        Ok(Self {
            protect_lamp: LampStatus::from_value(b0),
            amber_warning_lamp: LampStatus::from_value(b0 >> 2),
            red_stop_lamp: LampStatus::from_value(b0 >> 4),
            malfunction_indicator_lamp: LampStatus::from_value(b0 >> 6),
            protect_lamp_flash: FlashStatus::from_value(b1),
            amber_warning_lamp_flash: FlashStatus::from_value(b1 >> 2),
            red_stop_lamp_flash: FlashStatus::from_value(b1 >> 4),
            malfunction_indicator_lamp_flash: FlashStatus::from_value(b1 >> 6),
            suspect_parameter_number: u32::from(b2)
                | (u32::from(b3) << 8)
                | ((u32::from(b4 >> 5) & 0x7) << 16),
            failure_mode_identifier: b4 & 0x1F,
            spn_conversion_method: b5 >> 7,
            occurrence_count: b5 & 0x7F,
        })
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 6 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        Self::try_from_pdu(pdu)
            .unwrap_or_else(|_| panic!("DM1 Message1 requires at least 6 bytes, got {}", pdu.len()))
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        [
            LampStatus::to_value(self.protect_lamp)
                | LampStatus::to_value(self.amber_warning_lamp) << 2
                | LampStatus::to_value(self.red_stop_lamp) << 4
                | LampStatus::to_value(self.malfunction_indicator_lamp) << 6,
            FlashStatus::to_value(self.protect_lamp_flash)
                | FlashStatus::to_value(self.amber_warning_lamp_flash) << 2
                | FlashStatus::to_value(self.red_stop_lamp_flash) << 4
                | FlashStatus::to_value(self.malfunction_indicator_lamp_flash) << 6,
            (self.suspect_parameter_number & 0xFF) as u8,
            ((self.suspect_parameter_number >> 8) & 0xFF) as u8,
            (((self.suspect_parameter_number >> 16) & 0x7) as u8) << 5
                | (self.failure_mode_identifier & 0x1F),
            (self.spn_conversion_method & 0x01) << 7 | (self.occurrence_count & 0x7F),
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
        ]
    }
}

impl core::fmt::Display for Message1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(
            f,
            "Protect Lamp: {:?}, Amber Warning Lamp: {:?}, Red Stop Lamp: {:?}, Malfunction Indicator Lamp: {:?}, \
            Protect Lamp Flash: {:?}, Amber Warning Lamp Flash: {:?}, Red Stop Lamp Flash: {:?}, Malfunction Indicator Lamp Flash: {:?}, \
            Suspect Parameter Number: {}, Failure Mode Identifier: {}, SPN Conversion Method: {}, Occurrence Count: {}",
            self.protect_lamp,
            self.amber_warning_lamp,
            self.red_stop_lamp,
            self.malfunction_indicator_lamp,
            self.protect_lamp_flash,
            self.amber_warning_lamp_flash,
            self.red_stop_lamp_flash,
            self.malfunction_indicator_lamp_flash,
            self.suspect_parameter_number,
            self.failure_mode_identifier,
            self.spn_conversion_method,
            self.occurrence_count
        )
    }
}

/// Diagnostic Readiness 1 (DM5, PGN 65230 / `0xFECE`).
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct DiagnosticReadiness1 {
    /// SPN 1218: Active Trouble Codes count (`0..=250`).
    pub active_dtc_count: Option<u8>,
    /// SPN 1219: Previously Active Trouble Codes count (`0..=250`).
    pub previously_active_dtc_count: Option<u8>,
    /// SPN 1220: OBD Compliance identifier (`0..=250`).
    pub obd_compliance: Option<u8>,
    /// SPN 1221: Continuously Monitored Systems Support/Status bitfield.
    pub continuously_monitored_systems_status: u8,
    /// SPN 1222: Non-continuously Monitored Systems Support bitfield.
    pub non_continuously_monitored_systems_support: u16,
    /// SPN 1223: Non-continuously Monitored Systems Status bitfield.
    pub non_continuously_monitored_systems_status: u16,
}

impl DiagnosticReadiness1 {
    /// Decode a DM5 (PGN 65230) PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        let &[b0, b1, b2, b3, b4, b5, b6, b7, ..] = pdu else {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        };
        Ok(Self {
            active_dtc_count: crate::classify_u8(b0).ok(),
            previously_active_dtc_count: crate::classify_u8(b1).ok(),
            obd_compliance: crate::classify_u8(b2).ok(),
            continuously_monitored_systems_status: b3,
            non_continuously_monitored_systems_support: u16::from_le_bytes([b4, b5]),
            non_continuously_monitored_systems_status: u16::from_le_bytes([b6, b7]),
        })
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 8 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        Self::try_from_pdu(pdu).unwrap_or_else(|e| panic!("DiagnosticReadiness1: {e}"))
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        let support = self
            .non_continuously_monitored_systems_support
            .to_le_bytes();
        let status = self.non_continuously_monitored_systems_status.to_le_bytes();
        [
            self.active_dtc_count
                .map_or(PDU_NOT_AVAILABLE, |v| v.min(250)),
            self.previously_active_dtc_count
                .map_or(PDU_NOT_AVAILABLE, |v| v.min(250)),
            self.obd_compliance
                .map_or(PDU_NOT_AVAILABLE, |v| v.min(250)),
            self.continuously_monitored_systems_status,
            support[0],
            support[1],
            status[0],
            status[1],
        ]
    }
}

impl core::fmt::Display for DiagnosticReadiness1 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Active DTCs: {:?}; Previously active DTCs: {:?}; OBD compliance: {:?}; Cont. monitors: 0x{:02X}; Non-cont. support: 0x{:04X}; Non-cont. status: 0x{:04X}",
            self.active_dtc_count,
            self.previously_active_dtc_count,
            self.obd_compliance,
            self.continuously_monitored_systems_status,
            self.non_continuously_monitored_systems_support,
            self.non_continuously_monitored_systems_status
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagnostic_1_message_1() {
        let diagnostic_message = Message1::from_pdu(&[0x57, 0xFF, 0x9F, 0x00, 0x03, 0x01]);

        assert_eq!(diagnostic_message.protect_lamp, None);
        assert_eq!(diagnostic_message.amber_warning_lamp, Some(LampStatus::On));
        assert_eq!(diagnostic_message.red_stop_lamp, Some(LampStatus::On));
        assert_eq!(
            diagnostic_message.malfunction_indicator_lamp,
            Some(LampStatus::On)
        );
        assert_eq!(diagnostic_message.protect_lamp_flash, None);
        assert_eq!(diagnostic_message.amber_warning_lamp_flash, None);
        assert_eq!(diagnostic_message.red_stop_lamp_flash, None);
        assert_eq!(diagnostic_message.malfunction_indicator_lamp_flash, None);
        assert_eq!(diagnostic_message.suspect_parameter_number, 159);
        assert_eq!(diagnostic_message.failure_mode_identifier, 3);
        assert_eq!(diagnostic_message.spn_conversion_method, 0);
        assert_eq!(diagnostic_message.occurrence_count, 1);
    }

    #[test]
    fn diagnostic_1_message_2() {
        let diagnostic_message = Message1::from_pdu(&[0x57, 0xFF, 0xFB, 0x06, 0x0B, 0x32]);

        assert_eq!(diagnostic_message.protect_lamp, None);
        assert_eq!(diagnostic_message.amber_warning_lamp, Some(LampStatus::On));
        assert_eq!(diagnostic_message.red_stop_lamp, Some(LampStatus::On));
        assert_eq!(
            diagnostic_message.malfunction_indicator_lamp,
            Some(LampStatus::On)
        );
        assert_eq!(diagnostic_message.protect_lamp_flash, None);
        assert_eq!(diagnostic_message.amber_warning_lamp_flash, None);
        assert_eq!(diagnostic_message.red_stop_lamp_flash, None);
        assert_eq!(diagnostic_message.malfunction_indicator_lamp_flash, None);
        assert_eq!(diagnostic_message.suspect_parameter_number, 1787);
        assert_eq!(diagnostic_message.failure_mode_identifier, 11);
        assert_eq!(diagnostic_message.spn_conversion_method, 0);
        assert_eq!(diagnostic_message.occurrence_count, 50);
    }

    #[test]
    fn diagnostic_1_message_3() {
        let diagnostic_message = Message1::from_pdu(&[0x40, 0xFF, 0x7F, 0x02, 0x02, 0x00]);

        assert_eq!(diagnostic_message.protect_lamp, Some(LampStatus::Off));
        assert_eq!(diagnostic_message.amber_warning_lamp, Some(LampStatus::Off));
        assert_eq!(diagnostic_message.red_stop_lamp, Some(LampStatus::Off));
        assert_eq!(
            diagnostic_message.malfunction_indicator_lamp,
            Some(LampStatus::On)
        );
        assert_eq!(diagnostic_message.protect_lamp_flash, None);
        assert_eq!(diagnostic_message.amber_warning_lamp_flash, None);
        assert_eq!(diagnostic_message.red_stop_lamp_flash, None);
        assert_eq!(diagnostic_message.malfunction_indicator_lamp_flash, None);
        assert_eq!(diagnostic_message.suspect_parameter_number, 639);
        assert_eq!(diagnostic_message.failure_mode_identifier, 2);
        assert_eq!(diagnostic_message.spn_conversion_method, 0);
        assert_eq!(diagnostic_message.occurrence_count, 0);
    }

    #[test]
    fn diagnostic_1_message_4() {
        let diagnostic_message = Message1::from_pdu(&[0x00, 0xFF, 0x00, 0x00, 0x00, 0x00]);

        assert_eq!(diagnostic_message.protect_lamp, Some(LampStatus::Off));
        assert_eq!(diagnostic_message.amber_warning_lamp, Some(LampStatus::Off));
        assert_eq!(diagnostic_message.red_stop_lamp, Some(LampStatus::Off));
        assert_eq!(
            diagnostic_message.malfunction_indicator_lamp,
            Some(LampStatus::Off)
        );
        assert_eq!(diagnostic_message.protect_lamp_flash, None);
        assert_eq!(diagnostic_message.amber_warning_lamp_flash, None);
        assert_eq!(diagnostic_message.red_stop_lamp_flash, None);
        assert_eq!(diagnostic_message.malfunction_indicator_lamp_flash, None);
        assert_eq!(diagnostic_message.suspect_parameter_number, 0);
        assert_eq!(diagnostic_message.failure_mode_identifier, 0);
        assert_eq!(diagnostic_message.spn_conversion_method, 0);
        assert_eq!(diagnostic_message.occurrence_count, 0);
    }

    #[test]
    fn diagnostic_1_message_5() {
        let diagnostic_message_encoded = Message1 {
            protect_lamp: Some(LampStatus::Off),
            amber_warning_lamp: Some(LampStatus::Off),
            red_stop_lamp: Some(LampStatus::Off),
            malfunction_indicator_lamp: Some(LampStatus::On),
            protect_lamp_flash: None,
            amber_warning_lamp_flash: None,
            red_stop_lamp_flash: None,
            malfunction_indicator_lamp_flash: None,
            suspect_parameter_number: 639,
            failure_mode_identifier: 2,
            spn_conversion_method: 0,
            occurrence_count: 0,
        }
        .to_pdu();

        assert_eq!(
            diagnostic_message_encoded,
            [0x40, 0xFF, 0x7F, 0x02, 0x02, 0x00, 0xFF, 0xFF]
        );
    }

    #[test]
    fn diagnostic_1_message_6() {
        let diagnostic_message_encoded = Message1 {
            protect_lamp: Some(LampStatus::On),
            amber_warning_lamp: Some(LampStatus::Off),
            red_stop_lamp: Some(LampStatus::On),
            malfunction_indicator_lamp: Some(LampStatus::On),
            protect_lamp_flash: Some(FlashStatus::Slow),
            amber_warning_lamp_flash: None,
            red_stop_lamp_flash: Some(FlashStatus::Slow),
            malfunction_indicator_lamp_flash: Some(FlashStatus::Fast),
            suspect_parameter_number: 639,
            failure_mode_identifier: 2,
            spn_conversion_method: 0,
            occurrence_count: 0,
        }
        .to_pdu();

        let diagnostic_message_decoded = Message1::from_pdu(&diagnostic_message_encoded);

        assert_eq!(
            diagnostic_message_decoded.protect_lamp,
            Some(LampStatus::On)
        );
        assert_eq!(
            diagnostic_message_decoded.amber_warning_lamp,
            Some(LampStatus::Off)
        );
        assert_eq!(
            diagnostic_message_decoded.red_stop_lamp,
            Some(LampStatus::On)
        );
        assert_eq!(
            diagnostic_message_decoded.malfunction_indicator_lamp,
            Some(LampStatus::On)
        );

        assert_eq!(
            diagnostic_message_decoded.protect_lamp_flash,
            Some(FlashStatus::Slow)
        );
        assert_eq!(diagnostic_message_decoded.amber_warning_lamp_flash, None);
        assert_eq!(
            diagnostic_message_decoded.red_stop_lamp_flash,
            Some(FlashStatus::Slow)
        );
        assert_eq!(
            diagnostic_message_decoded.malfunction_indicator_lamp_flash,
            Some(FlashStatus::Fast)
        );
    }

    #[test]
    fn diagnostic_1_message_large_spn() {
        // SPN 524287 (0x7FFFF) = max 19-bit value, FMI = 3
        // Byte 2: 0xFF (SPN bits 7:0)
        // Byte 3: 0xFF (SPN bits 15:8)
        // Byte 4: 0xE3 = (0x7 << 5) | 3 = SPN bits 18:16 in bits 7:5, FMI in bits 4:0
        let diagnostic_message = Message1::from_pdu(&[0x00, 0xFF, 0xFF, 0xFF, 0xE3, 0x00]);

        assert_eq!(diagnostic_message.suspect_parameter_number, 524_287);
        assert_eq!(diagnostic_message.failure_mode_identifier, 3);
    }

    #[test]
    fn diagnostic_1_message_large_spn_roundtrip() {
        // SPN 190000 (0x2E630), FMI = 12
        // Byte 2: 0x30 (SPN bits 7:0)
        // Byte 3: 0xE6 (SPN bits 15:8)
        // Byte 4: (0x2 << 5) | 12 = 0x4C (SPN bits 18:16 in bits 7:5, FMI in bits 4:0)
        let original = Message1 {
            protect_lamp: Some(LampStatus::Off),
            amber_warning_lamp: Some(LampStatus::Off),
            red_stop_lamp: Some(LampStatus::Off),
            malfunction_indicator_lamp: Some(LampStatus::Off),
            protect_lamp_flash: None,
            amber_warning_lamp_flash: None,
            red_stop_lamp_flash: None,
            malfunction_indicator_lamp_flash: None,
            suspect_parameter_number: 190_000,
            failure_mode_identifier: 12,
            spn_conversion_method: 0,
            occurrence_count: 5,
        };

        let encoded = original.to_pdu();
        let decoded = Message1::from_pdu(&encoded);

        assert_eq!(decoded.suspect_parameter_number, 190_000);
        assert_eq!(decoded.failure_mode_identifier, 12);
        assert_eq!(decoded.occurrence_count, 5);

        // Verify byte 4 layout: SPN high bits in 7:5, FMI in 4:0
        assert_eq!(encoded[4], (0x2 << 5) | 0x0C);
    }

    #[test]
    fn lamp_and_flash_status_all_states() {
        for (bits, expected) in [
            (0b00, Some(LampStatus::Off)),
            (0b01, Some(LampStatus::On)),
            (0b10, Some(LampStatus::Error)),
            (0b11, None),
        ] {
            assert_eq!(LampStatus::from_value(bits), expected);
            assert_eq!(LampStatus::from_value(bits | 0xFC), expected);
            assert_eq!(LampStatus::to_value(expected), bits);
        }

        for (bits, expected) in [
            (0b00, Some(FlashStatus::Slow)),
            (0b01, Some(FlashStatus::Fast)),
            (0b10, Some(FlashStatus::Reserved)),
            (0b11, None),
        ] {
            assert_eq!(FlashStatus::from_value(bits), expected);
            assert_eq!(FlashStatus::from_value(bits | 0xFC), expected);
            assert_eq!(FlashStatus::to_value(expected), bits);
        }
    }

    #[test]
    fn diagnostic_1_field_max_and_overflow_masking() {
        let msg = Message1 {
            protect_lamp: Some(LampStatus::Error),
            amber_warning_lamp: Some(LampStatus::On),
            red_stop_lamp: Some(LampStatus::Off),
            malfunction_indicator_lamp: None,
            protect_lamp_flash: Some(FlashStatus::Reserved),
            amber_warning_lamp_flash: Some(FlashStatus::Fast),
            red_stop_lamp_flash: Some(FlashStatus::Slow),
            malfunction_indicator_lamp_flash: None,
            suspect_parameter_number: u32::MAX, // > 19 bits, must mask to 0x7FFFF
            failure_mode_identifier: 0xFF,      // > 5 bits, must mask to 31
            spn_conversion_method: 0xFF,        // > 1 bit, must mask to 1
            occurrence_count: 0xFF,             // > 7 bits, must mask to 127
        };
        let encoded = msg.to_pdu();
        let decoded = Message1::from_pdu(&encoded);
        assert_eq!(decoded.suspect_parameter_number, 0x7_FFFF);
        assert_eq!(decoded.failure_mode_identifier, 31);
        assert_eq!(decoded.spn_conversion_method, 1);
        assert_eq!(decoded.occurrence_count, 127);
        assert_eq!(encoded[6], PDU_NOT_AVAILABLE);
        assert_eq!(encoded[7], PDU_NOT_AVAILABLE);
    }

    #[test]
    #[should_panic(expected = "DM1 Message1 requires at least 6 bytes")]
    fn diagnostic_1_short_pdu_panics() {
        let _ = Message1::from_pdu(&[0x00; 5]);
    }

    #[test]
    fn fmi_exhaustive_roundtrip() {
        for raw in 0u8..=31 {
            let fmi = FailureModeIdentifier::from(raw);
            assert_eq!(u8::from(fmi), raw);
            assert_ne!(fmi.description(), "");
        }
        assert_eq!(
            FailureModeIdentifier::from(3),
            FailureModeIdentifier::VoltageAboveNormal
        );
        assert_eq!(
            FailureModeIdentifier::from(31),
            FailureModeIdentifier::ConditionExists
        );
    }

    #[test]
    fn multi_dtc_encode_decode_zero_one_and_many() {
        let lamps = LampStatuses {
            malfunction_indicator_lamp: Some(LampStatus::On),
            amber_warning_lamp: Some(LampStatus::On),
            red_stop_lamp: Some(LampStatus::Off),
            protect_lamp: Some(LampStatus::Off),
            ..LampStatuses::default()
        };

        // 0 DTCs -> 8-byte "no active faults" frame
        let mut buf = [0u8; 32];
        let len0 = DiagnosticMessage::encode_into(lamps, &[], &mut buf).expect("encode 0 DTCs");
        assert_eq!(len0, 8);
        let dm0 = DiagnosticMessage::try_from_pdu(&buf[..len0]).expect("parse 0 DTCs");
        assert_eq!(dm0.lamps(), lamps);
        assert_eq!(dm0.dtc_count(), 1);
        assert_eq!(dm0.active_dtcs().count(), 0);

        // 1 DTC -> 8-byte single frame
        let single_dtc = DiagnosticTroubleCode {
            spn: 110,
            fmi: 0,
            spn_conversion_method: 0,
            occurrence_count: 3,
        };
        let len1 =
            DiagnosticMessage::encode_into(lamps, &[single_dtc], &mut buf).expect("encode 1 DTC");
        assert_eq!(len1, 8);
        {
            let dm1 = DiagnosticMessage::try_from_pdu(&buf[..len1]).expect("parse 1 DTC");
            let mut iter1 = dm1.active_dtcs();
            assert_eq!(iter1.next(), Some(single_dtc));
            assert_eq!(iter1.next(), None);
        }

        // 3 DTCs -> 14-byte multi-frame BAM payload
        let fault_list = [
            single_dtc,
            DiagnosticTroubleCode {
                spn: 190_000,
                fmi: 12,
                spn_conversion_method: 0,
                occurrence_count: 7,
            },
            DiagnosticTroubleCode {
                spn: 524_287,
                fmi: 31,
                spn_conversion_method: 1,
                occurrence_count: 126,
            },
        ];
        let len3 =
            DiagnosticMessage::encode_into(lamps, &fault_list, &mut buf).expect("encode 3 DTCs");
        assert_eq!(len3, 14);
        {
            let dm3 = DiagnosticMessage::try_from_pdu(&buf[..len3]).expect("parse 3 DTCs");
            assert_eq!(dm3.dtc_count(), 3);
            assert_eq!(dm3.dtcs().len(), 3);
            for (decoded, expected) in dm3.dtcs().zip(fault_list) {
                assert_eq!(decoded, expected);
            }
        }

        // Error cases
        assert_eq!(
            DiagnosticMessage::try_from_pdu(&[0x00]),
            Err(DecodeError::InvalidLength {
                expected: 2,
                actual: 1,
            })
        );
        assert_eq!(
            DiagnosticMessage::encode_into(lamps, &fault_list, &mut buf[..10]),
            Err(DecodeError::BufferTooSmall {
                required: 14,
                available: 10,
            })
        );
        assert_eq!(
            Message1::try_from_pdu(&[0x00; 5]),
            Err(DecodeError::InvalidLength {
                expected: 6,
                actual: 5,
            })
        );
        assert_eq!(
            DiagnosticTroubleCode::try_from_bytes(&[0x00; 3]),
            Err(DecodeError::InvalidLength {
                expected: 4,
                actual: 3,
            })
        );
    }

    #[test]
    fn dm5_roundtrip_clamping_and_short_pdu() {
        let dm5 = DiagnosticReadiness1 {
            active_dtc_count: Some(2),
            previously_active_dtc_count: Some(5),
            obd_compliance: Some(1),
            continuously_monitored_systems_status: 0x37,
            non_continuously_monitored_systems_support: 0x1234,
            non_continuously_monitored_systems_status: 0x5678,
        };
        let pdu = dm5.to_pdu();
        assert_eq!(pdu, [2, 5, 1, 0x37, 0x34, 0x12, 0x78, 0x56]);
        assert_eq!(DiagnosticReadiness1::try_from_pdu(&pdu), Ok(dm5));

        // Clamping > 250 on encode and sentinel rejection on decode
        let clamped = DiagnosticReadiness1 {
            active_dtc_count: Some(255),
            previously_active_dtc_count: None,
            obd_compliance: Some(254),
            continuously_monitored_systems_status: 0xFF,
            non_continuously_monitored_systems_support: 0,
            non_continuously_monitored_systems_status: 0,
        }
        .to_pdu();
        assert_eq!(clamped[0], 250);
        assert_eq!(clamped[1], PDU_NOT_AVAILABLE);
        assert_eq!(clamped[2], 250);

        let err_pdu = [0xFE, 0xFF, 0xFB, 0x00, 0x00, 0x00, 0x00, 0x00];
        let dec = DiagnosticReadiness1::try_from_pdu(&err_pdu).expect("DM5 decode");
        assert_eq!(dec.active_dtc_count, None);
        assert_eq!(dec.previously_active_dtc_count, None);
        assert_eq!(dec.obd_compliance, None);

        assert_eq!(
            DiagnosticReadiness1::try_from_pdu(&[0x00; 7]),
            Err(DecodeError::InvalidLength {
                expected: 8,
                actual: 7,
            })
        );
    }
}
