# ruxy: Architektur- und Umsetzungsplan

**Version:** 1.0 (Entscheidungsvorlage)
**Stand:** 09.12.2026
**Rolle:** Principal Rust Architect
**Repo-Stand (geklont):** Commit `3da4ba3`, 9 Markdown-Dateien, **kein Rust-Code, kein Cargo-Workspace**
**Zielsystem:** MX Linux 25.3 (Debian 13), KDE Plasma 6.3.6, Wayland, Ryzen 5 3500U, 12 GiB RAM

**Begleitdokument:** `ruxy-systemdesign.md` (Kontext-/Container-Sicht, Komponenten, Zustandsautomaten, Sequenzen, IPC, UI-Architektur, Sicherheit, Resilienz, Teststrategie). Dieses Dokument enthält die Entscheidungen und den Plan, das Begleitdokument die Ausgestaltung.

**Kennzeichnung (wie in `wayland-spike-mx25-plasma-6.3.md`)**
- **[belegt]** durch Repo-Dokumente oder Registry-Abfrage gestützt
- **[verifiziert 09.12.2026]** heute gegen crates.io geprüft (Anhang A)
- **[Schluss]** meine Folgerung, nicht direkt belegt
- **[offen]** muss im Spike gemessen werden

---

## 1. Management Summary

1. **Die Spezifikation ist weit genug, die Lücke ist Konsolidierung.** Es gibt 258 nummerierte Anforderungen (`FR-*`/`NFR-*`), ca. 130 Aktions-IDs, ein SQLite-Schema und eine Wayland-Recherche. Es fehlen: ein einheitlicher Name, eine Entscheidung zum GUI-Toolkit, Auflösung von 12 Widersprüchen zwischen den Dokumenten (Kap. 2) und ein schneidbarer MVP.
2. **Entscheidung: egui 0.38 (eframe, `glow`-Renderer) im Zwei-Prozess-Modell, mit hartem Messgate.** Das UI spricht ausschließlich über IPC mit dem Daemon (`FR-ARC-002`). Dadurch ist das Toolkit austauschbar, falls das Gate in Spike S4 scheitert (Slint als Fallback).
3. **Wartbarkeit entsteht durch drei Mechanismen:** (a) strikte Crate-Schichten mit automatisch geprüfter Abhängigkeitsrichtung (`xtask check-deps`), (b) Ports nur an den Rändern zur nichtdeterministischen Welt (Wayland, Portale, Uhr, Zufall), SQLite dagegen direkt und mit `:memory:` getestet, (c) jede Aktion ist eine reine Funktion mit Vorschau, Golden-File-Test und generierter Dokumentation.
4. **Ein MVP in sechs Scheiben (M1 bis M6, ca. 9 Wochen [Schätzung]).** Das Chip-System (Ersetzen mit Wort-Chips) gehört in den Kern, weil jede spätere Aktion davon profitiert (`clipforge-originelle-funktionen.md`, Kap. 9).
5. **Zwei neue Architekturideen mit hohem Hebel [Schluss, im Spike zu prüfen]:**
   - **Besitz zuerst, Speichern danach:** Auswahl sofort aus dem Speicher neu setzen, Datenbank asynchron schreiben. Das verkürzt das Verlustfenster, wenn die Quell-App schließt.
   - **Einfüge-Magazin über `send`-Ereignisse:** Der Daemon bedient die Auswahl selbst und sieht jede Lese-Anfrage (`send(mime, fd)`). Damit kann ein echter `Ctrl+V` das nächste Element laden, ohne Tastensimulation.
6. **Gates statt Hoffnung:** Nach Phase 0 gibt es eine Go/No-Go-Tabelle (Kap. 8.1). Fällt S1 durch, wird das Projekt neu bewertet. Fällt S5 durch, bleibt Paste-Stufe 0.

---

## 2. Befund und Konsolidierung

### 2.1 Dokumentenlandschaft und Autorität

| Rang | Datei | Rolle | Status |
|---|---|---|---|
| 1 | **dieses Dokument** | Entscheidungen, Struktur, Plan | normativ bei Konflikt |
| 2 | `clipforge-gesamtspezifikation.md` (79 KB) | Anforderungen, Schema, Trait, IPC, NFR | normativ für Inhalt |
| 3 | `clipforge-originelle-funktionen.md` | Chip-System, Spar-Funktionen (`FR-SMT-*`) | normativ, noch nicht in Kap. 6 integriert |
| 4 | `wayland-spike-mx25-plasma-6.3.md` | Plattformrecherche, Spike S0 bis S7 | normativ für Spike |
| 5 | `clipboard-manager-feature-katalog.md`, `clipwerk-konzept.md` | Ideensammlung, Vision | nicht normativ |
| 6 | `Rust-Zwischenablagemanager für KI-Workflows.md` (577 KB) | Recherchedump | Referenz |
| 6 | `Mikrofeingranulare Schnittstellenspezifikation für Egui.md` (744 KB) | egui-0.38-API-Referenz | normativ **nur** für egui-API-Nutzung |
| 7 | `CLAUDE.md` (eine Zeile), `README.md` (leer) | Agenten-Anweisung | wird in WP0.1 ersetzt |

### 2.2 Widersprüche und Entscheidungen

| Nr. | Widerspruch | Entscheidung |
|---|---|---|
| K-01 | Drei Namen: ruxy (Repo), ClipForge (Spec), ClipWerk (Konzept) | **ruxy.** Binaries `ruxyd`, `ruxy`, `ruxy-ui`. Pfade `~/.local/share/ruxy/`, `~/.config/ruxy/`, Socket `$XDG_RUNTIME_DIR/ruxy/ruxy.sock`, D-Bus `org.ruxy.Daemon`. Die Spec nennt Umbenennung ausdrücklich unkritisch |
| K-02 | Konzept setzt egui voraus, Spec lässt ADR-004 offen (Qt/Slint) | **egui, mit Gate** (ADR-004, Kap. 3) |
| K-03 | Konzept: ein Prozess mit egui. Spec: Daemon + UI | **Zwei Prozesse** (ADR-001 bleibt) |
| K-04 | Konzept: kein tokio. Spec: `tokio` oder Poll-Loop | **Kein tokio im Kern.** Threads + `crossbeam-channel`. D-Bus/Portale laufen in einem eigenen Thread mit `async-io`-Executor **[offen: `cargo tree -d` in S0 prüfen, ob `ksni`/`ashpd` doch tokio ziehen]** |
| K-05 | Versionen als Deltas (Konzept) vs. volle Repräsentation je Version (Spec-Schema) | **Volle Blobs, zstd, inhaltsadressiert.** Keine Deltas im MVP. Delta/Diff nur zur Anzeige (`similar`) |
| K-06 | Bilder als Dateien in `blobs/` (Konzept) vs. `representation.data BLOB` (Spec) | **Hybrid:** inline bis 256 KiB, darüber Datei `blobs/ab/<sha256>`. Spalte `blob_hash` im Schema (Kap. 5) |
| K-07 | `item_fts ... content=''` ist als kontextloser FTS5-Index nicht ohne Weiteres löschbar | `contentless_delete=1` (SQLite ≥ 3.43) und Pflege in derselben Transaktion (Kap. 5) |
| K-08 | `FR-SMT-*` sollen als Kap. 6.12 in die Spec, sind es aber nicht | In diesem Plan integriert: Chip-System in M3/M4 |
| K-09 | Zeitrahmen Konzept (MVP 6 bis 8 Wochen) vs. Spec-Ph-1-Umfang (ca. 100 Anforderungen) | **MVP neu geschnitten** (Kap. 7.2). Rest wandert in Phase 2 |
| K-10 | OCR: Konzept Phase 3, Spec Phase 4 | **Phase 4.** `ocrs` hat 0,8 Mio. Downloads, geringe Reife **[verifiziert]** |
| K-11 | Shortcut `Meta+V` kollidiert mit Klipper | Doctor-Check `ruxy doctor --shortcuts`, Standard bleibt `Meta+V` |
| K-12 | Spec stellt Persistieren vor Selbst-Besitz (13.2, Schritt 5 vor 6) | **Besitz zuerst** (ADR-016) |
| K-13 | MSRV 1.95 (egui 0.38 **[verifiziert]**) vs. Debian-13-Toolchain (älter) **[Schluss]** | `rustup` + `rust-toolchain.toml`. `.deb` wird im CI-Container gebaut, nicht auf dem Zielsystem |
| K-14 | `serde_yaml` ist nicht mehr gepflegt, Kommentar-Erhalt (`FR-ENG-007`) ist mit serde-Crates nicht möglich | **YAML-Aktionen arbeiten textbasiert** (Zeilen, Einrückung) und nutzen einen Parser nur zur Validierung. Crate-Wahl in ADR-015 |

---

## 3. Architekturentscheidungen (ADR-Register, aktualisiert)

| ADR | Entscheidung | Status |
|---|---|---|
| 001 | Zwei Prozesse: `ruxyd` (ohne GUI-Toolkit), `ruxy-ui` bei Bedarf | beschlossen |
| 002 | SQLite ist Quelle der Wahrheit. Markdown-Ordner-Sync nur Export/Import (Ph 2) | beschlossen |
| 003 | IPC: JSON-RPC 2.0, NDJSON, Unix-Socket, `SO_PEERCRED` | beschlossen |
| **004** | **GUI: egui/eframe 0.38, Feature `glow`, `default-features = false`.** Gate: Kap. 8.1 (S4) | **entschieden, mit Gate** |
| 005 | Capture: Doppel-Backend `ext`/`wlr`, Laufzeitwahl | beschlossen |
| 006 | Paste-Stufen 0/1/2 | beschlossen |
| 007 | Shortcuts: KDE-Befehlsshortcuts → `ruxy <befehl>` | beschlossen |
| 008 | KI-Funktionen nur als optionales Plugin (`ai.*`), Default aus | beschlossen |
| 009 | Versionen unveränderlich | beschlossen |
| 010 | Edition 2024, **MSRV 1.95**, `cargo deny`, Lizenzprüfung | beschlossen |
| 011 / 012 | UTC-Zeitstempel (Unix ms) / UTF-8 intern | beschlossen |
| **013** | **Ports & Adapters nur an Rändern.** Traits für Wayland-Backend, Paste, Fokus, Notifier, Uhr, Zufall. Store und Engine ohne Trait-Abstraktion | neu |
| **014** | **Keine DB-Verschlüsselung im MVP** (Dateirechte 0600, Annahme: Festplattenverschlüsselung). Tresor in Ph 3 mit `age` oder SQLCipher | neu, Vorschlag |
| **015** | **YAML-Crate offen.** Kriterien: Advisory-Status, Wartung, Lizenz. Kandidaten `serde_yml 0.0.13`, `serde_norway 0.9.42` **[verifiziert]**, `saphyr` **[nicht geprüft]** | neu, offen |
| **016** | **Besitz zuerst:** nach vollständigem Lesen der Repräsentationen sofort `set_selection` aus dem Speicher, danach DB-Schreiben. Ausnahme: Passwort-Hinweis (Quelle behält Besitz) | neu **[Schluss, S1]** |
| **017** | **Eigene Herkunftsmarke:** der Daemon hängt dem eigenen Angebot den MIME-Typ `application/x-ruxy-origin` an. Echo-Schutz funktioniert so auch nach Daemon-Neustart | neu |
| **018** | **Registry explizit:** `builtin_actions()` listet alle Aktionen als Code. Kein `inventory`, keine Linker-Magie | neu |
| **019** | **Pfad- und Zeitlogik:** Anzeige lokal, Speicherung UTC. Formatierung (Vorlagen, Zähler) mit `jiff` **[verifiziert]** | neu |

**Warum egui trotz bekannter Risiken (Konzept Kap. 15):**
- Reines Rust, keine C++-Brücke, Build auf Debian 13 bleibt `cargo build`.
- Das Repo enthält bereits eine 744-KB-egui-0.38-Referenz, damit sind Agenten-gestützte Implementierungen gegen die richtige API möglich.
- Zwei-Prozess-Modell macht den Leerlauf-RAM unabhängig vom Toolkit.
- Die drei realen Risiken sind messbar und haben Fallbacks (Kap. 9: R-UI1 bis R-UI3).

**Wichtige Konfigurationsdetails aus der egui-Referenz [belegt]:**
- `eframe` aktiviert standardmäßig `wgpu`. Sind `glow` und `wgpu` zugleich aktiv, **dominiert wgpu**. Deshalb `default-features = false` und gezielt `["glow", "wayland", "default_fonts"]`. Auf der Vega-8-iGPU ist ein schlanker GL-Pfad für ein Popup die plausiblere Wahl **[Schluss, S4 misst]**.
- `run_native(app_name, ...)` dient zugleich als Wayland-`app_id`. Wert: `org.ruxy.Ui`, passend zur installierten `.desktop`-Datei.

---

## 4. Zielarchitektur

### 4.1 Prozesse und Threads

```
┌─────────────────────────────── ruxyd (Daemon) ───────────────────────────────┐
│                                                                              │
│  [T-wayland]  ext/wlr data-control ──CaptureEvent──▶ [T-ingest]              │
│       ▲                                                │                     │
│       │CaptureCmd (Own, Shutdown)                      ▼                     │
│       │                                 read → classify → gate → dedup       │
│       │                                 → own selection → persist → emit     │
│  [T-store]  einziger Schreib-Thread (SQLite WAL) + Lese-Pool                 │
│  [T-ipc]    Acceptor + begrenzter Worker-Pool (JSON-RPC, Events)             │
│  [T-bus]    async-io: Tray (SNI), Notifications, KWin-FocusChanged, Portale  │
│  [T-jobs]   rayon-Pool, max. N-2 Threads, Cancel-Token je Job                │
└───────▲─────────────────────▲──────────────────────▲─────────────────────────┘
        │ IPC                 │ IPC                  │ D-Bus
   ruxy-ui (egui)        ruxy (CLI)           KWin-Skript ruxy-focus
```

### 4.2 Cargo-Workspace und Schichten

**Abhängigkeitsregel:** Eine Crate darf nur von Crates **niedrigerer oder gleicher Ebene** abhängen. Prüfung durch `cargo xtask check-deps` (liest `cargo metadata`, bricht den CI-Lauf ab).

| Ebene | Crate | Zweck | Wichtigste externe Abhängigkeiten |
|---|---|---|---|
| **E0** | `ruxy-core` | IDs (ULID-Newtypes), `Kind`, `Doc`, Fehlercodes, `Clock`, `Limits` | `serde`, `thiserror`, `ulid` |
| **E1** | `ruxy-text` | Segmentierung, Wortzählung, Chip-Algorithmen, Zeilenmuster. **Rein, ohne IO** | `unicode-segmentation`, `regex`, `whatlang` |
| E1 | `ruxy-tokens` | `TokenCounter`-Trait, Profile, Schätzer | `tiktoken-rs` (optional, lazy) |
| E1 | `ruxy-detect` | Inhaltstyp, Sprache, Secret-Scanner | `regex`, `whatlang` |
| E1 | `ruxy-actions` | Aktionen, Registry, Parameterschema, Vorschau | `ruxy-text`, `comrak`, `similar`, `toml_edit`, `quick-xml`, `serde_json`, `fancy-regex` |
| E1 | `ruxy-template` | Vorlagen-Parser/Renderer | eigene Implementierung |
| E1 | `ruxy-pipeline` | YAML-Pipelines, Validierung beim Laden, Trockenlauf | `ruxy-actions` |
| **E2** | `ruxy-store` | SQLite, Migrationen, FTS5, Blobs, Papierkorb | `rusqlite` (bundled, FTS5), `zstd`, `sha2` |
| E2 | `ruxy-capture` | `ClipboardBackend`-Trait, `ExtBackend`, `WlrBackend`, `MockBackend` | `wayland-client`, `wayland-protocols`, `wayland-protocols-wlr` |
| E2 | `ruxy-platform` | Tray, Notifications, Portale, KWin-Brücke, `PasteBackend` | `zbus`, `ksni`, `ashpd`, `reis`, `notify-rust` |
| **E3** | `ruxy-ipc` | Protokolltypen (Methoden, Events), Client | `serde_json` |
| E3 | `ruxy-mcp` (Ph 3) | MCP-Server über IPC | `serde_json` |
| **E4** | `ruxyd`, `ruxy-cli` (Binary `ruxy`), `ruxy-ui` | Binaries | `ruxy-ui` darf nur `ruxy-core`, `ruxy-text`, `ruxy-ipc` nutzen |
| Hilfs | `ruxy-testkit`, `xtask`, `spikes/*` | Fixtures, Wayland-Mock, Build-Automatisierung | `insta`, `proptest` |

**Warum `ruxy-capture` auf `wayland-client` statt `wl-clipboard-rs`:** Der Daemon muss die Auswahl mit allen MIME-Typen besitzen, lazy bedienen und jede `send`-Anfrage sehen (ADR-016, Magazin). Das ist mit einer Komfort-Crate nicht sauber steuerbar **[Schluss]**. `wl-clipboard-rs 0.9.5` bleibt im Spike als Referenz und für `ruxy doctor`.

### 4.3 Verträge (Skizzen, normativ in Struktur)

**Aktionen (Erweiterung der Spec-Trait um Chips, ADR-018):**

```rust
pub trait Action: Send + Sync + 'static {
    fn meta(&self) -> &'static ActionMeta;        // id, since, category, lossy, deterministic, accepts
    fn params(&self) -> &'static ParamSchema;     // Defaults, Typen, optional ChipSource je Feld
    fn preview(&self, inp: &Input, p: &Params, cx: &Ctx) -> Result<Preview, ActionError>;
    fn run(&self, inp: Input, p: &Params, cx: &Ctx) -> Result<Output, ActionError>;
    /// Chips für ein Parameterfeld (Ersetzen, Filtern, Zerlegen). Standard: keine.
    fn chips(&self, _inp: &Input, _field: &str, _cx: &Ctx) -> Option<Vec<Chip>> { None }
}

pub struct Ctx<'a> {
    pub cancel: &'a CancelToken,   // run() ruft cx.check_cancel()? in Schleifen
    pub clock: &'a dyn Clock,      // einziger Zugriff auf Zeit (FR-ENG-004)
    pub rng: &'a mut dyn RngCore,  // Seed aus Ctx, deterministisch testbar
    pub tokens: &'a dyn TokenCounter,
    pub limits: &'a Limits,
}

pub fn builtin_actions() -> Registry { /* explizite Liste, Test prüft eindeutige IDs */ }
```

**Capture-Port (ADR-013):**

```rust
pub enum CaptureEvent {
    Selection(Offer),              // MIME-Liste + Lese-Handle
    SourceSend { mime: String },   // jemand hat unsere Auswahl gelesen (Magazin-Signal)
    Cancelled,                     // Besitz verloren
    Disconnected,                  // Compositor weg, Backoff in T-wayland
}
pub enum CaptureCmd { Own(OwnedSelection), Disown, Shutdown }

pub trait ClipboardBackend: Send {
    fn protocol(&self) -> Protocol;                    // Ext | Wlr
    fn run(self: Box<Self>, tx: Sender<CaptureEvent>, rx: Receiver<CaptureCmd>) -> Result<(), CaptureError>;
}
```

`MockBackend` in `ruxy-testkit` speist deterministische Ereignisfolgen ein (Race-Conditions aus Spec 13.2, Ping-Pong, Passwort-Hinweis). Das ist die Testbasis für Phase 1, bevor der Spike-Code produktionsreif ist.

**Ingest-Pipeline (feste Stufen, je Stufe testbar):**

`read_reps` → `classify` (FR-CAP-009) → `password_gate` (FR-CAP-004) → `secret_scan` → `normalize` → `dedup` (FR-DAT-004) → `own_selection` (ADR-016) → `persist` → `rules` (Ph 2) → `emit(item.added)`

**Fehlermodell:** Bibliotheken `thiserror` mit stabilem `ErrorCode` (`E_PARAM`, `E_TIMEOUT` usw. aus Spec 7.2). `anyhow` nur in Binaries. Keine `unwrap`/`expect` außerhalb von Tests (Clippy-Lint).

**Testprinzip:** Ports nur dort, wo die Welt nichtdeterministisch ist. SQLite wird nicht hinter ein Repository-Trait versteckt, sondern mit `Connection::open_in_memory()` getestet. So bleibt der Code kleiner und die Tests prüfen echte SQL-Semantik.

---

## 5. Datenmodell: Korrekturen am Spec-Schema

Das Schema aus `clipforge-gesamtspezifikation.md` Kap. 5.2 bleibt Grundlage. Änderungen:

| Nr. | Änderung | Grund |
|---|---|---|
| D-1 | `representation` erhält `blob_hash BLOB` und `size INTEGER`. `data` darf `NULL` sein, wenn `blob_hash` gesetzt ist. Schwelle 256 KiB | K-06, DB bleibt klein |
| D-2 | Eigene Tabelle `blob(hash PRIMARY KEY, codec, size, refcount)`; Repräsentationen verweisen per Hash | gleiche Inhalte in mehreren Versionen kosten nichts |
| D-3 | `item_fts` als `fts5(..., content='', contentless_delete=1, tokenize='unicode61 remove_diacritics 2')`; Pflege (insert/delete) in derselben Transaktion wie `version`-Wechsel | K-07 |
| D-4 | `FR-DAT-011` (jedes Element mind. ein Ordner) wird in der Anwendung erzwungen, nicht per SQL | SQL kann es nicht ausdrücken |
| D-5 | `version.created_by` wird zu zwei Spalten `origin` (`capture/user/action/pipeline/import`) und `origin_ref` (z. B. `split.headings`) | Abfragen ohne String-Parsing |
| D-6 | `item.kind` und `item.lang` bekommen `CHECK`-Constraints aus der `Kind`-Enum (generiert) | Drift zwischen Code und DB verhindern |
| D-7 | Zusätzlich `use_event(item_id, at, app)` für „zuletzt verwendet“, Nutzungshäufigkeit und App-bezogenes Pinnen | Sortierung nach Verwendung, Pin pro App |
| D-8 | `pin` wird zu `pin(item_id, mode, until, app)` mit `mode ∈ {permanent, timed, app}` | zeitgesteuertes und anwendungsbezogenes Pinnen aus der Anforderung |
| D-9 | Versions-Squash (FR-DAT-006) ist eine **explizite** Operation mit Audit-Eintrag, keine stille Löschung | ADR-009 (Unveränderlichkeit) bleibt gewahrt |
| D-10 | Migrationen als nummerierte `.sql`-Dateien im Repo, vor jeder Migration Backup (FR-DAT-008). Test: jede Migration läuft auf der Datenbank des Vorgängerstands | Wartbarkeit |

**PRAGMA-Satz:** `journal_mode=WAL`, `synchronous=NORMAL`, `foreign_keys=ON`, `busy_timeout=5000`, `secure_delete=ON` nur für Tresor-Zeilen (nicht global).

---

## 6. Wartbarkeit: verbindliche Regeln

### 6.1 Repository-Zielstruktur

```
ruxy/
├─ CLAUDE.md                 Agentenregeln (Kap. 10), AGENTS.md als Verweis
├─ Cargo.toml                Workspace, resolver = "3", edition 2024, [workspace.lints]
├─ rust-toolchain.toml       channel = "1.95"
├─ deny.toml  clippy.toml  rustfmt.toml
├─ crates/                   ruxy-core, -text, -tokens, -detect, -actions, -template,
│                            -pipeline, -store, -capture, -platform, -ipc, -testkit,
│                            ruxyd, ruxy-cli, ruxy-ui
├─ xtask/                    check-deps, gen-docs, bench, package-deb, doctor-fixtures
├─ spikes/                   S0 bis S7, nicht Teil des Release-Builds
├─ packaging/                .desktop, autostart, deb, kwin-script/ruxy-focus
├─ assets/i18n/              de, en (Fluent)
├─ docs/
│  ├─ adr/                   0001-… (ein Markdown je ADR, Vorlage MADR-kurz)
│  ├─ spec/                  bestehende Spec-Dokumente (git mv, Dateinamen ohne Leerzeichen)
│  ├─ research/              die beiden Großdokumente
│  ├─ api.md  actions.md     generiert (xtask gen-docs), nicht von Hand pflegen
│  ├─ platform-tests.md      manuelle Plasma-Checkliste
│  └─ security.md
└─ .github/workflows/ci.yml
```

### 6.2 Qualitätstore (Merge-Voraussetzung)

| Tor | Werkzeug | Quelle |
|---|---|---|
| Format, Lints | `cargo fmt --check`, `cargo clippy -- -D warnings` mit `[workspace.lints]` (u. a. `unwrap_used`, `expect_used`, `dbg_macro`, `todo` = deny) | Spec Kap. 17 |
| Tests | `cargo test --workspace`, `proptest`, `insta` | Spec Kap. 17 |
| Lizenzen/Advisories | `cargo deny check` (MPL-2.0 für `nucleo` und BSD-3 für `zstd` explizit erlaubt oder ersetzt) | ADR-010 |
| **Schichtenprüfung** | `cargo xtask check-deps` | neu |
| **Doku-Drift** | `cargo xtask gen-docs --check` (Aktionsliste, API-Methoden, Konfig-Schlüssel) | neu |
| Abdeckung | ≥ 80 % in `ruxy-actions`, `-store`, `-template`, `-pipeline` | Spec Kap. 17 |
| Benchmarks | `criterion`, nightly, nicht blockierend, Schwellenwerte aus NFR-PERF | Spec Kap. 15 |

### 6.3 Definition of Done je Aktion

1. Eintrag in `builtin_actions()` mit stabiler `id`, `since`, Kategorie, Flags (`lossy`, `deterministic`).
2. Parameterschema mit Defaults; Vorschau ohne Seiteneffekte und auf 100 000 Zeichen begrenzt (FR-ENG-003).
3. Tabellentest (Eingabe, Parameter, Erwartung), Randfälle: leer, CRLF, UTF-8-Sonderfälle, 1 MiB.
4. Mindestens eine Property: Idempotenz oder Umkehrbarkeit, wo versprochen (`merge ∘ split = id`).
5. Golden-File mit realem Beispiel (Terminal, Stacktrace, Chat-Export, Markdown).
6. Codeblöcke werden respektiert (FR-ENG-008), Test mit Fence-Länge ≥ 4.
7. Cancel-Test bei > 256 KiB (FR-ARC-011).
8. `docs/actions.md` regeneriert, i18n-Schlüssel de/en vorhanden.

### 6.4 Änderungsprozess

- **ADR vor Abweichung:** Wer eine `SOLL`-Anforderung ändert oder eine neue Abhängigkeit aufnimmt, schreibt zuerst ein ADR (max. eine Seite).
- **Anforderungs-IDs bleiben stabil.** Neue Anforderungen bekommen neue IDs, gestrichene werden als `entfällt` markiert.
- **Commits** nach Conventional Commits, Bereich = Crate-Name. **SemVer** für Binaries, getrennte `user_version` für das DB-Schema (FR-REL-004).
- **API-Stabilität:** IPC-Version im Handshake; Breaking Change nur mit Hauptversion (FR-API-002).

---

## 7. Umsetzungsplan

Zeitangaben sind **Schätzungen** für einen Entwickler mit Agentenunterstützung, bei Teilzeit entsprechend länger.

### 7.1 Phase 0: Fundament und Spike (ca. 2 bis 2,5 Wochen)

| WP | Inhalt | Ergebnis |
|---|---|---|
| **WP0.1** | Repo-Skelett: Workspace, Toolchain, Lints, `deny.toml`, CI, `xtask check-deps`, Doku-Umzug nach `docs/spec` und `docs/research`, neue `CLAUDE.md`, ADR-Verzeichnis mit ADR 001 bis 019 | CI grün auf leerem Workspace |
| S0 | Bestandsaufnahme auf dem Zielrechner (Befehle aus Spike-Doc Kap. 10); zusätzlich `cargo tree -d` für `ksni`, `ashpd`, `zbus` (tokio-Footprint, K-04) | Bericht `docs/spike/S0.md` |
| S1 | Capture-Daemon mit `wayland-client` (ext + wlr), alle MIME-Typen, Besitzübernahme, Echo-Schutz, Test mit Firefox, Kate, Konsole, KWalletManager | Messwerte, Abnahme laut Spike-Doc |
| S2 | Klipper deaktivieren, mehrstündiger Alltagstest | keine Verluste |
| S3 | Socket, `ruxy toggle` als KDE-Befehlsshortcut | Popup ≤ 200 ms nach Tastendruck |
| **S4a** | egui-Popup: Suchfeld, 1 000 Einträge, Vorschau; `glow` gegen `wgpu` messen (RAM, Startzeit, Fokus) | Tabelle mit Zahlen |
| **S4b** | **Editor-Test:** 1 MiB Markdown in egui `TextEdit` gegen eigenes Widget auf `ropey` mit virtualisiertem Layout | Entscheidung Editor-Strategie |
| **S4c** | **Fenster-Lebenszyklus:** On-Demand-Start gegen „warm und verborgen“. Hinweis: Ob `ViewportCommand::Visible` unter Wayland wirkt, ist fraglich (winit: Wayland laut Dokumentation eingeschränkt) **[Schluss, prüfen]** | ADR „UI-Start“ |
| S5 | Portal + libei (`ashpd`, `reis`), Restore-Token; **S5b:** Magazin über `send`-Ereignisse (Kap. 4.3, `SourceSend`) | Entscheidung Paste-Stufe, Machbarkeit Magazin |
| S6 | KWin-Skript meldet Fokus per D-Bus, Latenz < 50 ms | `source_app` verfügbar |
| S7 | 5 Kernaktionen + Tokenzähler auf 1 MiB | ≤ 50 ms (NFR-PERF-005) |

### 7.2 Phase 1: MVP in sechs Scheiben (ca. 9 Wochen)

Jede Scheibe ist **einzeln benutzbar** und endet mit einer Abnahme. Abhängigkeiten: M1 → (M2 ‖ M3) → M4 → M5 → M6.

| Scheibe | Dauer | Inhalt | Abnahme |
|---|---|---|---|
| **M1 Fundament** | 1 Wo. | `ruxy-core`, `-store` (Schema, Migrationen, FTS), `-ipc` (Handshake, `item.*`, `folder.*`), Daemon-Lebenszyklus (SIGTERM, Single-Instance), CLI `add`, `list`, `get`, `status` | `echo x \| ruxy add` und `ruxy list --json` funktionieren, Neustart verliert nichts |
| **M2 Erfassung** | 1,5 Wo. | `ruxy-capture` (beide Backends, Mock), Ingest-Pipeline, Passwort-Hinweis, Dedup, Größenlimits, Pause, `ruxy-detect` (Typ, Sprache, Secret-Scanner) | Spec Abnahme 1, 2 und 6; Klipper-Ping-Pong-Erkennung |
| **M3 Engine** | 2 Wo. | `ruxy-actions` mit Kernsatz (s. u.), `ruxy-tokens` (≈-Schätzer, Profile), **Chip-System** in `ruxy-text`, Statistik (Lesezeit, Token, Lesbarkeit, unsichtbare Zeichen) | Spec Abnahme 4 und 5 (Undo über Versionen) |
| **M4 Oberfläche** | 2,5 Wo. | `ruxy-ui`: Popup, Hauptfenster (Baum, Liste, Editor/Vorschau, Inspector), Ersetzen-Dialog mit Chips, Vorschau vor lossy-Aktionen, Undo-Toast, Hell/Dunkel nach KDE-Schema | Popup ≤ 200 ms, Fokus sofort im Suchfeld, Chips ≤ 30 ms |
| **M5 Integration** | 1 Wo. | Tray (SNI), Benachrichtigungen, XDG-Autostart, `ruxy doctor`, Shortcuts (`toggle`, `paste-next`, `slot N`), Paste Stufe 0, Einfüge-Magazin (je nach S5b), `.deb` | Spec Abnahme 3; Installation per `.deb` |
| **M6 Härtung** | 1 Wo. | 1-h-Soak mit 100 Kopiervorgängen, Benchmarks, Fehlerpfade (DB beschädigt, Compositor-Neustart), Backup | Spec Abnahme 6 (RSS ≤ 30 MiB), NFR-REL-001 bis 003 |

**Kernsatz Aktionen im MVP** (alle mit Vorschau, Undo, Golden-Test):
`dup.copy`, `dup.counter` · `split.lines`, `split.paragraphs`, `split.headings`, `split.sentences` · `merge.join`, `merge.zip`, `merge.dedupe` · `flt.ansi`, `flt.dedupe_lines`, `flt.line_filter` · `fmt.case`, `fmt.unwrap_lines` (PDF-Umbrüche, Silbentrennung) · `ext.urls`, `ext.emails`, `ext.numbers`, `ext.dates` (Zähler-Abzeichen) · `cmp.whitespace`, `cmp.truncate` · `wrap.codeblock` · **`replace` mit Chips** · Minimal-Vorlage (FR-TPL-001/002).
*(Namen folgen dem Präfixschema der Spec; endgültige IDs aus Kap. 6.4 der Spec übernehmen, wo abweichend.)*

**Bewusst nicht im MVP:** Pipelines, Stapel-Panel, Sammlungen/Regeln, Redaction, Diff-Ansicht, Pin-Modi `timed`/`app`, Strukturbäume (YAML/TOML/XML), visueller Schnittmodus, MCP.

### 7.3 Phase 2: Power (ca. 3 Monate)

| Epic | Inhalt |
|---|---|
| E2.1 Pipelines | `ruxy-pipeline`, Validierung beim Laden (FR-PIP-024), Trockenlauf, Aktions-Rekorder (Aufzeichnen zu Pipeline) |
| E2.2 Stapel und Magazin | Stapel-Panel, Live-Tokensumme, Budget-Ampel, `split.tokens` ohne Zerschneiden von Codeblöcken |
| E2.3 Organisation | Sammlungen, dynamische Regeln (Quell-App, Schlüsselwort), Auto-Titel, Unterscheidungsmerkmale, `timed`/`app`-Pins |
| E2.4 Historie und Diff | Zeitschieberegler, Wort-/Zeilen-/Verschiebe-Diff, Abzweigen als Kopie |
| E2.5 Vorlagen | Text-zu-Vorlage („Platzhalter-Jäger“), Typ-Zuordnung der Platzhalter, Slot-Filler aus den letzten fünf Elementen |
| E2.6 Redaction | Anonymisierung mit verschlüsselter Zuordnungstabelle, Rückübersetzung |
| E2.7 Smart-Chips | Spar-Chips, Log-Muster-Chips, Duplikat-Radar, Token-Röntgen, Variantenmatrix (Prioritäten aus `originelle-funktionen` Kap. 9) |
| E2.8 Strukturformate | YAML/TOML/XML-Ansicht und verlustarme Aktionen (ADR-015) |
| E2.9 Paste Stufe 1 | je nach S5; Zielprofile (`Ctrl+Shift+V` in Konsole) |

### 7.4 Phase 3 und 4

- **Phase 3 (Agenten):** MCP-Server (Default nur `agent_ctx`, Audit, UI-Bestätigung), Agent-Dateien aus einer Regelquelle (`CLAUDE.md`/`AGENTS.md`/`GEMINI.md`), Prompt-Editor mit Linter und Pre-Flight-Check, Antwortverarbeitung, Tresor, optionales KI-Plugin (`ai.*`).
- **Phase 4 (Kür):** OCR (`ocrs`), Farbinspektor, Weichzeichner, Rechen-/Einheiten-/Zeitzonen-Chips, Skripting, WASM-Plugins, KRunner, semantische Suche, X11-Backend.

---

## 8. Gates, Abnahme, Messung

### 8.1 Go/No-Go nach Phase 0

| Gate | Kriterium | Bei Scheitern |
|---|---|---|
| **G-Capture** (S1, S2) | Inhalt bleibt nach Schließen der Quell-App verfügbar, kein Echo, kein Ping-Pong | Projekt neu bewerten |
| **G-UI** (S4a) | Popup ≤ 200 ms, UI-RSS nach 1 min ≤ 150 MiB, Suchfeld sofort fokussiert, 1 000 Einträge ≥ 50 FPS | **erst `glow`/`wgpu`-Variante und „warm“-Modus testen, dann Fallback Slint** (UI-Crate austauschen, Daemon unberührt) |
| **G-Editor** (S4b) | 1 MiB Text editierbar ohne spürbare Latenz (< 16 ms Frame) | eigenes Editor-Widget auf `ropey`; als Notlösung Bearbeitung großer Texte nur über Aktionen |
| **G-Paste** (S5) | `Ctrl+V`-Simulation mit einmaliger Freigabe | Stufe 0 bleibt Standard, Magazin über `SourceSend` oder Zwei-Schritt-Bedienung |
| **G-Engine** (S7) | 1 MiB in ≤ 50 ms | Algorithmen prüfen (kein Regex-Backtracking, Rope/Slices) |

### 8.2 Laufende Messung

Benchmarks (`criterion`) für NFR-PERF-003 bis 007 und neu `chips_1mib` (≤ 30 ms), `lines_templates_1mib`. Der Daemon-RSS wird in M6 und danach je Release im Soak-Test erhoben (NFR-PERF-001).

---

## 9. Risikoregister (Auszug, ergänzt um neue Risiken)

| Nr. | Risiko | Wahrscheinlichkeit/Wirkung | Gegenmaßnahme | Entscheidung bis |
|---|---|---|---|---|
| R1 | Plasma-Updates ändern Protokoll (ext/wlr, eingeschränkte Schnittstelle ab 6.7.91) | mittel / hoch | Doppel-Backend, installierte `.desktop`, Plattformtests je Release | laufend |
| R2 | Restore-Token auf KDE nicht dauerhaft | hoch / mittel | Stufe 0 als Standard, S5 | Ende Ph 0 |
| **R-UI1** | egui-`TextEdit` ungeeignet für große Texte | mittel / hoch | S4b, eigenes Widget auf `ropey` | Ende Ph 0 |
| **R-UI2** | Popup-Fokus/-Position unter Wayland (winit kennt kein Layer-Shell) | mittel / hoch | zentriert als Standard, KWin-Fensterregel (Spec 13.7), Fallback Toolkit-Wechsel | Ende Ph 0 |
| **R-UI3** | GPU-Pfad erhöht RAM/Startzeit auf iGPU | mittel / mittel | `glow`, optional Software-Renderer, „warm“-Modus nur bei Bedarf | Ende Ph 0 |
| **R-UI4** | UI-Prozess kann Fenster unter Wayland nicht verbergen (Warm-Modus) | mittel / mittel | On-Demand-Start; Latenz messen, Splash im Popup | S4c |
| **R-D1** | Contentless-FTS5 inkonsistent bei Fehlern | niedrig / hoch | Transaktion, Test „Rebuild aus `version`-Daten“, Befehl `ruxy doctor --reindex` | M1 |
| **R-D2** | Datenbank wächst durch Voll-Blobs je Version | mittel / niedrig | zstd, Blob-Dedup (D-2), Limit 50 Versionen (D-9) | M6 |
| **R-S1** | Magazin über `send` zählt Fremdleser (Klipper, Sniffer) als Paste | mittel / mittel | Debounce, nur eigene Prozessgruppe filtern ist unter Wayland nicht möglich, daher Zwei-Schritt-Fallback | S5b |
| **R-S2** | Secret-Scanner erzeugt Fehlalarme/Auslassungen | mittel / mittel | Testkorpus, konfigurierbare Regeln, zweite Linie über MIME-Hinweis | M2 |
| R4 | Token-Zahlen für Claude/Gemini offline nur geschätzt | sicher / niedrig | durchgängig „≈“, Profile mit Faktor | Ph 1 |
| R6 | Lizenzen (`nucleo` MPL-2.0, `zstd` BSD-3, GPL-Crates) | niedrig / mittel | `cargo deny`; bei Bedarf eigener Fuzzy-Matcher | vor M1 |
| **R-S3** | Scope-Explosion (258 Anforderungen) | hoch / hoch | MVP-Schnitt (Kap. 7.2), Phasengrenzen nur per ADR verschiebbar | laufend |

---

## 10. Arbeiten mit Coding-Agenten (Claude Code, Antigravity)

Die bestehende `CLAUDE.md` besteht aus einem Satz. Vorschlag als Ersatz, bewusst kurz, damit sie vollständig im Kontext bleibt:

```markdown
# ruxy – Regeln für Coding-Agenten

Rolle: Principal Rust Architect. Sauberes Systemdesign, lückenlose Architektur.

## Lesereihenfolge
1. docs/spec/ruxy-architektur-und-umsetzungsplan.md (Entscheidungen, bei Konflikt gültig)
2. docs/spec/clipforge-gesamtspezifikation.md (Anforderungen FR-/NFR-IDs)
3. nur bei Bedarf: wayland-spike, originelle-funktionen, egui-Referenz

## Harte Regeln
- Crate-Ebenen E0–E4 einhalten. Vor jedem Commit: `cargo xtask check-deps`.
- `ruxy-ui` darf nur `ruxy-core`, `ruxy-text`, `ruxy-ipc` verwenden. Kein DB-Zugriff.
- Keine neue Abhängigkeit ohne Eintrag in `deny.toml` und kurzes ADR.
- Kein `unwrap`/`expect`/`todo!` außerhalb von Tests. Fehler per `thiserror` mit ErrorCode.
- Jede Aktion: Definition of Done aus Plan Kap. 6.3. Zeit/Zufall nur über `Ctx`.
- Anforderungs-IDs nie umnummerieren. Neue ID für Neues.
- egui: Version 0.38, Einstieg über `&mut Ui`, Referenzdokument verwenden, keine Alt-APIs.

## Arbeitsweise
- Eine Scheibe (M1…M6) oder ein WP pro Branch. Kleine, getestete Commits.
- Vor Abschluss: fmt, clippy -D warnings, test, deny, check-deps, gen-docs --check.
- Bei Unklarheit zu Wayland/KDE: nicht raten, Spike-Bericht oder `ruxy doctor` heranziehen.
- Stopp und Rückfrage bei: Änderung eines ADR, Schemaänderung ohne Migration,
  Verschieben einer Anforderung in eine andere Phase.
```

---

## 11. Rückverfolgung: Anforderung → Umsetzung

| Wunsch aus dem Auftrag | Aktionsfamilie / Modul | Crate | Phase |
|---|---|---|---|
| Duplizieren, Vervielfachen, Zähler/Datum/Version | `dup.*` | `ruxy-actions` | 1 |
| Zerlegen (Zeilen, Sätze, Absätze, Spalten, URLs vs. Rest) | `split.*` | `ruxy-actions` | 1 (Muster/visueller Schnitt: 2) |
| Visueller Schnittmodus, Zeitstempel-/Kapitelmuster | `split.pattern`, UI-Widget | `ruxy-actions`, `ruxy-ui` | 2 |
| Kombinieren (Trennzeichen, Reißverschluss, Verschmelzen) | `merge.*` | `ruxy-actions` | 1 |
| Einfüge-Magazin | `SourceSend` oder `paste-next` | `ruxy-capture`, `ruxyd` | 1 (je S5b) |
| Transformieren (Schreibweisen, Zeilen drehen/mischen, Tabelle kippen) | `fmt.*` | `ruxy-actions` | 1 |
| PDF-Umbrüche und Silbentrennung | `fmt.unwrap_lines` | `ruxy-actions` | 1 |
| Zielprogramm-angepasstes Einfügen | Zielprofile, KWin-Skript | `ruxy-platform` | 2 |
| Regex als visuelle Bausteine | Regex-Baukasten | `ruxy-ui`, `ruxy-text` | 3 |
| Extrahieren mit Zähler-Abzeichen | `ext.*` | `ruxy-actions`, `ruxy-detect` | 1 |
| Anonymisieren und Rückübersetzen | `red.*`, `redaction_map` | `ruxy-actions`, `ruxy-store` | 2 |
| Zeilenfilter (Länge, Zahlen, Duplikate, Ausschluss) | `flt.*` | `ruxy-actions` | 1 |
| Statistiken (Lesezeit, Token, Lesbarkeit, Sprache, Warnungen) | `stats.*`, `ruxy-tokens` | `ruxy-text`, `ruxy-tokens` | 1 |
| Komprimieren (Regler, Zeichenlimit, Code-Kommentare) | `cmp.*` | `ruxy-actions` | 1 (Regler: 2) |
| **Ersetzen mit Chips, Kreuztausch, Filter, Häufigkeitsregler** | `ChipProvider`, `replace` | `ruxy-text`, `ruxy-actions`, `ruxy-ui` | **1** (Kreuztausch, Filter: 2) |
| Mikro-Historie, Zeitschieberegler, Abzweigen | `version`, UI-Slider | `ruxy-store`, `ruxy-ui` | 1 (Undo), 2 (Slider) |
| Diff zweier Elemente/Versionen | `similar` | `ruxy-ui`, `ruxy-text` | 2 |
| Vorlagen, Variablen, Platzhalter-Jäger, Slot-Filler | `ruxy-template` | `ruxy-template` | 1 (minimal), 2 |
| Pinnen (dauerhaft, zeitgesteuert, app-bezogen) | `pin` (D-8) | `ruxy-store`, `ruxy-platform` | 1 / 2 |
| Dynamische Ordner und Sammlungen, Auto-Titel, Unterscheidung | `rule`, `collection` | `ruxy-store`, `ruxyd` | 2 |
| Sortieren, Zusammenführen im Ordner | `org.*` | `ruxy-actions` | 1 / 2 |
| Markdown-Editor, Live-Vorschau, Editor-Leiste | `egui_commonmark 0.27` | `ruxy-ui` | 1 |
| OCR, Farbinspektor, Weichzeichner | `image`, `ocrs` | `ruxy-actions` | 4 |
| Rechen-/Währungs-/Zeitzonen-Chips | Chip-Provider `calc` | `ruxy-text` | 4 |
| Aktions-Rekorder (Kette als Knopf/Shortcut) | Pipeline | `ruxy-pipeline` | 2 |
| Agenten-Funktionen (MCP, `CLAUDE.md`-Erzeugung) | `ruxy-mcp` | `ruxy-mcp` | 3 |

---

## 12. Nächste Schritte (die ersten zehn Arbeitspakete)

1. WP0.1 Skelett, CI, `xtask check-deps`, Doku-Umzug, `CLAUDE.md` (Kap. 10).
2. ADR 001 bis 019 als Dateien anlegen, Texte aus Kap. 3.
3. S0 auf dem Zielrechner ausführen und Bericht ablegen.
4. S1 Capture-Spike mit `wayland-client` (ext + wlr).
5. `ruxy-testkit` mit `MockBackend` und Beispielkorpus (Terminal, Chat-Export, Markdown).
6. S4a/S4b/S4c: egui-Popup, Editor-Test, Fenster-Lebenszyklus.
7. S5/S5b: Portal und Magazin über `send`.
8. G0-Auswertung, ADR-004, ADR-006 und „UI-Start“ mit Zahlen finalisieren.
9. M1 starten (Core, Store, IPC, CLI `add`/`list`/`get`).
10. Spec-Kap. 6.12 (`FR-SMT-*`) formal einarbeiten und `docs/actions.md` generieren.

### Offene Fragen an dich

1. **Lizenz des Projekts:** Privat/geschlossen oder Open Source? Das entscheidet über `nucleo` (MPL-2.0), mögliche GPL-Abhängigkeiten und die Veröffentlichung der Pakete.
2. **ADR-014:** Reicht dir im MVP eine unverschlüsselte Datenbank mit Dateirechten 0600 (Annahme: Festplattenverschlüsselung), oder soll der Tresor schon früher kommen?
3. **Passwort-Hinweis:** Soll „flüchtig speichern“ (≤ 60 s) für markierte Einträge möglich sein, oder werden sie nie gespeichert (Standard der Spec)?
4. **Standard-Shortcut:** `Meta+V` setzt deaktiviertes Klipper voraus. Passt das, oder soll ich Alternativen vorsehen?

---

## Anhang A: Geprüfte Abhängigkeiten (crates.io, abgefragt am 09.12.2026)

Die Abfrage liefert Version, Datum der letzten Aktualisierung, MSRV (`rust-version`) und Lizenz. **Kein Kompilier- oder Funktionstest**; vor Aufnahme je Crate Advisory- und Lizenzprüfung via `cargo deny`.

| Crate | Version | Letztes Update | MSRV | Lizenz | Hinweis |
|---|---|---|---|---|---|
| eframe / egui | 0.38.0 | 2026-12-01 | 1.95 | MIT OR Apache-2.0 | bestimmt MSRV des Projekts |
| egui_extras | 0.38.0 | 2026-12-01 | 1.95 | MIT OR Apache-2.0 | Tabellen, Datepicker |
| egui_commonmark | 0.27.0 | 2026-12-01 | 1.95 | MIT OR Apache-2.0 | Markdown-Vorschau |
| syntect | 5.3.0 | 2025-09-27 | – | MIT | Highlighting, letzter Release älter |
| ropey | 1.6.1 | 2025-08-02 | 1.65 | MIT OR Apache-2.0 | Editor-Puffer |
| rusqlite | 0.43.0 | 2026-11-15 | – | – | Feature `bundled` + FTS5 vor Einsatz prüfen |
| wayland-client | 0.31.15 | 2026-07-22 | 1.71 | MIT | Capture |
| wayland-protocols | 0.32.13 | 2026-06-19 | 1.86 | MIT | `ext-data-control` über Staging-Feature **[offen]** |
| wayland-protocols-wlr | 0.3.12 | 2026-03-31 | 1.71 | MIT | `wlr-data-control` |
| wl-clipboard-rs | 0.9.5 | 2026-10-26 | – | – | nur Spike/Doctor |
| zbus | 6.6.0 | 2026-11-30 | – | – | D-Bus |
| ksni | 0.3.8 | 2026-11-26 | – | – | Tray, Async-Footprint prüfen (K-04) |
| ashpd | 0.14.3 | 2026-11-21 | – | – | Portale |
| reis | 0.7.1 | 2026-07-30 | – | – | libei, ältester Release der Liste |
| notify-rust | 4.19.0 | 2026-11-08 | 1.89 | MIT OR Apache-2.0 | Benachrichtigungen |
| comrak | 1.3.0 | 2026-12-03 | – | – | Markdown-Parser |
| similar | 3.2.1 | 2026-10-24 | – | – | Diff |
| regex / fancy-regex | 1.13.2 / 0.21.0 | 2026-11 / 2026-12 | 1.65 / 1.66 | MIT(+Apache) | `fancy-regex` nur mit Schrittlimit |
| toml_edit | 0.25.21 | 2026-11-25 | 1.85 | MIT OR Apache-2.0 | verlustarme TOML-Aktionen |
| quick-xml | 0.42.0 | 2026-08-22 | 1.86 | MIT | XML |
| serde_yml / serde_norway | 0.0.13 / 0.9.42 | 2026-05 / 2024-12 | 1.85 / 1.71 | MIT OR Apache-2.0 | ADR-015 offen |
| unicode-segmentation | 1.14.0 | 2026-12-08 | 1.85 | MIT OR Apache-2.0 | Wörter/Sätze |
| whatlang | 0.18.0 | 2025-10-16 | – | MIT | Spracherkennung |
| tiktoken-rs | 0.12.1 | 2026-09-24 | – | – | nur GPT-Profile exakt |
| zstd | 0.14.5 | 2026-11-24 | 1.64 | BSD-3-Clause | in `deny.toml` erlauben |
| sha2 | 0.11.3 | 2026-11-30 | 1.88 | MIT OR Apache-2.0 | Content-Hash |
| rayon | 1.12.0 | 2026-04-14 | 1.80 | MIT OR Apache-2.0 | Batch |
| clap | 4.6.10 | 2026-11-24 | 1.85 | MIT OR Apache-2.0 | CLI |
| tracing | 0.1.44 | 2025-12-18 | 1.65 | MIT | Logs |
| jiff | 1.1.1 | 2026-12-09 | 1.85 | Unlicense OR MIT | Zeitformatierung |
| ulid | 3.0.0 | 2026-07-16 | – | MIT | IDs |
| insta / proptest / criterion | 1.49.0 / 1.12.0 / 0.8.2 | 2026-10 / 2026-10 / 2026-02 | 1.66 / 1.88 / 1.86 | Apache-2.0 / MIT OR Apache-2.0 / Apache-2.0 OR MIT | Tests |
| nucleo | 0.5.0 | 2024-04-02 | – | **MPL-2.0** | Fuzzy-Suche, ältester Release; Alternative eigener Matcher |
| ocrs | 0.14.0 | 2026-11-08 | – | MIT OR Apache-2.0 | Phase 4 |
| age | 0.13.0 | 2026-12-01 | 1.87 | MIT OR Apache-2.0 | Tresor/Redaction |
| image | 0.25.10 | 2026-03-10 | 1.88 | MIT OR Apache-2.0 | Phase 4 |
| tokio | 1.54.1 | 2026-10-21 | 1.85 | MIT | **bewusst nicht im Kern** (K-04) |
| cargo-deny | 0.22.3 | 2026-12-03 | 1.95 | MIT OR Apache-2.0 | CI |

Leere Felder (–) bedeuten: Die Registry lieferte für die jeweils neueste Version keinen Wert, das ist **keine** Aussage über MSRV oder Lizenz.

## Anhang B: Prüfung der Plattform-Annahmen

Alle Aussagen zu KWin, Data-Control, Portalen und Shortcuts stammen aus `wayland-spike-mx25-plasma-6.3.md` und sind dort als **[belegt]**, **[Schluss]** oder **[offen]** gekennzeichnet. Ich habe sie in dieser Sitzung **nicht** neu recherchiert und nicht auf deinem System gemessen. Sie werden erst durch die Spikes S0 bis S7 verbindlich.
