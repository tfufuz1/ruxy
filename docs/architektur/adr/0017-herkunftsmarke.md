# ADR-017: Herkunftsmarke für eigene Angebote

- **Status:** Akzeptiert
- **Datum:** 09.12.2026

## Kontext
Der Daemon setzt die Auswahl selbst, und die eigene Quelle kommt als neues Angebot zurück. Ohne Erkennung entstünde eine Schleife.

## Entscheidung
Jede eigene Quelle trägt den MIME-Typ `application/x-ruxy-origin`. Ein Angebot mit dieser Marke wird nie als neues Element erfasst. Der Fall ist im Capture-Modul getestet.

## Konsequenzen
- Fremde Anwendungen sehen die Marke nicht als Inhalt, weil sie kein Format kennen, das sie anzeigen.
- Die Marke ist zusätzlich zur Inhaltsvergleichs-Dedup (`content_hash`) nötig, weil die Dedup nur Duplikate innerhalb von zehn Minuten erkennt.

## Alternativen
- **Nur Inhalts-Hash:** verworfen, weil ein Angebot mit gleichem Inhalt von außen nicht unterschieden werden kann.
