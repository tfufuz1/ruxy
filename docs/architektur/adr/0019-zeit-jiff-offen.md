# ADR-019: Zeitzonen und Kalenderlogik, Crate-Wahl offen

- **Status:** Vorgeschlagen (Entscheidung vor M4)
- **Datum:** 09.12.2026

## Kontext
Der Kern rechnet in UTC-Millisekunden (ADR-011). Die Anzeige muss in Europe/Berlin erfolgen, mit Sommerzeit. Dafür braucht es eine Zeitzonen-Bibliothek. Der Plan nennt `jiff` als Kandidat.

## Entscheidung (vorläufig)
Der Kern bleibt bei `i64`-Millisekunden und braucht keine Zeitzonen-Crate. Nur die Anzeige in `ruxy-ui` und die Konfiguration der Zeitzone nutzen eine Bibliothek. Der Kandidat ist `jiff`. Vor der Wahl prüft der Entwickler Pflege, Lizenz und Größe.

## Konsequenzen
- Logik mit Zeit bleibt testbar, weil `Clock` steuerbar ist.
- Die Zeitzone wird über die Konfiguration gesetzt und nicht aus der Umgebung gelesen, damit die Ausgabe reproduzierbar bleibt.

## Alternativen
- **`chrono`:** möglich, aber mit älterer Zeitzonen-Modellierung.
