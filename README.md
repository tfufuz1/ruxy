# ruxy

Zwischenablagemanager für KDE Plasma 6 unter Wayland, mit Werkzeugen für Prompting, Context Engineering und Dokumentation mit LLMs und Agenten.

ruxy erfasst Kopiervorgänge, speichert sie lokal mit Herkunft und Versionen und bietet Aktionen zum Transformieren, Filtern, Zerlegen, Kombinieren, Ersetzen mit Häufigkeits-Chips, Zählen von Tokens und Statistik, dazu Vorlagen und ein Einfüge-Magazin. Alles bleibt auf dem Gerät. Keine Telemetrie.

## Status

Frühe Entwicklung. Das Fundament steht: Schichtenmodell, Kern, Chip- und Textalgorithmen, Speicher mit Migrationen und Suche, IPC-Nachrichten, erste Aktionen. Die Erfassung unter Wayland, die Oberfläche und die Plattformintegration fehlen noch. Der Fahrplan steht in der Spezifikation, Kap. 11 und 12.

## Dokumente

| Dokument | Inhalt |
|---|---|
| [Spezifikation](docs/spezifikation/ruxy-spezifikation.md) | Anforderungen, Datenmodell, Meilensteine, Risiken |
| [Anforderungen](docs/spezifikation/anforderungen.md) | alle 261 Anforderungs-IDs |
| [Architektur](docs/architektur/architektur.md) | Sichten, Abläufe, IPC, Sicherheit, Teststrategie |
| [Entscheidungen (ADR)](docs/architektur/adr/README.md) | 19 Architekturentscheidungen |
| [Entwicklerhandbuch](docs/entwickler/README.md) | Einrichtung, Befehle, Vorgehen |
| [Abhängigkeiten](docs/entwickler/abhaengigkeiten.md) | Versionen und Begründungen |
| [Spikes](spikes/README.md) | offene Messungen vor den Gates |
| [Archiv](docs/archiv/README.md) | Ausgangsdokumente, nicht normativ |

## Schnellstart

```bash
cargo test --workspace
cargo run -p ruxy-cli -- doctor
cargo run -p ruxy-cli -- actions
```

Voraussetzungen und Qualitätstore stehen im [Entwicklerhandbuch](docs/entwickler/README.md).

## Lizenz

Noch offen (Frage 1 an den Auftraggeber in der Spezifikation, Kap. 14.2).
