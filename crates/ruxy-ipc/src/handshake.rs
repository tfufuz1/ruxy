//! Handshake und Versionsprüfung (Spec 5.2 im Systemdesign).

use ruxy_core::{ErrorCode, RuxyError};
use serde::{Deserialize, Serialize};

/// Erste Nachricht des Clients.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hello {
    /// Name des Clients, z. B. `ruxy-ui`.
    pub client: String,
    /// Vom Client unterstützte IPC-API-Hauptversion.
    pub api_version: u32,
    /// Optionale Fähigkeiten, die der Client nutzen möchte.
    #[serde(default)]
    pub features: Vec<String>,
}

/// Fähigkeiten, die der Daemon meldet.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capabilities {
    /// Aktives Erfassungs-Backend: `ext`, `wlr` oder `restricted`.
    pub capture_backend: String,
    /// Höchste verfügbare Paste-Stufe (ADR-006).
    pub paste_max_stage: u8,
    /// Ob KI-Funktionen aktiviert sind (ADR-008).
    pub ai_enabled: bool,
    /// Ob das KWin-Skript für Fokusinformationen aktiv ist.
    pub kwin_script_active: bool,
}

/// Antwort des Daemons auf [`Hello`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HelloResult {
    /// Version des Daemons, z. B. `0.1.0`.
    pub daemon_version: String,
    /// IPC-API-Hauptversion des Daemons.
    pub api_version: u32,
    /// Gemeldete Fähigkeiten.
    pub capabilities: Capabilities,
}

/// Prüft, ob Client und Daemon dieselbe API-Hauptversion sprechen.
///
/// # Errors
/// `E_UNSUPPORTED`, wenn die Hauptversionen abweichen. Die UI soll dann
/// „Daemon neu starten“ anbieten.
pub fn check_compatible(client_api: u32, daemon_api: u32) -> Result<(), RuxyError> {
    if client_api == daemon_api {
        Ok(())
    } else {
        Err(RuxyError::new(
            ErrorCode::Unsupported,
            format!(
                "IPC-API {client_api} des Clients passt nicht zu {daemon_api} des Daemons; Daemon neu starten"
            ),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_versions_are_compatible() {
        assert!(check_compatible(1, 1).is_ok());
    }

    #[test]
    fn different_versions_are_refused() {
        let err = check_compatible(2, 1).err();
        assert_eq!(err.map(|e| e.code), Some(ErrorCode::Unsupported));
    }

    #[test]
    fn hello_without_features_still_parses() {
        let hello: Hello =
            serde_json::from_str(r#"{"client":"ruxy-ui","api_version":1}"#).expect("parsen");
        assert!(hello.features.is_empty());
    }
}
