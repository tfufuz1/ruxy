//! Der Aktions-Trait und die zugehörigen Typen.

use ruxy_core::{CancelToken, Clock, Doc, Limits, RuxyError};

use crate::params::{ParamSchema, Params};

/// Eingabe einer Aktion: ein Element oder mehrere.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Input {
    /// Ein Element.
    One(Doc),
    /// Mehrere Elemente (Batch).
    Many(Vec<Doc>),
}

impl Input {
    /// Alle Dokumente als Liste.
    #[must_use]
    pub fn into_docs(self) -> Vec<Doc> {
        match self {
            Input::One(doc) => vec![doc],
            Input::Many(docs) => docs,
        }
    }

    /// Summe der Zeichen über alle Dokumente.
    #[must_use]
    pub fn total_chars(&self) -> usize {
        match self {
            Input::One(doc) => doc.text.chars().count(),
            Input::Many(docs) => docs.iter().map(|d| d.text.chars().count()).sum(),
        }
    }
}

/// Ausgabe einer Aktion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Output {
    /// Ein Element.
    One(Doc),
    /// Mehrere Elemente, z. B. nach dem Zerlegen.
    Many(Vec<Doc>),
    /// Reiner Text ohne Element.
    Text(String),
}

/// Vorschau ohne Seiteneffekte (FR-ENG-003). Der Text ist auf `max_preview_chars` gekürzt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preview {
    /// Vorschautext, ggf. gekürzt.
    pub text: String,
    /// Ob die Vorschau gekürzt wurde.
    pub truncated: bool,
    /// Zeichen der Eingabe.
    pub input_chars: usize,
    /// Zeichen der vollständigen Ausgabe.
    pub output_chars: usize,
    /// Anzahl der Ausgabeelemente (1 für Text).
    pub output_items: usize,
}

impl Preview {
    /// Baut die Vorschau aus einer Ausgabe.
    #[must_use]
    pub fn from_output(output: &Output, input_chars: usize, max_chars: usize) -> Self {
        let (full, items) = match output {
            Output::One(doc) => (doc.text.clone(), 1),
            Output::Many(docs) => (
                docs.iter()
                    .map(|d| d.text.as_str())
                    .collect::<Vec<_>>()
                    .join("\n"),
                docs.len(),
            ),
            Output::Text(text) => (text.clone(), 1),
        };
        let output_chars = full.chars().count();
        let truncated = output_chars > max_chars;
        let text = if truncated {
            full.chars().take(max_chars).collect()
        } else {
            full
        };
        Self {
            text,
            truncated,
            input_chars,
            output_chars,
            output_items: items,
        }
    }
}

/// Kategorie einer Aktion für Menü und Dokumentation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    /// Duplizieren und Vervielfachen.
    Duplicate,
    /// Zerlegen.
    Split,
    /// Kombinieren.
    Merge,
    /// Filtern.
    Filter,
    /// Transformieren und Formatieren.
    Format,
    /// Extrahieren.
    Extract,
    /// Komprimieren.
    Compress,
    /// Ersetzen mit Chips.
    Replace,
}

/// Beschreibung einer Aktion. Die `id` ist stabil (FR-ENG-001).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActionMeta {
    /// Stabile ID nach dem Schema `präfix.name`, z. B. `split.lines`.
    pub id: &'static str,
    /// Kategorie.
    pub category: Category,
    /// Ob die Aktion Information verlieren kann (Vorschau mit Warnung, Bestätigung).
    pub lossy: bool,
    /// Ob die Aktion bei gleicher Eingabe immer gleich ausgibt.
    pub deterministic: bool,
    /// Version, seit der die ID existiert.
    pub since: &'static str,
}

/// Laufzeitkontext einer Aktion. Zeit, Abbruch und Grenzen kommen ausschließlich von hier.
pub struct Ctx<'a> {
    /// Abbruchsignal; Schleifen rufen `cancel.check()`.
    pub cancel: &'a CancelToken,
    /// Einziger Zugriff auf die Zeit (FR-ENG-004).
    pub clock: &'a dyn Clock,
    /// Konfigurierte Grenzwerte.
    pub limits: &'a Limits,
}

/// Eine Aktion auf Zwischenablage-Inhalten.
pub trait Action: Send + Sync {
    /// Beschreibung der Aktion.
    fn meta(&self) -> ActionMeta;

    /// Parameterschema mit Feldern und Defaults.
    fn params(&self) -> ParamSchema;

    /// Führt die Aktion aus. Muss atomar sein: bei Fehler bleibt das Element unverändert (FR-ENG-009).
    ///
    /// # Errors
    /// Liefert `E_PARAM` bei ungültigen Parametern, `E_CANCELLED` bei Abbruch,
    /// `E_LIMIT` bei Überschreitung von Grenzen.
    fn run(&self, input: Input, params: &Params, cx: &Ctx<'_>) -> Result<Output, RuxyError>;

    /// Vorschau. Standardmäßig: Lauf ohne Speicherwirkung, Ausgabe gekürzt.
    ///
    /// # Errors
    /// Dieselben Fehler wie [`Action::run`].
    fn preview(&self, input: &Input, params: &Params, cx: &Ctx<'_>) -> Result<Preview, RuxyError> {
        let input_chars = input.total_chars();
        let output = self.run(input.clone(), params, cx)?;
        Ok(Preview::from_output(
            &output,
            input_chars,
            cx.limits.max_preview_chars,
        ))
    }
}
