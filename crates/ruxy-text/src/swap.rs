//! Kreuztausch zweier ganzer Wörter in einem Durchlauf (ohne Platzhalter).

use crate::segment::words;

/// Tauscht in einem einzigen Durchlauf jedes ganze Wort `a` gegen `b` und umgekehrt.
///
/// - Nur ganze Wörter werden getauscht: `Haus` ändert `Hausmeister` nicht.
/// - Groß- und Kleinschreibung wird beachtet.
/// - Alles zwischen den Wörtern (Leerraum, Satzzeichen, Zeilenumbrüche) bleibt byte-genau erhalten.
/// - Ein Durchlauf ist atomar, weil kein Zwischenstand entsteht. Zweimal angewandt ergibt
///   wieder den Ausgangstext.
///
/// Ist `a` oder `b` leer oder gleich, wird der Text unverändert zurückgegeben.
#[must_use]
pub fn swap_words(text: &str, a: &str, b: &str) -> String {
    if a.is_empty() || b.is_empty() || a == b {
        return text.to_owned();
    }
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for word in words(text) {
        out.push_str(&text[last..word.start]);
        if word.text == a {
            out.push_str(b);
        } else if word.text == b {
            out.push_str(a);
        } else {
            out.push_str(word.text);
        }
        last = word.end;
    }
    out.push_str(&text[last..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swaps_both_directions_in_one_pass() {
        assert_eq!(
            swap_words("Anna liebt Ben", "Anna", "Ben"),
            "Ben liebt Anna"
        );
    }

    #[test]
    fn swapping_twice_restores_the_original() {
        let text = "Tisch, Stuhl und Tisch.\nStuhl!";
        let once = swap_words(text, "Tisch", "Stuhl");
        assert_eq!(swap_words(&once, "Tisch", "Stuhl"), text);
    }

    #[test]
    fn never_touches_partial_words() {
        assert_eq!(
            swap_words("Hausmeister Haus", "Haus", "Dach"),
            "Hausmeister Dach"
        );
    }

    #[test]
    fn respects_case() {
        assert_eq!(swap_words("Tisch tisch", "Tisch", "Stuhl"), "Stuhl tisch");
    }

    #[test]
    fn keeps_whitespace_and_crlf_byte_exact() {
        assert_eq!(swap_words("a\r\n  b\t!", "a", "b"), "b\r\n  a\t!");
    }

    #[test]
    fn identical_or_empty_terms_are_identity() {
        assert_eq!(swap_words("x y", "x", "x"), "x y");
        assert_eq!(swap_words("x y", "", "y"), "x y");
    }
}
