/// Error returned when decoding a J1939 PDU or frame payload fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum DecodeError {
    /// The input slice was shorter than required for this message type.
    InvalidLength {
        /// Minimum number of bytes required.
        expected: usize,
        /// Actual number of bytes provided.
        actual: usize,
    },
    /// The payload contained an invalid control byte, field encoding, or format.
    InvalidData,
    /// The destination buffer was too small to encode the message.
    BufferTooSmall {
        /// Minimum buffer length required.
        required: usize,
        /// Actual buffer length provided.
        available: usize,
    },
}

impl core::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidLength { expected, actual } => {
                write!(
                    f,
                    "PDU too short: expected at least {expected} bytes, got {actual}"
                )
            }
            Self::InvalidData => write!(f, "invalid J1939 PDU data"),
            Self::BufferTooSmall {
                required,
                available,
            } => write!(
                f,
                "output buffer too small: required {required} bytes, got {available}"
            ),
        }
    }
}

impl core::error::Error for DecodeError {}

/// SAE J1939-71 signal status distinguishing valid measurements from special
/// protocol indicators (`Error`, `NotAvailable`, and `OutOfRange` / reserved).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Signal<T> {
    /// Signal is within the valid SAE J1939 operational range.
    Valid(T),
    /// SAE J1939 Error indicator (`0xFE` / `0xFE00..=0xFEFF` / `0xFE00_0000..=0xFEFF_FFFF` / `0b10`).
    Error,
    /// SAE J1939 Not Available indicator (`0xFF` / `0xFF00..=0xFFFF` / `0xFF00_0000..=0xFFFF_FFFF` / `0b11`).
    NotAvailable,
    /// Value falls in the SAE J1939 parameter-specific / reserved out-of-spec range
    /// (`0xFB..=0xFD` / `0xFB00..=0xFDFF` / `0xFB00_0000..=0xFDFF_FFFF`).
    OutOfRange,
}

impl<T> Signal<T> {
    /// Converts `Signal::Valid(v)` into `Some(v)` and any indicator into `None`.
    #[inline]
    #[must_use]
    pub fn ok(self) -> Option<T> {
        match self {
            Self::Valid(v) => Some(v),
            Self::Error | Self::NotAvailable | Self::OutOfRange => None,
        }
    }

    /// Returns `true` if the signal holds a valid value.
    #[inline]
    #[must_use]
    pub const fn is_valid(&self) -> bool {
        matches!(self, Self::Valid(_))
    }

    /// Returns `true` if the signal is an SAE J1939 Error indicator.
    #[inline]
    #[must_use]
    pub const fn is_error(&self) -> bool {
        matches!(self, Self::Error)
    }

    /// Returns `true` if the signal is Not Available.
    #[inline]
    #[must_use]
    pub const fn is_not_available(&self) -> bool {
        matches!(self, Self::NotAvailable)
    }

    /// Returns `true` if the signal is in the reserved / parameter-specific out-of-spec range.
    #[inline]
    #[must_use]
    pub const fn is_out_of_range(&self) -> bool {
        matches!(self, Self::OutOfRange)
    }

    /// Returns the valid value or a provided default.
    #[inline]
    #[must_use]
    pub fn unwrap_or(self, default: T) -> T {
        match self {
            Self::Valid(v) => v,
            Self::Error | Self::NotAvailable | Self::OutOfRange => default,
        }
    }

    /// Maps a `Signal<T>` to `Signal<U>` by applying a function to a valid value.
    #[inline]
    #[must_use]
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Signal<U> {
        match self {
            Self::Valid(v) => Signal::Valid(f(v)),
            Self::Error => Signal::Error,
            Self::NotAvailable => Signal::NotAvailable,
            Self::OutOfRange => Signal::OutOfRange,
        }
    }
}

/// Classifies a 2-bit SAE J1939 discrete signal (low 2 bits of `raw`).
#[inline]
#[must_use]
pub const fn classify_2bit(raw: u8) -> Signal<bool> {
    match raw & 0b11 {
        0b00 => Signal::Valid(false),
        0b01 => Signal::Valid(true),
        0b10 => Signal::Error,
        _ => Signal::NotAvailable,
    }
}

/// Classifies a 1-byte SAE J1939-71 numeric parameter per Table 1 indicator ranges.
#[inline]
#[must_use]
pub const fn classify_u8(raw: u8) -> Signal<u8> {
    match raw {
        0x00..=0xFA => Signal::Valid(raw),
        0xFB..=0xFD => Signal::OutOfRange,
        0xFE => Signal::Error,
        0xFF => Signal::NotAvailable,
    }
}

/// Classifies a 2-byte little-endian SAE J1939-71 numeric parameter per Table 1 indicator ranges.
#[inline]
#[must_use]
pub const fn classify_u16(bytes: [u8; 2]) -> Signal<u16> {
    let raw = u16::from_le_bytes(bytes);
    match raw {
        0x0000..=0xFAFF => Signal::Valid(raw),
        0xFB00..=0xFDFF => Signal::OutOfRange,
        0xFE00..=0xFEFF => Signal::Error,
        0xFF00..=0xFFFF => Signal::NotAvailable,
    }
}

/// Classifies a 4-byte little-endian SAE J1939-71 numeric parameter per Table 1 indicator ranges.
#[inline]
#[must_use]
pub const fn classify_u32(bytes: [u8; 4]) -> Signal<u32> {
    let raw = u32::from_le_bytes(bytes);
    match raw {
        0x0000_0000..=0xFAFF_FFFF => Signal::Valid(raw),
        0xFB00_0000..=0xFDFF_FFFF => Signal::OutOfRange,
        0xFE00_0000..=0xFEFF_FFFF => Signal::Error,
        0xFF00_0000..=0xFFFF_FFFF => Signal::NotAvailable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_2bit_states() {
        assert_eq!(classify_2bit(0b00), Signal::Valid(false));
        assert_eq!(classify_2bit(0b01), Signal::Valid(true));
        assert_eq!(classify_2bit(0b10), Signal::Error);
        assert_eq!(classify_2bit(0b11), Signal::NotAvailable);
        assert!(classify_2bit(0b10).is_error());
        assert!(classify_2bit(0b11).is_not_available());
    }

    #[test]
    fn classify_u8_ranges() {
        assert_eq!(classify_u8(0x00), Signal::Valid(0));
        assert_eq!(classify_u8(0xFA), Signal::Valid(250));
        assert_eq!(classify_u8(0xFB), Signal::OutOfRange);
        assert_eq!(classify_u8(0xFD), Signal::OutOfRange);
        assert_eq!(classify_u8(0xFE), Signal::Error);
        assert_eq!(classify_u8(0xFF), Signal::NotAvailable);
    }

    #[test]
    fn classify_u16_ranges() {
        assert_eq!(classify_u16([0x00, 0x00]), Signal::Valid(0));
        assert_eq!(classify_u16([0xFF, 0xFA]), Signal::Valid(0xFAFF));
        assert_eq!(classify_u16([0x00, 0xFB]), Signal::OutOfRange);
        assert_eq!(classify_u16([0xFF, 0xFD]), Signal::OutOfRange);
        assert_eq!(classify_u16([0x00, 0xFE]), Signal::Error);
        assert_eq!(classify_u16([0xFF, 0xFE]), Signal::Error);
        assert_eq!(classify_u16([0x00, 0xFF]), Signal::NotAvailable);
        assert_eq!(classify_u16([0xFF, 0xFF]), Signal::NotAvailable);
    }

    #[test]
    fn classify_u32_ranges() {
        assert_eq!(classify_u32([0x00; 4]), Signal::Valid(0));
        assert_eq!(
            classify_u32([0xFF, 0xFF, 0xFF, 0xFA]),
            Signal::Valid(0xFAFF_FFFF)
        );
        assert_eq!(classify_u32([0x00, 0x00, 0x00, 0xFB]), Signal::OutOfRange);
        assert_eq!(classify_u32([0x00, 0x00, 0x00, 0xFE]), Signal::Error);
        assert_eq!(classify_u32([0x00, 0x00, 0x00, 0xFF]), Signal::NotAvailable);
        assert_eq!(classify_u32([0xFF; 4]), Signal::NotAvailable);
    }

    #[test]
    fn signal_helpers() {
        let valid = Signal::Valid(10u8).map(|v| v * 2);
        assert!(valid.is_valid());
        assert_eq!(valid.ok(), Some(20));
        assert_eq!(valid.unwrap_or(0), 20);

        let err: Signal<u8> = Signal::Error;
        assert!(err.is_error());
        assert_eq!(err.ok(), None);
        assert_eq!(err.unwrap_or(99), 99);

        let oor: Signal<u8> = Signal::OutOfRange;
        assert!(oor.is_out_of_range());
        assert_eq!(oor.map(|v| v + 1), Signal::OutOfRange);
    }
}
