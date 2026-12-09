//! Migrationen über `PRAGMA user_version` (FR-DAT-008). Jede Migration läuft in einer Transaktion.

use rusqlite::Connection;
use ruxy_core::{ErrorCode, RuxyError};

use crate::error::StoreError;

/// Nummerierte Migrationen. Eine neue Version kommt als neue Datei und neuer Eintrag hinzu.
const MIGRATIONS: &[(u32, &str)] = &[(1, include_str!("../migrations/0001_initial.sql"))];

/// Höchste Schemaversion, die diese Build-Version kennt.
pub const LATEST_SCHEMA_VERSION: u32 = 1;

/// Führt alle ausstehenden Migrationen aus und liefert die neue Schemaversion.
pub(crate) fn migrate(conn: &mut Connection) -> Result<u32, StoreError> {
    let current: u32 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if current > LATEST_SCHEMA_VERSION {
        return Err(RuxyError::new(
            ErrorCode::Unsupported,
            format!("Datenbank hat Schema {current}, diese Version kennt nur bis {LATEST_SCHEMA_VERSION}"),
        )
        .into());
    }
    for &(version, sql) in MIGRATIONS.iter().filter(|(v, _)| *v > current) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", version)?;
        tx.commit()?;
    }
    Ok(LATEST_SCHEMA_VERSION)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latest_constant_matches_last_migration() {
        let last = MIGRATIONS.last().map(|(v, _)| *v);
        assert_eq!(last, Some(LATEST_SCHEMA_VERSION));
    }

    #[test]
    fn migration_numbers_are_consecutive() {
        for (index, (version, _)) in MIGRATIONS.iter().enumerate() {
            assert_eq!(*version as usize, index + 1);
        }
    }
}
