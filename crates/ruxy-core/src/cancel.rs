//! Abbruchsignal für lange Operationen (FR-ARC-011).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::error::{ErrorCode, RuxyError};

/// Gemeinsames Abbruch-Flag. Klonen teilt denselben Zustand.
#[derive(Clone, Debug, Default)]
pub struct CancelToken {
    flag: Arc<AtomicBool>,
}

impl CancelToken {
    /// Neues, nicht abgebrochenes Token.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Setzt den Abbruch. Wiederholtes Aufrufen ist folgenlos.
    pub fn cancel(&self) {
        self.flag.store(true, Ordering::SeqCst);
    }

    /// Ob ein Abbruch angefordert wurde.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::SeqCst)
    }

    /// Bricht mit `E_CANCELLED` ab, falls abgebrochen wurde. Für Schleifen in Aktionen gedacht.
    ///
    /// # Errors
    /// Liefert `E_CANCELLED`, wenn der Abbruch angefordert wurde.
    pub fn check(&self) -> Result<(), RuxyError> {
        if self.is_cancelled() {
            Err(RuxyError::new(ErrorCode::Cancelled, "Vorgang abgebrochen"))
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clone_shares_state() {
        let a = CancelToken::new();
        let b = a.clone();
        assert!(a.check().is_ok());
        b.cancel();
        assert!(a.is_cancelled());
        assert_eq!(a.check().map_err(|e| e.code), Err(ErrorCode::Cancelled));
    }
}
