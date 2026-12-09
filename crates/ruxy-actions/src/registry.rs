//! Registry aller Aktionen. Die Liste ist explizit im Code (ADR-018), kein Linker-Trick.

use crate::action::{Action, ActionMeta};
use crate::replace::ReplaceSwap;
use crate::split::SplitLines;

/// Sammlung von Aktionen, abrufbar über ihre stabile ID.
pub struct Registry {
    actions: Vec<Box<dyn Action>>,
}

impl Registry {
    /// Erzeugt eine Registry aus einer Liste von Aktionen.
    #[must_use]
    pub fn new(actions: Vec<Box<dyn Action>>) -> Self {
        Self { actions }
    }

    /// Sucht eine Aktion über ihre ID.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&dyn Action> {
        self.actions
            .iter()
            .map(|a| a.as_ref())
            .find(|a| a.meta().id == id)
    }

    /// Beschreibungen aller Aktionen in Registrierungsreihenfolge.
    #[must_use]
    pub fn metas(&self) -> Vec<ActionMeta> {
        self.actions.iter().map(|a| a.meta()).collect()
    }

    /// Anzahl registrierter Aktionen.
    #[must_use]
    pub fn len(&self) -> usize {
        self.actions.len()
    }

    /// Ob keine Aktion registriert ist.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.actions.is_empty()
    }
}

/// Alle eingebauten Aktionen. Neue Aktion = neuer Eintrag hier (Definition of Done, Plan 6.3).
#[must_use]
pub fn builtin_actions() -> Registry {
    Registry::new(vec![Box::new(SplitLines), Box::new(ReplaceSwap)])
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn builtin_ids_are_unique() {
        let metas = builtin_actions().metas();
        let ids: BTreeSet<&str> = metas.iter().map(|m| m.id).collect();
        assert_eq!(ids.len(), metas.len());
    }

    #[test]
    fn builtin_ids_follow_praefix_name_schema() {
        for meta in builtin_actions().metas() {
            let (prefix, name) = meta.id.split_once('.').unwrap_or(("", ""));
            assert!(!prefix.is_empty() && !name.is_empty(), "{}", meta.id);
            assert!(
                meta.id
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c == '.' || c == '_'),
                "{}",
                meta.id
            );
        }
    }

    #[test]
    fn lookup_by_id_finds_the_action() {
        let registry = builtin_actions();
        assert!(registry.get("split.lines").is_some());
        assert!(registry.get("gibt.es.nicht").is_none());
        assert!(!registry.is_empty());
    }
}
