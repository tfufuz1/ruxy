//! `ruxyd`: der Daemon. Dieser Stand deckt nur den Speicher-Start ab (`--check`).
//! IPC-Server, Erfassung und Dauerbetrieb folgen in Meilenstein M1.

use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ruxy_ipc::API_VERSION;
use ruxy_store::{LATEST_SCHEMA_VERSION, Store, default_db_path};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [flag] if flag == "--version" => {
            println!(
                "ruxyd {} (IPC-API {API_VERSION})",
                env!("CARGO_PKG_VERSION")
            );
            ExitCode::SUCCESS
        }
        [flag, rest @ ..] if flag == "--check" => check(rest.first().map(PathBuf::from)),
        _ => {
            eprintln!("ruxyd: Dauerbetrieb (IPC-Server, Erfassung) folgt in Meilenstein M1.");
            eprintln!("Verfügbar: ruxyd --version | ruxyd --check [DATENBANKPFAD]");
            ExitCode::from(1)
        }
    }
}

/// Öffnet die Datenbank, migriert bei Bedarf und prüft die Integrität.
fn check(path: Option<PathBuf>) -> ExitCode {
    let Some(path) = path.or_else(default_db_path) else {
        eprintln!("ruxyd: kein Datenbankpfad ermittelbar (HOME und XDG_DATA_HOME fehlen)");
        return ExitCode::from(2);
    };
    if let Err(err) = ensure_parent_dir(&path) {
        eprintln!("ruxyd: Verzeichnis nicht anlegbar: {err}");
        return ExitCode::from(2);
    }
    match Store::open(&path) {
        Ok(store) => {
            let schema = store.schema_version().unwrap_or(0);
            match store.quick_check() {
                Ok(true) => {
                    println!(
                        "ruxyd: {} ok (Schema {schema} von {LATEST_SCHEMA_VERSION})",
                        path.display()
                    );
                    ExitCode::SUCCESS
                }
                Ok(false) => {
                    eprintln!(
                        "ruxyd: quick_check meldet Auffälligkeiten in {}",
                        path.display()
                    );
                    ExitCode::from(3)
                }
                Err(err) => {
                    eprintln!("ruxyd: quick_check fehlgeschlagen: {err}");
                    ExitCode::from(3)
                }
            }
        }
        Err(err) => {
            eprintln!("ruxyd: Datenbank nicht öffnbar ({}): {err}", err.code());
            ExitCode::from(3)
        }
    }
}

/// Legt das Datenverzeichnis mit Modus 0700 an, falls es fehlt (Spec 1.4).
fn ensure_parent_dir(path: &Path) -> std::io::Result<()> {
    match path.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir),
        _ => Ok(()),
    }
}
