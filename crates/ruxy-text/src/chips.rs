//! Chips für das Ersetzen-Dialog: häufigste ganze Wörter eines Textes.

use std::collections::HashMap;

use crate::segment::words;

/// Ein Vorschlag für den Ersetzen-Dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chip {
    /// Der Begriff in normalisierter Form (Kleinschreibung, sofern nicht case-sensitiv).
    pub text: String,
    /// Wie oft er im Text vorkommt.
    pub count: usize,
}

/// Auswahlkriterien für Chips.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChipOptions {
    /// Mindestlänge in Zeichen.
    pub min_len: usize,
    /// Mindesthäufigkeit, damit ein Wort als Chip erscheint.
    pub min_count: usize,
    /// Maximale Anzahl Chips.
    pub max_visible: usize,
    /// Begriffe, die nie als Chip erscheinen (z. B. Stoppwörter, Projektwortliste; DQ-8).
    pub exclude: Vec<String>,
    /// Ob Groß- und Kleinschreibung getrennt gezählt werden.
    pub case_sensitive: bool,
}

impl Default for ChipOptions {
    fn default() -> Self {
        Self {
            min_len: 3,
            min_count: 2,
            max_visible: 30,
            exclude: Vec::new(),
            case_sensitive: false,
        }
    }
}

/// Liefert die häufigsten Wörter, sortiert nach Anzahl, dann Länge absteigend, dann Text aufsteigend.
#[must_use]
pub fn frequent_words(text: &str, opts: &ChipOptions) -> Vec<Chip> {
    let normalize = |s: &str| {
        if opts.case_sensitive {
            s.to_owned()
        } else {
            s.to_lowercase()
        }
    };
    let excluded: Vec<String> = opts.exclude.iter().map(|e| normalize(e)).collect();

    let mut counts: HashMap<String, usize> = HashMap::new();
    for word in words(text) {
        *counts.entry(normalize(word.text)).or_insert(0) += 1;
    }

    let mut chips: Vec<Chip> = counts
        .into_iter()
        .filter(|(term, count)| {
            *count >= opts.min_count
                && term.chars().count() >= opts.min_len
                && !excluded.contains(term)
        })
        .map(|(text, count)| Chip { text, count })
        .collect();

    chips.sort_by(|x, y| {
        y.count
            .cmp(&x.count)
            .then_with(|| y.text.chars().count().cmp(&x.text.chars().count()))
            .then_with(|| x.text.cmp(&y.text))
    });
    chips.truncate(opts.max_visible);
    chips
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn most_frequent_comes_first() {
        let text = "Katze Hund Katze Vogel Katze Hund";
        let chips = frequent_words(text, &ChipOptions::default());
        assert_eq!(
            chips[0],
            Chip {
                text: "katze".into(),
                count: 3
            }
        );
        assert_eq!(
            chips[1],
            Chip {
                text: "hund".into(),
                count: 2
            }
        );
    }

    #[test]
    fn ties_break_by_length_then_text() {
        let text = "ab abc ab abc xy xy";
        let opts = ChipOptions {
            min_len: 2,
            ..ChipOptions::default()
        };
        let texts: Vec<String> = frequent_words(text, &opts)
            .into_iter()
            .map(|c| c.text)
            .collect();
        assert_eq!(texts, vec!["abc", "ab", "xy"]);
    }

    #[test]
    fn excluded_terms_never_appear() {
        let opts = ChipOptions {
            exclude: vec!["Der".into()],
            ..ChipOptions::default()
        };
        let chips = frequent_words("der Hund der Hund", &opts);
        assert!(chips.iter().all(|c| c.text != "der"));
    }

    #[test]
    fn max_visible_limits_output() {
        let opts = ChipOptions {
            max_visible: 1,
            ..ChipOptions::default()
        };
        assert_eq!(frequent_words("aaa aaa bbb bbb", &opts).len(), 1);
    }
}
