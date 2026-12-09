//! IPC-Protokoll (Schicht E3): JSON-RPC 2.0, NDJSON-Rahmung, Handshake (ADR-003).
//!
//! Dieses Crate enthält nur Typen und Rahmung. Socket, Verbindungen und Worker-Pool
//! liegen im Daemon (`ruxyd`, Meilenstein M1).

mod frame;
mod handshake;
mod protocol;

pub use frame::{MAX_MESSAGE_BYTES, decode_line, encode_line};
pub use handshake::{Capabilities, Hello, HelloResult, check_compatible};
pub use protocol::{ErrorData, JSONRPC_APP_ERROR, Request, Response, RpcError};

/// Hauptversion der IPC-API. Änderungen mit Bruch erhöhen sie (FR-API-002).
pub const API_VERSION: u32 = 1;
