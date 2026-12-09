# ADR-009: Versionen sind unveränderlich

- **Status:** Akzeptiert
- **Datum:** 09.12.2026

## Kontext
Jede Aktion soll rückgängig gemacht werden können (Mikro-Historie). Eine Änderung darf eine frühere Fassung nicht zerstören.

## Entscheidung
Eine Version ist nach dem Schreiben unveränderlich. Eine neue Aktion erzeugt Version n+1. Rückgängig setzt `current_version` zurück, ohne zu löschen. Ab 50 Versionen werden alte Zwischenstände zusammengefasst (Squash, Grenze konfigurierbar).

## Konsequenzen
- Speicherbedarf wächst. Gegenmaßnahmen: Blob-Dedup, zstd, Versionsgrenze (R-D2).
- Undo ist ein einfacher Zeiger, kein Gegenbefehl. Das vereinfacht die Engine.

## Alternativen
- **Invertierbare Operationen (Undo-Log):** verworfen, weil nicht alle Aktionen umkehrbar sind (z. B. Zerlegen).
