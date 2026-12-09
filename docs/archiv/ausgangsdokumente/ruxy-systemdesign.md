# ruxy: Systemdesign

**Version:** 1.0 (Ergänzung zu `ruxy-architektur-und-umsetzungsplan.md`)
**Stand:** 09.12.2026
**Geltung:** Dieses Dokument konkretisiert Kap. 3 bis 5 des Architekturplans. Bei Widerspruch gilt der Architekturplan (ADR-Register), danach dieses Dokument, danach die Gesamtspezifikation.

**Kennzeichnung:** **[belegt]** durch Repo-Dokumente gestützt · **[Schluss]** meine Folgerung · **[offen]** im Spike zu messen

---

## 1. Sichten auf das System

### 1.1 Kontext (Ebene 1)

```
                      ┌──────────────────────────────┐
   Mensch ───Tastatur─▶│  KDE Plasma / KWin (Wayland) │◀── Anwendungen (Quellen/Ziele)
                      └───────┬───────────┬──────────┘
          Befehlsshortcut     │           │ data-control (Zwischenablage)
          (KGlobalAccel)      │           │ Portale (RemoteDesktop/libei)
                              ▼           ▼
                      ┌──────────────────────────────┐        ┌──────────────────┐
   Shell, Skripte ───▶│            ruxy              │◀──────▶│ Dateisystem      │
   Coding-Agenten ───▶│  (Daemon + UI + CLI + MCP)   │        │ (DB, Blobs, TOML)│
   (CLI, MCP)         └───┬──────────┬───────────┬───┘        └──────────────────┘
                          │          │           │
                 Notifications   Tray (SNI)   Secret Service / KWallet
                 (D-Bus)         (D-Bus)      (Schlüssel, Ph 3)
```

**Externe Schnittstellen und ihr Vertrauensstatus**

| Gegenstelle | Protokoll | Vertrauen |
|---|---|---|
| Quell-Anwendungen | Wayland data-control, MIME-Angebote | **nicht vertrauenswürdig** (Inhalt, Größe, MIME-Liste) |
| KWin | Wayland, D-Bus (KWin-Skript) | vertrauenswürdig, aber Verfügbarkeit nicht garantiert |
| Portale | D-Bus (`ashpd`) | vertrauenswürdig, Nutzerfreigabe nötig |
| CLI, UI | Unix-Socket, gleiche UID | vertrauenswürdig (Peer-Credentials) |
| MCP-Clients (Agenten) | stdio/Socket über `ruxy-mcp` | **nicht vertrauenswürdig** (Rechtesystem, Limits) |
| Dateisystem | POSIX | Nutzerverzeichnisse vertrauenswürdig, importierte Dateien nicht |

### 1.2 Container (Ebene 2)

| Container | Art | Lebensdauer | Zuständigkeit | RAM-Budget [Ziel] |
|---|---|---|---|---|
| `ruxyd` | Prozess, Dauerläufer | Sitzung | Erfassung, Besitz der Auswahl, Speicher, Engine, IPC, Plattform | ≤ 30 MiB RSS (NFR-PERF-001) |
| `ruxy-ui` | Prozess, bei Bedarf | Sekunden bis Minuten | Anzeige und Bedienung, **keine** Datenhaltung | ≤ 150 MiB nach 1 min (Spec 12.4) |
| `ruxy` (CLI) | Prozess, kurz | Millisekunden | Shortcut-Einstieg, Skripting, Pipe-Integration | vernachlässigbar |
| `ruxy-mcp` | Modus von `ruxyd` oder eigener Prozess | optional | Agenten-Schnittstelle | im Daemon-Budget |
| `ruxy-focus` | KWin-Skript (JS) | Sitzung | meldet Fokuswechsel per D-Bus | in KWin |
| SQLite-Datei | Datei | dauerhaft | Quelle der Wahrheit (ADR-002) | – |

### 1.3 Laufzeitsicht: Wer startet wen

```
Login ──XDG-Autostart──▶ ruxyd ──startet──▶ (Tray, Capture, IPC-Server)
Shortcut ──▶ ruxy toggle ──IPC──▶ ruxyd ──spawn/Signal──▶ ruxy-ui
                  │
                  └── Daemon nicht erreichbar? Exit 3 (FR-CLI-001) oder Autostart-Versuch
```

`ruxy toggle` ist der **einzige** zeitkritische Pfad der Bedienung (Ziel: Popup ≤ 200 ms, NFR-PERF-004). Alles andere ist Hintergrundarbeit.

### 1.4 Verteilungssicht (Dateien auf dem Zielsystem)

| Pfad | Inhalt | Rechte |
|---|---|---|
| `/usr/bin/ruxyd`, `/usr/bin/ruxy`, `/usr/bin/ruxy-ui` | Binaries | root |
| `/usr/share/applications/org.ruxy.Ui.desktop` | Anwendungseintrag (Voraussetzung für KWin-Freigaben, Spike 3.5) | root |
| `/etc/xdg/autostart/org.ruxy.Daemon.desktop` | Autostart | root |
| `/usr/share/ruxy/kwin-script/ruxy-focus/` | KWin-Skript | root |
| `$XDG_RUNTIME_DIR/ruxy/ruxy.sock` | IPC-Socket | Verzeichnis 0700, Socket 0600 |
| `~/.local/share/ruxy/ruxy.db` (+ `-wal`, `-shm`) | Datenbank | 0600 |
| `~/.local/share/ruxy/blobs/ab/<sha256>` | große Repräsentationen | 0600 |
| `~/.local/share/ruxy/backups/` | Sicherungen | 0700 |
| `~/.config/ruxy/config.toml` | Konfiguration | 0600 |
| `~/.config/ruxy/pipelines/*.yaml`, `templates/*.md` | Nutzerinhalte, git-fähig | 0644 |
| `~/.local/state/ruxy/log/` | Logs (rotierend) | 0700 |

---

## 2. Komponentenentwurf des Daemons

Jede Komponente hat: **Verantwortung · Zustand · Eingänge/Ausgänge · Invarianten · Fehlerverhalten.**

### 2.1 `Capture` (Thread `T-wayland`, Crate `ruxy-capture`)

- **Verantwortung:** Wayland-Verbindung, Wahl des Protokolls, Empfang von Auswahl-Angeboten, Besitz der Auswahl, Bedienen fremder Leser.
- **Zustand:** Zustandsautomat (Kap. 3.1), aktuelles eigenes `OwnedSelection` (Repräsentationen im Speicher, Hash, Marke).
- **Eingang:** Wayland-Ereignisse, `CaptureCmd` über Kanal (Eventfd weckt die Schleife).
- **Ausgang:** `CaptureEvent` in einen **begrenzten Kanal** (Kapazität 256, FR-ARC-010).
- **Invarianten:**
  1. Es existiert höchstens **eine** eigene aktive `data_source`.
  2. Jede eigene Quelle trägt `application/x-ruxy-origin` (ADR-017). Ein Angebot mit dieser Marke wird **nie** als neues Element erfasst.
  3. Schreiben an fremde Leser blockiert die Wayland-Schleife nie: Daten werden über nicht blockierende Dateideskriptoren oder einen kleinen Schreib-Pool ausgeliefert (Zeitlimit je Leser 2 s) **[Schluss]**.
  4. Scheitert das Lesen einer Repräsentation, wird die Auswahl des Nutzers **nicht** überschrieben (Spec 13.2, Schritt 7).
- **Fehlerverhalten:** Verbindungsabbruch → `Disconnected`, exponentieller Backoff (250 ms bis 10 s), Zustand `Connecting`. Fehlt jedes Protokoll → Zustand `Restricted` (Tray-Warnung, Log, weiter ohne Erfassung).

### 2.2 `Ingest` (Thread `T-ingest`, Teil von `ruxyd`)

Verarbeitet jedes `Selection(Offer)` als **abbrechbaren Auftrag**. Trifft während des Lesens ein neues Angebot ein, wird der laufende Auftrag verworfen (Race aus Spec 13.2).

```
Offer ─▶ 1 MIME-Liste prüfen ─▶ 2 Passwort-Gate ─▶ 3 Repräsentationen lesen (Timeout 2 s je Typ, Limits)
      ─▶ 4 classify (Typ, Sprache) ─▶ 5 Secret-Scan ─▶ 6 normalize ─▶ 7 dedup
      ─▶ 8 own_selection (aus Speicher) ─▶ 9 persist (Store-Schreibauftrag) ─▶ 10 rules (Ph 2) ─▶ 11 emit
```

| Stufe | Entscheidung | Ergebnis |
|---|---|---|
| 2 Passwort-Gate | `x-kde-passwordManagerHint` = `secret` | verwerfen **oder** flüchtig (`expires_at` ≤ 60 s) **und** Quelle behält Besitz (ADR-016) |
| 3 Lesen | Größenlimit Text 5 MiB, Bild 10 MiB (FR-CAP-007) | überschritten: protokollieren, ignorieren oder kürzen laut Config |
| 5 Secret-Scan | Muster/Entropie | `item.sensitive = 1`, Vorschau maskiert (FR-UI-010) |
| 7 dedup | gleicher `content_hash` im Fenster (10 min) | nur `last_used_at`/`use_count` erhöhen, **kein** neues Element |
| 8 own_selection | alle gelesenen MIME-Typen + Marke | `CaptureCmd::Own` |

Reihenfolge 8 vor 9 ist ADR-016 (Besitz zuerst). Falls 9 scheitert, bleibt der Inhalt dennoch in der Zwischenablage verfügbar, und der Fehler wird gemeldet.

### 2.3 `Store` (Thread `T-store` + Lese-Pool, Crate `ruxy-store`)

- **Schreibpfad:** Genau ein Schreib-Thread besitzt die schreibende `rusqlite::Connection` (WAL). Aufträge sind `enum WriteCmd` mit `oneshot`-Antwort.
- **Lesepfad:** 2 bis 4 schreibgeschützte Verbindungen aus einem kleinen Pool, WAL erlaubt parallele Leser.
- **Transaktionsgrenze:** Ein fachlicher Vorgang = eine Transaktion (z. B. „neue Version anlegen“ = `version` + `representation` + `item.current_version` + FTS-Pflege + `provenance` + `audit_log`).
- **Outbox-Prinzip:** Events (`item.updated` usw.) werden **nach** erfolgreichem Commit erzeugt, nie davor. So sieht kein Subscriber einen Zustand, der später zurückgerollt wird.
- **Blob-Verwaltung:** Inline bis 256 KiB, darüber Datei per Hash (D-1, D-2). Schreibreihenfolge: Datei atomar (`tmp` + `rename`), dann Transaktion. Verwaiste Blobs räumt ein GC-Lauf (refcount = 0, Alter > 24 h).
- **Retention:** Papierkorb 30 Tage (FR-DAT-007), Versionsgrenze 50 mit explizitem Squash (D-9), Elementgrenze/Alter konfigurierbar, geplante Läufe im Leerlauf.
- **Backup:** `VACUUM INTO` oder SQLite-Backup-API in `backups/`, vor jeder Migration und täglich (rotierend, 7 Stück) **[Schluss]**.
- **Start-Prüfung:** `PRAGMA quick_check`, bei Fehler Wiederherstellung aus letztem Backup mit Rückfrage (NFR-REL-003).

### 2.4 `Engine` (Crate `ruxy-actions`, Ausführung in `T-jobs`)

- **Zustandslos.** Eingang: `Doc`/`Vec<Doc>`, `Params`, `Ctx`. Ausgang: `Output`. Kein Zugriff auf Store, Netz, Uhr oder Zufall außerhalb von `Ctx` (FR-ACT-008, FR-ENG-004).
- **Ausführungsmodell:** `action.preview` läuft synchron im IPC-Worker (≤ 100 000 Zeichen Vorschau). `action.run` auf Texten > 256 KiB oder bei Batch läuft als **Job** mit `job_id`, Fortschritt (`job.progress`), Abbruch (`job.cancel`).
- **Commit-Schritt (im Daemon, nicht in der Aktion):** Der Daemon schreibt das `Output` gemäß Ausgabeziel (neues Element, neue Version, Zwischenablage, Einfügen; FR-ACT-002). Die Aktion selbst kennt das Ziel nicht.

### 2.5 `Ipc` (Thread `T-ipc`, Crate `ruxy-ipc` + Server im Daemon)

Siehe Kap. 5.

### 2.6 `Platform` (Thread `T-bus`, Crate `ruxy-platform`)

| Teil | Mechanismus | Degradation bei Ausfall |
|---|---|---|
| Tray | StatusNotifierItem (`ksni`) | kein Tray, Bedienung über Shortcut/CLI |
| Benachrichtigungen | freedesktop (`notify-rust` oder `zbus`) | nur Log |
| Fokus-Info | KWin-Skript → D-Bus `FocusChanged` | `source_app` leer, App-Regeln inaktiv |
| Paste | `PasteBackend`: Stufe 0 (Benachrichtigung), 1 (libei), 2 (uinput) | automatischer Rückfall, einmalige Meldung |
| Klipper-Wächter | D-Bus-Namensabfrage beim Start | Warnung mit Anleitung (FR-PER-004) |

Alle Teile liegen hinter Traits (ADR-013) und haben einen `Null`-Adapter. Der Daemon startet **immer**, auch wenn Plattformteile fehlen; `ruxy doctor` zeigt den Zustand.

### 2.7 `Jobs`, `Scheduler`, `Config`

- **Jobs:** `rayon`-Pool, Größe `max(1, N-2)` (FR-ARC-013). Jeder Job hat `CancelToken`, Laufzeitlimit 30 s (FR-ENG-005) und meldet Fortschritt als Prozent oder Elementzähler.
- **Scheduler:** ein Timer-Thread (oder `T-bus`-Zeitgeber) für Ablauf flüchtiger Elemente, zeitgesteuertes Entpinnen, Backup, Papierkorb-Leerung, Blob-GC. **Ein** Timer, nicht je Aufgabe.
- **Config:** Kap. 9.

---

## 3. Zustandsautomaten

### 3.1 Capture

```
        ┌────────────┐  verbunden   ┌───────┐  Protokoll gefunden  ┌───────┐
 Start ▶│ Connecting │─────────────▶│ Probe │─────────────────────▶│ Ready │◀─────────┐
        └─────▲──────┘              └───┬───┘                      └───┬───┘          │
              │ Backoff                 │ keines                       │ Angebot      │ fertig/verworfen
              │                         ▼                              ▼              │
        ┌─────┴──────┐             ┌───────────┐                 ┌──────────┐         │
        │Disconnected│             │ Restricted│                 │ Reading  │─────────┤
        └────────────┘             └───────────┘                 └────┬─────┘         │
              ▲                                                       │ gelesen       │
              │ Verbindungsabbruch (aus jedem Zustand)                ▼               │
              │                                                  ┌──────────┐         │
              └──────────────────────────────────────────────────│ Owning   │─────────┘
                                                                 └──────────┘
        Querachse: Paused (Pausenmodus) unterdrückt Reading, Besitz bleibt erhalten
```

| Übergang | Regel |
|---|---|
| `Ready → Reading` | Angebot ohne eigene Marke, nicht pausiert |
| `Reading → Reading` | neues Angebot: aktuelles Lesen **abbrechen**, neu starten |
| `Reading → Owning` | alle gewünschten Repräsentationen gelesen, `set_selection` ausgeführt |
| `Owning → Ready` | `Cancelled` (jemand anderes besitzt jetzt die Auswahl) |
| `* → Paused` | `ruxy pause` oder Tray; **ruhende** Erfassung, bereits besessene Auswahl wird weiter bedient |
| Ping-Pong | ≥ 3 Eigenwechsel in 2 s: eigene Schreibaktivität drosseln, Warnung (Spec 13.3) |

### 3.2 Daemon-Lebenszyklus

`Init` (Config, DB-Prüfung, Migration) → `Starting` (Threads, Socket) → `Running` → `Draining` (SIGTERM: laufende Schreibvorgänge beenden, Zwischenablage-Inhalt sichern, Socket schließen; FR-ARC-005) → `Stopped`. Zielzeit bis `Running`: ≤ 500 ms (NFR-PERF-008).

**Single-Instance:** Beim Start wird versucht, den Socket zu `connect`en. Antwortet jemand, beendet sich der neue Prozess mit Hinweis. Ist die Socket-Datei **verwaist**, wird sie entfernt und neu gebunden. Ein `flock` auf `ruxy.lock` verhindert den Wettlauf zweier gleichzeitiger Starts.

### 3.3 UI-Lebenszyklus

`NotRunning` → (`ui.toggle`) → `Spawning` → `Visible` → (Esc/Fokusverlust/Auswahl) → `Closing` → `NotRunning`.
Optional `Warm` (Fenster vorhanden, unsichtbar): Nur bei Messbedarf aus S4c, da das Verbergen unter Wayland fraglich ist **[offen, R-UI4]**.

**Fokus-Übergabe [Schluss, S3/S4c]:** KWin blockiert Fokus für Fenster, die ein nicht fokussierter Prozess öffnet. Ein von KGlobalAccel gestarteter Befehl erhält typischerweise ein `XDG_ACTIVATION_TOKEN` in der Umgebung. Der Pfad lautet: CLI liest Token → sendet es mit `ui.toggle` an den Daemon → Daemon startet `ruxy-ui` mit dem Token in der Umgebung → eframe/winit nutzt ihn beim ersten Fenster. Die egui-Referenz beschreibt dafür `request_activation_token`/`take_activation_token` **[belegt, Rust-API]**, das Verhalten auf KWin 6.3 ist zu messen.

### 3.4 Einfüge-Magazin (Paste-Queue)

```
 Idle ──load(items)──▶ Armed(n, Index 0) ──Selection gesetzt auf Chunk 0
   ▲                        │
   │                        │ Trigger: (a) SourceSend{text}  (b) ruxy paste-next
   │                        ▼
   │                  Advancing: Index+1, nächste Auswahl setzen
   │                        │
   └──── Index == n ◀───────┘   (leer oder Abbruch per Esc/ruxy stack clear)
```

- **Trigger (a)** nutzt, dass der Daemon die Auswahl besitzt und jede Leseanfrage sieht. Gegenmaßnahmen gegen Fremdleser: Debounce (≈ 300 ms), nur Text-MIME zählt, kurze Sperre nach dem Setzen **[offen, S5b, R-S1]**.
- **Trigger (b)** ist der robuste Rückfall: Shortcut `ruxy paste-next` setzt den nächsten Chunk (und mit Paste-Stufe 1 sendet `Ctrl+V`).
- Zustand wird im Speicher gehalten und im Stapel (`stack_entry`) persistiert, damit ein Daemon-Neustart die Serie nicht verliert.

---

## 4. Wichtige Abläufe (Sequenzen)

### 4.1 Kopieren

```
App ──set_selection──▶ KWin ──offer──▶ ruxyd.Capture
Capture ──CaptureEvent::Selection──▶ Ingest
Ingest: Passwort-Gate → lesen → classify → secret_scan → dedup
Ingest ──CaptureCmd::Own(Selection+Marke)──▶ Capture   (Besitz zuerst)
Ingest ──WriteCmd::AddItem──▶ Store ──commit──▶ Ingest
Ingest ──Event item.added──▶ IPC ──▶ Subscriber (UI, falls offen; Tray-Zähler)
```

### 4.2 Popup öffnen und einfügen

```
Taste Meta+V ─KGlobalAccel─▶ `ruxy toggle` (CLI, gibt XDG_ACTIVATION_TOKEN weiter)
CLI ──ui.toggle {token}──▶ ruxyd ──spawn ruxy-ui (Env: Token, Socket-Pfad)
ruxy-ui ──handshake──▶ ruxyd           (api_version, Fähigkeiten)
ruxy-ui ──item.list {folder:inbox, limit:50}──▶ ruxyd ──▶ Liste
Nutzer tippt ──search.query──▶ ruxyd (FTS5, ≤ 50 ms)
Enter ──paste.run {item, mode, stage}──▶ ruxyd:
    Stufe 0: Auswahl setzen + Benachrichtigung
    Stufe 1: Auswahl setzen + libei Ctrl+V (Zielprofil aus source_app)
ruxy-ui schließt sich (Closing)
```

### 4.3 Aktion mit Vorschau und Undo

```
UI ──action.describe {id}──▶ Schema (Parameterfelder, Chips)
UI ──action.preview {item, version, params}──▶ Engine (synchron, ≤ 100 000 Z.)
    ◀── Preview { diff, counters: Zeichen/Zeilen/Token(≈), einsparung, warnungen }
Nutzer bestätigt (lossy erzwingt Bestätigung, FR-ACT-004)
UI ──action.run {item, params, target:new_version}──▶ ruxyd
ruxyd: Engine.run (Job bei großen Eingaben) → Commit (Version n+1, provenance, audit)
ruxyd ──Event item.updated {item, version}──▶ UI zeigt Toast „Rückgängig“ (8 s)
Rückgängig: UI ──item.set_version {item, version:n}──▶ ruxyd   (neue Version zeigt auf alten Inhalt, nichts wird gelöscht)
```

**Wichtig:** Undo erzeugt keine Zerstörung. `current_version` wird umgesetzt (ADR-009), die ältere Version bleibt in der Historie.

### 4.4 Ersetzen mit Chips

```
Nutzer öffnet „Ersetzen“ ──action.describe {replace}──▶ Schema mit ChipSource je Feld
UI ──chips.suggest {item, version, field:"find", modes}──▶ Engine.chips
     ◀── [Chip{text, count, kind, positions?}] sortiert nach count, dann Länge
Klick auf Chip     → Feld „Suchen“ = Chip.text, Treffer im Editor hervorgehoben (lokal, aus Offsets)
Ziehen Chip A→B    → Kreuztausch: params {swap:[A,B]} → preview → run
Häufigkeitsregler  → Filter min_count; Markierung aller Chips über Schwellwert
```

Offsets für die Hervorhebung liefert `ruxy-text` lokal im UI (reine Funktion, E1), damit Tippen ohne IPC-Umweg reagiert. Der **Inhalt** der Ersetzung läuft immer über die Engine im Daemon.

### 4.5 Pipeline

```
ruxy run terminal-to-prompt --dry-run
  ruxyd: pipeline.load → validate (unbekannte action-ID/Parameter sofort, FR-PIP-024)
  für jedes Element (Target): Schritt 1..n sequenziell, when-Bedingungen auswerten
  Split-Schritt (Output::Many): Folgeschritte laufen je Teilstück (foreach) oder reduce: merge.join
  Trockenlauf: Zwischenergebnisse (Zähler, Diff je Schritt), kein Commit
  Lauf: je Element eigene Transaktion (FR-ENG-010), on_error: stop|skip
  Gesamt-Undo: Lauf erzeugt einen `run_id`; alle Versionen des Laufs lassen sich gemeinsam zurücksetzen
```

### 4.6 Anonymisieren und Zurückübersetzen (Ph 2)

```
Quelle ─red.apply {kinds:[name, iban, ip, apikey], session}─▶ Engine
  Detektoren (ruxy-detect) → Treffer → konsistente Platzhalter (Person A, Person B, IBAN-1 …)
  Zuordnung Platzhalter ↔ Original wird verschlüsselt in `redaction_map` abgelegt (session_id)
Ergebnis (nur Platzhalter) ──▶ Zwischenablage ──▶ externes LLM
Antwort ──red.restore {session}──▶ ersetzt Platzhalter durch Originale (längste zuerst, Wortgrenzen)
```

Schlüsselverwaltung: Ph 2 mit lokalem Schlüssel in `~/.config/ruxy/` (0600) oder Secret Service, Ph 3 mit Tresor (ADR-014). **Das Original verlässt den Rechner nie.**

### 4.7 MCP-Zugriff (Ph 3)

```
Agent ─tools/call clip_search {query}─▶ ruxy-mcp
ruxy-mcp: Rechteprüfung pro Ordner/Operation (Default nur agent_ctx lesbar)
   erlaubt  → IPC-Aufruf an ruxyd, Antwort gekürzt auf Limits, audit_log
   unerlaubt/sensitiv → UI-Bestätigung (Benachrichtigung mit Freigabe/Ablehnen, Zeitlimit) oder Fehler E_PERMISSION
```

---

## 5. IPC-Design

### 5.1 Transport und Rahmung [Spec 11.1 bestätigt]

| Eigenschaft | Festlegung |
|---|---|
| Socket | `$XDG_RUNTIME_DIR/ruxy/ruxy.sock`, Verzeichnis 0700, Socket 0600 |
| Authentifizierung | `SO_PEERCRED`: nur gleiche UID |
| Format | JSON-RPC 2.0, **eine Nachricht pro Zeile** (NDJSON), UTF-8 |
| Größe | Nachricht ≤ 16 MiB, größere Daten über `blob.read`/`blob.write` in Chunks ≤ 1 MiB |
| Nebenläufigkeit | je Verbindung ein Lese- und ein Schreib-Thread, Aufträge laufen im Worker-Pool |

### 5.2 Handshake und Versionierung

1. Client sendet `hello {client:"ruxy-ui", api_version:1, features:[…]}`.
2. Server antwortet `{daemon_version, api_version, capabilities}`. Capabilities enthalten u. a. `capture_backend` (`ext`/`wlr`/`restricted`), `paste_max_stage`, `ai_enabled`, `kwin_script_active`.
3. **Kompatibilität:** gleiche `api_version`-Hauptzahl ist verpflichtend, neue Felder sind additiv (unbekannte Felder werden ignoriert).
4. Unterschiedliche Hauptversion → Fehler `E_UNSUPPORTED`, UI zeigt „Daemon neu starten“.

### 5.3 Anfragen: Gestaltungsregeln

- **Referenzieren statt Senden:** Wo möglich werden `item_id` + `version_id` übergeben, nicht der Text. Für **ungespeicherte Editor-Puffer** gibt es `inline: {text, kind}`.
- **Idempotenz:** Jede Methode in `docs/api.md` kennzeichnet `idempotent: true/false` (FR-API-001). Schreibende Methoden akzeptieren optional `client_op_id`; wiederholte Aufrufe mit gleicher ID liefern das erste Ergebnis (Schutz bei Wiederholung nach Verbindungsabbruch).
- **Paginierung:** `item.list` nutzt Cursor (`after_id`/`before_id`, `limit`), nie Offsets.
- **Fehlerobjekt:** `{code, message, data:{field?, line?, hint?}}` (FR-API-004), `code` aus Spec 7.2.

### 5.4 Ereignisse und Backpressure

- Subscribe: `events.subscribe {topics:["item.*","job.*","clipboard.changed"]}`.
- **Je Verbindung begrenzte Warteschlange (256).** Läuft sie voll, werden `item.updated`-Ereignisse **zusammengelegt** (letzter Stand je `item_id`); bleibt sie voll, trennt der Daemon die Verbindung (`E_OVERLOAD`). Ein langsames UI darf den Daemon nie blockieren.
- **Reihenfolge:** Ereignisse tragen eine monotone `seq`. Das UI erkennt Lücken und lädt die betroffene Liste nach.

### 5.5 Methodengruppen (Kurzform, vollständig in generierter `docs/api.md`)

| Gruppe | Beispiele |
|---|---|
| `item.*` | `list`, `get`, `create`, `update`, `delete`, `restore`, `versions`, `set_version`, `pin`, `tag`, `move`, `copy_to_clipboard` |
| `folder.*`, `tag.*`, `collection.*` | CRUD, `run` |
| `action.*`, `chips.*` | `list`, `describe`, `preview`, `run`, `chips.suggest`, `job.cancel` |
| `pipeline.*`, `template.*` | `validate`, `dry_run`, `run`, `render`, `lint` |
| `stack.*`, `slot.*`, `paste.*` | `push`, `compile`, `slot.paste`, `paste.run`, `paste.capabilities` |
| `search.*`, `stats.*`, `tokens.*` | `query`, `suggest`, `item`, `scope`, `count` |
| `daemon.*`, `config.*`, `backup.*`, `ui.*` | `status`, `pause`, `quit`, `get`, `set`, `run`, `toggle` |

---

## 6. Engine-Design im Detail

### 6.1 Datentypen

```rust
pub struct Doc { pub text: String, pub kind: Kind, pub lang: Option<Lang>, pub meta: DocMeta }
pub enum Input  { One(Doc), Many(Vec<Doc>) }
pub enum Output { One(Doc), Many(Vec<Doc>), Text(String) }

pub struct Preview {
    pub result: PreviewBody,            // Text (gekürzt) oder Liste
    pub diff: Option<DiffSummary>,      // hinzugefügt/entfernt/verschoben
    pub counters: Counters,             // chars, lines, tokens≈, Differenz
    pub warnings: Vec<Warning>,         // z. B. „Kommentare gehen verloren“ (lossy)
}
```

### 6.2 Bearbeitungsarten (Strategien)

| Bereich | Strategie | Begründung |
|---|---|---|
| Plain-Text, Zeilen | Zeilen- und Segment-Slices, keine Mehrfachkopien | Speicher/Zeit (NFR-PERF-005) |
| Markdown | Parser liefert **Quelltext-Offsets**; Änderungen werden als Edits auf dem Quelltext angewandt | Original bleibt erhalten (Spec 7.3) |
| Codeblöcke | werden vor jeder Textoperation als **geschützte Bereiche** markiert (FR-ENG-008) | verhindert Zerschneiden |
| TOML | `toml_edit` (erhält Kommentare/Reihenfolge) | FR-ENG-007 |
| YAML | textbasiert (Zeile/Einrückung), Parser nur zur Validierung | K-14 |
| XML | `quick-xml` Ereignisstrom, Re-Serialisierung nur bei Bedarf | Formattreue |
| Große Texte | `Cow<str>` und Slices; bei interaktiver Bearbeitung `ropey` im UI | R-UI1 |

### 6.3 Chip-System (`ruxy-text`)

**Ziel:** In einem Durchlauf alle Kandidaten mit Zahlen liefern (≤ 30 ms bei 100 KB, ≤ 200 ms bei 1 MB im Hintergrund).

1. **Segmentierung:** Wörter nach UAX #29 (`unicode-segmentation`), Offsets bleiben erhalten.
2. **Zähler:** `HashMap<&str, Stat>` über Slices (keine Kopien); Schlüssel normalisiert (Groß-/Kleinschreibung nach Modus).
3. **Typen** je Token: `word`, `identifier` (snake/camel/kebab zerlegbar), `number`, `uppercase`, `proper_noun` (heuristisch: Großbuchstabe nicht am Satzanfang), `filler` (Stoppwortliste), `phrase` (2 bis 3 Wörter, Mindesthäufigkeit).
4. **Modi:** `frequent` (Häufigkeit), `distinctive` (TF-IDF gegen aktuellen Ordner, sonst Verlauf; offene Frage 2 der Originalspezifikation), `identifier`, `phrases`, `numbers`.
5. **Ausgabe:** Top-N (`max_visible`), Sortierung `count desc, len desc, text asc`; Cache je `(version_id, mode, params_hash)`.
6. **Filter und Regler:** reine Nachbearbeitung der Kandidatenliste; der Wiederholungsregler markiert Chips mit `count > schwelle`.

**Kreuztausch ohne Platzhalter:** Statt zweier aufeinanderfolgender Ersetzungen (die kollidieren) wird **ein** Durchlauf über den Text gemacht. Ein kombiniertes Muster aus beiden Begriffen (längster zuerst, mit Wortgrenzen) ersetzt jeden Treffer anhand einer Zuordnung `{A→B, B→A}`. Dadurch ist die Operation atomar, idempotent im Sinne zweier Anwendungen (zweimal = Ausgangszustand) und braucht keinen temporären Marker.

### 6.4 Zerlegen, Kombinieren, Statistik (Kernideen)

- **Zerlegen:** Jede Zerlegung liefert `Vec<Doc>` samt `provenance` (Quelle, Offsetbereich). Gemischte Inhalte werden in **Ströme** getrennt (URLs, Resttext), jeder Strom ist ein eigenes Element. Visuelle Schnittmarken sind Offsets, die das UI sendet (`split.at {offsets}`).
- **Kombinieren:** `merge.join` (Trennzeichen, Nummerierung), `merge.zip` (zeilenweise abwechselnd, Längenabgleich konfigurierbar), `merge.dedupe` (zeilen-/absatzbasiert über `similar`).
- **Statistik:** Einmal-Scan liefert Zeichen, Wörter, Zeilen, Lesezeit, Sprechzeit, Token (≈), mittlere Satzlänge, Lesbarkeitsindex (sprachabhängig), unsichtbare Zeichen (Zero-Width, BOM), gemischte Zeilenenden, überflüssige Leerzeichen. Ergebnis wird in `version.tokens_json` bzw. einem Stats-Cache abgelegt.

### 6.5 Token-Abstraktion

`TokenCounter` ist ein Trait mit Profilen (`gpt`, `claude`, `gemini`, `llama`, `generic`). Exakt nur dort, wo ein offener Tokenizer existiert; sonst Schätzer mit Profilfaktor. **Jede Anzeige trägt „≈“** (FR-STA-020). Der Tokenizer wird **lazy** geladen (RAM) und im Leerlauf wieder freigegeben.

---

## 7. UI-Architektur (`ruxy-ui`)

### 7.1 Grundprinzip: Modell-Update-Effekte

egui ist Immediate-Mode. Damit die UI testbar bleibt, trennt `ruxy-ui` **Zustand, Logik und Zeichnen**:

```
            ┌──────────────┐   Msg    ┌────────────────────────┐
 egui View ─▶│  Messages    │─────────▶│ update(&mut Model, Msg) │──▶ Vec<Cmd>
 (zeichnet   └──────────────┘          │ reine Funktion, testbar │        │
  Model)                               └────────────────────────┘        ▼
        ▲                                                         Effects-Runner
        │ Msg (Antworten, Events)                                 (IPC-Client-Thread)
        └─────────────────────────────────────────────────────────── Ergebnis als Msg
```

- **Model:** reine Daten (Listen, Auswahl, Dialogzustand, Eingabefelder, Vorschau-Ergebnisse). Kein egui-Typ, kein IPC-Handle.
- **View:** Funktionen `fn view_xyz(ui: &mut Ui, m: &Model, out: &mut Vec<Msg>)`. Sie zeichnen und **sammeln Nachrichten**, sie ändern das Modell nicht direkt.
- **Update:** reine Funktion `update(model, msg) -> Vec<Cmd>`, in Tests ohne Fenster aufrufbar.
- **Effects:** ein Thread führt `Cmd` (IPC-Aufrufe) aus und liefert Antworten als `Msg` zurück; danach `ctx.request_repaint()`.
- **Tests:** `update` per Unit-Test, Ansichten per `egui_kittest` (Headless/Snapshot) **[belegt: in egui-Referenz Kap. 9.3 beschrieben]**.

### 7.2 Fensterstruktur

| Fenster | Layout | Phase |
|---|---|---|
| **Popup** | Suchfeld (sofort Fokus, FR-UI-015), Liste, Vorschau, Aktionsleiste; `Enter` einfügen, `Esc` schließen | 1 |
| **Hauptfenster** | Ordnerbaum · Elementliste · Editor/Vorschau + Inspector | 1 |
| **Befehlspalette** | Fuzzy über Aktionen, Ordner, Vorlagen, Einstellungen (`Ctrl+K`) | 1 |
| **Dialoge** (Ersetzen, Zerlegen, Kombinieren) | Parameterformular aus `ParamSchema`, Chip-Zeile, Live-Vorschau | 1 |
| Stapel-Panel, Pipeline-Editor | | 2 |

**Parameterformulare werden aus dem Schema erzeugt**, nicht je Aktion von Hand gebaut. Dadurch erscheint eine neue Aktion ohne UI-Code (Chips, Vorschau, Bestätigung inklusive).

### 7.3 Eigene Widgets (Wiederverwendung, Tests)

| Widget | Zweck |
|---|---|
| `ChipBar` | Chips mit Zähler, Filter, Ziehen/Ablegen, Tastaturhinweise |
| `BadgeBar` | Zähler-Abzeichen (E-Mails, IBAN, URLs …) |
| `TextView` (Ph 1: `TextEdit` + Virtualisierung, bei Bedarf eigener Puffer auf `ropey`) | Anzeige/Bearbeitung großer Texte |
| `DiffView` | Zeilen-/Wort-Diff, verschobene Blöcke |
| `VersionSlider` | Zeitschieberegler Mikro-Historie |
| `TokenBudgetBar` | Budget-Ampel, „≈“ |

### 7.4 Querschnitt

- **Tastatur zuerst:** Alle Funktionen per Tastatur, Shortcuts konfigurierbar (FR-UI-001). Fokusreihenfolge ist Teil der Tests.
- **Theming:** Hell/Dunkel nach KDE-Farbschema (FR-UI-004). Ablesen über D-Bus/Portal-Einstellung (`color-scheme`) **[Schluss]**.
- **i18n:** Fluent-Dateien de/en, alle Texte extern (FR-UI-005). Fehlende Glyphen werden in Tests als Fehler behandelt (egui_kittest-Standard seit 0.37).
- **Schriften:** `eframe`-Feature `default_fonts` ausdrücklich aktivieren (seit 0.37 nicht mehr implizit) **[belegt]**.
- **Sensible Inhalte:** Vorschau maskiert, Anzeige nur auf Aktion (FR-UI-010).
- **Zwischenablage im UI-Prozess:** Eigene Kopieren-Aktionen (z. B. `Ctrl+C` im Editor) erzeugen eine normale Auswahl, die der Daemon wie jede andere erfasst. Das ist erwünscht und braucht keinen Sonderweg.

---

## 8. Sicherheitsarchitektur

### 8.1 Vertrauensgrenzen und Bedrohungen

| Grenze | Bedrohung | Maßnahme |
|---|---|---|
| Quell-App → Daemon | übergroße oder bösartige Angebote, MIME-Flut | Größen-/Zeit-Limits, nur gewünschte MIME-Typen lesen, Lese-Timeout 2 s, begrenzte Kanäle |
| Zwischenablage → Speicher | Passwörter und Schlüssel landen im Verlauf | Passwort-MIME-Gate, Secret-Scanner, flüchtige Einträge, App-Ausschlussliste |
| Prozess → Socket | fremde Prozesse sprechen den Daemon an | Socket 0600, `SO_PEERCRED`, nur gleiche UID |
| MCP-Agent → Daten | Datenabfluss, Prompt-Injection über Inhalte | Default nur `agent_ctx`, Bestätigung für alles andere, Rate-/Größenlimits, Audit, **Inhalte sind Daten, nie Anweisungen** |
| Import → Daemon | manipulierte Dateien | Pfadlimits, Größenlimits, Validierung vor Schreiben |
| Daten → Festplatte | Diebstahl des Geräts | Annahme Festplattenverschlüsselung (ADR-014), Dateirechte, Tresor in Ph 3 |
| Aktionen → Netz | unbeabsichtigter Abfluss | **keine** Netzfunktion in Aktionen (FR-ACT-008); Ausnahme `ai.*` nur bei aktiviertem Plugin, Verbindungsprotokoll |

### 8.2 Weitere Festlegungen

- **Keine Telemetrie, kein automatischer Netzwerkzugriff.** Netzwerkfunktionen sind einzeln aktivierbar und in den Einstellungen sichtbar (Konzept Kap. 11).
- **Audit-Log** für sicherheitsrelevante Vorgänge: MCP-Zugriffe, Tresor, Export, Freigaben (Tabelle `audit_log`).
- **Logging:** keine Inhalte in Logs, nur IDs, Größen, Fehlercodes. Maskierung für `sensitive`-Elemente auch in Fehlermeldungen.
- **Sperrmodus/Pause:** pausiert die Erfassung für einstellbare Zeit, sichtbar im Tray.
- **Secure Delete:** `secure_delete` nur für Tresor-Zeilen (FR-DAT-009), nicht global (Performance).

---

## 9. Konfigurationsarchitektur

**Schichten (niedrig → hoch):** eingebaute Defaults → `/etc/xdg/ruxy/config.toml` (optional) → `~/.config/ruxy/config.toml` → Umgebungsvariablen `RUXY_*` → Laufzeit-Änderung über `config.set` (wird in die Nutzerdatei geschrieben).

| Prinzip | Umsetzung |
|---|---|
| Typisiert | `serde`-Strukturen, unbekannte Schlüssel erzeugen Warnung (kein Abbruch) |
| Validiert | beim Laden: Wertebereiche, Abhängigkeiten (z. B. `paste.max_stage`), Fehler feldgenau |
| Hot-Reload | `config.get/set` und Dateiänderung (`notify`, Phase 2); Änderungen an Capture-Parametern wirken ab dem nächsten Angebot |
| Erhalt von Kommentaren | Schreiben über `toml_edit`, damit Nutzerkommentare bleiben |
| Dokumentiert | `docs/config.md` wird aus dem Schema **generiert** (`xtask gen-docs`) |
| Inhalte als Dateien | Pipelines (`.yaml`), Vorlagen (`.md` mit Frontmatter) liegen als Dateien und sind git-fähig; die DB hält einen Index/Cache |

---

## 10. Resilienz und Beobachtbarkeit

### 10.1 Fehlerbehandlung nach Fehlerart

| Fehler | Reaktion | Sichtbar für Nutzer |
|---|---|---|
| Compositor-Neustart / Wayland-Abbruch | Reconnect mit Backoff, Zustand `Connecting` | Tray-Symbol „getrennt“ |
| Lesen einer Repräsentation scheitert/Timeout | Angebot verwerfen, Nutzer-Auswahl **nicht** anfassen | Log, kein Popup |
| DB gesperrt/Schreibfehler | Wiederholung (`busy_timeout`), danach Fehler an Ingest; Inhalt bleibt in der Zwischenablage | Benachrichtigung |
| DB beschädigt | Start-Check, Wiederherstellung aus Backup mit Rückfrage | Dialog |
| Aktion schlägt fehl | Element unverändert (atomar, FR-ENG-009) | Fehlermeldung mit Feld/Zeile |
| UI-Prozess stürzt ab | Daemon unberührt; nächster `toggle` startet neu | keine |
| Daemon stürzt ab | Autostart/Neustart per `ruxy toggle`, Zwischenablage-Inhalt liegt in der DB | Tray fehlt kurz |
| Portal/KWin-Skript fehlt | automatischer Rückfall (Paste-Stufe, `source_app` leer) | einmalige Meldung, `ruxy doctor` |

### 10.2 Beobachtbarkeit

- `tracing` mit Zielen je Komponente (`capture`, `ingest`, `store`, `engine`, `ipc`, `platform`), Ebenen per Config, Datei-Rotation.
- `daemon.status` liefert: Zustände (Capture, Backend), Warteschlangenlängen, Jobs, DB-Größe, RSS, Uptime.
- `ruxy doctor` prüft Sitzungstyp, Protokolle, Klipper, Portale, KWin-Skript, Socket, DB (Spec 13.9) und gibt eine **Handlungsanweisung** je Befund aus.
- Metriken bleiben lokal (Zähler im Speicher, abrufbar über `daemon.status`), nichts verlässt den Rechner.

### 10.3 Ressourcenbudget (Gesamtbild)

| Ressource | Maßnahme |
|---|---|
| RAM Daemon ≤ 30 MiB | keine großen Caches, lazy Tokenizer, Blobs auf Platte, Warteschlangen begrenzt |
| CPU Leerlauf < 0,5 % | ereignisgesteuert (Wayland-Schleife, Eventfd), ein Timer, kein Polling |
| Startzeit ≤ 500 ms | DB-Check schnell (`quick_check`), spätes Laden von Tokenizern und Plattformteilen |
| Latenz Popup ≤ 200 ms | Daemon bereit, UI-Start schlank (`glow`), Listen aus Cache |
| Speicherplatz | zstd, Blob-Dedup, Retention, Versions-Squash |

---

## 11. Erweiterbarkeit

| Erweiterungspunkt | Mechanismus | Phase |
|---|---|---|
| Eigene Aktionen | zusätzliche Einträge in `builtin_actions()` (kompiliert) | 1 |
| Aktionen aus Konfiguration | Pipelines/Filter-Sets in YAML | 2 |
| Eigene Chip-Provider | Trait `ChipProvider` hinter Feature-Flag | 2 |
| Skripte | `rhai` oder `mlua` hinter Sandbox-Limits | 4 |
| Plugins | WASM (`wasmtime`), eigene Schnittstelle über IPC-Typen | 4 |
| KI-Anbindung | Plugin `ai.*`, lokales Modell oder API, Default aus (ADR-008) | 3 |
| Weitere Backends | `ClipboardBackend` (z. B. X11), `PasteBackend` | 4 |

Die stabilen Grenzen sind: **Aktions-ID-Schema**, **IPC-API-Version**, **DB-Schema-Version**. Alles dahinter darf sich frei ändern.

---

## 12. Teststrategie entlang der Architektur

| Seam (Nahtstelle) | Test-Doppel | Geprüft wird |
|---|---|---|
| `ClipboardBackend` | `MockBackend` (skriptierte Ereignisfolgen) | Race-Conditions, Echo-Schutz, Ping-Pong, Passwort-Gate, Reconnect |
| `PasteBackend`, `FocusSource`, `Notifier` | Null/Fake-Adapter | Rückfallkette, `source_app`-Regeln |
| `Clock`, `RngCore` | feste Uhr, fester Seed | Zeitsteuerung, `random`-Aktionen deterministisch |
| `TokenCounter` | Fake mit festen Faktoren | Budget-/Chunk-Logik |
| Store | `:memory:`-SQLite, echte Migrationen | Schema, FTS-Konsistenz, Undo, Retention |
| IPC | In-Process-Server + echter Client | API-Verträge, Fehlerobjekte, Backpressure |
| UI | `update()` als reine Funktion, `egui_kittest` | Dialogabläufe, Fokus, Snapshots |
| Gesamtsystem | Daemon + CLI gegen simulierten Wayland-Server | Abnahmeszenarien 1 bis 6 des MVP (ohne Plasma) |
| Realplattform | `docs/platform-tests.md` (manuell) | Shortcuts, Fokus, libei, Tray, Klipper-Koexistenz |

**Architektur-Fitness-Tests** (automatisch, CI):
1. Abhängigkeitsrichtung der Ebenen (`xtask check-deps`).
2. `ruxy-ui` importiert weder `rusqlite` noch `ruxy-store`.
3. `ruxy-actions` und `ruxy-text` enthalten keine Netz-/Datei-/Zeit-APIs (Lint-Liste verbotener Pfade).
4. Jede registrierte Aktion hat Tabellentest, Golden-File und i18n-Schlüssel.
5. Jede IPC-Methode ist in `docs/api.md` dokumentiert (generiert, Drift = Fehler).

---

## 13. Offene Designfragen (nach Priorität)

| Nr. | Frage | Entscheidung durch |
|---|---|---|
| DQ-1 | On-Demand-Start des UI schnell genug, oder ist ein Warm-Modus nötig? | S4a/S4c |
| DQ-2 | Eigenes Editor-Widget oder reicht egui-`TextEdit` mit Virtualisierung? | S4b |
| DQ-3 | Magazin über `SourceSend` zuverlässig genug (Fremdleser)? | S5b |
| DQ-4 | Schreiben an fremde Leser: nicht blockierende FDs oder kleiner Schreib-Pool? | S1 |
| DQ-5 | Wird das `XDG_ACTIVATION_TOKEN` bei Shortcut-Start tatsächlich geliefert und vom UI genutzt? | S3/S4 |
| DQ-6 | Soll `ruxy-mcp` in `ruxyd` laufen oder als eigener Prozess (Isolation, aber mehr RAM)? | vor Ph 3 |
| DQ-7 | Mikro-Historie: bei 50 Versionen je Element reicht Voll-Blob mit Dedup, oder werden Deltas nötig? | M6-Messung |
| DQ-8 | Stoppwortlisten de/en und eigene Projektwortliste (Chip-Ausschluss) | vor M3 |
