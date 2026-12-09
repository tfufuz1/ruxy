# ADR-014: Keine Datenbankverschlüsselung im MVP

- **Status:** Vorgeschlagen, Entscheidung durch den Auftraggeber offen (Frage 2)
- **Datum:** 09.12.2026

## Kontext
Die Datenbank enthält Zwischenablage-Inhalte, auch sensible. Verschlüsselung (SQLCipher, `age`) bringt Abhängigkeiten, Schlüsselverwaltung und Performance-Kosten.

## Entscheidung (Vorschlag)
Im MVP ist die Datenbank unverschlüsselt, aber mit Dateirechten 0600 und Verzeichnis 0700 abgelegt. Vorausgesetzt wird eine Festplattenverschlüsselung auf dem Gerät. Sensible Einträge (Passwort-Gate, Secret-Scanner) werden nie dauerhaft gespeichert oder sind maskiert. Ein Tresor mit Verschlüsselung kommt in Phase 3.

## Konsequenzen
- Das Sicherheitsmodell benennt die Voraussetzung ausdrücklich (Architektur Kap. 8).
- Wer früher verschlüsseln will, braucht die Entscheidung vor M1.

## Alternativen
- **SQLCipher ab MVP:** nicht gewählt, weil es eine andere SQLite-Build-Variante erzwingt und der Nutzen gegenüber Festplattenverschlüsselung gering ist.
