//! Statistik über Text: Zeichen, Wörter, Zeilen, Lese- und Sprechzeit.

use crate::segment::words;

/// Lesegeschwindigkeit in Wörtern pro Minute (Richtwert, konfigurierbar in Phase 2).
pub const READING_WPM: u64 = 238;
/// Sprechgeschwindigkeit in Wörtern pro Minute (Richtwert).
pub const SPEAKING_WPM: u64 = 130;

/// Kennzahlen eines Textes. Alle Werte sind exakt, außer den Zeitangaben (Richtwerte).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Stats {
    /// Anzahl Unicode-Zeichen (nicht Bytes).
    pub chars: usize,
    /// Anzahl Wörter nach UAX #29.
    pub words: usize,
    /// Anzahl Zeilen; `\n` und `\r\n` zählen als Zeilenende.
    pub lines: usize,
    /// Geschätzte Lesezeit in Sekunden (aufgerundet).
    pub reading_secs: u64,
    /// Geschätzte Sprechzeit in Sekunden (aufgerundet).
    pub speaking_secs: u64,
}

/// Berechnet die Statistik in einem Durchlauf über den Text.
#[must_use]
pub fn stats(text: &str) -> Stats {
    let word_count = words(text).count();
    let word_count_u64 = word_count as u64;
    Stats {
        chars: text.chars().count(),
        words: word_count,
        lines: text.lines().count(),
        reading_secs: (word_count_u64 * 60).div_ceil(READING_WPM),
        speaking_secs: (word_count_u64 * 60).div_ceil(SPEAKING_WPM),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_chars_words_and_lines() {
        let s = stats("eins zwei\ndrei");
        assert_eq!(s.chars, 14);
        assert_eq!(s.words, 3);
        assert_eq!(s.lines, 2);
    }

    #[test]
    fn crlf_counts_as_one_line_break() {
        assert_eq!(stats("a\r\nb").lines, 2);
    }

    #[test]
    fn empty_text_is_all_zero() {
        assert_eq!(stats(""), Stats::default());
    }

    #[test]
    fn reading_time_rounds_up() {
        // 238 Wörter entsprechen genau 60 Sekunden Lesezeit.
        let text = vec!["wort"; 238].join(" ");
        assert_eq!(stats(&text).reading_secs, 60);
        assert_eq!(stats("ein wort").reading_secs, 1);
    }
}
