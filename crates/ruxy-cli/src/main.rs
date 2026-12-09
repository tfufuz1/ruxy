//! `ruxy`: Kommandozeile. Dieser Stand listet Aktionen und prüft die Umgebung (`doctor`).
//! Befehle, die Elemente ändern, gehen über den Daemon und folgen in M1.

use std::process::ExitCode;

use ruxy_actions::builtin_actions;
use ruxy_ipc::API_VERSION;
use ruxy_store::{LATEST_SCHEMA_VERSION, default_db_path, exists};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--version") => {
            println!("ruxy {} (IPC-API {API_VERSION})", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some("actions") => {
            for meta in builtin_actions().metas() {
                println!("{:<16} {:?}", meta.id, meta.category);
            }
            ExitCode::SUCCESS
        }
        Some("doctor") => doctor(),
        _ => {
            eprintln!("Verwendung: ruxy --version | ruxy actions | ruxy doctor");
            ExitCode::from(2)
        }
    }
}

/// Zeigt Versionen, Aktionsanzahl und Datenbankstatus. Ändert nichts (Integritätsprüfung: `ruxyd --check`).
fn doctor() -> ExitCode {
    println!("ruxy {}", env!("CARGO_PKG_VERSION"));
    println!("IPC-API: {API_VERSION}");
    println!("Schema (dieser Build): {LATEST_SCHEMA_VERSION}");
    println!("Aktionen registriert: {}", builtin_actions().len());
    match default_db_path() {
        Some(path) if exists(&path) => println!("Datenbank: {} (vorhanden)", path.display()),
        Some(path) => println!("Datenbank: {} (noch nicht angelegt)", path.display()),
        None => println!("Datenbank: kein Pfad ermittelbar"),
    }
    ExitCode::SUCCESS
}
