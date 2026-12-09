//! Fehlercodes aus Spezifikation Kap. 7.2. Sie sind Teil der IPC-API und dürfen nicht umbenannt werden.

use std::fmt;

/// Stabiler Fehlercode. Der Text (`as_str`) ist der Vertragswert für CLI, UI und MCP.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ErrorCode {
    /// Eingabe ist ungültig (z. B. kaputtes UTF-8, unbekanntes Format).
    InvalidInput,
    /// Parameter sind ungültig oder fehlen; die Meldung nennt das Feld.
    Param,
    /// Zeitlimit überschritten (FR-ENG-005).
    Timeout,
    /// Mengen- oder Größengrenze überschritten (FR-ENG-005, FR-CAP-007).
    Limit,
    /// Vorgang wurde abgebrochen.
    Cancelled,
    /// Ziel existiert nicht.
    NotFound,
    /// Konflikt mit dem aktuellen Zustand.
    Conflict,
    /// Zugriff verweigert (MCP-Rechte, Tresor).
    Permission,
    /// Funktion oder API-Version wird nicht unterstützt.
    Unsupported,
    /// Interner Fehler; Details nur im Log.
    Internal,
    /// Netzwerkfehler (nur KI-Plugin `ai.*`).
    Network,
}

impl ErrorCode {
    /// Vertragswert des Codes, z. B. `"E_PARAM"`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            ErrorCode::InvalidInput => "E_INVALID_INPUT",
            ErrorCode::Param => "E_PARAM",
            ErrorCode::Timeout => "E_TIMEOUT",
            ErrorCode::Limit => "E_LIMIT",
            ErrorCode::Cancelled => "E_CANCELLED",
            ErrorCode::NotFound => "E_NOT_FOUND",
            ErrorCode::Conflict => "E_CONFLICT",
            ErrorCode::Permission => "E_PERMISSION",
            ErrorCode::Unsupported => "E_UNSUPPORTED",
            ErrorCode::Internal => "E_INTERNAL",
            ErrorCode::Network => "E_NETWORK",
        }
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Fehler mit stabilem Code und lesbarer Meldung. Basis für alle Schicht-Fehler.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{code}: {message}")]
pub struct RuxyError {
    /// Stabiler Code für Maschinen.
    pub code: ErrorCode,
    /// Meldung für Menschen (lokalisierbar im UI, FR-API-004).
    pub message: String,
    /// Optionales Feld, auf das sich der Fehler bezieht (z. B. Parametername).
    pub field: Option<String>,
}

impl RuxyError {
    /// Erzeugt einen Fehler ohne Feldbezug.
    #[must_use]
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            field: None,
        }
    }

    /// Erzeugt einen Parameterfehler, der das betroffene Feld nennt (FR-ENG-002).
    #[must_use]
    pub fn param(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: ErrorCode::Param,
            message: message.into(),
            field: Some(field.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_match_specification_names() {
        assert_eq!(ErrorCode::Param.as_str(), "E_PARAM");
        assert_eq!(ErrorCode::InvalidInput.as_str(), "E_INVALID_INPUT");
        assert_eq!(ErrorCode::Network.as_str(), "E_NETWORK");
    }

    #[test]
    fn param_error_names_the_field() {
        let err = RuxyError::param("min_len", "muss positiv sein");
        assert_eq!(err.code, ErrorCode::Param);
        assert_eq!(err.field.as_deref(), Some("min_len"));
        assert_eq!(err.to_string(), "E_PARAM: muss positiv sein");
    }
}
