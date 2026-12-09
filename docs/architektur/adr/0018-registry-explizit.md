# ADR-018: Aktionsregistrierung explizit, Aktions-IDs als Schema

- **Status:** Akzeptiert
- **Datum:** 09.12.2026

## Kontext
Aktionen werden von CLI, UI, Pipelines und Agenten über ihre ID angesprochen. Diese IDs sind eine stabile öffentliche Grenze (Architektur Kap. 11).

## Entscheidung
- Aktionen werden in `builtin_actions()` eingetragen. Es gibt keine Laufzeitregistrierung und keine Magie über Linker-Sammlungen.
- IDs folgen dem Schema `präfix.name` in Kleinbuchstaben. Der Test in `ruxy-actions` prüft Eindeutigkeit und Schema.

## Konsequenzen
- Die Liste ist im Code sichtbar und testbar. Das Fehlen einer Aktion fällt beim Test auf.
- Neue Aktionen brauchen eine Zeile in der Registry. Das ist bewusst.

## Alternativen
- **`inventory`-Sammlung zur Compile-Zeit:** verworfen wegen schwer nachvollziehbarer Einbindung und Problemen bei Tests.
