# ADR-006: Einfügen in drei Stufen, Stufe 0 als Standard

- **Status:** Akzeptiert (Stufe 1 nach Spike S5)
- **Datum:** 09.12.2026

## Kontext
Das Einfügen in die aktive Anwendung ist unter Wayland nicht frei verfügbar. Simuliertes Tippen braucht Freigaben oder Rechte, die nicht jeder Nutzer erteilen will.

## Entscheidung
| Stufe | Mechanismus | Standard |
|---|---|---|
| 0 | Auswahl setzen, Benachrichtigung. Nutzer fügt mit Ctrl+V ein. | ja |
| 1 | Auswahl setzen, libei sendet Ctrl+V (einmalige Portal-Freigabe) | nach S5 |
| 2 | uinput, Zugriff auf `/dev/uinput` | nur auf Wunsch |

Das Magazin (Kap. 3.4 der Architektur) funktioniert in Stufe 0 über `ruxy paste-next`.

## Konsequenzen
- Die Standardfunktion braucht keine Freigabe. Sie ist also immer verfügbar.
- Stufe 2 erfordert eine Warnung und eine Anleitung zu den Rechten.

## Alternativen
- **Immer Stufe 1 oder 2:** verworfen, weil Freigaben und Rechte die Schwelle zur Nutzung zu hoch machen.
