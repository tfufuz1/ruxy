# ADR-008: KI-Anbindung als optionales Plugin, standardmäßig aus

- **Status:** Akzeptiert (Umsetzung Phase 3)
- **Datum:** 09.12.2026

## Kontext
Zusammenfassung, Umformulierung oder Übersetzung durch ein Modell können Mehrwert bringen. Sie senden aber Inhalte nach außen, und die Kernfunktion muss ohne Netz laufen.

## Entscheidung
Aktionen mit Präfix `ai.*` sind ein Plugin. Es ist standardmäßig deaktiviert, nutzt ein lokales Modell oder eine API, und jeder Aufruf wird protokolliert. Aktionen des Kerns haben keinen Netzzugriff (FR-ACT-008).

## Konsequenzen
- Ohne Plugin ist der Funktionsumfang vollständig.
- Die Netzschicht liegt in einem eigenen Crate hinter Feature-Flag, nicht im Kern.

## Alternativen
- **Fest eingebaut und aktiv:** verworfen wegen Datenschutz und Abhängigkeiten.
