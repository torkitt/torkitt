//! Versions sémantiques des schémas et contrats TORKITT.

use std::fmt;
use std::str::FromStr;

/// Version sémantique `MAJOR.MINOR.PATCH` d'un schéma UAG ou d'un contrat UAC.
///
/// La compatibilité suit les règles UAC : deux versions sont compatibles si
/// elles partagent la même version majeure (ou, avant 1.0, la même mineure).
///
/// ```
/// use torkitt_core::SchemaVersion;
///
/// let v1: SchemaVersion = "1.2.0".parse().unwrap();
/// let v2: SchemaVersion = "1.4.1".parse().unwrap();
/// assert!(v2.is_compatible_with(&v1));
/// assert!(!"2.0.0".parse::<SchemaVersion>().unwrap().is_compatible_with(&v1));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SchemaVersion {
    /// Version majeure : incrémentée lors d'un changement incompatible.
    pub major: u64,
    /// Version mineure : ajout compatible.
    pub minor: u64,
    /// Version de correctif.
    pub patch: u64,
}

/// Erreur d'analyse d'une [`SchemaVersion`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionError(String);

impl fmt::Display for VersionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid version {:?}: expected MAJOR.MINOR.PATCH",
            self.0
        )
    }
}

impl std::error::Error for VersionError {}

impl SchemaVersion {
    /// Construit une version.
    pub const fn new(major: u64, minor: u64, patch: u64) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }

    /// Indique si `self` peut remplacer `required` sans rupture de compatibilité.
    pub fn is_compatible_with(&self, required: &Self) -> bool {
        if self.major != required.major {
            return false;
        }
        if self.major == 0 {
            return self.minor == required.minor && self.patch >= required.patch;
        }
        (self.minor, self.patch) >= (required.minor, required.patch)
    }
}

impl FromStr for SchemaVersion {
    type Err = VersionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let err = || VersionError(s.to_owned());
        let mut parts = s.split('.');
        let mut next = || -> Result<u64, VersionError> {
            let p = parts.next().ok_or_else(err)?;
            if p.is_empty() || (p.len() > 1 && p.starts_with('0')) {
                return Err(err());
            }
            p.parse().map_err(|_| err())
        };
        let v = Self::new(next()?, next()?, next()?);
        if parts.next().is_some() {
            return Err(err());
        }
        Ok(v)
    }
}

impl fmt::Display for SchemaVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_displays() {
        let v: SchemaVersion = "1.0.0".parse().unwrap();
        assert_eq!(v, SchemaVersion::new(1, 0, 0));
        assert_eq!(v.to_string(), "1.0.0");
    }

    #[test]
    fn rejects_malformed() {
        for bad in ["", "1", "1.0", "1.0.0.0", "a.b.c", "01.0.0", "1..0"] {
            assert!(bad.parse::<SchemaVersion>().is_err(), "{bad}");
        }
    }

    #[test]
    fn compatibility_rules() {
        let v = SchemaVersion::new;
        assert!(v(1, 3, 0).is_compatible_with(&v(1, 2, 5)));
        assert!(!v(1, 1, 0).is_compatible_with(&v(1, 2, 0)));
        assert!(!v(2, 0, 0).is_compatible_with(&v(1, 9, 9)));
        assert!(v(0, 2, 3).is_compatible_with(&v(0, 2, 1)));
        assert!(!v(0, 3, 0).is_compatible_with(&v(0, 2, 0)));
    }
}
