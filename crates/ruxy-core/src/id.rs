//! Typisierte Bezeichner auf ULID-Basis (ADR-011: sortierbar, zeitbasiert).

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use ulid::Ulid;

macro_rules! ulid_id {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(Ulid);

        impl $name {
            /// Erzeugt eine neue ID aus der Systemuhr und dem Zufall des `ulid`-Crates.
            #[must_use]
            pub fn new() -> Self {
                Self(Ulid::generate())
            }

            /// Erzeugt die ID aus einem vorhandenen ULID-Wert (z. B. beim Laden aus der DB).
            #[must_use]
            pub const fn from_ulid(value: Ulid) -> Self {
                Self(value)
            }

            /// Gibt den inneren ULID-Wert zurück.
            #[must_use]
            pub const fn as_ulid(self) -> Ulid {
                self.0
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        impl FromStr for $name {
            type Err = ulid::DecodeError;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Ulid::from_string(s).map(Self)
            }
        }
    };
}

ulid_id!(
    /// Kennung eines Zwischenablage-Elements.
    ItemId
);
ulid_id!(
    /// Kennung einer unveränderlichen Version eines Elements (ADR-009).
    VersionId
);
ulid_id!(
    /// Kennung eines Ordners.
    FolderId
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_string() {
        let id = ItemId::new();
        let parsed: ItemId = id.to_string().parse().expect("gültige ULID");
        assert_eq!(id, parsed);
    }

    #[test]
    fn ids_are_distinct_types() {
        // Kompiliert nur, wenn die Typen verschieden sind; Laufzeit prüft Gleichheit der Werte.
        let raw = Ulid::generate();
        let item = ItemId::from_ulid(raw);
        let version = VersionId::from_ulid(raw);
        assert_eq!(item.as_ulid(), version.as_ulid());
    }

    #[test]
    fn invalid_string_is_rejected() {
        assert!("keine-ulid".parse::<ItemId>().is_err());
    }
}
