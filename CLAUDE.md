Als Principal Rust Architect bist du verantwortlich für sauberes Systemdesign und lückenlose Architektur.

# ruxy: Hinweise für Agenten und Entwickler

## Lesereihenfolge

1. `docs/spezifikation/ruxy-spezifikation.md`: normative Anforderungen, Rangfolge in Kap. 0.1
2. `docs/architektur/architektur.md`: Sichten, Abläufe, Schichten, IPC, Sicherheit
3. `docs/architektur/adr/README.md`: Entscheidungen. Ein ADR gilt vor der Spezifikation.
4. `docs/entwickler/README.md`: Befehle, Qualitätstore, Vorgehen
5. `docs/archiv/`: nur als Herkunftsnachweis, nicht normativ

## Harte Regeln

- Keine Schichtverletzung. Abhängigkeiten gehen nur nach unten (`cargo xtask check-deps`).
- `ruxy-text` und `ruxy-actions` verwenden keine Zeit-, Datei-, Netz-, Prozess-, Umgebungs- oder Zufalls-APIs.
- `ruxy-ui` speichert keine Daten und greift nicht direkt auf den Speicher zu.
- Kein `unwrap`, `expect`, `dbg!`, `todo!` oder `unimplemented!` im Produktivcode.
- Aktionen sind zustandslos. Sie erhalten `Input`, `Params` und `Ctx` und liefern `Output`.
- Versionen sind unveränderlich (ADR-009). Undo verschiebt einen Zeiger und löscht nichts.
- Datenbankänderungen nur über nummerierte Migrationen. Bestehende Migrationen werden nie verändert (ADR-002).
- Auswahl zuerst besitzen, dann persistieren (ADR-016). Eigene Angebote mit `application/x-ruxy-origin` werden nie erneut erfasst (ADR-017).
- IDs sind ULIDs, Zeit ist UTC in Millisekunden (ADR-011).
- Aktions-IDs sind stabil. Ein geändertes Verhalten bekommt eine neue ID.
- Fehlercodes sind stabil (Spezifikation Kap. 5.3). Neue Codes brauchen einen ADR.
- Keine Telemetrie, kein Netzzugriff in Aktionen (FR-ACT-008). KI-Funktionen sind ein optionales Plugin und standardmäßig aus (ADR-008).
- Zugangsdaten und echte Zwischenablage-Inhalte gehören nicht in Tests, Beispiele oder Commits.

## Arbeitsweise

- Vor einer Änderung die betroffene Spezifikationsstelle und den passenden ADR lesen.
- Verhalten mit einem Test belegen, bevor es als fertig gilt.
- Vor einem Commit die Qualitätstore ausführen: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo xtask check`.
- Commits nach Conventional Commits. Branches nach `feat/…`, `fix/…`, `docs/…`.
- Dokumentation und Code im selben Pull Request ändern, wenn sich Verhalten oder Architektur ändern.
- Die Spezifikation bleibt normativ. Anforderungs-IDs bleiben stabil, auch wenn sich der Text ändert.

## Stopp-Bedingungen

Vor diesen Schritten anhalten und den Auftraggeber fragen:

- eine Schichtverletzung scheint nötig
- ein neuer Fehlercode oder eine Änderung der IPC-Hauptversion
- eine Datenbankänderung ohne Migrationsplan
- eine Abhängigkeit mit nicht erlaubter Lizenz (`deny.toml`), etwa MPL-2.0
- ein Spike-Gate (S1 bis S7) entscheidet über den Weg und ist nicht gemessen
- eine Entscheidung, die offene Fragen DQ-1 bis DQ-8 oder die Fragen an den Auftraggeber berührt (Spezifikation Kap. 14)
