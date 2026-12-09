//! Korpustests: Erkennung und Secret-Scanner gegen die Beispiele aus `ruxy-testkit` (R-S2).

use ruxy_testkit::{BENIGN_CORPUS, KIND_CORPUS};

#[test]
fn kind_corpus_is_classified_correctly() {
    let mut wrong = Vec::new();
    for (text, expected) in KIND_CORPUS {
        let got = ruxy_detect::detect_kind(text);
        if got != *expected {
            wrong.push(format!("{expected:?} erwartet, {got:?} erkannt: {text:?}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "Fehlklassifikationen:\n{}",
        wrong.join("\n")
    );
}

#[test]
fn benign_corpus_has_no_secret_findings() {
    for text in BENIGN_CORPUS {
        assert!(
            ruxy_detect::scan(text).is_empty(),
            "Fehlalarm bei: {text:?}"
        );
    }
}
