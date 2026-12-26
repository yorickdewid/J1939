pub fn bool_from_value(value: u8) -> Option<bool> {
    match value & 0b11 {
        0b00 => Some(false),
        0b01 => Some(true),
        _ => None,
    }
}

pub fn bool_to_value(value: Option<bool>) -> u8 {
    match value {
        Some(false) => 0b00,
        Some(true) => 0b01,
        None => 0b11,
    }
}

struct Param {
    scale: f32,
    offset: f32,
    limit_lower: f32,
    limit_upper: f32,
}

impl Param {
    #[inline]
    fn dec(&self, v: f32) -> f32 {
        (v * self.scale + self.offset).clamp(self.limit_lower, self.limit_upper)
    }

    #[inline]
    fn enc(&self, v: f32) -> f32 {
        (v.clamp(self.limit_lower, self.limit_upper) - self.offset) / self.scale
    }
}

struct Param64 {
    scale: f64,
    offset: f64,
    limit_lower: f64,
    limit_upper: f64,
}

impl Param64 {
    #[inline]
    fn dec(&self, v: f64) -> f64 {
        (v * self.scale + self.offset).clamp(self.limit_lower, self.limit_upper)
    }

    #[inline]
    fn enc(&self, v: f64) -> f64 {
        (v.clamp(self.limit_lower, self.limit_upper) - self.offset) / self.scale
    }
}

pub mod source_address {
    const RESOLUTION: super::Param = super::Param {
        scale: 1.0,
        offset: 0.0,
        limit_lower: 0.0,
        limit_upper: 255.0,
    };

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn dec(value: u8) -> Option<u8> {
        if value == crate::PDU_NOT_AVAILABLE {
            return None;
        }

        Some(RESOLUTION.dec(f32::from(value)) as u8)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn enc(value: Option<u8>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| {
            RESOLUTION.enc(f32::from(v)) as u8
        })
    }
}

pub mod count {
    const RESOLUTION: super::Param = super::Param {
        scale: 1.0,
        offset: 0.0,
        limit_lower: 0.0,
        limit_upper: 250.0,
    };

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn dec(value: u8) -> Option<u8> {
        let raw = crate::classify_u8(value).ok()?;
        Some(RESOLUTION.dec(f32::from(raw)) as u8)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn enc(value: Option<u8>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| {
            RESOLUTION.enc(f32::from(v)) as u8
        })
    }
}

pub mod rotational_velocity {
    const RESOLUTION: super::Param = super::Param {
        scale: 0.125,
        offset: 0.0,
        limit_lower: 0.0,
        limit_upper: 8031.875,
    };

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn dec(value: [u8; 2]) -> Option<u16> {
        let raw = crate::classify_u16(value).ok()?;
        Some(RESOLUTION.dec(f32::from(raw)) as u16)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn enc(value: Option<u16>) -> [u8; 2] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 2], |v| {
            (RESOLUTION.enc(f32::from(v)) as u16).to_le_bytes()
        })
    }
}

pub mod temperature {
    const RESOLUTION: super::Param = super::Param {
        scale: 0.03125,
        offset: -273.0,
        limit_lower: -273.0,
        limit_upper: 1_734.968_8,
    };

    #[allow(clippy::cast_possible_truncation)]
    pub fn dec(value: [u8; 2]) -> Option<i16> {
        let raw = crate::classify_u16(value).ok()?;
        Some(RESOLUTION.dec(f32::from(raw)) as i16)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn enc(value: Option<i16>) -> [u8; 2] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 2], |v| {
            (RESOLUTION.enc(f32::from(v)) as u16).to_le_bytes()
        })
    }
}

pub mod temperature2 {
    const RESOLUTION: super::Param = super::Param {
        scale: 1.0,
        offset: -40.0,
        limit_lower: -40.0,
        limit_upper: 210.0,
    };

    #[allow(clippy::cast_possible_truncation)]
    pub fn dec(value: u8) -> Option<i16> {
        let raw = crate::classify_u8(value).ok()?;
        Some(RESOLUTION.dec(f32::from(raw)) as i16)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn enc(value: Option<i16>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| {
            RESOLUTION.enc(f32::from(v)) as u8
        })
    }
}

pub mod electrical_current {
    const RESOLUTION: super::Param = super::Param {
        scale: 1.0,
        offset: -125.0,
        limit_lower: -125.0,
        limit_upper: 125.0,
    };

    #[allow(clippy::cast_possible_truncation)]
    pub fn dec(value: u8) -> Option<i8> {
        let raw = crate::classify_u8(value).ok()?;
        Some(RESOLUTION.dec(f32::from(raw)) as i8)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn enc(value: Option<i8>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| {
            RESOLUTION.enc(f32::from(v)) as u8
        })
    }
}

pub mod electrical_current2 {
    const RESOLUTION: super::Param = super::Param {
        scale: 1.0,
        offset: 0.0,
        limit_lower: 0.0,
        limit_upper: 250.0,
    };

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn dec(value: u8) -> Option<u8> {
        let raw = crate::classify_u8(value).ok()?;
        Some(RESOLUTION.dec(f32::from(raw)) as u8)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn enc(value: Option<u8>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| {
            RESOLUTION.enc(f32::from(v)) as u8
        })
    }
}

pub mod electrical_voltage {
    const RESOLUTION: super::Param = super::Param {
        scale: 0.05,
        offset: 0.0,
        limit_lower: 0.0,
        limit_upper: 3212.75,
    };

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn dec(value: [u8; 2]) -> Option<u16> {
        let raw = crate::classify_u16(value).ok()?;
        Some(RESOLUTION.dec(f32::from(raw)) as u16)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn enc(value: Option<u16>) -> [u8; 2] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 2], |v| {
            (RESOLUTION.enc(f32::from(v)) as u16).to_le_bytes()
        })
    }
}

pub mod position_level {
    const RESOLUTION: super::Param = super::Param {
        scale: 0.4,
        offset: 0.0,
        limit_lower: 0.0,
        limit_upper: 100.5,
    };

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn dec(value: u8) -> Option<u8> {
        let raw = crate::classify_u8(value).ok()?;
        Some(RESOLUTION.dec(f32::from(raw)) as u8)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn enc(value: Option<u8>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| {
            RESOLUTION.enc(f32::from(v)) as u8
        })
    }
}

pub mod position_level2 {
    const RESOLUTION: super::Param = super::Param {
        scale: 1.0,
        offset: -125.0,
        limit_lower: -125.0,
        limit_upper: 125.0,
    };

    #[allow(clippy::cast_possible_truncation)]
    pub fn dec(value: u8) -> Option<i8> {
        let raw = crate::classify_u8(value).ok()?;
        Some(RESOLUTION.dec(f32::from(raw)) as i8)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn enc(value: Option<i8>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| {
            RESOLUTION.enc(f32::from(v)) as u8
        })
    }
}

pub mod position_level3 {
    const RESOLUTION: super::Param = super::Param {
        scale: 1.0,
        offset: 0.0,
        limit_lower: 0.0,
        limit_upper: 125.0,
    };

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn dec(value: u8) -> Option<u8> {
        let raw = crate::classify_u8(value).ok()?;
        Some(RESOLUTION.dec(f32::from(raw)) as u8)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn enc(value: Option<u8>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| {
            RESOLUTION.enc(f32::from(v)) as u8
        })
    }
}

pub mod pressure {
    const RESOLUTION: super::Param = super::Param {
        scale: 4.0,
        offset: 0.0,
        limit_lower: 0.0,
        limit_upper: 1000.0,
    };

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn dec(value: u8) -> Option<u16> {
        let raw = crate::classify_u8(value).ok()?;
        Some(RESOLUTION.dec(f32::from(raw)) as u16)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn enc(value: Option<u16>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| {
            RESOLUTION.enc(f32::from(v)) as u8
        })
    }
}

pub mod pressure2 {
    const RESOLUTION: super::Param = super::Param {
        scale: 0.05,
        offset: 0.0,
        limit_lower: 0.0,
        limit_upper: 12.5,
    };

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn dec(value: u8) -> Option<u8> {
        let raw = crate::classify_u8(value).ok()?;
        Some(RESOLUTION.dec(f32::from(raw)) as u8)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn enc(value: Option<u8>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| {
            RESOLUTION.enc(f32::from(v)) as u8
        })
    }
}

pub mod pressure3 {
    const RESOLUTION: super::Param = super::Param {
        scale: 2.0,
        offset: 0.0,
        limit_lower: 0.0,
        limit_upper: 500.0,
    };

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn dec(value: u8) -> Option<u16> {
        let raw = crate::classify_u8(value).ok()?;
        Some(RESOLUTION.dec(f32::from(raw)) as u16)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn enc(value: Option<u16>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| {
            RESOLUTION.enc(f32::from(v)) as u8
        })
    }
}

pub mod pressure4 {
    const RESOLUTION: super::Param = super::Param {
        scale: 1.0 / 128.0,
        offset: -250.0,
        limit_lower: -250.0,
        limit_upper: 251.99,
    };

    #[allow(clippy::cast_possible_truncation)]
    pub fn dec(value: [u8; 2]) -> Option<i16> {
        let raw = crate::classify_u16(value).ok()?;
        Some(RESOLUTION.dec(f32::from(raw)) as i16)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn enc(value: Option<i16>) -> [u8; 2] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 2], |v| {
            (RESOLUTION.enc(f32::from(v)) as u16).to_le_bytes()
        })
    }
}

pub mod pressure5 {
    const RESOLUTION: super::Param = super::Param {
        scale: 1.0 / 256.0,
        offset: 0.0,
        limit_lower: 0.0,
        limit_upper: 251.0,
    };

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn dec(value: [u8; 2]) -> Option<u16> {
        let raw = crate::classify_u16(value).ok()?;
        Some(RESOLUTION.dec(f32::from(raw)) as u16)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn enc(value: Option<u16>) -> [u8; 2] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 2], |v| {
            (RESOLUTION.enc(f32::from(v)) as u16).to_le_bytes()
        })
    }
}

/// Pressure with 0.5 kPa/bit resolution (0 to 125 kPa).
pub mod pressure6 {
    const RESOLUTION: super::Param = super::Param {
        scale: 0.5,
        offset: 0.0,
        limit_lower: 0.0,
        limit_upper: 125.0,
    };

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn dec(value: u8) -> Option<u8> {
        let raw = crate::classify_u8(value).ok()?;
        Some(RESOLUTION.dec(f32::from(raw)) as u8)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn enc(value: Option<u8>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| {
            RESOLUTION.enc(f32::from(v)) as u8
        })
    }
}

pub mod liquid_fuel_usage {
    const RESOLUTION: super::Param64 = super::Param64 {
        scale: 0.5,
        offset: 0.0,
        limit_lower: 0.0,
        limit_upper: 2_105_540_607.5,
    };

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn dec(value: [u8; 4]) -> Option<u32> {
        let raw = crate::classify_u32(value).ok()?;
        Some(RESOLUTION.dec(f64::from(raw)) as u32)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn enc(value: Option<u32>) -> [u8; 4] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 4], |v| {
            (RESOLUTION.enc(f64::from(v)) as u32).to_le_bytes()
        })
    }
}

// High-resolution distance: SAEds09 (5 m/bit), used in PGN 65217
pub mod distance5m {
    const RESOLUTION: super::Param64 = super::Param64 {
        scale: 5.0,
        offset: 0.0,
        limit_lower: 0.0,
        limit_upper: 21_055_406_075.0,
    };

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn dec(value: [u8; 4]) -> Option<u64> {
        let raw = crate::classify_u32(value).ok()?;
        Some(RESOLUTION.dec(f64::from(raw)) as u64)
    }

    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    pub fn enc(value: Option<u64>) -> [u8; 4] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 4], |v| {
            (RESOLUTION.enc(v as f64) as u32).to_le_bytes()
        })
    }
}

pub mod distance {
    const RESOLUTION: super::Param64 = super::Param64 {
        scale: 0.125,
        offset: 0.0,
        limit_lower: 0.0,
        limit_upper: 526_385_151.9,
    };

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn dec(value: [u8; 4]) -> Option<u32> {
        let raw = crate::classify_u32(value).ok()?;
        Some(RESOLUTION.dec(f64::from(raw)) as u32)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn enc(value: Option<u32>) -> [u8; 4] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 4], |v| {
            (RESOLUTION.enc(f64::from(v)) as u32).to_le_bytes()
        })
    }
}

// Linear velocity SAEvl02 (1/256 km/h per bit), used in PGN 65132 bytes 7-8
pub mod velocity_linear2 {
    const RESOLUTION: super::Param = super::Param {
        scale: 1.0 / 256.0,
        offset: 0.0,
        limit_lower: 0.0,
        limit_upper: 250.996_1,
    };

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn dec(value: [u8; 2]) -> Option<u16> {
        let raw = crate::classify_u16(value).ok()?;
        Some(RESOLUTION.dec(f32::from(raw)) as u16)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn enc(value: Option<u16>) -> [u8; 2] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 2], |v| {
            (RESOLUTION.enc(f32::from(v)) as u16).to_le_bytes()
        })
    }
}

pub mod time {
    const RESOLUTION: super::Param64 = super::Param64 {
        scale: 0.05,
        offset: 0.0,
        limit_lower: 0.0,
        limit_upper: 210_554_060.75,
    };

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn dec(value: [u8; 4]) -> Option<u32> {
        let raw = crate::classify_u32(value).ok()?;
        Some(RESOLUTION.dec(f64::from(raw)) as u32)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn enc(value: Option<u32>) -> [u8; 4] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 4], |v| {
            (RESOLUTION.enc(f64::from(v)) as u32).to_le_bytes()
        })
    }
}

// Offsets for Time/Date local offsets
pub mod minute_offset {
    const RESOLUTION: super::Param = super::Param {
        scale: 1.0,
        offset: -125.0,
        limit_lower: -125.0,
        limit_upper: 125.0,
    };

    #[allow(clippy::cast_possible_truncation)]
    pub fn dec(value: u8) -> Option<i8> {
        let raw = crate::classify_u8(value).ok()?;
        Some(RESOLUTION.dec(f32::from(raw)) as i8)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn enc(value: Option<i8>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| {
            RESOLUTION.enc(f32::from(v)) as u8
        })
    }
}

pub mod hour_offset {
    const RESOLUTION: super::Param = super::Param {
        scale: 1.0,
        offset: -125.0,
        limit_lower: -125.0,
        limit_upper: 125.0,
    };

    #[allow(clippy::cast_possible_truncation)]
    pub fn dec(value: u8) -> Option<i8> {
        let raw = crate::classify_u8(value).ok()?;
        Some(RESOLUTION.dec(f32::from(raw)) as i8)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn enc(value: Option<i8>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| {
            RESOLUTION.enc(f32::from(v)) as u8
        })
    }
}

pub mod id {
    const RESOLUTION: super::Param = super::Param {
        scale: 1.0,
        offset: 0.0,
        limit_lower: 0.0,
        limit_upper: 250.0,
    };

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn dec(value: u8) -> Option<u8> {
        let raw = crate::classify_u8(value).ok()?;
        Some(RESOLUTION.dec(f32::from(raw)) as u8)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn enc(value: Option<u8>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| {
            RESOLUTION.enc(f32::from(v)) as u8
        })
    }
}

/// Linear velocity with 1 km/h per bit resolution (`0..=250` km/h, `SAEvl04`), e.g. SPN 86.
pub mod velocity_1kmh {
    pub fn dec(value: u8) -> Option<u8> {
        crate::classify_u8(value).ok()
    }

    pub fn enc(value: Option<u8>) -> u8 {
        value.map_or(crate::PDU_NOT_AVAILABLE, |v| v.min(250))
    }
}

/// Engine revolutions with 1000 r/bit resolution (`0..=4_211_081_215_000` r), e.g. SPN 249.
pub mod revolutions {
    const MAX_RAW: u64 = 0xFAFF_FFFF;

    pub fn dec(value: [u8; 4]) -> Option<u64> {
        let raw = crate::classify_u32(value).ok()?;
        Some(u64::from(raw) * 1000)
    }

    #[allow(clippy::cast_possible_truncation)]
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

    pub fn dec(value: [u8; 2]) -> Option<f32> {
        let raw = crate::classify_u16(value).ok()?;
        Some(f32::from(raw) * 0.001)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn enc(value: Option<f32>) -> [u8; 2] {
        value.map_or([crate::PDU_NOT_AVAILABLE; 2], |v| {
            let clamped = v.clamp(0.0, MAX_RATIO);
            let raw = (clamped * 1000.0 + 0.5) as u16;
            raw.to_le_bytes()
        })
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
}
