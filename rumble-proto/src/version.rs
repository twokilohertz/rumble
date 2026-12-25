use std::fmt;

/// Mumble's version-v2 representation.
///
/// The bit layout is defined by Mumble's [`Version.h`](https://github.com/mumble-voip/mumble/blob/f9f2d1b63b15883a470d1abe184342fe509b6dfb/src/Version.h#L25-L75):
/// major, minor, patch, and reserved/unused each occupy 16 bits, from most to
/// least significant.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct Version(u64);

impl Version {
    pub const UNKNOWN: Self = Self(0);

    pub const fn new(major: u16, minor: u16, patch: u16) -> Self {
        Self(((major as u64) << 48) | ((minor as u64) << 32) | ((patch as u64) << 16))
    }

    pub const fn from_u64(raw: u64) -> Self {
        Self(raw)
    }

    pub const fn as_u64(self) -> u64 {
        self.0
    }

    pub const fn major(self) -> u16 {
        (self.0 >> 48) as u16
    }

    pub const fn minor(self) -> u16 {
        (self.0 >> 32) as u16
    }

    pub const fn patch(self) -> u16 {
        (self.0 >> 16) as u16
    }

    pub const fn is_unknown(self) -> bool {
        self.0 == 0
    }
}

impl From<u64> for Version {
    fn from(raw: u64) -> Self {
        Self::from_u64(raw)
    }
}

impl From<Version> for u64 {
    fn from(version: Version) -> Self {
        version.as_u64()
    }
}

impl fmt::Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_unknown() {
            formatter.write_str("unknown")
        } else {
            write!(
                formatter,
                "{}.{}.{}",
                self.major(),
                self.minor(),
                self.patch()
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Version;

    #[test]
    fn version_v2_uses_mumble_bit_layout() {
        let version = Version::new(1, 5, 735);
        let expected = (1_u64 << 48) | (5_u64 << 32) | (735_u64 << 16);

        assert_eq!(version.as_u64(), expected);
        assert_eq!(version.major(), 1);
        assert_eq!(version.minor(), 5);
        assert_eq!(version.patch(), 735);
        assert_eq!(version.to_string(), "1.5.735");
    }

    #[test]
    fn version_v2_preserves_reserved_bits() {
        let raw = Version::new(1, 5, 735).as_u64() | 0xffff;
        let version = Version::from_u64(raw);

        assert_eq!(version.as_u64(), raw);
        assert_eq!(version.to_string(), "1.5.735");
    }

    #[test]
    fn zero_is_unknown() {
        assert!(Version::UNKNOWN.is_unknown());
        assert_eq!(Version::UNKNOWN.to_string(), "unknown");
    }
}
