# ADR-011: Zeit in UTC-Millisekunden, IDs als ULID

- **Status:** Akzeptiert
- **Datum:** 09.12.2026

## Kontext
Zeitstempel müssen über Zeitzonen und Sommerzeit hinweg eindeutig sein. IDs sollen sortierbar, eindeutig ohne zentrale Vergabe und in Skripten lesbar sein.

## Entscheidung
- Zeitstempel sind `i64` in UTC-Unix-Millisekunden. Die Anzeige rechnet in die lokale Zeitzone um.
- Alle IDs (`ItemId`, `VersionId`, `FolderId`) sind ULIDs (Crate `ulid` 3). Sie werden über `Ulid::generate()` erzeugt.
- Die Uhr kommt aus dem Trait `Clock` (ADR-013). Tests nutzen `FixedClock`.

## Konsequenzen
- Sortierung nach ID entspricht der Erstellungsreihenfolge bis auf Millisekunden.
- Die Zeitzonenfrage für die Anzeige ist in ADR-019 offen.

## Alternativen
- **UUIDv4:** nicht sortierbar, schlechtere Indexlokalität.
- **Lokale Zeit speichern:** verworfen wegen Sommerzeit-Mehrdeutigkeit.
