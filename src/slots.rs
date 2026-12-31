#[must_use]
pub const fn bool_from_value(value: u8) -> Option<bool> {
    match value & 0b11 {
        0b00 => Some(false),
        0b01 => Some(true),
        _ => None,
    }
}

#[must_use]
pub const fn bool_to_value(value: Option<bool>) -> u8 {
    match value {
        Some(false) => 0b00,
        Some(true) => 0b01,
        None => 0b11,
    }
}

pub mod source_address {
    #[must_use]
    pub const fn dec(value: u8) -> Option<u8> {
        if value == crate::PDU_NOT_AVAILABLE {
            return None;
        }
        Some(value)
    }

    #[must_use]
    pub const fn enc(value: Option<u8>) -> u8 {
        match value {
            Some(v) => v,
            None => crate::PDU_NOT_AVAILABLE,
        }
    }
}

pub mod count {
    #[must_use]
    pub fn dec(value: u8) -> Option<u8> {
        crate::classify_u8(value).ok()
    }

    #[must_use]
    pub fn enc(value: Option<u8>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| v.min(250))
    }
}

/// Rotational velocity with `0.125 rpm/bit` (`1/8`) resolution (`0..=8031` rpm).
pub mod rotational_velocity {
    #[must_use]
    pub fn dec(value: [u8; 2]) -> Option<u16> {
        let raw = crate::classify_u16(value).ok()?;
        Some(raw >> 3)
    }

    #[must_use]
    pub fn enc(value: Option<u16>) -> [u8; 2] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 2], |v| {
            (v.min(8031) << 3).to_le_bytes()
        })
    }
}

/// Temperature with `0.03125 °C/bit` (`1/32`) resolution and `-273 °C` offset (`-273..=1734 °C`).
pub mod temperature {
    const OFFSET_SCALED: i32 = 273 * 32;

    #[allow(clippy::cast_possible_truncation)]
    #[must_use]
    pub fn dec(value: [u8; 2]) -> Option<i16> {
        let raw = crate::classify_u16(value).ok()?;
        Some(((i32::from(raw) - OFFSET_SCALED) / 32) as i16)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    #[must_use]
    pub fn enc(value: Option<i16>) -> [u8; 2] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 2], |v| {
            let clamped = i32::from(v.clamp(-273, 1734));
            (((clamped + 273) * 32) as u16).to_le_bytes()
        })
    }
}

/// Temperature with `1 °C/bit` resolution and `-40 °C` offset (`-40..=210 °C`).
pub mod temperature2 {
    #[must_use]
    pub fn dec(value: u8) -> Option<i16> {
        let raw = crate::classify_u8(value).ok()?;
        Some(i16::from(raw) - 40)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    #[must_use]
    pub fn enc(value: Option<i16>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| (v.clamp(-40, 210) + 40) as u8)
    }
}

/// Electrical current with `1 A/bit` resolution and `-125 A` offset (`-125..=125 A`).
pub mod electrical_current {
    #[allow(clippy::cast_possible_truncation)]
    #[must_use]
    pub fn dec(value: u8) -> Option<i8> {
        let raw = crate::classify_u8(value).ok()?;
        Some((i16::from(raw) - 125) as i8)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    #[must_use]
    pub fn enc(value: Option<i8>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| {
            (i16::from(v.clamp(-125, 125)) + 125) as u8
        })
    }
}

/// Electrical current with `1 A/bit` resolution (`0..=250 A`).
pub mod electrical_current2 {
    #[must_use]
    pub fn dec(value: u8) -> Option<u8> {
        crate::classify_u8(value).ok()
    }

    #[must_use]
    pub fn enc(value: Option<u8>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| v.min(250))
    }
}

/// Electrical potential with `0.05 V/bit` (`1/20`) resolution (`0..=3212 V`).
pub mod electrical_voltage {
    #[must_use]
    pub fn dec(value: [u8; 2]) -> Option<u16> {
        let raw = crate::classify_u16(value).ok()?;
        Some(raw / 20)
    }

    #[must_use]
    pub fn enc(value: Option<u16>) -> [u8; 2] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 2], |v| {
            (v.min(3212) * 20).to_le_bytes()
        })
    }
}

/// Percentage/position level with `0.4 %/bit` (`2/5`) resolution (`0..=100 %`).
pub mod position_level {
    #[allow(clippy::cast_possible_truncation)]
    #[must_use]
    pub fn dec(value: u8) -> Option<u8> {
        let raw = crate::classify_u8(value).ok()?;
        Some(((u16::from(raw) * 2) / 5) as u8)
    }

    #[allow(clippy::cast_possible_truncation)]
    #[must_use]
    pub fn enc(value: Option<u8>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| {
            (u16::from(v.min(100)) * 5).div_ceil(2) as u8
        })
    }
}

/// Signed percentage/gear with `1/bit` resolution and `-125` offset (`-125..=125`).
pub mod position_level2 {
    #[allow(clippy::cast_possible_truncation)]
    #[must_use]
    pub fn dec(value: u8) -> Option<i8> {
        let raw = crate::classify_u8(value).ok()?;
        Some((i16::from(raw) - 125) as i8)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    #[must_use]
    pub fn enc(value: Option<i8>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| {
            (i16::from(v.clamp(-125, 125)) + 125) as u8
        })
    }
}

/// Position/percentage level with `1%/bit` resolution (`0..=250%`, e.g. SPN 92 Engine Percent Load).
pub mod position_level3 {
    #[must_use]
    pub fn dec(value: u8) -> Option<u8> {
        crate::classify_u8(value).ok()
    }

    #[must_use]
    pub fn enc(value: Option<u8>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| v.min(250))
    }
}

/// Pressure with `4 kPa/bit` resolution (`0..=1000 kPa`).
pub mod pressure {
    #[must_use]
    pub fn dec(value: u8) -> Option<u16> {
        let raw = crate::classify_u8(value).ok()?;
        Some(u16::from(raw) * 4)
    }

    #[allow(clippy::cast_possible_truncation)]
    #[must_use]
    pub fn enc(value: Option<u16>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| (v.min(1000) / 4) as u8)
    }
}

/// Pressure with `0.05 kPa/bit` (`1/20`) resolution (`0..=12 kPa`).
pub mod pressure2 {
    #[must_use]
    pub fn dec(value: u8) -> Option<u8> {
        let raw = crate::classify_u8(value).ok()?;
        Some(raw / 20)
    }

    #[must_use]
    pub fn enc(value: Option<u8>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| v.min(12) * 20)
    }
}

/// Pressure with `2 kPa/bit` resolution (`0..=500 kPa`).
pub mod pressure3 {
    #[must_use]
    pub fn dec(value: u8) -> Option<u16> {
        let raw = crate::classify_u8(value).ok()?;
        Some(u16::from(raw) * 2)
    }

    #[allow(clippy::cast_possible_truncation)]
    #[must_use]
    pub fn enc(value: Option<u16>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| (v.min(500) / 2) as u8)
    }
}

/// Pressure with `1/128 kPa/bit` resolution and `-250 kPa` offset (`-250..=251 kPa`).
pub mod pressure4 {
    const OFFSET_SCALED: i32 = 250 * 128;

    #[allow(clippy::cast_possible_truncation)]
    #[must_use]
    pub fn dec(value: [u8; 2]) -> Option<i16> {
        let raw = crate::classify_u16(value).ok()?;
        Some(((i32::from(raw) - OFFSET_SCALED) / 128) as i16)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    #[must_use]
    pub fn enc(value: Option<i16>) -> [u8; 2] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 2], |v| {
            let clamped = i32::from(v.clamp(-250, 251));
            (((clamped + 250) * 128) as u16).to_le_bytes()
        })
    }
}

/// Pressure with `1/256 MPa/bit` resolution (`0..=250 MPa`).
pub mod pressure5 {
    #[must_use]
    pub fn dec(value: [u8; 2]) -> Option<u16> {
        let raw = crate::classify_u16(value).ok()?;
        Some(raw >> 8)
    }

    #[must_use]
    pub fn enc(value: Option<u16>) -> [u8; 2] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 2], |v| {
            (v.min(250) << 8).to_le_bytes()
        })
    }
}

/// Pressure with `0.5 kPa/bit` (`1/2`) resolution (`0..=125 kPa`).
pub mod pressure6 {
    #[must_use]
    pub fn dec(value: u8) -> Option<u8> {
        let raw = crate::classify_u8(value).ok()?;
        Some(raw >> 1)
    }

    #[must_use]
    pub fn enc(value: Option<u8>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| v.min(125) << 1)
    }
}

/// Liquid fuel usage with `0.5 L/bit` (`1/2`) resolution (`0..=2_105_540_607 L`).
pub mod liquid_fuel_usage {
    const MAX_LITERS: u32 = 0xFAFF_FFFF >> 1;

    #[must_use]
    pub fn dec(value: [u8; 4]) -> Option<u32> {
        let raw = crate::classify_u32(value).ok()?;
        Some(raw >> 1)
    }

    #[must_use]
    pub fn enc(value: Option<u32>) -> [u8; 4] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 4], |v| {
            (v.min(MAX_LITERS) << 1).to_le_bytes()
        })
    }
}

/// High-resolution distance (`SAEds09`, `5 m/bit`), used in PGN 65217.
pub mod distance5m {
    const MAX_RAW: u64 = 0xFAFF_FFFF;

    #[must_use]
    pub fn dec(value: [u8; 4]) -> Option<u64> {
        let raw = crate::classify_u32(value).ok()?;
        Some(u64::from(raw) * 5)
    }

    #[allow(clippy::cast_possible_truncation)]
    #[must_use]
    pub fn enc(value: Option<u64>) -> [u8; 4] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 4], |v| {
            ((v / 5).min(MAX_RAW) as u32).to_le_bytes()
        })
    }
}

/// Distance with `0.125 km/bit` (`1/8`) resolution (`0..=526_385_151 km`).
pub mod distance {
    const MAX_KM: u32 = 0xFAFF_FFFF >> 3;

    #[must_use]
    pub fn dec(value: [u8; 4]) -> Option<u32> {
        let raw = crate::classify_u32(value).ok()?;
        Some(raw >> 3)
    }

    #[must_use]
    pub fn enc(value: Option<u32>) -> [u8; 4] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 4], |v| {
            (v.min(MAX_KM) << 3).to_le_bytes()
        })
    }
}

/// Linear velocity `SAEvl02` (`1/256 km/h` per bit, `0..=250 km/h`).
pub mod velocity_linear2 {
    #[must_use]
    pub fn dec(value: [u8; 2]) -> Option<u16> {
        let raw = crate::classify_u16(value).ok()?;
        Some(raw >> 8)
    }

    #[must_use]
    pub fn enc(value: Option<u16>) -> [u8; 2] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 2], |v| {
            (v.min(250) << 8).to_le_bytes()
        })
    }
}

/// Engine hours / time with `0.05 h/bit` (`1/20`) resolution (`0..=210_554_060 h`).
pub mod time {
    const MAX_HOURS: u32 = 0xFAFF_FFFF / 20;

    #[must_use]
    pub fn dec(value: [u8; 4]) -> Option<u32> {
        let raw = crate::classify_u32(value).ok()?;
        Some(raw / 20)
    }

    #[must_use]
    pub fn enc(value: Option<u32>) -> [u8; 4] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 4], |v| {
            (v.min(MAX_HOURS) * 20).to_le_bytes()
        })
    }
}

/// Local minute offset (`1 min/bit`, `-125..=125`).
pub mod minute_offset {
    #[allow(clippy::cast_possible_truncation)]
    #[must_use]
    pub fn dec(value: u8) -> Option<i8> {
        let raw = crate::classify_u8(value).ok()?;
        Some((i16::from(raw) - 125) as i8)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    #[must_use]
    pub fn enc(value: Option<i8>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| {
            (i16::from(v.clamp(-125, 125)) + 125) as u8
        })
    }
}

/// Local hour offset (`1 h/bit`, `-125..=125`).
pub mod hour_offset {
    #[allow(clippy::cast_possible_truncation)]
    #[must_use]
    pub fn dec(value: u8) -> Option<i8> {
        let raw = crate::classify_u8(value).ok()?;
        Some((i16::from(raw) - 125) as i8)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    #[must_use]
    pub fn enc(value: Option<i8>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| {
            (i16::from(v.clamp(-125, 125)) + 125) as u8
        })
    }
}

/// Component / service ID (`0..=250`).
pub mod id {
    #[must_use]
    pub fn dec(value: u8) -> Option<u8> {
        crate::classify_u8(value).ok()
    }

    #[must_use]
    pub fn enc(value: Option<u8>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| v.min(250))
    }
}

/// Linear velocity with 1 km/h per bit resolution (`0..=250` km/h, `SAEvl04`), e.g. SPN 86.
pub mod velocity_1kmh {
    #[must_use]
    pub fn dec(value: u8) -> Option<u8> {
        crate::classify_u8(value).ok()
    }

    #[must_use]
    pub fn enc(value: Option<u8>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| v.min(250))
    }
}

/// Engine revolutions with 1000 r/bit resolution (`0..=4_211_081_215_000` r), e.g. SPN 249.
pub mod revolutions {
    const MAX_RAW: u64 = 0xFAFF_FFFF;

    #[must_use]
    pub fn dec(value: [u8; 4]) -> Option<u64> {
        let raw = crate::classify_u32(value).ok()?;
        Some(u64::from(raw) * 1000)
    }

    #[allow(clippy::cast_possible_truncation)]
    #[must_use]
    pub fn enc(value: Option<u64>) -> [u8; 4] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 4], |v| {
            let raw = (v.saturating_add(500) / 1000).min(MAX_RAW) as u32;
            raw.to_le_bytes()
        })
    }
}

/// Transmission gear ratio with `0.001` per bit resolution (`0.0..=64.255`), e.g. SPN 526.
pub mod gear_ratio {
    const MAX_RATIO: f32 = 64.255;

    #[must_use]
    pub fn dec(value: [u8; 2]) -> Option<f32> {
        let raw = crate::classify_u16(value).ok()?;
        Some(f32::from(raw) * 0.001)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    #[must_use]
    pub fn enc(value: Option<f32>) -> [u8; 2] {
        match value {
            Some(v) if v.is_finite() => {
                let clamped = v.clamp(0.0, MAX_RATIO);
                let raw = ((clamped * 1000.0 + 0.5) as u16).min(0xFAFF);
                raw.to_le_bytes()
            }
            _ => [crate::PDU_NOT_AVAILABLE; 2],
        }
    }
}

/// Pressure with `16 kPa/bit` resolution (`0..=4000 kPa`).
pub mod pressure16 {
    #[must_use]
    pub fn dec(value: u8) -> Option<u16> {
        let raw = crate::classify_u8(value).ok()?;
        Some(u16::from(raw) * 16)
    }

    #[allow(clippy::cast_possible_truncation)]
    #[must_use]
    pub fn enc(value: Option<u16>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| (v.min(4000) / 16) as u8)
    }
}

/// Compass bearing / angle with `1/128 deg/bit` resolution (`0..=501 deg`), e.g. SPN 165.
pub mod bearing_deg {
    #[must_use]
    pub fn dec(value: [u8; 2]) -> Option<u16> {
        let raw = crate::classify_u16(value).ok()?;
        Some(raw >> 7)
    }

    #[must_use]
    pub fn enc(value: Option<u16>) -> [u8; 2] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 2], |v| {
            (v.min(501) << 7).to_le_bytes()
        })
    }
}

/// Pitch angle with `1/128 deg/bit` resolution and `-200 deg` offset (`-200..=301 deg`), e.g. SPN 583.
pub mod pitch_deg {
    const OFFSET_SCALED: i32 = 200 * 128;

    #[allow(clippy::cast_possible_truncation)]
    #[must_use]
    pub fn dec(value: [u8; 2]) -> Option<i16> {
        let raw = crate::classify_u16(value).ok()?;
        Some(((i32::from(raw) - OFFSET_SCALED) / 128) as i16)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    #[must_use]
    pub fn enc(value: Option<i16>) -> [u8; 2] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 2], |v| {
            let clamped = i32::from(v.clamp(-200, 301));
            (((clamped + 200) * 128) as u16).to_le_bytes()
        })
    }
}

/// Altitude with `0.125 m/bit` (`1/8`) resolution and `-2500 m` offset (`-2500..=5531 m`), e.g. SPN 580.
pub mod altitude_m {
    const OFFSET_SCALED: i32 = 2500 * 8;

    #[allow(clippy::cast_possible_truncation)]
    #[must_use]
    pub fn dec(value: [u8; 2]) -> Option<i16> {
        let raw = crate::classify_u16(value).ok()?;
        Some(((i32::from(raw) - OFFSET_SCALED) / 8) as i16)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    #[must_use]
    pub fn enc(value: Option<i16>) -> [u8; 2] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 2], |v| {
            let clamped = i32::from(v.clamp(-2500, 5531));
            (((clamped + 2500) * 8) as u16).to_le_bytes()
        })
    }
}

/// Weight with `0.5 kg/bit` (`1/2`) resolution (`0..=32_127 kg`), e.g. SPN 582 Axle Weight.
pub mod weight_half_kg {
    #[must_use]
    pub fn dec(value: [u8; 2]) -> Option<u16> {
        let raw = crate::classify_u16(value).ok()?;
        Some(raw >> 1)
    }

    #[must_use]
    pub fn enc(value: Option<u16>) -> [u8; 2] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 2], |v| {
            (v.min(32_127) << 1).to_le_bytes()
        })
    }
}

/// Weight with `2 kg/bit` resolution (`0..=128_510 kg`), e.g. SPN 180 Trailer Weight / SPN 181 Cargo Weight.
pub mod weight_2kg {
    #[must_use]
    pub fn dec(value: [u8; 2]) -> Option<u32> {
        let raw = crate::classify_u16(value).ok()?;
        Some(u32::from(raw) * 2)
    }

    #[allow(clippy::cast_possible_truncation)]
    #[must_use]
    pub fn enc(value: Option<u32>) -> [u8; 2] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 2], |v| {
            ((v.min(128_510) / 2) as u16).to_le_bytes()
        })
    }
}

/// Relative wheel speed with `1/16 km/h` per bit resolution and `-7.8125 km/h` offset
/// (`-7.8125..=+7.8125 km/h`), e.g. SPNs 905–910 in EBC2.
pub mod relative_wheel_speed {
    #[must_use]
    pub fn dec(value: u8) -> Option<f32> {
        let raw = crate::classify_u8(value).ok()?;
        Some((f32::from(raw) - 125.0) * 0.0625)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    #[must_use]
    pub fn enc(value: Option<f32>) -> u8 {
        match value {
            Some(v) if v.is_finite() => {
                let clamped = v.clamp(-7.8125, 7.8125);
                ((clamped * 16.0 + 125.5) as u8).min(250)
            }
            _ => crate::PDU_NOT_AVAILABLE,
        }
    }
}

/// Service distance with `5 km/bit` resolution and `-160_635 km` offset (`-160_635..=+160_640 km`),
/// e.g. SPN 914 in SERV (PGN 65216).
pub mod service_distance_km {
    const OFFSET_KM: i32 = 160_635;

    #[must_use]
    pub fn dec(value: [u8; 2]) -> Option<i32> {
        let raw = crate::classify_u16(value).ok()?;
        Some(i32::from(raw) * 5 - OFFSET_KM)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    #[must_use]
    pub fn enc(value: Option<i32>) -> [u8; 2] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 2], |v| {
            let clamped = v.clamp(-OFFSET_KM, 160_640);
            (((clamped + OFFSET_KM) / 5) as u16).to_le_bytes()
        })
    }
}

/// Service delay (operational time) with `1 hr/bit` resolution and `-32_127 hr` offset
/// (`-32_127..=+32_128 hr`), e.g. SPN 915 in SERV (PGN 65216).
pub mod service_delay_hr {
    const OFFSET_HR: i32 = 32_127;

    #[must_use]
    pub fn dec(value: [u8; 2]) -> Option<i32> {
        let raw = crate::classify_u16(value).ok()?;
        Some(i32::from(raw) - OFFSET_HR)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    #[must_use]
    pub fn enc(value: Option<i32>) -> [u8; 2] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 2], |v| {
            let clamped = v.clamp(-OFFSET_HR, 32_128);
            ((clamped + OFFSET_HR) as u16).to_le_bytes()
        })
    }
}

/// Lossless integer fixed-point & [`crate::Signal`] decoders for fractional SAE J1939 SLOTs.
///
/// Unlike the truncated whole-unit `Option<T>` decoders, these helpers:
/// - Preserve the distinction between `Signal::Valid`, `Signal::Error` (`0xFE`),
///   `Signal::OutOfRange` (`0xFB..=0xFD`), and `Signal::NotAvailable` (`0xFF`).
/// - Preserve full fractional sensor resolution in milli-units using exact integer math
///   (zero floating-point operations).
pub mod precision {
    use crate::{Signal, classify_u8, classify_u16};

    /// Rotational velocity (`0.125 rpm/bit`) in **milli-RPM** (`0..=8_031_875 mRPM`, exact).
    #[must_use]
    pub const fn rotational_velocity_milli_rpm(bytes: [u8; 2]) -> Signal<u32> {
        match classify_u16(bytes) {
            Signal::Valid(raw) => Signal::Valid(raw as u32 * 125),
            Signal::Error => Signal::Error,
            Signal::NotAvailable => Signal::NotAvailable,
            Signal::OutOfRange => Signal::OutOfRange,
        }
    }

    /// 16-bit temperature (`0.03125 °C/bit`, offset `-273 °C`) in **milli-°C**
    /// (`-273_000..=1_734_968 m°C`).
    #[must_use]
    pub const fn temperature_milli_c(bytes: [u8; 2]) -> Signal<i32> {
        match classify_u16(bytes) {
            Signal::Valid(raw) => {
                // 0.03125 °C = 1000 / 32 m°C = 125 / 4 m°C; exact in i64 before dividing by 4.
                let scaled = (raw as i64 - 273 * 32) * 125;
                #[allow(clippy::cast_possible_truncation)]
                Signal::Valid((scaled / 4) as i32)
            }
            Signal::Error => Signal::Error,
            Signal::NotAvailable => Signal::NotAvailable,
            Signal::OutOfRange => Signal::OutOfRange,
        }
    }

    /// Linear velocity (`1/256 km/h` per bit) in **milli-km/h** (`0..=250_996 mkm/h`).
    #[must_use]
    pub const fn velocity_milli_kmh(bytes: [u8; 2]) -> Signal<u32> {
        match classify_u16(bytes) {
            Signal::Valid(raw) => Signal::Valid((raw as u32 * 1000) / 256),
            Signal::Error => Signal::Error,
            Signal::NotAvailable => Signal::NotAvailable,
            Signal::OutOfRange => Signal::OutOfRange,
        }
    }

    /// Electrical potential (`0.05 V/bit`) in **millivolts** (`0..=3_212_750 mV`, exact).
    #[must_use]
    pub const fn voltage_milli_v(bytes: [u8; 2]) -> Signal<u32> {
        match classify_u16(bytes) {
            Signal::Valid(raw) => Signal::Valid(raw as u32 * 50),
            Signal::Error => Signal::Error,
            Signal::NotAvailable => Signal::NotAvailable,
            Signal::OutOfRange => Signal::OutOfRange,
        }
    }

    /// Percentage / position level (`0.4 %/bit`) in **tenths of a percent** (`0..=1000`, i.e. `0.0..=100.0%`, exact).
    #[must_use]
    pub const fn position_level_deci_percent(byte: u8) -> Signal<u16> {
        match classify_u8(byte) {
            Signal::Valid(raw) => Signal::Valid(raw as u16 * 4),
            Signal::Error => Signal::Error,
            Signal::NotAvailable => Signal::NotAvailable,
            Signal::OutOfRange => Signal::OutOfRange,
        }
    }

    /// 16-bit pressure (`1/128 kPa/bit`, offset `-250 kPa`) in **Pa** (`-250_000..=251_992 Pa`).
    #[must_use]
    pub const fn pressure4_pa(bytes: [u8; 2]) -> Signal<i32> {
        match classify_u16(bytes) {
            Signal::Valid(raw) => {
                let scaled = (raw as i64 - 250 * 128) * 1000;
                #[allow(clippy::cast_possible_truncation)]
                Signal::Valid((scaled / 128) as i32)
            }
            Signal::Error => Signal::Error,
            Signal::NotAvailable => Signal::NotAvailable,
            Signal::OutOfRange => Signal::OutOfRange,
        }
    }

    /// Altitude (`0.125 m/bit`, offset `-2500 m`) in **millimeters** (`-2_500_000..=5_531_875 mm`, exact).
    #[must_use]
    pub const fn altitude_mm(bytes: [u8; 2]) -> Signal<i32> {
        match classify_u16(bytes) {
            Signal::Valid(raw) => Signal::Valid((raw as i32 - 2500 * 8) * 125),
            Signal::Error => Signal::Error,
            Signal::NotAvailable => Signal::NotAvailable,
            Signal::OutOfRange => Signal::OutOfRange,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_test_1() {
        let value = Some(94);
        let encoded = count::enc(value);
        let decoded = count::dec(encoded);
        assert_eq!(decoded, Some(94));
    }

    #[test]
    fn rotational_velocity_test_1() {
        let value = Some(900);
        let encoded = rotational_velocity::enc(value);
        let decoded = rotational_velocity::dec(encoded);
        assert_eq!(decoded, Some(900));
    }

    #[test]
    fn temperature_test_1() {
        let value = Some(25);
        let encoded = temperature::enc(value);
        let decoded = temperature::dec(encoded);
        assert_eq!(decoded, Some(25));
    }

    #[test]
    fn temperature_high_unsigned_range() {
        // 1000 C -> raw 40736 (> i16::MAX)
        let value = Some(1000);
        let encoded = temperature::enc(value);
        assert_eq!(u16::from_le_bytes(encoded), 40_736);
        assert_eq!(temperature::dec(encoded), Some(1000));
    }

    #[test]
    fn temperature_test_2() {
        let value = Some(-13);
        let encoded = temperature2::enc(value);
        let decoded = temperature2::dec(encoded);
        assert_eq!(decoded, Some(-13));

        // Overheat temperature > 127 C
        let hot = Some(185);
        assert_eq!(temperature2::dec(temperature2::enc(hot)), Some(185));
    }

    #[test]
    fn position_level_test_1() {
        let value = Some(50);
        let encoded = position_level::enc(value);
        let decoded = position_level::dec(encoded);
        assert_eq!(decoded, Some(50));
    }

    #[test]
    fn position_level_test_2() {
        let value = Some(100);
        let encoded = position_level2::enc(value);
        let decoded = position_level2::dec(encoded);
        assert_eq!(decoded, Some(100));

        // Negative (engine braking) torque
        let neg = Some(-45);
        let encoded_neg = position_level2::enc(neg);
        assert_eq!(encoded_neg, 80);
        assert_eq!(position_level2::dec(encoded_neg), Some(-45));
        assert_eq!(position_level2::dec(0x00), Some(-125));
    }

    #[test]
    fn pressure_test_1() {
        let value = Some(600);
        let encoded = pressure::enc(value);
        let decoded = pressure::dec(encoded);
        assert_eq!(decoded, Some(600));
    }

    #[test]
    fn pressure_test_2() {
        let value = Some(7);
        let encoded = pressure2::enc(value);
        let decoded = pressure2::dec(encoded);
        assert_eq!(decoded, Some(7));
    }

    #[test]
    fn pressure_test_3() {
        let value = Some(420);
        let encoded = pressure3::enc(value);
        let decoded = pressure3::dec(encoded);
        assert_eq!(decoded, Some(420));
    }

    #[test]
    fn pressure_test_4() {
        let value = Some(-178);
        let encoded = pressure4::enc(value);
        let decoded = pressure4::dec(encoded);
        assert_eq!(decoded, Some(-178));

        // Positive crankcase pressure (> +6 kPa requires raw > i16::MAX)
        let pos = Some(150);
        let encoded_pos = pressure4::enc(pos);
        assert_eq!(pressure4::dec(encoded_pos), Some(150));
    }

    #[test]
    fn pressure_test_6() {
        let value = Some(106);
        let encoded = pressure6::enc(value);
        assert_eq!(encoded, 212);
        assert_eq!(pressure6::dec(encoded), Some(106));
    }

    #[test]
    fn liquid_fuel_usage_test_1() {
        let value = Some(7_863_247);
        let encoded = liquid_fuel_usage::enc(value);
        let decoded = liquid_fuel_usage::dec(encoded);
        assert_eq!(decoded, Some(7_863_247));

        // Value exceeding f32 24-bit mantissa precision
        let large = Some(50_000_001);
        assert_eq!(liquid_fuel_usage::dec(liquid_fuel_usage::enc(large)), large);
    }

    #[test]
    fn distance5m_large_range() {
        // 10 billion meters (> u32::MAX)
        let value = Some(10_000_000_000);
        let encoded = distance5m::enc(value);
        assert_eq!(distance5m::dec(encoded), Some(10_000_000_000));
    }

    #[test]
    fn distance_test_1() {
        let value = Some(123_456);
        let encoded = distance::enc(value);
        let decoded = distance::dec(encoded);
        assert_eq!(decoded, Some(123_456));
    }

    #[test]
    fn time_test_1() {
        let value = Some(123_456);
        let encoded = time::enc(value);
        let decoded = time::dec(encoded);
        assert_eq!(decoded, Some(123_456));
    }

    #[test]
    fn bool_slot_all_states() {
        assert_eq!(bool_from_value(0b00), Some(false));
        assert_eq!(bool_from_value(0b01), Some(true));
        assert_eq!(bool_from_value(0b10), None); // Error
        assert_eq!(bool_from_value(0b11), None); // Not available
        // Upper bits must be masked off
        assert_eq!(bool_from_value(0xFC), Some(false));
        assert_eq!(bool_from_value(0xFD), Some(true));

        assert_eq!(bool_to_value(Some(false)), 0b00);
        assert_eq!(bool_to_value(Some(true)), 0b01);
        assert_eq!(bool_to_value(None), 0b11);
    }

    #[test]
    fn all_slots_not_available_roundtrip() {
        assert_eq!(source_address::dec(0xFF), None);
        assert_eq!(source_address::enc(None), 0xFF);
        assert_eq!(count::dec(0xFF), None);
        assert_eq!(count::enc(None), 0xFF);
        assert_eq!(rotational_velocity::dec([0xFF; 2]), None);
        assert_eq!(rotational_velocity::enc(None), [0xFF; 2]);
        assert_eq!(temperature::dec([0xFF; 2]), None);
        assert_eq!(temperature::enc(None), [0xFF; 2]);
        assert_eq!(temperature2::dec(0xFF), None);
        assert_eq!(temperature2::enc(None), 0xFF);
        assert_eq!(electrical_current::dec(0xFF), None);
        assert_eq!(electrical_current::enc(None), 0xFF);
        assert_eq!(electrical_current2::dec(0xFF), None);
        assert_eq!(electrical_current2::enc(None), 0xFF);
        assert_eq!(electrical_voltage::dec([0xFF; 2]), None);
        assert_eq!(electrical_voltage::enc(None), [0xFF; 2]);
        assert_eq!(position_level::dec(0xFF), None);
        assert_eq!(position_level::enc(None), 0xFF);
        assert_eq!(position_level2::dec(0xFF), None);
        assert_eq!(position_level2::enc(None), 0xFF);
        assert_eq!(position_level3::dec(0xFF), None);
        assert_eq!(position_level3::enc(None), 0xFF);
        assert_eq!(pressure::dec(0xFF), None);
        assert_eq!(pressure::enc(None), 0xFF);
        assert_eq!(pressure2::dec(0xFF), None);
        assert_eq!(pressure2::enc(None), 0xFF);
        assert_eq!(pressure3::dec(0xFF), None);
        assert_eq!(pressure3::enc(None), 0xFF);
        assert_eq!(pressure4::dec([0xFF; 2]), None);
        assert_eq!(pressure4::enc(None), [0xFF; 2]);
        assert_eq!(pressure5::dec([0xFF; 2]), None);
        assert_eq!(pressure5::enc(None), [0xFF; 2]);
        assert_eq!(pressure6::dec(0xFF), None);
        assert_eq!(pressure6::enc(None), 0xFF);
        assert_eq!(liquid_fuel_usage::dec([0xFF; 4]), None);
        assert_eq!(liquid_fuel_usage::enc(None), [0xFF; 4]);
        assert_eq!(distance5m::dec([0xFF; 4]), None);
        assert_eq!(distance5m::enc(None), [0xFF; 4]);
        assert_eq!(distance::dec([0xFF; 4]), None);
        assert_eq!(distance::enc(None), [0xFF; 4]);
        assert_eq!(velocity_linear2::dec([0xFF; 2]), None);
        assert_eq!(velocity_linear2::enc(None), [0xFF; 2]);
        assert_eq!(time::dec([0xFF; 4]), None);
        assert_eq!(time::enc(None), [0xFF; 4]);
        assert_eq!(minute_offset::dec(0xFF), None);
        assert_eq!(minute_offset::enc(None), 0xFF);
        assert_eq!(hour_offset::dec(0xFF), None);
        assert_eq!(hour_offset::enc(None), 0xFF);
        assert_eq!(id::dec(0xFF), None);
        assert_eq!(id::enc(None), 0xFF);
    }

    #[test]
    fn remaining_slots_roundtrip_and_boundaries() {
        assert_eq!(
            source_address::dec(source_address::enc(Some(0x28))),
            Some(0x28)
        );
        assert_eq!(
            electrical_current::dec(electrical_current::enc(Some(-125))),
            Some(-125)
        );
        assert_eq!(
            electrical_current::dec(electrical_current::enc(Some(125))),
            Some(125)
        );
        assert_eq!(
            electrical_current2::dec(electrical_current2::enc(Some(250))),
            Some(250)
        );
        assert_eq!(
            electrical_voltage::dec(electrical_voltage::enc(Some(24))),
            Some(24)
        );
        assert_eq!(
            electrical_voltage::dec(electrical_voltage::enc(Some(3212))),
            Some(3212)
        );
        assert_eq!(
            position_level3::dec(position_level3::enc(Some(125))),
            Some(125)
        );
        assert_eq!(pressure5::dec(pressure5::enc(Some(250))), Some(250));
        assert_eq!(
            velocity_linear2::dec(velocity_linear2::enc(Some(0))),
            Some(0)
        );
        assert_eq!(
            velocity_linear2::dec(velocity_linear2::enc(Some(120))),
            Some(120)
        );
        assert_eq!(
            velocity_linear2::dec(velocity_linear2::enc(Some(250))),
            Some(250)
        );
        assert_eq!(minute_offset::dec(minute_offset::enc(Some(-60))), Some(-60));
        assert_eq!(minute_offset::dec(minute_offset::enc(Some(60))), Some(60));
        assert_eq!(hour_offset::dec(hour_offset::enc(Some(-12))), Some(-12));
        assert_eq!(hour_offset::dec(hour_offset::enc(Some(14))), Some(14));
        assert_eq!(id::dec(id::enc(Some(250))), Some(250));
    }

    #[test]
    fn slots_clamp_out_of_range_inputs_on_encode() {
        // Out-of-spec values must clamp cleanly rather than wrapping around
        assert_eq!(temperature2::enc(Some(-100)), 0);
        assert_eq!(temperature2::enc(Some(500)), 250);
        assert_eq!(temperature::enc(Some(-500)), 0u16.to_le_bytes());
        assert_eq!(pressure::enc(Some(5000)), 250);
        assert_eq!(pressure3::enc(Some(5000)), 250);
        assert_eq!(pressure6::enc(Some(250)), 250);
        assert_eq!(position_level2::enc(Some(-128)), 0);
        assert_eq!(position_level2::enc(Some(127)), 250);
        assert_eq!(count::enc(Some(255)), 250);
    }

    #[test]
    fn slots_reject_error_and_out_of_range_indicators() {
        // 1-byte Error (0xFE) and OutOfRange (0xFB..=0xFD) return None
        assert_eq!(temperature2::dec(0xFE), None);
        assert_eq!(temperature2::dec(0xFB), None);
        assert_eq!(pressure::dec(0xFE), None);
        assert_eq!(position_level2::dec(0xFE), None);
        // source_address allows 0xFE (Null address) and only treats 0xFF as None
        assert_eq!(source_address::dec(0xFE), Some(0xFE));

        // 2-byte Error (0xFE00..=0xFEFF) and OutOfRange (0xFB00..=0xFDFF)
        assert_eq!(rotational_velocity::dec([0x00, 0xFE]), None);
        assert_eq!(temperature::dec([0xFF, 0xFE]), None);
        assert_eq!(pressure4::dec([0x00, 0xFB]), None);
        assert_eq!(velocity_linear2::dec([0x00, 0xFF]), None);

        // 4-byte Error (0xFE00_0000..=0xFEFF_FFFF) and OutOfRange (0xFB00_0000..=0xFDFF_FFFF)
        assert_eq!(distance::dec([0x00, 0x00, 0x00, 0xFE]), None);
        assert_eq!(distance5m::dec([0x00, 0x00, 0x00, 0xFB]), None);
        assert_eq!(liquid_fuel_usage::dec([0x00, 0x00, 0x00, 0xFF]), None);
        assert_eq!(time::dec([0x00, 0x00, 0x00, 0xFE]), None);
        assert_eq!(revolutions::dec([0x00, 0x00, 0x00, 0xFE]), None);
        assert_eq!(velocity_1kmh::dec(0xFE), None);
        assert_eq!(gear_ratio::dec([0x00, 0xFE]), None);
    }

    #[test]
    fn velocity_1kmh_revolutions_and_gear_ratio_roundtrip() {
        assert_eq!(velocity_1kmh::dec(velocity_1kmh::enc(Some(88))), Some(88));
        assert_eq!(velocity_1kmh::enc(Some(255)), 250);
        assert_eq!(velocity_1kmh::dec(velocity_1kmh::enc(None)), None);

        assert_eq!(
            revolutions::dec(revolutions::enc(Some(123_456_000))),
            Some(123_456_000)
        );
        assert_eq!(
            revolutions::dec(revolutions::enc(Some(4_211_081_215_000))),
            Some(4_211_081_215_000)
        );
        assert_eq!(revolutions::dec(revolutions::enc(None)), None);

        let ratio = gear_ratio::dec(gear_ratio::enc(Some(3.725))).expect("valid gear ratio");
        assert!((ratio - 3.725).abs() < 0.0015);
        assert_eq!(gear_ratio::dec(gear_ratio::enc(None)), None);
    }

    #[test]
    fn new_navigation_and_pressure_slots_roundtrip() {
        assert_eq!(pressure16::dec(pressure16::enc(Some(1600))), Some(1600));
        assert_eq!(pressure16::enc(Some(5000)), 250);
        assert_eq!(pressure16::dec(0xFE), None);
        assert_eq!(pressure16::dec(pressure16::enc(None)), None);

        assert_eq!(bearing_deg::dec(bearing_deg::enc(Some(359))), Some(359));
        assert_eq!(bearing_deg::dec(bearing_deg::enc(Some(900))), Some(501));
        assert_eq!(bearing_deg::dec([0x00, 0xFE]), None);

        assert_eq!(pitch_deg::dec(pitch_deg::enc(Some(-15))), Some(-15));
        assert_eq!(pitch_deg::dec(pitch_deg::enc(Some(0))), Some(0));
        assert_eq!(pitch_deg::dec(pitch_deg::enc(Some(25))), Some(25));
        assert_eq!(pitch_deg::dec(pitch_deg::enc(Some(999))), Some(301));
        assert_eq!(pitch_deg::dec(pitch_deg::enc(Some(-999))), Some(-200));
        assert_eq!(pitch_deg::dec([0x00, 0xFE]), None);

        assert_eq!(altitude_m::dec(altitude_m::enc(Some(-100))), Some(-100));
        assert_eq!(altitude_m::dec(altitude_m::enc(Some(1500))), Some(1500));
        assert_eq!(altitude_m::dec(altitude_m::enc(Some(9999))), Some(5531));
        assert_eq!(altitude_m::dec(altitude_m::enc(Some(-9999))), Some(-2500));
        assert_eq!(altitude_m::dec([0x00, 0xFE]), None);
    }

    #[test]
    fn weight_wheel_speed_and_service_slots_roundtrip() {
        assert_eq!(
            weight_half_kg::dec(weight_half_kg::enc(Some(11_500))),
            Some(11_500)
        );
        assert_eq!(
            weight_half_kg::dec(weight_half_kg::enc(Some(40_000))),
            Some(32_127)
        );
        assert_eq!(weight_half_kg::dec([0x00, 0xFE]), None);
        assert_eq!(weight_half_kg::dec(weight_half_kg::enc(None)), None);

        assert_eq!(weight_2kg::dec(weight_2kg::enc(Some(36_000))), Some(36_000));
        assert_eq!(
            weight_2kg::dec(weight_2kg::enc(Some(200_000))),
            Some(128_510)
        );
        assert_eq!(weight_2kg::dec([0x00, 0xFF]), None);

        let rws = relative_wheel_speed::dec(relative_wheel_speed::enc(Some(-2.5)))
            .expect("valid relative wheel speed");
        assert!((rws - (-2.5)).abs() < 0.001);
        assert_eq!(
            relative_wheel_speed::dec(relative_wheel_speed::enc(Some(0.0))),
            Some(0.0)
        );
        assert_eq!(
            relative_wheel_speed::enc(Some(f32::NAN)),
            crate::PDU_NOT_AVAILABLE
        );
        assert_eq!(relative_wheel_speed::dec(0xFE), None);

        assert_eq!(
            service_distance_km::dec(service_distance_km::enc(Some(-500))),
            Some(-500)
        );
        assert_eq!(
            service_distance_km::dec(service_distance_km::enc(Some(25_000))),
            Some(25_000)
        );
        assert_eq!(service_distance_km::dec([0x00, 0xFE]), None);

        assert_eq!(
            service_delay_hr::dec(service_delay_hr::enc(Some(-100))),
            Some(-100)
        );
        assert_eq!(
            service_delay_hr::dec(service_delay_hr::enc(Some(500))),
            Some(500)
        );
        assert_eq!(service_delay_hr::dec([0x00, 0xFE]), None);
    }

    #[test]
    fn precision_fixed_point_lossless_and_signal_states() {
        use crate::Signal;

        // 1500.375 RPM = raw 12003 (0.125 rpm/bit) -> exact 1_500_375 mRPM
        assert_eq!(
            precision::rotational_velocity_milli_rpm(12_003u16.to_le_bytes()),
            Signal::Valid(1_500_375)
        );
        assert_eq!(
            precision::rotational_velocity_milli_rpm([0x00, 0xFE]),
            Signal::Error
        );
        assert_eq!(
            precision::rotational_velocity_milli_rpm([0x00, 0xFB]),
            Signal::OutOfRange
        );
        assert_eq!(
            precision::rotational_velocity_milli_rpm([0xFF, 0xFF]),
            Signal::NotAvailable
        );

        // 25.5 °C = raw (25 + 273) * 32 + 16 = 9552 -> exact 25_500 m°C
        assert_eq!(
            precision::temperature_milli_c(9_552u16.to_le_bytes()),
            Signal::Valid(25_500)
        );
        // -40.0 °C = raw (273 - 40) * 32 = 7456 -> exact -40_000 m°C
        assert_eq!(
            precision::temperature_milli_c(7_456u16.to_le_bytes()),
            Signal::Valid(-40_000)
        );
        assert_eq!(precision::temperature_milli_c([0x00, 0xFE]), Signal::Error);

        // 80.5 km/h = raw 80 * 256 + 128 = 20608 -> 80_500 mkm/h
        assert_eq!(
            precision::velocity_milli_kmh(20_608u16.to_le_bytes()),
            Signal::Valid(80_500)
        );
        assert_eq!(
            precision::velocity_milli_kmh([0xFF, 0xFF]),
            Signal::NotAvailable
        );

        // 24.35 V = raw 487 -> 24_350 mV
        assert_eq!(
            precision::voltage_milli_v(487u16.to_le_bytes()),
            Signal::Valid(24_350)
        );
        assert_eq!(precision::voltage_milli_v([0x00, 0xFC]), Signal::OutOfRange);

        // 62.4% = raw 156 -> 624 deci-%
        assert_eq!(
            precision::position_level_deci_percent(156),
            Signal::Valid(624)
        );
        assert_eq!(precision::position_level_deci_percent(0xFE), Signal::Error);
        assert_eq!(
            precision::position_level_deci_percent(0xFF),
            Signal::NotAvailable
        );

        // +12.5 kPa = raw (250 + 12) * 128 + 64 = 33600 -> 12_500 Pa
        assert_eq!(
            precision::pressure4_pa(33_600u16.to_le_bytes()),
            Signal::Valid(12_500)
        );

        // 100.375 m = raw (2500 + 100) * 8 + 3 = 20803 -> 100_375 mm
        assert_eq!(
            precision::altitude_mm(20_803u16.to_le_bytes()),
            Signal::Valid(100_375)
        );
    }
}
