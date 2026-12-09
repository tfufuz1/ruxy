//! Fehler des Speichers. Jeder Fehler lässt sich auf einen stabilen Fehlercode abbilden.

use ruxy_core::{ErrorCode, RuxyError};

/// Fehler beim Zugriff auf die Datenbank.
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    /// Fehler aus SQLite selbst (Sperre, Schema, I/O).
    #[error("Datenbankfehler: {0}")]
    Sqlite(#[from] rusqlite::Error),
    /// Gespeicherte Daten sind inkonsistent oder nicht lesbar.
    #[error("Datenbank beschädigt oder inkonsistent: {0}")]
    Corrupt(String),
    /// Fachlicher Fehler mit stabilem Code (z. B. Größengrenze).
    #[error(transparent)]
    Ruxy(#[from] RuxyError),
}

impl StoreError {
    /// Stabiler Fehlercode für IPC und CLI.
    #[must_use]
    pub fn code(&self) -> ErrorCode {
        match self {
            StoreError::Sqlite(_) | StoreError::Corrupt(_) => ErrorCode::Internal,
            StoreError::Ruxy(err) => err.code,
        }
    }
}
