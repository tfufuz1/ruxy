//! Inhaltstyp- und Spracherkennung für Text (FR-CAP-009).
//!
//! Die Erkennung ist heuristisch, deterministisch und läuft in einem Durchlauf
//! über die Zeilen. Bild- und Dateilisten-Inhalte (`Kind::Image`, `Kind::Files`)
//! stammen aus den MIME-Typen der Erfassung und werden hier nie geliefert.
//! Stacktraces gehören zu `Kind::Log`.

use ruxy_core::Kind;

/// Ergebnis der Erkennung.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Detection {
    /// Erkannte Art des Inhalts.
    pub kind: Kind,
    /// Programmiersprache, nur bei `Kind::Code` und wenn erkennbar.
    pub language: Option<&'static str>,
}

/// Erkennt Art und Sprache eines Textes.
#[must_use]
pub fn detect(text: &str) -> Detection {
    let kind = detect_kind(text);
    let language = if kind == Kind::Code {
        detect_language(text)
    } else {
        None
    };
    Detection { kind, language }
}

/// Erkennt die Art eines Textes. Leerer oder unauffälliger Text ist `Kind::Text`.
#[must_use]
pub fn detect_kind(text: &str) -> Kind {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Kind::Text;
    }
    let lines: Vec<&str> = trimmed.lines().collect();

    if is_diff(&lines) {
        return Kind::Diff;
    }
    if is_json(trimmed) {
        return Kind::Json;
    }
    if is_xml(trimmed) {
        return Kind::Xml;
    }
    if is_url_list(&lines) {
        return Kind::Url;
    }
    if is_path(&lines) {
        return Kind::Path;
    }
    if count_fences(&lines) >= 2 || has_markdown_table(&lines) {
        return Kind::Markdown;
    }
    if is_log(&lines) {
        return Kind::Log;
    }
    if is_toml(&lines) {
        return Kind::Toml;
    }
    if is_yaml(&lines) {
        return Kind::Yaml;
    }
    if is_table(&lines) {
        return Kind::Table;
    }

    let code = code_score(&lines);
    let markdown = markdown_score(&lines);
    let non_empty = lines.iter().filter(|l| !l.trim().is_empty()).count();
    if code >= 2 && code * 3 >= non_empty && code >= markdown {
        return Kind::Code;
    }
    if markdown >= 2 {
        return Kind::Markdown;
    }
    Kind::Text
}

/// Rät die Programmiersprache eines Codetextes. `None`, wenn nichts passt.
#[must_use]
pub fn detect_language(text: &str) -> Option<&'static str> {
    let has = |needle: &str| text.contains(needle);
    let first = text.lines().find(|l| !l.trim().is_empty()).unwrap_or("");

    if first.starts_with("#!") {
        return Some(if first.contains("python") {
            "python"
        } else if first.contains("node") {
            "javascript"
        } else {
            "shell"
        });
    }
    if has("#include") {
        return Some(if has("std::") || has("iostream") {
            "cpp"
        } else {
            "c"
        });
    }
    if has("package main") || (has("func ") && has(":=")) {
        return Some("go");
    }
    if has("fn ") && (has("let ") || has("->") || has("::") || has("impl ")) {
        return Some("rust");
    }
    if has("public class ") || has("public static void main") || has("System.out.") {
        return Some("java");
    }
    if (has("def ") || has("import ")) && has(":\n") && !text.contains(';') {
        return Some("python");
    }
    if (has("interface ") && has(": string")) || has(": number") {
        return Some("typescript");
    }
    if has("function ") || has("=>") || has("const ") || has("console.log") {
        return Some("javascript");
    }
    if has("SELECT ") && has(" FROM ") {
        return Some("sql");
    }
    if has("$(") || has("fi\n") || has("echo ") {
        return Some("shell");
    }
    None
}

fn is_diff(lines: &[&str]) -> bool {
    if lines.first().is_some_and(|l| l.starts_with("diff --git ")) {
        return true;
    }
    lines.windows(2).any(|w| {
        w[0].starts_with("--- ") && w[1].starts_with("+++ ")
            || w[0].starts_with("@@ -")
                && (w[1].starts_with('+') || w[1].starts_with('-') || w[1].starts_with(' '))
    })
}

fn is_json(trimmed: &str) -> bool {
    let first = trimmed.as_bytes().first().copied();
    let last = trimmed.as_bytes().last().copied();
    let shaped = matches!(
        (first, last),
        (Some(b'{'), Some(b'}')) | (Some(b'['), Some(b']'))
    );
    shaped && serde_json::from_str::<serde_json::Value>(trimmed).is_ok()
}

fn is_xml(trimmed: &str) -> bool {
    if !trimmed.starts_with('<') || !trimmed.ends_with('>') {
        return false;
    }
    if trimmed.starts_with("<?xml") {
        return true;
    }
    let after = &trimmed[1..];
    let name_len = after
        .chars()
        .take_while(|c| c.is_alphanumeric() || matches!(c, '_' | ':' | '-' | '.'))
        .map(char::len_utf8)
        .sum::<usize>();
    name_len > 0 && (trimmed.contains("</") || trimmed.ends_with("/>"))
}

fn is_url_list(lines: &[&str]) -> bool {
    let mut any = false;
    for line in lines {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        let known = ["http://", "https://", "ftp://", "file://"];
        if t.contains(char::is_whitespace) || !known.iter().any(|p| t.starts_with(p)) {
            return false;
        }
        any = true;
    }
    any
}

fn is_path(lines: &[&str]) -> bool {
    let non_empty: Vec<&str> = lines
        .iter()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect();
    let [line] = non_empty.as_slice() else {
        return false;
    };
    if line.contains(char::is_whitespace) {
        return false;
    }
    let unix = line.starts_with('/') && line.len() > 1 && !line.starts_with("//");
    let home = line.starts_with("~/") || line.starts_with("./") || line.starts_with("../");
    let bytes = line.as_bytes();
    let windows = bytes.len() > 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'\\' || bytes[2] == b'/');
    unix || home || windows
}

fn count_fences(lines: &[&str]) -> usize {
    lines
        .iter()
        .filter(|l| l.trim_start().starts_with("```"))
        .count()
}

fn has_markdown_table(lines: &[&str]) -> bool {
    lines.iter().any(|l| {
        let t = l.trim();
        t.starts_with('|')
            && t.ends_with('|')
            && t.contains("---")
            && t.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
    })
}

fn is_log(lines: &[&str]) -> bool {
    let non_empty: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|l| !l.trim().is_empty())
        .collect();
    if non_empty.is_empty() {
        return false;
    }
    let first = non_empty[0].trim_start();
    if first.starts_with("Traceback (most recent call last)")
        || first.starts_with("stack backtrace:")
        || first.contains("panicked at")
        || first.starts_with("Exception in thread")
    {
        return true;
    }
    if non_empty.len() < 2 {
        return false;
    }
    let java_frames = non_empty
        .iter()
        .filter(|l| l.trim_start().starts_with("at ") && l.contains('('))
        .count();
    if java_frames >= 2 {
        return true;
    }
    let hits = non_empty.iter().filter(|l| looks_like_log_line(l)).count();
    hits >= 2 && hits * 2 >= non_empty.len()
}

fn looks_like_log_line(line: &str) -> bool {
    let t = line.trim_start();
    let b = t.as_bytes();
    let iso_date = b.len() >= 10
        && b[..4].iter().all(u8::is_ascii_digit)
        && b[4] == b'-'
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[7] == b'-'
        && b[8..10].iter().all(u8::is_ascii_digit);
    let clock = b.len() >= 8
        && b[..2].iter().all(u8::is_ascii_digit)
        && b[2] == b':'
        && b[3..5].iter().all(u8::is_ascii_digit)
        && b[5] == b':'
        && b[6..8].iter().all(u8::is_ascii_digit);
    if iso_date || clock {
        return true;
    }
    let head: String = t.chars().take(40).collect();
    let head = head.to_ascii_uppercase();
    t.starts_with('[')
        && ["ERROR", "WARN", "INFO", "DEBUG", "TRACE"]
            .iter()
            .any(|lvl| head.contains(lvl))
}

fn is_bare_key(key: &str) -> bool {
    !key.is_empty()
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
}

fn is_toml(lines: &[&str]) -> bool {
    let mut sections = 0usize;
    let mut assignments = 0usize;
    for line in lines {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if t.starts_with('[') && t.ends_with(']') && !t.contains(' ') {
            sections += 1;
            continue;
        }
        if let Some((key, _)) = t.split_once('=')
            && is_bare_key(key.trim())
        {
            assignments += 1;
            continue;
        }
        // Fortsetzungszeilen von Arrays und mehrzeiligen Werten sind eingerückt.
        if line.starts_with(char::is_whitespace) || t == "]" || t.starts_with('"') {
            continue;
        }
        return false;
    }
    sections >= 1 && assignments >= 1 || assignments >= 2
}

fn is_yaml(lines: &[&str]) -> bool {
    let mut keys = 0usize;
    for line in lines {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') || t == "---" || t == "..." {
            continue;
        }
        if t.starts_with("- ") || t == "-" || line.starts_with(char::is_whitespace) {
            continue;
        }
        match t.split_once(':') {
            Some((key, rest)) if is_bare_key(key) && (rest.is_empty() || rest.starts_with(' ')) => {
                keys += 1;
            }
            _ => return false,
        }
    }
    keys >= 2 || (keys >= 1 && lines.first().is_some_and(|l| l.trim() == "---"))
}

fn is_table(lines: &[&str]) -> bool {
    let rows: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|l| !l.trim().is_empty())
        .collect();
    if rows.len() < 2 {
        return false;
    }
    for (sep, min_cols) in [('\t', 1usize), ('|', 1), (',', 2), (';', 2)] {
        let first = rows[0].matches(sep).count();
        if first >= min_cols && rows.iter().all(|r| r.matches(sep).count() == first) {
            return true;
        }
    }
    false
}

fn code_score(lines: &[&str]) -> usize {
    const KEYWORDS: [&str; 22] = [
        "fn ",
        "pub ",
        "def ",
        "class ",
        "import ",
        "from ",
        "use ",
        "function ",
        "const ",
        "let ",
        "var ",
        "return",
        "if ",
        "for ",
        "while ",
        "impl ",
        "struct ",
        "enum ",
        "package ",
        "public ",
        "private ",
        "#include",
    ];
    lines
        .iter()
        .filter(|line| {
            let t = line.trim();
            if t.is_empty() {
                return false;
            }
            let structural =
                t == "}" || t == "{" || t.ends_with(';') || t.ends_with('{') || t.ends_with("):");
            let keyword = KEYWORDS.iter().any(|k| t.starts_with(k))
                && t.contains(['(', ')', '{', '}', ';', '=', ':']);
            let bare = ["import ", "return ", "package ", "#include"]
                .iter()
                .any(|k| t.starts_with(k));
            structural || keyword || bare
        })
        .count()
}

fn markdown_score(lines: &[&str]) -> usize {
    let mut score = 0usize;
    let mut list_lines = 0usize;
    for line in lines {
        let t = line.trim_start();
        let hashes = t.chars().take_while(|&c| c == '#').count();
        if (1..=6).contains(&hashes) && t[hashes..].starts_with(' ') {
            score += 2;
        }
        if t.starts_with("> ") {
            score += 1;
        }
        if t.starts_with("- ") || t.starts_with("* ") || t.starts_with("+ ") {
            list_lines += 1;
        }
        if t.contains("](") && t.contains('[') {
            score += 1;
        }
        if t.contains("**") {
            score += 1;
        }
    }
    if list_lines >= 2 {
        score += 1;
    }
    score
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(text: &str) -> Kind {
        detect_kind(text)
    }

    #[test]
    fn empty_and_prose_are_text() {
        assert_eq!(kind(""), Kind::Text);
        assert_eq!(kind("   \n  "), Kind::Text);
        assert_eq!(
            kind("Das ist ein ganz normaler Satz mit Umlauten: äöü."),
            Kind::Text
        );
    }

    #[test]
    fn json_object_and_array() {
        assert_eq!(kind(r#"{"a": 1, "b": [true, null]}"#), Kind::Json);
        assert_eq!(kind("[1, 2, 3]"), Kind::Json);
    }

    #[test]
    fn broken_json_is_not_json() {
        assert_ne!(kind(r#"{"a": 1,"#), Kind::Json);
        assert_ne!(kind("{ nicht json }"), Kind::Json);
    }

    #[test]
    fn xml_documents() {
        assert_eq!(kind("<?xml version=\"1.0\"?>\n<a><b/></a>"), Kind::Xml);
        assert_eq!(kind("<root attr=\"1\">\n  <child/>\n</root>"), Kind::Xml);
    }

    #[test]
    fn urls_single_and_multiple() {
        assert_eq!(kind("https://example.org/pfad?x=1"), Kind::Url);
        assert_eq!(kind("https://a.example\nhttp://b.example\n"), Kind::Url);
        assert_ne!(kind("siehe https://a.example heute"), Kind::Url);
    }

    #[test]
    fn paths() {
        assert_eq!(kind("/home/user/projekt/src/main.rs"), Kind::Path);
        assert_eq!(kind("~/Dokumente/notiz.txt"), Kind::Path);
        assert_eq!(kind("C:\\Users\\Name\\datei.txt"), Kind::Path);
        assert_ne!(kind("/ und noch Text"), Kind::Path);
    }

    #[test]
    fn unified_diff() {
        let d = "--- a/x.rs\n+++ b/x.rs\n@@ -1,2 +1,2 @@\n-alt\n+neu\n";
        assert_eq!(kind(d), Kind::Diff);
        assert_eq!(kind("diff --git a/x b/x\nindex 1..2\n"), Kind::Diff);
    }

    #[test]
    fn logs_and_stacktraces() {
        let l = "2026-12-09 06:50:01 INFO start\n2026-12-09 06:50:02 ERROR fehler\n";
        assert_eq!(kind(l), Kind::Log);
        let t = "Traceback (most recent call last):\n  File \"x.py\", line 1\nValueError: x";
        assert_eq!(kind(t), Kind::Log);
        let b = "[INFO] eins\n[WARN] zwei\n";
        assert_eq!(kind(b), Kind::Log);
    }

    #[test]
    fn toml_and_yaml_are_distinguished() {
        assert_eq!(
            kind("[package]\nname = \"ruxy\"\nversion = \"0.1.0\"\n"),
            Kind::Toml
        );
        assert_eq!(
            kind("name: ruxy\nversion: 1\nitems:\n  - a\n  - b\n"),
            Kind::Yaml
        );
        assert_eq!(kind("---\nname: ruxy\n"), Kind::Yaml);
    }

    #[test]
    fn tables() {
        assert_eq!(kind("a\tb\tc\n1\t2\t3\n"), Kind::Table);
        assert_eq!(kind("name,alter,stadt\nAnna,30,Berlin\n"), Kind::Table);
        assert_eq!(kind("a | b\n1 | 2\n"), Kind::Table);
    }

    #[test]
    fn markdown_variants() {
        assert_eq!(kind("# Titel\n\nText mit **fett**.\n"), Kind::Markdown);
        assert_eq!(kind("```rust\nfn x() {}\n```\n"), Kind::Markdown);
        assert_eq!(kind("| a | b |\n|---|---|\n| 1 | 2 |\n"), Kind::Markdown);
        assert_eq!(
            kind("- eins\n- zwei\n- drei\n\nsiehe [Link](https://x.org)\n"),
            Kind::Markdown
        );
    }

    #[test]
    fn code_is_detected_with_language() {
        let rust = "fn main() {\n    let x = 1;\n    println!(\"{x}\");\n}\n";
        let d = detect(rust);
        assert_eq!(d.kind, Kind::Code);
        assert_eq!(d.language, Some("rust"));

        let py = "import os\n\ndef f(x):\n    return x + 1\n";
        let d = detect(py);
        assert_eq!(d.kind, Kind::Code);
        assert_eq!(d.language, Some("python"));
    }

    #[test]
    fn python_with_comment_is_code_not_markdown() {
        let py = "# Hilfsfunktion\ndef f(x):\n    return x\n\nprint(f(1))\nif True:\n    pass\n";
        assert_eq!(kind(py), Kind::Code);
    }

    #[test]
    fn language_is_only_set_for_code() {
        assert_eq!(detect("# Titel\n\n**fett**\n").language, None);
        assert_eq!(detect("Nur Text").language, None);
    }

    #[test]
    fn shebang_decides_language() {
        assert_eq!(
            detect_language("#!/usr/bin/env python3\nprint(1)\n"),
            Some("python")
        );
        assert_eq!(detect_language("#!/bin/bash\nls\n"), Some("shell"));
    }

    #[test]
    fn crlf_input_is_handled() {
        assert_eq!(kind("a\tb\r\n1\t2\r\n"), Kind::Table);
        assert_eq!(kind("[a]\r\nx = 1\r\n"), Kind::Toml);
    }

    #[test]
    fn never_returns_binary_kinds() {
        for text in ["", "x", "{}", "a\tb\n1\t2", "fn f() {}\n}\n"] {
            let k = kind(text);
            assert!(k != Kind::Image && k != Kind::Files);
        }
    }
}
