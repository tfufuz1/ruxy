# Abhängigkeiten

Stand: 09.12.2026. Die Versionen stammen aus `Cargo.lock`. Die Workspace-Abhängigkeiten stehen in `Cargo.toml` unter `[workspace.dependencies]`.

Jede Abhängigkeit braucht eine Begründung, eine geprüfte Lizenz (ADR-010) und einen Eintrag hier. Abhängigkeiten, die nur im Plan stehen und noch nicht im Code, sind gesondert markiert.

## Direkte Abhängigkeiten im Workspace

| Crate | Version | Verwendet in | Zweck |
|---|---|---|---|
| `serde` | 1 (derive) | ruxy-core, ruxy-ipc | Serialisierung |
| `serde_json` | 1 | ruxy-ipc, ruxy-detect, xtask | JSON-RPC, Metadaten, JSON-Prüfung in der Typerkennung |
| `thiserror` | 2 | ruxy-core, ruxy-store | Fehlertypen |
| `ulid` | 3 (serde) | ruxy-core | IDs (ADR-011) |
| `unicode-segmentation` | 1 | ruxy-text | Wortsegmentierung nach UAX #29 (ADR-012) |
| `sha2` | 0.11 | ruxy-store | `content_hash` für Dedup |
| `rusqlite` | 0.43 (bundled, modern_sqlite) | ruxy-store | Speicher (ADR-002) |

Die Versionen von `rusqlite` und `libsqlite3-sys` sind über `rusqlite` gekoppelt. Ein Update betrifft beide.

## Aufgelöste Versionen mit Bedeutung

| Crate | Version | Herkunft |
|---|---|---|
| `libsqlite3-sys` | 0.40.0 | transitiv über `rusqlite`, bündelt SQLite |
| `digest` | 0.11.3 | transitiv über `sha2` |
| `rand` | 0.10.4 | transitiv über `ulid` 3.0.0 (Zufall für ULIDs in `ruxy-core`) |

`rand` kommt über `ulid` nach `ruxy-core` (geprüft mit `cargo tree -i rand`). Die Prüfung `check-forbidden-apis` verhindert, dass `ruxy-text` und `ruxy-actions` Zufalls-APIs verwenden. Der Zufall gehört in `Ctx` (ADR-013).

## Geplant, noch nicht im Lockfile

| Crate | Schicht | Zweck | Status |
|---|---|---|---|
| `wayland-client`, Protokoll-Bindings | ruxy-capture | Erfassung (ADR-005) | Spike S1 |
| `eframe`, `egui` (0.38, Feature `default_fonts`) | ruxy-ui | Oberfläche (ADR-004) | Gate S4 |
| `ashpd` | ruxy-platform | Portale | Spike S5 |
| `ksni` | ruxy-platform | Tray (StatusNotifierItem) | M5 |
| `rayon` | ruxyd | Job-Pool | M1 |
| `tracing` | ruxyd | Logs | M1 |
| `toml_edit` | ruxy-actions | Konfiguration und TOML-Aktionen (FR-ENG-007) | M3 |
| `quick-xml` | ruxy-actions | XML-Aktionen | M3 |
| `ropey` | ruxy-ui | großer Text im Editor (R-UI1) | S4b |
| `notify-rust` oder `zbus` | ruxy-platform | Benachrichtigungen | M5 |
| YAML-Parser | ruxy-pipeline | offen (ADR-015) | Phase 2 |
| `jiff` | ruxy-ui | Zeitzone für die Anzeige (ADR-019) | offen |
| `ocrs` | ruxy-actions | OCR | Phase 4 (K-10) |

Im Plan stehen weitere Kandidaten, etwa `nucleo` für Fuzzy-Suche. `nucleo` steht unter MPL-2.0 und ist in `deny.toml` nicht erlaubt. Die Entscheidung liegt bei R6 und bei Frage 1 an den Auftraggeber (Lizenz des Projekts).

## Ausgeschlossen

| Crate | Grund |
|---|---|
| `serde_yaml` | nicht mehr gepflegt, verliert Kommentare (K-14) |
| `tokio` im Kern | Footprint und Laufzeit in reinen Crates verboten. Spike S0 prüft den Footprint im Daemon (K-04). |
| `wl-clipboard-rs` als Erfassungsbasis | nicht ausreichend für Besitz und Lazy-Auslieferung (ADR-005). Nur Referenz. |

## Lizenzen

Erlaubt sind MIT, Apache-2.0, Unicode-3.0, Unlicense und Zlib (siehe `deny.toml`). Die Lizenzprüfung läuft in der CI mit `cargo deny check`. Lokal geprüft am 09.12.2026 mit cargo-deny 0.22.3: alle Prüfungen ohne Befund.
