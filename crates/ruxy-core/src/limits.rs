//! Grenzwerte mit den Defaults aus der Spezifikation. Alle Werte sind konfigurierbar (Kap. 16).

use std::time::Duration;

const KIB: usize = 1024;
const MIB: usize = 1024 * KIB;

/// Laufzeitgrenzen. `Default` liefert die Spezifikationswerte.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Maximale Textgröße einer Erfassung (FR-CAP-007).
    pub max_text_bytes: usize,
    /// Maximale Bildgröße einer Erfassung (FR-DAT-003).
    pub max_image_bytes: usize,
    /// Ab dieser Größe liegt eine Repräsentation als Datei im Blob-Verzeichnis (K-06, D-1).
    pub max_inline_repr_bytes: usize,
    /// Maximale Zeichenzahl der Vorschau (FR-ENG-003).
    pub max_preview_chars: usize,
    /// Maximale Anzahl Ausgabeelemente je Lauf (FR-ENG-005).
    pub max_output_items: usize,
    /// Ab dieser Größe läuft eine Aktion als Job mit Abbruchmöglichkeit (FR-ARC-011).
    pub cancellable_threshold_bytes: usize,
    /// Laufzeitlimit einer Aktion (FR-ENG-005).
    pub action_timeout: Duration,
    /// Fenster, in dem identischer Inhalt als Dublette gilt (FR-DAT-004).
    pub dedup_window: Duration,
    /// Aufbewahrung im Papierkorb (FR-DAT-007).
    pub trash_retention: Duration,
    /// Maximale Versionen je Element (FR-DAT-006).
    pub max_versions_per_item: usize,
    /// Kapazität der begrenzten Kanäle zwischen Threads (FR-ARC-010).
    pub channel_capacity: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_text_bytes: 5 * MIB,
            max_image_bytes: 10 * MIB,
            max_inline_repr_bytes: 256 * KIB,
            max_preview_chars: 100_000,
            max_output_items: 10_000,
            cancellable_threshold_bytes: 256 * KIB,
            action_timeout: Duration::from_secs(30),
            dedup_window: Duration::from_secs(10 * 60),
            trash_retention: Duration::from_secs(30 * 24 * 60 * 60),
            max_versions_per_item: 50,
            channel_capacity: 256,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_specification() {
        let l = Limits::default();
        assert_eq!(l.max_text_bytes, 5 * 1024 * 1024);
        assert_eq!(l.max_inline_repr_bytes, 256 * 1024);
        assert_eq!(l.max_preview_chars, 100_000);
        assert_eq!(l.max_versions_per_item, 50);
        assert_eq!(l.channel_capacity, 256);
    }
}
