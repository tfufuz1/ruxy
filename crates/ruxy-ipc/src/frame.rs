//! NDJSON-Rahmung: eine JSON-Nachricht pro Zeile, höchstens 16 MiB (Spec 11.1).

use ruxy_core::{ErrorCode, RuxyError};
use serde::Serialize;
use serde::de::DeserializeOwned;

/// Maximale Größe einer Nachricht ohne Zeilenumbruch.
pub const MAX_MESSAGE_BYTES: usize = 16 * 1024 * 1024;

/// Serialisiert eine Nachricht als eine Zeile mit abschließendem `\n`.
///
/// # Errors
/// - `E_LIMIT`, wenn die Nachricht größer als [`MAX_MESSAGE_BYTES`] wäre.
/// - `E_INTERNAL`, wenn die Serialisierung fehlschlägt.
pub fn encode_line<T: Serialize>(message: &T) -> Result<String, RuxyError> {
    let mut line = serde_json::to_string(message)
        .map_err(|e| RuxyError::new(ErrorCode::Internal, format!("Serialisierung: {e}")))?;
    if line.len() > MAX_MESSAGE_BYTES {
        return Err(RuxyError::new(
            ErrorCode::Limit,
            "Nachricht größer als 16 MiB",
        ));
    }
    line.push('\n');
    Ok(line)
}

/// Liest eine Zeile (mit oder ohne Zeilenende) und deserialisiert sie.
///
/// # Errors
/// - `E_LIMIT`, wenn die Zeile größer als [`MAX_MESSAGE_BYTES`] ist. Geprüft wird vor dem Parsen.
/// - `E_INVALID_INPUT`, wenn die Zeile kein gültiges JSON für `T` ist.
pub fn decode_line<T: DeserializeOwned>(line: &str) -> Result<T, RuxyError> {
    let trimmed = line.trim_end_matches(['\n', '\r']);
    if trimmed.len() > MAX_MESSAGE_BYTES {
        return Err(RuxyError::new(
            ErrorCode::Limit,
            "Nachricht größer als 16 MiB",
        ));
    }
    serde_json::from_str(trimmed)
        .map_err(|e| RuxyError::new(ErrorCode::InvalidInput, format!("ungültiges JSON: {e}")))
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    #[test]
    fn encode_appends_exactly_one_newline() {
        let line = encode_line(&json!({"a": 1})).expect("kodieren");
        assert!(line.ends_with('\n'));
        assert_eq!(line.matches('\n').count(), 1);
    }

    #[test]
    fn decode_accepts_crlf_and_lf() {
        let v: Value = decode_line("{\"a\":1}\r\n").expect("dekodieren");
        assert_eq!(v, json!({"a": 1}));
    }

    #[test]
    fn decode_rejects_oversized_before_parsing() {
        let huge = "x".repeat(MAX_MESSAGE_BYTES + 1);
        let err = decode_line::<Value>(&huge).err();
        assert_eq!(err.map(|e| e.code), Some(ErrorCode::Limit));
    }

    #[test]
    fn decode_reports_invalid_json_as_invalid_input() {
        let err = decode_line::<Value>("{kaputt").err();
        assert_eq!(err.map(|e| e.code), Some(ErrorCode::InvalidInput));
    }
}
