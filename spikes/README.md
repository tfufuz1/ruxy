# Spikes

Spikes sind kurze, zeitlich begrenzte Messungen auf der Zielhardware (MX Linux 25.3, Plasma 6.3.6, Ryzen 5 3500U, 12 GiB). Ihr Ergebnis entscheidet über Gates und ADRs. Sie gehören nicht in den Produktivcode.

Jeder Spike bekommt eine eigene Datei `spikes/S<n>.md` mit Ziel, Aufbau, Messwerten, Ergebnis und Entscheidung. Das Ergebnis fließt in einen ADR, sobald eine Entscheidung fällt.

## Stand

| Spike | Inhalt | Gate | Stand |
|---|---|---|---|
| S0 | Bestandsaufnahme auf dem Zielrechner, `cargo tree -d` für den tokio-Footprint (K-04) | Grundlage | offen |
| S1 | Erfassung mit `wayland-client`, Protokolle ext und wlr (ADR-005) | G-Capture | offen |
| S2 | Klipper deaktivieren, mehrstündiger Alltagstest | G-Capture | offen |
| S3 | Socket, `ruxy toggle` als Shortcut, Fokusübergabe über Aktivierungs-Token (ADR-007) | Popup ≤ 200 ms | offen |
| S4a | egui-Popup: `glow` gegen `wgpu` (ADR-004) | G-UI | offen |
| S4b | Editor: 1 MiB Markdown in `TextEdit` gegen eigenes Widget | G-Editor | offen |
| S4c | Fenster-Lebenszyklus: On-Demand gegen Warm-Modus | ADR „UI-Start“ | offen |
| S5, S5b | Portal und libei, Einfüge-Magazin über das `send`-Ereignis (ADR-006) | G-Paste | offen |
| S6 | KWin-Skript `ruxy-focus`, Latenz der Fokusmeldung | `source_app` | offen |
| S7 | Fünf Kernaktionen auf 1 MiB Text | G-Engine (≤ 50 ms) | offen |

Alle Spikes sind offen. Die Gates und ihre Folgen stehen in der Spezifikation, Kap. 11.2.

## Vorlage für einen Spike

```markdown
# S<n>: <Titel>

- **Ziel:** eine Frage, die sich messen oder beobachten lässt
- **Hypothese:** was erwartet wird
- **Aufbau:** Hardware, Software-Versionen (Plasma, Kernel, Compositor), Schritte
- **Messwerte:** Tabelle mit Rohwerten, nicht nur Zusammenfassung
- **Ergebnis:** bestätigt, widerlegt oder unklar
- **Entscheidung:** welcher ADR betroffen ist, oder „keine“
- **Offen:** was nicht geklärt werden konnte
```

## Regeln

- Messwerte sind Rohwerte mit Datum und Versionen. Schätzungen sind als solche markiert.
- Ein Spike, der scheitert, ist ein Ergebnis. Er wird nicht umgedeutet.
- Keine echten Zwischenablage-Inhalte in den Ergebnissen. Testdaten stammen aus dem Testkorpus.
