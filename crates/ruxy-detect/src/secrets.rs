//! Secret-Scanner (FR-SEC-001, FR-SEC-002).
//!
//! Erkennt API-Schlüssel mit gängigen Präfixen, PEM-Private-Keys, JWT,
//! `.env`-Zeilen, Passwortzuweisungen, IBAN (Prüfsumme), Kreditkarten (Luhn)
//! und Tokens mit hoher Entropie. Ein Treffer setzt `sensitive = 1`.
//!
//! Der Scanner arbeitet ohne reguläre Ausdrücke in linearer Zeit, liefert
//! Byte-Bereiche und nie den Klartext eines Fundes in einer Fehlermeldung.
//! Die Treffer sind Hinweise: Fehlalarme und Auslassungen sind möglich (R-S2).

use std::fmt;
use std::ops::Range;

/// Art eines Fundes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SecretKind {
    /// PEM-Block eines privaten Schlüssels.
    PrivateKey,
    /// JSON Web Token.
    Jwt,
    /// API-Schlüssel mit bekanntem Präfix.
    ApiKey,
    /// Wert einer `SCHLÜSSEL=wert`-Zeile in `.env`-Schreibweise.
    EnvLine,
    /// Wert einer Passwort- oder Token-Zuweisung.
    PasswordAssignment,
    /// IBAN mit gültiger Prüfsumme.
    Iban,
    /// Kreditkartennummer mit gültiger Luhn-Prüfsumme.
    CreditCard,
    /// Zeichenkette mit hoher Entropie.
    HighEntropy,
}

impl SecretKind {
    /// Stabile Kennung, auch für `[REDACTED:<typ>:<n>]` (FR-SEC-003).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            SecretKind::PrivateKey => "private_key",
            SecretKind::Jwt => "jwt",
            SecretKind::ApiKey => "api_key",
            SecretKind::EnvLine => "env",
            SecretKind::PasswordAssignment => "password",
            SecretKind::Iban => "iban",
            SecretKind::CreditCard => "credit_card",
            SecretKind::HighEntropy => "high_entropy",
        }
    }
}

impl fmt::Display for SecretKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Ein Fund: Art und Byte-Bereich im untersuchten Text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// Art des Fundes.
    pub kind: SecretKind,
    /// Byte-Bereich des geheimen Teils (immer an Zeichengrenzen).
    pub range: Range<usize>,
}

/// Einstellungen des Scanners.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScanConfig {
    /// Entropie-Erkennung aktiv.
    pub entropy_enabled: bool,
    /// Mindestentropie in Bit je Zeichen für die Entropie-Erkennung.
    pub entropy_bits: f64,
    /// Mindestlänge eines Tokens für die Entropie-Erkennung.
    pub entropy_min_len: usize,
}

impl Default for ScanConfig {
    fn default() -> Self {
        Self {
            entropy_enabled: true,
            entropy_bits: 4.0,
            entropy_min_len: 24,
        }
    }
}

/// Untersucht den Text mit den Standardeinstellungen.
#[must_use]
pub fn scan(text: &str) -> Vec<Finding> {
    scan_with(text, &ScanConfig::default())
}

/// `true`, wenn der Text mindestens einen Fund enthält (setzt `sensitive`).
#[must_use]
pub fn is_sensitive(text: &str) -> bool {
    !scan(text).is_empty()
}

/// Untersucht den Text. Die Funde sind nach Beginn sortiert und überlappungsfrei.
#[must_use]
pub fn scan_with(text: &str, config: &ScanConfig) -> Vec<Finding> {
    let mut acc = Accumulator::default();
    find_private_keys(text, &mut acc);
    find_tokens(text, config, &mut acc);
    find_assignments(text, &mut acc);
    find_ibans(text, &mut acc);
    find_cards(text, &mut acc);
    acc.finish()
}

/// Ersetzt alle Funde durch `[maskiert:<typ>]`. Der übrige Text bleibt unverändert.
///
/// Die Funde müssen aus `scan` für genau diesen Text stammen.
#[must_use]
pub fn mask(text: &str, findings: &[Finding]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut pos = 0;
    for f in findings {
        if f.range.start < pos
            || f.range.end > text.len()
            || !text.is_char_boundary(f.range.start)
            || !text.is_char_boundary(f.range.end)
        {
            continue;
        }
        out.push_str(&text[pos..f.range.start]);
        out.push_str("[maskiert:");
        out.push_str(f.kind.as_str());
        out.push(']');
        pos = f.range.end;
    }
    out.push_str(&text[pos..]);
    out
}

/// Sammelt Funde. Ein früher eingefügter Fund hat Vorrang vor einem späteren.
#[derive(Default)]
struct Accumulator {
    findings: Vec<Finding>,
}

impl Accumulator {
    fn push(&mut self, kind: SecretKind, range: Range<usize>) {
        if range.is_empty() {
            return;
        }
        let overlaps = self
            .findings
            .iter()
            .any(|f| range.start < f.range.end && f.range.start < range.end);
        if !overlaps {
            self.findings.push(Finding { kind, range });
        }
    }

    fn finish(mut self) -> Vec<Finding> {
        self.findings.sort_by_key(|f| f.range.start);
        self.findings
    }
}

fn find_private_keys(text: &str, acc: &mut Accumulator) {
    const BEGIN: &str = "-----BEGIN ";
    let mut from = 0;
    while let Some(rel) = text[from..].find(BEGIN) {
        let start = from + rel;
        let after = start + BEGIN.len();
        let Some(header_end) = text[after..].find("-----") else {
            break;
        };
        let label = &text[after..after + header_end];
        let body_start = after + header_end + 5;
        if label.ends_with("PRIVATE KEY") {
            let end = match text[body_start..].find("-----END ") {
                Some(e) => {
                    let end_label = body_start + e + 9;
                    text[end_label..]
                        .find("-----")
                        .map_or(text.len(), |t| end_label + t + 5)
                }
                None => text.len(),
            };
            acc.push(SecretKind::PrivateKey, start..end);
            from = end;
        } else {
            from = body_start;
        }
    }
}

/// Zeichen, aus denen ein zusammenhängendes Token besteht.
fn is_token_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '+' | '=' | '.')
}

/// Zerlegt in Tokens mit Byte-Anfang. Zeichen außerhalb von `is_token_char` trennen.
fn tokens(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut start: Option<usize> = None;
    let mut chars = text.char_indices();
    let mut done = false;
    std::iter::from_fn(move || {
        if done {
            return None;
        }
        loop {
            match chars.next() {
                Some((i, c)) if is_token_char(c) => {
                    start.get_or_insert(i);
                }
                Some((i, _)) => {
                    if let Some(s) = start.take() {
                        return Some((s, &text[s..i]));
                    }
                }
                None => {
                    done = true;
                    return start.take().map(|s| (s, &text[s..]));
                }
            }
        }
    })
}

fn find_tokens(text: &str, config: &ScanConfig, acc: &mut Accumulator) {
    for (start, token) in tokens(text) {
        let range = start..start + token.len();
        if is_jwt(token) {
            acc.push(SecretKind::Jwt, range);
        } else if is_prefixed_key(token) {
            acc.push(SecretKind::ApiKey, range);
        }
    }
    if config.entropy_enabled {
        for (start, token) in tokens(text) {
            let trimmed = token.trim_matches(['=', '.', '-', '_']);
            if trimmed.len() >= config.entropy_min_len && looks_random(trimmed, config.entropy_bits)
            {
                let offset =
                    start + (token.len() - token.trim_start_matches(['=', '.', '-', '_']).len());
                acc.push(SecretKind::HighEntropy, offset..offset + trimmed.len());
            }
        }
    }
}

fn is_base64url(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn is_jwt(token: &str) -> bool {
    let mut parts = token.split('.');
    let (Some(h), Some(p), Some(s), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    h.starts_with("eyJ")
        && h.len() >= 10
        && is_base64url(h)
        && is_base64url(p)
        && p.len() >= 4
        && is_base64url(s)
}

fn is_prefixed_key(token: &str) -> bool {
    let body = |prefix: &str| token.strip_prefix(prefix);
    let alnum = |s: &str| {
        s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    };
    if let Some(rest) = body("AKIA").or_else(|| body("ASIA")) {
        return rest.len() == 16
            && rest
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit());
    }
    if let Some(rest) = body("AIza") {
        return rest.len() == 35 && alnum(rest);
    }
    for prefix in ["ghp_", "gho_", "ghu_", "ghs_", "ghr_"] {
        if let Some(rest) = body(prefix) {
            return rest.len() >= 30 && alnum(rest);
        }
    }
    for prefix in [
        "github_pat_",
        "glpat-",
        "sk-",
        "sk_live_",
        "sk_test_",
        "rk_live_",
        "pk_live_",
    ] {
        if let Some(rest) = body(prefix) {
            return rest.len() >= 20 && alnum(rest);
        }
    }
    for prefix in ["xoxb-", "xoxp-", "xoxa-", "xoxs-"] {
        if let Some(rest) = body(prefix) {
            return rest.len() >= 20 && alnum(rest);
        }
    }
    false
}

/// Shannon-Entropie in Bit je Zeichen (nur ASCII-Tokens).
fn entropy_bits(s: &str) -> f64 {
    let mut counts = [0u32; 128];
    let mut total = 0u32;
    for b in s.bytes() {
        if let Some(slot) = counts.get_mut(usize::from(b)) {
            *slot += 1;
            total += 1;
        }
    }
    if total == 0 {
        return 0.0;
    }
    let n = f64::from(total);
    counts
        .iter()
        .filter(|&&c| c > 0)
        .map(|&c| {
            let p = f64::from(c) / n;
            -p * p.log2()
        })
        .sum()
}

fn looks_random(token: &str, min_bits: f64) -> bool {
    let has_digit = token.bytes().any(|b| b.is_ascii_digit());
    let has_letter = token.bytes().any(|b| b.is_ascii_alphabetic());
    has_digit && has_letter && entropy_bits(token) >= min_bits
}

const SECRET_WORDS: [&str; 10] = [
    "password",
    "passwd",
    "pwd",
    "secret",
    "token",
    "api_key",
    "apikey",
    "api-key",
    "private_key",
    "access_key",
];

fn is_placeholder(value: &str) -> bool {
    let v = value.to_ascii_lowercase();
    v.len() < 4
        || v.starts_with('<')
        || v.starts_with("${")
        || v.starts_with("$(")
        || v.starts_with("{{")
        || v.chars().all(|c| matches!(c, 'x' | '*' | '.' | '-' | '•'))
        || matches!(
            v.as_str(),
            "null"
                | "none"
                | "true"
                | "false"
                | "empty"
                | "redacted"
                | "password"
                | "secret"
                | "token"
        )
        || v.starts_with("your_")
        || v.starts_with("your-")
}

fn find_assignments(text: &str, acc: &mut Accumulator) {
    let mut line_start = 0;
    for line in text.split_inclusive('\n') {
        scan_assignment_line(text, line_start, line, acc);
        line_start += line.len();
    }
}

fn scan_assignment_line(text: &str, line_start: usize, line: &str, acc: &mut Accumulator) {
    let lower = line.to_ascii_lowercase();
    for word in SECRET_WORDS {
        let mut from = 0;
        while let Some(rel) = lower[from..].find(word) {
            let word_end = from + rel + word.len();
            from = word_end;
            // Rest des Bezeichners überspringen (z. B. `_KEY`, `_value`).
            let ident_end = word_end
                + lower[word_end..]
                    .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
                    .unwrap_or(lower.len() - word_end);
            let rest = &line[ident_end..];
            let after_ws = rest.trim_start_matches([' ', '\t', '"', '\'']);
            let Some(op) = after_ws.chars().next().filter(|c| matches!(c, '=' | ':')) else {
                continue;
            };
            let value_part = &after_ws[op.len_utf8()..];
            let value_trim = value_part.trim_start_matches([' ', '\t']);
            let quote = value_trim
                .chars()
                .next()
                .filter(|c| matches!(c, '"' | '\''));
            let value_body = quote.map_or(value_trim, |q| &value_trim[q.len_utf8()..]);
            let value_len = value_body
                .find(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | ',' | ';'))
                .unwrap_or(value_body.len());
            let value = &value_body[..value_len];
            if is_placeholder(value) {
                continue;
            }
            let value_offset = line.len() - value_body.len();
            let start = line_start + value_offset;
            let key_start = line.trim_start();
            let uppercase_env = op == '='
                && key_start.split('=').next().is_some_and(|k| {
                    !k.is_empty()
                        && k.bytes()
                            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
                });
            let kind = if uppercase_env {
                SecretKind::EnvLine
            } else {
                SecretKind::PasswordAssignment
            };
            if text.is_char_boundary(start) && text.is_char_boundary(start + value.len()) {
                acc.push(kind, start..start + value.len());
            }
        }
    }
}

fn mod97(iban: &str) -> bool {
    // Die ersten vier Zeichen ans Ende, Buchstaben zu Zahlen (A=10 … Z=35).
    let rotated = iban[4..].chars().chain(iban[..4].chars());
    let mut rem: u32 = 0;
    for c in rotated {
        let Some(v) = c.to_digit(36) else {
            return false;
        };
        rem = if v >= 10 {
            (rem * 100 + v) % 97
        } else {
            (rem * 10 + v) % 97
        };
    }
    rem == 1
}

fn find_ibans(text: &str, acc: &mut Accumulator) {
    // Wörter mit Byte-Bereich, getrennt an Leerraum.
    let words: Vec<(usize, &str)> = {
        let mut v = Vec::new();
        let mut start = None;
        for (i, c) in text.char_indices() {
            if c.is_whitespace() {
                if let Some(s) = start.take() {
                    v.push((s, &text[s..i]));
                }
            } else if start.is_none() {
                start = Some(i);
            }
        }
        if let Some(s) = start {
            v.push((s, &text[s..]));
        }
        v
    };

    let mut i = 0;
    while i < words.len() {
        let (start, first) = words[i];
        let b = first.as_bytes();
        let starts_like_iban = b.len() >= 4
            && b[0].is_ascii_uppercase()
            && b[1].is_ascii_uppercase()
            && b[2].is_ascii_digit()
            && b[3].is_ascii_digit()
            && b.iter().all(|c| c.is_ascii_alphanumeric());
        if !starts_like_iban || first.len() > 34 {
            i += 1;
            continue;
        }
        // Folgende Vierergruppen anhängen, solange die Länge passt.
        let mut ends = vec![(start + first.len(), first.len())];
        let mut compact = first.len();
        let mut j = i + 1;
        while j < words.len() {
            let (ws, w) = words[j];
            let adjacent = ws == ends.last().map_or(0, |e| e.0) + 1;
            if !adjacent
                || w.len() > 4
                || !w.bytes().all(|c| c.is_ascii_alphanumeric())
                || compact + w.len() > 34
            {
                break;
            }
            compact += w.len();
            ends.push((ws + w.len(), compact));
            j += 1;
        }
        let mut matched = None;
        for (idx, &(end, len)) in ends.iter().enumerate().rev() {
            if !(15..=34).contains(&len) {
                continue;
            }
            let candidate: String = text[start..end]
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect();
            if mod97(&candidate) {
                matched = Some((end, idx));
                break;
            }
        }
        if let Some((end, idx)) = matched {
            acc.push(SecretKind::Iban, start..end);
            i += idx + 1;
        } else {
            i += 1;
        }
    }
}

fn luhn(digits: &[u8]) -> bool {
    let mut sum = 0u32;
    for (i, d) in digits.iter().rev().enumerate() {
        let mut v = u32::from(*d);
        if i % 2 == 1 {
            v *= 2;
            if v > 9 {
                v -= 9;
            }
        }
        sum += v;
    }
    sum.is_multiple_of(10)
}

fn find_cards(text: &str, acc: &mut Accumulator) {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if !bytes[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let start = i;
        let mut digits = Vec::new();
        let mut end = i;
        while i < bytes.len() {
            let b = bytes[i];
            if b.is_ascii_digit() {
                digits.push(b - b'0');
                i += 1;
                end = i;
            } else if (b == b' ' || b == b'-')
                && bytes.get(i + 1).is_some_and(u8::is_ascii_digit)
                && digits.len() < 19
            {
                i += 1;
            } else {
                break;
            }
        }
        let preceded_by_digit = start > 0 && bytes[start - 1].is_ascii_alphanumeric();
        let followed_by_alnum = bytes.get(end).is_some_and(u8::is_ascii_alphanumeric);
        if !preceded_by_digit
            && !followed_by_alnum
            && (13..=19).contains(&digits.len())
            && luhn(&digits)
        {
            acc.push(SecretKind::CreditCard, start..end);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Alle Prüfwerte sind künstlich erzeugt. Sie werden zur Laufzeit zusammengesetzt,
    // damit im Quelltext kein echtes Schlüsselmuster steht (CLAUDE.md).
    fn fake(prefix: &str, filler: &str, len: usize) -> String {
        let body: String = filler.chars().cycle().take(len).collect();
        format!("{prefix}{body}")
    }

    fn kinds(text: &str) -> Vec<SecretKind> {
        scan(text).into_iter().map(|f| f.kind).collect()
    }

    #[test]
    fn clean_text_has_no_findings() {
        assert!(scan("Das ist ein normaler Text ohne Geheimnisse.").is_empty());
        assert!(scan("").is_empty());
        assert!(!is_sensitive("fn main() { println!(\"hallo\"); }"));
    }

    #[test]
    fn prefixed_api_keys() {
        let gh = fake("ghp_", "aB3dE5", 36);
        assert_eq!(kinds(&format!("token {gh}")), vec![SecretKind::ApiKey]);
        let aws = fake("AKIA", "ABCD2345", 16);
        assert_eq!(kinds(&aws), vec![SecretKind::ApiKey]);
        let slack = fake("xoxb-", "a1b2c3", 30);
        assert_eq!(kinds(&slack), vec![SecretKind::ApiKey]);
    }

    #[test]
    fn short_prefix_lookalikes_are_not_keys() {
        assert!(scan("sk-kurz").is_empty());
        assert!(scan("AKIA123").is_empty());
    }

    #[test]
    fn pem_private_key_block() {
        let pem = format!(
            "vorher\n-----BEGIN {} KEY-----\nQUJDREVGRw==\n-----END {} KEY-----\nnachher",
            "RSA PRIVATE", "RSA PRIVATE"
        );
        let found = scan(&pem);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].kind, SecretKind::PrivateKey);
        let masked = mask(&pem, &found);
        assert!(masked.starts_with("vorher\n[maskiert:private_key]"));
        assert!(masked.ends_with("nachher"));
        assert!(!masked.contains("QUJDREVGRw"));
    }

    #[test]
    fn public_key_block_is_not_flagged() {
        let pem = "-----BEGIN PUBLIC KEY-----\nQUJDREVGRw==\n-----END PUBLIC KEY-----";
        assert!(scan(pem).is_empty());
    }

    #[test]
    fn jwt_is_detected() {
        let jwt = format!(
            "{}.{}.{}",
            "eyJhbGciOiJIUzI1NiJ9", "eyJzdWIiOiJ0ZXN0In0", "c2lnbmF0dXI"
        );
        assert_eq!(kinds(&format!("Bearer {jwt}")), vec![SecretKind::Jwt]);
    }

    #[test]
    fn password_assignments() {
        let found = scan("password = hunter22xyz");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].kind, SecretKind::PasswordAssignment);
        assert_eq!(
            &"password = hunter22xyz"[found[0].range.clone()],
            "hunter22xyz"
        );

        assert_eq!(
            kinds("\"api_key\": \"abcd1234efgh\""),
            vec![SecretKind::PasswordAssignment]
        );
    }

    #[test]
    fn env_lines_use_env_kind() {
        let found = scan("DB_PASSWORD=zwoelf34567\nPORT=8080\n");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].kind, SecretKind::EnvLine);
    }

    #[test]
    fn placeholders_are_not_flagged() {
        for line in [
            "password = <dein-passwort>",
            "password: ${PASSWORD}",
            "token = xxxxxxxx",
            "secret: null",
            "password = {{params.pw}}",
            "api_key = your_api_key_here",
            "password: abc",
        ] {
            assert!(scan(line).is_empty(), "Fehlalarm bei: {line}");
        }
    }

    #[test]
    fn iban_with_valid_checksum() {
        // Öffentliches Beispiel aus der IBAN-Spezifikation (kein echtes Konto).
        assert_eq!(
            kinds("Konto: DE89370400440532013000 bitte"),
            vec![SecretKind::Iban]
        );
        assert_eq!(
            kinds("IBAN DE89 3704 0044 0532 0130 00"),
            vec![SecretKind::Iban]
        );
    }

    #[test]
    fn iban_with_wrong_checksum_is_ignored() {
        assert!(scan("DE89370400440532013001").is_empty());
    }

    #[test]
    fn grouped_iban_range_covers_all_groups() {
        let text = "DE89 3704 0044 0532 0130 00 Ende";
        let found = scan(text);
        assert_eq!(found.len(), 1);
        assert_eq!(&text[found[0].range.clone()], "DE89 3704 0044 0532 0130 00");
    }

    #[test]
    fn credit_card_with_luhn() {
        // Standard-Testnummern der Zahlungsdienstleister.
        assert_eq!(
            kinds("Karte 4111 1111 1111 1111"),
            vec![SecretKind::CreditCard]
        );
        assert_eq!(kinds("4111-1111-1111-1111"), vec![SecretKind::CreditCard]);
        assert_eq!(kinds("4111111111111111"), vec![SecretKind::CreditCard]);
    }

    #[test]
    fn non_luhn_digit_runs_are_ignored() {
        assert!(scan("4111 1111 1111 1112").is_empty());
        assert!(scan("Bestellung 1234567890123456789012").is_empty());
        assert!(scan("Telefon 030 1234567").is_empty());
    }

    #[test]
    fn high_entropy_token() {
        let token = "q8Zr3KxT7mLp2VbN9cYw5HdJ4sFg6AeU";
        assert_eq!(
            kinds(&format!("wert: {token}")),
            vec![SecretKind::HighEntropy]
        );
    }

    #[test]
    fn entropy_detection_can_be_disabled() {
        let cfg = ScanConfig {
            entropy_enabled: false,
            ..ScanConfig::default()
        };
        assert!(scan_with("q8Zr3KxT7mLp2VbN9cYw5HdJ4sFg6AeU", &cfg).is_empty());
    }

    #[test]
    fn long_ordinary_words_are_not_high_entropy() {
        assert!(scan("Donaudampfschifffahrtsgesellschaftskapitaensmuetze").is_empty());
        assert!(scan("release-2026-12-09-final-build-candidate").is_empty());
    }

    #[test]
    fn findings_are_sorted_and_disjoint() {
        let gh = fake("ghp_", "aB3dE5", 36);
        let text = format!("password = hunter22xyz\n{gh}\nKarte 4111 1111 1111 1111\n");
        let found = scan(&text);
        assert_eq!(found.len(), 3);
        for w in found.windows(2) {
            assert!(w[0].range.end <= w[1].range.start);
        }
    }

    #[test]
    fn mask_keeps_text_around_findings() {
        let text = "alt password = hunter22xyz neu";
        let masked = mask(text, &scan(text));
        assert_eq!(masked, "alt password = [maskiert:password] neu");
    }

    #[test]
    fn mask_without_findings_is_identity() {
        assert_eq!(mask("nichts zu tun", &[]), "nichts zu tun");
    }

    #[test]
    fn umlauts_do_not_break_offsets() {
        let text = "Größe: äöü password = geheim1234 üß";
        let found = scan(text);
        assert_eq!(found.len(), 1);
        assert_eq!(&text[found[0].range.clone()], "geheim1234");
        assert!(mask(text, &found).ends_with(" üß"));
    }

    #[test]
    fn handles_one_mebibyte() {
        let text = "ein ganz normaler satz ohne geheimnisse\n".repeat(27_000);
        assert!(text.len() > 1_000_000);
        assert!(scan(&text).is_empty());
    }
}
