//! Tokenzähler-Abstraktion und Profile (Schicht E1, Meilenstein M3).
//!
//! `TokenCounter` ist der Port, über den Aktionen, Budgetanzeige und Chunking
//! Tokens zählen (Architektur Kap. 6.5). Ein exaktes Offline-Verfahren gibt es
//! hier nicht. Alle mitgelieferten Profile sind daher Schätzer und weisen sich
//! als solche aus: Jede Anzeige trägt „≈“ (FR-STA-020).
//!
//! Das Crate verwendet weder Datei-, Netz- noch Zeit-APIs und hat keine
//! Abhängigkeiten. Die Schätzung ist deterministisch.

use std::fmt;

/// Tokenisierungsprofil eines Zielmodells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Profile {
    /// OpenAI-artige BPE-Tokenisierung.
    Gpt,
    /// Anthropic-Modelle.
    Claude,
    /// Google-Gemini-Modelle.
    Gemini,
    /// Llama-artige Tokenisierung.
    Llama,
    /// Unbekanntes Modell, dokumentierte Standardheuristik (FR-STA-020).
    Generic,
}

impl Profile {
    /// Alle Profile in stabiler Reihenfolge.
    pub const ALL: [Profile; 5] = [
        Profile::Gpt,
        Profile::Claude,
        Profile::Gemini,
        Profile::Llama,
        Profile::Generic,
    ];

    /// Stabile Textkennung für Konfiguration und IPC.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Profile::Gpt => "gpt",
            Profile::Claude => "claude",
            Profile::Gemini => "gemini",
            Profile::Llama => "llama",
            Profile::Generic => "generic",
        }
    }

    /// Sucht ein Profil über seine Textkennung. Unbekannte Namen liefern `None`.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Profile> {
        Profile::ALL.into_iter().find(|p| p.as_str() == name)
    }

    /// Durchschnittliche UTF-8-Bytes je Token für Wortläufe, in Tausendsteln.
    ///
    /// Das sind Richtwerte für englischen und deutschen Fließtext. Sie sind
    /// bewusst konstant und dokumentiert, nicht gemessen (FR-STA-020).
    #[must_use]
    pub const fn bytes_per_token_milli(self) -> u32 {
        match self {
            Profile::Gpt | Profile::Gemini | Profile::Generic => 4_000,
            Profile::Claude => 3_500,
            Profile::Llama => 3_800,
        }
    }
}

impl fmt::Display for Profile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Ergebnis einer Zählung. Trägt die Genauigkeit mit sich.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TokenCount {
    /// Anzahl der Tokens (bei Schätzern ein Näherungswert).
    pub tokens: usize,
    /// `true` nur bei einem exakten Offline-Verfahren, sonst `false`.
    pub exact: bool,
}

impl TokenCount {
    /// Anzeigetext: mit „≈“ vorn, solange der Wert nicht exakt ist (FR-STA-020).
    #[must_use]
    pub fn display(&self) -> String {
        if self.exact {
            self.tokens.to_string()
        } else {
            format!("≈ {}", self.tokens)
        }
    }
}

impl fmt::Display for TokenCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.display())
    }
}

/// Port zum Zählen von Tokens. Implementierungen sind rein und deterministisch.
pub trait TokenCounter {
    /// Das Profil, nach dem gezählt wird.
    fn profile(&self) -> Profile;

    /// Zählt die Tokens eines Textes.
    fn count(&self, text: &str) -> TokenCount;
}

/// Schätzer mit Profilfaktor. Nie exakt (FR-STA-020).
///
/// Verfahren, ein Durchlauf über den Text:
/// - Ein Lauf aus Buchstaben, Ziffern und `_` kostet
///   `ceil(Bytes / Bytes-je-Token)` Tokens, mindestens 1.
/// - Jedes sonstige sichtbare Zeichen (Satzzeichen, Symbole) kostet 1 Token.
/// - Jeder Zeilenumbruch kostet 1 Token. Übrige Leerzeichen sind frei, weil
///   gängige Tokenizer sie an das folgende Wort binden.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EstimateCounter {
    profile: Profile,
}

impl EstimateCounter {
    /// Erzeugt den Schätzer für ein Profil.
    #[must_use]
    pub const fn new(profile: Profile) -> Self {
        Self { profile }
    }
}

impl Default for EstimateCounter {
    fn default() -> Self {
        Self::new(Profile::Generic)
    }
}

impl TokenCounter for EstimateCounter {
    fn profile(&self) -> Profile {
        self.profile
    }

    fn count(&self, text: &str) -> TokenCount {
        let bpt = u64::from(self.profile.bytes_per_token_milli());
        let mut tokens: u64 = 0;
        let mut run_bytes: u64 = 0;

        for c in text.chars() {
            if c.is_alphanumeric() || c == '_' {
                run_bytes += c.len_utf8() as u64;
                continue;
            }
            tokens += run_cost(run_bytes, bpt);
            run_bytes = 0;
            if c == '\n' || (!c.is_whitespace() && !c.is_control()) {
                tokens += 1;
            }
        }
        tokens += run_cost(run_bytes, bpt);

        TokenCount {
            tokens: usize::try_from(tokens).unwrap_or(usize::MAX),
            exact: false,
        }
    }
}

/// Kosten eines Wortlaufs: `ceil(bytes * 1000 / bpt)`, bei leerem Lauf 0.
fn run_cost(run_bytes: u64, bytes_per_token_milli: u64) -> u64 {
    if run_bytes == 0 {
        return 0;
    }
    (run_bytes * 1_000).div_ceil(bytes_per_token_milli).max(1)
}

/// Ampelzustand eines Kontextbudgets (Anzeige mit „≈“, FR-UI-011).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BudgetStatus {
    /// Unter der Warnschwelle.
    Ok,
    /// Ab der Warnschwelle, aber noch im Limit.
    Warn,
    /// Über dem Limit.
    Over,
}

/// Kontextbudget in Tokens mit Warnschwelle in Prozent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Budget {
    /// Obergrenze in Tokens.
    pub limit: usize,
    /// Warnschwelle in Prozent des Limits (0 bis 100).
    pub warn_percent: u8,
}

impl Budget {
    /// Standard-Warnschwelle: 80 % des Limits.
    pub const DEFAULT_WARN_PERCENT: u8 = 80;

    /// Erzeugt ein Budget mit der Standard-Warnschwelle.
    #[must_use]
    pub const fn new(limit: usize) -> Self {
        Self {
            limit,
            warn_percent: Self::DEFAULT_WARN_PERCENT,
        }
    }

    /// Bewertet einen Verbrauch. Ein Limit von 0 gilt jeden Verbrauch über 0 als `Over`.
    #[must_use]
    pub fn status(&self, used: usize) -> BudgetStatus {
        if used > self.limit {
            return BudgetStatus::Over;
        }
        let warn_at = (self.limit as u128 * u128::from(self.warn_percent.min(100))).div_ceil(100);
        if self.limit > 0 && used as u128 >= warn_at {
            BudgetStatus::Warn
        } else {
            BudgetStatus::Ok
        }
    }

    /// Anteil des Verbrauchs am Limit in Prozent, auf 0 bis 100 begrenzt für Balken.
    #[must_use]
    pub fn percent(&self, used: usize) -> u8 {
        if self.limit == 0 {
            return if used == 0 { 0 } else { 100 };
        }
        let p = (used as u128 * 100) / self.limit as u128;
        u8::try_from(p.min(100)).unwrap_or(100)
    }
}

/// Zerlegt Text anhand eines Token-Limits in zusammenhängende Teile an Zeilengrenzen.
///
/// Jede Zeile bleibt ganz. Eine einzelne Zeile über dem Limit wird als eigener
/// Teil ausgegeben (kein Schnitt mitten in der Zeile). Zwischen den Teilen geht
/// kein Byte verloren: die Teile ergeben aneinandergehängt den Eingabetext.
#[must_use]
pub fn chunk_by_tokens<'a>(
    counter: &dyn TokenCounter,
    text: &'a str,
    max_tokens: usize,
) -> Vec<&'a str> {
    let mut chunks = Vec::new();
    let mut start = 0;
    let mut used = 0usize;
    let mut pos = 0;

    for line in text.split_inclusive('\n') {
        let cost = counter.count(line).tokens;
        if pos > start && used.saturating_add(cost) > max_tokens {
            chunks.push(&text[start..pos]);
            start = pos;
            used = 0;
        }
        used = used.saturating_add(cost);
        pos += line.len();
    }
    if pos > start {
        chunks.push(&text[start..pos]);
    }
    chunks
}

#[cfg(test)]
mod tests {
    use super::*;

    fn generic() -> EstimateCounter {
        EstimateCounter::default()
    }

    #[test]
    fn empty_text_is_zero_and_never_exact() {
        let c = generic().count("");
        assert_eq!(c.tokens, 0);
        assert!(!c.exact);
    }

    #[test]
    fn estimates_are_marked_with_approx_sign() {
        let c = generic().count("Hallo Welt");
        assert!(c.display().starts_with('≈'));
        assert_eq!(c.to_string(), c.display());
    }

    #[test]
    fn exact_count_has_no_approx_sign() {
        let c = TokenCount {
            tokens: 7,
            exact: true,
        };
        assert_eq!(c.display(), "7");
    }

    #[test]
    fn word_cost_rounds_up_by_bytes() {
        // 4 Bytes bei 4 Bytes je Token: 1 Token. 5 Bytes: 2 Tokens.
        assert_eq!(generic().count("abcd").tokens, 1);
        assert_eq!(generic().count("abcde").tokens, 2);
    }

    #[test]
    fn punctuation_and_newlines_cost_one_each() {
        // "a" 1, "," 1, "b" 1, "\n" 1
        assert_eq!(generic().count("a,b\n").tokens, 4);
    }

    #[test]
    fn plain_spaces_are_free() {
        assert_eq!(generic().count("a b").tokens, 2);
        assert_eq!(generic().count("a     b").tokens, 2);
    }

    #[test]
    fn umlauts_cost_more_than_ascii_of_same_length() {
        // "ääää" sind 8 Bytes, "aaaa" 4 Bytes.
        assert!(generic().count("ääää").tokens > generic().count("aaaa").tokens);
    }

    #[test]
    fn claude_profile_counts_at_least_as_many_as_generic() {
        let text = "Ein längerer Beispielsatz mit einigen Wörtern, Zahlen 12345 und Zeichen.";
        let claude = EstimateCounter::new(Profile::Claude).count(text).tokens;
        assert!(claude >= generic().count(text).tokens);
    }

    #[test]
    fn counting_is_deterministic() {
        let text = "fn main() { println!(\"hi\"); }";
        assert_eq!(generic().count(text), generic().count(text));
    }

    #[test]
    fn handles_one_mebibyte_without_overflow() {
        let text = "wort ".repeat(1024 * 1024 / 5);
        assert!(generic().count(&text).tokens > 100_000);
    }

    #[test]
    fn profile_names_round_trip() {
        for p in Profile::ALL {
            assert_eq!(Profile::from_name(p.as_str()), Some(p));
        }
        assert_eq!(Profile::from_name("unbekannt"), None);
    }

    #[test]
    fn budget_status_thresholds() {
        let b = Budget::new(100);
        assert_eq!(b.status(0), BudgetStatus::Ok);
        assert_eq!(b.status(79), BudgetStatus::Ok);
        assert_eq!(b.status(80), BudgetStatus::Warn);
        assert_eq!(b.status(100), BudgetStatus::Warn);
        assert_eq!(b.status(101), BudgetStatus::Over);
    }

    #[test]
    fn budget_with_zero_limit() {
        let b = Budget::new(0);
        assert_eq!(b.status(0), BudgetStatus::Ok);
        assert_eq!(b.status(1), BudgetStatus::Over);
        assert_eq!(b.percent(0), 0);
        assert_eq!(b.percent(1), 100);
    }

    #[test]
    fn budget_percent_is_capped() {
        let b = Budget::new(200);
        assert_eq!(b.percent(50), 25);
        assert_eq!(b.percent(10_000), 100);
    }

    #[test]
    fn chunks_reassemble_to_input() {
        let text = "eins zwei\ndrei vier\nfünf sechs\nsieben\n";
        let chunks = chunk_by_tokens(&generic(), text, 5);
        assert!(chunks.len() > 1);
        assert_eq!(chunks.concat(), text);
    }

    #[test]
    fn chunks_respect_limit_when_lines_fit() {
        let text = "a\nb\nc\nd\n";
        let counter = generic();
        for chunk in chunk_by_tokens(&counter, text, 4) {
            assert!(counter.count(chunk).tokens <= 4);
        }
    }

    #[test]
    fn oversized_single_line_becomes_own_chunk() {
        let text = "kurz\nsehr sehr sehr sehr lange zeile hier\nkurz\n";
        let chunks = chunk_by_tokens(&generic(), text, 3);
        assert_eq!(chunks.concat(), text);
        assert!(chunks.iter().any(|c| c.starts_with("sehr")));
    }

    #[test]
    fn chunking_empty_text_yields_nothing() {
        assert!(chunk_by_tokens(&generic(), "", 10).is_empty());
    }
}
