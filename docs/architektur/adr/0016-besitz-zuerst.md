# ADR-016: Besitz der Auswahl vor dem Schreiben in die Datenbank

- **Status:** Akzeptiert (Korrektur K-12 gegenüber dem Konzept)
- **Datum:** 09.12.2026

## Kontext
Nach dem Lesen einer fremden Auswahl muss der Daemon sie übernehmen, damit Einfügen aus dem Speicher möglich bleibt. Die Gesamtspezifikation im Archiv (Kap. 13.2) sieht zuerst das Persistieren vor. Schlägt das Schreiben fehl oder bricht der Lesevorgang ab, bleibt die Auswahl aber in einem unklaren Zustand.

## Entscheidung
Die Reihenfolge im Ingest ist: Lesen, Klassifizierung, Secret-Scan, Normalisierung, Dedup, **Besitz setzen**, dann Persistieren, dann Ereignis. Schlägt das Schreiben fehl, bleibt der Inhalt in der Zwischenablage verfügbar und der Fehler wird gemeldet.

## Konsequenzen
- Die Auswahl ist nie verloren, auch bei einem Datenbankfehler.
- Es gibt ein kurzes Zeitfenster, in dem der Inhalt im Speicher liegt, aber noch nicht in der Datenbank. Ein Absturz in dieser Zeitspanne verliert den Eintrag. Die Spanne ist durch Transaktionsdauer begrenzt und wird gemessen (S1).

## Alternativen
- **Persistieren vor Besitz:** verworfen, weil ein Datenbankfehler die Auswahl dann ohne Ersatz löst.
