# Entwicklerhandbuch

Dieses Handbuch beschreibt, wie man ruxy baut, prüft und erweitert. Der Entwurf steht in `docs/architektur/architektur.md`, die Anforderungen in `docs/spezifikation/ruxy-spezifikation.md`. Entscheidungen stehen in `docs/architektur/adr/`.

## 1. Einrichtung

| Werkzeug | Zweck | Hinweis |
|---|---|---|
| Rust 1.95.0 | Compiler, MSRV | über `rust-toolchain.toml` gepinnt, `rustup` installiert automatisch |
| rustfmt, clippy | Formatierung, Lints | Komponenten im Toolchain-Pin |
| cargo-deny | Lizenzen, Quellen, Sicherheitshinweise | `cargo install cargo-deny --locked` |
| Chromium, Playwright | nur Spikes und UI-Abnahme | vorinstalliert in der Cloud-Umgebung, nicht nötig für den Kern |

Die Einrichtung in einem Schritt:

```bash
git clone git@github.com:tfufuz1/ruxy.git && cd ruxy
cargo test --workspace
cargo xtask check
```

**Bekannte Einschränkung:** Auf Systemen ohne Zugang zu den Rustup-Servern schlägt die Installation von 1.95.0 fehl. Dann lokal `RUSTUP_TOOLCHAIN=stable` setzen. Die MSRV wird in der CI geprüft (ADR-010).

## 2. Befehle

| Befehl | Zweck |
|---|---|
| `cargo build --workspace` | alles bauen |
| `cargo test --workspace` | alle Tests |
| `cargo fmt --all --check` | Formatierung prüfen (`cargo fmt --all` zum Anwenden) |
| `cargo clippy --workspace --all-targets -- -D warnings` | Lints, Fehler bei jeder Warnung |
| `cargo xtask check` | Schichtregeln und verbotene APIs |
| `cargo xtask check-deps` | nur Schichtregeln |
| `cargo xtask check-forbidden-apis` | nur verbotene APIs in reinen Crates |
| `cargo deny check` | Lizenzen, Quellen, Bans |
| `cargo run -p ruxyd -- --check [PFAD]` | Datenbank öffnen, migrieren, `quick_check` |
| `cargo run -p ruxy-cli -- actions` | registrierte Aktionen auflisten |
| `cargo run -p ruxy-cli -- doctor` | Umgebung und Schema prüfen |

`cargo xtask gen-docs` ist Roadmap (M1, Spezifikation Kap. 12) und noch nicht vorhanden.

## 3. Qualitätstore

Ein Merge braucht alle Tore grün. Die CI führt sie aus (`.github/workflows/ci.yml`):

1. `cargo fmt --check`
2. `cargo clippy -D warnings`
3. `cargo test --workspace`
4. `cargo xtask check`
5. `cargo deny check`
6. Build mit MSRV 1.95.0

Die Lints `unwrap_used`, `expect_used`, `dbg_macro`, `todo` und `unimplemented` sind im Workspace verboten. In Tests sind `unwrap` und `expect` über `clippy.toml` erlaubt. Im Produktivcode behandelt man Fehler mit `Result` und `RuxyError`.

## 4. Schichten und Crates

Die Regel steht in Architektur Kap. 13. Die Prüfung läuft automatisch über `cargo xtask check-deps`. Ein Crate darf nur von gleichen oder tieferen Schichten abhängen.

```
E4  ruxyd, ruxy-cli, ruxy-ui
E3  ruxy-ipc
E2  ruxy-store, ruxy-capture, ruxy-platform
E1  ruxy-text, ruxy-actions, ruxy-tokens, ruxy-detect, ruxy-template, ruxy-pipeline
E0  ruxy-core
Hilfs ruxy-testkit (nur Dev-Abhängigkeit), xtask
```

Die reinen Crates `ruxy-text` und `ruxy-actions` dürfen keine Zeit-, Datei-, Netz-, Prozess-, Umgebungs- oder Zufalls-APIs verwenden (`cargo xtask check-forbidden-apis`). Die Zeit kommt über `Clock`, der Zufall über `Ctx`.

`ruxy-ui` darf nur `ruxy-core`, `ruxy-text` und `ruxy-ipc` nutzen. Die Oberfläche greift nie direkt auf den Speicher zu.

Neue Crates müssen in `xtask/src/main.rs` in die Schichttabelle eingetragen werden, sonst meldet `check-deps` einen Fehler.

## 5. Definition of Done für eine Aktion

Aus Spezifikation Kap. 10.2:

1. Eintrag in `builtin_actions()` mit stabiler ID, `since`, Kategorie und Flags.
2. Parameterschema mit Defaults. Die Vorschau hat keine Seiteneffekte und ist auf 100 000 Zeichen begrenzt.
3. Tabellentest mit Randfällen: leer, CRLF, Umlaute, 1 MiB.
4. Mindestens eine Eigenschaft (Idempotenz oder Umkehrbarkeit), wo sie versprochen wird.
5. Golden-File mit realem Beispiel (Terminal, Stacktrace, Chat-Export, Markdown).
6. Codeblöcke werden respektiert (FR-ENG-008), geprüft mit Fence-Länge ≥ 4.
7. Abbruchtest bei über 256 KiB (FR-ARC-011).
8. Dokumentation aktualisiert, i18n-Schlüssel für Deutsch und Englisch vorhanden.

Punkt 5 und 8 sind bis zu M3 nur teilweise erfüllt. Das ist im Umsetzungsstand (Architektur Kap. 14) vermerkt.

## 6. Eine Aktion hinzufügen

1. Datei `crates/ruxy-actions/src/<name>.rs` anlegen. Sie enthält eine Struktur, die `Action` implementiert: `meta`, `params` und `run`. `preview` übernimmt der Standard.
2. Parameter über `ParamSchema` und `ParamField` deklarieren. Pflichtfelder sind als `required` markiert.
3. `run` nur mit `Input`, `Params` und `Ctx` arbeiten lassen. Abbrüche mit `ctx.cancel.check()?` prüfen, Ausgabe mit `ctx.limits.max_output_items` begrenzen.
4. Die Struktur in `builtin_actions()` in `registry.rs` eintragen.
5. Tests schreiben: Tabellentest, Abbruchtest, Eindeutigkeit der ID (läuft automatisch).
6. Eintrag im Aktionskatalog der Spezifikation (Kap. 3.3) ergänzen.
7. `cargo xtask check` und `cargo test -p ruxy-actions` ausführen.

Die ID folgt dem Schema `präfix.name` in Kleinbuchstaben (ADR-018). Eine ID ist nach dem Veröffentlichen stabil. Ändert sich das Verhalten, entsteht eine neue ID.

## 7. Datenbank ändern

Die Datenbank wird nur über Migrationen geändert (ADR-002).

1. Neue Datei `crates/ruxy-store/migrations/NNNN_<name>.sql` anlegen. Die Nummer zählt hoch.
2. Eintrag in `MIGRATIONS` in `migrate.rs` ergänzen und `LATEST_SCHEMA_VERSION` anheben.
3. Test schreiben: Migration auf einer Datenbank der Vorversion, danach `quick_check`.
4. Bestehende Migrationen werden nie verändert. Eine Korrektur ist eine neue Migration.
5. Die Änderung am Datenmodell steht in Spezifikation Kap. 4 und, wenn sie eine Entscheidung ist, in einem ADR.

## 8. Fehler

Fehler tragen einen stabilen Code aus Spezifikation Kap. 5.3: `E_INVALID_INPUT`, `E_PARAM`, `E_TIMEOUT`, `E_LIMIT`, `E_CANCELLED`, `E_NOT_FOUND`, `E_CONFLICT`, `E_PERMISSION`, `E_UNSUPPORTED`, `E_INTERNAL`, `E_NETWORK`. Neue Codes ändern die Schnittstelle und brauchen einen ADR.

In `ruxy-core` steht `RuxyError` mit `code()`, `message` und optional `field`. Die Umwandlung in das IPC-Fehlerobjekt liegt in `ruxy-ipc`.

## 9. Commits und Branches

- Conventional Commits: `feat(ruxy-actions): …`, `fix(ruxy-store): …`, `docs(adr): …`, `chore(ci): …`.
- Branchnamen: `feat/<thema>`, `fix/<thema>`, `docs/<thema>`.
- Eine Änderung an der Architektur, am Datenmodell oder an einer Schnittstelle braucht einen ADR im selben Pull Request.
- Die Spezifikation ist normativ. Abweichungen gehen über einen ADR, nicht über stille Änderungen.

## 10. Checkliste für Pull Requests

- [ ] Qualitätstore grün (Kap. 3)
- [ ] Schichtregeln eingehalten, neue Crates in der Schichttabelle eingetragen
- [ ] Tests für neues Verhalten, Migrationen getestet
- [ ] ADR angelegt oder aktualisiert, wenn die Architektur betroffen ist
- [ ] Spezifikation aktualisiert, wenn sich Anforderungen ändern (Anforderungs-IDs bleiben stabil)
- [ ] Keine Zugangsdaten, keine echten Zwischenablage-Inhalte in Tests oder Beispielen. Testdaten stammen aus dem Testkorpus.
- [ ] Umfang klein genug für ein Review

## 11. Fehlersuche

| Symptom | Ursache und Abhilfe |
|---|---|
| Toolchain-Installation schlägt fehl | Netzwerk oder Proxy. `RUSTUP_TOOLCHAIN=stable` lokal setzen, MSRV in der CI prüfen lassen. |
| `check-deps` meldet fehlende Abhängigkeit | Crate fehlt in der Schichttabelle in `xtask/src/main.rs`. |
| `check-forbidden-apis` meldet einen Treffer | Die Stelle in eine Schicht darüber verschieben oder die Uhr, Dateien oder den Zufall über einen Parameter einspeisen. |
| `ruxyd --check` meldet `user_version` höher als bekannt | Die Datenbank stammt aus einer neueren Version. Mit der neueren Version öffnen, nicht überschreiben. |

Weitere Dokumente: `docs/entwickler/abhaengigkeiten.md` (Versionen und Begründungen), `docs/architektur/` und `spikes/README.md` (offene Messungen).
