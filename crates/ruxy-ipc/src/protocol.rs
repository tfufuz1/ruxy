//! JSON-RPC-2.0-Nachrichten mit ruxy-Fehlerobjekt (FR-API-004).

use ruxy_core::RuxyError;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// JSON-RPC-Fehlercode für alle fachlichen Fehler. Der stabile Code steht in `data.code`.
pub const JSONRPC_APP_ERROR: i64 = -32000;

/// Anfrage oder Benachrichtigung (ohne `id`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Request {
    /// Immer `"2.0"`.
    pub jsonrpc: String,
    /// Fehlt bei Benachrichtigungen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<Value>,
    /// Methodenname, z. B. `item.list`.
    pub method: String,
    /// Parameter als JSON-Objekt oder -Liste.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,
}

impl Request {
    /// Erzeugt eine Anfrage mit `id`.
    #[must_use]
    pub fn new(id: Value, method: impl Into<String>, params: Option<Value>) -> Self {
        Self {
            jsonrpc: "2.0".into(),
            id: Some(id),
            method: method.into(),
            params,
        }
    }
}

/// Antwort auf eine Anfrage: entweder `result` oder `error`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Response {
    /// Immer `"2.0"`.
    pub jsonrpc: String,
    /// Dieselbe ID wie in der Anfrage.
    pub id: Value,
    /// Ergebnis bei Erfolg.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    /// Fehler bei Misserfolg.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<RpcError>,
}

impl Response {
    /// Erfolgsantwort.
    #[must_use]
    pub fn ok(id: Value, result: Value) -> Self {
        Self {
            jsonrpc: "2.0".into(),
            id,
            result: Some(result),
            error: None,
        }
    }

    /// Fehlerantwort aus einem ruxy-Fehler.
    #[must_use]
    pub fn err(id: Value, err: &RuxyError) -> Self {
        Self {
            jsonrpc: "2.0".into(),
            id,
            result: None,
            error: Some(RpcError::from_ruxy(err)),
        }
    }
}

/// JSON-RPC-Fehlerobjekt.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RpcError {
    /// Numerischer JSON-RPC-Code, bei fachlichen Fehlern [`JSONRPC_APP_ERROR`].
    pub code: i64,
    /// Meldung für Menschen.
    pub message: String,
    /// Maschinenlesbare Zusatzdaten.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<ErrorData>,
}

impl RpcError {
    /// Übernimmt einen ruxy-Fehler in das JSON-RPC-Format.
    #[must_use]
    pub fn from_ruxy(err: &RuxyError) -> Self {
        Self {
            code: JSONRPC_APP_ERROR,
            message: err.message.clone(),
            data: Some(ErrorData {
                code: err.code.as_str().to_owned(),
                field: err.field.clone(),
                line: None,
                hint: None,
            }),
        }
    }
}

/// Zusatzdaten eines Fehlers: stabiler Code, betroffenes Feld, Zeile, Hinweis.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorData {
    /// Stabiler Fehlercode wie `E_PARAM`.
    pub code: String,
    /// Betroffenes Parameterfeld, falls bekannt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    /// Zeile in einer Eingabe (z. B. Pipeline-YAML), falls bekannt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<u64>,
    /// Handlungsanweisung für den Nutzer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
}

#[cfg(test)]
mod tests {
    use ruxy_core::ErrorCode;

    use super::*;

    #[test]
    fn error_response_carries_stable_code_in_data() {
        let err = RuxyError::param("min_len", "muss positiv sein");
        let resp = Response::err(Value::from(7), &err);
        let rpc = resp.error.expect("Fehlerobjekt");
        assert_eq!(rpc.code, JSONRPC_APP_ERROR);
        let data = rpc.data.expect("Zusatzdaten");
        assert_eq!(data.code, ErrorCode::Param.as_str());
        assert_eq!(data.field.as_deref(), Some("min_len"));
    }

    #[test]
    fn notification_has_no_id_on_the_wire() {
        let note = Request {
            jsonrpc: "2.0".into(),
            id: None,
            method: "events.ping".into(),
            params: None,
        };
        let json = serde_json::to_string(&note).expect("serialisieren");
        assert!(!json.contains("\"id\""));
    }

    #[test]
    fn ok_response_has_no_error_field() {
        let json = serde_json::to_string(&Response::ok(Value::from(1), Value::Bool(true)))
            .expect("serialisieren");
        assert!(!json.contains("\"error\""));
    }
}
