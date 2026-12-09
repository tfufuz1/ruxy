//! SQLite-Speicher (Schicht E2): Migrationen, Elemente, Volltextsuche.
//!
//! Die Datenbank ist die Quelle der Wahrheit (ADR-002). Zeitwerte kommen von außen,
//! damit der Speicher ohne echte Uhr testbar bleibt (FR-ENG-004 gilt sinngemäß).

use std::path::{Path, PathBuf};

mod error;
mod migrate;
mod store;

pub use error::StoreError;
pub use migrate::LATEST_SCHEMA_VERSION;
pub use store::{AddOutcome, Store};

/// Standardpfad der Datenbank: `$XDG_DATA_HOME/ruxy/ruxy.db`, sonst `~/.local/share/ruxy/ruxy.db`.
///
/// Liefert `None`, wenn weder ein absoluter `XDG_DATA_HOME` noch `HOME` vorhanden ist.
#[must_use]
pub fn default_db_path() -> Option<PathBuf> {
    db_path_from(
        std::env::var_os("XDG_DATA_HOME").map(PathBuf::from),
        std::env::var_os("HOME").map(PathBuf::from),
    )
}

/// Reine Auswertung der Umgebungswerte, damit sie ohne Umgebungsvariablen testbar ist.
fn db_path_from(xdg_data_home: Option<PathBuf>, home: Option<PathBuf>) -> Option<PathBuf> {
    let base = match xdg_data_home.filter(|p| p.is_absolute()) {
        Some(xdg) => xdg,
        None => home?.join(".local").join("share"),
    };
    Some(base.join("ruxy").join("ruxy.db"))
}

/// Gibt an, ob ein Pfad auf eine vorhandene Datenbankdatei zeigt.
#[must_use]
pub fn exists(path: &Path) -> bool {
    path.is_file()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xdg_wins_over_home_when_absolute() {
        let p = db_path_from(Some("/x/data".into()), Some("/home/u".into()));
        assert_eq!(p, Some(PathBuf::from("/x/data/ruxy/ruxy.db")));
    }

    #[test]
    fn relative_xdg_is_ignored() {
        let p = db_path_from(Some("relativ".into()), Some("/home/u".into()));
        assert_eq!(p, Some(PathBuf::from("/home/u/.local/share/ruxy/ruxy.db")));
    }

    #[test]
    fn no_base_directory_yields_none() {
        assert_eq!(db_path_from(None, None), None);
    }
}
