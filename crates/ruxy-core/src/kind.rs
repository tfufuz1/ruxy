//! Art eines Inhalts (Spalte `item.kind`, Schema-CHECK wird daraus erzeugt, D-6).

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// Erkannte oder zugewiesene Inhaltsart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Reiner Text ohne erkennbare Auszeichnung.
    Text,
    /// Markdown (CommonMark mit GFM-Erweiterungen).
    Markdown,
    /// Programmcode.
    Code,
    /// JSON.
    Json,
    /// YAML.
    Yaml,
    /// TOML.
    Toml,
    /// XML.
    Xml,
    /// Eine oder mehrere URLs.
    Url,
    /// Dateipfad.
    Path,
    /// Protokollausgabe.
    Log,
    /// Unified-Diff.
    Diff,
    /// Tabellarische Daten (Tab-, Komma- oder Pipe-getrennt).
    Table,
    /// Bilddaten.
    Image,
    /// Dateiliste.
    Files,
    /// Alles übrige.
    Other,
}

impl Kind {
    /// Alle Varianten in stabiler Reihenfolge. Die Migration übernimmt diese Liste.
    pub const ALL: [Kind; 15] = [
        Kind::Text,
        Kind::Markdown,
        Kind::Code,
        Kind::Json,
        Kind::Yaml,
        Kind::Toml,
        Kind::Xml,
        Kind::Url,
        Kind::Path,
        Kind::Log,
        Kind::Diff,
        Kind::Table,
        Kind::Image,
        Kind::Files,
        Kind::Other,
    ];

    /// Stabile Textkennung für Datenbank und IPC.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Kind::Text => "text",
            Kind::Markdown => "markdown",
            Kind::Code => "code",
            Kind::Json => "json",
            Kind::Yaml => "yaml",
            Kind::Toml => "toml",
            Kind::Xml => "xml",
            Kind::Url => "url",
            Kind::Path => "path",
            Kind::Log => "log",
            Kind::Diff => "diff",
            Kind::Table => "table",
            Kind::Image => "image",
            Kind::Files => "files",
            Kind::Other => "other",
        }
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Fehler beim Lesen einer unbekannten Inhaltsart.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unbekannte Inhaltsart: {0}")]
pub struct UnknownKind(pub String);

impl FromStr for Kind {
    type Err = UnknownKind;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Kind::ALL
            .iter()
            .copied()
            .find(|k| k.as_str() == s)
            .ok_or_else(|| UnknownKind(s.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_roundtrips_through_its_text_form() {
        for kind in Kind::ALL {
            let parsed: Kind = kind.as_str().parse().expect("bekannte Art");
            assert_eq!(parsed, kind);
        }
    }

    #[test]
    fn unknown_kind_is_an_error() {
        assert!("binär".parse::<Kind>().is_err());
    }

    #[test]
    fn text_forms_are_unique() {
        let mut names: Vec<&str> = Kind::ALL.iter().map(|k| k.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), Kind::ALL.len());
    }
}
