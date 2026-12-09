# ADR-001: Zwei Prozesse, Daemon und UI auf Abruf

- **Status:** Akzeptiert
- **Datum:** 09.12.2026

## Kontext
Der Zwischenablagemanager muss immer laufen, ohne Ressourcen zu verbrauchen (Ziel: Daemon ≤ 30 MiB RSS, Leerlauf < 0,5 % CPU). Die Oberfläche wird nur gelegentlich gebraucht, braucht aber mehr Speicher.

## Entscheidung
`ruxyd` ist ein Dauerläufer ohne Oberfläche. Er besitzt Erfassung, Speicher, Engine und IPC-Server. `ruxy-ui` startet bei Bedarf (`ruxy toggle`), zeigt an, bedient und beendet sich wieder. Die UI speichert keine Daten.

## Konsequenzen
- Die Grenze zwischen beiden ist die IPC-Schnittstelle (ADR-003). Jede Funktion der UI ist also auch per CLI erreichbar.
- Fokusübergabe beim Start der UI braucht ein Aktivierungs-Token (Architektur Kap. 3.3).
- Ein Absturz der UI berührt den Daemon nicht.

## Alternativen
- **Monolith mit immer geöffnetem Fenster:** verworfen wegen des Speicherbudgets und weil Wayland Fenster schwer verbergen lässt (R-UI4).
- **Nur CLI ohne Daemon:** verworfen, weil dann nichts erfasst wird, während niemand den Befehl aufruft.
