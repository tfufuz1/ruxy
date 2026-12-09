//! Testhilfen: Korpus und Test-Doppel (Hilfs-Crate, nur als Dev-Abhängigkeit). Meilenstein M2.
//!
//! Alle Beispiele sind künstlich. Sie enthalten keine echten Zugangsdaten und
//! keine echten Zwischenablage-Inhalte (CLAUDE.md).

use ruxy_core::Kind;
use ruxy_tokens::{Profile, TokenCount, TokenCounter};

/// Test-Doppel für [`TokenCounter`]: feste Zeichenfaktoren statt Schätzung.
///
/// Es liefert `ceil(Zeichen * num / den)` und ist nie exakt, damit Tests der
/// „≈“-Kennzeichnung (FR-STA-020) dasselbe Verhalten sehen wie in Produktion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FakeTokenCounter {
    num: usize,
    den: usize,
}

impl FakeTokenCounter {
    /// Erzeugt einen Zähler mit Faktor `num / den` Tokens je Zeichen.
    /// Ein Nenner von 0 wird zu 1.
    #[must_use]
    pub const fn new(num: usize, den: usize) -> Self {
        Self {
            num,
            den: if den == 0 { 1 } else { den },
        }
    }

    /// Ein Token je Zeichen.
    #[must_use]
    pub const fn one_per_char() -> Self {
        Self::new(1, 1)
    }
}

impl TokenCounter for FakeTokenCounter {
    fn profile(&self) -> Profile {
        Profile::Generic
    }

    fn count(&self, text: &str) -> TokenCount {
        let chars = text.chars().count();
        TokenCount {
            tokens: (chars * self.num).div_ceil(self.den),
            exact: false,
        }
    }
}

/// Beschriftete Beispiele für die Inhaltstyp-Erkennung (FR-CAP-009).
pub const KIND_CORPUS: &[(&str, Kind)] = &[
    ("Das ist ein ganz normaler Satz.", Kind::Text),
    ("Kurze Notiz: Milch kaufen, danach Brot.", Kind::Text),
    ("{\"name\": \"ruxy\", \"liste\": [1, 2, 3]}", Kind::Json),
    ("[\n  {\"a\": 1},\n  {\"a\": 2}\n]", Kind::Json),
    (
        "<?xml version=\"1.0\"?>\n<wurzel><kind/></wurzel>",
        Kind::Xml,
    ),
    (
        "[package]\nname = \"ruxy\"\nversion = \"0.1.0\"\n",
        Kind::Toml,
    ),
    ("name: ruxy\nversion: 1\nliste:\n  - a\n  - b\n", Kind::Yaml),
    ("https://example.org/seite", Kind::Url),
    (
        "https://a.example/eins\nhttps://b.example/zwei\n",
        Kind::Url,
    ),
    ("/home/nutzer/projekt/src/main.rs", Kind::Path),
    ("~/Dokumente/notiz.txt", Kind::Path),
    (
        "2026-12-09 06:50:01 INFO Start\n2026-12-09 06:50:02 ERROR Fehler\n",
        Kind::Log,
    ),
    (
        "Traceback (most recent call last):\n  File \"x.py\", line 1, in <module>\nValueError: x\n",
        Kind::Log,
    ),
    (
        "--- a/x.rs\n+++ b/x.rs\n@@ -1 +1 @@\n-alt\n+neu\n",
        Kind::Diff,
    ),
    ("name\talter\nAnna\t30\nBen\t41\n", Kind::Table),
    (
        "name,alter,stadt\nAnna,30,Berlin\nBen,41,Köln\n",
        Kind::Table,
    ),
    (
        "# Titel\n\nText mit **fett** und einem [Link](https://x.org).\n",
        Kind::Markdown,
    ),
    ("```rust\nfn x() {}\n```\n", Kind::Markdown),
    (
        "fn main() {\n    let x = 1;\n    println!(\"{x}\");\n}\n",
        Kind::Code,
    ),
    ("import os\n\ndef f(x):\n    return x + 1\n", Kind::Code),
];

/// Unauffällige Texte, die der Secret-Scanner nicht melden darf.
pub const BENIGN_CORPUS: &[&str] = &[
    "Das ist ein normaler Text ohne Geheimnisse.",
    "fn main() { println!(\"hallo\"); }",
    "release-2026-12-09-final-build-candidate",
    "Donaudampfschifffahrtsgesellschaftskapitaensmuetze",
    "Telefon 030 1234567, Zimmer 4711",
    "password: <hier eintragen>",
    "token = xxxxxxxx",
    "https://example.org/pfad/zu/einer/seite?x=1",
    "/home/nutzer/projekt/src/main.rs",
    "SELECT name FROM nutzer WHERE id = 5;",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fake_counter_uses_fixed_factor() {
        let c = FakeTokenCounter::new(1, 4);
        assert_eq!(c.count("12345678").tokens, 2);
        assert_eq!(c.count("123456789").tokens, 3);
        assert_eq!(c.count("").tokens, 0);
    }

    #[test]
    fn fake_counter_is_never_exact() {
        assert!(!FakeTokenCounter::one_per_char().count("abc").exact);
    }

    #[test]
    fn zero_denominator_does_not_panic() {
        assert_eq!(FakeTokenCounter::new(1, 0).count("ab").tokens, 2);
    }

    #[test]
    fn corpus_is_not_empty_and_has_no_binary_kinds() {
        assert!(!KIND_CORPUS.is_empty());
        assert!(
            KIND_CORPUS
                .iter()
                .all(|(_, k)| *k != Kind::Image && *k != Kind::Files)
        );
    }
}
