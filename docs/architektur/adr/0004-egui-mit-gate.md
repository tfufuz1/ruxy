# ADR-004: egui als GUI-Toolkit, vorläufig mit Gate S4

- **Status:** Vorläufig (Gate S4 offen)
- **Datum:** 09.12.2026

## Kontext
Die Oberfläche muss schnell starten, wenig Speicher brauchen, unter Wayland (Plasma 6.3) funktionieren und Tastatur-first sein. Die Auswahl eines Toolkits ist nicht ohne Messung entscheidbar.

## Entscheidung
egui (eframe, glow) ist vorläufig gewählt. Vor der Festlegung messen Spikes:
- **S4a:** Popup-Latenz, Fokus, Speicher auf der Zielhardware (Ryzen 5 3500U, iGPU).
- **S4b:** Editor mit 1 MiB Markdown, Ziel < 16 ms je Frame. Bei Scheitern eigenes Widget auf `ropey`.
- **S4c:** Warm-Modus gegenüber On-Demand-Start.

Scheitert S4a, ist Slint der Fallback. Nur die Crate `ruxy-ui` wird ersetzt, weil die Logik in `ruxy-core`, `ruxy-text` und `ruxy-ipc` liegt.

## Konsequenzen
- Die UI-Logik ist ein reines Modell mit `update`-Funktion (Architektur Kap. 7.1), damit ein Wechsel des Toolkits die Logik nicht berührt.
- Das Feature `default_fonts` ist zu aktivieren.

## Alternativen
- **Slint, Qt 6 (cxx-qt):** nicht vorab gewählt. Qt wäre der natürliche KDE-Weg, bringt aber mehr Abhängigkeiten und Speicher. Slint bleibt Fallback.
- **GTK4:** verworfen, weil es auf Plasma nicht zum Stil passt und mehr Speicher braucht.
