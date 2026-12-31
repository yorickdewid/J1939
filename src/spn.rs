use crate::{DecodeError, PDU_NOT_AVAILABLE, slots};

//
// Time/Date
//
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct TimeDate {
    /// Year.
    pub year: i32,
    /// Month.
    pub month: u32,
    /// Day.
    pub day: u32,
    /// Hour.
    pub hour: u32,
    /// Minute.
    pub minute: u32,
    /// Second.
    pub second: u32,
    /// Local minute offset (SPN 1601), minutes relative to UTC. None = Not available.
    pub local_minute_offset: Option<i8>,
    /// Local hour offset (SPN 1602), hours relative to UTC. None = Not available.
    pub local_hour_offset: Option<i8>,
}

impl TimeDate {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 6 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        let &[b0, b1, b2, b3, b4, b5, ref rest @ ..] = pdu else {
            return Err(DecodeError::InvalidLength {
                expected: 6,
                actual: pdu.len(),
            });
        };
        let local_minute_offset = rest.first().copied().and_then(slots::minute_offset::dec);
        let local_hour_offset = rest.get(1).copied().and_then(slots::hour_offset::dec);
        Ok(Self {
            year: i32::from(b5) + 1985,
            month: u32::from(b3),
            day: u32::from(b4 >> 2),
            hour: u32::from(b2),
            minute: u32::from(b1),
            second: u32::from(b0 >> 2),
            local_minute_offset,
            local_hour_offset,
        })
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 6 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        Self::try_from_pdu(pdu).unwrap_or_else(|_| {
            panic!(
                "TimeDate::from_pdu requires at least 6 bytes, got {}",
                pdu.len()
            )
        })
    }

    #[must_use]
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn to_pdu(&self) -> [u8; 8] {
        [
            (self.second.min(59) * 4) as u8,
            self.minute.min(59) as u8,
            self.hour.min(23) as u8,
            self.month.min(12) as u8,
            (self.day.min(31) * 4) as u8,
            (self.year.clamp(1985, 2235) - 1985) as u8,
            slots::minute_offset::enc(self.local_minute_offset),
            slots::hour_offset::enc(self.local_hour_offset),
        ]
    }

    #[cfg(feature = "chrono")]
    #[must_use]
    pub fn as_date_time(&self) -> chrono::LocalResult<chrono::DateTime<chrono::Utc>> {
        use chrono::TimeZone;

        chrono::Utc.with_ymd_and_hms(
            self.year,
            self.month,
            self.day,
            self.hour,
            self.minute,
            self.second,
        )
    }

    #[cfg(feature = "chrono")]
    #[must_use]
    pub fn from_date_time(dt: &chrono::DateTime<chrono::Utc>) -> Self {
        use chrono::prelude::*;

        Self {
            year: dt.year(),
            month: dt.month(),
            day: dt.day(),
            hour: dt.hour(),
            minute: dt.minute(),
            second: dt.second(),
            local_minute_offset: None,
            local_hour_offset: None,
        }
    }
}

impl core::fmt::Display for TimeDate {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
            self.year, self.month, self.day, self.hour, self.minute, self.second
        )?;
        match (self.local_hour_offset, self.local_minute_offset) {
            (Some(h), Some(m)) => write!(f, " UTC{h:+03}:{:02}", m.unsigned_abs()),
            (Some(h), None) => write!(f, " UTC{h:+03}:00"),
            _ => Ok(()),
        }
    }
}

//
// Electronic Engine Controller 1
//

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum EngineTorqueMode {
    NoRequest,
    AcceleratorPedal,
    CruiseControl,
    PTOGovernor,
    RoadSpeedGovernor,
    ASRControl,
    TransmissionControl,
    ABSControl,
    TorqueLimiting,
    HighSpeedGovernor,
    BrakingSystem,
    RemoteAccelerator,
    Other,
}

impl EngineTorqueMode {
    #[must_use]
    pub fn from_value(value: u8) -> Option<Self> {
        match value & 0b1111 {
            0b0000 => Some(Self::NoRequest),
            0b0001 => Some(Self::AcceleratorPedal),
            0b0010 => Some(Self::CruiseControl),
            0b0011 => Some(Self::PTOGovernor),
            0b0100 => Some(Self::RoadSpeedGovernor),
            0b0101 => Some(Self::ASRControl),
            0b0110 => Some(Self::TransmissionControl),
            0b0111 => Some(Self::ABSControl),
            0b1000 => Some(Self::TorqueLimiting),
            0b1001 => Some(Self::HighSpeedGovernor),
            0b1010 => Some(Self::BrakingSystem),
            0b1011 => Some(Self::RemoteAccelerator),
            0b1100..=0b1110 => Some(Self::Other),
            _ => None,
        }
    }

    #[must_use]
    pub fn to_value(mode: Option<Self>) -> u8 {
        match mode {
            Some(Self::NoRequest) => 0b0000,
            Some(Self::AcceleratorPedal) => 0b0001,
            Some(Self::CruiseControl) => 0b0010,
            Some(Self::PTOGovernor) => 0b0011,
            Some(Self::RoadSpeedGovernor) => 0b0100,
            Some(Self::ASRControl) => 0b0101,
            Some(Self::TransmissionControl) => 0b0110,
            Some(Self::ABSControl) => 0b0111,
            Some(Self::TorqueLimiting) => 0b1000,
            Some(Self::HighSpeedGovernor) => 0b1001,
            Some(Self::BrakingSystem) => 0b1010,
            Some(Self::RemoteAccelerator) => 0b1011,
            Some(Self::Other) => 0b1110,
            None => 0b1111,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum EngineStarterMode {
    StartNotRequested,
    StarterActiveGearNotEngaged,
    StarterActiveGearEngaged,
    StartFinished,
    StarterInhibitedEngineRunning,
    StarterInhibitedEngineNotReady,
    StarterInhibitedTransmissionInhibited,
    StarterInhibitedActiveImmobilizer,
    StarterInhibitedOverHeat,
    StarterInhibitedReasonUnknown,
    Error,
    Reserved,
}

impl EngineStarterMode {
    #[must_use]
    pub fn from_value(value: u8) -> Option<Self> {
        match value & 0b1111 {
            0b0000 => Some(Self::StartNotRequested),
            0b0001 => Some(Self::StarterActiveGearNotEngaged),
            0b0010 => Some(Self::StarterActiveGearEngaged),
            0b0011 => Some(Self::StartFinished),
            0b0100 => Some(Self::StarterInhibitedEngineRunning),
            0b0101 => Some(Self::StarterInhibitedEngineNotReady),
            0b0110 => Some(Self::StarterInhibitedTransmissionInhibited),
            0b0111 => Some(Self::StarterInhibitedActiveImmobilizer),
            0b1000 => Some(Self::StarterInhibitedOverHeat),
            0b1001..=0b1011 => Some(Self::Reserved),
            0b1100 => Some(Self::StarterInhibitedReasonUnknown),
            0b1101 | 0b1110 => Some(Self::Error),
            _ => None,
        }
    }

    #[must_use]
    pub fn to_value(mode: Option<Self>) -> u8 {
        match mode {
            Some(Self::StartNotRequested) => 0b0000,
            Some(Self::StarterActiveGearNotEngaged) => 0b0001,
            Some(Self::StarterActiveGearEngaged) => 0b0010,
            Some(Self::StartFinished) => 0b0011,
            Some(Self::StarterInhibitedEngineRunning) => 0b0100,
            Some(Self::StarterInhibitedEngineNotReady) => 0b0101,
            Some(Self::StarterInhibitedTransmissionInhibited) => 0b0110,
            Some(Self::StarterInhibitedActiveImmobilizer) => 0b0111,
            Some(Self::StarterInhibitedOverHeat) => 0b1000,
            Some(Self::Reserved) => 0b1001,
            Some(Self::StarterInhibitedReasonUnknown) => 0b1100,
            Some(Self::Error) => 0b1101,
            None => 0b1111,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct ElectronicEngineController1Message {
    /// Engine Torque Mode - SPN 899.
    pub engine_torque_mode: Option<EngineTorqueMode>,
    /// Driver's Demand Engine - Percent Torque.
    pub driver_demand: Option<i8>,
    /// Actual Engine - Percent Torque.
    pub actual_engine: Option<i8>,
    /// Engine Speed.
    pub rpm: Option<u16>,
    /// Source Address of Controlling Device for Engine Control - SPN 1483.
    pub source_addr: Option<u8>,
    /// Engine Starter Mode - SPN 1675.
    pub starter_mode: Option<EngineStarterMode>,
}

impl ElectronicEngineController1Message {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 7 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        if pdu.len() < 7 {
            return Err(DecodeError::InvalidLength {
                expected: 7,
                actual: pdu.len(),
            });
        }
        Ok(Self::from_pdu(pdu))
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 7 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        assert!(
            pdu.len() >= 7,
            "ElectronicEngineController1Message::from_pdu requires at least 7 bytes, got {}",
            pdu.len()
        );
        Self {
            engine_torque_mode: EngineTorqueMode::from_value(pdu[0]),
            driver_demand: slots::position_level2::dec(pdu[1]),
            actual_engine: slots::position_level2::dec(pdu[2]),
            rpm: slots::rotational_velocity::dec([pdu[3], pdu[4]]),
            source_addr: slots::source_address::dec(pdu[5]),
            starter_mode: EngineStarterMode::from_value(pdu[6]),
        }
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        [
            EngineTorqueMode::to_value(self.engine_torque_mode) | 0xF0,
            slots::position_level2::enc(self.driver_demand),
            slots::position_level2::enc(self.actual_engine),
            slots::rotational_velocity::enc(self.rpm)[0],
            slots::rotational_velocity::enc(self.rpm)[1],
            slots::source_address::enc(self.source_addr),
            EngineStarterMode::to_value(self.starter_mode) | 0xF0,
            PDU_NOT_AVAILABLE,
        ]
    }

    /// Decode SPN 2432 (Engine Demand - Percent Torque, byte 8 / `pdu[7]`, `1%/bit`, `-125..=125%`).
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes.
    pub fn engine_demand_percent_torque_from_pdu(pdu: &[u8]) -> Result<Option<i8>, DecodeError> {
        let Some(&b7) = pdu.get(7) else {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        };
        Ok(slots::position_level2::dec(b7))
    }

    /// Decode SPN 4154 (Actual Engine - Percent Torque High Resolution, byte 1 upper nibble,
    /// `0.125%/bit` in eighths of a percent, `0..=7`; `None` for error/N/A).
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` is empty.
    pub fn actual_torque_high_res_from_pdu(pdu: &[u8]) -> Result<Option<u8>, DecodeError> {
        let Some(&b0) = pdu.first() else {
            return Err(DecodeError::InvalidLength {
                expected: 1,
                actual: 0,
            });
        };
        let nibble = b0 >> 4;
        if nibble <= 7 {
            Ok(Some(nibble))
        } else {
            Ok(None)
        }
    }
}

impl core::fmt::Display for ElectronicEngineController1Message {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Torque mode: {:?}; Driver demand: {}%; Actual engine: {}%; RPM: {}; Starter mode: {:?}",
            self.engine_torque_mode,
            self.driver_demand.unwrap_or(0),
            self.actual_engine.unwrap_or(0),
            self.rpm.unwrap_or(0),
            self.starter_mode
        )
    }
}

//
// Electronic Engine Controller 2
//

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct ElectronicEngineController2Message {
    /// Switch signal which indicates the state of the accelerator pedal 1 low
    /// idle switch.
    pub accelerator_pedal1_low_idle_switch: Option<bool>,
    /// Switch signal which indicates whether the accelerator pedal kickdown
    /// switch is opened or closed.
    pub accelerator_pedal_kickdown_switch: Option<bool>,
    /// Status (active or not active) of the system used to limit maximum vehicle velocity.
    pub road_speed_limit_status: Option<bool>,
    /// The ratio of actual position of the analog engine speed/torque request input device
    /// (such as an accelerator pedal or throttle lever) to the maximum position of the input device.
    pub accelerator_pedal_position1: Option<u8>,
    /// The ratio of actual engine percent torque (indicated) to maximum indicated
    // torque available at the current engine speed, clipped to zero torque during engine braking.
    pub percent_load_at_current_speed: Option<u8>,
    /// The ratio of actual position of the remote analog engine speed/torque
    // request input device (such as an accelerator pedal or throttle lever) to the maximum position of the input device.
    pub remote_accelerator_pedal_position: Option<u8>,
}

impl ElectronicEngineController2Message {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 4 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        if pdu.len() < 4 {
            return Err(DecodeError::InvalidLength {
                expected: 4,
                actual: pdu.len(),
            });
        }
        Ok(Self::from_pdu(pdu))
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 4 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        assert!(
            pdu.len() >= 4,
            "ElectronicEngineController2Message::from_pdu requires at least 4 bytes, got {}",
            pdu.len()
        );
        Self {
            accelerator_pedal1_low_idle_switch: slots::bool_from_value(pdu[0]),
            accelerator_pedal_kickdown_switch: slots::bool_from_value(pdu[0] >> 2),
            road_speed_limit_status: slots::bool_from_value(pdu[0] >> 4),
            accelerator_pedal_position1: slots::position_level::dec(pdu[1]),
            percent_load_at_current_speed: slots::position_level3::dec(pdu[2]),
            remote_accelerator_pedal_position: slots::position_level::dec(pdu[3]),
        }
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        [
            slots::bool_to_value(self.accelerator_pedal1_low_idle_switch)
                | slots::bool_to_value(self.accelerator_pedal_kickdown_switch) << 2
                | slots::bool_to_value(self.road_speed_limit_status) << 4
                | 0xC0,
            slots::position_level::enc(self.accelerator_pedal_position1),
            slots::position_level3::enc(self.percent_load_at_current_speed),
            slots::position_level::enc(self.remote_accelerator_pedal_position),
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
        ]
    }

    /// Decode SPN 29 (Accelerator Pedal Position 2, byte 5 / `pdu[4]`, `0.4%/bit`, `0..=100%`).
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 5 bytes.
    pub fn accelerator_pedal_position2_from_pdu(pdu: &[u8]) -> Result<Option<u8>, DecodeError> {
        let Some(&b4) = pdu.get(4) else {
            return Err(DecodeError::InvalidLength {
                expected: 5,
                actual: pdu.len(),
            });
        };
        Ok(slots::position_level::dec(b4))
    }

    /// Decode SPN 3357 (Actual Maximum Available Engine - Percent Torque, byte 7 / `pdu[6]`,
    /// `0.4%/bit`, `0..=100%`).
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 7 bytes.
    pub fn actual_max_available_percent_torque_from_pdu(
        pdu: &[u8],
    ) -> Result<Option<u8>, DecodeError> {
        let Some(&b6) = pdu.get(6) else {
            return Err(DecodeError::InvalidLength {
                expected: 7,
                actual: pdu.len(),
            });
        };
        Ok(slots::position_level::dec(b6))
    }
}

impl core::fmt::Display for ElectronicEngineController2Message {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Accelerator pedal 1 low idle switch: {:?}; Accelerator pedal kickdown switch: {:?}; Road speed limit status: {:?}; Accelerator pedal position 1: {}%; Percent load at current speed: {}%; Remote accelerator pedal position: {}%",
            self.accelerator_pedal1_low_idle_switch,
            self.accelerator_pedal_kickdown_switch,
            self.road_speed_limit_status,
            self.accelerator_pedal_position1.unwrap_or(0),
            self.percent_load_at_current_speed.unwrap_or(0),
            self.remote_accelerator_pedal_position.unwrap_or(0)
        )
    }
}

//
// Electronic Engine Controller 3
//

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct ElectronicEngineController3Message {
    /// The calculated torque that indicates the amount of torque required by
    /// the basic engine itself added by the loss torque of accessories.
    pub nominal_friction_percent_torque: Option<i8>,
    /// An indication by the engine of the optimal operating speed of the engine
    /// for the current existing conditions. These conditions may include the torque generated to accommodate powertrain demands from the
    /// operator (via the accelerator pedal), cruise control, road speed limit governors, or ASR. Dynamic commands from functions such as
    /// smoke control or shift control are excluded from this calculation.
    pub engines_desired_operating_speed: Option<u16>,
    /// This byte is utilized in transmission gear
    /// selection routines and indicates the engine's preference of lower versus higher engine speeds should its desired speed not be achievable.
    pub engines_desired_operating_speed_asymmetry_adjustment: Option<u8>,
}

impl ElectronicEngineController3Message {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 4 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        if pdu.len() < 4 {
            return Err(DecodeError::InvalidLength {
                expected: 4,
                actual: pdu.len(),
            });
        }
        Ok(Self::from_pdu(pdu))
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 4 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        assert!(
            pdu.len() >= 4,
            "ElectronicEngineController3Message::from_pdu requires at least 4 bytes, got {}",
            pdu.len()
        );
        Self {
            nominal_friction_percent_torque: slots::position_level2::dec(pdu[0]),
            engines_desired_operating_speed: slots::rotational_velocity::dec([pdu[1], pdu[2]]),
            engines_desired_operating_speed_asymmetry_adjustment: slots::count::dec(pdu[3]),
        }
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        [
            slots::position_level2::enc(self.nominal_friction_percent_torque),
            slots::rotational_velocity::enc(self.engines_desired_operating_speed)[0],
            slots::rotational_velocity::enc(self.engines_desired_operating_speed)[1],
            slots::count::enc(self.engines_desired_operating_speed_asymmetry_adjustment),
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
        ]
    }
}

impl core::fmt::Display for ElectronicEngineController3Message {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Nominal friction percent torque: {}%; Engines desired operating speed: {} RPM; Engines desired operating speed asymmetry adjustment: {}",
            self.nominal_friction_percent_torque.unwrap_or(0),
            self.engines_desired_operating_speed.unwrap_or(0),
            self.engines_desired_operating_speed_asymmetry_adjustment
                .unwrap_or(0)
        )
    }
}

//
// Torque Speed Control 1
//

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum OverrideControlMode {
    OverrideDisabled,
    SpeedControl,
    TorqueControl,
    SpeedTorqueLimitControl,
}

impl OverrideControlMode {
    #[must_use]
    pub fn from_value(value: u8) -> Self {
        match value & 0b11 {
            0b00 => OverrideControlMode::OverrideDisabled,
            0b01 => OverrideControlMode::SpeedControl,
            0b10 => OverrideControlMode::TorqueControl,
            0b11 => OverrideControlMode::SpeedTorqueLimitControl,
            _ => unreachable!(),
        }
    }

    #[must_use]
    pub fn to_value(mode: Self) -> u8 {
        match mode {
            OverrideControlMode::OverrideDisabled => 0b00,
            OverrideControlMode::SpeedControl => 0b01,
            OverrideControlMode::TorqueControl => 0b10,
            OverrideControlMode::SpeedTorqueLimitControl => 0b11,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum RequestedSpeedControlCondition {
    TransientOptimizedDriveLineDisengaged,
    StabilityOptimizedDriveLineDisengaged,
    StabilityOptimizedDriveLineEngaged1,
    StabilityOptimizedDriveLineEngaged2,
}

impl RequestedSpeedControlCondition {
    #[must_use]
    pub fn from_value(value: u8) -> Self {
        match value & 0b11 {
            0b00 => RequestedSpeedControlCondition::TransientOptimizedDriveLineDisengaged,
            0b01 => RequestedSpeedControlCondition::StabilityOptimizedDriveLineDisengaged,
            0b10 => RequestedSpeedControlCondition::StabilityOptimizedDriveLineEngaged1,
            0b11 => RequestedSpeedControlCondition::StabilityOptimizedDriveLineEngaged2,
            _ => unreachable!(),
        }
    }

    #[must_use]
    pub fn to_value(condition: Self) -> u8 {
        match condition {
            RequestedSpeedControlCondition::TransientOptimizedDriveLineDisengaged => 0b00,
            RequestedSpeedControlCondition::StabilityOptimizedDriveLineDisengaged => 0b01,
            RequestedSpeedControlCondition::StabilityOptimizedDriveLineEngaged1 => 0b10,
            RequestedSpeedControlCondition::StabilityOptimizedDriveLineEngaged2 => 0b11,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum OverrideControlModePriority {
    HighestPriority,
    HighPriority,
    MediumPriority,
    LowPriority,
}

impl OverrideControlModePriority {
    #[must_use]
    pub fn from_value(value: u8) -> Self {
        match value & 0b11 {
            0b00 => OverrideControlModePriority::HighestPriority,
            0b01 => OverrideControlModePriority::HighPriority,
            0b10 => OverrideControlModePriority::MediumPriority,
            0b11 => OverrideControlModePriority::LowPriority,
            _ => unreachable!(),
        }
    }

    #[must_use]
    pub fn to_value(priority: Self) -> u8 {
        match priority {
            OverrideControlModePriority::HighestPriority => 0b00,
            OverrideControlModePriority::HighPriority => 0b01,
            OverrideControlModePriority::MediumPriority => 0b10,
            OverrideControlModePriority::LowPriority => 0b11,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct TorqueSpeedControl1Message {
    /// Override control mode - SPN 695
    pub override_control_mode: OverrideControlMode,
    /// This mode tells the engine control system the governor characteristics that are desired during speed control.
    pub speed_control_condition: RequestedSpeedControlCondition,
    /// This field is used as an input to the engine or retarder to determine the
    /// priority of the Override Control Mode received in the Torque/Speed Control message (see PGN 0). The default is 11 (Low priority). It
    /// is not required to use the same priority during the entire override function. For example, the transmission can use priority 01 (High
    /// priority) during a shift, but can set the priority to 11 (Low priority) at the end of the shift to allow traction control to also interact with
    /// the torque limit of the engine.
    pub control_mode_priority: OverrideControlModePriority,
    /// Requested speed or speed limit - SPN 898
    pub speed: Option<u16>,
    /// Requested torque or torque limit - SPN 518
    pub torque: Option<i8>,
}

impl TorqueSpeedControl1Message {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 4 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        if pdu.len() < 4 {
            return Err(DecodeError::InvalidLength {
                expected: 4,
                actual: pdu.len(),
            });
        }
        Ok(Self::from_pdu(pdu))
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 4 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        assert!(
            pdu.len() >= 4,
            "TorqueSpeedControl1Message::from_pdu requires at least 4 bytes, got {}",
            pdu.len()
        );
        Self {
            override_control_mode: OverrideControlMode::from_value(pdu[0]),
            speed_control_condition: RequestedSpeedControlCondition::from_value(pdu[0] >> 2),
            control_mode_priority: OverrideControlModePriority::from_value(pdu[0] >> 4),
            speed: slots::rotational_velocity::dec([pdu[1], pdu[2]]),
            torque: slots::position_level2::dec(pdu[3]),
        }
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        [
            OverrideControlMode::to_value(self.override_control_mode)
                | RequestedSpeedControlCondition::to_value(self.speed_control_condition) << 2
                | OverrideControlModePriority::to_value(self.control_mode_priority) << 4
                | 0xC0,
            slots::rotational_velocity::enc(self.speed)[0],
            slots::rotational_velocity::enc(self.speed)[1],
            slots::position_level2::enc(self.torque),
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
        ]
    }

    /// Compute the SAE J1939-71 SPN 4207 TSC1 message checksum (`0..=7`) for bytes `0..7`,
    /// 4-bit rolling counter `counter` (SPN 4206, valid `0..=7`), and the 29-bit CAN [`crate::Id`].
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub const fn compute_checksum(id: crate::Id, pdu: &[u8; 8], counter: u8) -> u8 {
        let id_bytes = id.as_raw().to_le_bytes();
        let sum = (pdu[0] as u32)
            + (pdu[1] as u32)
            + (pdu[2] as u32)
            + (pdu[3] as u32)
            + (pdu[4] as u32)
            + (pdu[5] as u32)
            + (pdu[6] as u32)
            + ((counter & 0x0F) as u32)
            + (id_bytes[0] as u32)
            + (id_bytes[1] as u32)
            + (id_bytes[2] as u32)
            + (id_bytes[3] as u32);
        ((((sum >> 6) & 0x03) + (sum >> 3) + sum) & 0x07) as u8
    }

    /// Encode this TSC1 message into an 8-byte PDU with byte 8 populated with
    /// SPN 4206 (`counter & 0x07`) and SPN 4207 (SAE J1939-71 checksum).
    #[must_use]
    pub fn to_pdu_with_checksum(&self, id: crate::Id, counter: u8) -> [u8; 8] {
        let mut pdu = self.to_pdu();
        let ctr = counter & 0x07;
        let checksum = Self::compute_checksum(id, &pdu, ctr);
        pdu[7] = (checksum << 4) | ctr;
        pdu
    }

    /// Verify the SAE J1939-71 SPN 4207 checksum in byte 8 of a TSC1 PDU, returning the
    /// 4-bit message counter (SPN 4206) if valid.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes, or
    /// [`DecodeError::InvalidData`] if the checksum does not match.
    pub fn verify_checksum(id: crate::Id, pdu: &[u8]) -> Result<u8, DecodeError> {
        let &[b0, b1, b2, b3, b4, b5, b6, b7, ..] = pdu else {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        };
        let counter = b7 & 0x0F;
        let received_checksum = b7 >> 4;
        let expected = Self::compute_checksum(id, &[b0, b1, b2, b3, b4, b5, b6, b7], counter);
        if received_checksum == expected {
            Ok(counter)
        } else {
            Err(DecodeError::InvalidData)
        }
    }
}

impl core::fmt::Display for TorqueSpeedControl1Message {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Override control mode: {:?}; Speed control condition: {:?}; Control mode priority: {:?}; Speed: {}; Torque: {}",
            self.override_control_mode,
            self.speed_control_condition,
            self.control_mode_priority,
            self.speed.unwrap_or(0),
            self.torque.unwrap_or(0)
        )
    }
}

//
// Ambient Conditions
//

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct AmbientConditionsMessage {
    /// Barometric pressure.
    pub barometric_pressure: Option<u8>,
    /// Cab interior temperature.
    pub cab_interior_temperature: Option<i16>,
    /// Ambient air temperature.
    pub ambient_air_temperature: Option<i16>,
    /// Air inlet temperature.
    pub air_inlet_temperature: Option<i16>,
    /// Road surface temperature.
    pub road_surface_temperature: Option<i16>,
}

impl AmbientConditionsMessage {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        if pdu.len() < 8 {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        }
        Ok(Self::from_pdu(pdu))
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 8 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        assert!(
            pdu.len() >= 8,
            "AmbientConditionsMessage::from_pdu requires at least 8 bytes, got {}",
            pdu.len()
        );
        Self {
            barometric_pressure: slots::pressure6::dec(pdu[0]),
            cab_interior_temperature: slots::temperature::dec([pdu[1], pdu[2]]),
            ambient_air_temperature: slots::temperature::dec([pdu[3], pdu[4]]),
            air_inlet_temperature: slots::temperature2::dec(pdu[5]),
            road_surface_temperature: slots::temperature::dec([pdu[6], pdu[7]]),
        }
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        [
            slots::pressure6::enc(self.barometric_pressure),
            slots::temperature::enc(self.cab_interior_temperature)[0],
            slots::temperature::enc(self.cab_interior_temperature)[1],
            slots::temperature::enc(self.ambient_air_temperature)[0],
            slots::temperature::enc(self.ambient_air_temperature)[1],
            slots::temperature2::enc(self.air_inlet_temperature),
            slots::temperature::enc(self.road_surface_temperature)[0],
            slots::temperature::enc(self.road_surface_temperature)[1],
        ]
    }
}

impl core::fmt::Display for AmbientConditionsMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Barometric pressure: {} kPa; Cab interior temperature: {}°C; Ambient air temperature: {}°C; Air inlet temperature: {}°C; Road surface temperature: {}°C",
            self.barometric_pressure.unwrap_or(0),
            self.cab_interior_temperature.unwrap_or(0),
            self.ambient_air_temperature.unwrap_or(0),
            self.air_inlet_temperature.unwrap_or(0),
            self.road_surface_temperature.unwrap_or(0)
        )
    }
}

//
// Vehicle Position
//

#[derive(Debug, Copy, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct VehiclePositionMessage {
    /// Latitude (degrees, -210.0 to +211.1081215).
    pub latitude: Option<f64>,
    /// Longitude (degrees, -210.0 to +211.1081215).
    pub longitude: Option<f64>,
}

impl VehiclePositionMessage {
    /// Decode from a J1939 PDU without panicking.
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
            latitude: crate::classify_u32([b0, b1, b2, b3])
                .ok()
                .map(|raw| (f64::from(raw) * 1e-7 - 210.0).clamp(-210.0, 211.108_121_5)),
            longitude: crate::classify_u32([b4, b5, b6, b7])
                .ok()
                .map(|raw| (f64::from(raw) * 1e-7 - 210.0).clamp(-210.0, 211.108_121_5)),
        })
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 8 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        Self::try_from_pdu(pdu).unwrap_or_else(|_| {
            panic!(
                "VehiclePositionMessage::from_pdu requires at least 8 bytes, got {}",
                pdu.len()
            )
        })
    }

    #[must_use]
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn to_pdu(&self) -> [u8; 8] {
        let lat_bytes = match self.latitude {
            Some(v) if v.is_finite() => {
                let raw = (((v.clamp(-210.0, 211.108_121_5) + 210.0) * 1e7 + 0.5) as u32)
                    .min(0xFAFF_FFFF);
                raw.to_le_bytes()
            }
            _ => [PDU_NOT_AVAILABLE; 4],
        };
        let lon_bytes = match self.longitude {
            Some(v) if v.is_finite() => {
                let raw = (((v.clamp(-210.0, 211.108_121_5) + 210.0) * 1e7 + 0.5) as u32)
                    .min(0xFAFF_FFFF);
                raw.to_le_bytes()
            }
            _ => [PDU_NOT_AVAILABLE; 4],
        };

        [
            lat_bytes[0],
            lat_bytes[1],
            lat_bytes[2],
            lat_bytes[3],
            lon_bytes[0],
            lon_bytes[1],
            lon_bytes[2],
            lon_bytes[3],
        ]
    }
}

impl core::fmt::Display for VehiclePositionMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Latitude: {:?}; Longitude: {:?}",
            self.latitude.unwrap_or(0.0),
            self.longitude.unwrap_or(0.0)
        )
    }
}

//
// Fuel Economy
//

#[derive(Debug, Copy, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct FuelEconomyMessage {
    /// Amount of fuel consumed by engine per unit of time.
    pub fuel_rate: Option<f32>,
    /// Current fuel economy at current vehicle velocity.
    pub instantaneous_fuel_economy: Option<f32>,
    /// Average of instantaneous fuel economy for that segment of vehicle operation of interest.
    pub average_fuel_economy: Option<f32>,
    /// The position of the valve used to regulate the supply of a fluid, usually air or fuel/air
    /// mixture, to an engine. 0% represents no supply and 100% is full supply.
    pub throttle_position: Option<u8>,
}

impl FuelEconomyMessage {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 7 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        let &[b0, b1, b2, b3, b4, b5, b6, ..] = pdu else {
            return Err(DecodeError::InvalidLength {
                expected: 7,
                actual: pdu.len(),
            });
        };
        Ok(Self {
            fuel_rate: crate::classify_u16([b0, b1])
                .ok()
                .map(|raw| (f32::from(raw) * 0.05).clamp(0.0, 3212.75)),
            instantaneous_fuel_economy: crate::classify_u16([b2, b3])
                .ok()
                .map(|raw| (f32::from(raw) * (1.0 / 512.0)).clamp(0.0, 125.498_05)),
            average_fuel_economy: crate::classify_u16([b4, b5])
                .ok()
                .map(|raw| (f32::from(raw) * (1.0 / 512.0)).clamp(0.0, 125.498_05)),
            throttle_position: slots::position_level::dec(b6),
        })
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 7 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        Self::try_from_pdu(pdu).unwrap_or_else(|_| {
            panic!(
                "FuelEconomyMessage::from_pdu requires at least 7 bytes, got {}",
                pdu.len()
            )
        })
    }

    #[must_use]
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn to_pdu(&self) -> [u8; 8] {
        let fuel_rate_bytes = match self.fuel_rate {
            Some(v) if v.is_finite() => {
                (((v.clamp(0.0, 3212.75) * 20.0 + 0.5) as u16).min(0xFAFF)).to_le_bytes()
            }
            _ => [PDU_NOT_AVAILABLE; 2],
        };
        let inst_bytes = match self.instantaneous_fuel_economy {
            Some(v) if v.is_finite() => {
                (((v.clamp(0.0, 125.498_05) * 512.0 + 0.5) as u16).min(0xFAFF)).to_le_bytes()
            }
            _ => [PDU_NOT_AVAILABLE; 2],
        };
        let avg_bytes = match self.average_fuel_economy {
            Some(v) if v.is_finite() => {
                (((v.clamp(0.0, 125.498_05) * 512.0 + 0.5) as u16).min(0xFAFF)).to_le_bytes()
            }
            _ => [PDU_NOT_AVAILABLE; 2],
        };

        [
            fuel_rate_bytes[0],
            fuel_rate_bytes[1],
            inst_bytes[0],
            inst_bytes[1],
            avg_bytes[0],
            avg_bytes[1],
            slots::position_level::enc(self.throttle_position),
            PDU_NOT_AVAILABLE,
        ]
    }
}

impl core::fmt::Display for FuelEconomyMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Fuel rate: {} L/h; Instantaneous fuel economy: {} km/L; Average fuel economy: {} km/L; Throttle position: {}%",
            self.fuel_rate.unwrap_or(0.0),
            self.instantaneous_fuel_economy.unwrap_or(0.0),
            self.average_fuel_economy.unwrap_or(0.0),
            self.throttle_position.unwrap_or(0)
        )
    }
}

//
// Engine Fluid Level/Pressure 1
//

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct EngineFluidLevelPressure1Message {
    /// Gage pressure of fuel in system as delivered from supply pump to the injection pump.
    pub fuel_delivery_pressure: Option<u16>,
    /// Differential crankcase blow-by pressure as measured through a tube with a venturi.
    pub extended_crankcase_blow_by_pressure: Option<u8>,
    /// Ratio of current volume of engine sump oil to maximum required volume.
    pub engine_oil_level: Option<u8>,
    /// Gage pressure of oil in engine lubrication system as provided by oil pump.
    pub engine_oil_pressure: Option<u16>,
    /// Gage pressure inside engine crankcase.
    pub crankcase_pressure: Option<i16>,
    /// Gage pressure of liquid found in engine cooling system.
    pub coolant_pressure: Option<u16>,
    /// Ratio of volume of liquid found in engine cooling system to total cooling system volume. Typical
    /// monitoring location is in the coolant expansion tank.
    pub coolant_level: Option<u8>,
}

impl EngineFluidLevelPressure1Message {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        if pdu.len() < 8 {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        }
        Ok(Self::from_pdu(pdu))
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 8 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        assert!(
            pdu.len() >= 8,
            "EngineFluidLevelPressure1Message::from_pdu requires at least 8 bytes, got {}",
            pdu.len()
        );
        Self {
            fuel_delivery_pressure: slots::pressure::dec(pdu[0]),
            extended_crankcase_blow_by_pressure: slots::pressure2::dec(pdu[1]),
            engine_oil_level: slots::position_level::dec(pdu[2]),
            engine_oil_pressure: slots::pressure::dec(pdu[3]),
            crankcase_pressure: slots::pressure4::dec([pdu[4], pdu[5]]),
            coolant_pressure: slots::pressure3::dec(pdu[6]),
            coolant_level: slots::position_level::dec(pdu[7]),
        }
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        [
            slots::pressure::enc(self.fuel_delivery_pressure),
            slots::pressure2::enc(self.extended_crankcase_blow_by_pressure),
            slots::position_level::enc(self.engine_oil_level),
            slots::pressure::enc(self.engine_oil_pressure),
            slots::pressure4::enc(self.crankcase_pressure)[0],
            slots::pressure4::enc(self.crankcase_pressure)[1],
            slots::pressure3::enc(self.coolant_pressure),
            slots::position_level::enc(self.coolant_level),
        ]
    }
}

impl core::fmt::Display for EngineFluidLevelPressure1Message {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Fuel delivery pressure: {} kPa; Extended crankcase blow-by pressure: {} kPa; Engine oil level: {}%; Engine oil pressure: {} kPa; Crankcase pressure: {} kPa; Coolant pressure: {} kPa; Coolant level: {}%",
            self.fuel_delivery_pressure.unwrap_or(0),
            self.extended_crankcase_blow_by_pressure.unwrap_or(0),
            self.engine_oil_level.unwrap_or(0),
            self.engine_oil_pressure.unwrap_or(0),
            self.crankcase_pressure.unwrap_or(0),
            self.coolant_pressure.unwrap_or(0),
            self.coolant_level.unwrap_or(0)
        )
    }
}

//
// Fuel Consumption (Liquid)
//

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct FuelConsumptionMessage {
    /// Fuel consumed during all or part of a journey.
    pub trip_fuel: Option<u32>,
    /// Accumulated amount of fuel used during vehicle operation.
    pub total_fuel_used: Option<u32>,
}

impl FuelConsumptionMessage {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        if pdu.len() < 8 {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        }
        Ok(Self::from_pdu(pdu))
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 8 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        assert!(
            pdu.len() >= 8,
            "FuelConsumptionMessage::from_pdu requires at least 8 bytes, got {}",
            pdu.len()
        );
        Self {
            trip_fuel: slots::liquid_fuel_usage::dec([pdu[0], pdu[1], pdu[2], pdu[3]]),
            total_fuel_used: slots::liquid_fuel_usage::dec([pdu[4], pdu[5], pdu[6], pdu[7]]),
        }
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        [
            slots::liquid_fuel_usage::enc(self.trip_fuel)[0],
            slots::liquid_fuel_usage::enc(self.trip_fuel)[1],
            slots::liquid_fuel_usage::enc(self.trip_fuel)[2],
            slots::liquid_fuel_usage::enc(self.trip_fuel)[3],
            slots::liquid_fuel_usage::enc(self.total_fuel_used)[0],
            slots::liquid_fuel_usage::enc(self.total_fuel_used)[1],
            slots::liquid_fuel_usage::enc(self.total_fuel_used)[2],
            slots::liquid_fuel_usage::enc(self.total_fuel_used)[3],
        ]
    }
}

impl core::fmt::Display for FuelConsumptionMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Trip fuel: {} L; Total fuel used: {} L",
            self.trip_fuel.unwrap_or(0),
            self.total_fuel_used.unwrap_or(0)
        )
    }
}

//
// Vehicle Distance
//

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct VehicleDistanceMessage {
    /// Distance traveled during all or part of a journey.
    pub trip_distance: Option<u32>,
    /// Accumulated distance traveled by vehicle during its operation.
    pub total_vehicle_distance: Option<u32>,
}

impl VehicleDistanceMessage {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        if pdu.len() < 8 {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        }
        Ok(Self::from_pdu(pdu))
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 8 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        assert!(
            pdu.len() >= 8,
            "VehicleDistanceMessage::from_pdu requires at least 8 bytes, got {}",
            pdu.len()
        );
        Self {
            trip_distance: slots::distance::dec([pdu[0], pdu[1], pdu[2], pdu[3]]),
            total_vehicle_distance: slots::distance::dec([pdu[4], pdu[5], pdu[6], pdu[7]]),
        }
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        [
            slots::distance::enc(self.trip_distance)[0],
            slots::distance::enc(self.trip_distance)[1],
            slots::distance::enc(self.trip_distance)[2],
            slots::distance::enc(self.trip_distance)[3],
            slots::distance::enc(self.total_vehicle_distance)[0],
            slots::distance::enc(self.total_vehicle_distance)[1],
            slots::distance::enc(self.total_vehicle_distance)[2],
            slots::distance::enc(self.total_vehicle_distance)[3],
        ]
    }
}

impl core::fmt::Display for VehicleDistanceMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Trip distance: {} km; Total vehicle distance: {} km",
            self.trip_distance.unwrap_or(0),
            self.total_vehicle_distance.unwrap_or(0)
        )
    }
}

//
// ECU History
//

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct ECUHistoryMessage {
    /// Total distance accumulated over the life of the ECU. When the ECU is replaced this value
    /// shall be reset.
    pub total_ecu_distance: Option<u32>,
    /// Total time accumulated over the life of the ECU, from ignition switch ON to ignition
    /// switch OFF. When the ECU is replaced this value shall be reset.
    pub total_ecu_run_time: Option<u32>,
}

impl ECUHistoryMessage {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        if pdu.len() < 8 {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        }
        Ok(Self::from_pdu(pdu))
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 8 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        assert!(
            pdu.len() >= 8,
            "ECUHistoryMessage::from_pdu requires at least 8 bytes, got {}",
            pdu.len()
        );
        Self {
            total_ecu_distance: slots::distance::dec([pdu[0], pdu[1], pdu[2], pdu[3]]),
            total_ecu_run_time: slots::time::dec([pdu[4], pdu[5], pdu[6], pdu[7]]),
        }
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        [
            slots::distance::enc(self.total_ecu_distance)[0],
            slots::distance::enc(self.total_ecu_distance)[1],
            slots::distance::enc(self.total_ecu_distance)[2],
            slots::distance::enc(self.total_ecu_distance)[3],
            slots::time::enc(self.total_ecu_run_time)[0],
            slots::time::enc(self.total_ecu_run_time)[1],
            slots::time::enc(self.total_ecu_run_time)[2],
            slots::time::enc(self.total_ecu_run_time)[3],
        ]
    }
}

//
// High Resolution Vehicle Distance (PGN 65217)
//

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct HighResolutionVehicleDistanceMessage {
    /// Accumulated distance traveled by the vehicle during its operation (meters).
    pub total_vehicle_distance_m: Option<u64>,
    /// Distance traveled during trip (meters).
    pub trip_distance_m: Option<u64>,
}

impl HighResolutionVehicleDistanceMessage {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        if pdu.len() < 8 {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        }
        Ok(Self::from_pdu(pdu))
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 8 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        assert!(
            pdu.len() >= 8,
            "HighResolutionVehicleDistanceMessage::from_pdu requires at least 8 bytes, got {}",
            pdu.len()
        );
        Self {
            total_vehicle_distance_m: slots::distance5m::dec([pdu[0], pdu[1], pdu[2], pdu[3]]),
            trip_distance_m: slots::distance5m::dec([pdu[4], pdu[5], pdu[6], pdu[7]]),
        }
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        [
            slots::distance5m::enc(self.total_vehicle_distance_m)[0],
            slots::distance5m::enc(self.total_vehicle_distance_m)[1],
            slots::distance5m::enc(self.total_vehicle_distance_m)[2],
            slots::distance5m::enc(self.total_vehicle_distance_m)[3],
            slots::distance5m::enc(self.trip_distance_m)[0],
            slots::distance5m::enc(self.trip_distance_m)[1],
            slots::distance5m::enc(self.trip_distance_m)[2],
            slots::distance5m::enc(self.trip_distance_m)[3],
        ]
    }
}

impl core::fmt::Display for HighResolutionVehicleDistanceMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Trip distance (m): {}; Total vehicle distance (m): {}",
            self.trip_distance_m.unwrap_or(0),
            self.total_vehicle_distance_m.unwrap_or(0)
        )
    }
}

//
// Tachograph (PGN 65132)
//

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum DriverWorkingState {
    RestSleeping,
    DriverAvailableShortBreak,
    Work,
    Drive,
}

impl DriverWorkingState {
    #[must_use]
    pub fn from_value(value: u8) -> Option<Self> {
        match value & 0b111 {
            0b000 => Some(Self::RestSleeping),
            0b001 => Some(Self::DriverAvailableShortBreak),
            0b010 => Some(Self::Work),
            0b011 => Some(Self::Drive),
            // 100,101 = reserved; 110 = error; 111 = N/A
            _ => None,
        }
    }

    #[must_use]
    pub fn to_value(v: Option<Self>) -> u8 {
        match v {
            Some(Self::RestSleeping) => 0b000,
            Some(Self::DriverAvailableShortBreak) => 0b001,
            Some(Self::Work) => 0b010,
            Some(Self::Drive) => 0b011,
            None => 0b111, // Not available
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum DriverTimeRelatedStates {
    NormalNoLimits,
    Limit1_15minBefore4_5h,
    Limit2_4_5hReached,
    Limit3_15minBefore9h,
    Limit4_9hReached,
    Limit5_15minBefore16h,
    Limit6_16hReached,
    Other,
}

impl DriverTimeRelatedStates {
    #[must_use]
    pub fn from_value(value: u8) -> Option<Self> {
        match value & 0b1111 {
            0b0000 => Some(Self::NormalNoLimits),
            0b0001 => Some(Self::Limit1_15minBefore4_5h),
            0b0010 => Some(Self::Limit2_4_5hReached),
            0b0011 => Some(Self::Limit3_15minBefore9h),
            0b0100 => Some(Self::Limit4_9hReached),
            0b0101 => Some(Self::Limit5_15minBefore16h),
            0b0110 => Some(Self::Limit6_16hReached),
            0b1101 => Some(Self::Other),
            // 0111..1100 reserved; 1110 Error; 1111 N/A
            _ => None,
        }
    }

    #[must_use]
    pub fn to_value(v: Option<Self>) -> u8 {
        match v {
            Some(Self::NormalNoLimits) => 0b0000,
            Some(Self::Limit1_15minBefore4_5h) => 0b0001,
            Some(Self::Limit2_4_5hReached) => 0b0010,
            Some(Self::Limit3_15minBefore9h) => 0b0011,
            Some(Self::Limit4_9hReached) => 0b0100,
            Some(Self::Limit5_15minBefore16h) => 0b0101,
            Some(Self::Limit6_16hReached) => 0b0110,
            Some(Self::Other) => 0b1101,
            None => 0b1111, // Not available
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct TachographMessage {
    pub driver1_working_state: Option<DriverWorkingState>, // SPN 1612 (3 bits) at 1.1
    pub driver2_working_state: Option<DriverWorkingState>, // SPN 1613 (3 bits) at 1.4
    pub vehicle_motion: Option<bool>,                      // SPN 1611 (2 bits) at 1.7
    pub driver1_time_states: Option<DriverTimeRelatedStates>, // SPN 1617 (4 bits) at 2.1
    pub driver1_card_present: Option<bool>,                // SPN 1615 (2 bits) at 2.5
    pub vehicle_overspeed: Option<bool>,                   // SPN 1614 (2 bits) at 2.7
    pub driver2_time_states: Option<DriverTimeRelatedStates>, // SPN 1618 (4 bits) at 3.1
    pub driver2_card_present: Option<bool>,                // SPN 1616 (2 bits) at 3.5
    pub system_event: Option<bool>,                        // SPN 1622 (2 bits) at 4.1
    pub handling_information: Option<bool>,                // SPN 1621 (2 bits) at 4.3
    pub tachograph_performance: Option<bool>,              // SPN 1620 (2 bits) at 4.5
    pub direction_indicator: Option<bool>,                 // SPN 1619 (2 bits) at 4.7
    pub tachograph_output_shaft_speed: Option<u16>,        // SPN 1623 bytes 5-6 SAEvr01
    pub tachograph_vehicle_speed: Option<u16>,             // SPN 1624 bytes 7-8 SAEvl02
}

impl TachographMessage {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        if pdu.len() < 8 {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        }
        Ok(Self::from_pdu(pdu))
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 8 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        assert!(
            pdu.len() >= 8,
            "TachographMessage::from_pdu requires at least 8 bytes, got {}",
            pdu.len()
        );
        let b1 = pdu[0];
        let b2 = pdu[1];
        let b3 = pdu[2];
        let b4 = pdu[3];
        Self {
            driver1_working_state: DriverWorkingState::from_value(b1 & 0b0000_0111),
            driver2_working_state: DriverWorkingState::from_value((b1 >> 3) & 0b0000_0111),
            vehicle_motion: slots::bool_from_value((b1 >> 6) & 0b0000_0011),
            driver1_time_states: DriverTimeRelatedStates::from_value(b2 & 0b0000_1111),
            driver1_card_present: slots::bool_from_value((b2 >> 4) & 0b0000_0011),
            vehicle_overspeed: slots::bool_from_value((b2 >> 6) & 0b0000_0011),
            driver2_time_states: DriverTimeRelatedStates::from_value(b3 & 0b0000_1111),
            driver2_card_present: slots::bool_from_value((b3 >> 4) & 0b0000_0011),
            system_event: slots::bool_from_value(b4 & 0b0000_0011),
            handling_information: slots::bool_from_value((b4 >> 2) & 0b0000_0011),
            tachograph_performance: slots::bool_from_value((b4 >> 4) & 0b0000_0011),
            direction_indicator: slots::bool_from_value((b4 >> 6) & 0b0000_0011),
            tachograph_output_shaft_speed: slots::rotational_velocity::dec([pdu[4], pdu[5]]),
            tachograph_vehicle_speed: slots::velocity_linear2::dec([pdu[6], pdu[7]]),
        }
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        let mut b1 = 0u8;
        b1 |= DriverWorkingState::to_value(self.driver1_working_state) & 0b0000_0111; // 1.1
        b1 |= (DriverWorkingState::to_value(self.driver2_working_state) & 0b0000_0111) << 3; // 1.4
        b1 |= (slots::bool_to_value(self.vehicle_motion) & 0b0000_0011) << 6; // 1.7

        let mut b2 = 0u8;
        b2 |= DriverTimeRelatedStates::to_value(self.driver1_time_states) & 0b0000_1111; // 2.1
        b2 |= (slots::bool_to_value(self.driver1_card_present) & 0b0000_0011) << 4; // 2.5
        b2 |= (slots::bool_to_value(self.vehicle_overspeed) & 0b0000_0011) << 6; // 2.7

        let mut b3 = 0u8;
        b3 |= DriverTimeRelatedStates::to_value(self.driver2_time_states) & 0b0000_1111; // 3.1
        b3 |= (slots::bool_to_value(self.driver2_card_present) & 0b0000_0011) << 4; // 3.5
        // bits 6-7 reserved: set to 'Not available' (11)
        b3 |= 0b11 << 6;

        let mut b4 = 0u8;
        b4 |= slots::bool_to_value(self.system_event) & 0b0000_0011; // 4.1
        b4 |= (slots::bool_to_value(self.handling_information) & 0b0000_0011) << 2; // 4.3
        b4 |= (slots::bool_to_value(self.tachograph_performance) & 0b0000_0011) << 4; // 4.5
        b4 |= (slots::bool_to_value(self.direction_indicator) & 0b0000_0011) << 6; // 4.7

        [
            b1,
            b2,
            b3,
            b4,
            slots::rotational_velocity::enc(self.tachograph_output_shaft_speed)[0],
            slots::rotational_velocity::enc(self.tachograph_output_shaft_speed)[1],
            slots::velocity_linear2::enc(self.tachograph_vehicle_speed)[0],
            slots::velocity_linear2::enc(self.tachograph_vehicle_speed)[1],
        ]
    }
}

impl core::fmt::Display for TachographMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "D1: {:?}, D2: {:?}, motion: {:?}, overspeed: {:?}, out_shaft_rpm: {:?}, veh_speed: {:?}",
            self.driver1_working_state,
            self.driver2_working_state,
            self.vehicle_motion,
            self.vehicle_overspeed,
            self.tachograph_output_shaft_speed,
            self.tachograph_vehicle_speed
        )
    }
}

impl core::fmt::Display for ECUHistoryMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Total ECU distance: {} km; Total ECU run time: {} h",
            self.total_ecu_distance.unwrap_or(0),
            self.total_ecu_run_time.unwrap_or(0)
        )
    }
}

//
// Cab Illumination Message
//

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct CabIlluminationMessage {
    /// Commanded backlight brightness level for all cab displays.
    pub illumination_brightness_percent: Option<u8>,
}

impl CabIlluminationMessage {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 1 byte.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        if pdu.is_empty() {
            return Err(DecodeError::InvalidLength {
                expected: 1,
                actual: pdu.len(),
            });
        }
        Ok(Self::from_pdu(pdu))
    }

    /// # Panics
    /// Panics if `pdu` is empty.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        assert!(
            !pdu.is_empty(),
            "CabIlluminationMessage::from_pdu requires at least 1 byte, got 0"
        );
        Self {
            illumination_brightness_percent: slots::position_level::dec(pdu[0]),
        }
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        [
            slots::position_level::enc(self.illumination_brightness_percent),
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
        ]
    }
}

impl core::fmt::Display for CabIlluminationMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Illumination brightness percent: {}%",
            self.illumination_brightness_percent.unwrap_or(0)
        )
    }
}

//
// Fan Drive
//

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FanDriveState {
    FanOff,
    EngineSystemGeneral,
    ExcessiveEngineAirTemperature,
    ExcessiveEngineOilTemperature,
    ExcessiveEngineCoolantTemperature,
    ExcessiveTransmissionOilTemperature,
    ExcessiveHydraulicOilTemperature,
    DefaultOperation,
    NotDefined,
    ManualControl,
    TransmissionRetarder,
    ACSystem,
    Timer,
    EngineBrake,
    Other,
}

impl FanDriveState {
    #[must_use]
    pub fn from_value(value: u8) -> Option<Self> {
        match value & 0b1111 {
            0b0000 => Some(Self::FanOff),
            0b0001 => Some(Self::EngineSystemGeneral),
            0b0010 => Some(Self::ExcessiveEngineAirTemperature),
            0b0011 => Some(Self::ExcessiveEngineOilTemperature),
            0b0100 => Some(Self::ExcessiveEngineCoolantTemperature),
            0b0101 => Some(Self::ExcessiveTransmissionOilTemperature),
            0b0110 => Some(Self::ExcessiveHydraulicOilTemperature),
            0b0111 => Some(Self::DefaultOperation),
            0b1000 => Some(Self::NotDefined),
            0b1001 => Some(Self::ManualControl),
            0b1010 => Some(Self::TransmissionRetarder),
            0b1011 => Some(Self::ACSystem),
            0b1100 => Some(Self::Timer),
            0b1101 => Some(Self::EngineBrake),
            0b1110 => Some(Self::Other),
            _ => None,
        }
    }

    #[must_use]
    pub fn to_value(mode: Option<Self>) -> u8 {
        match mode {
            Some(Self::FanOff) => 0b0000,
            Some(Self::EngineSystemGeneral) => 0b0001,
            Some(Self::ExcessiveEngineAirTemperature) => 0b0010,
            Some(Self::ExcessiveEngineOilTemperature) => 0b0011,
            Some(Self::ExcessiveEngineCoolantTemperature) => 0b0100,
            Some(Self::ExcessiveTransmissionOilTemperature) => 0b0101,
            Some(Self::ExcessiveHydraulicOilTemperature) => 0b0110,
            Some(Self::DefaultOperation) => 0b0111,
            Some(Self::NotDefined) => 0b1000,
            Some(Self::ManualControl) => 0b1001,
            Some(Self::TransmissionRetarder) => 0b1010,
            Some(Self::ACSystem) => 0b1011,
            Some(Self::Timer) => 0b1100,
            Some(Self::EngineBrake) => 0b1101,
            Some(Self::Other) => 0b1110,
            None => 0b1111,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct FanDriveMessage {
    /// Estimated fan speed as a ratio of the fan drive (current speed) to the fully
    /// engaged fan drive (maximum fan speed). A two state fan (off/on) will use 0% and 100% respectively.
    pub estimated_percent_fan_speed: Option<u8>,
    /// This parameter is used to indicate the current state or mode of operation by the fan drive.
    pub fan_drive_state: Option<FanDriveState>,
    /// The speed of the fan associated with engine coolant system.
    pub fan_speed: Option<u16>,
}

impl FanDriveMessage {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 4 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        if pdu.len() < 4 {
            return Err(DecodeError::InvalidLength {
                expected: 4,
                actual: pdu.len(),
            });
        }
        Ok(Self::from_pdu(pdu))
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 4 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        assert!(
            pdu.len() >= 4,
            "FanDriveMessage::from_pdu requires at least 4 bytes, got {}",
            pdu.len()
        );
        Self {
            estimated_percent_fan_speed: slots::position_level::dec(pdu[0]),
            fan_drive_state: FanDriveState::from_value(pdu[1]),
            fan_speed: slots::rotational_velocity::dec([pdu[2], pdu[3]]),
        }
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        [
            slots::position_level::enc(self.estimated_percent_fan_speed),
            FanDriveState::to_value(self.fan_drive_state) | 0xF0,
            slots::rotational_velocity::enc(self.fan_speed)[0],
            slots::rotational_velocity::enc(self.fan_speed)[1],
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
        ]
    }
}

impl core::fmt::Display for FanDriveMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Estimated percent fan speed: {}%; Fan drive state: {:?}; Fan speed: {} RPM",
            self.estimated_percent_fan_speed.unwrap_or(0),
            self.fan_drive_state,
            self.fan_speed.unwrap_or(0)
        )
    }
}

//
// Shutdown
//

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct ShutdownMessage {
    pub idle_shutdown_has_shutdown_engine: Option<bool>,
    pub idle_shutdown_driver_alert_mode: Option<bool>,
    pub idle_shutdown_timer_override: Option<bool>,
    pub idle_shutdown_timer_state: Option<bool>,
    pub idle_shutdown_timer_function: Option<bool>,
    pub ac_high_pressure_fan_switch: Option<bool>,
    pub refrigerant_low_pressure_switch: Option<bool>,
    pub refrigerant_high_pressure_switch: Option<bool>,
    pub wait_to_start_lamp: Option<bool>,
    pub engine_protection_system_has_shutdown_engine: Option<bool>,
    pub engine_protection_system_approaching_shutdown: Option<bool>,
    pub engine_protection_system_timer_override: Option<bool>,
    pub engine_protection_system_timer_state: Option<bool>,
    pub engine_protection_system_configuration: Option<bool>,
}

impl ShutdownMessage {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 6 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        if pdu.len() < 6 {
            return Err(DecodeError::InvalidLength {
                expected: 6,
                actual: pdu.len(),
            });
        }
        Ok(Self::from_pdu(pdu))
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 6 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        assert!(
            pdu.len() >= 6,
            "ShutdownMessage::from_pdu requires at least 6 bytes, got {}",
            pdu.len()
        );
        Self {
            idle_shutdown_has_shutdown_engine: slots::bool_from_value(pdu[0]),
            idle_shutdown_driver_alert_mode: slots::bool_from_value(pdu[0] >> 2),
            idle_shutdown_timer_override: slots::bool_from_value(pdu[0] >> 4),
            idle_shutdown_timer_state: slots::bool_from_value(pdu[0] >> 6),
            idle_shutdown_timer_function: slots::bool_from_value(pdu[1] >> 6),
            ac_high_pressure_fan_switch: slots::bool_from_value(pdu[2]),
            refrigerant_low_pressure_switch: slots::bool_from_value(pdu[2] >> 2),
            refrigerant_high_pressure_switch: slots::bool_from_value(pdu[2] >> 4),
            wait_to_start_lamp: slots::bool_from_value(pdu[3]),
            engine_protection_system_has_shutdown_engine: slots::bool_from_value(pdu[4]),
            engine_protection_system_approaching_shutdown: slots::bool_from_value(pdu[4] >> 2),
            engine_protection_system_timer_override: slots::bool_from_value(pdu[4] >> 4),
            engine_protection_system_timer_state: slots::bool_from_value(pdu[4] >> 6),
            engine_protection_system_configuration: slots::bool_from_value(pdu[5] >> 6),
        }
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        [
            slots::bool_to_value(self.idle_shutdown_has_shutdown_engine)
                | slots::bool_to_value(self.idle_shutdown_driver_alert_mode) << 2
                | slots::bool_to_value(self.idle_shutdown_timer_override) << 4
                | slots::bool_to_value(self.idle_shutdown_timer_state) << 6,
            (slots::bool_to_value(self.idle_shutdown_timer_function) << 6) | 0x3F,
            slots::bool_to_value(self.ac_high_pressure_fan_switch)
                | slots::bool_to_value(self.refrigerant_low_pressure_switch) << 2
                | slots::bool_to_value(self.refrigerant_high_pressure_switch) << 4
                | 0xC0,
            slots::bool_to_value(self.wait_to_start_lamp) | 0xFC,
            slots::bool_to_value(self.engine_protection_system_has_shutdown_engine)
                | slots::bool_to_value(self.engine_protection_system_approaching_shutdown) << 2
                | slots::bool_to_value(self.engine_protection_system_timer_override) << 4
                | slots::bool_to_value(self.engine_protection_system_timer_state) << 6,
            (slots::bool_to_value(self.engine_protection_system_configuration) << 6) | 0x3F,
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
        ]
    }
}

impl core::fmt::Display for ShutdownMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Idle shutdown has shutdown engine: {:?}; Idle shutdown driver alert mode: {:?}; Idle shutdown timer override: {:?}; Idle shutdown timer state: {:?}; Idle shutdown timer function: {:?}; AC high pressure fan switch: {:?}; Refrigerant low pressure switch: {:?}; Refrigerant high pressure switch: {:?}; Wait to start lamp: {:?}; Engine protection system has shutdown engine: {:?}; Engine protection system approaching shutdown: {:?}; Engine protection system timer override: {:?}; Engine protection system timer state: {:?}; Engine protection system configuration: {:?}",
            self.idle_shutdown_has_shutdown_engine,
            self.idle_shutdown_driver_alert_mode,
            self.idle_shutdown_timer_override,
            self.idle_shutdown_timer_state,
            self.idle_shutdown_timer_function,
            self.ac_high_pressure_fan_switch,
            self.refrigerant_low_pressure_switch,
            self.refrigerant_high_pressure_switch,
            self.wait_to_start_lamp,
            self.engine_protection_system_has_shutdown_engine,
            self.engine_protection_system_approaching_shutdown,
            self.engine_protection_system_timer_override,
            self.engine_protection_system_timer_state,
            self.engine_protection_system_configuration
        )
    }
}

//
// Power Takeoff Information
//

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct PowerTakeoffInformationMessage {
    /// Temperature of lubricant in device used to transmit engine power to auxiliary equipment.
    pub power_takeoff_oil_temperature: Option<i16>,
    /// Rotational velocity of device used to transmit engine power to auxiliary equipment.
    pub power_takeoff_speed: Option<u16>,
    /// Rotational velocity selected by operator for device used to transmit engine power to
    /// auxiliary equipment.
    pub power_takeoff_set_speed: Option<u16>,
    /// Switch signal which indicates that the PTO toggle switch is in the enabled (ON) position and
    /// therefore it is possible to manage the PTO control function.
    pub pto_enable_switch: Option<bool>,
    /// Switch signal which indicates that the remote
    /// PTO toggle switch is in the enabled (ON) position. If the toggle switch is enabled and other conditions are satisfied then the remote
    /// PTO control feature is activated and the PTO will control at the preprogrammed speed.
    pub remote_pto_preprogrammed_speed_control_switch: Option<bool>,
    /// Switch signal which indicates that the remote PTO toggle
    /// switch is in the enabled (ON) position. If the toggle switch is enabled and other conditions are satisfied then the remote PTO control
    /// feature is activated and the PTO will control at a variable speed.
    pub remote_pto_variable_speed_control_switch: Option<bool>,
    /// Switch signal of the PTO control activator which indicates that the activator is in the position "set".
    pub pto_set_switch: Option<bool>,
    /// Switch signal of the PTO control activator which indicates that the activator is in the position "coast/decelerate".
    pub pto_coast_decelerate_switch: Option<bool>,
    /// Switch signal of the PTO control activator which indicates that the activator is in the position "resume".
    pub pto_resume_switch: Option<bool>,
    /// Switch signal of the PTO control activator which indicates that the activator is in the position "accelerate".
    pub pto_accelerate_switch: Option<bool>,
}

impl PowerTakeoffInformationMessage {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 7 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        if pdu.len() < 7 {
            return Err(DecodeError::InvalidLength {
                expected: 7,
                actual: pdu.len(),
            });
        }
        Ok(Self::from_pdu(pdu))
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 7 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        assert!(
            pdu.len() >= 7,
            "PowerTakeoffInformationMessage::from_pdu requires at least 7 bytes, got {}",
            pdu.len()
        );
        Self {
            power_takeoff_oil_temperature: slots::temperature2::dec(pdu[0]),
            power_takeoff_speed: slots::rotational_velocity::dec([pdu[1], pdu[2]]),
            power_takeoff_set_speed: slots::rotational_velocity::dec([pdu[3], pdu[4]]),
            pto_enable_switch: slots::bool_from_value(pdu[5]),
            remote_pto_preprogrammed_speed_control_switch: slots::bool_from_value(pdu[5] >> 2),
            remote_pto_variable_speed_control_switch: slots::bool_from_value(pdu[5] >> 4),
            pto_set_switch: slots::bool_from_value(pdu[6]),
            pto_coast_decelerate_switch: slots::bool_from_value(pdu[6] >> 2),
            pto_resume_switch: slots::bool_from_value(pdu[6] >> 4),
            pto_accelerate_switch: slots::bool_from_value(pdu[6] >> 6),
        }
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        [
            slots::temperature2::enc(self.power_takeoff_oil_temperature),
            slots::rotational_velocity::enc(self.power_takeoff_speed)[0],
            slots::rotational_velocity::enc(self.power_takeoff_speed)[1],
            slots::rotational_velocity::enc(self.power_takeoff_set_speed)[0],
            slots::rotational_velocity::enc(self.power_takeoff_set_speed)[1],
            slots::bool_to_value(self.pto_enable_switch)
                | slots::bool_to_value(self.remote_pto_preprogrammed_speed_control_switch) << 2
                | slots::bool_to_value(self.remote_pto_variable_speed_control_switch) << 4
                | 0xC0,
            slots::bool_to_value(self.pto_set_switch)
                | slots::bool_to_value(self.pto_coast_decelerate_switch) << 2
                | slots::bool_to_value(self.pto_resume_switch) << 4
                | slots::bool_to_value(self.pto_accelerate_switch) << 6,
            PDU_NOT_AVAILABLE,
        ]
    }
}

impl core::fmt::Display for PowerTakeoffInformationMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Power takeoff oil temperature: {}°C; Power takeoff speed: {} RPM; Power takeoff set speed: {} RPM; PTO enable switch: {:?}; Remote PTO preprogrammed speed control switch: {:?}; Remote PTO variable speed control switch: {:?}; PTO set switch: {:?}; PTO coast/decelerate switch: {:?}; PTO resume switch: {:?}; PTO accelerate switch: {:?}",
            self.power_takeoff_oil_temperature.unwrap_or(0),
            self.power_takeoff_speed.unwrap_or(0),
            self.power_takeoff_set_speed.unwrap_or(0),
            self.pto_enable_switch,
            self.remote_pto_preprogrammed_speed_control_switch,
            self.remote_pto_variable_speed_control_switch,
            self.pto_set_switch,
            self.pto_coast_decelerate_switch,
            self.pto_resume_switch,
            self.pto_accelerate_switch
        )
    }
}

//
// Engine Temperature 1
//

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct EngineTemperature1Message {
    /// Temperature of liquid found in engine cooling system.
    pub engine_coolant_temperature: Option<i16>,
    /// Temperature of fuel entering injectors.
    pub fuel_temperature: Option<i16>,
    /// Temperature of the engine lubricant.
    pub engine_oil_temperature: Option<i16>,
    /// Temperature of the turbocharger lubricant.
    pub turbo_oil_temperature: Option<i16>,
    /// Temperature of liquid found in the intercooler located after the turbocharger.
    pub engine_intercooler_temperature: Option<i16>,
    /// The current position of the thermostat used to regulate the
    /// temperature of the engine intercooler. A value of 0% represents the thermostat being completely closed and 100% represents the
    /// thermostat being completely open.
    pub engine_intercooler_thermostat_opening: Option<u8>,
}

impl EngineTemperature1Message {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        if pdu.len() < 8 {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        }
        Ok(Self::from_pdu(pdu))
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 8 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        assert!(
            pdu.len() >= 8,
            "EngineTemperature1Message::from_pdu requires at least 8 bytes, got {}",
            pdu.len()
        );
        Self {
            engine_coolant_temperature: slots::temperature2::dec(pdu[0]),
            fuel_temperature: slots::temperature2::dec(pdu[1]),
            engine_oil_temperature: slots::temperature::dec([pdu[2], pdu[3]]),
            turbo_oil_temperature: slots::temperature::dec([pdu[4], pdu[5]]),
            engine_intercooler_temperature: slots::temperature2::dec(pdu[6]),
            engine_intercooler_thermostat_opening: slots::position_level::dec(pdu[7]),
        }
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        [
            slots::temperature2::enc(self.engine_coolant_temperature),
            slots::temperature2::enc(self.fuel_temperature),
            slots::temperature::enc(self.engine_oil_temperature)[0],
            slots::temperature::enc(self.engine_oil_temperature)[1],
            slots::temperature::enc(self.turbo_oil_temperature)[0],
            slots::temperature::enc(self.turbo_oil_temperature)[1],
            slots::temperature2::enc(self.engine_intercooler_temperature),
            slots::position_level::enc(self.engine_intercooler_thermostat_opening),
        ]
    }
}

impl core::fmt::Display for EngineTemperature1Message {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Engine coolant temperature: {}°C; Fuel temperature: {}°C; Engine oil temperature: {}°C; Turbo oil temperature: {}°C; Engine intercooler temperature: {}°C; Engine intercooler thermostat opening: {}%",
            self.engine_coolant_temperature.unwrap_or(0),
            self.fuel_temperature.unwrap_or(0),
            self.engine_oil_temperature.unwrap_or(0),
            self.turbo_oil_temperature.unwrap_or(0),
            self.engine_intercooler_temperature.unwrap_or(0),
            self.engine_intercooler_thermostat_opening.unwrap_or(0)
        )
    }
}

//
// Inlet/Exhaust Conditions 1
//

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct InletExhaustConditions1Message {
    /// Exhaust back pressure as a result of particle accumulation on filter media placed in the exhaust stream.
    pub particulate_trap_inlet_pressure: Option<u8>,
    /// Gage pressure of air measured downstream on the compressor discharge side of the turbocharger.
    /// See also SPNs 1127-1130 for alternate range and resolution. If there is one boost pressure to report and this range and resolution is
    /// adequate, this parameter should be used.
    pub boost_pressure: Option<u16>,
    /// Temperature of pre-combustion air found in intake manifold of engine air supply system.
    pub intake_manifold_temperature: Option<i16>,
    /// Absolute air pressure at inlet to intake manifold or air box.
    pub air_inlet_pressure: Option<u16>,
    /// Change in engine air system pressure, measured across the filter, due to the
    /// filter and any accumulation of solid foreign matter on or in the filter. This is the measurement of the first filter in a multiple air filter
    /// system. In a single air filter application, this is the only SPN used. Filter numbering follows the guidelines noted in section, Naming
    /// Convention For Engine Parameters.
    pub air_filter_differential_pressure: Option<u8>,
    /// Temperature of combustion byproducts leaving the engine. See SPNs 2433 and
    /// 2434 for engines with more than one exhause gas temperature measurement.
    pub exhaust_gas_temperature: Option<i16>,
    /// Change in coolant pressure, measured across the filter, due to the filter
    /// and any accumulation of solid or semisolid matter on or in the filter.
    pub coolant_filter_differential_pressure: Option<u8>,
}

impl InletExhaustConditions1Message {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        if pdu.len() < 8 {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        }
        Ok(Self::from_pdu(pdu))
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 8 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        assert!(
            pdu.len() >= 8,
            "InletExhaustConditions1Message::from_pdu requires at least 8 bytes, got {}",
            pdu.len()
        );
        Self {
            particulate_trap_inlet_pressure: slots::pressure6::dec(pdu[0]),
            boost_pressure: slots::pressure3::dec(pdu[1]),
            intake_manifold_temperature: slots::temperature2::dec(pdu[2]),
            air_inlet_pressure: slots::pressure3::dec(pdu[3]),
            air_filter_differential_pressure: slots::pressure2::dec(pdu[4]),
            exhaust_gas_temperature: slots::temperature::dec([pdu[5], pdu[6]]),
            coolant_filter_differential_pressure: slots::pressure6::dec(pdu[7]),
        }
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        [
            slots::pressure6::enc(self.particulate_trap_inlet_pressure),
            slots::pressure3::enc(self.boost_pressure),
            slots::temperature2::enc(self.intake_manifold_temperature),
            slots::pressure3::enc(self.air_inlet_pressure),
            slots::pressure2::enc(self.air_filter_differential_pressure),
            slots::temperature::enc(self.exhaust_gas_temperature)[0],
            slots::temperature::enc(self.exhaust_gas_temperature)[1],
            slots::pressure6::enc(self.coolant_filter_differential_pressure),
        ]
    }
}

impl core::fmt::Display for InletExhaustConditions1Message {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Particulate trap inlet pressure: {} kPa; Boost pressure: {} kPa; Intake manifold temperature: {}°C; Air inlet pressure: {} kPa; Air filter differential pressure: {} kPa; Exhaust gas temperature: {}°C; Coolant filter differential pressure: {} kPa",
            self.particulate_trap_inlet_pressure.unwrap_or(0),
            self.boost_pressure.unwrap_or(0),
            self.intake_manifold_temperature.unwrap_or(0),
            self.air_inlet_pressure.unwrap_or(0),
            self.air_filter_differential_pressure.unwrap_or(0),
            self.exhaust_gas_temperature.unwrap_or(0),
            self.coolant_filter_differential_pressure.unwrap_or(0)
        )
    }
}

//
// Electronic Brake Controller 1
//

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct ElectronicBrakeController1Message {
    /// State signal which indicates that ASR engine control has been commanded to be
    /// active. Active means that ASR actually tries to control the engine. This state signal is independent of other control commands to the
    /// engine (e.g., from the transmission) which may have higher priority.
    pub asr_engine_control_active: Option<bool>,
    /// State signal which indicates that ASR brake control is active. Active means that
    /// ASR actually controls wheel brake pressure at one or more wheels of the driven axle(s).
    pub asr_brake_control_active: Option<bool>,
    /// State signal which indicates that the ABS is active. The signal is set active
    /// when wheel brake pressure actually starts to be modulated by ABS and is reset to passive when all wheels are in a stable condition for a
    /// certain time. The signal can also be set active when driven wheels are in high slip (e.g., caused by retarder). Whenever the ABS system
    /// is not fully operational (due to a defect or during off-road ABS operation) , this signal is only valid for that part of the system that is still
    /// working. When ABS is switched off completely, the flag is set to passive regardless of the current wheel slip conditions.
    pub abs_active: Option<bool>,
    /// Switch signal which indicates that the brake pedal is being pressed. The EBS brake switch is
    /// independent of the brake light switch and has no provisions for external connections.
    pub ebs_brake_switch: Option<bool>,
    /// Ratio of brake pedal position to maximum pedal position. Used for electric brake
    /// applications. 0% means no braking. Also when there are two brake pedals on the machine (Left Brake Pedal Position SPN-tba and
    /// Right Brake Pedal Position SPN-tba) the maximum of the two should be transmitted for Brake Pedal Position.
    pub brake_pedal_position: Option<u8>,
    /// Switch signal which indicates the position of the ABS off-road switch.
    pub abs_off_road_switch: Option<bool>,
    /// Switch signal which indicates the position of the ASR off-road switch.
    pub asr_off_road_switch: Option<bool>,
    /// Switch signal which indicates the position of the ASR 'hill holder' switch.
    pub asr_hill_holder_switch: Option<bool>,
    /// Switch signal which indicates the position of the traction control
    /// override switch. The traction control override signal disables the automatic traction control function allowing the wheels to spin.
    pub traction_control_override_switch: Option<bool>,
    /// Switch signal used to disable the accelerator and remote accelerator inputs,
    /// causing the engine to return to idle.
    pub accelerator_interlock_switch: Option<bool>,
    /// Switch signal used to activate the torque limiting feature of the engine. The specific nature
    /// of torque limiting should be verified with the manufacturer.
    pub engine_derate_switch: Option<bool>,
    /// Switch signal which requests that all engine fueling stop.
    pub auxiliary_engine_shutdown_switch: Option<bool>,
    /// Switch signal which indicates that the remote accelerator has been
    /// enabled and controls the engine.
    pub remote_accelerator_enable_switch: Option<bool>,
    /// The position of the operator controlled selector, expressed as a percentage and
    /// determined by the ratio of the current position of the selector to its maximum possible position. Zero percent means no braking torque is
    /// requested by the operator from the engine while 100% means maximum braking.
    pub engine_retarder_selection: Option<u8>,
    /// Signal which indicates whether an ABS system is fully operational or whether its
    /// functionality is reduced by a defect or by an intended action (e.g., by activation of an ABS-off-road switch or during special diagnostic
    /// procedures). There are cases where the signal is necessary to fulfill legal regulations for special applications (e.g., switching off
    /// integrated retarders).
    pub abs_fully_operational: Option<bool>,
    /// Status signal which indicates fuel leakage in the fuel rail of the engine. The location can be either
    /// before or after the fuel pump.
    pub ebs_red_warning_signal: Option<bool>,
    /// This parameter commands the ABS/EBS amber/yellow optical warning signal.
    pub abs_ebs_amber_warning_signal: Option<bool>,
    /// This parameter commands the ATC/ASR driver information signal, for example a dash lamp.
    pub atc_asr_information_signal: Option<bool>,
    /// The source address of the SAE J1939 device currently controlling the brake system. Its value may be the source address of the ECU
    /// transmitting the message (which means that no external SAE J1939 message is providing the active command) or the source address of
    /// the SAE J1939 ECU that is currently providing the active command in a TSC1 (see PGN 0) or similar message. Note that if this parameter
    /// value is the same as the source address of the device transmitting it, the control may be due to a message on a non-SAE J1939 data link
    /// such as SAE J1922 or a proprietary link.
    pub source_address: Option<u8>,
    /// State signal which indicates that ABS in the trailer is actively controlling the brakes. A
    /// message is sent to the tractor from the trailer (i.e. by PLC). The receiving device in the tractor transfers this information to the J1939
    /// network. At the beginning of power on the message is sent by the trailer to indicate if this status information is supported. Timeout of
    /// the trailer ABS active can be done by monitoring of the Trailer warning light information.
    pub trailer_abs_status: Option<bool>,
    /// This parameter commands the tractor-mounted trailer ABS optical warning signal.
    pub tractor_mounted_trailer_abs_warning_signal: Option<bool>,
}

impl ElectronicBrakeController1Message {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        if pdu.len() < 8 {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        }
        Ok(Self::from_pdu(pdu))
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 8 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        assert!(
            pdu.len() >= 8,
            "ElectronicBrakeController1Message::from_pdu requires at least 8 bytes, got {}",
            pdu.len()
        );
        Self {
            asr_engine_control_active: slots::bool_from_value(pdu[0]),
            asr_brake_control_active: slots::bool_from_value(pdu[0] >> 2),
            abs_active: slots::bool_from_value(pdu[0] >> 4),
            ebs_brake_switch: slots::bool_from_value(pdu[0] >> 6),
            brake_pedal_position: slots::position_level::dec(pdu[1]),
            abs_off_road_switch: slots::bool_from_value(pdu[2]),
            asr_off_road_switch: slots::bool_from_value(pdu[2] >> 2),
            asr_hill_holder_switch: slots::bool_from_value(pdu[2] >> 4),
            traction_control_override_switch: slots::bool_from_value(pdu[2] >> 6),
            accelerator_interlock_switch: slots::bool_from_value(pdu[3]),
            engine_derate_switch: slots::bool_from_value(pdu[3] >> 2),
            auxiliary_engine_shutdown_switch: slots::bool_from_value(pdu[3] >> 4),
            remote_accelerator_enable_switch: slots::bool_from_value(pdu[3] >> 6),
            engine_retarder_selection: slots::position_level::dec(pdu[4]),
            abs_fully_operational: slots::bool_from_value(pdu[5]),
            ebs_red_warning_signal: slots::bool_from_value(pdu[5] >> 2),
            abs_ebs_amber_warning_signal: slots::bool_from_value(pdu[5] >> 4),
            atc_asr_information_signal: slots::bool_from_value(pdu[5] >> 6),
            source_address: slots::source_address::dec(pdu[6]),
            trailer_abs_status: slots::bool_from_value(pdu[7] >> 4),
            tractor_mounted_trailer_abs_warning_signal: slots::bool_from_value(pdu[7] >> 6),
        }
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        [
            slots::bool_to_value(self.asr_engine_control_active)
                | slots::bool_to_value(self.asr_brake_control_active) << 2
                | slots::bool_to_value(self.abs_active) << 4
                | slots::bool_to_value(self.ebs_brake_switch) << 6,
            slots::position_level::enc(self.brake_pedal_position),
            slots::bool_to_value(self.abs_off_road_switch)
                | slots::bool_to_value(self.asr_off_road_switch) << 2
                | slots::bool_to_value(self.asr_hill_holder_switch) << 4
                | slots::bool_to_value(self.traction_control_override_switch) << 6,
            slots::bool_to_value(self.accelerator_interlock_switch)
                | slots::bool_to_value(self.engine_derate_switch) << 2
                | slots::bool_to_value(self.auxiliary_engine_shutdown_switch) << 4
                | slots::bool_to_value(self.remote_accelerator_enable_switch) << 6,
            slots::position_level::enc(self.engine_retarder_selection),
            slots::bool_to_value(self.abs_fully_operational)
                | slots::bool_to_value(self.ebs_red_warning_signal) << 2
                | slots::bool_to_value(self.abs_ebs_amber_warning_signal) << 4
                | slots::bool_to_value(self.atc_asr_information_signal) << 6,
            slots::source_address::enc(self.source_address),
            slots::bool_to_value(self.trailer_abs_status) << 4
                | slots::bool_to_value(self.tractor_mounted_trailer_abs_warning_signal) << 6
                | 0x0F,
        ]
    }
}

impl core::fmt::Display for ElectronicBrakeController1Message {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "ASR engine control active: {:?}; ASR brake control active: {:?}; ABS active: {:?}; EBS brake switch: {:?}; Brake pedal position: {}%; ABS off-road switch: {:?}; ASR off-road switch: {:?}; ASR hill holder switch: {:?}; Traction control override switch: {:?}; Accelerator interlock switch: {:?}; Engine derate switch: {:?}; Auxiliary engine shutdown switch: {:?}; Remote accelerator enable switch: {:?}; Engine retarder selection: {}%; ABS fully operational: {:?}; EBS red warning signal: {:?}; ABS/EBS amber warning signal: {:?}; ATC/ASR information signal: {:?}; Source address: {:?}; Trailer ABS status: {:?}; Tractor-mounted trailer ABS warning signal: {:?}",
            self.asr_engine_control_active,
            self.asr_brake_control_active,
            self.abs_active,
            self.ebs_brake_switch,
            self.brake_pedal_position.unwrap_or(0),
            self.abs_off_road_switch,
            self.asr_off_road_switch,
            self.asr_hill_holder_switch,
            self.traction_control_override_switch,
            self.accelerator_interlock_switch,
            self.engine_derate_switch,
            self.auxiliary_engine_shutdown_switch,
            self.remote_accelerator_enable_switch,
            self.engine_retarder_selection.unwrap_or(0),
            self.abs_fully_operational,
            self.ebs_red_warning_signal,
            self.abs_ebs_amber_warning_signal,
            self.atc_asr_information_signal,
            self.source_address,
            self.trailer_abs_status,
            self.tractor_mounted_trailer_abs_warning_signal
        )
    }
}

//
// TANK Information 1
//

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct TankInformation1Message {
    /// A special catalyst uses chemical substance to reach legal requirement for NOX emissions.
    /// This parameter indicates the level within that catalyst tank. 0 % = Empty 100% = Full.
    pub catalyst_tank_level: Option<u8>,
}

impl TankInformation1Message {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 1 byte.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        if pdu.is_empty() {
            return Err(DecodeError::InvalidLength {
                expected: 1,
                actual: pdu.len(),
            });
        }
        Ok(Self::from_pdu(pdu))
    }

    /// # Panics
    /// Panics if `pdu` is empty.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        assert!(
            !pdu.is_empty(),
            "TankInformation1Message::from_pdu requires at least 1 byte, got 0"
        );
        Self {
            catalyst_tank_level: slots::position_level::dec(pdu[0]),
        }
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        [
            slots::position_level::enc(self.catalyst_tank_level),
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
        ]
    }

    /// Decode SPN 3031 (Aftertreatment 1 Diesel Exhaust Fluid Tank Temperature, byte 2 / `pdu[1]`,
    /// `1 °C/bit`, offset `-40 °C`, `-40..=210 °C`).
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 2 bytes.
    pub fn catalyst_tank_temperature_from_pdu(pdu: &[u8]) -> Result<Option<i16>, DecodeError> {
        let Some(&b1) = pdu.get(1) else {
            return Err(DecodeError::InvalidLength {
                expected: 2,
                actual: pdu.len(),
            });
        };
        Ok(slots::temperature2::dec(b1))
    }
}

impl core::fmt::Display for TankInformation1Message {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Catalyst tank level: {}%",
            self.catalyst_tank_level.unwrap_or(0)
        )
    }
}

//
// Vehicle Electrical Power
//

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct VehicleElectricalPowerMessage {
    /// Net flow of electrical current into/out of the battery or batteries.
    pub net_battery_current: Option<i8>,
    /// Measure of electrical current flow from the alternator. Alternator Current (High
    /// Range/Resolution) parameter SPN 1795 has a higher range and resolution of the same parameter.
    pub alternator_current: Option<u8>,
    /// Electrical potential measured at the alternator output.
    pub alternator_potential: Option<u16>,
    /// Measured electrical potential of the battery.
    pub electrical_potential: Option<u16>,
    /// Electrical potential measured at the input of the electronic control
    /// unit supplied through a switching device.
    pub battery_potential: Option<u16>,
}

impl VehicleElectricalPowerMessage {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        if pdu.len() < 8 {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        }
        Ok(Self::from_pdu(pdu))
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 8 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        assert!(
            pdu.len() >= 8,
            "VehicleElectricalPowerMessage::from_pdu requires at least 8 bytes, got {}",
            pdu.len()
        );
        Self {
            net_battery_current: slots::electrical_current::dec(pdu[0]),
            alternator_current: slots::electrical_current2::dec(pdu[1]),
            alternator_potential: slots::electrical_voltage::dec([pdu[2], pdu[3]]),
            electrical_potential: slots::electrical_voltage::dec([pdu[4], pdu[5]]),
            battery_potential: slots::electrical_voltage::dec([pdu[6], pdu[7]]),
        }
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        [
            slots::electrical_current::enc(self.net_battery_current),
            slots::electrical_current2::enc(self.alternator_current),
            slots::electrical_voltage::enc(self.alternator_potential)[0],
            slots::electrical_voltage::enc(self.alternator_potential)[1],
            slots::electrical_voltage::enc(self.electrical_potential)[0],
            slots::electrical_voltage::enc(self.electrical_potential)[1],
            slots::electrical_voltage::enc(self.battery_potential)[0],
            slots::electrical_voltage::enc(self.battery_potential)[1],
        ]
    }
}

impl core::fmt::Display for VehicleElectricalPowerMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Net battery current: {} A; Alternator current: {} A; Alternator potential: {} V; Electrical potential: {} V; Battery potential: {} V",
            self.net_battery_current.unwrap_or(0),
            self.alternator_current.unwrap_or(0),
            self.alternator_potential.unwrap_or(0),
            self.electrical_potential.unwrap_or(0),
            self.battery_potential.unwrap_or(0)
        )
    }
}

//
// Engine Fluid Level/Pressure 2
//

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct EngineFluidLevelPressure2Message {
    /// The gage pressure of the engine oil in the hydraulic accumulator that powers an
    /// intensifier used for fuel injection.
    pub injection_control_pressure: Option<u16>,
    /// The gage pressure of fuel in the primary, or first, metering rail as
    /// delivered from the supply pump to the injector metering inlet.
    pub injector_metering_rail1_pressure: Option<u16>,
    /// The gage pressure of fuel in the timing rail delivered from the supply pump
    /// to the injector timing inlet.
    pub injector_timing_rail1_pressure: Option<u16>,
    /// The gage pressure of fuel in the metering rail #2 as delivered from the
    /// supply pump to the injector metering inlet.
    pub injector_metering_rail2_pressure: Option<u16>,
}

impl EngineFluidLevelPressure2Message {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        if pdu.len() < 8 {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        }
        Ok(Self::from_pdu(pdu))
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 8 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        assert!(
            pdu.len() >= 8,
            "EngineFluidLevelPressure2Message::from_pdu requires at least 8 bytes, got {}",
            pdu.len()
        );
        Self {
            injection_control_pressure: slots::pressure5::dec([pdu[0], pdu[1]]),
            injector_metering_rail1_pressure: slots::pressure5::dec([pdu[2], pdu[3]]),
            injector_timing_rail1_pressure: slots::pressure5::dec([pdu[4], pdu[5]]),
            injector_metering_rail2_pressure: slots::pressure5::dec([pdu[6], pdu[7]]),
        }
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        [
            slots::pressure5::enc(self.injection_control_pressure)[0],
            slots::pressure5::enc(self.injection_control_pressure)[1],
            slots::pressure5::enc(self.injector_metering_rail1_pressure)[0],
            slots::pressure5::enc(self.injector_metering_rail1_pressure)[1],
            slots::pressure5::enc(self.injector_timing_rail1_pressure)[0],
            slots::pressure5::enc(self.injector_timing_rail1_pressure)[1],
            slots::pressure5::enc(self.injector_metering_rail2_pressure)[0],
            slots::pressure5::enc(self.injector_metering_rail2_pressure)[1],
        ]
    }
}

impl core::fmt::Display for EngineFluidLevelPressure2Message {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Injection control pressure: {} MPa; Injector metering rail 1 pressure: {} MPa; Injector timing rail 1 pressure: {} MPa; Injector metering rail 2 pressure: {} MPa",
            self.injection_control_pressure.unwrap_or(0),
            self.injector_metering_rail1_pressure.unwrap_or(0),
            self.injector_timing_rail1_pressure.unwrap_or(0),
            self.injector_metering_rail2_pressure.unwrap_or(0)
        )
    }
}

//
// Reset (PGN 56832)
//

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct ResetMessage {
    /// Command signal used to reset the PGNs and parameters as defined in Table `SPN988_A`.
    pub trip_group_1: Option<bool>,
    /// Command signal used to reset proprietary parameters associated with a trip but not
    /// defined within this document.
    pub trip_group_2_proprietary: Option<bool>,
    /// Identification of component needing service.
    pub service_component_identification: Option<u8>,
    /// Command signal used to reset the engine rebuild hours.
    pub engine_build_hours_reset: Option<bool>,
    /// Used to reset the straight ahead position for a steering sensor in the steering
    /// column or a steering controller's straight ahead position on any steerable axle.
    pub steering_straight_ahead_position_reset: Option<bool>,
    /// Command signal used to reset the ignition controller average, maximum, and minimum
    /// level tracking of the spark plug secondary voltages and to reset the learned misfire rate.
    pub engine_spark_plug_secondary_voltage_tracking_reset: Option<bool>,
    /// Used to reset the maintenance hour counter for an engine ignition control module.
    pub engine_ignition_control_maintenance_hours_reset: Option<bool>,
    /// Used to reset the bin lift count as reported in PGN 64594.
    pub bin_lift_count_reset: Option<bool>,
    /// Command signal used to initiate change in the tire configuration of the vehicle system.
    pub tire_configuration_information: Option<bool>,
    /// Command signal used to initiate change in the tire sensor identification information.
    pub tire_sensor_information: Option<bool>,
}

impl ResetMessage {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        if pdu.len() < 8 {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        }
        Ok(Self::from_pdu(pdu))
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 8 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        assert!(
            pdu.len() >= 8,
            "ResetMessage::from_pdu requires at least 8 bytes, got {}",
            pdu.len()
        );
        Self {
            trip_group_1: slots::bool_from_value(pdu[0]),
            trip_group_2_proprietary: slots::bool_from_value(pdu[0] >> 2),
            service_component_identification: slots::id::dec(pdu[1]),
            engine_build_hours_reset: slots::bool_from_value(pdu[2]),
            steering_straight_ahead_position_reset: slots::bool_from_value(pdu[2] >> 2),
            engine_spark_plug_secondary_voltage_tracking_reset: slots::bool_from_value(pdu[2] >> 4),
            engine_ignition_control_maintenance_hours_reset: slots::bool_from_value(pdu[2] >> 6),
            bin_lift_count_reset: slots::bool_from_value(pdu[3]),
            tire_configuration_information: slots::bool_from_value(pdu[3] >> 2),
            tire_sensor_information: slots::bool_from_value(pdu[3] >> 4),
        }
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        [
            slots::bool_to_value(self.trip_group_1)
                | (slots::bool_to_value(self.trip_group_2_proprietary) << 2)
                | 0xF0,
            slots::id::enc(self.service_component_identification),
            slots::bool_to_value(self.engine_build_hours_reset)
                | (slots::bool_to_value(self.steering_straight_ahead_position_reset) << 2)
                | (slots::bool_to_value(self.engine_spark_plug_secondary_voltage_tracking_reset)
                    << 4)
                | (slots::bool_to_value(self.engine_ignition_control_maintenance_hours_reset) << 6),
            slots::bool_to_value(self.bin_lift_count_reset)
                | (slots::bool_to_value(self.tire_configuration_information) << 2)
                | (slots::bool_to_value(self.tire_sensor_information) << 4)
                | 0xC0,
            0xFF,
            0xFF,
            0xFF,
            0xFF,
        ]
    }
}

impl core::fmt::Display for ResetMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Trip Group 1: {:?}; Trip Group 2 Proprietary: {:?}; Service Component ID: {:?}; Engine Build Hours Reset: {:?}; Steering Position Reset: {:?}; Spark Plug Reset: {:?}; Maintenance Hours Reset: {:?}; Bin Lift Count Reset: {:?}; Tire Config Info: {:?}; Tire Sensor Info: {:?}",
            self.trip_group_1,
            self.trip_group_2_proprietary,
            self.service_component_identification,
            self.engine_build_hours_reset,
            self.steering_straight_ahead_position_reset,
            self.engine_spark_plug_secondary_voltage_tracking_reset,
            self.engine_ignition_control_maintenance_hours_reset,
            self.bin_lift_count_reset,
            self.tire_configuration_information,
            self.tire_sensor_information
        )
    }
}

//
// Acknowledgment (PGN 59392)
//

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum AcknowledgmentType {
    /// Positive Acknowledgment
    Positive,
    /// Negative Acknowledgment
    Negative,
    /// Access Denied
    AccessDenied,
    /// Cannot respond (e.g. busy)
    Busy,
}

impl AcknowledgmentType {
    #[must_use]
    pub fn from_value(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Positive),
            1 => Some(Self::Negative),
            2 => Some(Self::AccessDenied),
            3 => Some(Self::Busy),
            _ => None,
        }
    }

    #[must_use]
    pub fn to_value(self) -> u8 {
        match self {
            Self::Positive => 0,
            Self::Negative => 1,
            Self::AccessDenied => 2,
            Self::Busy => 3,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct AcknowledgmentMessage {
    /// Control byte indicating the type of acknowledgment.
    pub control_byte: Option<AcknowledgmentType>,
    /// Group function value related to the acknowledgment.
    pub group_function_value: u8,
    /// Address of the node whose message is being acknowledged (SPN 331, `0xFF` if N/A).
    pub address_acknowledged: u8,
    /// Parameter Group Number being acknowledged.
    pub pgn: crate::pgn::PGN,
}

impl AcknowledgmentMessage {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        if pdu.len() < 8 {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        }
        Ok(Self::from_pdu(pdu))
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 8 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        assert!(
            pdu.len() >= 8,
            "AcknowledgmentMessage::from_pdu requires at least 8 bytes, got {}",
            pdu.len()
        );
        Self {
            control_byte: AcknowledgmentType::from_value(pdu[0]),
            group_function_value: pdu[1],
            address_acknowledged: pdu[4],
            pgn: crate::pgn::PGN::from_le_bytes([pdu[5], pdu[6], pdu[7]]),
        }
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        let pgn_bytes = self.pgn.to_le_bytes();
        [
            self.control_byte.map_or(0xFF, AcknowledgmentType::to_value),
            self.group_function_value,
            0xFF, // Reserved
            0xFF, // Reserved
            self.address_acknowledged,
            pgn_bytes[0],
            pgn_bytes[1],
            pgn_bytes[2],
        ]
    }
}

impl core::fmt::Display for AcknowledgmentMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Acknowledgment: {:?}; Group Function: {}; Address Acknowledged: 0x{:02X}; PGN: {:?}",
            self.control_byte, self.group_function_value, self.address_acknowledged, self.pgn
        )
    }
}

//
// Cruise Control/Vehicle Speed 1 (CCVS1, PGN 65265)
//

/// Cruise Control States (SPN 527, 3-bit field in CCVS byte 6 bits 5–7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum CruiseControlState {
    /// 000: Off / Disabled
    OffDisabled,
    /// 001: Hold
    Hold,
    /// 010: Accelerate
    Accelerate,
    /// 011: Decelerate
    Decelerate,
    /// 100: Resume
    Resume,
    /// 101: Set
    Set,
    /// 110: Accelerator Override
    AcceleratorOverride,
}

impl CruiseControlState {
    #[must_use]
    pub fn from_value(value: u8) -> Option<Self> {
        match value & 0b111 {
            0 => Some(Self::OffDisabled),
            1 => Some(Self::Hold),
            2 => Some(Self::Accelerate),
            3 => Some(Self::Decelerate),
            4 => Some(Self::Resume),
            5 => Some(Self::Set),
            6 => Some(Self::AcceleratorOverride),
            _ => None,
        }
    }

    #[must_use]
    pub fn to_value(self) -> u8 {
        match self {
            Self::OffDisabled => 0,
            Self::Hold => 1,
            Self::Accelerate => 2,
            Self::Decelerate => 3,
            Self::Resume => 4,
            Self::Set => 5,
            Self::AcceleratorOverride => 6,
        }
    }
}

/// Cruise Control/Vehicle Speed 1 (CCVS1, PGN 65265).
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct CruiseControlVehicleSpeedMessage {
    /// SPN 69: Two Speed Axle Switch.
    pub two_speed_axle_switch: Option<bool>,
    /// SPN 70: Parking Brake Switch.
    pub parking_brake_switch: Option<bool>,
    /// SPN 1633: Cruise Control Pause Switch.
    pub cruise_control_pause_switch: Option<bool>,
    /// SPN 3807: Park Brake Release Inhibit Request.
    pub park_brake_release_inhibit_request: Option<bool>,
    /// SPN 84: Wheel-Based Vehicle Speed (`km/h`).
    pub wheel_based_vehicle_speed: Option<u16>,
    /// SPN 595: Cruise Control Active.
    pub cruise_control_active: Option<bool>,
    /// SPN 596: Cruise Control Enable Switch.
    pub cruise_control_enable_switch: Option<bool>,
    /// SPN 597: Brake Switch.
    pub brake_switch: Option<bool>,
    /// SPN 598: Clutch Switch.
    pub clutch_switch: Option<bool>,
    /// SPN 599: Cruise Control Set Switch.
    pub cruise_control_set_switch: Option<bool>,
    /// SPN 600: Cruise Control Coast (Decelerate) Switch.
    pub cruise_control_coast_switch: Option<bool>,
    /// SPN 601: Cruise Control Resume Switch.
    pub cruise_control_resume_switch: Option<bool>,
    /// SPN 602: Cruise Control Accelerate Switch.
    pub cruise_control_accelerate_switch: Option<bool>,
    /// SPN 86: Cruise Control Set Speed (`km/h`).
    pub cruise_control_set_speed: Option<u8>,
    /// SPN 976: PTO Governor State (`0..=29`; `30` = error, `31` = not available).
    pub pto_governor_state: Option<u8>,
    /// SPN 527: Cruise Control States.
    pub cruise_control_state: Option<CruiseControlState>,
    /// SPN 968: Engine Idle Increment Switch.
    pub engine_idle_increment_switch: Option<bool>,
    /// SPN 967: Engine Idle Decrement Switch.
    pub engine_idle_decrement_switch: Option<bool>,
    /// SPN 966: Engine Test Mode Switch.
    pub engine_test_mode_switch: Option<bool>,
    /// SPN 1237: Engine Shutdown Override Switch.
    pub engine_shutdown_override_switch: Option<bool>,
}

impl CruiseControlVehicleSpeedMessage {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        if pdu.len() < 8 {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        }
        Ok(Self::from_pdu(pdu))
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 8 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        assert!(
            pdu.len() >= 8,
            "CruiseControlVehicleSpeedMessage::from_pdu requires at least 8 bytes, got {}",
            pdu.len()
        );
        let pto_raw = pdu[6] & 0x1F;
        let pto_governor_state = if pto_raw >= 30 { None } else { Some(pto_raw) };

        Self {
            two_speed_axle_switch: slots::bool_from_value(pdu[0]),
            parking_brake_switch: slots::bool_from_value(pdu[0] >> 2),
            cruise_control_pause_switch: slots::bool_from_value(pdu[0] >> 4),
            park_brake_release_inhibit_request: slots::bool_from_value(pdu[0] >> 6),
            wheel_based_vehicle_speed: slots::velocity_linear2::dec([pdu[1], pdu[2]]),
            cruise_control_active: slots::bool_from_value(pdu[3]),
            cruise_control_enable_switch: slots::bool_from_value(pdu[3] >> 2),
            brake_switch: slots::bool_from_value(pdu[3] >> 4),
            clutch_switch: slots::bool_from_value(pdu[3] >> 6),
            cruise_control_set_switch: slots::bool_from_value(pdu[4]),
            cruise_control_coast_switch: slots::bool_from_value(pdu[4] >> 2),
            cruise_control_resume_switch: slots::bool_from_value(pdu[4] >> 4),
            cruise_control_accelerate_switch: slots::bool_from_value(pdu[4] >> 6),
            cruise_control_set_speed: slots::velocity_1kmh::dec(pdu[5]),
            pto_governor_state,
            cruise_control_state: CruiseControlState::from_value(pdu[6] >> 5),
            engine_idle_increment_switch: slots::bool_from_value(pdu[7]),
            engine_idle_decrement_switch: slots::bool_from_value(pdu[7] >> 2),
            engine_test_mode_switch: slots::bool_from_value(pdu[7] >> 4),
            engine_shutdown_override_switch: slots::bool_from_value(pdu[7] >> 6),
        }
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        let speed = slots::velocity_linear2::enc(self.wheel_based_vehicle_speed);
        let pto_bits = self.pto_governor_state.map_or(0x1F, |v| v.min(29));
        let cc_state_bits = self
            .cruise_control_state
            .map_or(0b111, CruiseControlState::to_value);

        [
            slots::bool_to_value(self.two_speed_axle_switch)
                | (slots::bool_to_value(self.parking_brake_switch) << 2)
                | (slots::bool_to_value(self.cruise_control_pause_switch) << 4)
                | (slots::bool_to_value(self.park_brake_release_inhibit_request) << 6),
            speed[0],
            speed[1],
            slots::bool_to_value(self.cruise_control_active)
                | (slots::bool_to_value(self.cruise_control_enable_switch) << 2)
                | (slots::bool_to_value(self.brake_switch) << 4)
                | (slots::bool_to_value(self.clutch_switch) << 6),
            slots::bool_to_value(self.cruise_control_set_switch)
                | (slots::bool_to_value(self.cruise_control_coast_switch) << 2)
                | (slots::bool_to_value(self.cruise_control_resume_switch) << 4)
                | (slots::bool_to_value(self.cruise_control_accelerate_switch) << 6),
            slots::velocity_1kmh::enc(self.cruise_control_set_speed),
            pto_bits | (cc_state_bits << 5),
            slots::bool_to_value(self.engine_idle_increment_switch)
                | (slots::bool_to_value(self.engine_idle_decrement_switch) << 2)
                | (slots::bool_to_value(self.engine_test_mode_switch) << 4)
                | (slots::bool_to_value(self.engine_shutdown_override_switch) << 6),
        ]
    }
}

impl core::fmt::Display for CruiseControlVehicleSpeedMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Vehicle speed: {:?} km/h; Cruise set speed: {:?} km/h; Cruise active: {:?}; State: {:?}; Brake: {:?}; Clutch: {:?}; Parking brake: {:?}",
            self.wheel_based_vehicle_speed,
            self.cruise_control_set_speed,
            self.cruise_control_active,
            self.cruise_control_state,
            self.brake_switch,
            self.clutch_switch,
            self.parking_brake_switch
        )
    }
}

//
// Dash Display 1 (DD1, PGN 65276)
//

/// Dash Display 1 (DD1, PGN 65276).
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct DashDisplayMessage {
    /// SPN 80: Washer Fluid Level (`%`).
    pub washer_fluid_level: Option<u8>,
    /// SPN 96: Fuel Level 1 (`%`).
    pub fuel_level_1: Option<u8>,
    /// SPN 95: Engine Fuel Filter Differential Pressure (`kPa`).
    pub fuel_filter_differential_pressure: Option<u16>,
    /// SPN 99: Engine Oil Filter Differential Pressure (`kPa`).
    pub oil_filter_differential_pressure: Option<u8>,
    /// SPN 169: Cargo Ambient Temperature (`°C`).
    pub cargo_ambient_temperature: Option<i16>,
    /// SPN 38: Fuel Level 2 (`%`).
    pub fuel_level_2: Option<u8>,
}

impl DashDisplayMessage {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 7 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        if pdu.len() < 7 {
            return Err(DecodeError::InvalidLength {
                expected: 7,
                actual: pdu.len(),
            });
        }
        Ok(Self::from_pdu(pdu))
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 7 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        assert!(
            pdu.len() >= 7,
            "DashDisplayMessage::from_pdu requires at least 7 bytes, got {}",
            pdu.len()
        );
        Self {
            washer_fluid_level: slots::position_level::dec(pdu[0]),
            fuel_level_1: slots::position_level::dec(pdu[1]),
            fuel_filter_differential_pressure: slots::pressure3::dec(pdu[2]),
            oil_filter_differential_pressure: slots::pressure6::dec(pdu[3]),
            cargo_ambient_temperature: slots::temperature::dec([pdu[4], pdu[5]]),
            fuel_level_2: slots::position_level::dec(pdu[6]),
        }
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        let cargo_temp = slots::temperature::enc(self.cargo_ambient_temperature);
        [
            slots::position_level::enc(self.washer_fluid_level),
            slots::position_level::enc(self.fuel_level_1),
            slots::pressure3::enc(self.fuel_filter_differential_pressure),
            slots::pressure6::enc(self.oil_filter_differential_pressure),
            cargo_temp[0],
            cargo_temp[1],
            slots::position_level::enc(self.fuel_level_2),
            PDU_NOT_AVAILABLE,
        ]
    }
}

impl core::fmt::Display for DashDisplayMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Fuel level 1: {:?}%; Fuel level 2: {:?}%; Washer fluid: {:?}%; Fuel filter diff pressure: {:?} kPa; Oil filter diff pressure: {:?} kPa; Cargo temp: {:?} °C",
            self.fuel_level_1,
            self.fuel_level_2,
            self.washer_fluid_level,
            self.fuel_filter_differential_pressure,
            self.oil_filter_differential_pressure,
            self.cargo_ambient_temperature
        )
    }
}

//
// Engine Hours, Revolutions (HOURS, PGN 65253)
//

/// Engine Hours, Revolutions (HOURS, PGN 65253).
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct EngineHoursRevolutionsMessage {
    /// SPN 247: Engine Total Hours of Operation (`hr`).
    pub total_engine_hours: Option<u32>,
    /// SPN 249: Engine Total Revolutions (`r`).
    pub total_engine_revolutions: Option<u64>,
}

impl EngineHoursRevolutionsMessage {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        if pdu.len() < 8 {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        }
        Ok(Self::from_pdu(pdu))
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 8 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        assert!(
            pdu.len() >= 8,
            "EngineHoursRevolutionsMessage::from_pdu requires at least 8 bytes, got {}",
            pdu.len()
        );
        Self {
            total_engine_hours: slots::time::dec([pdu[0], pdu[1], pdu[2], pdu[3]]),
            total_engine_revolutions: slots::revolutions::dec([pdu[4], pdu[5], pdu[6], pdu[7]]),
        }
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        let hours = slots::time::enc(self.total_engine_hours);
        let revs = slots::revolutions::enc(self.total_engine_revolutions);
        [
            hours[0], hours[1], hours[2], hours[3], revs[0], revs[1], revs[2], revs[3],
        ]
    }
}

impl core::fmt::Display for EngineHoursRevolutionsMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Engine total hours: {:?} h; Engine total revolutions: {:?}",
            self.total_engine_hours, self.total_engine_revolutions
        )
    }
}

//
// Electronic Transmission Controller 1 (ETC1, PGN 61442)
//

/// Electronic Transmission Controller 1 (ETC1, PGN 61442).
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct ElectronicTransmissionController1Message {
    /// SPN 560: Transmission Driveline Engaged.
    pub driveline_engaged: Option<bool>,
    /// SPN 573: Transmission Torque Converter Lockup Engaged.
    pub torque_converter_lockup_engaged: Option<bool>,
    /// SPN 574: Transmission Shift In Process.
    pub shift_in_process: Option<bool>,
    /// SPN 4816: Transmission Torque Converter Lockup Transition in Process.
    pub torque_converter_lockup_transition_in_process: Option<bool>,
    /// SPN 191: Transmission Output Shaft Speed (`rpm`).
    pub output_shaft_speed: Option<u16>,
    /// SPN 522: Percent Clutch Slip (`%`).
    pub percent_clutch_slip: Option<u8>,
    /// SPN 606: Engine Momentary Overspeed Enable.
    pub momentary_engine_overspeed_enable: Option<bool>,
    /// SPN 607: Progressive Shift Disable.
    pub progressive_shift_disable: Option<bool>,
    /// SPN 161: Transmission Input Shaft Speed (`rpm`).
    pub input_shaft_speed: Option<u16>,
    /// SPN 1482: Source Address of Controlling Device for Transmission Control.
    pub source_address: Option<u8>,
}

impl ElectronicTransmissionController1Message {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        if pdu.len() < 8 {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        }
        Ok(Self::from_pdu(pdu))
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 8 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        assert!(
            pdu.len() >= 8,
            "ElectronicTransmissionController1Message::from_pdu requires at least 8 bytes, got {}",
            pdu.len()
        );
        Self {
            driveline_engaged: slots::bool_from_value(pdu[0]),
            torque_converter_lockup_engaged: slots::bool_from_value(pdu[0] >> 2),
            shift_in_process: slots::bool_from_value(pdu[0] >> 4),
            torque_converter_lockup_transition_in_process: slots::bool_from_value(pdu[0] >> 6),
            output_shaft_speed: slots::rotational_velocity::dec([pdu[1], pdu[2]]),
            percent_clutch_slip: slots::position_level::dec(pdu[3]),
            momentary_engine_overspeed_enable: slots::bool_from_value(pdu[4]),
            progressive_shift_disable: slots::bool_from_value(pdu[4] >> 2),
            input_shaft_speed: slots::rotational_velocity::dec([pdu[5], pdu[6]]),
            source_address: slots::source_address::dec(pdu[7]),
        }
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        let out_speed = slots::rotational_velocity::enc(self.output_shaft_speed);
        let in_speed = slots::rotational_velocity::enc(self.input_shaft_speed);
        [
            slots::bool_to_value(self.driveline_engaged)
                | (slots::bool_to_value(self.torque_converter_lockup_engaged) << 2)
                | (slots::bool_to_value(self.shift_in_process) << 4)
                | (slots::bool_to_value(self.torque_converter_lockup_transition_in_process) << 6),
            out_speed[0],
            out_speed[1],
            slots::position_level::enc(self.percent_clutch_slip),
            slots::bool_to_value(self.momentary_engine_overspeed_enable)
                | (slots::bool_to_value(self.progressive_shift_disable) << 2)
                | 0xF0,
            in_speed[0],
            in_speed[1],
            slots::source_address::enc(self.source_address),
        ]
    }
}

impl core::fmt::Display for ElectronicTransmissionController1Message {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Driveline engaged: {:?}; TC lockup: {:?}; Shift in process: {:?}; Output shaft: {:?} rpm; Input shaft: {:?} rpm; Clutch slip: {:?}%; Source address: {:?}",
            self.driveline_engaged,
            self.torque_converter_lockup_engaged,
            self.shift_in_process,
            self.output_shaft_speed,
            self.input_shaft_speed,
            self.percent_clutch_slip,
            self.source_address
        )
    }
}

//
// Electronic Transmission Controller 2 (ETC2, PGN 61445)
//

/// Electronic Transmission Controller 2 (ETC2, PGN 61445).
#[derive(Debug, Copy, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct ElectronicTransmissionController2Message {
    /// SPN 524: Transmission Selected Gear (`-125..=125`; negative = reverse, `0` = neutral).
    pub selected_gear: Option<i8>,
    /// SPN 526: Transmission Actual Gear Ratio (`0.0..=64.255`).
    pub actual_gear_ratio: Option<f32>,
    /// SPN 523: Transmission Current Gear (`-125..=125`; negative = reverse, `0` = neutral).
    pub current_gear: Option<i8>,
    /// SPN 162: Transmission Requested Range (2 ASCII bytes, or `[0xFF, 0xFF]` if N/A).
    pub requested_range: [u8; 2],
    /// SPN 163: Transmission Current Range (2 ASCII bytes, or `[0xFF, 0xFF]` if N/A).
    pub current_range: [u8; 2],
}

impl ElectronicTransmissionController2Message {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        if pdu.len() < 8 {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        }
        Ok(Self::from_pdu(pdu))
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 8 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        assert!(
            pdu.len() >= 8,
            "ElectronicTransmissionController2Message::from_pdu requires at least 8 bytes, got {}",
            pdu.len()
        );
        Self {
            selected_gear: slots::position_level2::dec(pdu[0]),
            actual_gear_ratio: slots::gear_ratio::dec([pdu[1], pdu[2]]),
            current_gear: slots::position_level2::dec(pdu[3]),
            requested_range: [pdu[4], pdu[5]],
            current_range: [pdu[6], pdu[7]],
        }
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        let ratio = slots::gear_ratio::enc(self.actual_gear_ratio);
        [
            slots::position_level2::enc(self.selected_gear),
            ratio[0],
            ratio[1],
            slots::position_level2::enc(self.current_gear),
            self.requested_range[0],
            self.requested_range[1],
            self.current_range[0],
            self.current_range[1],
        ]
    }
}

impl core::fmt::Display for ElectronicTransmissionController2Message {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Selected gear: {:?}; Current gear: {:?}; Actual gear ratio: {:?}; Requested range: {:02X?}; Current range: {:02X?}",
            self.selected_gear,
            self.current_gear,
            self.actual_gear_ratio,
            self.requested_range,
            self.current_range
        )
    }
}

//
// Zero-alloc ASCII Identification PGNs (VI, CI, SOFT)
//

fn strip_trailing_padding(mut bytes: &[u8]) -> &[u8] {
    while let Some(&last) = bytes.last() {
        if last == PDU_NOT_AVAILABLE {
            bytes = &bytes[..bytes.len() - 1];
        } else {
            break;
        }
    }
    bytes
}

/// Vehicle Identification (VI, PGN 65260) — zero-allocation `*`-delimited ASCII VIN decoder.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct VehicleIdentificationMessage<'a> {
    /// SPN 237: Vehicle Identification Number (up to 200 ASCII characters, terminated by `*`).
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub vin: &'a str,
}

impl<'a> VehicleIdentificationMessage<'a> {
    /// Parse a Vehicle Identification (PGN 65260) PDU without heap allocation.
    ///
    /// Stops at the first `*` (`FIELD_DELIMITER`) or strips trailing `0xFF` padding bytes.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidData`] if the VIN bytes are not valid UTF-8.
    pub fn try_from_pdu(pdu: &'a [u8]) -> Result<Self, DecodeError> {
        let raw = pdu
            .split(|&b| b == crate::FIELD_DELIMITER)
            .next()
            .unwrap_or(&[]);
        let trimmed = strip_trailing_padding(raw);
        let vin = core::str::from_utf8(trimmed).map_err(|_| DecodeError::InvalidData)?;
        Ok(Self { vin })
    }

    /// Encode the VIN with its trailing `*` delimiter into `buf`, returning bytes written.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidData`] if `vin` contains `*` or overflows `usize`, or
    /// [`DecodeError::BufferTooSmall`] if `buf.len() < self.vin.len() + 1`.
    pub fn encode_into(&self, buf: &mut [u8]) -> Result<usize, DecodeError> {
        if self.vin.as_bytes().contains(&crate::FIELD_DELIMITER) {
            return Err(DecodeError::InvalidData);
        }
        let required = self
            .vin
            .len()
            .checked_add(1)
            .ok_or(DecodeError::InvalidData)?;
        if buf.len() < required {
            return Err(DecodeError::BufferTooSmall {
                required,
                available: buf.len(),
            });
        }
        buf[..self.vin.len()].copy_from_slice(self.vin.as_bytes());
        buf[self.vin.len()] = crate::FIELD_DELIMITER;
        Ok(required)
    }
}

impl core::fmt::Display for VehicleIdentificationMessage<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "VIN: {}", self.vin)
    }
}

/// Component Identification (CI, PGN 65259) — zero-allocation `*`-delimited ASCII fields.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct ComponentIdentificationMessage<'a> {
    /// SPN 586: Make (up to 5 characters).
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub make: &'a str,
    /// SPN 587: Model.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub model: &'a str,
    /// SPN 588: Serial Number.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub serial_number: &'a str,
    /// SPN 233: Unit Number (Power Unit).
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub unit_number: &'a str,
}

impl<'a> ComponentIdentificationMessage<'a> {
    /// Parse a Component Identification (PGN 65259) PDU (`Make*Model*Serial*Unit*`).
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidData`] if any field is not valid UTF-8.
    pub fn try_from_pdu(pdu: &'a [u8]) -> Result<Self, DecodeError> {
        let mut parts = pdu.split(|&b| b == crate::FIELD_DELIMITER);
        let mut next_field = || -> Result<&'a str, DecodeError> {
            let raw = parts.next().unwrap_or(&[]);
            core::str::from_utf8(strip_trailing_padding(raw)).map_err(|_| DecodeError::InvalidData)
        };
        Ok(Self {
            make: next_field()?,
            model: next_field()?,
            serial_number: next_field()?,
            unit_number: next_field()?,
        })
    }

    /// Encode `Make*Model*Serial*Unit*` into `buf`, returning bytes written.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidData`] if any field contains `*` or length overflows `usize`,
    /// or [`DecodeError::BufferTooSmall`] if `buf` cannot hold all four fields and delimiters.
    pub fn encode_into(&self, buf: &mut [u8]) -> Result<usize, DecodeError> {
        let fields = [self.make, self.model, self.serial_number, self.unit_number];
        let mut required = 0usize;
        for field in fields {
            if field.as_bytes().contains(&crate::FIELD_DELIMITER) {
                return Err(DecodeError::InvalidData);
            }
            required = required
                .checked_add(field.len())
                .and_then(|n| n.checked_add(1))
                .ok_or(DecodeError::InvalidData)?;
        }
        if buf.len() < required {
            return Err(DecodeError::BufferTooSmall {
                required,
                available: buf.len(),
            });
        }
        let mut pos = 0;
        for field in fields {
            let bytes = field.as_bytes();
            buf[pos..pos + bytes.len()].copy_from_slice(bytes);
            pos += bytes.len();
            buf[pos] = crate::FIELD_DELIMITER;
            pos += 1;
        }
        Ok(pos)
    }
}

impl core::fmt::Display for ComponentIdentificationMessage<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Make: {}; Model: {}; Serial: {}; Unit: {}",
            self.make, self.model, self.serial_number, self.unit_number
        )
    }
}

/// Software Identification (SOFT, PGN 65242) — zero-allocation `*`-delimited ASCII fields.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct SoftwareIdentificationMessage<'a> {
    /// SPN 965: Number of software identification fields.
    pub number_of_fields: u8,
    #[cfg_attr(feature = "serde", serde(borrow))]
    raw_fields: &'a str,
}

impl<'a> SoftwareIdentificationMessage<'a> {
    /// Parse a Software Identification (PGN 65242) PDU without heap allocation.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` is empty, or [`DecodeError::InvalidData`]
    /// if the field payload is not valid UTF-8.
    pub fn try_from_pdu(pdu: &'a [u8]) -> Result<Self, DecodeError> {
        let &[number_of_fields, ref rest @ ..] = pdu else {
            return Err(DecodeError::InvalidLength {
                expected: 1,
                actual: 0,
            });
        };
        let trimmed = strip_trailing_padding(rest);
        let raw_fields = core::str::from_utf8(trimmed).map_err(|_| DecodeError::InvalidData)?;
        Ok(Self {
            number_of_fields,
            raw_fields,
        })
    }

    /// Iterate over the `*`-delimited software identification fields (SPN 234).
    pub fn fields(&self) -> impl Iterator<Item = &'a str> {
        let count = usize::from(self.number_of_fields);
        let source = if count == 0 || self.raw_fields.is_empty() {
            None
        } else {
            Some(self.raw_fields.strip_suffix('*').unwrap_or(self.raw_fields))
        };
        source.into_iter().flat_map(|s| s.split('*')).take(count)
    }

    /// Encode a list of software identification fields into `buf`, returning bytes written.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidData`] if `fields.len() > 250`, any field contains `*`, or
    /// length overflows `usize`; or [`DecodeError::BufferTooSmall`] if `buf` is too small.
    pub fn encode_into(fields: &[&str], buf: &mut [u8]) -> Result<usize, DecodeError> {
        if fields.len() > 250 {
            return Err(DecodeError::InvalidData);
        }
        let mut required = 1usize;
        for field in fields {
            if field.as_bytes().contains(&crate::FIELD_DELIMITER) {
                return Err(DecodeError::InvalidData);
            }
            required = required
                .checked_add(field.len())
                .and_then(|n| n.checked_add(1))
                .ok_or(DecodeError::InvalidData)?;
        }
        if buf.len() < required {
            return Err(DecodeError::BufferTooSmall {
                required,
                available: buf.len(),
            });
        }
        #[allow(clippy::cast_possible_truncation)]
        {
            buf[0] = fields.len() as u8;
        }
        let mut pos = 1;
        for field in fields {
            let bytes = field.as_bytes();
            buf[pos..pos + bytes.len()].copy_from_slice(bytes);
            pos += bytes.len();
            buf[pos] = crate::FIELD_DELIMITER;
            pos += 1;
        }
        Ok(pos)
    }
}

impl core::fmt::Display for SoftwareIdentificationMessage<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Software ID ({}): ", self.number_of_fields)?;
        for (idx, field) in self.fields().enumerate() {
            if idx > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{field}")?;
        }
        Ok(())
    }
}

//
// Transmission Fluids (TF, PGN 65272)
//

/// Transmission Fluids (TF, PGN 65272 / `0xFEF8`).
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct TransmissionFluidsMessage {
    /// SPN 123: Clutch Pressure (`kPa`, `16 kPa/bit`, `0..=4000`).
    pub clutch_pressure: Option<u16>,
    /// SPN 124: Transmission Oil Level 1 (`%`, `0.4 %/bit`, `0..=100`).
    pub transmission_oil_level: Option<u8>,
    /// SPN 126: Transmission Filter Differential Pressure (`kPa`, `2 kPa/bit`, `0..=500`).
    pub filter_differential_pressure: Option<u16>,
    /// SPN 127: Transmission Oil Pressure (`kPa`, `16 kPa/bit`, `0..=4000`).
    pub transmission_oil_pressure: Option<u16>,
    /// SPN 177: Transmission Oil Temperature 1 (`°C`, `0.03125 °C/bit`, offset `-273`).
    pub transmission_oil_temperature: Option<i16>,
}

impl TransmissionFluidsMessage {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        let &[
            clutch,
            oil_level,
            filter_diff,
            oil_pressure,
            temp_lo,
            temp_hi,
            _,
            _,
            ..,
        ] = pdu
        else {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        };
        Ok(Self {
            clutch_pressure: slots::pressure16::dec(clutch),
            transmission_oil_level: slots::position_level::dec(oil_level),
            filter_differential_pressure: slots::pressure3::dec(filter_diff),
            transmission_oil_pressure: slots::pressure16::dec(oil_pressure),
            transmission_oil_temperature: slots::temperature::dec([temp_lo, temp_hi]),
        })
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 8 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        Self::try_from_pdu(pdu).unwrap_or_else(|e| panic!("TransmissionFluidsMessage: {e}"))
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        let temp = slots::temperature::enc(self.transmission_oil_temperature);
        [
            slots::pressure16::enc(self.clutch_pressure),
            slots::position_level::enc(self.transmission_oil_level),
            slots::pressure3::enc(self.filter_differential_pressure),
            slots::pressure16::enc(self.transmission_oil_pressure),
            temp[0],
            temp[1],
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
        ]
    }
}

impl core::fmt::Display for TransmissionFluidsMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Clutch pressure: {:?} kPa; Trans oil level: {:?}%; Filter diff pressure: {:?} kPa; Trans oil pressure: {:?} kPa; Trans oil temp: {:?} °C",
            self.clutch_pressure,
            self.transmission_oil_level,
            self.filter_differential_pressure,
            self.transmission_oil_pressure,
            self.transmission_oil_temperature
        )
    }
}

//
// Vehicle Hours (VH, PGN 65255)
//

/// Vehicle Hours (VH, PGN 65255 / `0xFEE7`).
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct VehicleHoursMessage {
    /// SPN 246: Total Vehicle Hours (`hr`, `0.05 hr/bit`).
    pub total_vehicle_hours: Option<u32>,
    /// SPN 248: Total Power Takeoff Hours (`hr`, `0.05 hr/bit`).
    pub total_pto_hours: Option<u32>,
}

impl VehicleHoursMessage {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        let &[vh0, vh1, vh2, vh3, pto0, pto1, pto2, pto3, ..] = pdu else {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        };
        Ok(Self {
            total_vehicle_hours: slots::time::dec([vh0, vh1, vh2, vh3]),
            total_pto_hours: slots::time::dec([pto0, pto1, pto2, pto3]),
        })
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 8 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        Self::try_from_pdu(pdu).unwrap_or_else(|e| panic!("VehicleHoursMessage: {e}"))
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        let vh = slots::time::enc(self.total_vehicle_hours);
        let pto = slots::time::enc(self.total_pto_hours);
        [vh[0], vh[1], vh[2], vh[3], pto[0], pto[1], pto[2], pto[3]]
    }
}

impl core::fmt::Display for VehicleHoursMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Total vehicle hours: {:?} h; Total PTO hours: {:?} h",
            self.total_vehicle_hours, self.total_pto_hours
        )
    }
}

//
// Vehicle Direction/Speed (VDS, PGN 65256)
//

/// Vehicle Direction/Speed (VDS, PGN 65256 / `0xFEE8`).
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct VehicleDirectionSpeedMessage {
    /// SPN 165: Compass Bearing (`deg`, `1/128 deg/bit`, `0..=501`).
    pub compass_bearing: Option<u16>,
    /// SPN 517: Navigation-Based Vehicle Speed (`km/h`, `1/256 km/h/bit`, `0..=250`).
    pub navigation_vehicle_speed: Option<u16>,
    /// SPN 583: Pitch (`deg`, `1/128 deg/bit`, offset `-200`, `-200..=301`).
    pub pitch: Option<i16>,
    /// SPN 580: Altitude (`m`, `0.125 m/bit`, offset `-2500`, `-2500..=5531`).
    pub altitude: Option<i16>,
}

impl VehicleDirectionSpeedMessage {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        let &[b0, b1, s0, s1, p0, p1, a0, a1, ..] = pdu else {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        };
        Ok(Self {
            compass_bearing: slots::bearing_deg::dec([b0, b1]),
            navigation_vehicle_speed: slots::velocity_linear2::dec([s0, s1]),
            pitch: slots::pitch_deg::dec([p0, p1]),
            altitude: slots::altitude_m::dec([a0, a1]),
        })
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 8 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        Self::try_from_pdu(pdu).unwrap_or_else(|e| panic!("VehicleDirectionSpeedMessage: {e}"))
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        let bearing = slots::bearing_deg::enc(self.compass_bearing);
        let speed = slots::velocity_linear2::enc(self.navigation_vehicle_speed);
        let pitch = slots::pitch_deg::enc(self.pitch);
        let altitude = slots::altitude_m::enc(self.altitude);
        [
            bearing[0],
            bearing[1],
            speed[0],
            speed[1],
            pitch[0],
            pitch[1],
            altitude[0],
            altitude[1],
        ]
    }
}

impl core::fmt::Display for VehicleDirectionSpeedMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Bearing: {:?} deg; Nav speed: {:?} km/h; Pitch: {:?} deg; Altitude: {:?} m",
            self.compass_bearing, self.navigation_vehicle_speed, self.pitch, self.altitude
        )
    }
}

//
// Idle Operation (IO, PGN 65244)
//

/// Idle Operation (IO, PGN 65244 / `0xFEDC`).
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct IdleOperationMessage {
    /// SPN 235: Engine Total Idle Hours (`hr`, `0.05 hr/bit`).
    pub total_idle_hours: Option<u32>,
    /// SPN 236: Engine Total Idle Fuel Used (`L`, `0.5 L/bit`).
    pub total_idle_fuel_used: Option<u32>,
}

impl IdleOperationMessage {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        let &[h0, h1, h2, h3, f0, f1, f2, f3, ..] = pdu else {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        };
        Ok(Self {
            total_idle_hours: slots::time::dec([h0, h1, h2, h3]),
            total_idle_fuel_used: slots::liquid_fuel_usage::dec([f0, f1, f2, f3]),
        })
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 8 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        Self::try_from_pdu(pdu).unwrap_or_else(|e| panic!("IdleOperationMessage: {e}"))
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        let hours = slots::time::enc(self.total_idle_hours);
        let fuel = slots::liquid_fuel_usage::enc(self.total_idle_fuel_used);
        [
            hours[0], hours[1], hours[2], hours[3], fuel[0], fuel[1], fuel[2], fuel[3],
        ]
    }
}

impl core::fmt::Display for IdleOperationMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Total idle hours: {:?} h; Total idle fuel: {:?} L",
            self.total_idle_hours, self.total_idle_fuel_used
        )
    }
}

//
// Brakes (B, PGN 65274)
//

/// Brakes / Air Supply Pressure (B, PGN 65274 / `0xFEFA`).
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct BrakesMessage {
    /// SPN 116: Brake Application Pressure (`kPa`, `4 kPa/bit`, `0..=1000`).
    pub brake_application_pressure: Option<u16>,
    /// SPN 117: Brake Primary Pressure (`kPa`, `4 kPa/bit`, `0..=1000`).
    pub brake_primary_pressure: Option<u16>,
    /// SPN 118: Brake Secondary Pressure (`kPa`, `4 kPa/bit`, `0..=1000`).
    pub brake_secondary_pressure: Option<u16>,
    /// SPN 119: Hydraulic Retarder Pressure (`kPa`, `16 kPa/bit`, `0..=4000`).
    pub hydraulic_retarder_pressure: Option<u16>,
    /// SPN 120: Hydraulic Retarder Oil Temperature (`°C`, `1 °C/bit`, offset `-40`).
    pub hydraulic_retarder_oil_temperature: Option<i16>,
}

impl BrakesMessage {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 5 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        let &[app, pri, sec, ret_p, ret_t, ..] = pdu else {
            return Err(DecodeError::InvalidLength {
                expected: 5,
                actual: pdu.len(),
            });
        };
        Ok(Self {
            brake_application_pressure: slots::pressure::dec(app),
            brake_primary_pressure: slots::pressure::dec(pri),
            brake_secondary_pressure: slots::pressure::dec(sec),
            hydraulic_retarder_pressure: slots::pressure16::dec(ret_p),
            hydraulic_retarder_oil_temperature: slots::temperature2::dec(ret_t),
        })
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 5 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        Self::try_from_pdu(pdu).unwrap_or_else(|e| panic!("BrakesMessage: {e}"))
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        [
            slots::pressure::enc(self.brake_application_pressure),
            slots::pressure::enc(self.brake_primary_pressure),
            slots::pressure::enc(self.brake_secondary_pressure),
            slots::pressure16::enc(self.hydraulic_retarder_pressure),
            slots::temperature2::enc(self.hydraulic_retarder_oil_temperature),
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
        ]
    }
}

impl core::fmt::Display for BrakesMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Brake app: {:?} kPa; Primary: {:?} kPa; Secondary: {:?} kPa; Retarder: {:?} kPa / {:?} °C",
            self.brake_application_pressure,
            self.brake_primary_pressure,
            self.brake_secondary_pressure,
            self.hydraulic_retarder_pressure,
            self.hydraulic_retarder_oil_temperature
        )
    }
}

//
// Water in Fuel Indicator (WFI, PGN 65279)
//

/// Water in Fuel Indicator (WFI, PGN 65279 / `0xFEFF`).
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct WaterInFuelIndicatorMessage {
    /// SPN 97: Water in Fuel Indicator 1 (`true` = water detected).
    pub water_in_fuel_indicator_1: Option<bool>,
    /// SPN 6301: Water in Fuel Indicator 2 (`true` = water detected).
    pub water_in_fuel_indicator_2: Option<bool>,
}

impl WaterInFuelIndicatorMessage {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` is empty.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        let &[b0, ..] = pdu else {
            return Err(DecodeError::InvalidLength {
                expected: 1,
                actual: 0,
            });
        };
        Ok(Self {
            water_in_fuel_indicator_1: slots::bool_from_value(b0),
            water_in_fuel_indicator_2: slots::bool_from_value(b0 >> 2),
        })
    }

    /// # Panics
    /// Panics if `pdu` is empty.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        Self::try_from_pdu(pdu).unwrap_or_else(|e| panic!("WaterInFuelIndicatorMessage: {e}"))
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        [
            slots::bool_to_value(self.water_in_fuel_indicator_1)
                | (slots::bool_to_value(self.water_in_fuel_indicator_2) << 2)
                | 0xF0,
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
            PDU_NOT_AVAILABLE,
        ]
    }
}

impl core::fmt::Display for WaterInFuelIndicatorMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Water in fuel 1: {:?}; Water in fuel 2: {:?}",
            self.water_in_fuel_indicator_1, self.water_in_fuel_indicator_2
        )
    }
}

//
// Vehicle Weight (VW, PGN 65258)
//

/// Vehicle Weight (VW, PGN 65258 / `0xFEEA`).
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct VehicleWeightMessage {
    /// SPN 928: Axle Location (raw J1939 axle location byte, `0..=250`).
    pub axle_location: Option<u8>,
    /// SPN 582: Axle Weight (`kg`, `0.5 kg/bit`, `0..=32_127`).
    pub axle_weight: Option<u16>,
    /// SPN 180: Trailer Weight (`kg`, `2 kg/bit`, `0..=128_510`).
    pub trailer_weight: Option<u32>,
    /// SPN 181: Cargo Weight (`kg`, `2 kg/bit`, `0..=128_510`).
    pub cargo_weight: Option<u32>,
}

impl VehicleWeightMessage {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 7 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        let &[loc, aw0, aw1, tw0, tw1, cw0, cw1, ..] = pdu else {
            return Err(DecodeError::InvalidLength {
                expected: 7,
                actual: pdu.len(),
            });
        };
        Ok(Self {
            axle_location: slots::count::dec(loc),
            axle_weight: slots::weight_half_kg::dec([aw0, aw1]),
            trailer_weight: slots::weight_2kg::dec([tw0, tw1]),
            cargo_weight: slots::weight_2kg::dec([cw0, cw1]),
        })
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 7 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        Self::try_from_pdu(pdu).unwrap_or_else(|e| panic!("VehicleWeightMessage: {e}"))
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        let aw = slots::weight_half_kg::enc(self.axle_weight);
        let tw = slots::weight_2kg::enc(self.trailer_weight);
        let cw = slots::weight_2kg::enc(self.cargo_weight);
        [
            slots::count::enc(self.axle_location),
            aw[0],
            aw[1],
            tw[0],
            tw[1],
            cw[0],
            cw[1],
            PDU_NOT_AVAILABLE,
        ]
    }
}

impl core::fmt::Display for VehicleWeightMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Axle loc: {:?}; Axle: {:?} kg; Trailer: {:?} kg; Cargo: {:?} kg",
            self.axle_location, self.axle_weight, self.trailer_weight, self.cargo_weight
        )
    }
}

//
// Electronic Retarder Controller 1 (ERC1, PGN 61440)
//

/// Electronic Retarder Controller 1 (ERC1, PGN 61440 / `0xF000`).
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct ElectronicRetarderController1Message {
    /// SPN 900: Retarder Torque Mode.
    pub retarder_torque_mode: Option<EngineTorqueMode>,
    /// SPN 571: Retarder Enable - Brake Assist Switch.
    pub retarder_enable_brake_assist_switch: Option<bool>,
    /// SPN 572: Retarder Enable - Shift Assist Switch.
    pub retarder_enable_shift_assist_switch: Option<bool>,
    /// SPN 520: Actual Retarder - Percent Torque (`-125..=125%`).
    pub actual_retarder_percent_torque: Option<i8>,
    /// SPN 1085: Intended Retarder Percent Torque (`-125..=125%`).
    pub intended_retarder_percent_torque: Option<i8>,
    /// SPN 1082: Engine Coolant Load Increase.
    pub engine_coolant_load_increase: Option<bool>,
    /// SPN 1667: Retarder Requesting Brake Light.
    pub retarder_requesting_brake_light: Option<bool>,
    /// SPN 1480: Source Address of Controlling Device for Retarder Control.
    pub source_address: Option<u8>,
    /// SPN 1715: Driver's Demand Retarder - Percent Torque (`-125..=125%`).
    pub drivers_demand_retarder_percent_torque: Option<i8>,
    /// SPN 1716: Retarder Selection, non-engine (`0..=100%`).
    pub retarder_selection_non_engine: Option<u8>,
    /// SPN 1717: Actual Maximum Available Retarder - Percent Torque (`-125..=125%`).
    pub actual_max_available_retarder_percent_torque: Option<i8>,
}

impl ElectronicRetarderController1Message {
    /// Decode from a J1939 PDU without panicking.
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
            retarder_torque_mode: EngineTorqueMode::from_value(b0),
            retarder_enable_brake_assist_switch: slots::bool_from_value(b0 >> 4),
            retarder_enable_shift_assist_switch: slots::bool_from_value(b0 >> 6),
            actual_retarder_percent_torque: slots::position_level2::dec(b1),
            intended_retarder_percent_torque: slots::position_level2::dec(b2),
            engine_coolant_load_increase: slots::bool_from_value(b3),
            retarder_requesting_brake_light: slots::bool_from_value(b3 >> 2),
            source_address: slots::source_address::dec(b4),
            drivers_demand_retarder_percent_torque: slots::position_level2::dec(b5),
            retarder_selection_non_engine: slots::position_level::dec(b6),
            actual_max_available_retarder_percent_torque: slots::position_level2::dec(b7),
        })
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 8 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        Self::try_from_pdu(pdu)
            .unwrap_or_else(|e| panic!("ElectronicRetarderController1Message: {e}"))
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        [
            EngineTorqueMode::to_value(self.retarder_torque_mode)
                | (slots::bool_to_value(self.retarder_enable_brake_assist_switch) << 4)
                | (slots::bool_to_value(self.retarder_enable_shift_assist_switch) << 6),
            slots::position_level2::enc(self.actual_retarder_percent_torque),
            slots::position_level2::enc(self.intended_retarder_percent_torque),
            slots::bool_to_value(self.engine_coolant_load_increase)
                | (slots::bool_to_value(self.retarder_requesting_brake_light) << 2)
                | 0xF0,
            slots::source_address::enc(self.source_address),
            slots::position_level2::enc(self.drivers_demand_retarder_percent_torque),
            slots::position_level::enc(self.retarder_selection_non_engine),
            slots::position_level2::enc(self.actual_max_available_retarder_percent_torque),
        ]
    }
}

impl core::fmt::Display for ElectronicRetarderController1Message {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Retarder mode: {:?}; Actual torque: {:?}%; Intended: {:?}%; Driver demand: {:?}%; Selection: {:?}%; SA: {:?}",
            self.retarder_torque_mode,
            self.actual_retarder_percent_torque,
            self.intended_retarder_percent_torque,
            self.drivers_demand_retarder_percent_torque,
            self.retarder_selection_non_engine,
            self.source_address
        )
    }
}

//
// Wheel Speed Information (EBC2, PGN 65215)
//

/// Wheel Speed Information (EBC2, PGN 65215 / `0xFEBF`).
#[derive(Debug, Copy, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct WheelSpeedInformationMessage {
    /// SPN 904: Front Axle Speed (`km/h`, `1/256 km/h/bit`, `0..=250`).
    pub front_axle_speed: Option<u16>,
    /// SPN 905: Relative Speed; Front Axle, Left Wheel (`km/h`, `-7.8125..=+7.8125`).
    pub relative_speed_front_left: Option<f32>,
    /// SPN 906: Relative Speed; Front Axle, Right Wheel (`km/h`, `-7.8125..=+7.8125`).
    pub relative_speed_front_right: Option<f32>,
    /// SPN 907: Relative Speed; Rear Axle #1, Left Wheel (`km/h`, `-7.8125..=+7.8125`).
    pub relative_speed_rear1_left: Option<f32>,
    /// SPN 908: Relative Speed; Rear Axle #1, Right Wheel (`km/h`, `-7.8125..=+7.8125`).
    pub relative_speed_rear1_right: Option<f32>,
    /// SPN 909: Relative Speed; Rear Axle #2, Left Wheel (`km/h`, `-7.8125..=+7.8125`).
    pub relative_speed_rear2_left: Option<f32>,
    /// SPN 910: Relative Speed; Rear Axle #2, Right Wheel (`km/h`, `-7.8125..=+7.8125`).
    pub relative_speed_rear2_right: Option<f32>,
}

impl WheelSpeedInformationMessage {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        let &[s0, s1, fl, fr, r1l, r1r, r2l, r2r, ..] = pdu else {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        };
        Ok(Self {
            front_axle_speed: slots::velocity_linear2::dec([s0, s1]),
            relative_speed_front_left: slots::relative_wheel_speed::dec(fl),
            relative_speed_front_right: slots::relative_wheel_speed::dec(fr),
            relative_speed_rear1_left: slots::relative_wheel_speed::dec(r1l),
            relative_speed_rear1_right: slots::relative_wheel_speed::dec(r1r),
            relative_speed_rear2_left: slots::relative_wheel_speed::dec(r2l),
            relative_speed_rear2_right: slots::relative_wheel_speed::dec(r2r),
        })
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 8 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        Self::try_from_pdu(pdu).unwrap_or_else(|e| panic!("WheelSpeedInformationMessage: {e}"))
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        let speed = slots::velocity_linear2::enc(self.front_axle_speed);
        [
            speed[0],
            speed[1],
            slots::relative_wheel_speed::enc(self.relative_speed_front_left),
            slots::relative_wheel_speed::enc(self.relative_speed_front_right),
            slots::relative_wheel_speed::enc(self.relative_speed_rear1_left),
            slots::relative_wheel_speed::enc(self.relative_speed_rear1_right),
            slots::relative_wheel_speed::enc(self.relative_speed_rear2_left),
            slots::relative_wheel_speed::enc(self.relative_speed_rear2_right),
        ]
    }
}

impl core::fmt::Display for WheelSpeedInformationMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Front axle: {:?} km/h; Rel FL/FR: {:?}/{:?}; R1L/R1R: {:?}/{:?}; R2L/R2R: {:?}/{:?} km/h",
            self.front_axle_speed,
            self.relative_speed_front_left,
            self.relative_speed_front_right,
            self.relative_speed_rear1_left,
            self.relative_speed_rear1_right,
            self.relative_speed_rear2_left,
            self.relative_speed_rear2_right
        )
    }
}

//
// Service Information (SERV, PGN 65216)
//

/// Service Information (SERV, PGN 65216 / `0xFEC0`).
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct ServiceInformationMessage {
    /// SPN 911: Service Component Identification (`0..=250`).
    pub service_component_id_1: Option<u8>,
    /// SPN 914: Service Distance (`km`, `5 km/bit`, offset `-160_635`).
    pub service_distance: Option<i32>,
    /// SPN 1379: Service Component Identification 2 (`0..=250`).
    pub service_component_id_2: Option<u8>,
    /// SPN 916: Service Delay/Calendar Time Based (`weeks`, `1 week/bit`, offset `-125`).
    pub service_delay_calendar_weeks: Option<i8>,
    /// SPN 1584: Service Component Identification 3 (`0..=250`).
    pub service_component_id_3: Option<u8>,
    /// SPN 915: Service Delay/Operational Time Based (`hr`, `1 hr/bit`, offset `-32_127`).
    pub service_delay_operational_hours: Option<i32>,
}

impl ServiceInformationMessage {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        let &[c1, d0, d1, c2, cal, c3, op0, op1, ..] = pdu else {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        };
        Ok(Self {
            service_component_id_1: slots::id::dec(c1),
            service_distance: slots::service_distance_km::dec([d0, d1]),
            service_component_id_2: slots::id::dec(c2),
            service_delay_calendar_weeks: slots::position_level2::dec(cal),
            service_component_id_3: slots::id::dec(c3),
            service_delay_operational_hours: slots::service_delay_hr::dec([op0, op1]),
        })
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 8 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        Self::try_from_pdu(pdu).unwrap_or_else(|e| panic!("ServiceInformationMessage: {e}"))
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        let dist = slots::service_distance_km::enc(self.service_distance);
        let op = slots::service_delay_hr::enc(self.service_delay_operational_hours);
        [
            slots::id::enc(self.service_component_id_1),
            dist[0],
            dist[1],
            slots::id::enc(self.service_component_id_2),
            slots::position_level2::enc(self.service_delay_calendar_weeks),
            slots::id::enc(self.service_component_id_3),
            op[0],
            op[1],
        ]
    }
}

impl core::fmt::Display for ServiceInformationMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Service component: {:?}; Distance: {:?} km; Calendar: {:?} wk; Operational: {:?} h",
            self.service_component_id_1,
            self.service_distance,
            self.service_delay_calendar_weeks,
            self.service_delay_operational_hours
        )
    }
}

//
// High Resolution Fuel Consumption (HRLFC, PGN 64777)
//

/// High Resolution Fuel Consumption (Liquid) (HRLFC, PGN 64777 / `0xFD09`).
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct HighResolutionFuelConsumptionMessage {
    /// SPN 5053: High Resolution Engine Trip Fuel (`mL`, `0.001 L/bit` = `1 mL/bit`).
    pub trip_fuel_ml: Option<u32>,
    /// SPN 5054: High Resolution Engine Total Fuel Used (`mL`, `0.001 L/bit` = `1 mL/bit`).
    pub total_fuel_used_ml: Option<u32>,
}

impl HighResolutionFuelConsumptionMessage {
    /// Decode from a J1939 PDU without panicking.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidLength`] if `pdu` has fewer than 8 bytes.
    pub fn try_from_pdu(pdu: &[u8]) -> Result<Self, DecodeError> {
        let &[t0, t1, t2, t3, u0, u1, u2, u3, ..] = pdu else {
            return Err(DecodeError::InvalidLength {
                expected: 8,
                actual: pdu.len(),
            });
        };
        Ok(Self {
            trip_fuel_ml: crate::classify_u32([t0, t1, t2, t3]).ok(),
            total_fuel_used_ml: crate::classify_u32([u0, u1, u2, u3]).ok(),
        })
    }

    /// # Panics
    /// Panics if `pdu` has fewer than 8 bytes.
    #[must_use]
    pub fn from_pdu(pdu: &[u8]) -> Self {
        Self::try_from_pdu(pdu)
            .unwrap_or_else(|e| panic!("HighResolutionFuelConsumptionMessage: {e}"))
    }

    #[must_use]
    pub fn to_pdu(&self) -> [u8; 8] {
        let trip = self
            .trip_fuel_ml
            .map_or([PDU_NOT_AVAILABLE; 4], |v| v.min(0xFAFF_FFFF).to_le_bytes());
        let total = self
            .total_fuel_used_ml
            .map_or([PDU_NOT_AVAILABLE; 4], |v| v.min(0xFAFF_FFFF).to_le_bytes());
        [
            trip[0], trip[1], trip[2], trip[3], total[0], total[1], total[2], total[3],
        ]
    }
}

impl core::fmt::Display for HighResolutionFuelConsumptionMessage {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Trip fuel: {:?} mL; Total fuel: {:?} mL",
            self.trip_fuel_ml, self.total_fuel_used_ml
        )
    }
}

//
// ECU Identification Information (ECUID, PGN 64965)
//

/// ECU Identification Information (ECUID, PGN 64965 / `0xFDC5`) — zero-allocation `*`-delimited ASCII.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct ECUIdentificationMessage<'a> {
    /// SPN 2901: ECU Part Number.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub part_number: &'a str,
    /// SPN 2902: ECU Serial Number.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub serial_number: &'a str,
    /// SPN 2903: ECU Location.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub location: &'a str,
    /// SPN 2904: ECU Type.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub ecu_type: &'a str,
    /// SPN 4304: ECU Manufacturer Name.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub manufacturer_name: &'a str,
}

impl<'a> ECUIdentificationMessage<'a> {
    /// Parse an ECU Identification (PGN 64965) PDU (`Part*Serial*Location*Type*Manufacturer*`).
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidData`] if any field is not valid UTF-8.
    pub fn try_from_pdu(pdu: &'a [u8]) -> Result<Self, DecodeError> {
        let mut parts = pdu.split(|&b| b == crate::FIELD_DELIMITER);
        let mut next_field = || -> Result<&'a str, DecodeError> {
            let raw = parts.next().unwrap_or(&[]);
            core::str::from_utf8(strip_trailing_padding(raw)).map_err(|_| DecodeError::InvalidData)
        };
        Ok(Self {
            part_number: next_field()?,
            serial_number: next_field()?,
            location: next_field()?,
            ecu_type: next_field()?,
            manufacturer_name: next_field()?,
        })
    }

    /// Encode `Part*Serial*Location*Type*Manufacturer*` into `buf`, returning bytes written.
    ///
    /// # Errors
    /// Returns [`DecodeError::InvalidData`] if any field contains `*` or length overflows `usize`,
    /// or [`DecodeError::BufferTooSmall`] if `buf` cannot hold all five fields and delimiters.
    pub fn encode_into(&self, buf: &mut [u8]) -> Result<usize, DecodeError> {
        let fields = [
            self.part_number,
            self.serial_number,
            self.location,
            self.ecu_type,
            self.manufacturer_name,
        ];
        let mut required = 0usize;
        for field in fields {
            if field.as_bytes().contains(&crate::FIELD_DELIMITER) {
                return Err(DecodeError::InvalidData);
            }
            required = required
                .checked_add(field.len())
                .and_then(|n| n.checked_add(1))
                .ok_or(DecodeError::InvalidData)?;
        }
        if buf.len() < required {
            return Err(DecodeError::BufferTooSmall {
                required,
                available: buf.len(),
            });
        }
        let mut pos = 0;
        for field in fields {
            let bytes = field.as_bytes();
            buf[pos..pos + bytes.len()].copy_from_slice(bytes);
            pos += bytes.len();
            buf[pos] = crate::FIELD_DELIMITER;
            pos += 1;
        }
        Ok(pos)
    }
}

impl core::fmt::Display for ECUIdentificationMessage<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Part: {}; Serial: {}; Location: {}; Type: {}; Manufacturer: {}",
            self.part_number,
            self.serial_number,
            self.location,
            self.ecu_type,
            self.manufacturer_name
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn electronic_engine_controller_1_message_1() {
        let engine_message = ElectronicEngineController1Message::from_pdu(&[
            0xF0, 0xEA, 0x7D, 0x00, 0x00, 0x00, 0xF0, 0xFF,
        ]);
        assert_eq!(
            engine_message.engine_torque_mode,
            Some(EngineTorqueMode::NoRequest)
        );
        assert_eq!(engine_message.driver_demand, Some(109));
        assert_eq!(engine_message.actual_engine, Some(0));
        assert_eq!(engine_message.rpm, Some(0));
        assert_eq!(engine_message.source_addr, Some(0));
        assert_eq!(
            engine_message.starter_mode,
            Some(EngineStarterMode::StartNotRequested)
        );
    }

    #[test]
    fn electronic_engine_controller_1_message_2() {
        let engine_message = ElectronicEngineController1Message::from_pdu(&[
            0xF3, 0x91, 0x91, 0xAA, 0x18, 0x00, 0xF3, 0xFF,
        ]);
        assert_eq!(
            engine_message.engine_torque_mode,
            Some(EngineTorqueMode::PTOGovernor)
        );
        assert_eq!(engine_message.driver_demand, Some(20));
        assert_eq!(engine_message.actual_engine, Some(20));
        assert_eq!(engine_message.rpm, Some(789));
        assert_eq!(engine_message.source_addr, Some(0));
        assert_eq!(
            engine_message.starter_mode,
            Some(EngineStarterMode::StartFinished)
        );
    }

    #[test]
    fn electronic_engine_controller_1_message_3() {
        let engine_message = ElectronicEngineController1Message::from_pdu(&[
            0xFF, 0x91, 0x91, 0xAA, 0x18, 0x00, 0xFF, 0xFF,
        ]);
        assert_eq!(engine_message.engine_torque_mode, None);
        assert_eq!(engine_message.driver_demand, Some(20));
        assert_eq!(engine_message.actual_engine, Some(20));
        assert_eq!(engine_message.rpm, Some(789));
        assert_eq!(engine_message.source_addr, Some(0));
        assert_eq!(engine_message.starter_mode, None);
    }

    #[test]
    fn electronic_engine_controller_1_message_4() {
        let engine_message = ElectronicEngineController1Message::from_pdu(&[
            0xFF, 0x00, 0x7D, 0x00, 0x00, 0x32, 0xFF, 0xFF,
        ]);
        assert_eq!(engine_message.engine_torque_mode, None);
        assert_eq!(engine_message.driver_demand, Some(-125));
        assert_eq!(engine_message.actual_engine, Some(0));
        assert_eq!(engine_message.rpm, Some(0));
        assert_eq!(engine_message.source_addr, Some(0x32));
        assert_eq!(engine_message.starter_mode, None);
    }

    #[test]
    fn electronic_engine_controller_1_message_5() {
        let engine_message = ElectronicEngineController1Message::from_pdu(&[
            0xFF, 0xAC, 0x7D, 0x00, 0x00, 0x32, 0x00, 0x00,
        ]);
        assert_eq!(engine_message.engine_torque_mode, None);
        assert_eq!(engine_message.driver_demand, Some(47));
        assert_eq!(engine_message.actual_engine, Some(0));
        assert_eq!(engine_message.rpm, Some(0));
        assert_eq!(engine_message.source_addr, Some(0x32));
        assert_eq!(
            engine_message.starter_mode,
            Some(EngineStarterMode::StartNotRequested)
        );
    }

    #[test]
    fn electronic_engine_controller_1_message_6() {
        let engine_message_encoded = ElectronicEngineController1Message {
            engine_torque_mode: Some(EngineTorqueMode::HighSpeedGovernor),
            driver_demand: Some(93),
            actual_engine: Some(-30),
            rpm: Some(2156),
            source_addr: Some(21),
            starter_mode: Some(EngineStarterMode::StarterInhibitedOverHeat),
        }
        .to_pdu();
        // Reserved upper nibbles must be set to 1
        assert_eq!(engine_message_encoded[0] & 0xF0, 0xF0);
        assert_eq!(engine_message_encoded[6] & 0xF0, 0xF0);

        let engine_message_decoded =
            ElectronicEngineController1Message::from_pdu(&engine_message_encoded);

        assert_eq!(
            engine_message_decoded.engine_torque_mode,
            Some(EngineTorqueMode::HighSpeedGovernor)
        );
        assert_eq!(engine_message_decoded.driver_demand, Some(93));
        assert_eq!(engine_message_decoded.actual_engine, Some(-30));
        assert_eq!(engine_message_decoded.rpm, Some(2156));
        assert_eq!(engine_message_decoded.source_addr, Some(21));
        assert_eq!(
            engine_message_decoded.starter_mode,
            Some(EngineStarterMode::StarterInhibitedOverHeat)
        );
    }

    #[test]
    fn electronic_engine_controller_2_message_1() {
        // SPN 91 Accelerator Pedal Position 1: 0.4%/bit -> 125 raw = 50%
        let msg = ElectronicEngineController2Message {
            accelerator_pedal1_low_idle_switch: Some(false),
            accelerator_pedal_kickdown_switch: Some(true),
            road_speed_limit_status: Some(false),
            accelerator_pedal_position1: Some(50),
            percent_load_at_current_speed: Some(80),
            remote_accelerator_pedal_position: Some(20),
        };
        let pdu = msg.to_pdu();
        assert_eq!(pdu[0] & 0xC0, 0xC0);
        assert_eq!(pdu[1], 125);
        let decoded = ElectronicEngineController2Message::from_pdu(&pdu);
        assert_eq!(decoded.accelerator_pedal1_low_idle_switch, Some(false));
        assert_eq!(decoded.accelerator_pedal_kickdown_switch, Some(true));
        assert_eq!(decoded.road_speed_limit_status, Some(false));
        assert_eq!(decoded.accelerator_pedal_position1, Some(50));
        assert_eq!(decoded.percent_load_at_current_speed, Some(80));
        assert_eq!(decoded.remote_accelerator_pedal_position, Some(20));
    }

    #[test]
    fn electronic_engine_controller_3_message_1() {
        let engine_message = ElectronicEngineController3Message::from_pdu(&[
            0xFF, 0x00, 0x00, 0xC0, 0x5D, 0x40, 0x00, 0x00,
        ]);

        assert_eq!(engine_message.nominal_friction_percent_torque, None);
        assert_eq!(engine_message.engines_desired_operating_speed, Some(0));
        assert_eq!(
            engine_message.engines_desired_operating_speed_asymmetry_adjustment,
            Some(192)
        );
    }

    #[test]
    fn electronic_engine_controller_3_message_2() {
        let engine_message_encoded = ElectronicEngineController3Message {
            nominal_friction_percent_torque: Some(-15),
            engines_desired_operating_speed: Some(3632),
            engines_desired_operating_speed_asymmetry_adjustment: Some(23),
        }
        .to_pdu();
        let engine_message_decoded =
            ElectronicEngineController3Message::from_pdu(&engine_message_encoded);

        assert_eq!(
            engine_message_decoded.nominal_friction_percent_torque,
            Some(-15)
        );
        assert_eq!(
            engine_message_decoded.engines_desired_operating_speed,
            Some(3632)
        );
        assert_eq!(
            engine_message_decoded.engines_desired_operating_speed_asymmetry_adjustment,
            Some(23)
        );
    }

    #[test]
    fn torque_speed_control_1_message_1() {
        let torque_speed =
            TorqueSpeedControl1Message::from_pdu(&[0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);

        assert_eq!(
            torque_speed.override_control_mode,
            OverrideControlMode::OverrideDisabled
        );
        assert_eq!(
            torque_speed.speed_control_condition,
            RequestedSpeedControlCondition::TransientOptimizedDriveLineDisengaged
        );
        assert_eq!(
            torque_speed.control_mode_priority,
            OverrideControlModePriority::HighestPriority
        );
        assert_eq!(torque_speed.speed, Some(0));
        assert_eq!(torque_speed.torque, Some(-125));
    }

    #[test]
    fn torque_speed_control_1_message_2() {
        let torque_speed_encoded = TorqueSpeedControl1Message {
            override_control_mode: OverrideControlMode::SpeedControl,
            speed_control_condition:
                RequestedSpeedControlCondition::StabilityOptimizedDriveLineEngaged1,
            control_mode_priority: OverrideControlModePriority::MediumPriority,
            speed: Some(1234),
            torque: Some(56),
        }
        .to_pdu();
        let torque_speed_decoded = TorqueSpeedControl1Message::from_pdu(&torque_speed_encoded);

        assert_eq!(
            torque_speed_decoded.override_control_mode,
            OverrideControlMode::SpeedControl
        );
        assert_eq!(
            torque_speed_decoded.speed_control_condition,
            RequestedSpeedControlCondition::StabilityOptimizedDriveLineEngaged1
        );
        assert_eq!(
            torque_speed_decoded.control_mode_priority,
            OverrideControlModePriority::MediumPriority
        );
        assert_eq!(torque_speed_decoded.speed, Some(1234));
        assert_eq!(torque_speed_decoded.torque, Some(56));
    }

    #[test]
    fn torque_speed_control_1_message_3() {
        let torque_speed_encoded = TorqueSpeedControl1Message {
            override_control_mode: OverrideControlMode::SpeedTorqueLimitControl,
            speed_control_condition:
                RequestedSpeedControlCondition::StabilityOptimizedDriveLineEngaged1,
            control_mode_priority: OverrideControlModePriority::MediumPriority,
            speed: None,
            torque: None,
        }
        .to_pdu();
        let torque_speed_decoded = TorqueSpeedControl1Message::from_pdu(&torque_speed_encoded);

        assert_eq!(
            torque_speed_decoded.override_control_mode,
            OverrideControlMode::SpeedTorqueLimitControl
        );
        assert_eq!(
            torque_speed_decoded.speed_control_condition,
            RequestedSpeedControlCondition::StabilityOptimizedDriveLineEngaged1
        );
        assert_eq!(
            torque_speed_decoded.control_mode_priority,
            OverrideControlModePriority::MediumPriority
        );
        assert_eq!(torque_speed_decoded.speed, None);
        assert_eq!(torque_speed_decoded.torque, None);
    }

    #[test]
    fn ambient_conditions_message_1() {
        let engine_temperature =
            AmbientConditionsMessage::from_pdu(&[0xC0, 0xFF, 0xFF, 0xFF, 0xFF, 0x35, 0xFF, 0xFF]);

        assert_eq!(engine_temperature.barometric_pressure, Some(96));
        assert_eq!(engine_temperature.cab_interior_temperature, None);
        assert_eq!(engine_temperature.ambient_air_temperature, None);
        assert_eq!(engine_temperature.air_inlet_temperature, Some(13));
        assert_eq!(engine_temperature.road_surface_temperature, None);
    }

    #[test]
    fn engine_fluid_level_pressure_1_message_1() {
        let engine_fluid_level_pressure = EngineFluidLevelPressure1Message::from_pdu(&[
            0x1A, 0xFF, 0xFF, 0x01, 0xFF, 0xFF, 0x00, 0x00,
        ]);

        assert_eq!(
            engine_fluid_level_pressure.fuel_delivery_pressure,
            Some(104)
        );
        assert_eq!(
            engine_fluid_level_pressure.extended_crankcase_blow_by_pressure,
            None
        );
        assert_eq!(engine_fluid_level_pressure.engine_oil_level, None);
        assert_eq!(engine_fluid_level_pressure.engine_oil_pressure, Some(4));
        assert_eq!(engine_fluid_level_pressure.crankcase_pressure, None);
        assert_eq!(engine_fluid_level_pressure.coolant_pressure, Some(0));
        assert_eq!(engine_fluid_level_pressure.coolant_level, Some(0));
    }

    #[test]
    fn fuel_consumption_message_1() {
        let fuel_consumption =
            FuelConsumptionMessage::from_pdu(&[0xFA, 0xD8, 0x02, 0x00, 0xFA, 0xD8, 0x02, 0x00]);

        assert_eq!(fuel_consumption.trip_fuel, Some(93309));
        assert_eq!(fuel_consumption.total_fuel_used, Some(93309));
    }

    #[test]
    fn fuel_consumption_message_2() {
        let fuel_consumption_encoded = FuelConsumptionMessage {
            trip_fuel: Some(1234),
            total_fuel_used: Some(56),
        }
        .to_pdu();
        let fuel_consumption_decoded = FuelConsumptionMessage::from_pdu(&fuel_consumption_encoded);

        assert_eq!(fuel_consumption_decoded.trip_fuel, Some(1234));
        assert_eq!(fuel_consumption_decoded.total_fuel_used, Some(56));
    }

    #[test]
    fn fan_drive_message_1() {
        let fan_drive_encoded = FanDriveMessage {
            estimated_percent_fan_speed: Some(50),
            fan_drive_state: Some(FanDriveState::ExcessiveHydraulicOilTemperature),
            fan_speed: Some(1000),
        }
        .to_pdu();

        let fan_drive_decoded = FanDriveMessage::from_pdu(&fan_drive_encoded);

        assert_eq!(fan_drive_decoded.estimated_percent_fan_speed, Some(50));
        assert_eq!(
            fan_drive_decoded.fan_drive_state,
            Some(FanDriveState::ExcessiveHydraulicOilTemperature)
        );
        assert_eq!(fan_drive_decoded.fan_speed, Some(1000));
    }

    #[test]
    fn fan_drive_message_2() {
        let fan_drive_encoded = FanDriveMessage {
            estimated_percent_fan_speed: None,
            fan_drive_state: None,
            fan_speed: None,
        }
        .to_pdu();

        let fan_drive_decoded = FanDriveMessage::from_pdu(&fan_drive_encoded);

        assert_eq!(fan_drive_decoded.estimated_percent_fan_speed, None);
        assert_eq!(fan_drive_decoded.fan_drive_state, None);
        assert_eq!(fan_drive_decoded.fan_speed, None);
    }

    #[test]
    fn shutdown_message_1() {
        let shutdown = ShutdownMessage::from_pdu(&[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);

        assert_eq!(shutdown.idle_shutdown_has_shutdown_engine, Some(false));
        assert_eq!(shutdown.idle_shutdown_driver_alert_mode, Some(false));
        assert_eq!(shutdown.idle_shutdown_timer_override, Some(false));
        assert_eq!(shutdown.idle_shutdown_timer_state, Some(false));
        assert_eq!(shutdown.idle_shutdown_timer_function, Some(false));
        assert_eq!(shutdown.ac_high_pressure_fan_switch, Some(false));
        assert_eq!(shutdown.refrigerant_low_pressure_switch, Some(false));
        assert_eq!(shutdown.refrigerant_high_pressure_switch, Some(false));
        assert_eq!(shutdown.wait_to_start_lamp, Some(false));
        assert_eq!(
            shutdown.engine_protection_system_has_shutdown_engine,
            Some(false)
        );
        assert_eq!(
            shutdown.engine_protection_system_approaching_shutdown,
            Some(false)
        );
        assert_eq!(
            shutdown.engine_protection_system_timer_override,
            Some(false)
        );
        assert_eq!(shutdown.engine_protection_system_timer_state, Some(false));
        assert_eq!(shutdown.engine_protection_system_configuration, Some(false));
    }

    #[test]
    fn engine_temperature_1_message_1() {
        let engine_temperature =
            EngineTemperature1Message::from_pdu(&[0x42, 0x3B, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);

        assert_eq!(engine_temperature.engine_coolant_temperature, Some(26));
        assert_eq!(engine_temperature.fuel_temperature, Some(19));
        assert_eq!(engine_temperature.engine_oil_temperature, None);
        assert_eq!(engine_temperature.turbo_oil_temperature, None);
        assert_eq!(engine_temperature.engine_intercooler_temperature, None);
        assert_eq!(
            engine_temperature.engine_intercooler_thermostat_opening,
            None
        );
    }

    #[test]
    fn inlet_exhaust_conditions_1_message_1() {
        let inlet_exhaust_conditions = InletExhaustConditions1Message::from_pdu(&[
            0xD4, 0x30, 0x3E, 0x32, 0x41, 0x0B, 0x0A, 0x00,
        ]);

        assert_eq!(
            inlet_exhaust_conditions.particulate_trap_inlet_pressure,
            Some(106)
        );
        assert_eq!(inlet_exhaust_conditions.boost_pressure, Some(96));
        assert_eq!(
            inlet_exhaust_conditions.intake_manifold_temperature,
            Some(22)
        );
        assert_eq!(inlet_exhaust_conditions.air_inlet_pressure, Some(100));
        assert_eq!(
            inlet_exhaust_conditions.air_filter_differential_pressure,
            Some(3)
        );
        assert_eq!(inlet_exhaust_conditions.exhaust_gas_temperature, Some(-192));
        assert_eq!(
            inlet_exhaust_conditions.coolant_filter_differential_pressure,
            Some(0)
        );
    }

    #[test]
    fn electronic_brake_controller_1_message_1() {
        let brake_message_encoded = ElectronicBrakeController1Message {
            asr_engine_control_active: Some(false),
            asr_brake_control_active: Some(true),
            abs_active: Some(false),
            ebs_brake_switch: Some(true),
            brake_pedal_position: Some(2),
            abs_off_road_switch: Some(false),
            asr_off_road_switch: Some(false),
            asr_hill_holder_switch: Some(true),
            traction_control_override_switch: Some(true),
            accelerator_interlock_switch: Some(true),
            engine_derate_switch: Some(false),
            auxiliary_engine_shutdown_switch: Some(true),
            remote_accelerator_enable_switch: Some(false),
            engine_retarder_selection: Some(64),
            abs_fully_operational: Some(false),
            ebs_red_warning_signal: Some(false),
            abs_ebs_amber_warning_signal: Some(true),
            atc_asr_information_signal: Some(false),
            source_address: Some(0),
            trailer_abs_status: Some(false),
            tractor_mounted_trailer_abs_warning_signal: Some(true),
        }
        .to_pdu();

        let brake_message_decoded =
            ElectronicBrakeController1Message::from_pdu(&brake_message_encoded);

        assert_eq!(brake_message_decoded.asr_engine_control_active, Some(false));
        assert_eq!(brake_message_decoded.asr_brake_control_active, Some(true));
        assert_eq!(brake_message_decoded.abs_active, Some(false));
        assert_eq!(brake_message_decoded.ebs_brake_switch, Some(true));
        assert_eq!(brake_message_decoded.brake_pedal_position, Some(2));
        assert_eq!(brake_message_decoded.abs_off_road_switch, Some(false));
        assert_eq!(brake_message_decoded.asr_off_road_switch, Some(false));
        assert_eq!(brake_message_decoded.asr_hill_holder_switch, Some(true));
        assert_eq!(
            brake_message_decoded.traction_control_override_switch,
            Some(true)
        );
        assert_eq!(
            brake_message_decoded.accelerator_interlock_switch,
            Some(true)
        );
        assert_eq!(brake_message_decoded.engine_derate_switch, Some(false));
        assert_eq!(
            brake_message_decoded.auxiliary_engine_shutdown_switch,
            Some(true)
        );
        assert_eq!(
            brake_message_decoded.remote_accelerator_enable_switch,
            Some(false)
        );
        assert_eq!(brake_message_decoded.engine_retarder_selection, Some(64));
        assert_eq!(brake_message_decoded.abs_fully_operational, Some(false));
        assert_eq!(brake_message_decoded.ebs_red_warning_signal, Some(false));
        assert_eq!(
            brake_message_decoded.abs_ebs_amber_warning_signal,
            Some(true)
        );
        assert_eq!(
            brake_message_decoded.atc_asr_information_signal,
            Some(false)
        );
        assert_eq!(brake_message_decoded.source_address, Some(0));
        assert_eq!(brake_message_decoded.trailer_abs_status, Some(false));
        assert_eq!(
            brake_message_decoded.tractor_mounted_trailer_abs_warning_signal,
            Some(true)
        );
    }

    #[test]
    fn electronic_brake_controller_1_message_2() {
        let brake_message_encoded = ElectronicBrakeController1Message {
            asr_engine_control_active: None,
            asr_brake_control_active: None,
            abs_active: None,
            ebs_brake_switch: None,
            brake_pedal_position: None,
            abs_off_road_switch: None,
            asr_off_road_switch: None,
            asr_hill_holder_switch: None,
            traction_control_override_switch: None,
            accelerator_interlock_switch: None,
            engine_derate_switch: None,
            auxiliary_engine_shutdown_switch: Some(true),
            remote_accelerator_enable_switch: None,
            engine_retarder_selection: None,
            abs_fully_operational: None,
            ebs_red_warning_signal: None,
            abs_ebs_amber_warning_signal: None,
            atc_asr_information_signal: None,
            source_address: None,
            trailer_abs_status: None,
            tractor_mounted_trailer_abs_warning_signal: None,
        }
        .to_pdu();

        let brake_message_decoded =
            ElectronicBrakeController1Message::from_pdu(&brake_message_encoded);

        assert_eq!(brake_message_decoded.asr_engine_control_active, None);
        assert_eq!(brake_message_decoded.asr_brake_control_active, None);
        assert_eq!(brake_message_decoded.abs_active, None);
        assert_eq!(brake_message_decoded.ebs_brake_switch, None);
        assert_eq!(brake_message_decoded.brake_pedal_position, None);
        assert_eq!(brake_message_decoded.abs_off_road_switch, None);
        assert_eq!(brake_message_decoded.asr_off_road_switch, None);
        assert_eq!(brake_message_decoded.asr_hill_holder_switch, None);
        assert_eq!(brake_message_decoded.traction_control_override_switch, None);
        assert_eq!(brake_message_decoded.accelerator_interlock_switch, None);
        assert_eq!(brake_message_decoded.engine_derate_switch, None);
        assert_eq!(
            brake_message_decoded.auxiliary_engine_shutdown_switch,
            Some(true)
        );
        assert_eq!(brake_message_decoded.remote_accelerator_enable_switch, None);
        assert_eq!(brake_message_decoded.engine_retarder_selection, None);
        assert_eq!(brake_message_decoded.abs_fully_operational, None);
        assert_eq!(brake_message_decoded.ebs_red_warning_signal, None);
        assert_eq!(brake_message_decoded.abs_ebs_amber_warning_signal, None);
        assert_eq!(brake_message_decoded.atc_asr_information_signal, None);
        assert_eq!(brake_message_decoded.source_address, None);
        assert_eq!(brake_message_decoded.trailer_abs_status, None);
        assert_eq!(
            brake_message_decoded.tractor_mounted_trailer_abs_warning_signal,
            None
        );
    }

    #[test]
    fn vehicle_electrical_power_message_1() {
        let electrical_power = VehicleElectricalPowerMessage::from_pdu(&[
            0xFF, 0xFF, 0xFF, 0xFF, 0xE3, 0x01, 0xE7, 0x01,
        ]);

        assert_eq!(electrical_power.net_battery_current, None);
        assert_eq!(electrical_power.alternator_current, None);
        assert_eq!(electrical_power.alternator_potential, None);
        assert_eq!(electrical_power.electrical_potential, Some(24));
        assert_eq!(electrical_power.battery_potential, Some(24));
    }

    #[test]
    fn vehicle_electrical_power_message_2() {
        let electrical_power_message_encoded = VehicleElectricalPowerMessage {
            net_battery_current: Some(-16),
            alternator_current: Some(5),
            alternator_potential: Some(235),
            electrical_potential: Some(1731),
            battery_potential: Some(947),
        }
        .to_pdu();
        let electrical_power_message_decoded =
            VehicleElectricalPowerMessage::from_pdu(&electrical_power_message_encoded);

        assert_eq!(
            electrical_power_message_decoded.net_battery_current,
            Some(-16)
        );
        assert_eq!(electrical_power_message_decoded.alternator_current, Some(5));
        assert_eq!(
            electrical_power_message_decoded.alternator_potential,
            Some(235)
        );
        assert_eq!(
            electrical_power_message_decoded.electrical_potential,
            Some(1731)
        );
        assert_eq!(
            electrical_power_message_decoded.battery_potential,
            Some(947)
        );
    }

    #[test]
    fn engine_fluid_level_pressure_2_message_1() {
        let engine_fluid = EngineFluidLevelPressure2Message::from_pdu(&[
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ]);

        assert_eq!(engine_fluid.injection_control_pressure, Some(0));
        assert_eq!(engine_fluid.injector_metering_rail1_pressure, Some(0));
        assert_eq!(engine_fluid.injector_timing_rail1_pressure, Some(0));
        assert_eq!(engine_fluid.injector_metering_rail2_pressure, Some(0));
    }

    #[test]
    fn engine_fluid_level_pressure_2_message_2() {
        let engine_fluid_message_encoded = EngineFluidLevelPressure2Message {
            injection_control_pressure: Some(6),
            injector_metering_rail1_pressure: Some(81),
            injector_timing_rail1_pressure: None,
            injector_metering_rail2_pressure: Some(241),
        }
        .to_pdu();
        let engine_fluid_message_decoded =
            EngineFluidLevelPressure2Message::from_pdu(&engine_fluid_message_encoded);

        assert_eq!(
            engine_fluid_message_decoded.injection_control_pressure,
            Some(6)
        );
        assert_eq!(
            engine_fluid_message_decoded.injector_metering_rail1_pressure,
            Some(81)
        );
        assert_eq!(
            engine_fluid_message_decoded.injector_timing_rail1_pressure,
            None
        );
        assert_eq!(
            engine_fluid_message_decoded.injector_metering_rail2_pressure,
            Some(241)
        );
    }

    #[test]
    fn vehicle_position_not_available() {
        // All 0xFF = not available
        let msg = VehiclePositionMessage::from_pdu(&[0xFF; 8]);
        assert_eq!(msg.latitude, None);
        assert_eq!(msg.longitude, None);
    }

    #[test]
    fn vehicle_position_first_byte_0xff() {
        // First byte is 0xFF but the full 4-byte field is NOT all-0xFF,
        // so this should be treated as a valid value, not "not available"
        let pdu = [0xFF, 0x00, 0x00, 0x00, 0xFF, 0x00, 0x00, 0x00];
        let msg = VehiclePositionMessage::from_pdu(&pdu);
        assert!(msg.latitude.is_some());
        assert!(msg.longitude.is_some());
    }

    #[test]
    fn vehicle_position_roundtrip() {
        let msg = VehiclePositionMessage {
            latitude: Some(52.367_6),
            longitude: Some(4.904_1),
        };
        let encoded = msg.to_pdu();
        // (52.3676 + 210.0) * 1e7 = 2_623_676_000 (u32, exceeds i32::MAX)
        assert_eq!(
            u32::from_le_bytes([encoded[0], encoded[1], encoded[2], encoded[3]]),
            2_623_676_000
        );
        assert_eq!(
            u32::from_le_bytes([encoded[4], encoded[5], encoded[6], encoded[7]]),
            2_149_041_000
        );
        let decoded = VehiclePositionMessage::from_pdu(&encoded);
        assert!((decoded.latitude.expect("latitude should decode") - 52.367_6).abs() < 1e-6);
        assert!((decoded.longitude.expect("longitude should decode") - 4.904_1).abs() < 1e-6);
    }

    #[test]
    fn vehicle_position_negative_and_zero() {
        // Equator / Prime Meridian: 0.0 deg -> raw 2_100_000_000
        let zero = VehiclePositionMessage {
            latitude: Some(0.0),
            longitude: Some(0.0),
        };
        let zero_pdu = zero.to_pdu();
        assert_eq!(
            u32::from_le_bytes([zero_pdu[0], zero_pdu[1], zero_pdu[2], zero_pdu[3]]),
            2_100_000_000
        );

        // Southern / Western hemisphere
        let neg = VehiclePositionMessage {
            latitude: Some(-33.868_8),
            longitude: Some(-122.419_4),
        };
        let decoded = VehiclePositionMessage::from_pdu(&neg.to_pdu());
        assert!((decoded.latitude.expect("latitude should decode") - (-33.868_8)).abs() < 1e-6);
        assert!((decoded.longitude.expect("longitude should decode") - (-122.419_4)).abs() < 1e-6);
    }

    #[test]
    fn vehicle_position_none_roundtrip() {
        let msg = VehiclePositionMessage {
            latitude: None,
            longitude: None,
        };
        let encoded = msg.to_pdu();
        assert_eq!(encoded, [0xFF; 8]);
        let decoded = VehiclePositionMessage::from_pdu(&encoded);
        assert_eq!(decoded.latitude, None);
        assert_eq!(decoded.longitude, None);
    }

    #[test]
    fn fuel_economy_not_available() {
        let msg = FuelEconomyMessage::from_pdu(&[0xFF; 8]);
        assert_eq!(msg.fuel_rate, None);
        assert_eq!(msg.instantaneous_fuel_economy, None);
        assert_eq!(msg.average_fuel_economy, None);
        assert_eq!(msg.throttle_position, None);
    }

    #[test]
    fn fuel_economy_first_byte_0xff() {
        // First byte of each 2-byte field is 0xFF but second is not,
        // so these should be treated as valid values
        let pdu = [0xFF, 0x00, 0xFF, 0x00, 0xFF, 0x00, 0x50, 0xFF];
        let msg = FuelEconomyMessage::from_pdu(&pdu);
        assert!(msg.fuel_rate.is_some());
        assert!(msg.instantaneous_fuel_economy.is_some());
        assert!(msg.average_fuel_economy.is_some());
    }

    #[test]
    fn fuel_economy_roundtrip() {
        let msg = FuelEconomyMessage {
            fuel_rate: Some(25.5),
            instantaneous_fuel_economy: Some(4.25),
            average_fuel_economy: Some(3.75),
            throttle_position: Some(60),
        };
        let decoded = FuelEconomyMessage::from_pdu(&msg.to_pdu());
        assert!((decoded.fuel_rate.expect("fuel_rate") - 25.5).abs() < 0.05);
        assert!((decoded.instantaneous_fuel_economy.expect("inst_fe") - 4.25).abs() < 0.01);
        assert!((decoded.average_fuel_economy.expect("avg_fe") - 3.75).abs() < 0.01);
        assert_eq!(decoded.throttle_position, Some(60));
    }

    #[test]
    fn reset_message_roundtrip() {
        let msg = ResetMessage {
            trip_group_1: Some(true),
            trip_group_2_proprietary: Some(false),
            service_component_identification: Some(42),
            engine_build_hours_reset: Some(true),
            steering_straight_ahead_position_reset: Some(false),
            engine_spark_plug_secondary_voltage_tracking_reset: Some(true),
            engine_ignition_control_maintenance_hours_reset: Some(false),
            bin_lift_count_reset: Some(true),
            tire_configuration_information: Some(false),
            tire_sensor_information: Some(true),
        };
        let pdu = msg.to_pdu();
        let msg2 = ResetMessage::from_pdu(&pdu);
        assert_eq!(msg.trip_group_1, msg2.trip_group_1);
        assert_eq!(msg.trip_group_2_proprietary, msg2.trip_group_2_proprietary);
        assert_eq!(
            msg.service_component_identification,
            msg2.service_component_identification
        );
        assert_eq!(msg.engine_build_hours_reset, msg2.engine_build_hours_reset);
        assert_eq!(
            msg.steering_straight_ahead_position_reset,
            msg2.steering_straight_ahead_position_reset
        );
        assert_eq!(
            msg.engine_spark_plug_secondary_voltage_tracking_reset,
            msg2.engine_spark_plug_secondary_voltage_tracking_reset
        );
        assert_eq!(
            msg.engine_ignition_control_maintenance_hours_reset,
            msg2.engine_ignition_control_maintenance_hours_reset
        );
        assert_eq!(msg.bin_lift_count_reset, msg2.bin_lift_count_reset);
        assert_eq!(
            msg.tire_configuration_information,
            msg2.tire_configuration_information
        );
        assert_eq!(msg.tire_sensor_information, msg2.tire_sensor_information);
    }

    #[test]
    fn acknowledgment_message_roundtrip() {
        let msg = AcknowledgmentMessage {
            control_byte: Some(AcknowledgmentType::Negative),
            group_function_value: 0x80,
            address_acknowledged: 0x28,
            pgn: crate::pgn::PGN::Tachograph,
        };
        let pdu = msg.to_pdu();
        assert_eq!(pdu[4], 0x28);
        let msg2 = AcknowledgmentMessage::from_pdu(&pdu);
        assert_eq!(msg.control_byte, msg2.control_byte);
        assert_eq!(msg.group_function_value, msg2.group_function_value);
        assert_eq!(msg.address_acknowledged, msg2.address_acknowledged);
        assert_eq!(msg.pgn, msg2.pgn);
    }

    #[test]
    fn packet_1cdeee17_roundtrip() {
        // 1CDEEE17#FCFFFFFFFFFFFFFF
        // PGN: 56832 (Reset)
        let data = [0xFC, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF];
        let msg = ResetMessage::from_pdu(&data);
        let encoded = msg.to_pdu();
        assert_eq!(data, encoded);
    }

    #[test]
    fn packet_1ce8ffee_roundtrip() {
        // 1CE8FFEE#00FFFFFFFF00DE00
        // PGN: 59392 (Acknowledgment Message)
        let data = [0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0x00, 0xDE, 0x00];
        let msg = AcknowledgmentMessage::from_pdu(&data);
        let encoded = msg.to_pdu();
        assert_eq!(data, encoded);
    }

    #[test]
    fn time_date_lengths_and_clamping() {
        // 6-byte PDU without local offsets
        let td6 = TimeDate::from_pdu(&[40, 30, 14, 12, 100, 41]);
        assert_eq!(td6.year, 2026);
        assert_eq!(td6.month, 12);
        assert_eq!(td6.day, 25);
        assert_eq!(td6.hour, 14);
        assert_eq!(td6.minute, 30);
        assert_eq!(td6.second, 10);
        assert_eq!(td6.local_minute_offset, None);
        assert_eq!(td6.local_hour_offset, None);

        // 7-byte PDU with minute offset only (0x7D = 125 -> 0 min)
        let td7 = TimeDate::from_pdu(&[40, 30, 14, 12, 100, 41, 0x7D]);
        assert_eq!(td7.local_minute_offset, Some(0));
        assert_eq!(td7.local_hour_offset, None);

        // 8-byte PDU with both offsets (+1h, +30m)
        let td8 = TimeDate {
            year: 2026,
            month: 12,
            day: 26,
            hour: 11,
            minute: 15,
            second: 30,
            local_minute_offset: Some(30),
            local_hour_offset: Some(1),
        };
        assert_eq!(TimeDate::from_pdu(&td8.to_pdu()), td8);

        // Year clamping below 1985 and above 2235 must not underflow/wrap
        let early = TimeDate {
            year: 1900,
            month: 1,
            day: 1,
            hour: 0,
            minute: 0,
            second: 0,
            local_minute_offset: None,
            local_hour_offset: None,
        };
        assert_eq!(TimeDate::from_pdu(&early.to_pdu()).year, 1985);

        let late = TimeDate {
            year: 3000,
            ..early
        };
        assert_eq!(TimeDate::from_pdu(&late.to_pdu()).year, 2235);
    }

    #[cfg(feature = "chrono")]
    #[test]
    fn time_date_chrono_roundtrip() {
        let td = TimeDate {
            year: 2026,
            month: 12,
            day: 26,
            hour: 11,
            minute: 14,
            second: 45,
            local_minute_offset: None,
            local_hour_offset: None,
        };
        let dt = td
            .as_date_time()
            .single()
            .expect("valid UTC date/time should convert");
        assert_eq!(TimeDate::from_date_time(&dt), td);
    }

    #[test]
    fn vehicle_distance_roundtrip_and_na() {
        let msg = VehicleDistanceMessage {
            trip_distance: Some(1_250),
            total_vehicle_distance: Some(450_000),
        };
        let decoded = VehicleDistanceMessage::from_pdu(&msg.to_pdu());
        assert_eq!(decoded.trip_distance, Some(1_250));
        assert_eq!(decoded.total_vehicle_distance, Some(450_000));

        let na = VehicleDistanceMessage::from_pdu(&[0xFF; 8]);
        assert_eq!(na.trip_distance, None);
        assert_eq!(na.total_vehicle_distance, None);
    }

    #[test]
    fn ecu_history_roundtrip_and_na() {
        let msg = ECUHistoryMessage {
            total_ecu_distance: Some(850_000),
            total_ecu_run_time: Some(12_345),
        };
        let decoded = ECUHistoryMessage::from_pdu(&msg.to_pdu());
        assert_eq!(decoded.total_ecu_distance, Some(850_000));
        assert_eq!(decoded.total_ecu_run_time, Some(12_345));

        let na = ECUHistoryMessage::from_pdu(&[0xFF; 8]);
        assert_eq!(na.total_ecu_distance, None);
        assert_eq!(na.total_ecu_run_time, None);
    }

    #[test]
    fn high_resolution_vehicle_distance_large_roundtrip() {
        // Test > u32::MAX meters (5 billion meters = 5,000,000 km)
        let msg = HighResolutionVehicleDistanceMessage {
            total_vehicle_distance_m: Some(5_000_000_000),
            trip_distance_m: Some(125_000),
        };
        let decoded = HighResolutionVehicleDistanceMessage::from_pdu(&msg.to_pdu());
        assert_eq!(decoded.total_vehicle_distance_m, Some(5_000_000_000));
        assert_eq!(decoded.trip_distance_m, Some(125_000));

        let na = HighResolutionVehicleDistanceMessage::from_pdu(&[0xFF; 8]);
        assert_eq!(na.total_vehicle_distance_m, None);
        assert_eq!(na.trip_distance_m, None);
    }

    #[test]
    fn tachograph_full_roundtrip_and_enum_states() {
        let msg = TachographMessage {
            driver1_working_state: Some(DriverWorkingState::Drive),
            driver2_working_state: Some(DriverWorkingState::RestSleeping),
            vehicle_motion: Some(true),
            driver1_time_states: Some(DriverTimeRelatedStates::Limit1_15minBefore4_5h),
            driver1_card_present: Some(true),
            vehicle_overspeed: Some(false),
            driver2_time_states: Some(DriverTimeRelatedStates::NormalNoLimits),
            driver2_card_present: Some(false),
            system_event: Some(false),
            handling_information: Some(true),
            tachograph_performance: Some(false),
            direction_indicator: Some(true),
            tachograph_output_shaft_speed: Some(1_500),
            tachograph_vehicle_speed: Some(85),
        };
        let pdu = msg.to_pdu();
        // Byte 3 bits 6..7 reserved must be 11
        assert_eq!(pdu[2] & 0xC0, 0xC0);

        let decoded = TachographMessage::from_pdu(&pdu);
        assert_eq!(
            decoded.driver1_working_state,
            Some(DriverWorkingState::Drive)
        );
        assert_eq!(
            decoded.driver2_working_state,
            Some(DriverWorkingState::RestSleeping)
        );
        assert_eq!(decoded.vehicle_motion, Some(true));
        assert_eq!(
            decoded.driver1_time_states,
            Some(DriverTimeRelatedStates::Limit1_15minBefore4_5h)
        );
        assert_eq!(decoded.driver1_card_present, Some(true));
        assert_eq!(decoded.vehicle_overspeed, Some(false));
        assert_eq!(
            decoded.driver2_time_states,
            Some(DriverTimeRelatedStates::NormalNoLimits)
        );
        assert_eq!(decoded.driver2_card_present, Some(false));
        assert_eq!(decoded.system_event, Some(false));
        assert_eq!(decoded.handling_information, Some(true));
        assert_eq!(decoded.tachograph_performance, Some(false));
        assert_eq!(decoded.direction_indicator, Some(true));
        assert_eq!(decoded.tachograph_output_shaft_speed, Some(1_500));
        assert_eq!(decoded.tachograph_vehicle_speed, Some(85));

        // Reserved / error / N/A enum values decode to None
        assert_eq!(DriverWorkingState::from_value(0b100), None);
        assert_eq!(DriverWorkingState::from_value(0b110), None);
        assert_eq!(DriverWorkingState::from_value(0b111), None);
        assert_eq!(DriverTimeRelatedStates::from_value(0b0111), None);
        assert_eq!(DriverTimeRelatedStates::from_value(0b1110), None);
        assert_eq!(DriverTimeRelatedStates::from_value(0b1111), None);
    }

    #[test]
    fn cab_illumination_and_tank_info_roundtrip() {
        let cab = CabIlluminationMessage {
            illumination_brightness_percent: Some(80),
        };
        let cab_pdu = cab.to_pdu();
        assert_eq!(&cab_pdu[1..], &[0xFF; 7]);
        assert_eq!(
            CabIlluminationMessage::from_pdu(&cab_pdu).illumination_brightness_percent,
            Some(80)
        );
        assert_eq!(
            CabIlluminationMessage::from_pdu(&[0xFF]).illumination_brightness_percent,
            None
        );

        let tank = TankInformation1Message {
            catalyst_tank_level: Some(64),
        };
        let tank_pdu = tank.to_pdu();
        assert_eq!(&tank_pdu[1..], &[0xFF; 7]);
        assert_eq!(
            TankInformation1Message::from_pdu(&tank_pdu).catalyst_tank_level,
            Some(64)
        );
        assert_eq!(
            TankInformation1Message::from_pdu(&[0xFF]).catalyst_tank_level,
            None
        );
    }

    #[test]
    fn pto_and_shutdown_roundtrip_with_reserved_bits() {
        let pto = PowerTakeoffInformationMessage {
            power_takeoff_oil_temperature: Some(150), // > 127 C
            power_takeoff_speed: Some(1_000),
            power_takeoff_set_speed: Some(1_200),
            pto_enable_switch: Some(true),
            remote_pto_preprogrammed_speed_control_switch: Some(false),
            remote_pto_variable_speed_control_switch: Some(true),
            pto_set_switch: Some(false),
            pto_coast_decelerate_switch: Some(false),
            pto_resume_switch: Some(true),
            pto_accelerate_switch: Some(false),
        };
        let pto_pdu = pto.to_pdu();
        assert_eq!(pto_pdu[5] & 0xC0, 0xC0);
        let pto_dec = PowerTakeoffInformationMessage::from_pdu(&pto_pdu);
        assert_eq!(pto_dec.power_takeoff_oil_temperature, Some(150));
        assert_eq!(pto_dec.power_takeoff_speed, Some(1_000));
        assert_eq!(pto_dec.power_takeoff_set_speed, Some(1_200));
        assert_eq!(pto_dec.pto_enable_switch, Some(true));
        assert_eq!(pto_dec.pto_resume_switch, Some(true));

        let sd = ShutdownMessage {
            idle_shutdown_has_shutdown_engine: Some(true),
            idle_shutdown_driver_alert_mode: Some(false),
            idle_shutdown_timer_override: Some(true),
            idle_shutdown_timer_state: Some(false),
            idle_shutdown_timer_function: Some(true),
            ac_high_pressure_fan_switch: Some(false),
            refrigerant_low_pressure_switch: Some(true),
            refrigerant_high_pressure_switch: Some(false),
            wait_to_start_lamp: Some(true),
            engine_protection_system_has_shutdown_engine: Some(false),
            engine_protection_system_approaching_shutdown: Some(true),
            engine_protection_system_timer_override: Some(false),
            engine_protection_system_timer_state: Some(true),
            engine_protection_system_configuration: Some(false),
        };
        let sd_pdu = sd.to_pdu();
        // Verify all reserved bits are set to 1
        assert_eq!(sd_pdu[1] & 0x3F, 0x3F);
        assert_eq!(sd_pdu[2] & 0xC0, 0xC0);
        assert_eq!(sd_pdu[3] & 0xFC, 0xFC);
        assert_eq!(sd_pdu[5] & 0x3F, 0x3F);
        let sd_dec = ShutdownMessage::from_pdu(&sd_pdu);
        assert_eq!(sd_dec.idle_shutdown_has_shutdown_engine, Some(true));
        assert_eq!(sd_dec.idle_shutdown_timer_function, Some(true));
        assert_eq!(sd_dec.wait_to_start_lamp, Some(true));
        assert_eq!(sd_dec.engine_protection_system_configuration, Some(false));
    }

    #[test]
    fn high_range_pressures_and_temperatures_roundtrip() {
        // High pressures (> 255 kPa) and positive crankcase pressure (> +6 kPa)
        let eflp1 = EngineFluidLevelPressure1Message {
            fuel_delivery_pressure: Some(720),
            extended_crankcase_blow_by_pressure: Some(10),
            engine_oil_level: Some(80),
            engine_oil_pressure: Some(480),
            crankcase_pressure: Some(120),
            coolant_pressure: Some(340),
            coolant_level: Some(92),
        };
        let eflp1_dec = EngineFluidLevelPressure1Message::from_pdu(&eflp1.to_pdu());
        assert_eq!(eflp1_dec.fuel_delivery_pressure, Some(720));
        assert_eq!(eflp1_dec.engine_oil_pressure, Some(480));
        assert_eq!(eflp1_dec.crankcase_pressure, Some(120));
        assert_eq!(eflp1_dec.coolant_pressure, Some(340));

        // High temperatures (> 127 C for 1-byte and > 751 C for 2-byte)
        let et1 = EngineTemperature1Message {
            engine_coolant_temperature: Some(145),
            fuel_temperature: Some(135),
            engine_oil_temperature: Some(900),
            turbo_oil_temperature: Some(1_100),
            engine_intercooler_temperature: Some(160),
            engine_intercooler_thermostat_opening: Some(50),
        };
        let et1_dec = EngineTemperature1Message::from_pdu(&et1.to_pdu());
        assert_eq!(et1_dec.engine_coolant_temperature, Some(145));
        assert_eq!(et1_dec.fuel_temperature, Some(135));
        assert_eq!(et1_dec.engine_oil_temperature, Some(900));
        assert_eq!(et1_dec.turbo_oil_temperature, Some(1_100));
        assert_eq!(et1_dec.engine_intercooler_temperature, Some(160));

        // Inlet/Exhaust with high exhaust temp (950 C), >255 kPa boost, and bytes 0 & 7
        let ic1 = InletExhaustConditions1Message {
            particulate_trap_inlet_pressure: Some(100),
            boost_pressure: Some(380),
            intake_manifold_temperature: Some(140),
            air_inlet_pressure: Some(320),
            air_filter_differential_pressure: Some(5),
            exhaust_gas_temperature: Some(950),
            coolant_filter_differential_pressure: Some(45),
        };
        let ic1_dec = InletExhaustConditions1Message::from_pdu(&ic1.to_pdu());
        assert_eq!(ic1_dec.particulate_trap_inlet_pressure, Some(100));
        assert_eq!(ic1_dec.boost_pressure, Some(380));
        assert_eq!(ic1_dec.intake_manifold_temperature, Some(140));
        assert_eq!(ic1_dec.air_inlet_pressure, Some(320));
        assert_eq!(ic1_dec.exhaust_gas_temperature, Some(950));
        assert_eq!(ic1_dec.coolant_filter_differential_pressure, Some(45));
    }

    #[test]
    #[should_panic(expected = "TimeDate::from_pdu requires at least 6 bytes")]
    fn time_date_short_pdu_panics() {
        let _ = TimeDate::from_pdu(&[0; 5]);
    }

    #[test]
    #[should_panic(
        expected = "ElectronicEngineController1Message::from_pdu requires at least 7 bytes"
    )]
    fn eec1_short_pdu_panics() {
        let _ = ElectronicEngineController1Message::from_pdu(&[0; 6]);
    }

    #[test]
    #[should_panic(expected = "InletExhaustConditions1Message::from_pdu requires at least 8 bytes")]
    fn ic1_short_pdu_panics() {
        let _ = InletExhaustConditions1Message::from_pdu(&[0; 7]);
    }

    #[test]
    #[should_panic(expected = "CabIlluminationMessage::from_pdu requires at least 1 byte")]
    fn cab_illumination_empty_pdu_panics() {
        let _ = CabIlluminationMessage::from_pdu(&[]);
    }

    #[test]
    fn ccvs_roundtrip_and_short_pdu() {
        let msg = CruiseControlVehicleSpeedMessage {
            two_speed_axle_switch: Some(false),
            parking_brake_switch: Some(true),
            cruise_control_pause_switch: Some(false),
            park_brake_release_inhibit_request: None,
            wheel_based_vehicle_speed: Some(85),
            cruise_control_active: Some(true),
            cruise_control_enable_switch: Some(true),
            brake_switch: Some(false),
            clutch_switch: Some(false),
            cruise_control_set_switch: Some(false),
            cruise_control_coast_switch: Some(false),
            cruise_control_resume_switch: Some(true),
            cruise_control_accelerate_switch: Some(false),
            cruise_control_set_speed: Some(90),
            pto_governor_state: Some(5),
            cruise_control_state: Some(CruiseControlState::Hold),
            engine_idle_increment_switch: Some(false),
            engine_idle_decrement_switch: Some(false),
            engine_test_mode_switch: None,
            engine_shutdown_override_switch: Some(false),
        };
        let pdu = msg.to_pdu();
        let decoded = CruiseControlVehicleSpeedMessage::try_from_pdu(&pdu).expect("valid CCVS PDU");
        assert_eq!(decoded, msg);

        assert_eq!(
            CruiseControlVehicleSpeedMessage::try_from_pdu(&[0xFF; 7]),
            Err(DecodeError::InvalidLength {
                expected: 8,
                actual: 7,
            })
        );
    }

    #[test]
    fn dash_display_roundtrip_and_short_pdu() {
        let msg = DashDisplayMessage {
            washer_fluid_level: Some(80),
            fuel_level_1: Some(64),
            fuel_filter_differential_pressure: Some(120),
            oil_filter_differential_pressure: Some(45),
            cargo_ambient_temperature: Some(18),
            fuel_level_2: Some(32),
        };
        let pdu = msg.to_pdu();
        assert_eq!(pdu[7], PDU_NOT_AVAILABLE);
        let decoded = DashDisplayMessage::try_from_pdu(&pdu).expect("valid DD PDU");
        assert_eq!(decoded, msg);

        assert_eq!(
            DashDisplayMessage::try_from_pdu(&[0xFF; 6]),
            Err(DecodeError::InvalidLength {
                expected: 7,
                actual: 6,
            })
        );
    }

    #[test]
    fn engine_hours_revolutions_roundtrip() {
        let msg = EngineHoursRevolutionsMessage {
            total_engine_hours: Some(14_250),
            total_engine_revolutions: Some(1_250_000_000),
        };
        let pdu = msg.to_pdu();
        let decoded = EngineHoursRevolutionsMessage::try_from_pdu(&pdu).expect("valid HOURS PDU");
        assert_eq!(decoded, msg);

        assert_eq!(
            EngineHoursRevolutionsMessage::try_from_pdu(&[0xFF; 4]),
            Err(DecodeError::InvalidLength {
                expected: 8,
                actual: 4,
            })
        );
    }

    #[test]
    fn etc1_and_etc2_roundtrip() {
        let etc1 = ElectronicTransmissionController1Message {
            driveline_engaged: Some(true),
            torque_converter_lockup_engaged: Some(true),
            shift_in_process: Some(false),
            torque_converter_lockup_transition_in_process: None,
            output_shaft_speed: Some(1850),
            percent_clutch_slip: Some(2),
            momentary_engine_overspeed_enable: Some(false),
            progressive_shift_disable: Some(false),
            input_shaft_speed: Some(1900),
            source_address: Some(0x03),
        };
        let pdu1 = etc1.to_pdu();
        assert_eq!(pdu1[4] & 0xF0, 0xF0);
        assert_eq!(
            ElectronicTransmissionController1Message::try_from_pdu(&pdu1).expect("valid ETC1"),
            etc1
        );

        let etc2 = ElectronicTransmissionController2Message {
            selected_gear: Some(8),
            actual_gear_ratio: Some(1.375),
            current_gear: Some(8),
            requested_range: *b"D ",
            current_range: *b"8 ",
        };
        let pdu2 = etc2.to_pdu();
        let dec2 =
            ElectronicTransmissionController2Message::try_from_pdu(&pdu2).expect("valid ETC2");
        assert_eq!(dec2.selected_gear, Some(8));
        assert_eq!(dec2.current_gear, Some(8));
        assert!((dec2.actual_gear_ratio.expect("ratio") - 1.375).abs() < 0.0015);
        assert_eq!(dec2.requested_range, *b"D ");
        assert_eq!(dec2.current_range, *b"8 ");
    }

    #[test]
    fn ascii_identification_pgns_roundtrip_and_errors() {
        // Vehicle Identification (VI, PGN 65260)
        let vi = VehicleIdentificationMessage {
            vin: "1M8GDM9AXKP042788",
        };
        let mut buf = [PDU_NOT_AVAILABLE; 64];
        let vi_len = vi.encode_into(&mut buf).expect("encode VI");
        assert_eq!(vi_len, 18);
        assert_eq!(buf[17], b'*');
        // Decode full padded buffer (stops at '*' before trailing 0xFF padding)
        let vi_dec = VehicleIdentificationMessage::try_from_pdu(&buf).expect("decode VI");
        assert_eq!(vi_dec, vi);
        // Invalid UTF-8 rejected
        assert_eq!(
            VehicleIdentificationMessage::try_from_pdu(&[0xC3, 0x28, b'*']),
            Err(DecodeError::InvalidData)
        );
        assert_eq!(
            vi.encode_into(&mut [0u8; 5]),
            Err(DecodeError::BufferTooSmall {
                required: 18,
                available: 5,
            })
        );

        // Component Identification (CI, PGN 65259)
        let ci = ComponentIdentificationMessage {
            make: "CMMNS",
            model: "ISX15",
            serial_number: "79123456",
            unit_number: "TRUCK-42",
        };
        buf.fill(PDU_NOT_AVAILABLE);
        let ci_len = ci.encode_into(&mut buf).expect("encode CI");
        let ci_dec =
            ComponentIdentificationMessage::try_from_pdu(&buf[..ci_len + 3]).expect("decode CI");
        assert_eq!(ci_dec, ci);

        // Software Identification (SOFT, PGN 65242)
        let soft_fields = ["SW1.2.3", "CAL4.5", "BOOT0.9"];
        buf.fill(PDU_NOT_AVAILABLE);
        let soft_len = SoftwareIdentificationMessage::encode_into(&soft_fields, &mut buf)
            .expect("encode SOFT");
        let soft_dec =
            SoftwareIdentificationMessage::try_from_pdu(&buf[..soft_len + 2]).expect("decode SOFT");
        assert_eq!(soft_dec.number_of_fields, 3);
        let mut iter = soft_dec.fields();
        assert_eq!(iter.next(), Some("SW1.2.3"));
        assert_eq!(iter.next(), Some("CAL4.5"));
        assert_eq!(iter.next(), Some("BOOT0.9"));
        assert_eq!(iter.next(), None);

        assert_eq!(
            SoftwareIdentificationMessage::try_from_pdu(&[]),
            Err(DecodeError::InvalidLength {
                expected: 1,
                actual: 0,
            })
        );
    }

    #[test]
    fn transmission_fluids_roundtrip_and_short_pdu() {
        let msg = TransmissionFluidsMessage {
            clutch_pressure: Some(1280),
            transmission_oil_level: Some(80),
            filter_differential_pressure: Some(120),
            transmission_oil_pressure: Some(1600),
            transmission_oil_temperature: Some(85),
        };
        let pdu = msg.to_pdu();
        assert_eq!(TransmissionFluidsMessage::try_from_pdu(&pdu), Ok(msg));
        assert_eq!(
            TransmissionFluidsMessage::try_from_pdu(&pdu[..7]),
            Err(DecodeError::InvalidLength {
                expected: 8,
                actual: 7,
            })
        );
    }

    #[test]
    fn vehicle_hours_roundtrip_and_short_pdu() {
        let msg = VehicleHoursMessage {
            total_vehicle_hours: Some(12_345),
            total_pto_hours: Some(456),
        };
        let pdu = msg.to_pdu();
        assert_eq!(VehicleHoursMessage::try_from_pdu(&pdu), Ok(msg));
        assert_eq!(
            VehicleHoursMessage::try_from_pdu(&[0; 4]),
            Err(DecodeError::InvalidLength {
                expected: 8,
                actual: 4,
            })
        );
    }

    #[test]
    fn vehicle_direction_speed_roundtrip_and_short_pdu() {
        let msg = VehicleDirectionSpeedMessage {
            compass_bearing: Some(270),
            navigation_vehicle_speed: Some(88),
            pitch: Some(-5),
            altitude: Some(320),
        };
        let pdu = msg.to_pdu();
        assert_eq!(VehicleDirectionSpeedMessage::try_from_pdu(&pdu), Ok(msg));
        assert_eq!(
            VehicleDirectionSpeedMessage::try_from_pdu(&[0; 7]),
            Err(DecodeError::InvalidLength {
                expected: 8,
                actual: 7,
            })
        );
    }

    #[test]
    fn eec1_eec2_and_tank_info_extra_spn_helpers() {
        // EEC1: SPN 2432 (byte 8, offset -125%) & SPN 4154 (byte 1 upper nibble, 0..=7)
        let eec1_pdu = [0x50, 0x7D, 0x7D, 0x00, 0x00, 0x00, 0xFF, 0xAF];
        assert_eq!(
            ElectronicEngineController1Message::actual_torque_high_res_from_pdu(&eec1_pdu),
            Ok(Some(5))
        );
        assert_eq!(
            ElectronicEngineController1Message::engine_demand_percent_torque_from_pdu(&eec1_pdu),
            Ok(Some(50)) // 0xAF (175) - 125 = +50%
        );
        // Nibble >= 8 -> None (error / N/A)
        assert_eq!(
            ElectronicEngineController1Message::actual_torque_high_res_from_pdu(&[0xF0]),
            Ok(None)
        );
        assert_eq!(
            ElectronicEngineController1Message::actual_torque_high_res_from_pdu(&[]),
            Err(DecodeError::InvalidLength {
                expected: 1,
                actual: 0,
            })
        );
        assert_eq!(
            ElectronicEngineController1Message::engine_demand_percent_torque_from_pdu(&[0; 7]),
            Err(DecodeError::InvalidLength {
                expected: 8,
                actual: 7,
            })
        );

        // EEC2: SPN 29 (byte 5, 0.4%/bit) & SPN 3357 (byte 7, 0.4%/bit)
        let eec2_pdu = [0xFF, 0x00, 0x00, 0xFF, 125, 0xFF, 200, 0xFF];
        assert_eq!(
            ElectronicEngineController2Message::accelerator_pedal_position2_from_pdu(&eec2_pdu),
            Ok(Some(50)) // 125 * 0.4 = 50%
        );
        assert_eq!(
            ElectronicEngineController2Message::actual_max_available_percent_torque_from_pdu(
                &eec2_pdu
            ),
            Ok(Some(80)) // 200 * 0.4 = 80%
        );
        assert_eq!(
            ElectronicEngineController2Message::accelerator_pedal_position2_from_pdu(&[0; 4]),
            Err(DecodeError::InvalidLength {
                expected: 5,
                actual: 4,
            })
        );
        assert_eq!(
            ElectronicEngineController2Message::actual_max_available_percent_torque_from_pdu(
                &[0; 6]
            ),
            Err(DecodeError::InvalidLength {
                expected: 7,
                actual: 6,
            })
        );

        // TI1: SPN 3031 Catalyst Tank Temperature (byte 2, 1 °C/bit, offset -40)
        assert_eq!(
            TankInformation1Message::catalyst_tank_temperature_from_pdu(&[0x50, 65]),
            Ok(Some(25))
        );
        assert_eq!(
            TankInformation1Message::catalyst_tank_temperature_from_pdu(&[0x50, 0xFE]),
            Ok(None)
        );
        assert_eq!(
            TankInformation1Message::catalyst_tank_temperature_from_pdu(&[0x50]),
            Err(DecodeError::InvalidLength {
                expected: 2,
                actual: 1,
            })
        );
    }

    #[test]
    fn tsc1_spn_4206_4207_checksum_roundtrip_and_tamper_detection() {
        let id = crate::Id::new(0x0C00_0003); // TSC1 to SA=0x00 from SA=0x03
        let msg = TorqueSpeedControl1Message {
            override_control_mode: OverrideControlMode::SpeedControl,
            speed_control_condition:
                RequestedSpeedControlCondition::TransientOptimizedDriveLineDisengaged,
            control_mode_priority: OverrideControlModePriority::HighestPriority,
            speed: Some(1500),
            torque: Some(40),
        };

        for counter in 0u8..=7 {
            let pdu = msg.to_pdu_with_checksum(id, counter);
            assert_eq!(pdu[7] & 0x0F, counter);
            assert_eq!(
                TorqueSpeedControl1Message::verify_checksum(id, &pdu),
                Ok(counter)
            );
            // Decoding the message still works seamlessly
            assert_eq!(TorqueSpeedControl1Message::try_from_pdu(&pdu), Ok(msg));

            // Flipping any data byte invalidates the checksum
            let mut corrupted = pdu;
            corrupted[1] ^= 0x01;
            assert_eq!(
                TorqueSpeedControl1Message::verify_checksum(id, &corrupted),
                Err(DecodeError::InvalidData)
            );

            // Different CAN ID invalidates the checksum
            let wrong_id = crate::Id::new(0x0C00_0004);
            assert_eq!(
                TorqueSpeedControl1Message::verify_checksum(wrong_id, &pdu),
                Err(DecodeError::InvalidData)
            );
        }

        // Short PDU returns InvalidLength
        assert_eq!(
            TorqueSpeedControl1Message::verify_checksum(id, &[0; 7]),
            Err(DecodeError::InvalidLength {
                expected: 8,
                actual: 7,
            })
        );
    }

    #[test]
    fn new_engine_and_chassis_pgn_decoders_roundtrip() {
        // IO (PGN 65244)
        let io = IdleOperationMessage {
            total_idle_hours: Some(2500),
            total_idle_fuel_used: Some(12_345),
        };
        assert_eq!(IdleOperationMessage::try_from_pdu(&io.to_pdu()), Ok(io));
        assert!(IdleOperationMessage::try_from_pdu(&[0; 7]).is_err());

        // B (PGN 65274)
        let brakes = BrakesMessage {
            brake_application_pressure: Some(400),
            brake_primary_pressure: Some(820),
            brake_secondary_pressure: Some(800),
            hydraulic_retarder_pressure: Some(1600),
            hydraulic_retarder_oil_temperature: Some(95),
        };
        assert_eq!(BrakesMessage::try_from_pdu(&brakes.to_pdu()), Ok(brakes));
        assert!(BrakesMessage::try_from_pdu(&[0; 4]).is_err());

        // WFI (PGN 65279)
        let wfi = WaterInFuelIndicatorMessage {
            water_in_fuel_indicator_1: Some(true),
            water_in_fuel_indicator_2: Some(false),
        };
        assert_eq!(
            WaterInFuelIndicatorMessage::try_from_pdu(&wfi.to_pdu()),
            Ok(wfi)
        );
        assert!(WaterInFuelIndicatorMessage::try_from_pdu(&[]).is_err());

        // VW (PGN 65258)
        let vw = VehicleWeightMessage {
            axle_location: Some(16),
            axle_weight: Some(7_500),
            trailer_weight: Some(24_000),
            cargo_weight: Some(18_500),
        };
        assert_eq!(VehicleWeightMessage::try_from_pdu(&vw.to_pdu()), Ok(vw));
        assert!(VehicleWeightMessage::try_from_pdu(&[0; 6]).is_err());

        // ERC1 (PGN 61440)
        let retarder = ElectronicRetarderController1Message {
            retarder_torque_mode: Some(EngineTorqueMode::HighSpeedGovernor),
            retarder_enable_brake_assist_switch: Some(true),
            retarder_enable_shift_assist_switch: Some(false),
            actual_retarder_percent_torque: Some(-60),
            intended_retarder_percent_torque: Some(-70),
            engine_coolant_load_increase: Some(true),
            retarder_requesting_brake_light: Some(true),
            source_address: Some(0x0F),
            drivers_demand_retarder_percent_torque: Some(-80),
            retarder_selection_non_engine: Some(50),
            actual_max_available_retarder_percent_torque: Some(-100),
        };
        assert_eq!(
            ElectronicRetarderController1Message::try_from_pdu(&retarder.to_pdu()),
            Ok(retarder)
        );
        assert!(ElectronicRetarderController1Message::try_from_pdu(&[0; 7]).is_err());

        // EBC2 (PGN 65215)
        let wheel_speeds = WheelSpeedInformationMessage {
            front_axle_speed: Some(90),
            relative_speed_front_left: Some(-0.25),
            relative_speed_front_right: Some(0.25),
            relative_speed_rear1_left: Some(0.0),
            relative_speed_rear1_right: Some(0.5),
            relative_speed_rear2_left: None,
            relative_speed_rear2_right: None,
        };
        assert_eq!(
            WheelSpeedInformationMessage::try_from_pdu(&wheel_speeds.to_pdu()),
            Ok(wheel_speeds)
        );
        assert!(WheelSpeedInformationMessage::try_from_pdu(&[0; 7]).is_err());
    }

    #[test]
    fn new_service_fuel_and_ecuid_pgn_decoders_roundtrip() {
        // SERV (PGN 65216)
        let serv = ServiceInformationMessage {
            service_component_id_1: Some(1),
            service_distance: Some(15_000),
            service_component_id_2: Some(2),
            service_delay_calendar_weeks: Some(-4),
            service_component_id_3: None,
            service_delay_operational_hours: Some(250),
        };
        assert_eq!(
            ServiceInformationMessage::try_from_pdu(&serv.to_pdu()),
            Ok(serv)
        );
        assert!(ServiceInformationMessage::try_from_pdu(&[0; 7]).is_err());

        // HRLFC (PGN 64777)
        let hrlfc = HighResolutionFuelConsumptionMessage {
            trip_fuel_ml: Some(45_678),
            total_fuel_used_ml: Some(123_456_789),
        };
        assert_eq!(
            HighResolutionFuelConsumptionMessage::try_from_pdu(&hrlfc.to_pdu()),
            Ok(hrlfc)
        );
        // Sentinel values rejected on decode and clamped on encode
        assert_eq!(
            HighResolutionFuelConsumptionMessage::try_from_pdu(&[
                0x00, 0x00, 0x00, 0xFE, 0xFF, 0xFF, 0xFF, 0xFF
            ]),
            Ok(HighResolutionFuelConsumptionMessage {
                trip_fuel_ml: None,
                total_fuel_used_ml: None,
            })
        );
        assert!(HighResolutionFuelConsumptionMessage::try_from_pdu(&[0; 7]).is_err());

        // ECUID (PGN 64965)
        let ecuid = ECUIdentificationMessage {
            part_number: "PN-1234",
            serial_number: "SN-9876",
            location: "ENGINE",
            ecu_type: "ECM-V2",
            manufacturer_name: "ACME",
        };
        let mut buf = [PDU_NOT_AVAILABLE; 64];
        let written = ecuid.encode_into(&mut buf).expect("encode ECUID");
        assert_eq!(
            ECUIdentificationMessage::try_from_pdu(&buf[..written + 4]),
            Ok(ecuid)
        );
        // Delimiter injection rejected
        let bad_ecuid = ECUIdentificationMessage {
            part_number: "BAD*PN",
            ..ecuid
        };
        assert_eq!(
            bad_ecuid.encode_into(&mut buf),
            Err(DecodeError::InvalidData)
        );
        // Small buffer rejected
        assert_eq!(
            ecuid.encode_into(&mut [0u8; 8]),
            Err(DecodeError::BufferTooSmall {
                required: written,
                available: 8,
            })
        );
    }
}
