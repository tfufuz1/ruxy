# ADR-013: Traits nur an den Rändern zur nichtdeterministischen Welt

- **Status:** Akzeptiert
- **Datum:** 09.12.2026

## Kontext
Testbarkeit verlangt, dass Logik ohne Wayland, D-Bus, Uhr oder Zufall läuft. Eine Schicht aus Traits um alles (z. B. ein Repository-Trait über dem Speicher) verdeckt aber echte SQL-Semantik.

## Entscheidung
Traits existieren nur für: Wayland-Erfassung (`ClipboardBackend`), Einfügen (`PasteBackend`), Fokus (`FocusSource`), Benachrichtigung (`Notifier`), Uhr (`Clock`), Zufall und Tokenizer (`TokenCounter`). Jeder hat einen Null- oder Fake-Adapter. Der Speicher wird **nicht** hinter einem Trait versteckt. Er wird mit `:memory:`-SQLite getestet.

## Konsequenzen
- Die reinen Crates (`ruxy-text`, `ruxy-actions`) enthalten keine Zeit-, Datei-, Netz- oder Zufalls-APIs. Das prüft `cargo xtask check-forbidden-apis`.
- Die Schichtprüfung (`cargo xtask check-deps`) verhindert Abhängigkeiten nach oben.

## Alternativen
- **Repository-Trait für alles:** verworfen, weil Testen gegen ein Fake-Repository die SQL-Fehler nicht findet.
