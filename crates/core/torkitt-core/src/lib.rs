//! # torkitt-core
//!
//! Core Engine (E01) de TORKITT : fondations et primitives partagées par tous
//! les moteurs. Cette crate ne dépend d'aucun moteur spécialisé
//! (règle d'architecture n°1).

#![doc(html_root_url = "https://docs.rs/torkitt-core/0.1.0")]

mod identifier;
mod version;

pub use identifier::{Identifier, IdentifierError};
pub use version::{SchemaVersion, VersionError};

/// Version courante des formats déclaratifs TORKITT (UAG, UAC).
pub const API_VERSION: &str = "torkitt.dev/v1";

/// Nom officiel du projet.
pub const NAME: &str = "TORKITT";

/// Signification officielle du sigle (ADR-004).
pub const EXPANSION: &str =
    "Technology Orchestration, Runtime, Knowledge, Integration & Transformation";

/// Version de la crate `torkitt-core`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_is_stable() {
        assert_eq!(NAME, "TORKITT");
        assert!(EXPANSION.starts_with("Technology Orchestration"));
        assert_eq!(API_VERSION, "torkitt.dev/v1");
    }
}
