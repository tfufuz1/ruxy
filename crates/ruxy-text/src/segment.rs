//! Wortsegmentierung nach UAX #29 mit erhaltenen Byte-Offsets.

use unicode_segmentation::UnicodeSegmentation;

/// Ein Wort samt seiner Lage im Quelltext (Byte-Offsets, Ende exklusiv).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Word<'a> {
    /// Der Wortinhalt, unverändert aus dem Quelltext.
    pub text: &'a str,
    /// Startoffset in Bytes.
    pub start: usize,
    /// Endoffset in Bytes (exklusiv).
    pub end: usize,
}

/// Liefert alle Wörter eines Textes. Trennzeichen, Leerraum und reine Satzzeichen fehlen.
///
/// Die Offsets sind so gewählt, dass `&text[w.start..w.end] == w.text` gilt.
pub fn words(text: &str) -> impl Iterator<Item = Word<'_>> + '_ {
    text.split_word_bound_indices()
        .filter(|(_, segment)| segment.chars().any(char::is_alphanumeric))
        .map(|(start, segment)| Word {
            text: segment,
            start,
            end: start + segment.len(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offsets_point_back_into_source() {
        let text = "Grüße aus Köln, 3 Fälle.";
        for w in words(text) {
            assert_eq!(&text[w.start..w.end], w.text);
        }
    }

    #[test]
    fn punctuation_and_whitespace_are_skipped() {
        let found: Vec<&str> = words("a, b!  c").map(|w| w.text).collect();
        assert_eq!(found, vec!["a", "b", "c"]);
    }

    #[test]
    fn empty_text_has_no_words() {
        assert_eq!(words("").count(), 0);
    }
}
