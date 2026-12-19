//! Identifiants validés des éléments TORKITT (nœuds UAG, contrats UAC, modules).

use std::fmt;
use std::str::FromStr;

/// Longueur maximale d'un identifiant.
const MAX_LEN: usize = 128;

/// Identifiant validé, au format *kebab-case* : lettres minuscules ASCII,
/// chiffres et tirets, commençant par une lettre, sans tiret final ni double tiret.
///
/// ```
/// use torkitt_core::Identifier;
///
/// let id: Identifier = "user-service".parse().unwrap();
/// assert_eq!(id.as_str(), "user-service");
/// assert!("User_Service".parse::<Identifier>().is_err());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Identifier(String);

/// Erreur de validation d'un [`Identifier`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdentifierError {
    /// L'identifiant est vide.
    Empty,
    /// L'identifiant dépasse la longueur maximale autorisée.
    TooLong(usize),
    /// L'identifiant ne commence pas par une lettre minuscule.
    InvalidStart(char),
    /// L'identifiant contient un caractère interdit.
    InvalidChar(char),
    /// L'identifiant se termine par un tiret ou contient un double tiret.
    InvalidHyphen,
}

impl fmt::Display for IdentifierError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "identifier is empty"),
            Self::TooLong(n) => write!(f, "identifier is {n} characters long (max {MAX_LEN})"),
            Self::InvalidStart(c) => write!(f, "identifier must start with a-z, found {c:?}"),
            Self::InvalidChar(c) => write!(f, "identifier contains invalid character {c:?}"),
            Self::InvalidHyphen => {
                write!(f, "identifier must not end with '-' or contain '--'")
            }
        }
    }
}

impl std::error::Error for IdentifierError {}

impl Identifier {
    /// Valide et construit un identifiant.
    pub fn new(value: impl Into<String>) -> Result<Self, IdentifierError> {
        let value = value.into();
        let mut chars = value.chars();
        let first = chars.next().ok_or(IdentifierError::Empty)?;
        if value.len() > MAX_LEN {
            return Err(IdentifierError::TooLong(value.len()));
        }
        if !first.is_ascii_lowercase() {
            return Err(IdentifierError::InvalidStart(first));
        }
        if let Some(c) =
            chars.find(|c| !(c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '-'))
        {
            return Err(IdentifierError::InvalidChar(c));
        }
        if value.ends_with('-') || value.contains("--") {
            return Err(IdentifierError::InvalidHyphen);
        }
        Ok(Self(value))
    }

    /// Représentation textuelle de l'identifiant.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for Identifier {
    type Err = IdentifierError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

impl fmt::Display for Identifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl AsRef<str> for Identifier {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_kebab_case() {
        for ok in ["a", "agri-platform", "user-service", "v2-api"] {
            assert!(Identifier::new(ok).is_ok(), "{ok}");
        }
    }

    #[test]
    fn rejects_invalid() {
        assert_eq!(Identifier::new(""), Err(IdentifierError::Empty));
        assert_eq!(
            Identifier::new("1abc"),
            Err(IdentifierError::InvalidStart('1'))
        );
        assert_eq!(
            Identifier::new("Abc"),
            Err(IdentifierError::InvalidStart('A'))
        );
        assert_eq!(
            Identifier::new("a_b"),
            Err(IdentifierError::InvalidChar('_'))
        );
        assert_eq!(Identifier::new("a-"), Err(IdentifierError::InvalidHyphen));
        assert_eq!(Identifier::new("a--b"), Err(IdentifierError::InvalidHyphen));
        assert_eq!(
            Identifier::new("a".repeat(MAX_LEN + 1)),
            Err(IdentifierError::TooLong(MAX_LEN + 1))
        );
    }
}
