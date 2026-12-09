//! Ein Dokument ist der Text eines Elements samt Art und Sprache. Eingabe und Ausgabe der Engine.

use serde::{Deserialize, Serialize};

use crate::kind::Kind;

/// Textinhalt mit Metadaten, wie ihn Aktionen verarbeiten.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Doc {
    /// Der Text. Aktionen arbeiten auf dem Quelltext, nicht auf gerenderter Ausgabe (Spec 7.3).
    pub text: String,
    /// Erkannte oder zugewiesene Art.
    pub kind: Kind,
    /// Erkannte Sprache (BCP-47-ähnlich, z. B. `de`, `en`), falls bekannt.
    pub lang: Option<String>,
}

impl Doc {
    /// Erzeugt ein Dokument ohne Sprachangabe.
    #[must_use]
    pub fn new(text: impl Into<String>, kind: Kind) -> Self {
        Self {
            text: text.into(),
            kind,
            lang: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_has_no_language() {
        let d = Doc::new("hallo", Kind::Text);
        assert_eq!(d.lang, None);
        assert_eq!(d.kind, Kind::Text);
    }
}
