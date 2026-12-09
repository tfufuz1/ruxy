# ClipForge: Gesamtspezifikation

**Dokumentversion:** 1.0 (Entwurf zur Entwicklerfreigabe)
**Stand:** 09.12.2026
**Arbeitstitel:** ClipForge (Platzhalter, Namensänderung betrifft nur Binärnamen, Pfade, D-Bus-/Socket-Namen)
**Grundlagen:** `clipboard-manager-feature-katalog.md` (Funktionsideen), `wayland-spike-mx25-plasma-6.3.md` (Plattformrecherche)

---

## 0. Dokumentsteuerung

### 0.1 Normative Sprache
| Begriff | Bedeutung |
|---|---|
| **MUSS / DARF NICHT** | verbindlich, Abnahmekriterium |
| **SOLL / SOLL NICHT** | Standardfall, Abweichung nur mit Begründung im ADR |
| **KANN** | optional |

### 0.2 Anforderungs-IDs und Phasen
- Format: `FR-<Bereich>-<Nr>` (funktional), `NFR-<Bereich>-<Nr>` (nichtfunktional), `ADR-<Nr>` (Architekturentscheidung).
- **Phase (Ph)** gibt den Auslieferungszeitpunkt an: **0** = Spike, **1** = MVP, **2** = Power, **3** = Agenten, **4** = Kür.
- Jede Anforderung MUSS durch mindestens einen Test (Kap. 17) abgedeckt werden.

### 0.3 Lesereihenfolge für Entwickler
1. Kap. 1-3 (Ziel, Glossar, Plattform)
2. Kap. 4 (Architektur) und Kap. 13 (Wayland/KDE) sind für alle verbindlich
3. Kap. 5 (Datenmodell), Kap. 7 (Aktions-Engine), danach die jeweiligen Fachkapitel

### 0.4 Quellenstatus
Plattformaussagen (Kap. 3, 13) stützen sich auf Recherche; Punkte mit **[Spike]** sind erst nach Abschluss von Phase 0 verbindlich bestätigt.

---

## 1. Zweck und Umfang

### 1.1 Produktziel
ClipForge ist ein lokaler, ressourcenschonender Zwischenablagemanager für Linux (KDE Plasma, Wayland), der Zwischenablage-Inhalte nicht nur speichert, sondern **direkt bearbeitbar** macht: filtern, zerlegen, transformieren, kombinieren, komprimieren, strukturieren, organisieren und in Vorlagen einsetzen. Zielanwendung ist die Arbeit mit LLMs und Agenten (Prompting, Kontext-Engineering, Dokumentation) mit Schwerpunkt auf Markdown und Plain-Text.

### 1.2 Zielgruppe und Einsatz
- Einzelner Power-User (privat, produktiv), Deutsch/Englisch.
- Referenzsystem: MX Linux 25.3, Plasma 6.3.6, Frameworks 6.13, Qt 6.8.2, Wayland, Ryzen 5 3500U, 12 GiB RAM.

### 1.3 Nicht-Ziele (Version 1)
- Kein Cloud-Sync, keine Mehrbenutzerfunktion, keine Telemetrie.
- Kein vollwertiger Texteditor (nur Elementbearbeitung).
- Kein Windows-/macOS-Support, kein X11-Support als Primärziel (X11 SOLL später als Fallback über denselben Core).
- Keine eingebaute Chat-Oberfläche für LLMs. LLM-Anbindung ist optionales Plugin (Ph 3).
- Keine Garantie exakter Token-Zahlen (siehe FR-STA-020).

### 1.4 Dateiformate
- **Primär:** `txt`, `md`. **Sekundär:** `yaml`, `toml`, `xml`, `json`, `csv/tsv`. Bilder und Dateilisten werden gespeichert, aber nur eingeschränkt bearbeitet (Ph 4).

---

## 2. Glossar

| Begriff | Definition |
|---|---|
| **Element** | Kopierter oder erzeugter Inhalt mit Metadaten |
| **Version** | unveränderlicher Zustand eines Elements (Original, Ergebnis einer Aktion, manuelle Änderung) |
| **Repräsentation** | ein MIME-Typ-Datensatz einer Version (z. B. `text/plain`, `text/html`, `image/png`) |
| **Ordner** | hierarchische Struktur; Element kann in mehreren Ordnern referenziert sein |
| **Sammlung** | gespeicherte Abfrage (dynamisch) |
| **Tag** | Label, optional hierarchisch (`a/b`) oder Schlüssel-Wert (`status:entwurf`) |
| **Stapel** | temporäre, geordnete Arbeitsmenge von Elementen |
| **Slot** | feste Kurzzugriffsposition 1-9 auf ein Element |
| **Aktion** | benannte, parametrierbare Transformation (Kap. 7) |
| **Pipeline** | gespeicherte Kette von Aktionen (Kap. 8) |
| **Vorlage** | Text mit Platzhaltern (Kap. 9) |
| **Daemon** | Hintergrundprozess `clipforged` |
| **Profil (Kompaktierung/Paste)** | benannter Parametersatz für ein Zielsystem |
| **Data-Control** | Wayland-Protokollfamilie, mit der fensterlose Clients die Zwischenablage lesen/setzen |

---

## 3. Plattform und Annahmen

| ID | Annahme / Randbedingung | Status |
|---|---|---|
| PLT-01 | Wayland-Sitzung mit KWin 6.3.x. KWin bietet `zwlr_data_control_manager_v1` an; `ext_data_control_manager_v1` erst ab Plasma 6.4 | Spike S0 bestätigt |
| PLT-02 | Ab Plasma 6.5 ist wlr-Variante ggf. entfernt, ab 6.7.91 ist Data-Control eingeschränkte Schnittstelle (Freigabe über installierte `.desktop`-Datei) | Recherche, beobachten |
| PLT-03 | Klipper (Plasma-Zwischenablage-Applet) wird vom Benutzer deaktiviert, ClipForge übernimmt Persistenz | festgelegt |
| PLT-04 | Wayland erlaubt keinen globalen Zugriff auf Mausposition, Fenstertitel, Tastensimulation ohne Portal/Skript | festgelegt |
| PLT-05 | Init: MX 25 KDE hat systemd; Dual-Init möglich. Autostart über XDG-Autostart, systemd-User-Unit optional | festgelegt |
| PLT-06 | Entwicklungs- und Zielplattform: Debian 13 Basis (Rust via `rustup`, MSRV in ADR-010 definiert) | festgelegt |

**Kompatibilitätsziel:** ClipForge MUSS auf Plasma 6.3.6 laufen und SOLL ohne Codeänderung auf Plasma 6.4-6.7 weiterlaufen (Protokollwahl zur Laufzeit, siehe FR-CAP-002).

---

## 4. Architektur

### 4.1 Prozessmodell (ADR-001)

```
┌───────────────────────────────────────────────────────────────────┐
│  clipforged (Daemon, Rust, ohne GUI)                              │
│  ├─ capture    (Wayland data-control, Persistenz, Echo-Schutz)    │
│  ├─ store      (SQLite + FTS5, Versionen, Blobs)                  │
│  ├─ engine     (Aktionen, Pipelines, Vorlagen, Token-Zähler)      │
│  ├─ detect     (Inhaltstyp, Secret-Scanner)                       │
│  ├─ ipc        (Unix-Socket JSON-RPC, Events)                     │
│  ├─ platform   (Tray/SNI, Notifications, Portale, KWin-Skript-Bridge)
│  └─ mcp (opt.) (MCP-Server über Socket/stdio, Rechtesystem)       │
└───────────▲───────────────▲───────────────▲───────────────────────┘
            │               │               │
     clipforge-ui      clipforge (CLI)   KWin-Skript (D-Bus)
   (Popup/Hauptfenster, startet bei Bedarf)
```

**Begründung:** Der Daemon bleibt klein und immer aktiv; die GUI startet nur bei Bedarf und beendet sich danach (RAM-Ziel, Toolkit-Unabhängigkeit). **[Schluss aus Recherche]**

| ID | Anforderung | Ph |
|---|---|---|
| FR-ARC-001 | Daemon MUSS ohne GUI-Toolkit-Abhängigkeit laufen | 1 |
| FR-ARC-002 | UI-Prozess MUSS ausschließlich über die IPC-Schnittstelle (Kap. 11) auf Daten zugreifen, nie direkt auf die Datenbank | 1 |
| FR-ARC-003 | Alle Aktionen MÜSSEN im Daemon (Engine) ausgeführt werden, UI und CLI rufen sie nur auf | 1 |
| FR-ARC-004 | Single-Instance: ein Daemon pro Benutzersitzung, `clipforge`-Befehle starten ihn bei Bedarf (Socket-Aktivierung/Start-Skript) | 1 |
| FR-ARC-005 | Daemon MUSS beim Beenden (SIGTERM) laufende Schreibvorgänge abschließen und Zwischenablage-Inhalt in der Datenbank sichern | 1 |

### 4.2 Cargo-Workspace

| Crate | Aufgabe | Abhängigkeiten (Kandidaten) |
|---|---|---|
| `cf-core` | Datentypen, IDs (ULID), Versionierung, Fehlertypen | `ulid`, `serde`, `thiserror` |
| `cf-store` | SQLite-Zugriff, Migrationen, FTS5, Blob-Kompression | `rusqlite`, `zstd`, optional SQLCipher |
| `cf-actions` | Aktionen als Trait-Objekte, Registry, Parameterschema | `regex`, `similar`, `comrak`, `serde_yaml`, `toml_edit`, `quick-xml`, `serde_json`, `tree-sitter` |
| `cf-pipeline` | Pipeline-Parser, Ausführung, Trockenlauf | `serde`, `cf-actions` |
| `cf-template` | Vorlagen-Parser und -Renderer | eigene Implementierung |
| `cf-tokens` | Tokenzähler-Abstraktion, Modellprofile | `tiktoken-rs`, `tokenizers` |
| `cf-detect` | Inhaltstyp, Sprache, Secret-Scanner | `regex`, `whatlang` o. ä. |
| `cf-capture` | Wayland-Backend (ext/wlr), Persistenz | `wl-clipboard-rs` oder `wayland-client` + `wayland-protocols(-wlr)` |
| `cf-platform` | Tray, Notifications, Portale, KWin-Bridge | `zbus`, `ksni`, `ashpd`, `reis` |
| `cf-ipc` | JSON-RPC, Server/Client | `serde_json`, `tokio` oder eigener Poll-Loop |
| `cf-mcp` | MCP-Server (Ph 3) | `serde_json` |
| `clipforged` | Daemon-Binary | alle oben |
| `clipforge` | CLI-Binary | `clap`, `cf-ipc` |
| `clipforge-ui` | GUI-Binary (Toolkit per ADR-004) | siehe Kap. 12 |

Bibliotheksnamen sind **Kandidaten** und vor Einsatz gegen aktuelle Version und Lizenz zu prüfen (ADR-010).

### 4.3 Nebenläufigkeit

| ID | Anforderung |
|---|---|
| FR-ARC-010 | Wayland-Event-Schleife läuft in eigenem Thread; schreibt Ereignisse in einen begrenzten Kanal (Kapazität 256) |
| FR-ARC-011 | Aktionen auf Texten > 256 KiB MÜSSEN abbrechbar sein (Cancel-Token) und dürfen den IPC-Thread nicht blockieren |
| FR-ARC-012 | Datenbankzugriffe über einen einzelnen Schreib-Thread (WAL-Modus), mehrere Lese-Verbindungen |
| FR-ARC-013 | Die Engine MUSS auf mehrere Kerne skalieren, wo sinnvoll (Batch-Pipelines über `rayon`), aber maximal `N-2` Threads nutzen |

### 4.4 Architekturentscheidungen (ADR-Übersicht)

| ADR | Entscheidung | Status |
|---|---|---|
| 001 | Zwei-Prozess-Modell (Daemon + UI-on-demand) | beschlossen |
| 002 | SQLite ist **Quelle der Wahrheit**; Ordner-⇄-Dateisystem-Sync (Markdown-Dateien) ist optionaler Export/Import-Kanal (Ph 2) | beschlossen |
| 003 | IPC: JSON-RPC 2.0, newline-delimited, Unix-Socket `$XDG_RUNTIME_DIR/clipforge/clipforge.sock`, Rechte 0600 | beschlossen |
| 004 | GUI-Toolkit: Entscheidung nach Spike S4 (Kandidaten: Qt6 via `cxx-qt`, Slint) | offen |
| 005 | Capture: Doppel-Backend (ext + wlr), Laufzeitwahl | beschlossen |
| 006 | Paste-Simulation: Stufenmodell 0/1/2 (Kap. 13.5) | beschlossen |
| 007 | Shortcuts: KDE-Befehlsshortcuts → `clipforge <befehl>` als MVP; Portal GlobalShortcuts optional | beschlossen |
| 008 | KI-Funktionen als optionales Plugin, deaktiviert per Default | beschlossen |
| 009 | Versionen sind unveränderlich; Änderung erzeugt neue Version | beschlossen |
| 010 | MSRV, Lizenzprüfung aller Abhängigkeiten (`cargo deny`), Zielplattform Debian 13 | beschlossen |
| 011 | Zeitstempel UTC (ISO-8601/Unix ms), Anzeige lokal | beschlossen |
| 012 | Textkodierung intern UTF-8, Normalisierung NFC bei Speicherung optional (Config) | beschlossen |

---

## 5. Datenmodell

### 5.1 Entitäten (Überblick)

```
Item 1──n Version 1──n Representation
Item n──n Folder   (folder_item, mit Position)
Item n──n Tag      (item_tag)
Item 1──n Provenance (abgeleitet-von)
Collection (gespeicherte Abfrage), Template, Pipeline, Slot, StackEntry
AuditLog, Setting, RedactionMap
```

### 5.2 Schema (SQLite, normative Struktur)

```sql
PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;
PRAGMA user_version = 1;

CREATE TABLE item (
  id               TEXT PRIMARY KEY,           -- ULID
  title            TEXT NOT NULL DEFAULT '',
  kind             TEXT NOT NULL,              -- text|markdown|code|json|yaml|toml|xml|url|path|log|diff|table|image|files|other
  lang             TEXT,                       -- erkannte Sprache (de/en/...) oder Code-Sprache
  created_at       INTEGER NOT NULL,           -- Unix ms UTC
  updated_at       INTEGER NOT NULL,
  last_used_at     INTEGER,
  use_count        INTEGER NOT NULL DEFAULT 0,
  source_app       TEXT,                       -- resourceClass (KWin-Skript), optional
  source_title     TEXT,
  pinned           INTEGER NOT NULL DEFAULT 0,
  sensitive        INTEGER NOT NULL DEFAULT 0, -- Secret erkannt oder manuell markiert
  vault            INTEGER NOT NULL DEFAULT 0, -- im Tresor
  readonly         INTEGER NOT NULL DEFAULT 0,
  expires_at       INTEGER,                    -- Auto-Löschen (flüchtig)
  trashed_at       INTEGER,                    -- Papierkorb
  note             TEXT,
  content_hash     BLOB NOT NULL,              -- SHA-256 der aktuellen Textrepräsentation (Dedup)
  current_version  TEXT NOT NULL               -- version.id
);

CREATE TABLE version (
  id               TEXT PRIMARY KEY,           -- ULID
  item_id          TEXT NOT NULL REFERENCES item(id) ON DELETE CASCADE,
  seq              INTEGER NOT NULL,           -- 1..n je Element
  parent_id        TEXT REFERENCES version(id),
  created_at       INTEGER NOT NULL,
  created_by       TEXT NOT NULL,              -- capture|user|action:<id>|pipeline:<id>|import
  action_params    TEXT,                       -- JSON der verwendeten Parameter
  bytes_text       INTEGER NOT NULL DEFAULT 0,
  chars            INTEGER NOT NULL DEFAULT 0,
  lines            INTEGER NOT NULL DEFAULT 0,
  tokens_json      TEXT,                       -- {"profil": zahl, ...} gecacht
  UNIQUE (item_id, seq)
);

CREATE TABLE representation (
  version_id       TEXT NOT NULL REFERENCES version(id) ON DELETE CASCADE,
  mime             TEXT NOT NULL,
  codec            TEXT NOT NULL DEFAULT 'none',  -- none|zstd
  data             BLOB NOT NULL,
  is_primary       INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (version_id, mime)
);

CREATE TABLE folder (
  id TEXT PRIMARY KEY, parent_id TEXT REFERENCES folder(id) ON DELETE CASCADE,
  name TEXT NOT NULL, system_key TEXT UNIQUE,   -- inbox|pinned|stack|prompts|agent_ctx|snippets|results|trash|vault
  sort_mode TEXT NOT NULL DEFAULT 'manual', color TEXT, icon TEXT,
  name_scheme TEXT,                              -- z. B. "{date}-{kind}-{title}"
  UNIQUE (parent_id, name)
);

CREATE TABLE folder_item (
  folder_id TEXT NOT NULL REFERENCES folder(id) ON DELETE CASCADE,
  item_id   TEXT NOT NULL REFERENCES item(id) ON DELETE CASCADE,
  position  REAL NOT NULL,                       -- Gleitkomma für Einfügen dazwischen
  added_at  INTEGER NOT NULL,
  PRIMARY KEY (folder_id, item_id)
);

CREATE TABLE tag (id TEXT PRIMARY KEY, name TEXT NOT NULL UNIQUE, color TEXT);
CREATE TABLE item_tag (item_id TEXT REFERENCES item(id) ON DELETE CASCADE,
                       tag_id  TEXT REFERENCES tag(id)  ON DELETE CASCADE,
                       PRIMARY KEY (item_id, tag_id));

CREATE TABLE collection (id TEXT PRIMARY KEY, name TEXT NOT NULL, query TEXT NOT NULL, manual INTEGER NOT NULL DEFAULT 0);
CREATE TABLE collection_item (collection_id TEXT, item_id TEXT, position REAL, PRIMARY KEY (collection_id, item_id));

CREATE TABLE provenance (derived_item TEXT NOT NULL, source_item TEXT NOT NULL, via TEXT NOT NULL, at INTEGER NOT NULL);

CREATE TABLE template (id TEXT PRIMARY KEY, name TEXT NOT NULL UNIQUE, body TEXT NOT NULL, meta_json TEXT, version INTEGER NOT NULL DEFAULT 1);
CREATE TABLE pipeline (id TEXT PRIMARY KEY, name TEXT NOT NULL UNIQUE, definition TEXT NOT NULL /* YAML */, version INTEGER NOT NULL DEFAULT 1);

CREATE TABLE slot (n INTEGER PRIMARY KEY CHECK (n BETWEEN 1 AND 9), item_id TEXT REFERENCES item(id) ON DELETE SET NULL);
CREATE TABLE stack_entry (item_id TEXT NOT NULL REFERENCES item(id) ON DELETE CASCADE, position REAL NOT NULL, PRIMARY KEY (item_id));

CREATE TABLE rule (id TEXT PRIMARY KEY, name TEXT, enabled INTEGER NOT NULL DEFAULT 1, priority INTEGER NOT NULL DEFAULT 100,
                   trigger TEXT NOT NULL,   -- on_capture|schedule|manual
                   condition_json TEXT NOT NULL, action_json TEXT NOT NULL);

CREATE TABLE redaction_map (session_id TEXT NOT NULL, placeholder TEXT NOT NULL, ciphertext BLOB NOT NULL, created_at INTEGER NOT NULL,
                            PRIMARY KEY (session_id, placeholder));

CREATE TABLE audit_log (id INTEGER PRIMARY KEY AUTOINCREMENT, at INTEGER NOT NULL, actor TEXT NOT NULL, op TEXT NOT NULL, target TEXT, detail TEXT);

CREATE TABLE setting (key TEXT PRIMARY KEY, value TEXT NOT NULL);

CREATE VIRTUAL TABLE item_fts USING fts5(title, body, note, tags, content='', tokenize='unicode61 remove_diacritics 2');
CREATE INDEX idx_item_created ON item(created_at DESC);
CREATE INDEX idx_item_hash ON item(content_hash);
CREATE INDEX idx_item_state ON item(trashed_at, pinned);
```

### 5.3 Datenmodell-Regeln

| ID | Regel | Ph |
|---|---|---|
| FR-DAT-001 | Versionen sind unveränderlich. Jede Aktion/Änderung erzeugt neue Version, `item.current_version` wird umgesetzt (ADR-009) | 1 |
| FR-DAT-002 | Text > 4 KiB SOLL mit `zstd` komprimiert gespeichert werden (`codec='zstd'`) | 1 |
| FR-DAT-003 | Bilder werden unverändert gespeichert; Größenlimit konfigurierbar (Default 10 MiB) | 1 |
| FR-DAT-004 | Deduplizierung: gleicher `content_hash` innerhalb des Dedup-Fensters (Default 10 min) führt zu Aktualisierung von `last_used_at`/`use_count`, nicht zu neuem Element | 1 |
| FR-DAT-005 | Normalisierte Dedup (Whitespace/Zeilenenden) SOLL optional zuschaltbar sein | 2 |
| FR-DAT-006 | Versionsverlauf: Standard maximal 50 Versionen je Element, ältere zwischenliegende Versionen werden zusammengefasst; Original (seq=1) bleibt immer | 1 |
| FR-DAT-007 | Referenz-Löschung: Löschen eines Elements verschiebt zuerst in Papierkorb (`trashed_at`); endgültiges Löschen nach Frist (Default 30 Tage) oder manuell | 1 |
| FR-DAT-008 | Migrationen über `PRAGMA user_version`; Down-Migrationen nicht erforderlich, vor jeder Migration automatische Sicherung | 1 |
| FR-DAT-009 | `secure_delete` MUSS für als sensibel markierte Daten aktiv sein (Tresor) | 3 |
| FR-DAT-010 | Positionsfelder nutzen Gleitkommaindizes; Neuindizierung bei Präzisionsverlust | 1 |
| FR-DAT-011 | Referenzintegrität MUSS per Fremdschlüssel erzwungen werden; kein Element ohne mindestens einen Ordner (Fallback: Inbox) | 1 |

### 5.4 Standardordner (`system_key`)
`inbox` (Eingang), `pinned` (Gepinnt), `stack` (Arbeitsstapel), `prompts` (Prompts), `agent_ctx` (Agent-Kontext), `snippets` (Snippets), `results` (Ergebnisse), `trash` (Papierkorb), `vault` (Tresor). Systemordner DÜRFEN NICHT gelöscht, KÖNNEN aber umbenannt angezeigt werden.

---

## 6. Funktionale Anforderungen

Abkürzungen der Bereiche: **CAP** Erfassung, **PER** Persistenz, **ORG** Organisation, **ACT** Aktionen, **PIP** Pipelines, **TPL** Vorlagen, **SRC** Suche, **PST** Paste/Ausgabe, **STA** Statistik/Token, **LLM** LLM-/Agent-Funktionen, **SEC** Sicherheit, **UI** Oberfläche, **CLI**, **API**, **IMP/EXP**.

### 6.1 Erfassung (CAP)

| ID | Anforderung | Ph |
|---|---|---|
| FR-CAP-001 | Daemon MUSS Zwischenablage-Änderungen über Wayland-Data-Control erkennen | 1 |
| FR-CAP-002 | Protokollwahl zur Laufzeit: `ext_data_control_manager_v1` bevorzugt, sonst `zwlr_data_control_manager_v1`; fehlt beides, startet der Daemon im Modus "eingeschränkt" mit Warnung (Tray + Log) | 1 |
| FR-CAP-003 | Beim Erfassen MÜSSEN alle angebotenen MIME-Typen aufgelistet und anschließend nach Konfiguration gelesen werden (Standard: `text/plain;charset=utf-8`, `text/plain`, `text/html`, `text/uri-list`, `image/png`, `image/jpeg`) | 1 |
| FR-CAP-004 | Ist die MIME-Liste `x-kde-passwordManagerHint` (Wert `secret`) enthalten, MUSS das Element **nicht** gespeichert werden, außer Benutzer aktiviert "flüchtig speichern" (dann `expires_at` ≤ 60 s und nicht indiziert) | 1 |
| FR-CAP-005 | Erfassungsregeln pro Quell-App (sofern aus KWin-Skript bekannt): `ignore`, `store`, `store_ephemeral`, Ordner, Auto-Tags | 2 |
| FR-CAP-006 | Pausenmodus (global umschaltbar per `clipforge pause|resume`, Tray-Anzeige) | 1 |
| FR-CAP-007 | Größenlimits: Text max. 5 MiB (Default), Bild max. 10 MiB; Überschreitung MUSS protokolliert und optional ignoriert/gekürzt werden | 1 |
| FR-CAP-008 | Primary Selection getrennt konfigurierbar (Default: aus) | 2 |
| FR-CAP-009 | Inhaltstyp-Erkennung beim Erfassen (Markdown, Code+Sprache, JSON, YAML, TOML, XML, URL, Pfad, Stacktrace, Log, Diff, Tabelle, Prosa) | 1 |
| FR-CAP-010 | Auto-Bereinigungsregeln beim Erfassen (ANSI entfernen, Trailing-Whitespace, Prompt-Zeichen) konfigurierbar, Original bleibt als Version 1 erhalten | 2 |
| FR-CAP-011 | Rich-Text-zu-Markdown beim Erfassen optional (Config) | 2 |
| FR-CAP-012 | Ordner-Import (rekursiv, Glob-Filter) und Datei-Drop | 2 |
| FR-CAP-013 | Eingang per CLI/Pipe (`clipforge add`) | 1 |
| FR-CAP-014 | Mehrfach-Sammelmodus (Stapel füllt sich bei jedem Kopieren, bis beendet) | 2 |
| FR-CAP-015 | Bild-OCR (nur Bilder aus der Zwischenablage, kein Screen-Grabbing) | 4 |

### 6.2 Persistenz und Besitz der Zwischenablage (PER)

| ID | Anforderung | Ph |
|---|---|---|
| FR-PER-001 | Nach jedem Erfassen MUSS der Daemon die Auswahl **selbst neu setzen** und Anfragen anderer Clients aus seinem Speicher bedienen, damit Inhalte nach Beenden der Quell-App verfügbar bleiben | 1 |
| FR-PER-002 | Eigene `set_selection`-Aufrufe MÜSSEN als Echo erkannt werden (Marker oder Source-Handle) und dürfen kein neues Element erzeugen | 1 |
| FR-PER-003 | Beim Start MUSS der Daemon die zuletzt aktive Auswahl aus der Datenbank wieder anbieten (konfigurierbar) | 1 |
| FR-PER-004 | Beim Start MUSS erkannt werden, ob Klipper aktiv ist (D-Bus `org.kde.klipper` oder Tray-Konfiguration); falls ja, Warnung im Tray und Log, keine automatische Deaktivierung | 1 |
| FR-PER-005 | Verzögertes Rendern SOLL unterstützt werden: Große Repräsentationen werden erst bei Anfrage aus der Datenbank gelesen | 2 |
| FR-PER-006 | Eigene Repräsentation MUSS den Passwort-Hinweis weiterreichen, falls die Quelle ihn gesetzt hatte (nur bei flüchtiger Speicherung) | 1 |

### 6.3 Organisation (ORG)

| ID | Anforderung | Ph |
|---|---|---|
| FR-ORG-001 | Elemente landen standardmäßig in `inbox` | 1 |
| FR-ORG-002 | Ordner anlegen, umbenennen, verschieben, löschen (mit Inhalt verschieben), farbig/icon | 1 |
| FR-ORG-003 | Element-Mehrfachzugehörigkeit (Referenz); "Kopie statt Referenz" als Option | 1 |
| FR-ORG-004 | Tags (frei, hierarchisch `a/b`, Schlüssel-Wert `k:v`), Schnellvergabe per `#tag` | 1 |
| FR-ORG-005 | Pins: Flag `pinned`, eigener Systemordner, Reihenfolge per Drag, Gruppen/Farben | 1 |
| FR-ORG-006 | Slots 1-9 (zuweisen, löschen, einfügen) | 1 |
| FR-ORG-007 | Sammlungen (gespeicherte Abfragen, Syntax Kap. 10) | 2 |
| FR-ORG-008 | Sortierung je Ordner: manuell, Datum, Nutzung, Titel, Größe, Tokens, Typ, Relevanz | 1 |
| FR-ORG-009 | Automatikregeln (Quelle/Typ/Regex/Größe → Ordner/Tag/Aktion), Priorität, Trockenlauf | 2 |
| FR-ORG-010 | Schnellablage-Dialog (Fuzzy-Auswahl Ordner/Tag, Mehrfachziel, zuletzt genutzte Ziele, Rückgängig) | 1 |
| FR-ORG-011 | Ordner-Vorlagen (Struktur anlegen) | 2 |
| FR-ORG-012 | Archivieren, Papierkorb, Auto-Aufräumen (Inbox-Einträge älter N Tage → Archiv, außer gepinnt/getaggt) | 2 |
| FR-ORG-013 | Tags und Ordner global umbenennen/zusammenführen | 2 |
| FR-ORG-014 | Massen-Umbenennung mit Muster, Regex, Nummerierung, Vorschau | 2 |
| FR-ORG-015 | Differenzieren bei Namenskollision: eindeutige Suffixe aus unterscheidendem Merkmal statt Zählern | 2 |
| FR-ORG-016 | Automatische Titel (erste Zeile/Überschrift, Schlüsselphrase; KI optional) | 1 |
| FR-ORG-017 | Namensschema je Ordner (`{date}`, `{kind}`, `{title}`, `{n}`, `{slug}`) | 2 |
| FR-ORG-018 | Sortieren und Zusammenfügen in einem Schritt (Auswahl → sortieren → kombinieren → Zielordner) | 2 |

### 6.4 Aktionen (ACT)

**Gemeinsame Regeln (alle Aktionen)**

| ID | Anforderung | Ph |
|---|---|---|
| FR-ACT-001 | Jede Aktion arbeitet auf: Element, Mehrfachauswahl, Ordner, Sammlung oder Stapel (`Target`) | 1 |
| FR-ACT-002 | Ausgabeziel wählbar: **neues Element**, **neue Version**, **Zwischenablage**, **Einfügen** | 1 |
| FR-ACT-003 | Jede Aktion MUSS eine **Vorschau** liefern (Diff, Zeilen-/Token-Zähler, Einsparung) | 1 |
| FR-ACT-004 | Jede verlustbehaftete Aktion MUSS als `lossy` gekennzeichnet sein und vor Anwendung eine Bestätigung/Vorschau erzwingen (Ausnahme: Pipeline-Schritte im Trockenlauf bestätigt) | 1 |
| FR-ACT-005 | Aktionen sind **deterministisch** (gleiche Eingabe + Parameter → gleiche Ausgabe), außer `random`/`ai` (als `nondeterministic` markiert) | 1 |
| FR-ACT-006 | Jede Aktion erzeugt Provenienz (`provenance`) und Version mit `created_by=action:<id>` | 1 |
| FR-ACT-007 | Jede Aktion MUSS Undo über Versionswechsel ermöglichen | 1 |
| FR-ACT-008 | Aktionen DÜRFEN keinen Netzwerkzugriff durchführen (Ausnahme: `ai.*` bei aktiviertem Plugin) | 1 |
| FR-ACT-009 | Aktionen MÜSSEN mit ungültigem UTF-8/Binärdaten kontrolliert fehlschlagen (Fehlercode `E_INVALID_INPUT`) | 1 |

**Aktionskatalog (normativ, `id` = stabiler Bezeichner)**

*Duplizieren und Vervielfachen*

| ID | Aktion (`id`) | Kurzbeschreibung | Lossy | Ph |
|---|---|---|---|---|
| ACT-DUP-01 | `dup.copy` | Duplizieren (neuer Titel) | nein | 1 |
| ACT-DUP-02 | `dup.snapshot` | Eingefrorene Version vor riskanter Änderung | nein | 1 |
| ACT-DUP-03 | `dup.repeat` | N-fach vervielfachen mit `{{i}}` | nein | 2 |
| ACT-DUP-04 | `dup.expand_list` | Pro Listenelement eine Kopie mit Ersetzung | nein | 2 |
| ACT-DUP-05 | `dup.expand_table` | Pro CSV/TSV-Zeile eine Kopie (Variablensatz) | nein | 2 |
| ACT-DUP-06 | `dup.variant` | Variante für A/B-Prompt | nein | 3 |

*Zerlegen*

| ID | Aktion | Beschreibung | Lossy | Ph |
|---|---|---|---|---|
| ACT-SPL-01 | `split.headings` | nach Markdown-Überschriften (Ebene wählbar) | nein | 1 |
| ACT-SPL-02 | `split.codeblocks` | jeder Codeblock ein Element (Sprache als Tag) | nein | 1 |
| ACT-SPL-03 | `split.paragraphs` / `split.sentences` / `split.lines` | nach Struktur | nein | 1 |
| ACT-SPL-04 | `split.regex` | Regex/Delimiter | nein | 1 |
| ACT-SPL-05 | `split.list_items` / `split.table_rows` | Listen/Tabellen | nein | 2 |
| ACT-SPL-06 | `split.struct` | XML-Knoten, YAML-Top-Level, TOML-Tabellen, JSON-Array | nein | 2 |
| ACT-SPL-07 | `split.diff` | pro Datei oder Hunk | nein | 2 |
| ACT-SPL-08 | `split.roles` | Chat-Verlauf nach Rollen | nein | 3 |
| ACT-SPL-09 | `split.tokens` | Chunks nach Token-Limit, optional Overlap, semantisch an Grenzen | nein | 1 |
| ACT-SPL-10 | `split.n_parts` | in N gleich große Teile | nein | 2 |
| ACT-SPL-11 | `split.numbered` | Nummerierung "Teil x/y" + optionaler Verbindungsprompt | nein | 2 |
| ACT-SPL-12 | `split.frontmatter` | Frontmatter vs. Body | nein | 2 |
| ACT-SPL-13 | `split.kv` | Schlüssel-Wert-Paare | nein | 2 |

*Transformieren: Format*

| ID | Aktion | Beschreibung | Lossy | Ph |
|---|---|---|---|---|
| ACT-TRF-01 | `fmt.md_to_text` / `fmt.text_to_md` | Markdown ⇄ Plain | ja/nein | 1 |
| ACT-TRF-02 | `fmt.md_to_html` / `fmt.html_to_md` | Markdown ⇄ HTML | ja | 2 |
| ACT-TRF-03 | `conv.yaml_toml_json_xml` | Strukturformate (Quelle→Ziel Parameter) | ggf. | 2 |
| ACT-TRF-04 | `conv.table` | CSV/TSV ⇄ Markdown-Tabelle ⇄ JSON ⇄ YAML | nein | 2 |
| ACT-TRF-05 | `fmt.list_style` | Liste ⇄ Fließtext, Aufzählung ⇄ Nummerierung ⇄ Checkliste | nein | 1 |
| ACT-TRF-06 | `fmt.heading_shift` | Überschriftenebenen verschieben | nein | 1 |
| ACT-TRF-07 | `fmt.fence` | Codeblock-Fences setzen/entfernen (Fence-Länge automatisch) | nein | 1 |
| ACT-TRF-08 | `fmt.md_normalize` | Markdown glätten (ATX, Listenmarker, Tabellen ausrichten) | nein | 2 |
| ACT-TRF-09 | `fmt.reflow` | Zeilenumbruch hart/weich | nein | 1 |
| ACT-TRF-10 | `fmt.indent` | Einrückung, Tabs ⇄ Spaces | nein | 1 |
| ACT-TRF-11 | `fmt.eol` | LF/CRLF | nein | 1 |

*Transformieren: Strukturieren/Einhüllen (Prompt)*

| ID | Aktion | Beschreibung | Ph |
|---|---|---|---|
| ACT-WRP-01 | `wrap.xml_tag` | in `<tag>…</tag>` (frei wählbar) | 1 |
| ACT-WRP-02 | `wrap.codeblock` | in Codeblock (Fence-Länge sicher) | 1 |
| ACT-WRP-03 | `wrap.frontmatter` | YAML-Frontmatter (Titel, Datum, Tags, Quelle) | 2 |
| ACT-WRP-04 | `wrap.documents` | `<documents>`-Block mit Index, Quelle, Inhalt | 2 |
| ACT-WRP-05 | `wrap.fewshot` | Beispiel-Paare | 3 |
| ACT-WRP-06 | `wrap.messages` | system/user/assistant formatieren | 3 |
| ACT-WRP-07 | `wrap.json_string` | JSON-String escapen/unescapen | 1 |
| ACT-WRP-08 | `wrap.shell_heredoc` | Shell-sicher quoten | 2 |
| ACT-WRP-09 | `wrap.quote` | Markdown-Zitat mit Quelle | 1 |
| ACT-WRP-10 | `wrap.git_text` | Commit-Message, PR-/Issue-Beschreibung, Changelog-Eintrag (Vorlage) | 3 |

*Transformieren: Text*

| ID | Aktion | Beschreibung | Lossy | Ph |
|---|---|---|---|---|
| ACT-TXT-01 | `txt.case` | UPPER/lower/Title/Sentence/camel/snake/kebab/Pascal/SCREAMING | nein | 1 |
| ACT-TXT-02 | `txt.trim` | Trimmen, Leerzeilen reduzieren, Mehrfach-Spaces | nein | 1 |
| ACT-TXT-03 | `txt.typography` | Smart-Quotes, Gedankenstriche, Unicode NFC/NFKC, unsichtbare Zeichen | ggf. | 1 |
| ACT-TXT-04 | `txt.number_lines` / `txt.unnumber` | Zeilen nummerieren/entnummerieren | nein | 1 |
| ACT-TXT-05 | `txt.sort` | alphabetisch, numerisch, Länge, natürlich, zufällig; umkehren | nein | 1 |
| ACT-TXT-06 | `txt.dedupe` | Duplikate (Zeilen/Absätze/Sätze) entfernen | ja | 1 |
| ACT-TXT-07 | `txt.affix` | Präfix/Suffix pro Zeile | nein | 1 |
| ACT-TXT-08 | `txt.replace` | Suchen/Ersetzen (Regex, Regelsätze, Gruppen, Vorschau) | nein | 1 |
| ACT-TXT-09 | `txt.glossary` | Wörterbuch-Ersetzung (Glossar anwenden) | nein | 2 |
| ACT-TXT-10 | `txt.columns` | Spalten extrahieren/umordnen/vertauschen | nein | 2 |
| ACT-TXT-11 | `txt.wrap_box` | ASCII-Box/Rahmen, Zentrieren | nein | 3 |
| ACT-TXT-12 | `txt.paths` | Pfade absolut ⇄ relativ, Platzhalter Benutzername | nein | 2 |
| ACT-TXT-13 | `enc.base64` / `enc.url` / `enc.html` / `enc.unicode` / `enc.hex` | Kodierung | nein | 1 |
| ACT-TXT-14 | `gen.hash` / `gen.uuid` / `gen.timestamp` | Hash, UUID, Zeitstempelkonvertierung | nein | 1 |

*Kombinieren*

| ID | Aktion | Beschreibung | Ph |
|---|---|---|---|
| ACT-CMB-01 | `merge.join` | Trenner (Leerzeile, `---`, Überschrift, Nummerierung) | 1 |
| ACT-CMB-02 | `merge.documents` | als `<documents>`-Block | 2 |
| ACT-CMB-03 | `merge.order` | Reihenfolge: Auswahl, Zeit, Titel, manuell | 1 |
| ACT-CMB-04 | `merge.interleave` | abwechselnd Zeile/Absatz | 2 |
| ACT-CMB-05 | `merge.dedupe` | mit Duplikatfilter | 2 |
| ACT-CMB-06 | `merge.zip` / `merge.cross` | Zip, Kreuzprodukt zweier Listen | 2 |
| ACT-CMB-07 | `merge.append` / `merge.prepend` | an bestehendes Element | 1 |
| ACT-CMB-08 | `merge.at_marker` | an Marker (`<!-- HIER -->`) | 2 |
| ACT-CMB-09 | `merge.struct` | YAML/JSON/TOML Deep-Merge mit Konfliktstrategie | 2 |
| ACT-CMB-10 | `merge.three_way` | 3-Wege-Merge mit Konfliktmarkern | 3 |
| ACT-CMB-11 | `merge.by_scope` | nach Tag/Ordner/Sammlung in einem Schritt | 2 |
| ACT-CMB-12 | `merge.compile_stack` | Stapel zu Prompt-Paket kompilieren | 2 |

*Extrahieren*

| ID | Aktion | Beschreibung | Ph |
|---|---|---|---|
| ACT-EXT-01 | `ext.patterns` | URLs, E-Mails, IPs, Pfade, Dateinamen, Versionen, Zahlen, Daten, Hashtags, Zitate | 1 |
| ACT-EXT-02 | `ext.regex` | Regex mit Gruppen → Liste/Tabelle/JSON | 1 |
| ACT-EXT-03 | `ext.codeblocks` | alle Codeblöcke (optional nach Sprache, ohne Fences) | 1 |
| ACT-EXT-04 | `ext.headings` | Überschriften/Gliederung | 1 |
| ACT-EXT-05 | `ext.list_items` / `ext.checklist` / `ext.tables` | Elemente, Checklisten (offen/erledigt), Tabellen | 2 |
| ACT-EXT-06 | `ext.grep` | Zeilen mit Schlüsselwort (TODO, FIXME, ERROR) | 1 |
| ACT-EXT-07 | `ext.md_links` / `ext.md_images` | Links, Bilder mit Alt-Text | 2 |
| ACT-EXT-08 | `ext.frontmatter` | Frontmatter-Felder | 2 |
| ACT-EXT-09 | `ext.path` | Schlüssel/Pfade aus YAML/TOML/JSON/XML (jq-/XPath-ähnlich) | 2 |
| ACT-EXT-10 | `ext.diff_files` / `ext.diff_changes` | Dateinamen, geänderte Zeilen | 2 |
| ACT-EXT-11 | `ext.errors` | Fehlerzeilen, Stacktrace-Kern | 1 |
| ACT-EXT-12 | `ext.section` | Abschnitt unter Überschrift | 1 |
| ACT-EXT-13 | `ext.slice` | head/tail, Zeilen-/Zeichenbereich, zwischen Markern | 1 |
| ACT-EXT-14 | `ext.glossary` / `ext.questions` / `ext.actions` | Fachbegriffe, Fragen, Aufgaben (regelbasiert) | 3 |
| ACT-EXT-15 | `ext.entities` | Entitäten/Schlüsselwörter (optional Modell) | 4 |

*Filtern*

| ID | Aktion | Beschreibung | Lossy | Ph |
|---|---|---|---|---|
| ACT-FLT-01 | `flt.lines` | behalten/entfernen nach Text, Regex, Länge, leer, Duplikat | ja | 1 |
| ACT-FLT-02 | `flt.comments` | Kommentare entfernen (je Sprache) | ja | 1 |
| ACT-FLT-03 | `flt.ansi` | ANSI-/Escape-Sequenzen entfernen | nein | 1 |
| ACT-FLT-04 | `flt.log_noise` | Zeitstempel, Fortschritt, Wiederholungen mit Zähler | ja | 1 |
| ACT-FLT-05 | `flt.stacktrace` | auf eigenen Code reduzieren (Muster konfigurierbar) | ja | 2 |
| ACT-FLT-06 | `flt.keep_kind` | nur Code/nur Prosa/nur bestimmte MD-Elemente | ja | 1 |
| ACT-FLT-07 | `flt.strip_media` | Bilder, Links, HTML-Reste, Emojis entfernen | ja | 1 |
| ACT-FLT-08 | `flt.stopwords` | Stoppwörter (nur Maschinenleser-Ansichten) | ja | 3 |
| ACT-FLT-09 | `flt.lang` | nach Sprache | ja | 3 |
| ACT-FLT-10 | `flt.redact` | sensible Daten maskieren (Kap. 14) | ja | 2 |
| ACT-FLT-11 | `flt.set` | gespeicherte Filter-Sets anwenden | – | 2 |

*Komprimieren/Kompaktieren*

| ID | Aktion | Beschreibung | Lossy | Ph |
|---|---|---|---|---|
| ACT-CMP-01 | `cmp.whitespace` | Whitespace/Leerzeilen normalisieren | nein | 1 |
| ACT-CMP-02 | `cmp.decor` | Dekor-Trenner/ASCII-Rahmen entfernen | nein | 1 |
| ACT-CMP-03 | `cmp.md_slim` | Markdown verschlanken | nein | 2 |
| ACT-CMP-04 | `cmp.table` | Tabellen kompakt (ohne Padding) | nein | 1 |
| ACT-CMP-05 | `cmp.minify` | JSON/YAML kompakt | nein | 2 |
| ACT-CMP-06 | `cmp.dedupe_blocks` | wiederholte Blöcke zusammenfassen | ja | 2 |
| ACT-CMP-07 | `cmp.path_prefix` | gemeinsamen Pfadpräfix ersetzen (`$ROOT`) | nein | 2 |
| ACT-CMP-08 | `cmp.blobs` | Base64/Minified/lange Zeilen → Platzhalter | ja | 2 |
| ACT-CMP-09 | `cmp.strip_comments` | Kommentare/Docstrings entfernen | ja | 2 |
| ACT-CMP-10 | `cmp.truncate` | Anfang+Ende behalten, Mitte ersetzen | ja | 1 |
| ACT-CMP-11 | `cmp.skeleton` | Signaturen via tree-sitter (Code-Skelett) | ja | 3 |
| ACT-CMP-12 | `cmp.outline` | Überschriften + erster Satz | ja | 2 |
| ACT-CMP-13 | `cmp.extractive` | extraktive Zusammenfassung | ja | 3 |
| ACT-CMP-14 | `cmp.abbrev` | Abkürzungs-Glossar mit Legende | ja | 3 |
| ACT-CMP-15 | `cmp.target` | Zielgrößen-Modus (Token-/Zeilenziel; mildeste Maßnahmen zuerst; Protokoll) | ja | 2 |
| ACT-CMP-16 | `cmp.chat_handoff` | Chat-Verlauf kompaktieren (letzte N Turns wörtlich, Entscheidungen/offene Punkte separat) | ja | 3 |
| ACT-CMP-17 | `cmp.profile` | Kompaktierungsprofile je Zielsystem | – | 2 |

*Statistik* siehe 6.8. *KI-Aktionen* (`ai.*`) siehe 6.10.

### 6.5 Pipelines (PIP)

| ID | Anforderung | Ph |
|---|---|---|
| FR-PIP-001 | Pipelines sind YAML-Dokumente (Kap. 8) und in der Datenbank sowie als Dateien in `~/.config/clipforge/pipelines/` ablegbar | 2 |
| FR-PIP-002 | Auslöser: Shortcut, Befehlspalette, CLI, bei Erfassung (Regel), Zeitplan | 2 |
| FR-PIP-003 | Trockenlauf mit Zwischenvorschau je Schritt (Eingabe/Ausgabe, Zeilen, Tokens) | 2 |
| FR-PIP-004 | Batch-Modus auf Auswahl/Ordner/Sammlung mit Fortschritt und Fehlerprotokoll | 2 |
| FR-PIP-005 | Rückgängig für ganzen Lauf (Sammel-Undo) | 2 |
| FR-PIP-006 | Verzweigung nach Inhaltstyp (`when:`) | 2 |
| FR-PIP-007 | Parameter mit Defaults (`params:`) | 2 |
| FR-PIP-008 | Externe Befehle als Schritte (stdin/stdout, Timeout, Whitelist in Config) | 3 |
| FR-PIP-009 | Eingebettetes Scripting (Rhai oder Lua, Sandbox, Zeit-/Speicherlimit) | 4 |
| FR-PIP-010 | Mitgelieferte Pipelines (Anhang A.3) | 2 |

### 6.6 Vorlagen (TPL)

| ID | Anforderung | Ph |
|---|---|---|
| FR-TPL-001 | Platzhalter-Syntax laut Kap. 9 | 1 |
| FR-TPL-002 | Einsetzen & Kopieren in einem Schritt (Shortcut) | 1 |
| FR-TPL-003 | Formularmodus für `{{input:…}}`/`{{choice:…}}` | 2 |
| FR-TPL-004 | Verschachtelte Vorlagen (max. Tiefe 8, Zyklenerkennung) | 2 |
| FR-TPL-005 | Bedingte Blöcke und Schleifen | 2 |
| FR-TPL-006 | Live-Verknüpfung auf Elemente (`{{element:…}}`) mit Auflösung beim Rendern | 2 |
| FR-TPL-007 | Vorlagen-Varianten pro Zielmodell (Meta `variants`) | 3 |
| FR-TPL-008 | Vorlagen-Versionierung, Import/Export als `.md` mit Frontmatter | 2 |
| FR-TPL-009 | Prompt-Zusammenbau-Editor (Bausteine per Drag-and-drop, Live-Token-Zähler) | 3 |
| FR-TPL-010 | Prompt-Linter (unaufgelöste Variablen, doppelte Anweisungen, fehlendes Ausgabeformat, Widersprüche regelbasiert) | 3 |
| FR-TPL-011 | Startersammlung mitgelieferter Vorlagen (Anhang A.4) | 2 |

### 6.7 Suche (SRC)

| ID | Anforderung | Ph |
|---|---|---|
| FR-SRC-001 | Volltextsuche (FTS5) über Titel, Inhalt, Notiz, Tags; Ergebnis für 10 000 Elemente in ≤ 50 ms | 1 |
| FR-SRC-002 | Fuzzy-Suche über Titel/Ordner/Aktionen (Befehlspalette) | 1 |
| FR-SRC-003 | Abfragesyntax (Kap. 10) | 2 |
| FR-SRC-004 | Gespeicherte Suchen als Sammlungen | 2 |
| FR-SRC-005 | Treffer-Highlighting im Element | 1 |
| FR-SRC-006 | Filter: Typ, Tag, Ordner, App, Zeitraum, Größe, Tokens, gepinnt, sensibel | 1 |
| FR-SRC-007 | "Ähnliche Elemente" (lexikalisch: Jaccard/Shingles) | 3 |
| FR-SRC-008 | Zeitleisten-/Kalenderansicht | 3 |
| FR-SRC-009 | Aktives Projekt: neue Elemente erhalten automatisch Tag/Ordner | 3 |
| FR-SRC-010 | Semantische Suche (lokale Embeddings, optional) | 4 |

### 6.8 Statistik, Token, Kontextbudget (STA)

| ID | Anforderung | Ph |
|---|---|---|
| FR-STA-001 | Zeichen, Wörter, Zeilen, Absätze, Sätze, Codeblöcke je Version | 1 |
| FR-STA-010 | Token-Zähler über Modellprofile (`cf-tokens`); Profile konfigurierbar (Name, Verfahren, Kontextfenster, Preis in/out je 1 Mio.) | 1 |
| FR-STA-011 | Kontextbudget-Balken: Auswahl/Stapel vs. Kontextfenster mit Warnschwelle (Default 80 %) | 1 |
| FR-STA-012 | Kostenabschätzung (frei konfigurierbarer Preis) | 2 |
| FR-STA-013 | Token-Verteilung nach Abschnitt (Heatmap) | 2 |
| FR-STA-014 | Häufigste Begriffe, Redundanzgrad | 3 |
| FR-STA-015 | Lesbarkeit (Flesch, Wiener Sachtextformel für de) | 3 |
| FR-STA-016 | Gliederungsbaum mit Zeilen-/Tokenzahlen | 2 |
| FR-STA-017 | Format-Validität YAML/TOML/XML/JSON mit Zeilennummer | 1 |
| FR-STA-018 | Markdown-Lint (Überschriftenfolge, uneinheitliche Listen, rein syntaktische Linkprüfung) | 3 |
| FR-STA-019 | Diff-Statistik und Ähnlichkeitsmaße | 2 |
| FR-STA-020 | **Token-Genauigkeit:** Zähler sind **Schätzwerte**. Die UI MUSS Werte mit "≈" kennzeichnen, sofern das Profil kein exaktes Offline-Verfahren nutzt. Es DARF kein Profil als exakt ausgewiesen werden, das nur eine Näherung (z. B. Zeichen/4) ist. Profile mit unbekannter Tokenisierung nutzen eine dokumentierte Heuristik (Config `tokens.heuristic`) | 1 |
| FR-STA-021 | Prompt-Check (regelbasiert): Rolle, Ziel, Format, Beispiele, Randbedingungen | 3 |
| FR-STA-022 | Platzhalter-Check (`{{…}}` unaufgelöst) | 1 |
| FR-STA-023 | Ordner-/Sammlungsstatistik (Tokens, Anzahl, Typen) | 2 |
| FR-STA-024 | Nutzungsstatistik (lokal), Einsparung durch Kompaktierung kumuliert | 3 |

### 6.9 Paste und Ausgabe (PST)

| ID | Anforderung | Ph |
|---|---|---|
| FR-PST-001 | Paste-Modi: wie kopiert, Plain, Markdown, Codeblock, Zitat, eine Zeile, Liste | 1 |
| FR-PST-002 | Paste-Transformation ohne Änderung des Elements | 1 |
| FR-PST-003 | **Stufe 0:** Element in Zwischenablage legen, Benachrichtigung "Mit Strg+V einfügen" | 1 |
| FR-PST-004 | **Stufe 1:** Einfügen per RemoteDesktop-Portal + libei (nur Tastenkombination Strg+V bzw. Strg+Umschalt+V für Terminals) | 2 |
| FR-PST-005 | **Stufe 2:** uinput-Fallback, nur bei expliziter Aktivierung und dokumentierten Rechten | 3 |
| FR-PST-006 | Sequenz-Paste (Stapel FIFO/LIFO; Shortcut `paste-next` legt nächstes Stück in die Zwischenablage) | 1 |
| FR-PST-007 | Mehrfach-Paste mit Trenner | 2 |
| FR-PST-008 | Paste-Warnung bei mehrzeiligem Inhalt in Terminals (konfigurierbar) | 2 |
| FR-PST-009 | Zielprofile (Terminal, Browser-Chat, Editor, IDE) mit Paste-Taste/Verzögerung/Auto-Enter | 3 |
| FR-PST-010 | Ausgabe in Datei (neu/anhängen) | 2 |
| FR-PST-011 | Als Datei bereitstellen (Drag-out als `.md`, `.txt`, `.yaml`) | 3 |
| FR-PST-012 | Große Inhalte als Datei statt Paste (Chatbot-Anhang) | 3 |
| FR-PST-013 | Tippen-statt-Einfügen (Zeichen für Zeichen) | 4 |

### 6.10 LLM- und Agenten-Funktionen (LLM)

| ID | Anforderung | Ph |
|---|---|---|
| FR-LLM-001 | **Kontext-Paket (Bundle):** Auswahl → Paket mit Inhaltsverzeichnis, Metadaten, Token-Summe; Reihenfolge-Strategien (`documents_first_question_last`, `stable_first`, manuell) | 2 |
| FR-LLM-002 | Datei-Bundler: mehrere Dateien mit Pfad-Header, `.gitignore` respektieren | 2 |
| FR-LLM-003 | Repo-Map: Verzeichnisbaum + Signaturen (tree-sitter), Sprachen konfigurierbar | 3 |
| FR-LLM-004 | Kontext-Diät: Auswahl iterativ bis Zielbudget verkleinern (nutzt `cmp.target`) | 2 |
| FR-LLM-005 | Kontext-Budget-Planer (Anteile System-Prompt/Dokumente/Verlauf/Antwortreserve) | 3 |
| FR-LLM-006 | Cache-Hilfe: stabile Teile nach vorn, variable nach hinten, Cache-Grenze markieren (modellabhängig) | 3 |
| FR-LLM-007 | Memory-Elemente: dauerhafte Fakten mit Aktualitätsdatum, Alterswarnung | 3 |
| FR-LLM-008 | Kontext-Snapshots pro Aufgabe (speichern/laden) | 3 |
| FR-LLM-009 | Sitzungs-Handoff-Dokument (Kontext + offene Punkte + Entscheidungen) | 3 |
| FR-LLM-010 | Generator/Editor für `CLAUDE.md`, `AGENTS.md`, `GEMINI.md`, `.cursorrules` mit Regel-Baukasten, Mehrformat-Export aus einer Quelle, Linter (Länge, Redundanz) | 3 |
| FR-LLM-011 | Skill-/Slash-Command-Dateien (Markdown+Frontmatter) erstellen und prüfen | 3 |
| FR-LLM-012 | Agent-Auftragsvorlagen, Planungsvorlagen, Review-Checklisten | 3 |
| FR-LLM-013 | Subagenten-Aufträge: Aufgabe in N Teilaufträge mit je eigenem Kontextpaket zerlegen | 3 |
| FR-LLM-020 | Antwort bereinigen (Floskeln entfernen, nur Codeblöcke) | 3 |
| FR-LLM-021 | Codeblöcke einer Antwort einzeln speichern (Dateiname aus Fence-Info/Kommentar) | 3 |
| FR-LLM-022 | Diff aus Antwort extrahieren und gegen Datei prüfen (Vorschau, ohne automatisches Anwenden) | 3 |
| FR-LLM-023 | Tool-Call-/JSON-Blöcke extrahieren und validieren | 3 |
| FR-LLM-024 | Gedankenblöcke (`<thinking>`) ein-/ausblenden | 3 |
| FR-LLM-025 | Side-by-Side von Antworten verschiedener Modelle + Diff | 3 |
| FR-LLM-026 | Verknüpfung Prompt ⇄ Antwort (Modell, Version), Bewertung 👍/👎 | 3 |
| FR-LLM-027 | Chat-Export-Import und Zerlegung nach Turns (Format je Anbieter, im Plugin austauschbar) | 3 |
| FR-LLM-030 | Terminal-Output bereinigen, Stacktrace-Reduzierer, Fehlerpaket aus Vorlage | 2 |
| FR-LLM-031 | Kommando + Ausgabe als Paar speichern (`clipforge capture-last` per Shell-Integration) | 3 |
| FR-LLM-032 | Git-Hilfen: Diff kompakt, Dateiliste, Hunk-Köpfe, Branch/Commits als Kontext | 3 |
| FR-LLM-040 | Kopierprofile "für Chatbot", "für Agent", "für Mensch" | 2 |
| FR-LLM-041 | Sprachwechsel-Workflow mit Glossar (nur mit KI-Plugin) | 4 |

**KI-Plugin (`ai.*`)**

| ID | Anforderung | Ph |
|---|---|---|
| FR-AI-001 | KI-Aktionen sind **per Default deaktiviert** (ADR-008) | 3 |
| FR-AI-002 | Anbieter: lokaler Endpunkt (z. B. Ollama/llama.cpp-kompatibel) und konfigurierbare Remote-Endpunkte; API-Schlüssel im Secret Service/KWallet, nie im Klartext in Config | 3 |
| FR-AI-003 | Vor jedem Aufruf Anzeige von Endpunkt, Token-Menge, Sensibilitätsstatus; Bestätigung bei `sensitive` oder Remote | 3 |
| FR-AI-004 | Aktionen: Umformulieren, Tonalität, Übersetzen, Zusammenfassen (abstraktiv), Titel/Tags, Prompt-Optimierung, Prompt-Kritik, Fehlererklärung | 3 |
| FR-AI-005 | Ausgaben tragen Provenienz (`ai:<provider>:<model>`) und Kennzeichnung `nondeterministic` | 3 |
| FR-AI-006 | Ein Element mit `sensitive=1` DARF NICHT an Remote-Endpunkte gesendet werden, ohne dass es zuvor `flt.redact` durchlaufen hat oder der Benutzer explizit zustimmt (Audit-Eintrag) | 3 |

### 6.11 Import/Export (IMP/EXP)

| ID | Anforderung | Ph |
|---|---|---|
| FR-EXP-001 | Export Element/Auswahl/Ordner/Sammlung als `.md`, `.txt`, `.yaml`, `.toml`, `.xml`, `.json` | 2 |
| FR-EXP-002 | Export als Verzeichnisbaum mit Frontmatter (`title`, `tags`, `created`, `source`) | 2 |
| FR-EXP-003 | Export als einzelnes Kontextdokument | 2 |
| FR-EXP-004 | Vollbackup/Restore (optional verschlüsselt mit `age`), automatische Sicherung (Default täglich, 7 Stände) | 2 |
| FR-EXP-005 | Bidirektionaler Ordnersync Ordner ⇄ Verzeichnis (`notify`, Konfliktregel: neuere Datei gewinnt, Konflikt als Version) | 3 |
| FR-IMP-001 | Import aus Textdateien und Markdown-Ordnern, Obsidian-Vault | 2 |
| FR-IMP-002 | Import aus CopyQ/Klipper/Diodon (Formate vor Umsetzung prüfen) | 3 |
| FR-EXP-006 | Export-Paket mit Secret-Prüfung vor Weitergabe | 3 |

---

## 7. Aktions-Engine (Spezifikation)

### 7.1 Trait (normativ in Struktur, Signaturen sinngemäß)

```rust
pub trait Action: Send + Sync {
    fn id(&self) -> &'static str;                      // "split.headings"
    fn meta(&self) -> ActionMeta;                      // Name, Kategorie, lossy, deterministic, accepts: Vec<Kind>, i18n-Schlüssel
    fn params_schema(&self) -> ParamSchema;            // JSON-Schema-kompatibel, mit Defaults
    fn preview(&self, input: &Input, p: &Params, cx: &Ctx) -> Result<Preview, ActionError>;
    fn run(&self, input: Input, p: &Params, cx: &Ctx) -> Result<Output, ActionError>;
}

pub enum Input  { One(Doc), Many(Vec<Doc>) }          // Doc = Text + Kind + Metadaten
pub enum Output { One(Doc), Many(Vec<Doc>), Text(String) }
pub struct Ctx { pub cancel: CancelToken, pub tokens: Arc<dyn TokenCounter>, pub limits: Limits, pub clock: Clock, pub rng_seed: u64 }
```

| ID | Anforderung |
|---|---|
| FR-ENG-001 | Aktionen werden in einer Registry registriert; `id` ist stabil und versioniert (Breaking Change = neue `id` oder `since`/`deprecated`) |
| FR-ENG-002 | Parameter werden gegen das Schema validiert, Fehler MÜSSEN feldgenau gemeldet werden (`E_PARAM`) |
| FR-ENG-003 | `preview` MUSS ohne Seiteneffekte sein und bei großen Eingaben auf max. 100 000 Zeichen Vorschau begrenzen |
| FR-ENG-004 | `run` darf nur über `Ctx` auf Zeit/Zufall zugreifen (Testbarkeit) |
| FR-ENG-005 | Limits (Config): max. Eingabe 5 MiB, max. Ausgabeelemente 10 000 pro Lauf, max. Laufzeit 30 s (Abbruch → `E_TIMEOUT`) |
| FR-ENG-006 | Regex: Engine MUSS katastrophales Backtracking vermeiden (Rust-`regex`, `fancy-regex` nur mit Schrittlimit) |
| FR-ENG-007 | Struktur-Aktionen (Markdown/YAML/TOML/XML) MÜSSEN **verlustarm** arbeiten: Kommentare und Reihenfolge bleiben erhalten, wo Bibliothek es erlaubt (`toml_edit`); bei Verlust Warnung in der Vorschau |
| FR-ENG-008 | Markdown-Operationen MÜSSEN Codeblöcke respektieren (kein Zerschneiden, keine Ersetzung innerhalb, außer ausdrücklich gewünscht) |
| FR-ENG-009 | Aktionsfehler lassen das Element unverändert (atomar) |
| FR-ENG-010 | Batch-/Pipeline-Läufe sind transaktional pro Element; bei Fehler Abbruch-/Weiter-Strategie (`on_error: stop|skip`) |

### 7.2 Fehlercodes
`E_INVALID_INPUT`, `E_PARAM`, `E_TIMEOUT`, `E_LIMIT`, `E_CANCELLED`, `E_NOT_FOUND`, `E_CONFLICT`, `E_PERMISSION`, `E_UNSUPPORTED`, `E_INTERNAL`, `E_NETWORK` (nur `ai.*`).

### 7.3 Markdown-Verarbeitung
- Parser: CommonMark mit GFM-Erweiterungen (Tabellen, Aufgabenlisten, Durchstreichen), Frontmatter-Erkennung.
- Zerlegen/Einhüllen arbeiten auf **Quelltext-Offsets** (nicht auf gerendertem Text), um den Originaltext zu bewahren.
- Fence-Länge beim Einhüllen: längste Backtick-Folge im Inhalt + 1, mindestens 3.

---

## 8. Pipeline-Format

```yaml
# ~/.config/clipforge/pipelines/terminal-to-prompt.yaml
id: terminal-to-prompt
name: Terminal → Prompt-fertig
version: 1
description: Terminal-Output bereinigen, kürzen und als Codeblock einhüllen
params:
  max_tokens: 2000
  tag: terminal
input: { accepts: [log, text, code] }
steps:
  - action: flt.ansi
  - action: flt.log_noise
    with: { collapse_repeats: true }
  - when: { kind: stacktrace }
    action: flt.stacktrace
    with: { keep_patterns: ["src/", "crates/"] }
  - action: cmp.target
    with: { tokens: "{{params.max_tokens}}", profile: claude }
  - action: wrap.codeblock
    with: { lang: text }
output:
  target: clipboard            # clipboard|new_item|new_version|paste
  tags: ["{{params.tag}}"]
on_error: stop
```

| ID | Regel |
|---|---|
| FR-PIP-020 | Schritte laufen sequenziell; jeder Schritt erhält die Ausgabe des vorherigen |
| FR-PIP-021 | `when` wertet Felder `kind`, `lang`, `app`, `tokens`, `bytes`, `tag` aus (einfache Vergleiche, `and`/`or`) |
| FR-PIP-022 | Platzhalter `{{params.x}}`, `{{input.title}}`, `{{input.tokens}}` sind in `with` zulässig |
| FR-PIP-023 | Splitting-Aktionen (Ausgabe `Many`) lassen nachfolgende Schritte je Teilstück laufen (`foreach` implizit) oder wirken per `reduce: merge.join` zusammen |
| FR-PIP-024 | Unbekannte Aktions-`id` oder fehlende Parameter MÜSSEN beim Laden validiert werden (nicht erst beim Lauf) |

---

## 9. Vorlagen-Syntax

### 9.1 Platzhalter

| Syntax | Bedeutung |
|---|---|
| `{{clipboard}}` | aktuelle Zwischenablage (Text) |
| `{{selection}}` | aktuelle Auswahl in der UI |
| `{{element:ordner/name}}` oder `{{element:id=…}}` | anderes Element (aktuelle Version) |
| `{{stack}}`, `{{stack.join("\n---\n")}}` | Stapelinhalt |
| `{{slot:3}}` | Slot-Inhalt |
| `{{date}}`, `{{date:%Y-%m-%d}}`, `{{time}}` | Datum/Zeit lokal |
| `{{input:Frage}}`, `{{input:Frage|default=…}}` | Eingabe beim Einsetzen |
| `{{choice:a|b|c}}` | Auswahl |
| `{{file:pfad}}` | Dateiinhalt (nur freigegebene Pfade, Config) |
| `{{tokens}}` | Tokens des Ergebnisses (Selbstreferenz erst nach Rendern) |

### 9.2 Blöcke
```
{{#if tests}} … {{else}} … {{/if}}
{{#each stack}} {{this.title}}: {{this.text}} {{/each}}
{{> andere_vorlage}}          # Einbindung
```

### 9.3 Regeln
| ID | Regel |
|---|---|
| FR-TPL-020 | Escape: `\{{` ergibt literales `{{` |
| FR-TPL-021 | Unaufgelöste Platzhalter MÜSSEN vor dem Einsetzen gemeldet werden (Warnung, nicht stiller Leerstring) |
| FR-TPL-022 | `{{file:…}}` DARF nur Pfade lesen, die in `templates.allowed_roots` liegen |
| FR-TPL-023 | Rendering ist deterministisch und frei von Seiteneffekten (außer `input`) |
| FR-TPL-024 | Vorlagen-Metadaten (Frontmatter): `name`, `description`, `tags`, `variants`, `target_models` |

---

## 10. Such- und Abfragesyntax

| Ausdruck | Bedeutung |
|---|---|
| `wort1 wort2` | UND |
| `"genaue phrase"` | Phrase |
| `-wort` | Negation |
| `a OR b` | ODER |
| `tag:prompt` , `tag:status:entwurf` | Tag |
| `folder:prompts` | Ordner (inkl. Unterordner `folder:prompts/**`) |
| `kind:markdown` | Typ |
| `app:konsole` | Quell-App |
| `since:7d` , `before:2026-12-01` | Zeitraum |
| `tokens:<2000` , `bytes:>10k` | Größe |
| `is:pinned` , `is:sensitive` , `is:trashed` | Flags |
| `re:/muster/i` | Regex (nach Vorfilter, langsamer) |
| `regex` wird immer mit Zeitlimit ausgeführt | |

Gespeicherte Abfragen (`collection.query`) verwenden dieselbe Syntax.

---

## 11. Schnittstellen

### 11.1 IPC-Protokoll (ADR-003)
- Transport: Unix-Domain-Socket `$XDG_RUNTIME_DIR/clipforge/clipforge.sock`, Verzeichnisrechte 0700, Socket 0600.
- Rahmung: UTF-8 JSON, **eine Nachricht pro Zeile** (NDJSON), JSON-RPC 2.0.
- Maximale Nachrichtengröße 16 MiB. Größere Inhalte werden über `blob.read`/`blob.write` in Chunks (≤ 1 MiB) übertragen.
- Authentifizierung: `SO_PEERCRED` (nur gleiche UID).
- Events (Notification ohne `id`): `item.added`, `item.updated`, `item.removed`, `clipboard.changed`, `stack.changed`, `capture.state`, `job.progress`, `job.done`.

### 11.2 Methoden (Auszug, vollständig zu führen in `docs/api.md`)

| Gruppe | Methoden |
|---|---|
| Items | `item.list`, `item.get`, `item.create`, `item.update`, `item.delete`, `item.restore`, `item.versions`, `item.set_version`, `item.pin`, `item.tag`, `item.move`, `item.copy_to_clipboard` |
| Ordner/Tags | `folder.list`, `folder.create`, `folder.update`, `folder.delete`, `tag.list`, `tag.rename`, `tag.merge` |
| Sammlungen | `collection.list`, `collection.create`, `collection.run` |
| Aktionen | `action.list`, `action.describe`, `action.preview`, `action.run`, `job.cancel` |
| Pipelines | `pipeline.list`, `pipeline.get`, `pipeline.save`, `pipeline.validate`, `pipeline.dry_run`, `pipeline.run` |
| Vorlagen | `template.list`, `template.render`, `template.save`, `template.lint` |
| Stapel/Slots | `stack.push`, `stack.pop`, `stack.list`, `stack.reorder`, `stack.compile`, `slot.set`, `slot.paste` |
| Suche | `search.query`, `search.suggest` |
| Statistik | `stats.item`, `stats.scope`, `tokens.count`, `tokens.profiles` |
| Paste | `paste.run` (Modus, Stufe), `paste.capabilities` |
| System | `daemon.status`, `daemon.pause`, `daemon.resume`, `daemon.quit`, `config.get`, `config.set`, `backup.run`, `export.run`, `import.run` |
| Fenster | `ui.toggle`, `ui.show`, `ui.hide` (Daemon startet/steuert UI-Prozess) |

**Anforderungen**

| ID | Anforderung | Ph |
|---|---|---|
| FR-API-001 | Alle Methoden MÜSSEN idempotent dokumentiert sein oder `idempotent:false` ausweisen | 1 |
| FR-API-002 | API-Version im Handshake (`daemon.status.api_version`), Rückwärtskompatibilität innerhalb Hauptversion | 1 |
| FR-API-003 | Langläufer (Batch, Import, Pipeline) liefern `job_id` und Fortschrittsevents | 2 |
| FR-API-004 | Fehlerobjekt: `code` (Kap. 7.2), `message` (lokalisierbar), `data` (Feld, Zeile) | 1 |

### 11.3 CLI

```
clipforge toggle | show | hide | pause | resume | status
clipforge add [--folder F] [--tag T]... [--title S]            # liest stdin
clipforge get [--last | --id ID | --slot N] [--format text|json]
clipforge list [--folder F] [--query Q] [--limit N] [--json]
clipforge search <query>
clipforge run <pipeline|action> [--target ...] [--param k=v]... [--dry-run]
clipforge paste [--slot N | --id ID] [--mode plain|md|code|line|list] [--stage 0|1|2]
clipforge paste-next | paste-prev                              # Stapel/Chunks
clipforge stack push|pop|list|compile
clipforge slot set N [--id ID]
clipforge stats [--tokens PROFIL] [ID | --stdin]
clipforge export <ziel> [--folder F] [--format md|txt|yaml|...]
clipforge import <pfad>
clipforge capture-last                                         # Shell-Integration
clipforge config get|set <key> [value]
clipforge doctor                                               # Systemdiagnose (Kap. 13.9)
```

| ID | Anforderung | Ph |
|---|---|---|
| FR-CLI-001 | CLI MUSS pipe-freundlich sein (stdin/stdout, Exit-Codes 0=ok, 1=Fehler, 2=Aufruffehler, 3=Daemon nicht erreichbar) | 1 |
| FR-CLI-002 | `clipforge toggle` startet den Daemon bei Bedarf und öffnet das Fenster in ≤ 300 ms (Daemon bereits aktiv: ≤ 150 ms bis Popup sichtbar) | 1 |
| FR-CLI-003 | `--json` liefert maschinenlesbare Ausgabe mit stabilem Schema | 1 |
| FR-CLI-004 | `clipforge doctor` prüft: Sitzungstyp, Protokolle, Klipper, Portale, KWin-Skript, Socket, Datenbank (Kap. 13.9) | 1 |

### 11.4 MCP-Server (Ph 3)

| ID | Anforderung |
|---|---|
| FR-MCP-001 | MCP-Server als separater Modus (`clipforged --mcp` oder `clipforge-mcp` über stdio/Socket); standardmäßig **deaktiviert** |
| FR-MCP-002 | Rechtesystem pro Ordner und Operation (`read`, `write`, `run_action`); **Default: nur Ordner `agent_ctx` lesbar** |
| FR-MCP-003 | Zugriff auf andere Ordner oder auf `sensitive`/`vault` erfordert Bestätigung in der UI (Benachrichtigung mit Freigabe/Ablehnen, Zeitlimit) |
| FR-MCP-004 | Alle MCP-Zugriffe werden im `audit_log` protokolliert (Akteur, Operation, Ziel) |
| FR-MCP-005 | Werkzeuge: `clip_search`, `clip_get`, `clip_add`, `clip_run_action` (nur Whitelist), `clip_stack_push`, `clip_template_render` |
| FR-MCP-006 | Eingaben aus MCP-Clients sind **nicht vertrauenswürdig** (Größen-, Raten-, Pfadlimits) |

---

## 12. Oberfläche (UI)

### 12.1 Fenster und Bereiche

| Bereich | Beschreibung | Ph |
|---|---|---|
| **Schnell-Popup** | Suchfeld, Liste letzter/relevanter Elemente, Vorschau, Aktionsleiste; Enter = Paste (Stufe nach Config), Esc = schließen | 1 |
| **Hauptfenster** | Ordnerbaum links, Elementliste Mitte, Vorschau/Editor + Inspector rechts | 1 |
| **Befehlspalette** | Fuzzy über Aktionen, Ordner, Vorlagen, Pipelines, Einstellungen | 1 |
| **Stapel-Panel** | Arbeitsmenge, Drag-Sortierung, Live-Tokensumme, Button "Kompilieren" | 2 |
| **Pin-/Slot-Leiste** | optionales Seitenpanel | 2 |
| **Editor** | Plain/Markdown, Highlighting, Split-Vorschau, Diff (inline/side-by-side/Wort), Baumansicht für YAML/TOML/JSON/XML, Outline | 2 |
| **Pipeline-Editor** | Kacheln/Text, Zwischenvorschau | 2 |
| **Prompt-Zusammenbau-Editor** | Bausteine, Token-Zähler | 3 |
| **Einstellungen** | Allgemein, Erfassung, Regeln, Shortcuts, Profile, Sicherheit, KI, Backup | 1 |

### 12.2 Allgemeine UI-Anforderungen

| ID | Anforderung | Ph |
|---|---|---|
| FR-UI-001 | Alle Funktionen MÜSSEN per Tastatur erreichbar sein; Shortcuts konfigurierbar | 1 |
| FR-UI-002 | Vorschau (Diff, Zähler, Einsparung) vor jeder Aktion mit `lossy` oder Mehrfachwirkung | 1 |
| FR-UI-003 | Toast mit "Rückgängig" nach Aktionen (Timeout 8 s) | 1 |
| FR-UI-004 | Hell/Dunkel nach KDE-Farbschema (Anpassung an Plasma-Theme) | 1 |
| FR-UI-005 | Lokalisierung Deutsch/Englisch (fluent/gettext), alle Texte extern | 1 |
| FR-UI-006 | Kontextmenü zeigt Top-Aktionen passend zum Inhaltstyp (regelbasiert, aus Nutzungsstatistik lernend ab Ph 3) | 2 |
| FR-UI-007 | Barrierefreiheit: Tastaturfokus sichtbar, Screenreader-Labels (soweit Toolkit unterstützt), Kontrast ≥ 4,5:1 | 2 |
| FR-UI-008 | Drag-and-drop für Elemente, Ordner, Tags, Aktionen auf Elemente | 2 |
| FR-UI-009 | Mehrfachauswahl (Shift/Strg), Invertieren, Auswahl nach Kriterium | 1 |
| FR-UI-010 | Sensible Elemente: Vorschau maskiert (`••••`), Anzeige nur auf Aktion | 1 |
| FR-UI-011 | Token-Zähler und Kontextbudget-Balken im Inspector und Stapel-Panel sichtbar (mit "≈" laut FR-STA-020) | 1 |
| FR-UI-012 | Markierungen im Editor (Farben, Notiz), "nur Markierungen extrahieren" | 3 |
| FR-UI-013 | Token-Heatmap-Overlay | 3 |
| FR-UI-014 | Onboarding (Tour, Beispielpipelines, Import aus Klipper/CopyQ falls Format bekannt) | 3 |
| FR-UI-015 | Das Popup MUSS beim Öffnen sofort Tastaturfokus im Suchfeld haben (Toolkit-/Layer-Shell-Test in Spike S4) | 1 |

### 12.3 Standard-Shortcuts (konfigurierbar; als KDE-Befehlsshortcuts einzurichten, Konflikte prüfen)

| Aktion | Vorschlag |
|---|---|
| Popup | `Meta+V` (setzt deaktiviertes Klipper voraus) |
| Stapel-Panel | `Meta+Shift+V` |
| nächstes Stück einfügen | `Meta+Ctrl+V` |
| Pause/Weiter | `Meta+Alt+V` |
| Slots 1-9 | `Ctrl+Alt+1..9` (Meta+Ziffer ist bei Plasma oft mit der Taskleiste belegt) |
| Schnellablage | `Alt+S` im Popup |
| Befehlspalette | `Ctrl+K` im Fenster |

`clipforge doctor --shortcuts` SOLL belegte Kombinationen melden.

### 12.4 Toolkit-Anforderungen (für ADR-004)
Ein Toolkit ist freigegeben, wenn im Spike S4 gilt: Popup startet ≤ 200 ms (Daemon aktiv), Leerlauf-RAM des UI-Prozesses nach 1 min ≤ 150 MiB (Messwert zählt, nicht Schätzung), Suchfeld hat sofort Tastaturfokus, Liste mit 1 000 Einträgen scrollt flüssig (≥ 50 FPS gefühlt/gemessen), HiDPI korrekt, Layer-Shell oder Fensterregel für Positionierung nutzbar. Lizenz MUSS mit dem Projektziel (privat, produktiv) vereinbar sein.

---

## 13. Wayland- und KDE-Integration (normativ)

### 13.1 Protokollwahl
```
connect Wayland display
registry.globals enthält ext_data_control_manager_v1?  → Backend EXT
sonst enthält zwlr_data_control_manager_v1?             → Backend WLR
sonst                                                   → Modus "eingeschränkt" (siehe FR-CAP-002)
```
Das gewählte Backend wird in `daemon.status` und `clipforge doctor` ausgewiesen.

### 13.2 Erfassungs- und Persistenzalgorithmus
1. Event `selection(offer)` empfangen (Regular; Primary nur bei Aktivierung).
2. MIME-Liste aus `offer` lesen.
3. Falls `x-kde-passwordManagerHint` in Liste → Passwortregel (FR-CAP-004).
4. Gewünschte Repräsentationen **asynchron** lesen (Pipe, Timeout 2 s je Typ, Größenlimit).
5. Erkennen (Typ/Sprache), Dedup per Hash, in DB schreiben, Event `item.added` senden.
6. `create_data_source` mit allen gelesenen MIME-Typen, `set_selection(source)`, Quelle als **eigene** merken (Echo-Schutz). Auf `send(mime, fd)`-Anfragen aus Speicher/DB antworten, auf `cancelled` Quelle freigeben.
7. Bei Fehlern in 4-6: Protokoll, Element verwerfen, **nicht** die Auswahl des Benutzers zerstören (keine eigene Auswahl setzen, wenn Lesen scheiterte).

Race-Conditions: neue Auswahl während Lesen → laufendes Lesen abbrechen, neuen Ablauf starten.

### 13.3 Klipper-Koexistenz
- Daemon prüft beim Start auf D-Bus-Namen/Status von Klipper; bei Aktivität Warnung (siehe FR-PER-004) mit Anleitung "Systemeinstellungen → Systemablage → Zwischenablage → Deaktiviert".
- Laufen beide, MUSS der Daemon Ping-Pong erkennen (≥ 3 Eigenwechsel in 2 s) und die eigene Schreibaktivität drosseln.

### 13.4 Shortcuts
- MVP: KDE-Befehlsshortcuts (`clipforge toggle` usw.), Einrichtung durch `clipforge doctor --setup-shortcuts` (Anleitung/Skript, Eingriff nur nach Bestätigung).
- Optional (Ph 3): XDG-GlobalShortcuts-Portal (`ashpd`), mit Fallback auf Befehlsshortcuts.

### 13.5 Paste-Stufen (ADR-006)
| Stufe | Mechanismus | Voraussetzung |
|---|---|---|
| 0 | Zwischenablage setzen + Benachrichtigung | keine |
| 1 | RemoteDesktop-Portal + libei, Taste `Ctrl+V`/`Ctrl+Shift+V` (aus Zielprofil) | Portal-Freigabe, Restore-Token sicher gespeichert (0600 oder Keyring) **[Spike S5]** |
| 2 | uinput | explizite Aktivierung, Rechte |

- Der Daemon wählt die höchste verfügbare Stufe laut Config (`paste.max_stage`), fällt bei Fehlern automatisch zurück und meldet das einmalig.
- Freigabedialog MUSS nur auf ausdrückliche Aktion des Benutzers ausgelöst werden, nie beim Daemonstart.

### 13.6 Quell-App und Fensterkontext
- Kleines **KWin-Skript** (`clipforge-focus`) meldet bei Fokuswechsel `resourceClass`, `caption` (optional, abschaltbar aus Datenschutzgründen) per D-Bus an `org.clipforge.Daemon` (Methode `FocusChanged`).
- Installation durch Daemon beim ersten Start nach Zustimmung; Entfernung per `clipforge doctor --remove-script`.
- Ist das Skript nicht aktiv, laufen alle Funktionen weiter; `source_app` bleibt leer, App-Regeln greifen nicht **[Spike S6]**.

### 13.7 Popup-Positionierung
Reihenfolge der Strategien (erste verfügbare gewinnt, konfigurierbar):
1. **Layer-Shell** (`zwlr_layer_shell_v1`, falls in S0 vorhanden und Toolkit unterstützt)
2. **KWin-Fensterregel** (Position/Platzierung, Vordergrund, nicht in Taskleiste), automatisch erzeugt nach Zustimmung
3. **Zentriert** (Standard-Fallback)

### 13.8 Tray, Benachrichtigungen, Autostart, Paketierung
| ID | Anforderung | Ph |
|---|---|---|
| FR-PLT-001 | Tray via StatusNotifierItem; Zustände: aktiv, pausiert, eingeschränkt, Warnung (Klipper aktiv) | 1 |
| FR-PLT-002 | Benachrichtigungen über freedesktop-Notifications (Paste-Hinweise, Warnungen) | 1 |
| FR-PLT-003 | Autostart: `~/.config/autostart/clipforge.desktop` (XDG), optional systemd-User-Unit `clipforged.service` | 1 |
| FR-PLT-004 | Installation als `.deb` mit `/usr/share/applications/clipforge.desktop` (für KWin-Schnittstellenfreigaben) und eigenem `X-KDE-Wayland-Interfaces`/Restricted-Interfaces-Eintrag, sobald Plasma dies für Data-Control verlangt | 2 |
| FR-PLT-005 | XDG-Pfade: Config `~/.config/clipforge/`, Daten `~/.local/share/clipforge/`, Laufzeit `$XDG_RUNTIME_DIR/clipforge/`, State `~/.local/state/clipforge/` | 1 |
| FR-PLT-006 | Dolphin-Dienstmenü "An ClipForge senden" | 3 |
| FR-PLT-007 | KRunner-Plugin | 4 |
| FR-PLT-008 | X11-Fallback-Backend (XFixes) | 4 |

### 13.9 `clipforge doctor` (Diagnose, normativ)
Prüft und gibt aus (Ampel + Handlungsanweisung): `XDG_SESSION_TYPE`, Plasma-Version, verfügbare Wayland-Globals (`data_control`, `layer_shell`), gewähltes Capture-Backend, Klipper-Status, Portale (`GlobalShortcuts`, `RemoteDesktop`) und Freigabestatus, KWin-Skript-Status, Socket/Rechte, Datenbankintegrität, Dateirechte, belegte Shortcuts.

---

## 14. Sicherheit und Datenschutz

### 14.1 Bedrohungsmodell (Kurz)
| Bedrohung | Maßnahme |
|---|---|
| Passwörter/Secrets landen im Verlauf | Passwort-Hinweis, Secret-Scanner, flüchtige Speicherung, App-Ausschluss |
| Andere lokale Prozesse lesen Daten | Socket 0600 + `SO_PEERCRED`, DB-Datei 0600, optionale DB-/Tresor-Verschlüsselung |
| Agent/MCP liest zu viel | Rechtesystem, Default minimal, Bestätigung, Audit |
| Remote-KI erhält Geheimnisse | `sensitive`-Sperre, Redaction, Bestätigung (FR-AI-006) |
| Prompt-Injection über kopierte Inhalte | Herkunftskennzeichnung, optionaler Muster-Scan, keine automatische Ausführung (FR-SEC-010) |
| Terminal-Paste führt Befehle aus | Warnung bei mehrzeiligem Paste, kein Auto-Enter per Default |
| Fehlbedienung zerstört Daten | Versionen, Papierkorb, Backups, Vorschau |

### 14.2 Anforderungen

| ID | Anforderung | Ph |
|---|---|---|
| FR-SEC-001 | **Secret-Scanner:** erkennt API-Schlüssel (gängige Präfixmuster), Private Keys (PEM), JWT, `.env`-Zeilen, Passwortzuweisungen, IBAN (Prüfsumme), Kreditkarten (Luhn), hohe Entropie (konfigurierbar). Treffer setzen `sensitive=1` | 1 |
| FR-SEC-002 | Als `sensitive` markierte Elemente: Vorschau maskiert, nicht in Popup-Listen im Klartext, kein Export ohne Bestätigung, kein MCP/Remote-KI ohne Bestätigung | 1 |
| FR-SEC-003 | **Redaction (`flt.redact`):** Treffer durch `[REDACTED:<typ>:<n>]` ersetzen; Ergebnis als neue Version | 2 |
| FR-SEC-004 | **Pseudonymisierung mit Rückübersetzung:** Namen/E-Mails/Hostnamen/Pfade → konsistente Platzhalter je Sitzung; Zuordnung verschlüsselt in `redaction_map`; Aktion `redact.restore` ersetzt Platzhalter in LLM-Antwort zurück | 3 |
| FR-SEC-005 | **Tresor:** Elemente mit `vault=1` werden mit XChaCha20-Poly1305 verschlüsselt (Schlüssel aus Passphrase via Argon2id oder aus Secret Service), automatische Sperre nach Inaktivität/Bildschirmsperre | 3 |
| FR-SEC-006 | Optionale Verschlüsselung der gesamten Datenbank (SQLCipher) | 3 |
| FR-SEC-007 | Flüchtige Elemente (`expires_at`) werden zuverlässig gelöscht (inkl. `secure_delete`) | 2 |
| FR-SEC-008 | Keine Telemetrie. Netzwerkzugriff nur durch aktiviertes KI-Plugin oder ausdrücklich konfigurierte externe Befehle | 1 |
| FR-SEC-009 | `audit_log` für MCP-/KI-/Export-Zugriffe auf sensible Daten; Einsicht in UI, Rotation (Default 90 Tage) | 3 |
| FR-SEC-010 | Elemente mit Quelle Browser/Mail SOLLEN beim Einspeisen in Agentenkontexte (Bundles, MCP) als "fremde Quelle" gekennzeichnet werden; optionaler Scan auf typische Injection-Muster | 3 |
| FR-SEC-011 | Konfiguration MUSS Pfad-Whitelist für `{{file:…}}` und externe Befehle erzwingen | 2 |
| FR-SEC-012 | Logs DÜRFEN keine Inhalte von Elementen enthalten (nur IDs, Größen, MIME-Typen), außer im ausdrücklichen Debug-Modus mit Warnung | 1 |
| FR-SEC-013 | API-Schlüssel ausschließlich im Secret Service/KWallet | 3 |

---

## 15. Nichtfunktionale Anforderungen

Messbezug: Referenzgerät (Ryzen 5 3500U, 12 GiB RAM, SSD), Release-Build, 10 000 Elemente (Ø 2 KiB) in der Datenbank.

| ID | Anforderung | Zielwert |
|---|---|---|
| NFR-PERF-001 | Daemon-Leerlauf-RAM (RSS) ohne UI | ≤ 30 MiB |
| NFR-PERF-002 | Daemon-CPU im Leerlauf | < 0,5 % (Durchschnitt über 60 s) |
| NFR-PERF-003 | Erfassung (Event → in DB gespeichert) für Text ≤ 100 KiB | ≤ 30 ms |
| NFR-PERF-004 | Popup sichtbar nach Shortcut (Daemon aktiv, UI-Prozess vorgewärmt oder schlank) | ≤ 200 ms |
| NFR-PERF-005 | Aktionen auf 1 MiB Text (Filter, Regex, Zerlegen, Kombinieren) | ≤ 50 ms (Median) |
| NFR-PERF-006 | Tokenzählung 1 MiB Text | ≤ 300 ms |
| NFR-PERF-007 | Volltextsuche (10 000 Elemente) | ≤ 50 ms |
| NFR-PERF-008 | Start des Daemons bis betriebsbereit | ≤ 500 ms |
| NFR-PERF-009 | Datenbankgröße: Wachstum je 1 000 Textelemente Ø 2 KiB | ≤ 3 MiB (mit zstd) |
| NFR-REL-001 | Kein Datenverlust bei Absturz/Stromausfall (WAL, `synchronous=NORMAL`, Backups) | ja |
| NFR-REL-002 | Daemon MUSS nach Wayland-Verbindungsabbruch (Compositor-Neustart) automatisch neu verbinden (Backoff) | ja |
| NFR-REL-003 | Beschädigte Datenbank: Integritätsprüfung beim Start, Wiederherstellung aus letztem Backup mit Rückfrage | ja |
| NFR-COMP-001 | Läuft auf Plasma 6.3.6; Kompatibilitätstests für 6.4+ in CI/manuell je Plasma-Release | ja |
| NFR-COMP-002 | MSRV und Abhängigkeitsversionen gemäß ADR-010, `cargo deny` (Lizenzen, Advisories) in CI | ja |
| NFR-USE-001 | Alle häufigen Abläufe (Einfügen, Suchen, Pinnen, Ablegen) mit höchstens 3 Tastendrücken nach Popup-Öffnen | ja |
| NFR-I18N-001 | Deutsch und Englisch vollständig; Datum/Zahl nach Locale | ja |
| NFR-MNT-001 | Public API und Aktions-IDs dokumentiert, Changelog nach Keep-a-Changelog, Semantic Versioning | ja |
| NFR-OBS-001 | Strukturierte Logs (`tracing`), Ebenen konfigurierbar, Log-Rotation | ja |

---

## 16. Konfiguration

Datei: `~/.config/clipforge/config.toml` (Änderungen per `clipforge config set` oder UI; Hot-Reload für unkritische Werte).

```toml
[general]
language = "auto"                # auto|de|en
history_max_items = 20000
trash_retention_days = 30
dedup_window_s = 600

[capture]
backend = "auto"                 # auto|ext|wlr
primary_selection = false
mime_allow = ["text/plain;charset=utf-8","text/plain","text/html","text/uri-list","image/png","image/jpeg"]
max_text_bytes = 5242880
max_image_bytes = 10485760
password_hint = "skip"           # skip|ephemeral
rich_text_to_markdown = false
auto_clean = { ansi = false, trailing_ws = false }

[persistence]
restore_on_start = true
echo_guard = true

[paste]
max_stage = 1                    # 0|1|2
confirm_multiline_terminal = true
profiles = { konsole = { keys = "ctrl+shift+v" }, default = { keys = "ctrl+v" } }

[popup]
position = "auto"                # auto|layer_shell|window_rule|center
size = [720, 520]

[tokens]
heuristic = "chars_per_token=4"  # nur für Profile ohne exakten Zähler
profiles = [
  { name = "claude",  method = "estimate", context = 200000, price_in = 0.0, price_out = 0.0 },
  { name = "gpt",     method = "tiktoken:o200k_base", context = 128000 },
  { name = "llama",   method = "estimate", context = 128000 }
]

[security]
secret_scan = true
entropy_threshold = 4.2
vault_autolock_min = 10
template_allowed_roots = ["~/projects", "~/notes"]
external_commands = []           # Whitelist: [{name="jq", path="/usr/bin/jq"}]

[ai]
enabled = false
endpoints = []                   # [{name, kind="local|remote", url, model}]

[mcp]
enabled = false
allowed_folders = ["agent_ctx"]

[backup]
enabled = true
interval = "daily"
keep = 7
encrypt = false
```

Preisangaben und Kontextgrößen in `tokens.profiles` sind **Benutzerdaten** und werden nicht fest im Programm hinterlegt (ändern sich häufig).

---

## 17. Test- und Qualitätsstrategie

| Ebene | Inhalt | Werkzeuge |
|---|---|---|
| Unit | jede Aktion mit Tabellen-Tests (Eingabe, Parameter, erwartete Ausgabe), Randfälle (leer, riesig, UTF-8-Sonderfälle, CRLF) | `cargo test` |
| Property | Invarianten: verlustfreie Aktionen sind umkehrbar bzw. erhalten Inhalt (`merge ∘ split = id` unter definierten Bedingungen), Idempotenz (`cmp.whitespace` zweimal = einmal), Fence-Sicherheit | `proptest` |
| Golden Files | reale Beispiele (Terminal-Output, Stacktraces, Markdown, YAML, XML, Chat-Exporte) mit erwarteter Ausgabe | `insta` |
| Fuzzing | Parser (Vorlagen, Pipelines, Abfragesyntax, Markdown-Offsets) | `cargo-fuzz` |
| Integration | Daemon + CLI + IPC gegen echte SQLite; Capture-Logik gegen **simulierten Wayland-Server** (Protokoll-Mock) | Test-Harness |
| Plattform (manuell/halbautomatisch) | Checkliste auf realem Plasma: Capture, Persistenz nach App-Schließen, Shortcuts, Paste-Stufen, Tray, Autostart, Klipper-Koexistenz | Testplan `docs/platform-tests.md` |
| Performance | Benchmarks für NFR-PERF (Aktionen, Suche, Erfassung) mit Schwellenwert-Prüfung | `criterion` |
| Sicherheit | Secret-Scanner-Testkorpus (positive/negative), Socket-Rechte, Pfadlimits, Redaction-Round-Trip | Unit/Integration |
| Regression Plasma | bei jedem Plasma-Update: `clipforge doctor` + Plattformtests | manuell |

**Qualitätskriterien (Merge-Voraussetzung):** `cargo fmt --check`, `cargo clippy -- -D warnings`, alle Tests grün, `cargo deny check`, Abdeckung der Kernmodule (`cf-actions`, `cf-store`, `cf-template`, `cf-pipeline`) ≥ 80 % Zeilenabdeckung.

---

## 18. Build, Paketierung, Release

| ID | Anforderung |
|---|---|
| FR-REL-001 | Reproduzierbarer Build per `cargo build --release --locked` |
| FR-REL-002 | Paketformat `.deb` (Debian 13/MX 25), enthält Binaries, `.desktop`, Autostart-Vorlage, Manpages, Shell-Completion (bash/zsh/fish) |
| FR-REL-003 | Optional AppImage (ohne `.desktop`-Freigaben für KWin eingeschränkter Schnittstellen, daher nachrangig) |
| FR-REL-004 | Versionierung SemVer; Datenbankschema-Version getrennt (`user_version`) |
| FR-REL-005 | CI: Build, Tests, Lint, `cargo deny`, Benchmarks (nightly, nicht blockierend) |
| FR-REL-006 | Dokumentation: `README`, `docs/api.md`, `docs/actions.md` (aus Registry generiert), `docs/platform-tests.md`, `docs/security.md` |

**Build-Abhängigkeiten (zu verifizieren, Debian 13):** Rust (`rustup`), `pkg-config`, `libwayland-dev`, `libsqlite3-dev` (oder gebündelt), bei Qt-Variante `qt6-base-dev`, `qt6-declarative-dev`, `layer-shell-qt`-Entwicklungspakete.

---

## 19. Meilensteine und Abnahme

### Phase 0: Spike (siehe `wayland-spike-mx25-plasma-6.3.md`, Schritte S0-S7)
**Definition of Done:** Berichtstabelle mit Ergebnissen aller Spike-Schritte; ADR-004 (Toolkit) und ADR-006 (Paste-Stufen) mit Messwerten entschieden; `clipforge doctor` in erster Fassung.

### Phase 1: MVP
**Umfang:** FR-ARC-*, FR-CAP-001..004/006/007/009/013, FR-PER-001..004/006, FR-DAT-*, FR-ORG-001..006/008/010/016, FR-ACT-001..009 plus alle Aktionen mit Ph=1, FR-ENG-*, FR-TPL-001/002, FR-SRC-001/002/005/006, FR-STA-001/010/011/017/020/022, FR-PST-001..003/006, FR-SEC-001/002/008/012, FR-UI mit Ph=1, FR-CLI-001..004, FR-PLT-001..003/005, NFR-*.
**Abnahme (Auszug):**
1. Kopieren aus Firefox, Kate, Konsole; Quell-App schließen; Einfügen funktioniert weiterhin.
2. Passwort aus KWalletManager erscheint nicht im Verlauf.
3. `Meta+V` öffnet Popup in ≤ 200 ms, Suchfeld hat Fokus, Enter legt Element in Zwischenablage mit Benachrichtigung.
4. Ein 1-MiB-Log wird per Aktion `flt.ansi` + `cmp.truncate` in ≤ 50 ms verarbeitet, Vorschau zeigt Token-Einsparung (mit "≈").
5. Rückgängig stellt die Vorversion wieder her.
6. Daemon-RSS ≤ 30 MiB nach 1 h Betrieb mit 100 Kopiervorgängen.

### Phase 2: Power
**Umfang:** alle Ph=2-Anforderungen (Pipelines, Stapel, Konvertierungen, Sammlungen/Regeln, Redaction, Export/Import, Ordnersync-Vorbereitung, Paste Stufe 1).
**Abnahme (Auszug):** Pipeline `terminal-to-prompt` per Shortcut; Batch auf 500 Elemente mit Fortschritt und Gesamtundo; `split.tokens` erzeugt Chunks ≤ Limit ohne Zerschneiden von Codeblöcken; Auto-Einfügen in Kate, Firefox, Konsole (Ctrl+Shift+V).

### Phase 3: Agenten-Ökosystem
**Umfang:** Ph=3 (MCP, Agent-Dateien, Prompt-Editor/Linter, Antwortverarbeitung, KI-Plugin, Tresor, Pseudonymisierung).
**Abnahme (Auszug):** Agent kann über MCP nur `agent_ctx` lesen; Zugriff auf anderen Ordner löst Bestätigung aus; Pseudonymisierungs-Round-Trip stellt Originalwerte vollständig wieder her; `CLAUDE.md`/`AGENTS.md`/`GEMINI.md` werden aus einer Regelquelle erzeugt.

### Phase 4: Kür
Skripting, WASM-Plugins, KRunner, semantische Suche, OCR, X11-Backend, Rest.

---

## 20. Risiken und offene Punkte

| Nr. | Risiko / offener Punkt | Gegenmaßnahme | Entscheidung bis |
|---|---|---|---|
| R1 | Protokolländerungen bei Plasma-Updates (wlr → ext, eingeschränkte Schnittstelle) | Doppel-Backend, `.desktop`-Freigabe, Plattformtests je Release | laufend |
| R2 | Portal-Freigabe nicht dauerhaft (Restore-Token auf KDE) | Stufe 0 als Standard, Test in S5 | Ende Phase 0 |
| R3 | Fokus-/Positionierungsprobleme des Popups | Layer-Shell/Fensterregel/Zentrierung, Test in S4 | Ende Phase 0 |
| R4 | Exakte Token-Zahlen für Claude/Gemini offline nicht garantiert | Kennzeichnung "≈", konfigurierbare Profile, optional exakter Zähler per Anbieter-API im KI-Plugin | Phase 1 |
| R5 | Toolkit-Entscheidung (Qt/`cxx-qt` vs. Slint) | Messung in S4 | Ende Phase 0 |
| R6 | Lizenzfragen (z. B. GPL-Crates, Slint-Lizenz) | `cargo deny`, Prüfung vor Aufnahme | vor Phase 1 |
| R7 | Datenmodell: Referenz vs. Kopie bei Ordnern | Referenz als Standard (FR-ORG-003), Kopie per Option | beschlossen |
| R8 | Klipper-Verlaufsformat/Importformate nicht untersucht | Vor Umsetzung FR-IMP-002 recherchieren | Phase 3 |
| R9 | Primary-Selection-Verhalten auf KWin 6.3 | Testen in Phase 0/1 | Phase 1 |
| R10 | Umgang mit sehr großen Bildern/Binärdaten im Speicher | Limits, verzögertes Rendern | Phase 2 |

---

## Anhang A: Standardinhalte

### A.1 Standardordner
Siehe Kap. 5.4.

### A.2 Mitgelieferte Filter-Sets (Auszug)
`terminal-clean` (ANSI, Prompt-Zeichen, Wiederholungen), `web-text-clean` (Links, Bilder, HTML-Reste), `code-bare` (Kommentare, Leerzeilen), `log-core` (Fehlerzeilen + Kontext ±3).

### A.3 Mitgelieferte Pipelines
1. `terminal-to-prompt` (Terminal → Prompt-fertig)
2. `web-to-md-compact` (HTML → kompaktes Markdown)
3. `reply-code-only` (Chat-Antwort → nur Code speichern)
4. `notes-to-briefing` (mehrere Notizen → ein Briefing)
5. `log-to-error-core` (Log → Fehlerkern)
6. `long-file-to-chunks` (lange Datei → nummerierte Chunks)

### A.4 Mitgelieferte Vorlagen (Startersammlung, Ph 2)
Code-Review, Bug-Analyse, Refactoring-Auftrag, Testgenerierung, Zusammenfassung, Übersetzung, Umformulierung, Meeting-Notizen → Aufgaben, Agent-Auftrag (Ziel, Randbedingungen, Akzeptanzkriterien, Nicht-Ziele), Handoff/Zwischenbericht, System-Prompt-Gerüst, Commit-Message, PR-Beschreibung, Issue-Vorlage.

### A.5 Beispielvorlage

```markdown
---
name: Agent-Auftrag
description: Strukturierter Auftrag für Coding-Agenten
tags: [agent, auftrag]
target_models: [claude, gemini]
---
<task>
{{input:Ziel in einem Satz}}
</task>

<context>
{{#each stack}}
### {{this.title}}
{{this.text}}
{{/each}}
</context>

<constraints>
{{input:Randbedingungen|default=Keine neuen Abhängigkeiten.}}
</constraints>

<acceptance_criteria>
{{input:Akzeptanzkriterien}}
</acceptance_criteria>

{{#if tests}}<tests>{{tests}}</tests>{{/if}}
```

---

## Anhang B: Nachverfolgbarkeit (Katalog → Spezifikation)

| Katalogabschnitt | Spezifikationsabschnitt |
|---|---|
| 1 Datenmodell | Kap. 5 |
| 2 Erfassung | Kap. 6.1, 6.2, 13.1-13.3 |
| 3.1-3.13 Aktionen | Kap. 6.4, 7 |
| 4 Paste/Ausgabe | Kap. 6.9, 13.5 |
| 5 LLM/Agenten | Kap. 6.10, 11.4 |
| 6 Pipelines | Kap. 6.5, 8 |
| 7 Suche | Kap. 6.7, 10 |
| 8 GUI | Kap. 12 |
| 9 KDE/Linux | Kap. 13 |
| 10 CLI/API | Kap. 11 |
| 11 Import/Export | Kap. 6.11 |
| 12 Sicherheit | Kap. 14 |
| 13 Zusatzideen | Phase 3/4, Kap. 19 |
| 14 Priorisierung | Kap. 19 |
| 15 Rust-Architektur | Kap. 4 |
| 16 Offene Entscheidungen | Kap. 4.4 (ADR), Kap. 20 |

## Anhang C: Offene Spezifikationslücken (bewusst nicht festgelegt)
- Exakte UI-Gestaltung (Wireframes) folgt nach Toolkit-Entscheidung (ADR-004).
- Konkrete Secret-Muster und Testkorpus werden im Repository `docs/security.md` geführt und versioniert.
- Vollständiges API-Schema (JSON-Schema je Methode) wird aus dem Code generiert und ist nicht Teil dieses Dokuments.
- Importformate fremder Zwischenablagemanager sind noch nicht untersucht (R8).
