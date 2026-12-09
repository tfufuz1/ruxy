# ADR-002: SQLite ist die Quelle der Wahrheit

- **Status:** Akzeptiert
- **Datum:** 09.12.2026

## Kontext
Inhalte sollen Abstürze und Stromausfälle überstehen (NFR-REL-001). Suche, Filter und Statistik brauchen Abfragen. Die Daten sind lokal und einzelbenutzerisch.

## Entscheidung
SQLite (rusqlite, gebündelt) mit WAL, `synchronous=NORMAL`, `foreign_keys=ON`, `busy_timeout=5000`. Migrationen über `PRAGMA user_version` in Transaktionen. Volltextsuche über contentless FTS5 mit `contentless_delete=1`. Große Repräsentationen liegen als Blob-Dateien, nur der Hash steht in der Datenbank.

## Konsequenzen
- Ein fachlicher Vorgang ist eine Transaktion. Der FTS-Index bleibt damit konsistent (R-D1).
- Der Index lässt sich aus `version`-Daten neu aufbauen. Ein Test prüft das.
- Kein Schema im Code außerhalb der Migrationen.

## Alternativen
- **Dateibasiert (JSON oder TOML je Eintrag):** verworfen, weil Suche und Transaktionen fehlen.
- **Embedded Key-Value-Store:** verworfen, weil SQL für Filter, Statistik und Herkunft gebraucht wird.
