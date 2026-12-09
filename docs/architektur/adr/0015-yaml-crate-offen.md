# ADR-015: YAML-Crate offen

- **Status:** Offen (Entscheidung in Phase 2, vor Pipelines)
- **Datum:** 09.12.2026

## Kontext
`serde_yaml` ist nicht mehr gepflegt. Serde-basierte YAML-Parser erhalten keine Kommentare und keine Reihenfolge, die FR-ENG-007 verlangt (K-14).

## Entscheidung (vorläufig)
YAML-Aktionen arbeiten textbasiert (Zeilen und Einrückung). Ein Parser dient nur der Validierung. Welcher Parser das ist, bewertet ein Spike, bevor Pipelines gebaut werden. Die Bewertung umfasst Pflege, Lizenz (ADR-010), Fehlermeldungen mit Zeile und Spalte sowie Fuzzing.

## Konsequenzen
- Die Pipeline-Datei bleibt lesbar und behält Kommentare des Nutzers.
- Der Validator liefert feldgenaue Fehler (FR-PIP-024).

## Alternativen
- **Nur serde:** verworfen, weil Kommentare verloren gehen.
