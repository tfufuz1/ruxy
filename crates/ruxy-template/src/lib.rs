//! Vorlagen-Parser und -Renderer (Schicht E1, Meilenstein M3/M4, Phase 1 minimal).
//!
//! Umgesetzt sind FR-TPL-001 (Platzhalter-Syntax `{{…}}`), FR-TPL-020 (Escape
//! `\{{`), FR-TPL-021 (unaufgelöste Platzhalter werden gemeldet, nie still
//! durch einen Leerstring ersetzt), FR-TPL-023 (deterministisch, ohne
//! Seiteneffekte) und der Platzhalter-Check FR-STA-022.
//!
//! Das Crate liest keine Dateien und hat keine Uhr. Werte für `clipboard`,
//! `file`, `element` oder `date` liefert der Aufrufer über [`Resolver`].
//! Die Prüfung von `templates.allowed_roots` (FR-TPL-022) liegt damit beim
//! Aufrufer, der die Datei liest. Bedingte Blöcke, Schleifen und verschachtelte
//! Vorlagen (FR-TPL-004/005) gehören zur Phase 2.

use std::collections::BTreeMap;
use std::fmt;
use std::ops::Range;

use ruxy_core::{ErrorCode, RuxyError};

/// Ein Platzhalter aus `{{…}}`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Placeholder {
    /// `{{clipboard}}`: aktuelle Zwischenablage.
    Clipboard,
    /// `{{selection}}`: aktuelle Auswahl in der UI.
    Selection,
    /// `{{stack}}`: Stapelinhalt.
    Stack,
    /// `{{tokens}}`: Tokens des Ergebnisses.
    Tokens,
    /// `{{slot:3}}`: Slot-Inhalt.
    Slot(u32),
    /// `{{date}}` oder `{{date:%Y-%m-%d}}`.
    Date(Option<String>),
    /// `{{time}}` oder `{{time:%H:%M}}`.
    Time(Option<String>),
    /// `{{input:Frage}}` oder `{{input:Frage|default=…}}`.
    Input {
        /// Text der Frage, zugleich Schlüssel der Eingabe.
        question: String,
        /// Vorgabewert, wenn nichts eingegeben wurde.
        default: Option<String>,
    },
    /// `{{choice:a|b|c}}`: Auswahl aus festen Optionen.
    Choice(Vec<String>),
    /// `{{element:ordner/name}}`: anderes Element.
    Element(String),
    /// `{{file:pfad}}`: Dateiinhalt.
    File(String),
    /// Jeder andere Name, z. B. `params.x` oder `input.title` (FR-PIP-022).
    Named(String),
}

/// Ein Teil einer Vorlage: Text oder Platzhalter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Segment {
    /// Literaler Text. Escapes sind bereits aufgelöst.
    Text(String),
    /// Platzhalter mit Quelltext (`{{…}}` samt Klammern) und Byte-Bereich.
    Var {
        /// Der Platzhalter.
        placeholder: Placeholder,
        /// Quelltext inklusive `{{` und `}}`.
        source: String,
        /// Byte-Bereich in der Vorlage.
        span: Range<usize>,
    },
}

/// Geparste Vorlage.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Template {
    /// Teile in Reihenfolge des Quelltexts.
    pub segments: Vec<Segment>,
}

fn parse_error(offset: usize, message: &str) -> RuxyError {
    RuxyError::new(
        ErrorCode::InvalidInput,
        format!("Vorlage, Byte {offset}: {message}"),
    )
}

/// Zerlegt eine Vorlage in Text und Platzhalter.
///
/// # Errors
/// `E_INVALID_INPUT` bei einem nicht geschlossenen `{{`, einem leeren
/// Platzhalter oder einer ungültigen Angabe (z. B. `{{slot:abc}}`).
pub fn parse(source: &str) -> Result<Template, RuxyError> {
    let mut segments = Vec::new();
    let mut text = String::new();
    let mut pos = 0;

    while pos < source.len() {
        let rest = &source[pos..];
        if rest.starts_with("\\{{") {
            text.push_str("{{");
            pos += 3;
        } else if let Some(after) = rest.strip_prefix("{{") {
            let Some(close) = after.find("}}") else {
                return Err(parse_error(pos, "`{{` ohne schließendes `}}`"));
            };
            let end = pos + 2 + close + 2;
            let inner = &after[..close];
            let placeholder = parse_placeholder(inner.trim(), pos)?;
            if !text.is_empty() {
                segments.push(Segment::Text(std::mem::take(&mut text)));
            }
            segments.push(Segment::Var {
                placeholder,
                source: source[pos..end].to_string(),
                span: pos..end,
            });
            pos = end;
        } else {
            let Some(c) = rest.chars().next() else {
                break;
            };
            text.push(c);
            pos += c.len_utf8();
        }
    }
    if !text.is_empty() {
        segments.push(Segment::Text(text));
    }
    Ok(Template { segments })
}

fn parse_placeholder(inner: &str, offset: usize) -> Result<Placeholder, RuxyError> {
    if inner.is_empty() {
        return Err(parse_error(offset, "leerer Platzhalter"));
    }
    let (name, arg) = match inner.split_once(':') {
        Some((n, a)) => (n.trim(), Some(a)),
        None => (inner, None),
    };
    let no_arg = |p: Placeholder| match arg {
        None => Ok(p),
        Some(_) => Err(parse_error(
            offset,
            &format!("`{name}` nimmt kein Argument"),
        )),
    };
    let need_arg = |what: &str| match arg.map(str::trim) {
        Some(a) if !a.is_empty() => Ok(a),
        _ => Err(parse_error(offset, &format!("`{name}` braucht {what}"))),
    };

    match name {
        "clipboard" => no_arg(Placeholder::Clipboard),
        "selection" => no_arg(Placeholder::Selection),
        "stack" => no_arg(Placeholder::Stack),
        "tokens" => no_arg(Placeholder::Tokens),
        "slot" => {
            let n = need_arg("eine Nummer")?;
            let n = n
                .parse::<u32>()
                .map_err(|_| parse_error(offset, "Slot-Nummer ist keine Zahl"))?;
            Ok(Placeholder::Slot(n))
        }
        "date" => Ok(Placeholder::Date(arg.map(|a| a.trim().to_string()))),
        "time" => Ok(Placeholder::Time(arg.map(|a| a.trim().to_string()))),
        "input" => {
            let a = need_arg("eine Frage")?;
            let (question, default) = match a.split_once('|') {
                Some((q, rest)) => {
                    let default = rest.trim().strip_prefix("default=").ok_or_else(|| {
                        parse_error(offset, "nach `|` ist nur `default=…` erlaubt")
                    })?;
                    (q.trim(), Some(default.to_string()))
                }
                None => (a, None),
            };
            if question.is_empty() {
                return Err(parse_error(offset, "leere Frage"));
            }
            Ok(Placeholder::Input {
                question: question.to_string(),
                default,
            })
        }
        "choice" => {
            let a = need_arg("Optionen")?;
            let options: Vec<String> = a.split('|').map(|o| o.trim().to_string()).collect();
            if options.iter().any(String::is_empty) {
                return Err(parse_error(offset, "leere Option"));
            }
            Ok(Placeholder::Choice(options))
        }
        "element" => Ok(Placeholder::Element(
            need_arg("einen Pfad oder eine ID")?.to_string(),
        )),
        "file" => Ok(Placeholder::File(need_arg("einen Pfad")?.to_string())),
        _ => Ok(Placeholder::Named(inner.to_string())),
    }
}

/// Liefert die Werte für Platzhalter. `None` heißt: nicht auflösbar.
pub trait Resolver {
    /// Löst einen Platzhalter auf. Muss deterministisch und ohne Seiteneffekte sein.
    fn resolve(&self, placeholder: &Placeholder) -> Option<String>;
}

/// Einfache Wertesammlung als [`Resolver`]. Alles, was fehlt, bleibt unaufgelöst.
#[derive(Clone, Debug, Default)]
pub struct Values {
    /// Wert für `{{clipboard}}`.
    pub clipboard: Option<String>,
    /// Wert für `{{selection}}`.
    pub selection: Option<String>,
    /// Wert für `{{stack}}`.
    pub stack: Option<String>,
    /// Wert für `{{tokens}}`.
    pub tokens: Option<String>,
    /// Werte für `{{slot:n}}`.
    pub slots: BTreeMap<u32, String>,
    /// Eingaben für `{{input:Frage}}`, Schlüssel ist die Frage.
    pub inputs: BTreeMap<String, String>,
    /// Gewählte Option je `{{choice:…}}`, Schlüssel ist die Optionsliste mit `|`.
    pub choices: BTreeMap<String, String>,
    /// Fertig formatierte Daten. Schlüssel ist das Format, `""` für `{{date}}`.
    pub dates: BTreeMap<String, String>,
    /// Fertig formatierte Zeiten. Schlüssel ist das Format, `""` für `{{time}}`.
    pub times: BTreeMap<String, String>,
    /// Inhalte für `{{element:…}}`, Schlüssel ist die Angabe in der Vorlage.
    pub elements: BTreeMap<String, String>,
    /// Inhalte für `{{file:…}}`. Der Aufrufer prüft `allowed_roots` (FR-TPL-022).
    pub files: BTreeMap<String, String>,
    /// Werte für übrige Namen wie `params.x`.
    pub named: BTreeMap<String, String>,
}

impl Resolver for Values {
    fn resolve(&self, placeholder: &Placeholder) -> Option<String> {
        match placeholder {
            Placeholder::Clipboard => self.clipboard.clone(),
            Placeholder::Selection => self.selection.clone(),
            Placeholder::Stack => self.stack.clone(),
            Placeholder::Tokens => self.tokens.clone(),
            Placeholder::Slot(n) => self.slots.get(n).cloned(),
            Placeholder::Date(fmt) => self.dates.get(fmt.as_deref().unwrap_or("")).cloned(),
            Placeholder::Time(fmt) => self.times.get(fmt.as_deref().unwrap_or("")).cloned(),
            Placeholder::Input { question, default } => self
                .inputs
                .get(question)
                .cloned()
                .or_else(|| default.clone()),
            Placeholder::Choice(options) => {
                let chosen = self.choices.get(&options.join("|"))?;
                options.contains(chosen).then(|| chosen.clone())
            }
            Placeholder::Element(key) => self.elements.get(key).cloned(),
            Placeholder::File(key) => self.files.get(key).cloned(),
            Placeholder::Named(name) => self.named.get(name).cloned(),
        }
    }
}

/// Ein nicht auflösbarer Platzhalter im Ergebnis (FR-TPL-021).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unresolved {
    /// Quelltext des Platzhalters, z. B. `{{clipboard}}`.
    pub source: String,
    /// Byte-Bereich in der Vorlage.
    pub span: Range<usize>,
}

impl fmt::Display for Unresolved {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unaufgelöst: {} (Byte {})", self.source, self.span.start)
    }
}

/// Ergebnis des Renderns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rendered {
    /// Ausgabetext. Unaufgelöste Platzhalter stehen unverändert darin.
    pub text: String,
    /// Alle Platzhalter, die nicht aufgelöst werden konnten.
    pub unresolved: Vec<Unresolved>,
}

impl Rendered {
    /// `true`, wenn alle Platzhalter aufgelöst wurden und der Text sicher einsetzbar ist.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.unresolved.is_empty()
    }
}

impl Template {
    /// Setzt die Werte ein. Unaufgelöste Platzhalter bleiben im Text stehen
    /// und werden gemeldet, statt still zu verschwinden (FR-TPL-021).
    #[must_use]
    pub fn render(&self, resolver: &dyn Resolver) -> Rendered {
        let mut text = String::new();
        let mut unresolved = Vec::new();
        for segment in &self.segments {
            match segment {
                Segment::Text(t) => text.push_str(t),
                Segment::Var {
                    placeholder,
                    source,
                    span,
                } => match resolver.resolve(placeholder) {
                    Some(value) => text.push_str(&value),
                    None => {
                        text.push_str(source);
                        unresolved.push(Unresolved {
                            source: source.clone(),
                            span: span.clone(),
                        });
                    }
                },
            }
        }
        Rendered { text, unresolved }
    }

    /// Alle Platzhalter der Vorlage in Reihenfolge.
    #[must_use]
    pub fn placeholders(&self) -> Vec<&Placeholder> {
        self.segments
            .iter()
            .filter_map(|s| match s {
                Segment::Var { placeholder, .. } => Some(placeholder),
                Segment::Text(_) => None,
            })
            .collect()
    }
}

/// Parst und rendert in einem Schritt.
///
/// # Errors
/// Wie [`parse`].
pub fn render(source: &str, resolver: &dyn Resolver) -> Result<Rendered, RuxyError> {
    Ok(parse(source)?.render(resolver))
}

/// Platzhalter-Check für beliebigen Text (FR-STA-022): findet `{{…}}`-Reste.
///
/// Mit `\` maskierte `\{{` zählen nicht. Ein nicht geschlossenes `{{` wird
/// nicht gemeldet. Die Bereiche sind Byte-Bereiche samt Klammern.
#[must_use]
pub fn find_unresolved(text: &str) -> Vec<Range<usize>> {
    let mut found = Vec::new();
    let mut pos = 0;
    while pos < text.len() {
        let rest = &text[pos..];
        if rest.starts_with("\\{{") {
            pos += 3;
        } else if let Some(after) = rest.strip_prefix("{{") {
            match after.find("}}") {
                Some(close) if !after[..close].trim().is_empty() => {
                    let end = pos + 2 + close + 2;
                    found.push(pos..end);
                    pos = end;
                }
                _ => pos += 2,
            }
        } else {
            pos += rest.chars().next().map_or(1, char::len_utf8);
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values() -> Values {
        Values {
            clipboard: Some("CLIP".into()),
            selection: Some("SEL".into()),
            ..Values::default()
        }
    }

    #[test]
    fn plain_text_is_unchanged() {
        let r = render("Hallo Welt", &values()).unwrap();
        assert_eq!(r.text, "Hallo Welt");
        assert!(r.is_complete());
    }

    #[test]
    fn empty_template_renders_empty() {
        let t = parse("").unwrap();
        assert!(t.segments.is_empty());
        assert_eq!(t.render(&values()).text, "");
    }

    #[test]
    fn substitutes_clipboard_and_selection() {
        let r = render("a {{clipboard}} b {{selection}} c", &values()).unwrap();
        assert_eq!(r.text, "a CLIP b SEL c");
        assert!(r.is_complete());
    }

    #[test]
    fn whitespace_inside_braces_is_ignored() {
        let r = render("{{  clipboard  }}", &values()).unwrap();
        assert_eq!(r.text, "CLIP");
    }

    #[test]
    fn escape_yields_literal_braces() {
        let r = render("\\{{clipboard}} und {{clipboard}}", &values()).unwrap();
        assert_eq!(r.text, "{{clipboard}} und CLIP");
        assert!(r.is_complete());
    }

    #[test]
    fn unresolved_placeholders_stay_and_are_reported() {
        let r = render("x {{slot:2}} y {{params.name}}", &Values::default()).unwrap();
        assert_eq!(r.text, "x {{slot:2}} y {{params.name}}");
        assert_eq!(r.unresolved.len(), 2);
        assert_eq!(r.unresolved[0].source, "{{slot:2}}");
        assert_eq!(r.unresolved[0].span, 2..12);
        assert!(!r.is_complete());
    }

    #[test]
    fn missing_value_is_never_an_empty_string() {
        let r = render("[{{clipboard}}]", &Values::default()).unwrap();
        assert_eq!(r.text, "[{{clipboard}}]");
    }

    #[test]
    fn empty_value_is_a_valid_value() {
        let v = Values {
            clipboard: Some(String::new()),
            ..Values::default()
        };
        let r = render("[{{clipboard}}]", &v).unwrap();
        assert_eq!(r.text, "[]");
        assert!(r.is_complete());
    }

    #[test]
    fn slots_and_named_values() {
        let mut v = Values::default();
        v.slots.insert(3, "DREI".into());
        v.named.insert("params.x".into(), "X".into());
        let r = render("{{slot:3}}-{{params.x}}", &v).unwrap();
        assert_eq!(r.text, "DREI-X");
    }

    #[test]
    fn input_uses_value_then_default() {
        let mut v = Values::default();
        let t = "{{input:Name|default=Welt}}";
        assert_eq!(render(t, &v).unwrap().text, "Welt");
        v.inputs.insert("Name".into(), "Anna".into());
        assert_eq!(render(t, &v).unwrap().text, "Anna");
    }

    #[test]
    fn input_without_default_is_unresolved() {
        let r = render("{{input:Frage}}", &Values::default()).unwrap();
        assert_eq!(r.unresolved.len(), 1);
    }

    #[test]
    fn choice_accepts_only_listed_options() {
        let mut v = Values::default();
        v.choices.insert("a|b|c".into(), "b".into());
        assert_eq!(render("{{choice:a|b|c}}", &v).unwrap().text, "b");
        v.choices.insert("a|b|c".into(), "z".into());
        assert!(!render("{{choice:a|b|c}}", &v).unwrap().is_complete());
    }

    #[test]
    fn dates_resolve_by_format() {
        let mut v = Values::default();
        v.dates.insert(String::new(), "09.12.2026".into());
        v.dates.insert("%Y-%m-%d".into(), "2026-12-09".into());
        let r = render("{{date}} / {{date:%Y-%m-%d}} / {{time}}", &v).unwrap();
        assert_eq!(r.text, "09.12.2026 / 2026-12-09 / {{time}}");
        assert_eq!(r.unresolved.len(), 1);
    }

    #[test]
    fn element_and_file_use_the_given_key() {
        let mut v = Values::default();
        v.elements.insert("prompts/review".into(), "REVIEW".into());
        v.files.insert("notes.md".into(), "NOTIZ".into());
        let r = render("{{element:prompts/review}} {{file:notes.md}}", &v).unwrap();
        assert_eq!(r.text, "REVIEW NOTIZ");
    }

    #[test]
    fn values_are_not_rescanned_for_placeholders() {
        let v = Values {
            clipboard: Some("{{selection}}".into()),
            selection: Some("SEL".into()),
            ..Values::default()
        };
        assert_eq!(render("{{clipboard}}", &v).unwrap().text, "{{selection}}");
    }

    #[test]
    fn umlauts_and_multibyte_text_survive() {
        let r = render("Grüße: {{clipboard}} — äöü 日本", &values()).unwrap();
        assert_eq!(r.text, "Grüße: CLIP — äöü 日本");
    }

    #[test]
    fn crlf_is_preserved() {
        let r = render("a\r\n{{clipboard}}\r\nb", &values()).unwrap();
        assert_eq!(r.text, "a\r\nCLIP\r\nb");
    }

    #[test]
    fn unclosed_braces_are_an_error() {
        let err = parse("text {{clipboard").unwrap_err();
        assert_eq!(err.code, ErrorCode::InvalidInput);
        assert!(err.message.contains("Byte 5"));
    }

    #[test]
    fn invalid_placeholders_are_errors() {
        for bad in [
            "{{}}",
            "{{   }}",
            "{{slot}}",
            "{{slot:abc}}",
            "{{clipboard:x}}",
            "{{input:}}",
            "{{input:Q|foo=1}}",
            "{{choice:a||b}}",
            "{{file:}}",
        ] {
            let err = parse(bad).unwrap_err();
            assert_eq!(err.code, ErrorCode::InvalidInput, "{bad}");
        }
    }

    #[test]
    fn placeholders_lists_in_order() {
        let t = parse("{{selection}} text {{slot:1}}").unwrap();
        assert_eq!(
            t.placeholders(),
            vec![&Placeholder::Selection, &Placeholder::Slot(1)]
        );
    }

    #[test]
    fn rendering_is_deterministic() {
        let t = parse("{{clipboard}}|{{params.x}}|{{slot:1}}").unwrap();
        let v = values();
        assert_eq!(t.render(&v), t.render(&v));
    }

    #[test]
    fn find_unresolved_reports_ranges() {
        let text = "a {{x}} b \\{{y}} c {{ z }}";
        let found = find_unresolved(text);
        assert_eq!(found.len(), 2);
        assert_eq!(&text[found[0].clone()], "{{x}}");
        assert_eq!(&text[found[1].clone()], "{{ z }}");
    }

    #[test]
    fn find_unresolved_ignores_unclosed_and_empty() {
        assert!(find_unresolved("{{ offen").is_empty());
        assert!(find_unresolved("{{}} und {{  }}").is_empty());
        assert!(find_unresolved("").is_empty());
    }

    #[test]
    fn one_mebibyte_template_renders() {
        let src = "wort {{clipboard}} ".repeat(55_000);
        assert!(src.len() > 1_000_000);
        let r = render(&src, &values()).unwrap();
        assert!(r.is_complete());
    }
}
