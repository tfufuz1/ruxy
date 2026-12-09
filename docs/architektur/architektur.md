# ruxy: Architektur und Systemdesign

**Version:** 1.0
**Stand:** 09.12.2026
**Geltung:** Konkretisiert die Spezifikation (`docs/spezifikation/ruxy-spezifikation.md`) und die Entscheidungen im ADR-Register (`docs/architektur/adr/`). Bei Widerspruch gelten die ADRs, dann die Spezifikation.

**Kennzeichnung:** **[belegt]** durch Quelldokumente gestützt · **[Schluss]** Folgerung · **[offen]** im Spike zu messen · **[umgesetzt]** im Code dieses Stands

---

## 1. Sichten auf das System

### 1.1 Kontext

```
   Mensch ─── Tastatur ───▶ KDE Plasma / KWin (Wayland) ◀── Anwendungen (Quellen und Ziele)
                                 │ Befehlsshortcut (KGlobalAccel)
                                 │ data-control (Zwischenablage)
                                 │ Portale (RemoteDesktop, libei)
                                 ▼
   Shell, Skripte ───▶ ┌──────────────────────────────┐ ◀──▶ Dateisystem (DB, Blobs, TOML)
   Coding-Agenten ───▶ │  ruxy (Daemon, UI, CLI, MCP) │
   (CLI, MCP)          └──┬─────────────┬────────────┬┘
                          │             │            │
                    Benachrichtigung  Tray (SNI)  Schlüsselbund (Phase 3)
                    (D-Bus)           (D-Bus)
```

| Gegenstelle | Protokoll | Vertrauen |
|---|---|---|
| Quell-Anwendungen | Wayland data-control, MIME-Angebote | **nicht vertrauenswürdig** (Inhalt, Größe, MIME-Liste) |
| KWin | Wayland, D-Bus (KWin-Skript) | vertrauenswürdig, Verfügbarkeit nicht garantiert |
| Portale | D-Bus (`ashpd`) | vertrauenswürdig, Nutzerfreigabe nötig |
| CLI, UI | Unix-Socket, gleiche UID | vertrauenswürdig (Peer-Credentials) |
| MCP-Clients (Agenten) | stdio oder Socket über `ruxy-mcp` | **nicht vertrauenswürdig** (Rechte, Limits) |
| Dateisystem | POSIX | Nutzerverzeichnisse vertrauenswürdig, importierte Dateien nicht |

### 1.2 Container

| Container | Art | Lebensdauer | Zuständigkeit | RAM-Ziel |
|---|---|---|---|---|
| `ruxyd` | Prozess, Dauerläufer | Sitzung | Erfassung, Besitz der Auswahl, Speicher, Engine, IPC, Plattform | ≤ 30 MiB RSS |
| `ruxy-ui` | Prozess, bei Bedarf | Sekunden bis Minuten | Anzeige und Bedienung, **keine** Datenhaltung | ≤ 150 MiB nach 1 min |
| `ruxy` (CLI) | Prozess, kurz | Millisekunden | Shortcut-Einstieg, Skripting | vernachlässigbar |
| `ruxy-mcp` | Modus von `ruxyd` oder eigener Prozess (DQ-6) | optional | Agenten-Schnittstelle | im Daemon-Budget |
| `ruxy-focus` | KWin-Skript (JS) | Sitzung | meldet Fokuswechsel per D-Bus | in KWin |
| SQLite-Datei | Datei | dauerhaft | Quelle der Wahrheit (ADR-002) | – |

### 1.3 Laufzeitsicht

```
Login ──XDG-Autostart──▶ ruxyd ──startet──▶ (Tray, Erfassung, IPC-Server)
Shortcut ──▶ ruxy toggle ──IPC──▶ ruxyd ──spawn──▶ ruxy-ui
                 └── Daemon nicht erreichbar? Exit 3 (FR-CLI-001)
```

`ruxy toggle` ist der **einzige** zeitkritische Pfad der Bedienung (Ziel Popup ≤ 200 ms, NFR-PERF-004). Alles andere ist Hintergrundarbeit.

### 1.4 Dateien auf dem Zielsystem

| Pfad | Inhalt | Rechte |
|---|---|---|
| `/usr/bin/ruxyd`, `/usr/bin/ruxy`, `/usr/bin/ruxy-ui` | Binaries | root |
| `/usr/share/applications/org.ruxy.Ui.desktop` | Anwendungseintrag, Voraussetzung für KWin-Freigaben (Spike S3) | root |
| `/etc/xdg/autostart/org.ruxy.Daemon.desktop` | Autostart | root |
| `/usr/share/ruxy/kwin-script/ruxy-focus/` | KWin-Skript | root |
| `$XDG_RUNTIME_DIR/ruxy/ruxy.sock` | IPC-Socket | Verzeichnis 0700, Socket 0600 |
| `~/.local/share/ruxy/ruxy.db` (+ `-wal`, `-shm`) | Datenbank | 0600 |
| `~/.local/share/ruxy/blobs/ab/<sha256>` | große Repräsentationen | 0600 |
| `~/.local/share/ruxy/backups/` | Sicherungen | 0700 |
| `~/.config/ruxy/config.toml` | Konfiguration | 0600 |
| `~/.config/ruxy/pipelines/*.yaml`, `templates/*.md` | Nutzerinhalte, git-fähig | 0644 |
| `~/.local/state/ruxy/log/` | Logs, rotierend | 0700 |

Das Datenverzeichnis legt `ruxyd --check` mit Modus 0700 an (Code: `ruxyd/src/main.rs`).

---

## 2. Komponenten des Daemons

Jede Komponente hat Verantwortung, Zustand, Ein- und Ausgänge, Invarianten und Fehlerverhalten.

### 2.1 Erfassung (`ruxy-capture`, Thread `T-wayland`)

- **Verantwortung:** Wayland-Verbindung, Wahl des Protokolls, Empfang von Auswahl-Angeboten, Besitz der Auswahl, Bedienen fremder Leser.
- **Zustand:** Zustandsautomat (Kap. 3.1), das eigene `OwnedSelection` mit Repräsentationen, Hash und Marke.
- **Ausgang:** `CaptureEvent` in einen **begrenzten Kanal** (Kapazität 256, FR-ARC-010).
- **Invarianten:**
  1. Es existiert höchstens **eine** eigene aktive `data_source`.
  2. Jede eigene Quelle trägt `application/x-ruxy-origin` (ADR-017). Ein Angebot mit dieser Marke wird nie als neues Element erfasst.
  3. Schreiben an fremde Leser blockiert die Wayland-Schleife nie. Auslieferung über nicht blockierende Dateideskriptoren oder einen kleinen Schreib-Pool, Zeitlimit je Leser 2 s **[Schluss]**.
  4. Scheitert das Lesen einer Repräsentation, bleibt die Auswahl des Nutzers unverändert (Gesamtspezifikation im Archiv, Kap. 13.2, Schritt 7).
- **Fehlerverhalten:** Verbindungsabbruch führt zu `Disconnected` mit exponentiellem Backoff (250 ms bis 10 s). Fehlt jedes Protokoll, wechselt die Komponente in `Restricted` mit Tray-Warnung.

### 2.2 Ingest (Teil von `ruxyd`, Thread `T-ingest`)

Jedes `Selection(Offer)` ist ein **abbrechbarer Auftrag**. Trifft während des Lesens ein neues Angebot ein, wird der laufende Auftrag verworfen (Race aus Gesamtspezifikation im Archiv, Kap. 13.2).

```
Offer ─▶ 1 MIME-Liste ─▶ 2 Passwort-Gate ─▶ 3 Lesen (Timeout 2 s je Typ, Limits)
      ─▶ 4 classify ─▶ 5 Secret-Scan ─▶ 6 normalize ─▶ 7 dedup
      ─▶ 8 own_selection (aus Speicher) ─▶ 9 persist ─▶ 10 rules (Phase 2) ─▶ 11 emit
```

| Stufe | Entscheidung | Ergebnis |
|---|---|---|
| 2 Passwort-Gate | `x-kde-passwordManagerHint = secret` | verwerfen oder flüchtig (`expires_at` ≤ 60 s), Quelle behält Besitz (ADR-016) |
| 3 Lesen | Größenlimit Text 5 MiB, Bild 10 MiB (FR-CAP-007) | überschritten: protokollieren, verwerfen oder kürzen (Konfiguration) |
| 5 Secret-Scan | Muster und Entropie | `sensitive = 1`, Vorschau maskiert (FR-UI-010) |
| 7 dedup | gleicher `content_hash` im Fenster (10 min) | nur `last_used_at` und `use_count` erhöhen, kein neues Element |
| 8 own_selection | alle gelesenen MIME-Typen plus Marke | `CaptureCmd::Own` |

Die Reihenfolge 8 vor 9 ist ADR-016. Schlägt 9 fehl, bleibt der Inhalt in der Zwischenablage verfügbar, und der Fehler wird gemeldet.

**Umsetzung [umgesetzt]:** Die Stufen 7 und 9 gibt es im Speicher (`ruxy-store::Store::add_text`, mit Dedup und Transaktion). Die Stufen 1 bis 6 und 8 sowie die Erfassung selbst fehlen (M2).

### 2.3 Speicher (`ruxy-store`, Thread `T-store` und Lese-Pool)

- **Schreibpfad:** Ein einziger Schreib-Thread besitzt die schreibende Verbindung (WAL). Aufträge sind `enum WriteCmd` mit Antwortkanal.
- **Lesepfad:** 2 bis 4 schreibgeschützte Verbindungen aus einem Pool.
- **Transaktionsgrenze:** Ein fachlicher Vorgang ist eine Transaktion. Beispiel „neue Version“: `version`, `representation`, `item.current_version`, FTS-Pflege, `provenance` und `audit_log` in einem Commit.
- **Outbox-Prinzip:** Ereignisse wie `item.updated` entstehen **nach** dem Commit, nie davor.
- **Blobs:** Inline bis 256 KiB, darüber Datei unter `blobs/ab/<sha256>`. Schreibreihenfolge: Datei atomar (`tmp` plus `rename`), dann Transaktion. Verwaiste Blobs räumt ein GC-Lauf (refcount 0, älter als 24 h).
- **Aufbewahrung:** Papierkorb 30 Tage (FR-DAT-007), Versionsgrenze 50 mit Squash (D-9), Elementgrenze konfigurierbar.
- **Sicherung:** `VACUUM INTO` oder Backup-API in `backups/`, vor jeder Migration und täglich, sieben Stück rotierend **[Schluss]**.
- **Start-Prüfung:** `PRAGMA quick_check`. Bei Fehler Wiederherstellung aus dem letzten Backup mit Rückfrage (NFR-REL-003).

**Umsetzung [umgesetzt]:** Migrationen über `user_version` (in Transaktionen), Schema 0001 mit den Korrekturen D-1 bis D-8, Erfassung von Text inline, Dedup, Inbox-Pflicht (D-4), Lesen, Volltextsuche (UND-Verknüpfung, Akzente ignoriert), `quick_check`, Standardpfad nach XDG. **Offen:** Blobs, Papierkorb, Versionen mit Undo, Backup, Tags, Ordner-API.

### 2.4 Engine (`ruxy-actions`, Ausführung im Thread `T-jobs`)

- **Zustandslos.** Eingang sind `Input`, `Params` und `Ctx`. Ausgang ist `Output`. Kein Zugriff auf Speicher, Netz, Uhr oder Zufall außerhalb von `Ctx` (FR-ACT-008, FR-ENG-004).
- **Ausführungsmodell:** `preview` läuft synchron im IPC-Worker, Ausgabe auf 100 000 Zeichen gekürzt. `run` auf Texten über 256 KiB oder bei Batch läuft als **Job** mit `job_id`, Fortschritt und Abbruch.
- **Commit im Daemon:** Der Daemon schreibt die Ausgabe je nach Ziel (neues Element, neue Version, Zwischenablage, Einfügen). Die Aktion kennt das Ziel nicht.

### 2.5 IPC (`ruxy-ipc`, Server im Daemon)

Siehe Kap. 5.

### 2.6 Plattform (`ruxy-platform`, Thread `T-bus`)

| Teil | Mechanismus | Ausfall |
|---|---|---|
| Tray | StatusNotifierItem (`ksni`) | kein Tray, Bedienung über Shortcut und CLI |
| Benachrichtigungen | freedesktop (`notify-rust` oder `zbus`) | nur Log |
| Fokus | KWin-Skript, D-Bus-Signal `FocusChanged` | `source_app` leer, App-Regeln inaktiv |
| Einfügen | `PasteBackend`, Stufen 0, 1, 2 | automatischer Rückfall, einmalige Meldung |
| Klipper-Wächter | D-Bus-Namensabfrage beim Start | Warnung mit Anleitung (FR-PER-004) |

Alle Teile liegen hinter Traits (ADR-013) mit einem `Null`-Adapter. Der Daemon startet **immer**, auch ohne Plattformteile. `ruxy doctor` zeigt den Zustand.

### 2.7 Jobs, Scheduler, Konfiguration

- **Jobs:** `rayon`-Pool mit `max(1, N-2)` Threads (FR-ARC-013). Jeder Job hat ein `CancelToken`, ein Laufzeitlimit von 30 s (FR-ENG-005) und meldet Fortschritt.
- **Scheduler:** Ein einziger Timer für Ablauf flüchtiger Elemente, Entpinnen, Sicherung, Papierkorb-Leerung und Blob-GC.
- **Konfiguration:** Kap. 9.

---

## 3. Zustandsautomaten

### 3.1 Erfassung

```
 Start ▶ Connecting ──verbunden──▶ Probe ──Protokoll gefunden──▶ Ready ◀────────────┐
            ▲   │                   │ keines                     │ Angebot         │ fertig/verworfen
  Backoff   │   │                   ▼                            ▼                 │
            │   │               Restricted                    Reading ─────────────┤
  Disconnected ◀┘ Verbindungsabbruch (aus jedem Zustand)       │ gelesen           │
                                                              ▼                   │
                                                            Owning ───────────────┘
 Querachse: Paused unterdrückt Reading, bereits besessene Auswahl wird weiter bedient
```

| Übergang | Regel |
|---|---|
| Ready → Reading | Angebot ohne eigene Marke, nicht pausiert |
| Reading → Reading | neues Angebot bricht das laufende Lesen ab und startet neu |
| Reading → Owning | alle gewünschten Repräsentationen gelesen, `set_selection` ausgeführt |
| Owning → Ready | `Cancelled`, jemand anderes besitzt die Auswahl |
| * → Paused | `ruxy pause` oder Tray |
| Ping-Pong | drei Eigenwechsel in zwei Sekunden: Schreibaktivität drosseln, warnen (Gesamtspezifikation im Archiv, Kap. 13.3) |

### 3.2 Daemon-Lebenszyklus

`Init` (Konfiguration, DB-Prüfung, Migration) → `Starting` (Threads, Socket) → `Running` → `Draining` (SIGTERM: Schreibvorgänge beenden, Zwischenablage sichern, Socket schließen; FR-ARC-005) → `Stopped`. Ziel bis `Running`: ≤ 500 ms (NFR-PERF-008).

**Single-Instance:** Der Start versucht, den Socket zu verbinden. Antwortet jemand, endet der neue Prozess mit Hinweis. Eine verwaiste Socket-Datei wird entfernt und neu gebunden. Ein `flock` auf `ruxy.lock` verhindert den Wettlauf zweier gleichzeitiger Starts.

### 3.3 UI-Lebenszyklus

`NotRunning` → (`ui.toggle`) → `Spawning` → `Visible` → (Esc, Fokusverlust oder Auswahl) → `Closing` → `NotRunning`. Ein `Warm`-Zustand (Fenster vorhanden, unsichtbar) kommt nur bei Messbedarf aus S4c, weil das Verbergen unter Wayland fraglich ist (R-UI4) **[offen]**.

**Fokusübergabe [Schluss, S3 und S4c]:** KWin blockiert Fokus für Fenster, die ein nicht fokussierter Prozess öffnet. Ein von KGlobalAccel gestarteter Befehl erhält typischerweise ein `XDG_ACTIVATION_TOKEN`. Der Pfad: CLI liest das Token, sendet es mit `ui.toggle`, der Daemon startet `ruxy-ui` mit dem Token in der Umgebung, eframe und winit nutzen es beim ersten Fenster. Der Plan nennt dafür die egui-Funktionen `request_activation_token` und `take_activation_token` **[Annahme, im Spike S3 und S4c zu prüfen]**. Das Verhalten unter KWin 6.3 ist zu messen (DQ-5).

### 3.4 Einfüge-Magazin

```
 Idle ──load(items)──▶ Armed(n, Index 0) ──Auswahl setzen auf Stück 0
   ▲                        │ Auslöser: (a) SourceSend  (b) ruxy paste-next
   │                        ▼
   │                  Advancing: Index+1, nächste Auswahl setzen
   └──── Index == n ◀───────┘   (leer, oder Abbruch über Esc und ruxy stack clear)
```

- **Auslöser (a)** nutzt, dass der Daemon die Auswahl besitzt und jede Leseanfrage sieht. Gegenmaßnahmen gegen Fremdleser: Debounce von etwa 300 ms, nur Text-MIME zählt, kurze Sperre nach dem Setzen (DQ-3, R-S1).
- **Auslöser (b)** ist der robuste Rückfall über `ruxy paste-next`.
- Der Zustand liegt im Speicher und in `stack_entry`, damit ein Neustart die Serie nicht verliert.

---

## 4. Wichtige Abläufe

### 4.1 Kopieren und Erfassung

```
App ──set_selection──▶ KWin ──offer──▶ ruxyd.Capture
Capture ──CaptureEvent::Selection──▶ Ingest
Ingest: Passwort-Gate → Lesen → classify → secret_scan → dedup
Ingest ──CaptureCmd::Own──▶ Capture          (Besitz zuerst, ADR-016)
Ingest ──Store::add_text──▶ Commit
Ingest ──Event item.added──▶ IPC ──▶ Subscriber (UI, Tray-Zähler)
```

**Grenzen:** `Store::add_text` lehnt Texte über `max_text_bytes` (5 MiB) mit `E_LIMIT` ab und Texte über `max_inline_repr_bytes` (256 KiB) mit `E_UNSUPPORTED`, bis die Blob-Ablage steht (Spec Kap. 4.4). Die Erfassungspipeline muss diesen Fehler melden, ohne den Besitz aufzugeben.

### 4.2 Popup öffnen und einfügen

```
Meta+V ─KGlobalAccel─▶ `ruxy toggle` (gibt XDG_ACTIVATION_TOKEN weiter)
CLI ──ui.toggle {token}──▶ ruxyd ──spawn ruxy-ui (Env: Token, Socket)
ruxy-ui ──hello──▶ ruxyd                          (api_version, Fähigkeiten)
ruxy-ui ──item.list {folder: inbox, limit: 50}──▶ ruxyd
Nutzer tippt ──search.query──▶ ruxyd (FTS5, ≤ 50 ms)
Enter ──paste.run {item, mode, stage}──▶ ruxyd
    Stufe 0: Auswahl setzen und Benachrichtigung
    Stufe 1: Auswahl setzen und libei Ctrl+V (Zielprofil aus source_app)
ruxy-ui schließt sich
```

### 4.3 Aktion mit Vorschau und Rückgängig

```
UI ──action.describe {id}──▶ Schema (Parameterfelder, Chips)
UI ──action.preview {item, version, params}──▶ Engine (synchron, ≤ 100 000 Zeichen)
    ◀── Preview { Text, Zeichen, Elemente, Warnungen }
Nutzer bestätigt (verlustbehaftete Aktionen erzwingen Bestätigung, FR-ACT-004)
UI ──action.run {item, params, target: new_version}──▶ ruxyd
ruxyd: Engine.run (Job bei großen Eingaben) → Commit (Version n+1, Herkunft, Audit)
ruxyd ──Event item.updated──▶ UI zeigt „Rückgängig“ (8 s)
Rückgängig ──item.set_version {n}──▶ ruxyd
```

Rückgängig zerstört nichts. `current_version` wird zurückgesetzt (ADR-009), die neuere Version bleibt in der Historie.

### 4.4 Ersetzen mit Chips

```
Nutzer öffnet „Ersetzen“ ──action.describe {replace.swap}──▶ Schema
UI ──chips.suggest {item, version, field: "a", modes}──▶ Engine
     ◀── [Chip{text, count}] sortiert nach count, dann Länge, dann Text
Klick auf Chip      → Feld gesetzt, Treffer im Editor hervorgehoben (lokal, aus Offsets)
Ziehen Chip A auf B → Kreuztausch: params {a: A, b: B} → preview → run
Häufigkeitsregler   → min_count, Markierung aller Chips über dem Schwellwert
```

Die Hervorhebung braucht Offsets und läuft lokal im UI über `ruxy-text` (reine Funktion). Der **Inhalt** der Ersetzung läuft immer über die Engine im Daemon.

### 4.5 Pipeline (Phase 2)

```
ruxy run terminal-to-prompt --dry-run
  pipeline.load → validate (unbekannte Aktions-ID oder Parameter sofort, FR-PIP-024)
  je Element: Schritt 1..n, when-Bedingungen auswerten
  Split-Schritt: Folgeschritte je Teilstück (foreach) oder reduce: merge.join
  Trockenlauf: Zwischenergebnisse, kein Commit
  Lauf: je Element eigene Transaktion (FR-ENG-010), on_error: stop | skip
  Gesamt-Undo: ein run_id für alle Versionen des Laufs
```

### 4.6 Anonymisieren und Zurückübersetzen (Phase 2)

```
Quelle ─red.apply {kinds: [name, iban, ip, apikey], session}─▶ Engine
  Detektoren → Treffer → konsistente Platzhalter (Person A, IBAN-1 …)
  Zuordnung Platzhalter ↔ Original verschlüsselt in redaction_map (session_id)
Ergebnis (nur Platzhalter) ──▶ Zwischenablage ──▶ externes LLM
Antwort ──red.restore {session}──▶ Platzhalter durch Originale (längste zuerst, Wortgrenzen)
```

Das Original verlässt den Rechner nie.

### 4.7 MCP-Zugriff (Phase 3)

```
Agent ─tools/call clip_search {query}─▶ ruxy-mcp
ruxy-mcp: Rechteprüfung je Ordner und Operation (Standard: nur agent_ctx lesbar)
   erlaubt             → IPC an ruxyd, Antwort gekürzt, audit_log
   unerlaubt/sensitiv  → UI-Bestätigung mit Zeitlimit, sonst E_PERMISSION
```

### 4.8 Grenzwerte und Ressourcen

`ruxy_core::Limits` enthält die Standardgrenzen: Textgröße 5 MiB, Bildgröße 10 MiB, Inline-Grenze 256 KiB, Vorschau 100 000 Zeichen, 10 000 Ausgabeelemente je Lauf, Abbruchschwelle 256 KiB, Laufzeit 30 s, Dedup-Fenster 10 Minuten, Papierkorb 30 Tage, 50 Versionen je Element, Kanalkapazität 256.

| Ressource | Maßnahme |
|---|---|
| RAM des Daemons ≤ 30 MiB | keine großen Caches, lazy Tokenizer, Blobs auf Platte, begrenzte Warteschlangen |
| CPU im Leerlauf < 0,5 % | ereignisgesteuert (Eventfd), ein Timer, kein Polling |
| Start ≤ 500 ms | schneller `quick_check`, spätes Laden von Tokenizern und Plattformteilen |
| Popup ≤ 200 ms | Daemon bereit, schlanker UI-Start, Listen aus Cache |
| Speicherplatz | zstd, Blob-Dedup, Papierkorb, Versions-Squash |

---

## 5. IPC-Design

### 5.1 Transport und Rahmung

| Eigenschaft | Festlegung |
|---|---|
| Socket | `$XDG_RUNTIME_DIR/ruxy/ruxy.sock`, Verzeichnis 0700, Socket 0600 |
| Authentifizierung | `SO_PEERCRED`, nur gleiche UID |
| Format | JSON-RPC 2.0, eine Nachricht pro Zeile (NDJSON), UTF-8 |
| Größe | höchstens 16 MiB, größere Daten über `blob.read` und `blob.write` in Stücken bis 1 MiB |
| Nebenläufigkeit | je Verbindung ein Lese- und ein Schreib-Thread, Aufträge im Worker-Pool |

**Umsetzung [umgesetzt]:** `ruxy_ipc::encode_line` und `decode_line` mit Größenprüfung vor dem Parsen. Die Prüfung von Zeilenende (`\n`, `\r\n`) ist getestet.

### 5.2 Handshake und Versionierung

1. Der Client sendet `hello {client, api_version, features}`.
2. Der Daemon antwortet mit `{daemon_version, api_version, capabilities}`. Die Fähigkeiten umfassen `capture_backend` (`ext`, `wlr`, `restricted`), `paste_max_stage`, `ai_enabled`, `kwin_script_active`.
3. **Kompatibilität:** Die Hauptversion muss gleich sein. Neue Felder sind additiv, unbekannte Felder werden ignoriert.
4. Abweichende Hauptversion führt zu `E_UNSUPPORTED`. Die UI bietet „Daemon neu starten“ an.

**Umsetzung [umgesetzt]:** `Hello`, `HelloResult`, `Capabilities`, `check_compatible`.

### 5.3 Gestaltungsregeln für Anfragen

- **Referenzieren statt Senden:** `item_id` und `version_id` statt des Textes. Für ungespeicherte Editor-Puffer gibt es `inline: {text, kind}`.
- **Idempotenz:** Jede Methode in `docs/api.md` kennzeichnet `idempotent`. Schreibende Methoden akzeptieren `client_op_id`, damit eine Wiederholung nach Verbindungsabbruch nichts doppelt anlegt.
- **Paginierung:** Cursor über `after_id` und `before_id`, nie Offsets.
- **Fehlerobjekt:** Siehe Spezifikation Kap. 5.1. Die JSON-RPC-Zahl ist `-32000`, der Code steht in `data.code`. **[umgesetzt]:** `Response::err` erzeugt das Objekt aus einem `RuxyError`.

### 5.4 Ereignisse und Gegendruck

- Abonnement über `events.subscribe {topics: ["item.*", "job.*", "clipboard.changed"]}`.
- Je Verbindung eine begrenzte Warteschlange mit 256 Plätzen. Läuft sie voll, werden `item.updated`-Ereignisse je `item_id` zusammengelegt. Bleibt sie voll, trennt der Daemon mit `E_OVERLOAD`. Ein langsames UI darf den Daemon nie blockieren.
- Jedes Ereignis trägt eine monotone `seq`. Das UI erkennt Lücken und lädt die Liste nach.

### 5.5 Methodengruppen

| Gruppe | Beispiele |
|---|---|
| `item.*` | `list`, `get`, `create`, `update`, `delete`, `restore`, `versions`, `set_version`, `pin`, `tag`, `move`, `copy_to_clipboard` |
| `folder.*`, `tag.*`, `collection.*` | CRUD, `run` |
| `action.*`, `chips.*`, `job.*` | `list`, `describe`, `preview`, `run`, `chips.suggest`, `cancel` |
| `pipeline.*`, `template.*` | `validate`, `dry_run`, `run`, `render`, `lint` |
| `stack.*`, `slot.*`, `paste.*` | `push`, `compile`, `slot.paste`, `paste.run`, `paste.capabilities` |
| `search.*`, `stats.*`, `tokens.*` | `query`, `suggest`, `item`, `scope`, `count` |
| `daemon.*`, `config.*`, `backup.*`, `ui.*` | `status`, `pause`, `quit`, `get`, `set`, `run`, `toggle` |

---

## 6. Engine im Detail

### 6.1 Datentypen [umgesetzt]

```rust
// ruxy-core
pub struct Doc { pub text: String, pub kind: Kind, pub lang: Option<String> }

// ruxy-actions
pub enum Input  { One(Doc), Many(Vec<Doc>) }
pub enum Output { One(Doc), Many(Vec<Doc>), Text(String) }
pub struct Preview { pub text: String, pub truncated: bool,
                     pub input_chars: usize, pub output_chars: usize, pub output_items: usize }
```

Die Vorschau ist im Standard eine Ausführung ohne Speicherwirkung, gekürzt auf `max_preview_chars`. Der Vertrag `Action` steht in `crates/ruxy-actions/src/action.rs`.

### 6.2 Bearbeitungsstrategien

| Bereich | Strategie | Grund |
|---|---|---|
| Plain-Text, Zeilen | Zeilen und Segmente als Slices, keine Mehrfachkopien | Speicher und Zeit (NFR-PERF-005) |
| Markdown | Parser liefert **Quelltext-Offsets**, Änderungen als Edits auf dem Quelltext | Original bleibt erhalten (Gesamtspezifikation im Archiv, Kap. 7.3) |
| Codeblöcke | vor jeder Textoperation als **geschützte Bereiche** markiert (FR-ENG-008) | verhindert Zerschneiden |
| TOML | `toml_edit`, erhält Kommentare und Reihenfolge (FR-ENG-007) | verlustarm |
| YAML | textbasiert (Zeilen und Einrückung), Parser nur zur Validierung | serde-Crates erhalten keine Kommentare (Umsetzungsplan im Archiv, K-14) |
| XML | `quick-xml`, Ereignisstrom, Serialisierung nur bei Bedarf | Formattreue |
| Große Texte | `Cow<str>` und Slices, im UI `ropey` | R-UI1 |

### 6.3 Chip-System (`ruxy-text`)

**Ziel:** Alle Kandidaten in einem Durchlauf, ≤ 30 ms bei 100 KB, ≤ 200 ms bei 1 MB im Hintergrund.

1. **Segmentierung** nach UAX #29 mit erhaltenen Byte-Offsets. **[umgesetzt]:** `ruxy_text::words`.
2. **Zählung** über `HashMap`, Schlüssel normalisiert (Kleinschreibung, sofern nicht case-sensitiv). **[umgesetzt]:** `frequent_words`.
3. **Typen:** `word`, `identifier`, `number`, `uppercase`, `proper_noun`, `filler`, `phrase`. **[offen]:** nur `word` ist umgesetzt. Die übrigen folgen mit M3.
4. **Modi:** `frequent` ist umgesetzt. `distinctive` (TF-IDF gegen den Ordner), `identifier`, `phrases` und `numbers` folgen.
5. **Ausgabe:** Top-N (`max_visible`), Sortierung Anzahl absteigend, Länge absteigend, Text aufsteigend. **[umgesetzt]:** Sortierung und Schnitt sind getestet. Der Cache je `(version_id, mode, params_hash)` folgt.
6. **Filter und Regler:** reine Nachbearbeitung der Liste.

**Kreuztausch [umgesetzt]:** `ruxy_text::swap_words` tauscht in **einem** Durchlauf über die Wörter. Zwischen den Wörtern bleibt jeder Byte erhalten. Zweimal angewandt ergibt den Ausgangstext. Ein Platzhalter ist nicht nötig.

### 6.4 Zerlegen, Kombinieren, Statistik

- **Zerlegen:** Jedes Ergebnis trägt `provenance` (Quelle und Offsetbereich). Gemischte Inhalte werden in Ströme getrennt, etwa URLs und Resttext. Schnittmarken sind Offsets (`split.at {offsets}`).
- **Kombinieren:** `merge.join` (Trennzeichen, Nummerierung), `merge.zip` (zeilenweise abwechselnd), `merge.dedupe` (zeilen- oder absatzbasiert).
- **Statistik [umgesetzt]:** `ruxy_text::stats` liefert Zeichen, Wörter, Zeilen, Lesezeit und Sprechzeit in einem Durchlauf. Die Token-Schätzung liefert `ruxy-tokens` (Kap. 6.5). Offen sind Satzlänge, Lesbarkeitsindex, unsichtbare Zeichen und gemischte Zeilenenden.

### 6.5 Token-Abstraktion (`ruxy-tokens`, M3)

`TokenCounter` ist ein Trait mit Profilen (`gpt`, `claude`, `gemini`, `llama`, `generic`). Exakt nur dort, wo ein offener Tokenizer existiert. Sonst Schätzer mit Profilfaktor. **Jede Anzeige trägt „≈“** (FR-STA-020). Der Tokenizer lädt lazy und gibt sich im Leerlauf wieder frei.

**[umgesetzt, Schätzer]:** `EstimateCounter` schätzt je Profil mit einem Durchlauf. Ein Wortlauf (Buchstaben, Ziffern, `_`) kostet `ceil(Bytes / Bytes-je-Token)`, mindestens 1. Jedes sonstige sichtbare Zeichen und jeder Zeilenumbruch kostet 1. Die Faktoren stehen in `Profile::bytes_per_token_milli` (Richtwerte, nicht gemessen). `TokenCount` trägt `exact`, `display()` setzt „≈“ vor jeden nicht exakten Wert. Ein exaktes Offline-Verfahren gibt es noch nicht, daher ist kein Profil exakt. `Budget` liefert die Ampel (Ok, Warn ab 80 %, Over), `chunk_by_tokens` teilt an Zeilengrenzen ohne Verlust. **[offen]:** Anbindung an `Ctx` und lazy geladene exakte Tokenizer.

### 6.5a Erkennung und Secret-Scan (`ruxy-detect`, M2)

**[umgesetzt]:** `detect` liefert `Kind` und bei Code die Sprache (FR-CAP-009). Die Reihenfolge ist Diff, JSON (geprüft mit `serde_json`), XML, URL-Liste, Pfad, Markdown (Zaun oder Tabelle), Log (inklusive Stacktraces), TOML, YAML, Tabelle, danach Code gegen Markdown nach Zeilenpunkten, sonst Text. `Image` und `Files` kommen nie aus dem Text, sondern aus den MIME-Typen der Erfassung.

`scan` (FR-SEC-001) meldet Byte-Bereiche ohne reguläre Ausdrücke in linearer Zeit: PEM-Private-Keys, JWT, API-Schlüssel mit Präfix, `.env`-Zeilen, Passwortzuweisungen, IBAN (Modulo 97), Kreditkarten (Luhn) und Tokens mit hoher Entropie (`ScanConfig`, Standard 4,0 Bit und 24 Zeichen). Funde sind sortiert und überlappungsfrei, frühere Arten haben Vorrang. `mask` ersetzt Funde durch `[maskiert:<typ>]`. Fehlalarme und Auslassungen bleiben möglich (R-S2). Der Korpus in `ruxy-testkit` sichert beides ab.

### 6.6 Bekannte Abweichungen zum Plan

- Der Plan (Kap. 4.3) sieht im `Ctx` auch `tokens: &dyn TokenCounter` und `rng` vor. Beides fehlt noch. Es kommt mit `ruxy-tokens` (M3) und mit der ersten Aktion, die Zufall braucht.
- Der Trait `Action` hat noch keine Methode `chips`. Sie folgt mit M3, zusammen mit `chips.suggest`.

---

## 7. UI-Architektur (`ruxy-ui`, M4)

### 7.1 Grundprinzip: Modell, Update, Effekte

egui ist Immediate-Mode. Damit die UI testbar bleibt, trennt `ruxy-ui` Zustand, Logik und Zeichnen:

```
 View (zeichnet Modell) ──Msg──▶ update(&mut Model, Msg) ──▶ Vec<Cmd>   (reine Funktion)
        ▲                                                       │
        └───── Msg (Antworten, Ereignisse) ◀── Effekt-Runner (IPC-Thread) ◀┘
```

- **Modell:** reine Daten, kein egui-Typ, kein IPC-Handle.
- **View:** `fn view_xyz(ui: &mut Ui, m: &Model, out: &mut Vec<Msg>)`. Zeichnet und sammelt Nachrichten. Ändert das Modell nicht.
- **Update:** reine Funktion, ohne Fenster testbar.
- **Effekte:** Ein Thread führt IPC-Aufrufe aus und liefert Antworten als Nachrichten zurück, danach `ctx.request_repaint()`.
- **Tests:** `update` als Unit-Test, Ansichten mit `egui_kittest` (Headless und Snapshot).

### 7.2 Fenster

| Fenster | Layout | Phase |
|---|---|---|
| Popup | Suchfeld (sofort fokussiert, FR-UI-015), Liste, Vorschau, Aktionsleiste. Enter fügt ein, Esc schließt. | 1 |
| Hauptfenster | Ordnerbaum, Elementliste, Editor und Vorschau, Inspektor | 1 |
| Befehlspalette | Fuzzy über Aktionen, Ordner, Vorlagen, Einstellungen (`Ctrl+K`) | 1 |
| Dialoge | Ersetzen, Zerlegen, Kombinieren mit Parameterformular, Chip-Zeile, Live-Vorschau | 1 |
| Stapel, Pipeline-Editor | | 2 |

Parameterformulare entstehen aus dem `ParamSchema`. Eine neue Aktion erscheint ohne UI-Code samt Chips, Vorschau und Bestätigung.

### 7.3 Eigene Widgets

| Widget | Zweck |
|---|---|
| `ChipBar` | Chips mit Zähler, Filter, Ziehen und Ablegen |
| `BadgeBar` | Zähler-Abzeichen (E-Mails, IBAN, URLs) |
| `TextView` | `TextEdit` mit Virtualisierung, bei Bedarf eigener Puffer auf `ropey` |
| `DiffView` | Zeilen- und Wort-Diff, verschobene Blöcke |
| `VersionSlider` | Zeitschieberegler der Mikro-Historie |
| `TokenBudgetBar` | Budget-Ampel mit „≈“ |

### 7.4 Querschnitt

- **Tastatur zuerst:** Jede Funktion ist per Tastatur erreichbar, Kürzel sind konfigurierbar (FR-UI-001). Die Fokusreihenfolge ist Teil der Tests.
- **Theming:** Hell und Dunkel nach dem KDE-Farbschema (FR-UI-004), über das Portal-Attribut `color-scheme` **[Schluss]**.
- **i18n:** Fluent-Dateien für de und en. Fehlende Glyphen gelten in Tests als Fehler.
- **Schriften:** Das Feature `default_fonts` von eframe ist ausdrücklich zu aktivieren.
- **Sensible Inhalte:** Vorschau maskiert, Anzeige nur auf Aktion (FR-UI-010).
- **Eigene Kopien:** `Ctrl+C` im Editor erzeugt eine normale Auswahl, die der Daemon wie jede andere erfasst.

---

## 8. Sicherheitsarchitektur

### 8.1 Vertrauensgrenzen und Gegenmaßnahmen

| Grenze | Bedrohung | Maßnahme |
|---|---|---|
| Quell-App zu Daemon | übergroße oder bösartige Angebote | Größen- und Zeitlimits, nur gewünschte MIME-Typen lesen, Lese-Timeout 2 s, begrenzte Kanäle |
| Zwischenablage zu Speicher | Passwörter landen im Verlauf | Passwort-Gate, Secret-Scanner, flüchtige Einträge, App-Ausschlussliste |
| Prozess zu Socket | fremde Prozesse | Socket 0600, `SO_PEERCRED` |
| MCP-Agent zu Daten | Abfluss, Prompt-Injection über Inhalte | Standard nur `agent_ctx`, Bestätigung für alles andere, Rate- und Größenlimits, Audit. **Inhalte sind Daten, nie Anweisungen.** |
| Import zu Daemon | manipulierte Dateien | Pfad- und Größenlimits, Validierung vor dem Schreiben |
| Daten zu Festplatte | Diebstahl des Geräts | Festplattenverschlüsselung vorausgesetzt (ADR-014), Dateirechte, Tresor in Phase 3 |
| Aktionen zu Netz | ungewollter Abfluss | keine Netzfunktion in Aktionen (FR-ACT-008). Ausnahme `ai.*` nur mit aktiviertem Plugin, mit Protokoll. |

### 8.2 Weitere Festlegungen

- Keine Telemetrie, kein automatischer Netzzugriff. Netzfunktionen sind einzeln aktivierbar und sichtbar (Konzept Kap. 11).
- Audit-Log (`audit_log`) für MCP-Zugriffe, Tresor, Export und Freigaben.
- Logs ohne Inhalte, nur IDs, Größen und Fehlercodes. Maskierung für `sensitive`-Elemente auch in Fehlermeldungen.
- Pause: stoppt die Erfassung für eine einstellbare Zeit, sichtbar im Tray.
- Sicheres Löschen (`secure_delete`) nur für Tresor-Zeilen (FR-DAT-009).
- **Umsetzung [umgesetzt]:** Der Speicher verbietet keine Bedrohung allein. Die Schichtprüfung verhindert aber, dass reine Crates auf Datei, Netz, Uhr oder Zufall zugreifen (`cargo xtask check-forbidden-apis`).

---

## 9. Konfiguration

**Schichten, niedrig nach hoch:** eingebaute Defaults, `/etc/xdg/ruxy/config.toml` (optional), `~/.config/ruxy/config.toml`, Umgebungsvariablen `RUXY_*`, Laufzeitänderung über `config.set`, die in die Nutzerdatei schreibt.

| Prinzip | Umsetzung |
|---|---|
| Typisiert | `serde`-Strukturen. Unbekannte Schlüssel erzeugen eine Warnung. |
| Validiert | Wertebereiche und Abhängigkeiten (z. B. `paste.max_stage`), Fehler feldgenau |
| Hot-Reload | `config.get`, `config.set` und Dateiänderung (`notify`, Phase 2). Änderungen an der Erfassung wirken beim nächsten Angebot. |
| Kommentare | Schreiben über `toml_edit` |
| Dokumentiert | `docs/config.md` wird aus dem Schema erzeugt (Roadmap, Kap. 12 der Spezifikation) |
| Inhalte als Dateien | Pipelines (YAML) und Vorlagen (Markdown mit Frontmatter) sind git-fähig. Die Datenbank hält einen Index. |

---

## 10. Resilienz und Beobachtbarkeit

### 10.1 Fehler nach Art

| Fehler | Reaktion | Sichtbar |
|---|---|---|
| Compositor-Neustart oder Wayland-Abbruch | Wiederverbinden mit Backoff, Zustand `Connecting` | Tray „getrennt“ |
| Lesen einer Repräsentation scheitert oder läuft ab | Angebot verwerfen, Auswahl des Nutzers unverändert | Log |
| DB gesperrt oder Schreibfehler | Wiederholung (`busy_timeout`), danach Fehler an Erfassung, Inhalt bleibt in der Zwischenablage | Benachrichtigung |
| DB beschädigt | Start-Prüfung, Wiederherstellung aus Backup mit Rückfrage | Dialog |
| Aktion schlägt fehl | Element unverändert (atomar, FR-ENG-009) | Fehlermeldung mit Feld |
| Text über Inline-Grenze | `E_UNSUPPORTED`, bis Blob-Ablage steht | Benachrichtigung |
| UI-Prozess stürzt ab | Daemon unberührt, nächster `toggle` startet neu | keine |
| Daemon stürzt ab | Neustart über Autostart oder `ruxy toggle`, Inhalte liegen in der DB | Tray fehlt kurz |
| KWin-Skript oder Portal fehlt | Rückfall (Paste-Stufe, `source_app` leer) | einmalige Meldung, `ruxy doctor` |

### 10.2 Beobachtbarkeit

- `tracing` mit Zielen je Komponente (`capture`, `ingest`, `store`, `engine`, `ipc`, `platform`), Ebenen über Konfiguration, Dateirotation.
- `daemon.status` liefert Zustände, Warteschlangenlängen, Jobs, DB-Größe, RSS und Laufzeit.
- `ruxy doctor` prüft Sitzungstyp, Protokolle, Klipper, Portale, KWin-Skript, Socket und Datenbank und gibt je Befund eine Handlungsanweisung.
- Metriken bleiben lokal.

---

## 11. Erweiterbarkeit

| Erweiterungspunkt | Mechanismus | Phase |
|---|---|---|
| Eigene Aktionen | Eintrag in `builtin_actions()` (kompiliert) | 1 |
| Aktionen aus Konfiguration | Pipelines und Filter-Sets in YAML | 2 |
| Chip-Provider | Trait `ChipProvider` hinter Feature-Flag | 2 |
| Skripte | `rhai` oder `mlua` hinter Sandbox-Grenzen | 4 |
| Plugins | WASM (`wasmtime`) über IPC-Typen | 4 |
| KI-Anbindung | Plugin `ai.*`, lokales Modell oder API, Standard aus (ADR-008) | 3 |
| Weitere Backends | `ClipboardBackend` (X11), `PasteBackend` | 4 |

Die stabilen Grenzen sind das **Aktions-ID-Schema**, die **IPC-API-Version** und die **Schema-Version** der Datenbank. Alles dahinter darf sich frei ändern.

---

## 12. Teststrategie

### 12.1 Nahtstellen und Test-Doppel

| Nahtstelle | Test-Doppel | Geprüft wird |
|---|---|---|
| `ClipboardBackend` | `MockBackend` mit skriptierten Ereignisfolgen | Race-Bedingungen, Echo-Schutz, Ping-Pong, Passwort-Gate, Wiederverbinden |
| `PasteBackend`, `FocusSource`, `Notifier` | Null- oder Fake-Adapter | Rückfallkette, `source_app`-Regeln |
| `Clock` | `FixedClock` in `ruxy-core` | Zeitsteuerung, Dedup-Fenster, Papierkorb |
| `TokenCounter` | Fake mit festen Faktoren | Budget- und Chunk-Logik (M3) |
| Speicher | `:memory:`-SQLite mit echten Migrationen | Schema, FTS-Konsistenz, Dedup, Suche, Grenzen |
| IPC | Server im Prozess und echter Client | Verträge, Fehlerobjekte, Gegendruck |
| UI | `update()` als reine Funktion, `egui_kittest` | Dialogabläufe, Fokus, Snapshots |
| Gesamtsystem | Daemon und CLI gegen simulierten Wayland-Server | Abnahmen 1 bis 6 (ohne Plasma) |
| Realplattform | `docs/platform-tests.md` (manuell) | Shortcuts, Fokus, libei, Tray, Klipper-Koexistenz |

### 12.2 Architektur-Fitness-Tests

1. Schichtenregeln (`cargo xtask check-deps`). **[umgesetzt]**
2. `ruxy-ui` darf nur `ruxy-core`, `ruxy-text` und `ruxy-ipc` verwenden. **[umgesetzt]**
3. `ruxy-text` und `ruxy-actions` enthalten keine Zeit-, Datei-, Netz- oder Zufalls-APIs (`cargo xtask check-forbidden-apis`). **[umgesetzt]**
4. Jede registrierte Aktion hat Tabellentest, Golden-File und i18n-Schlüssel. **[teilweise]:** Tabellentests und die Eindeutigkeit der IDs sind umgesetzt. Golden-Files und i18n folgen.
5. Jede IPC-Methode steht in `docs/api.md`. Die Erzeugung (`gen-docs --check`) ist Roadmap.

---

## 13. Schichten und Abhängigkeiten

### 13.1 Regel

Ein Crate darf nur von Crates **gleicher oder niedrigerer Schicht** abhängen. Die Prüfung ist automatisch (`cargo xtask check-deps`). Die Schichttabelle steht in `xtask/src/main.rs`. Neue Crates müssen dort eingetragen werden.

### 13.2 Zuordnung

| Schicht | Crate | Zweck | Stand |
|---|---|---|---|
| E0 | `ruxy-core` | IDs, `Kind`, `Doc`, Fehlercodes, `Limits`, `Clock`, `CancelToken` | **umgesetzt** |
| E1 | `ruxy-text` | Wörter, Statistik, Chips, Kreuztausch. Ohne Ein- und Ausgabe. | **umgesetzt** |
| E1 | `ruxy-actions` | Trait, Parameter, Registry, Vorschau, `split.lines`, `replace.swap` | **umgesetzt** (Teil) |
| E1 | `ruxy-tokens` | Token-Schätzer mit Profilen, Budget, Chunking | **umgesetzt** (Schätzer) |
| E1 | `ruxy-detect` | Inhaltstyp, Sprache, Secret-Scanner | **umgesetzt** |
| E1 | `ruxy-template` | Minimalvorlagen: Parser, Renderer, Platzhalter-Check | **umgesetzt** (Phase 1) |
| E1 | `ruxy-pipeline` | Pipelines | Platzhalter (Phase 2) |
| E2 | `ruxy-store` | Schema, Migrationen, Erfassung von Text, Suche, `quick_check` | **umgesetzt** (Teil) |
| E2 | `ruxy-capture`, `ruxy-platform` | Wayland, Tray, Portale, KWin | Platzhalter (M2, M5) |
| E3 | `ruxy-ipc` | Nachrichten, NDJSON, Handshake | **umgesetzt** (Typen) |
| E4 | `ruxyd` | Daemon. Bisher `--version` und `--check`. | **teilweise** |
| E4 | `ruxy-cli` (Binary `ruxy`) | `--version`, `actions`, `doctor` | **teilweise** |
| E4 | `ruxy-ui` | GUI, nur Platzhalter bis Gate S4 | Platzhalter (M4) |
| Hilfs | `ruxy-testkit` | Korpus, Test-Doppel, nur als Dev-Abhängigkeit | **umgesetzt** (Teil) |
| Hilfs | `xtask` | Automatisierung, Prüfungen | **umgesetzt** |

### 13.3 Warum `ruxy-capture` auf `wayland-client` statt `wl-clipboard-rs`

Der Daemon muss die Auswahl mit allen MIME-Typen besitzen, lazy ausliefern und jede `send`-Anfrage sehen (ADR-016, Magazin). Das ist mit einer Komfort-Crate nicht sauber steuerbar **[Schluss]**. `wl-clipboard-rs` bleibt Referenz im Spike und für `ruxy doctor`.

### 13.4 Ports und Adapter

Traits gibt es nur an den Rändern zur nichtdeterministischen Welt (ADR-013): Wayland, Portale, Fokus, Benachrichtigung, Uhr, Zufall. Der Speicher wird **nicht** hinter einem Repository-Trait versteckt. Er wird mit `:memory:` getestet, damit echte SQL-Semantik geprüft wird.

---

## 14. Umsetzungsstand dieses Commits

| Bereich | Stand |
|---|---|
| Workspace, Lints, Toolchain-Pin, Schichtenprüfung | umgesetzt |
| `ruxy-core` | umgesetzt, getestet |
| `ruxy-text` | Segmentierung, Statistik, Chips (Modus `frequent`), Kreuztausch. getestet. |
| `ruxy-store` | Schema 0001, Migrationen, Erfassung von Text, Dedup, Suche, Lesen, Prüfung. getestet. |
| `ruxy-ipc` | Nachrichtentypen, Rahmung, Handshake. getestet. |
| `ruxy-actions` | Trait, Parameter, Registry, Vorschau, zwei Aktionen. getestet. |
| `ruxy-tokens` | Schätzer, Profile, Budget, Chunking. getestet. |
| `ruxy-detect` | Inhaltstyp, Sprache, Secret-Scanner, Korpustests. getestet. |
| `ruxy-template` | Parser, Renderer, Escape, Platzhalter-Check. getestet. |
| `ruxy-testkit` | `FakeTokenCounter`, Korpora für Erkennung und Scanner. getestet. |
| `ruxyd`, `ruxy`, `ruxy-ui` | Start- und Prüfbefehle, Platzhalter |
| Platzhalter-Crates | `ruxy-capture`, `ruxy-platform`, `ruxy-pipeline` |
| Spikes S0 bis S7 | offen, siehe `spikes/README.md` |

Die nächsten Schritte stehen in der Spezifikation, Kap. 12.
