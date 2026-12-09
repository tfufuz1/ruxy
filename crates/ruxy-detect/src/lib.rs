//! Inhaltstyp, Sprache und Secret-Scanner (Schicht E1, Meilenstein M2).
//!
//! - [`detect`] erkennt Art und Sprache eines Textes (FR-CAP-009).
//! - [`scan`] findet Geheimnisse und setzt damit `sensitive` (FR-SEC-001).
//!
//! Beides ist rein und deterministisch: keine Datei-, Netz-, Zeit- oder
//! Zufalls-APIs, keine Telemetrie.

pub mod kind;
pub mod secrets;

pub use kind::{Detection, detect, detect_kind, detect_language};
pub use secrets::{Finding, ScanConfig, SecretKind, is_sensitive, mask, scan, scan_with};
