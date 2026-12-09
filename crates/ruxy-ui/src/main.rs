//! `ruxy-ui`: GUI-Platzhalter. Das Toolkit wird nach Gate S4 gewählt (ADR-004).
//! Die UI spricht ausschließlich über IPC mit dem Daemon (FR-ARC-002).

use std::process::ExitCode;

fn main() -> ExitCode {
    eprintln!(
        "ruxy-ui {}: noch nicht implementiert (Gate S4, Meilenstein M4). IPC-API: {}",
        env!("CARGO_PKG_VERSION"),
        ruxy_ipc::API_VERSION
    );
    ExitCode::from(1)
}
