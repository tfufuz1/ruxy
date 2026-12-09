# ruxy: Spezifikation

**Version:** 1.0
**Stand:** 09.12.2026
**Status:** normativ für Produkt, Funktionsumfang, Schnittstellen und Abnahme. Architektur und Umsetzung stehen in `docs/architektur/architektur.md`, Entscheidungen in `docs/architektur/adr/`, der Anforderungswortlaut in `anforderungen.md`.

Diese Datei ersetzt die vier Ausgangsdokumente im Archiv (`docs/archiv/ausgangsdokumente/`). Sie fasst sie zusammen, korrigiert Widersprüche und legt fest, was verbindlich gilt.

---

## 0. Dokumentsteuerung

### 0.1 Geltung und Rangfolge

Bei Widersprüchen gilt diese Reihenfolge:

1. **ADR-Register** (`docs/architektur/adr/`). Eine Entscheidung dort überschreibt alles darunter.
2. **Diese Spezifikation.**
3. **Anforderungskatalog** (`anforderungen.md`). Er enthält den Wortlaut der Anforderungen.
4. **Architektur** (`docs/architektur/architektur.md`).
5. **Archiv** (`docs/archiv/ausgangsdokumente/`). Nur Hintergrund und Begründung, nicht normativ.

### 0.2 Normative Sprache

- **MUSS** / **MUSS NICHT**: verbindlich, Abweichung braucht ein ADR.
- **SOLL** / **SOLL NICHT**: Regel, Abweichung nur mit begründetem Vermerk im Code oder Plan.
- **KANN**: freigestellt.

### 0.3 Kennzeichnung

- **[belegt]** durch Quelldokumente oder Registry-Abfrage gestützt.
- **[Schluss]** Folgerung, nicht direkt belegt.
- **[offen]** muss in einem Spike oder einer Messung geklärt werden.
- **[umgesetzt]** im Code dieses Stands vorhanden und getestet.

### 0.4 Anforderungs-IDs

Jede Anforderung hat eine stabile ID nach dem Schema `PRÄFIX-GRUPPE-NNN` (z. B. `FR-ARC-001`, `NFR-PERF-001`). Die Gruppen stehen im Katalog. IDs werden nie umnummeriert. Gestrichene Anforderungen erhalten den Vermerk `entfällt`.

---

## 1. Produkt

### 1.1 Ziel

ruxy ist ein Zwischenablage-Manager für KDE Plasma 6 unter Wayland. Er macht die Zwischenablage zu einer aktiven Werkbank für Text: Kopierte Inhalte landen in Ordnern, lassen sich zerlegen, kombinieren, filtern, transformieren, zählen und als Vorlage wiederverwenden.

Der Schwerpunkt liegt auf der Arbeit mit Sprachmodellen und Agenten. Das Werkzeug soll Prompts und Kontext effizienter und kontextschonender machen, etwa durch Token-Schätzung, Komprimierung und Zerlegung in Chunks.

### 1.2 Einsatz und Zielgruppe

- **Zielgruppe:** eine Person, die täglich mit Sprachmodellen, Chatbots (z. B. Claude im Web, ChatGPT) und Coding-Agenten (z. B. Claude Code, Gemini Antigravity) arbeitet und Text in großem Umfang kopiert.
- **Zielsystem:** MX Linux 25.3 (Debian 13), KDE Plasma 6.3.6, Wayland, Ryzen 5 3500U, 12 GiB RAM.
- **Betrieb:** privat, lokal, ohne Konto und ohne Cloud.
- **Dateiformate:** Schwerpunkt Markdown und Plain-Text. Ergänzend YAML, TOML und XML. Andere Formate sind Zugabe.

### 1.3 Nicht-Ziele in Version 1

- Keine Synchronisation mit Cloud-Diensten, keine Konten.
- Keine Telemetrie und kein automatischer Netzwerkzugriff. Netzfunktionen sind einzeln aktivierbar (Kap. 8).
- Kein Ersatz für Texteditoren oder Office-Anwendungen. Der eingebaute Editor deckt Bearbeitung ab, nicht Textsatz.
- Keine Bildbearbeitung über den Schnell-Weichzeichner und den Farbinspektor hinaus.
- Kein X11-Backend. Es ist für Phase 4 vorgesehen.
- Keine Verschlüsselung der Datenbank im MVP (ADR-014, vorgeschlagen).
- Kein Plugin-System vor Phase 4.

### 1.4 Vergleichsmaßstab

Die Ausgangsdokumente nennen als Vorbilder CopyQ, Obsidian, Kate-Textbausteine, KWrite, VS-Code-Textbausteine und Dolphin. Aus CopyQ kommt das Prinzip der Elementliste mit Ordnern. Aus den Textbausteinen kommen Vorlagen mit Platzhaltern.

---

## 2. Begriffe

| Begriff | Bedeutung |
|---|---|
| **Element** (`item`) | Ein kopierter Inhalt. Trägt Metadaten wie Titel, Tags, Farbe und Herkunft. |
| **Version** (`version`) | Ein unveränderlicher Zustand eines Elements. Jede Änderung erzeugt eine neue Version (ADR-009). |
| **Repräsentation** (`representation`) | Die gespeicherte Form einer Version, z. B. `text/plain;charset=utf-8`. Große Repräsentationen liegen als Blob. |
| **Ordner** (`folder`) | Struktur, die Elemente enthält. Systemordner haben feste Schlüssel (Kap. 5.4). |
| **Sammlung** (`collection`) | Gespeicherte Abfrage oder manuelle Liste über Elemente (Phase 2). |
| **Aktion** | Zustandslose Transformation eines Elements oder Batches, mit Vorschau und Rückgängig. |
| **Pipeline** | Abfolge von Aktionen, als YAML-Datei gespeichert (Phase 2). |
| **Vorlage** | Text mit Platzhaltern, der beim Einfügen gefüllt wird (Phase 1 minimal, Phase 2 voll). |
| **Chip** | Vorschlag im Ersetzen-Dialog: ein häufiges Wort mit Anzahl. |
| **Kreuztausch** | Gleichzeitiger Tausch zweier Wörter in einem Durchlauf. |
| **Besitz** | Der Daemon hält die aktuelle Auswahl der Zwischenablage und bedient Anfragen anderer Anwendungen (ADR-016). |
| **Herkunftsmarke** | MIME-Typ `application/x-ruxy-origin`, der eigene Angebote kennzeichnet (ADR-017). |
| **Magazin** | Warteschlange, die bei jedem Einfügen das nächste Element bereitstellt (Kap. 3.4 der Architektur). |
| **Paste-Stufe** | Stufe der Einfüge-Automatik: 0 Benachrichtigung, 1 simuliertes Ctrl+V, 2 uinput (ADR-006). |
| **Token-Schätzung** | Ungefähre Tokenzahl für ein Sprachmodell. Wird immer mit „≈“ angezeigt (FR-STA-020). |

---

## 3. Funktionsumfang

### 3.1 Funktionsfamilien

Die Tabelle ordnet jede Familie einer Phase und einem Crate zu. Der Anforderungskatalog führt die Einzelanforderungen.

| Familie | Inhalt | Phase | Crate(s) |
|---|---|---|---|
| Erfassung | Kopieren aus allen Anwendungen, Dedup, Größenlimits, Passwort-Gate, Pause | 1 | `ruxy-capture`, `ruxy-detect` |
| Persistenz | Besitz der Auswahl, Papierkorb, Versionen, Backup | 1 | `ruxy-store` |
| Organisation | Ordner, Pins, Tags, Umbenennen, Sortieren, Sammlungen, dynamische Regeln | 1 (Teil), 2 | `ruxy-store`, `ruxyd` |
| Suche | Volltextsuche (FTS5), Filter, Vorschläge | 1 (Teil) | `ruxy-store` |
| Aktionen | Duplizieren, Zerlegen, Kombinieren, Filtern, Formatieren, Extrahieren, Komprimieren, Ersetzen mit Chips | 1 | `ruxy-actions`, `ruxy-text` |
| Statistik | Zeichen, Wörter, Zeilen, Lese- und Sprechzeit, Token-Schätzung, Lesbarkeit | 1 (Teil), 2 | `ruxy-text`, `ruxy-tokens` |
| Paste | Einfügen mit Stufen 0 und 1, Magazin | 1 (Stufe 0), 2 (Stufe 1) | `ruxy-platform`, `ruxyd` |
| Vorlagen | Minimale Vorlagen, Platzhalter-Jäger, Slot-Filler | 1 (minimal), 2 | `ruxy-template` |
| Pipelines | YAML-Ketten, Trockenlauf, Aufzeichnen | 2 | `ruxy-pipeline` |
| Zerlegen visuell | Schnittmarken im Vorschaufenster, Muster wie Zeitstempel und Kapitel | 2 | `ruxy-actions`, `ruxy-ui` |
| Historie und Diff | Zeitschieberegler, Wort- und Zeilen-Diff | 2 | `ruxy-ui`, `ruxy-text` |
| Anonymisierung | Konsistente Platzhalter, verschlüsselte Zuordnung, Rückübersetzung | 2 | `ruxy-actions`, `ruxy-store` |
| Strukturformate | YAML, TOML, XML verlustarm | 2 | `ruxy-actions` |
| Agenten | MCP-Server, Agenten-Dateien aus einer Regelquelle, Prompt-Editor | 3 | `ruxy-mcp` |
| Tresor | Verschlüsselte Elemente, sicheres Löschen | 3 | `ruxy-store` |
| KI-Plugin | `ai.*`, deaktiviert per Default | 3 | Plugin |
| Kür | OCR, Farbinspektor, Rechnen und Einheiten, Skripting, WASM, KRunner, X11 | 4 | verschiedene |

### 3.2 Originelle Funktionen mit Priorität

Aus den Ausgangsdokumenten sind diese Funktionen als Kern festgelegt. Die Chips gehören in den MVP, weil spätere Aktionen davon profitieren.

| Funktion | Beschreibung | Phase |
|---|---|---|
| **Ersetzen mit Chips** | Häufige Wörter, Wortgruppen und Zahlen als anklickbare Chips, sortiert nach Anzahl. Klick hebt Treffer hervor. | 1 |
| **Kreuztausch** | Ziehen eines Chips auf einen anderen tauscht beide Begriffe in einem Durchlauf. | 1 (Ziehen: 2) |
| **Häufigkeitsregler** | Markiert Begriffe über einem Schwellwert. | 2 |
| **Zerlegen nach Struktur** | Tabellen in Spalten oder Zeilen, Fließtext in Sätze, Absätze oder Zitate, gemischte Inhalte in Ströme (z. B. URLs getrennt vom Rest). | 1 (Grundformen), 2 (Muster) |
| **Visueller Schnittmodus** | Klick zwischen Zeichen setzt Schnittmarken. | 2 |
| **Kombinieren** | Trennzeichen, Reißverschluss paarweise, Verschmelzen mit Dublettenentfernung. | 1 |
| **Einfüge-Magazin** | Mehrere Elemente werden als Serie geladen, jedes Einfügen liefert das nächste. | 1 (Befehl), 2 (Automatik) |
| **Kontextbewusste Transformation** | Umbruch- und Silbentrennung aus PDF-Text lösen, Schreibweisen wechseln, Zeilen drehen oder mischen, Tabellen kippen. | 1 (Grundformen) |
| **Zähler-Abzeichen** | Anzahl von E-Mails, Telefonnummern, IBANs, URLs je Element. Klick extrahiert dedupliziert. | 1 (URL, E-Mail, Zahl, Datum) |
| **Anonymisieren und Zurückübersetzen** | Konsistente Platzhalter, Zuordnung nur lokal und verschlüsselt. | 2 |
| **Statistik** | Lese- und Sprechzeit, Token-Schätzung, Lesbarkeit, Sprache, Warnungen zu unsichtbaren Zeichen und Kodierung. | 1 (Grundwerte) |
| **Komprimieren** | Regler für Füllwörter, Zeichenlimit, Entfernen von Code-Kommentaren. | 1 (Grundformen), 2 (Regler) |
| **Mikro-Historie** | Jede Änderung ist eine Version. Rückgängig und Abzweigen als Kopie. | 1 (Rückgängig), 2 (Schieberegler) |
| **Duplizieren mit Zähler** | Kopien mit hochgezählten Nummern, Daten oder Versionen. | 1 |
| **Vorlagen aus Text** | Markierte Wörter werden zu benannten Variablen. | 2 |
| **Pinnen** | Dauerhaft, zeitgesteuert (z. B. eine Stunde) oder pro Anwendung. | 1 (dauerhaft), 2 (weitere Modi) |
| **Dynamische Ordner** | Regeln nach Quell-App, Webseite, Schlüsselwort oder Dateityp. | 2 |
| **Sprechende Titel** | Titelvorschlag aus Überschrift, Funktionsname oder Kernaussage. Unterscheidung bei Dubletten. | 2 |
| **Aktions-Rekorder** | Kette aus Aktionen als Pipeline, auf Knopf oder Tastenkürzel. | 2 |
| **Lokale Texterkennung** | OCR für kopierte Bilder. | 4 |
| **Rechnen und Umrechnen** | Summen, Währungen, Einheiten, Zeitzonen als Zusatz-Chip. | 4 |

### 3.3 Aktionskatalog

Aktions-IDs folgen dem Schema `präfix.name` in Kleinbuchstaben (ADR-018, Test in `ruxy-actions`).

**Präfixe:** `dup` Duplizieren, `split` Zerlegen, `merge` Kombinieren, `flt` Filtern, `fmt` Formatieren, `ext` Extrahieren, `cmp` Komprimieren, `replace` Ersetzen, `stats` Statistik, `red` Anonymisieren, `org` Ordnen, `tpl` Vorlagen, `ai` KI-Plugin.

**Kernsatz MVP (Phase 1), alle mit Vorschau, Rückgängig und Golden-File-Test:**

| ID | Zweck |
|---|---|
| `dup.copy`, `dup.counter` | Kopie, Kopie mit Zähler |
| `split.lines`, `split.paragraphs`, `split.headings`, `split.sentences` | Zerlegen |
| `merge.join`, `merge.zip`, `merge.dedupe` | Kombinieren |
| `flt.ansi`, `flt.dedupe_lines`, `flt.line_filter` | Filtern |
| `fmt.case`, `fmt.unwrap_lines` | Schreibweise, Umbrüche (PDF) |
| `ext.urls`, `ext.emails`, `ext.numbers`, `ext.dates` | Extrahieren mit Zähler |
| `cmp.whitespace`, `cmp.truncate` | Komprimieren |
| `wrap.codeblock` | Codeblock um Text |
| `replace.swap` | Kreuztausch (Ersetzen mit Chips) |
| Minimalvorlage | FR-TPL-001 und FR-TPL-002 |

**Stand im Code dieses Commits:** `split.lines` und `replace.swap` sind umgesetzt. Die übrigen IDs stehen auf der Roadmap (Kap. 9).

Kategorien und Flags (`lossy`, `deterministic`) sind Teil der Metadaten jeder Aktion. Verlustbehaftete Aktionen zeigen vor dem Ausführen eine Warnung und verlangen Bestätigung (FR-ACT-004).

---

## 4. Datenmodell

### 4.1 Grundlage

Das Schema der Gesamtspezifikation (Kap. 5.2) ist Grundlage. Die Korrekturen D-1 bis D-10 gelten verbindlich. Sie sind in der Migration `crates/ruxy-store/migrations/0001_initial.sql` umgesetzt.

| Nr. | Korrektur | Grund | Stand |
|---|---|---|---|
| D-1 | `representation` hat `blob_hash` und `size`. `data` darf `NULL` sein, wenn ein Blob existiert. Schwelle 256 KiB. | K-06 | **umgesetzt** (Schema). Blob-Ablage im Code fehlt (Kap. 4.4). |
| D-2 | Tabelle `blob(hash, codec, size, refcount)` | Dubletten kosten nichts | **umgesetzt** (Schema) |
| D-3 | `item_fts` contentless mit `contentless_delete=1`. Pflege in derselben Transaktion. | K-07 | **umgesetzt** |
| D-4 | Jedes Element hat mindestens einen Ordner. Erzwungen in der Anwendung. | SQL kann es nicht | **umgesetzt** für Erfassung |
| D-5 | `version.origin` und `version.origin_ref` statt `created_by`. | Abfragen ohne Parsing | **umgesetzt** |
| D-6 | `CHECK`-Constraints für `kind` aus der Enum. | Drift verhindern | **umgesetzt** |
| D-7 | Tabelle `use_event` | Sortierung nach Verwendung | **umgesetzt** (Schema) |
| D-8 | `pin(item_id, mode, until, app)` mit `mode ∈ {permanent, timed, app}` | Zeit- und App-Pins | **umgesetzt** (Schema) |
| D-9 | Versionsgrenze 50 mit expliziter, auditierter Zusammenfassung. Original (`seq = 1`) bleibt. | ADR-009 | offen (M6) |
| D-10 | Migrationen als nummerierte SQL-Dateien. Backup vor jeder Migration. | Wartbarkeit | Dateien **umgesetzt**, Backup offen (M6) |

### 4.2 Systemordner

Neun Systemordner mit festen IDs (`sys-inbox`, `sys-pinned`, `sys-stack`, `sys-prompts`, `sys-agent_ctx`, `sys-snippets`, `sys-results`, `sys-trash`, `sys-vault`). Sie werden bei der Migration angelegt. Sie dürfen nicht gelöscht werden (Spec 5.4).

### 4.3 PRAGMA-Satz

`journal_mode=WAL`, `synchronous=NORMAL`, `foreign_keys=ON`, `busy_timeout=5000`. `secure_delete=ON` gilt nur für Tresor-Zeilen (FR-DAT-009), nicht global.

### 4.4 Bekannte Lücke: Blob-Ablage

Texte über 256 KiB (`max_inline_repr_bytes`) werden vom Speicher derzeit mit `E_UNSUPPORTED` abgelehnt und nicht gekürzt. Die Dateiablage unter `blobs/ab/<sha256>` ist für Meilenstein M1 vorgesehen. Bis dahin gilt: Große Inhalte gehen verloren, wenn sie erfasst werden. Die Erfassungspipeline muss diesen Fehler sichtbar melden und darf den Besitz der Auswahl nicht aufgeben (Kap. 4 der Architektur).

---

## 5. Schnittstellen

### 5.1 IPC (ADR-003)

- **Transport:** Unix-Socket `$XDG_RUNTIME_DIR/ruxy/ruxy.sock`, Verzeichnis 0700, Socket 0600.
- **Authentifizierung:** `SO_PEERCRED`, nur gleiche UID.
- **Rahmung:** JSON-RPC 2.0, eine Nachricht pro Zeile (NDJSON), UTF-8. Höchstens 16 MiB je Nachricht. Größere Inhalte über `blob.read` und `blob.write` in Stücken bis 1 MiB.
- **Handshake:** Der Client sendet `hello` mit `client`, `api_version` und `features`. Der Daemon antwortet mit `daemon_version`, `api_version` und `capabilities`. Unterschiedliche Hauptversionen führen zu `E_UNSUPPORTED`.
- **Fehlerobjekt (FR-API-004):** Die JSON-RPC-Zahl `code` ist für fachliche Fehler fest `-32000`. Der stabile Code aus Kap. 5.2 steht in `data.code` (z. B. `E_PARAM`). Dazu kommen `data.field`, `data.line` und `data.hint`. Diese Präzisierung ist eine Klarstellung zu FR-API-004, weil JSON-RPC eine Zahl verlangt.
- **Ereignisse:** `item.added`, `item.updated`, `item.removed`, `clipboard.changed`, `stack.changed`, `capture.state`, `job.progress`, `job.done`. Jedes Ereignis trägt eine monotone `seq`.

**Umsetzung in diesem Stand [umgesetzt]:** Nachrichtentypen, Fehlerobjekt, NDJSON-Rahmung mit Größenprüfung, Handshake-Typen und Versionsprüfung (`ruxy-ipc`). **Nicht umgesetzt:** Socket, Verbindungsverwaltung, Worker-Pool, Ereignisse.

### 5.2 Methoden

Die vollständige Liste führt `docs/api.md`, die generiert wird (Kap. 12). Gruppen gemäß Spec 11.2: `item.*`, `folder.*`, `tag.*`, `collection.*`, `action.*`, `job.*`, `pipeline.*`, `template.*`, `stack.*`, `slot.*`, `search.*`, `stats.*`, `tokens.*`, `paste.*`, `daemon.*`, `config.*`, `backup.*`, `export.*`, `import.*`, `ui.*`.

Jede Methode kennzeichnet `idempotent: true/false` (FR-API-001). Schreibende Methoden akzeptieren `client_op_id`. Wiederholung mit gleicher ID liefert das erste Ergebnis. Listen paginieren über Cursor (`after_id`, `limit`), nie über Offsets.

### 5.3 Fehlercodes (Kap. 7.2, stabil)

`E_INVALID_INPUT`, `E_PARAM`, `E_TIMEOUT`, `E_LIMIT`, `E_CANCELLED`, `E_NOT_FOUND`, `E_CONFLICT`, `E_PERMISSION`, `E_UNSUPPORTED`, `E_INTERNAL`, `E_NETWORK` (nur `ai.*`). Die Zeichenfolgen stehen in `ruxy_core::ErrorCode` und sind per Test festgeschrieben.

### 5.4 CLI

| Befehl | Zweck | Stand |
|---|---|---|
| `ruxy --version` | Version und IPC-API | **umgesetzt** |
| `ruxy actions` | Eingebaute Aktionen auflisten | **umgesetzt** |
| `ruxy doctor` | Versionen, Aktionsanzahl, Datenbankpfad | **umgesetzt** (Teil) |
| `ruxy add`, `ruxy list`, `ruxy get`, `ruxy status` | Elemente über IPC | M1, offen |
| `ruxy toggle`, `ruxy paste-next`, `ruxy slot N`, `ruxy pause` | Bedienung und Shortcuts | M5, offen |
| `ruxy doctor` (vollständig, Spec 13.9) | Sitzung, Protokolle, Klipper, Portale, KWin, Socket, DB | M5, offen |

Exit-Codes: `0` Erfolg, `1` Fehler, `2` Verwendungsfehler, `3` Daemon nicht erreichbar (FR-CLI-001).

`ruxyd --version` und `ruxyd --check [PFAD]` sind umgesetzt. `--check` öffnet die Datenbank, führt Migrationen aus und prüft mit `PRAGMA quick_check` (NFR-REL-003).

### 5.5 Oberfläche

Die Fenster sind Popup, Hauptfenster, Befehlspalette (`Ctrl+K`) und Dialoge. Die Parameterformulare entstehen aus dem `ParamSchema` der Aktion. Eine neue Aktion braucht dadurch keinen eigenen UI-Code (Kap. 7 der Architektur).

Das Toolkit ist noch nicht gewählt. Das Gate S4 entscheidet (ADR-004). Standardschriften werden über das Feature `default_fonts` aktiviert.

---

## 6. Plattform und KDE-Integration

### 6.1 Erfassung (FR-CAP, PLT)

- **Protokollwahl:** Der Daemon prüft beim Start, ob `ext_data_control_manager_v1` verfügbar ist. Falls nicht, wird `zwlr_data_control_manager_v1` genutzt. Falls keines vorhanden ist, läuft er im Modus `restricted` ohne Erfassung und zeigt das im Tray (Gesamtspezifikation im Archiv, Kap. 13.1).
- **Besitz zuerst (ADR-016):** Nach vollständigem Lesen der Repräsentationen setzt der Daemon die Auswahl aus dem Speicher neu. Erst danach schreibt er in die Datenbank.
- **Herkunftsmarke (ADR-017):** Eigene Angebote tragen `application/x-ruxy-origin`. Solche Angebote werden nie erneut erfasst.
- **Passwort-Gate (FR-CAP-004):** Hinweis `x-kde-passwordManagerHint = secret` verwirft den Eintrag oder speichert ihn flüchtig für höchstens 60 Sekunden. Die Quelle behält den Besitz.
- **Klipper-Koexistenz (K-11, FR-PER-004):** Beim Start prüft der Daemon, ob Klipper läuft. Die Warnung zeigt eine Anleitung.

### 6.2 Einfügen (ADR-006)

| Stufe | Mechanismus | Standard |
|---|---|---|
| 0 | Auswahl setzen, Benachrichtigung | ja |
| 1 | Auswahl setzen, libei sendet Ctrl+V | nach S5 |
| 2 | uinput | nur auf Wunsch |

Das Einfüge-Magazin nutzt das `send`-Ereignis der eigenen Auswahl als Signal, wenn Stufe 1 oder S5b es erlaubt. Die Stufe 0 mit `ruxy paste-next` ist der robuste Rückfall (Kap. 3.4 der Architektur).

### 6.3 Fokus und Quell-App

Ein KWin-Skript (`ruxy-focus`) meldet Fokuswechsel per D-Bus. Die Latenz soll unter 50 ms liegen (S6). Fehlt das Skript, bleibt `source_app` leer und App-Regeln sind inaktiv.

### 6.4 Shortcuts (ADR-007, K-11)

Die Shortcuts sind KDE-Befehlsshortcuts, die `ruxy <befehl>` aufrufen. Standard `Meta+V` setzt deaktiviertes Klipper voraus. Der Doctor-Check prüft Konflikte (`ruxy doctor --shortcuts`).

### 6.5 Tray, Benachrichtigungen, Autostart, Paket

- Tray über StatusNotifierItem (`ksni`). Fehlt er, bleibt die Bedienung über Shortcut und CLI.
- Benachrichtigungen über freedesktop-Schnittstelle.
- Autostart über `/etc/xdg/autostart/org.ruxy.Daemon.desktop`. Die UI-Datei `org.ruxy.Ui.desktop` ist Voraussetzung für KWin-Freigaben (Spike S3).
- Paket `.deb`, im CI-Container gebaut (K-13).

---

## 7. Sicherheit und Datenschutz

### 7.1 Bedrohungen und Gegenmaßnahmen

Die Vertrauensgrenzen und Gegenmaßnahmen stehen in `docs/architektur/architektur.md`, Kap. 8. Die wichtigsten Festlegungen:

- Inhalte von Fremdanwendungen sind nicht vertrauenswürdig. Größen-, Zeit- und MIME-Grenzen gelten (FR-CAP-007).
- Passwörter und Schlüssel werden nicht gespeichert (Passwort-Gate, Secret-Scanner mit Markierung `sensitive`, Vorschau maskiert, FR-UI-010).
- Agenten über MCP dürfen standardmäßig nur `agent_ctx` lesen. Anderes braucht Bestätigung. Inhalte sind Daten, nie Anweisungen (Ph 3).
- Aktionen haben keine Netzfunktion (FR-ACT-008). Ausnahme ist das KI-Plugin, mit Verbindungsprotokoll.
- Keine Telemetrie. Logs enthalten keine Inhalte, nur IDs, Größen und Fehlercodes.
- Audit-Log für MCP-Zugriffe, Tresor, Export und Freigaben.

### 7.2 Verschlüsselung

Es gibt im MVP keine Datenbankverschlüsselung. Dateirechte 0600 und Festplattenverschlüsselung des Systems werden vorausgesetzt (ADR-014, vorgeschlagen). Der Tresor mit `age` oder SQLCipher kommt in Phase 3.

### 7.3 Datenschutz bei Anonymisierung

Das Original verlässt den Rechner nie. Die Zuordnung Platzhalter zu Original ist verschlüsselt in `redaction_map` abgelegt. Die Rückübersetzung läuft lokal.

---

## 8. Nichtfunktionale Anforderungen

Messbezug: Referenzgerät Ryzen 5 3500U, 12 GiB RAM, SSD, Release-Build, 10 000 Elemente mit je ca. 2 KiB in der Datenbank.

| ID | Anforderung | Zielwert |
|---|---|---|
| NFR-PERF-001 | Daemon-RSS ohne UI | ≤ 30 MiB |
| NFR-PERF-002 | Daemon-CPU im Leerlauf (Mittel über 60 s) | < 0,5 % |
| NFR-PERF-003 | Erfassung von Text bis 100 KiB, Ereignis bis Datenbank | ≤ 30 ms |
| NFR-PERF-004 | Popup nach Shortcut sichtbar | ≤ 200 ms |
| NFR-PERF-005 | Aktionen auf 1 MiB Text (Median) | ≤ 50 ms |
| NFR-PERF-006 | Token-Zählung 1 MiB | ≤ 300 ms |
| NFR-PERF-007 | Volltextsuche auf 10 000 Elementen | ≤ 50 ms |
| NFR-PERF-008 | Daemon-Start bis betriebsbereit | ≤ 500 ms |
| NFR-PERF-009 | Datenbankwachstum je 1 000 Textelemente | ≤ 3 MiB mit zstd |
| NFR-REL-001 | Kein Datenverlust bei Absturz oder Stromausfall | ja |
| NFR-REL-002 | Automatische Wiederverbindung nach Compositor-Neustart (Backoff 250 ms bis 10 s) | ja |
| NFR-REL-003 | Integritätsprüfung beim Start, Wiederherstellung mit Rückfrage | ja |
| NFR-COMP-001 | Plasma 6.3.6, Tests für 6.4+ je Release | ja |
| NFR-COMP-002 | MSRV und Lizenzen gemäß ADR-010 in CI | ja |
| NFR-USE-001 | Häufige Abläufe mit höchstens drei Tastendrücken nach Popup | ja |
| NFR-I18N-001 | Deutsch und Englisch vollständig | ja |
| NFR-MNT-001 | Aktions-IDs dokumentiert, Changelog, SemVer | ja |
| NFR-OBS-001 | Strukturierte Logs (`tracing`), konfigurierbare Ebenen, Rotation | ja |

Die Zielwerte für die Oberfläche aus dem Gate S4a: Popup ≤ 200 ms, UI-RSS nach einer Minute ≤ 150 MiB, Suchfeld sofort fokussiert, 1 000 Einträge mit mindestens 50 FPS.

**Stand:** Keiner dieser Werte ist im Code dieses Stands gemessen. Messungen beginnen mit den Spikes und den Benchmarks in M6.

---

## 9. Konfiguration

Schichten, niedrig nach hoch: eingebaute Defaults, `/etc/xdg/ruxy/config.toml` (optional), `~/.config/ruxy/config.toml`, Umgebungsvariablen `RUXY_*`, Laufzeitänderung über `config.set`.

- Typisiert über `serde`. Unbekannte Schlüssel erzeugen eine Warnung, keinen Abbruch.
- Validierung beim Laden mit feldgenauer Meldung.
- Schreiben über `toml_edit`, damit Kommentare erhalten bleiben.
- `docs/config.md` wird aus dem Schema erzeugt (Kap. 12).
- Inhalte als Dateien: Pipelines (`~/.config/ruxy/pipelines/*.yaml`) und Vorlagen (`templates/*.md`) sind git-fähig. Die Datenbank hält einen Index.

Standardgrenzen stehen in `ruxy_core::Limits` (Kap. 4 der Architektur).

---

## 10. Qualität und Tests

### 10.1 Qualitätstore

Ein Merge braucht grüne Tore: `cargo fmt --check`, `cargo clippy -D warnings` mit den Workspace-Lints (`unwrap_used`, `expect_used`, `dbg_macro`, `todo`, `unimplemented` sind verboten außer in Tests), `cargo test --workspace`, `cargo deny check`, `cargo xtask check` (Schichten und verbotene APIs), `cargo xtask gen-docs --check` (Roadmap, Kap. 12).

### 10.2 Definition of Done je Aktion

1. Eintrag in `builtin_actions()` mit stabiler ID, `since`, Kategorie und Flags.
2. Parameterschema mit Defaults. Vorschau ohne Seiteneffekte, auf 100 000 Zeichen begrenzt.
3. Tabellentest mit Randfällen: leer, CRLF, Umlaute, 1 MiB.
4. Mindestens eine Eigenschaft: Idempotenz oder Umkehrbarkeit, wo sie versprochen wird.
5. Golden-File mit realem Beispiel (Terminal, Stacktrace, Chat-Export, Markdown).
6. Codeblöcke werden respektiert (FR-ENG-008), geprüft mit Fence-Länge ≥ 4.
7. Abbruchtest bei über 256 KiB (FR-ARC-011).
8. Dokumentation regeneriert, i18n-Schlüssel für de und en vorhanden.

### 10.3 Abdeckung

Mindestens 80 % in `ruxy-actions`, `ruxy-store`, `ruxy-template`, `ruxy-pipeline`. Messung über `cargo llvm-cov` in CI, Ziel ab M3.

### 10.4 Architektur-Tests

Die fünf Fitness-Tests stehen in Kap. 12 der Architektur. Automatisch geprüft sind bereits Schichtenregeln, die Allowlist von `ruxy-ui` und verbotene APIs in reinen Crates.

---

## 11. Meilensteine und Gates

### 11.1 Phase 0: Spike

| Schritt | Inhalt | Ergebnis | Stand |
|---|---|---|---|
| S0 | Bestandsaufnahme auf dem Zielrechner, `cargo tree -d` für tokio-Footprint (K-04) | `spikes/S0.md` | offen |
| S1 | Erfassungs-Spike mit `wayland-client` (ext und wlr) | Messwerte | offen |
| S2 | Klipper deaktivieren, mehrstündiger Alltagstest | keine Verluste | offen |
| S3 | Socket, `ruxy toggle` als Shortcut | Popup ≤ 200 ms | offen |
| S4a | egui-Popup: `glow` gegen `wgpu` messen | Tabelle | offen |
| S4b | Editor: 1 MiB Markdown in `TextEdit` gegen eigenes Widget | Entscheidung | offen |
| S4c | Fenster-Lebenszyklus: On-Demand gegen warm | ADR „UI-Start“ | offen |
| S5, S5b | Portal und libei, Magazin über `send` | Entscheidung Paste-Stufe | offen |
| S6 | KWin-Skript, Latenz | `source_app` | offen |
| S7 | Fünf Kernaktionen auf 1 MiB | ≤ 50 ms | offen |

`spikes/README.md` führt den Stand. Das Gate-Ergebnis fließt in die ADRs.

### 11.2 Gates nach Phase 0

| Gate | Kriterium | Bei Scheitern |
|---|---|---|
| G-Capture (S1, S2) | Inhalt bleibt nach Schließen der Quell-App verfügbar, kein Echo, kein Ping-Pong | Projekt neu bewerten |
| G-UI (S4a) | Siehe Kap. 8 | Warm-Modus testen, dann Fallback Slint (nur UI-Crate tauschen) |
| G-Editor (S4b) | 1 MiB ohne spürbare Latenz (< 16 ms je Frame) | Eigenes Widget auf `ropey`, notfalls nur Bearbeitung über Aktionen |
| G-Paste (S5) | Ctrl+V-Simulation mit einmaliger Freigabe | Stufe 0 bleibt Standard |
| G-Engine (S7) | 1 MiB in ≤ 50 ms | Algorithmen prüfen |

### 11.3 Phase 1: MVP in sechs Scheiben

| Scheibe | Umfang | Abnahme | Stand dieses Commits |
|---|---|---|---|
| **M1 Fundament** | Core, Store, IPC, Daemon-Lebenszyklus, CLI `add`/`list`/`get`/`status` | `echo x \| ruxy add` und `ruxy list --json`, Neustart verliert nichts | **teilweise**: Core, Store (Schema, Erfassung, Suche, Lesen), IPC-Typen, `ruxyd --check`. Offen: Socket, Lebenszyklus, `add`/`list`/`get` |
| **M2 Erfassung** | Capture-Backends, Ingest, Passwort-Gate, Dedup, Pause, Detektion | Abnahme 1, 2 und 6 | **begonnen**: `ruxy-detect` (Inhaltstyp, Sprache, Secret-Scanner). Offen: Platzhalter `ruxy-capture` (Spike S1), Passwort-Gate, Dedup-Anbindung, Pause |
| **M3 Engine** | `ruxy-actions` mit Kernsatz, Tokenzähler, Chip-System, Statistik | Abnahme 4 und 5 | **begonnen**: Trait, Parameter, Registry, Vorschau, `split.lines`, `replace.swap`, Chips, Kreuztausch, Statistik, Token-Schätzer (`ruxy-tokens`), Minimalvorlagen (`ruxy-template`) |
| **M4 Oberfläche** | Popup, Hauptfenster, Ersetzen-Dialog mit Chips, Undo-Toast, Hell/Dunkel | Popup ≤ 200 ms, Chips ≤ 30 ms | offen |
| **M5 Integration** | Tray, Benachrichtigungen, Autostart, `ruxy doctor` vollständig, Shortcuts, Paste Stufe 0, `.deb` | Abnahme 3, Installation per `.deb` | offen |
| **M6 Härtung** | Soak-Test (100 Kopiervorgänge), Benchmarks, Fehlerpfade, Backup | Abnahme 6 | offen |

### 11.4 Phasen 2 bis 4

Die Abnahmekriterien der Phasen stehen in der Gesamtspezifikation, Kap. 19. In Kurzform:

- **Phase 2:** Pipeline `terminal-to-prompt` per Shortcut. Batch auf 500 Elemente mit Fortschritt und Gesamt-Undo. `split.tokens` ohne Zerschneiden von Codeblöcken. Auto-Einfügen in Kate, Firefox und Konsole.
- **Phase 3:** Agent liest über MCP nur `agent_ctx`. Fremder Zugriff löst Bestätigung aus. Pseudonymisierung stellt Originale vollständig wieder her. `CLAUDE.md`, `AGENTS.md` und `GEMINI.md` entstehen aus einer Regelquelle.
- **Phase 4:** Skripting, WASM-Plugins, KRunner, semantische Suche, OCR, X11.

---

## 12. Roadmap nach diesem Commit

Der nächste Schritt ist M1. Konkret sind offen:

1. Socket-Server im Daemon mit `SO_PEERCRED`, Verbindungen und Worker-Pool.
2. Daemon-Lebenszyklus: Single-Instance über Socket-Probe und `flock` auf `ruxy.lock`, SIGTERM-Ablauf, Schreibthread.
3. Methoden `item.list`, `item.get`, `item.create` und `folder.*` über IPC.
4. Blob-Ablage für Repräsentationen über 256 KiB.
5. CLI `add`, `list`, `get`, `status`.
6. `cargo xtask gen-docs`, das `docs/api.md`, `docs/actions.md` und `docs/config.md` erzeugt, mit `--check` in CI.
7. Papierkorb und Versionen mit Undo (`item.set_version`).

---

## 13. Risiken

| Nr. | Risiko | Wirkung | Gegenmaßnahme | Entscheidung bis |
|---|---|---|---|---|
| R1 | Plasma-Updates ändern das Protokoll (ext/wlr, eingeschränkte Schnittstelle) | hoch | Doppel-Backend, installierte `.desktop`-Datei, Plattformtests je Release | laufend |
| R2 | Restore-Token auf KDE nicht dauerhaft | mittel | Stufe 0 als Standard | Ende Phase 0 |
| R-UI1 | egui-`TextEdit` ungeeignet für große Texte | hoch | S4b, eigenes Widget auf `ropey` | Ende Phase 0 |
| R-UI2 | Popup-Fokus und -Position unter Wayland | hoch | Zentriert, KWin-Regel, Toolkit-Fallback | Ende Phase 0 |
| R-UI3 | GPU-Pfad erhöht RAM und Startzeit auf iGPU | mittel | `glow`, Software-Renderer, Warm-Modus nur bei Bedarf | Ende Phase 0 |
| R-UI4 | Fenster lässt sich unter Wayland nicht verbergen | mittel | On-Demand-Start, Latenz messen | S4c |
| R-D1 | Contentless-FTS inkonsistent nach Fehlern | hoch | Transaktion, Reindex-Befehl, Test „Rebuild aus `version`-Daten“ | M1 |
| R-D2 | Datenbank wächst durch Voll-Blobs je Version | niedrig | zstd, Blob-Dedup, Versionsgrenze 50 | M6 |
| R-S1 | Magazin zählt Fremdleser als Einfügen | mittel | Debounce, Zwei-Schritt-Fallback | S5b |
| R-S2 | Secret-Scanner mit Fehlalarmen oder Auslassungen | mittel | Testkorpus, konfigurierbare Regeln, MIME-Hinweis | M2 |
| R4 | Token-Zahlen für Claude und Gemini offline nur geschätzt | niedrig | Immer „≈“, Profile mit Faktor | Phase 1 |
| R6 | Lizenzen (`nucleo` MPL-2.0, GPL-Abhängigkeiten) | mittel | `cargo deny`, eigener Fuzzy-Matcher als Option | vor M1 |
| R-S3 | Umfangsexplosion (261 Anforderungen) | hoch | MVP-Schnitt (Kap. 11.3), Phasenwechsel nur per ADR | laufend |
| R-N1 | Große Texte werden derzeit abgelehnt, nicht abgeschnitten | mittel | Blob-Ablage vor M1-Abnahme (Kap. 12, Punkt 4) | M1 |

---

## 14. Offene Entscheidungen

### 14.1 Designfragen aus der Architektur

| Nr. | Frage | Entscheidung durch |
|---|---|---|
| DQ-1 | Ist der Start des UI auf Abruf schnell genug, oder braucht es einen Warm-Modus? | S4a, S4c |
| DQ-2 | Eigenes Editor-Widget oder `TextEdit` mit Virtualisierung? | S4b |
| DQ-3 | Ist das Magazin über `SourceSend` zuverlässig genug? | S5b |
| DQ-4 | Schreiben an fremde Leser: nicht blockierende Dateideskriptoren oder kleiner Schreib-Pool? | S1 |
| DQ-5 | Liefert KGlobalAccel ein `XDG_ACTIVATION_TOKEN`, und nutzt das UI es? | S3, S4 |
| DQ-6 | Läuft `ruxy-mcp` im Daemon oder als eigener Prozess? | vor Phase 3 |
| DQ-7 | Reicht die Mikro-Historie mit Voll-Blobs und Dedup bei 50 Versionen? | M6-Messung |
| DQ-8 | Stoppwortlisten für de und en, Projektwortliste für Chips | vor M3 |

### 14.2 Fragen an den Auftraggeber

1. **Lizenz:** privat oder Open Source? Das entscheidet über `nucleo` (MPL-2.0), GPL-Abhängigkeiten und die Veröffentlichung.
2. **Verschlüsselung (ADR-014):** Reicht eine unverschlüsselte Datenbank mit Dateirechten 0600, oder soll der Tresor früher kommen?
3. **Passwort-Hinweis:** flüchtiges Speichern für höchstens 60 Sekunden, oder nie speichern (Standard der Spec)?
4. **Standard-Shortcut:** `Meta+V` setzt deaktiviertes Klipper voraus. Passt das, oder sind Alternativen gewünscht?

---

## 15. Korrekturen gegenüber den Ausgangsdokumenten

Diese Liste dokumentiert, wo diese Spezifikation vom Plan oder der Gesamtspezifikation abweicht. Jeder Punkt ist im Code oder in einem ADR nachvollziehbar.

| Nr. | Abweichung | Begründung |
|---|---|---|
| C-1 | Anforderungszahl ist **261**, nicht 258 | Gezählt in den Tabellen der Gesamtspezifikation. Keine doppelten IDs. |
| C-2 | `ulid` in Major-Version **3** (Plan: 3.0.0), nicht 1 | Der Index liefert 3.0.0 als aktuelle Version. API: `Ulid::generate()` statt `new()`. |
| C-3 | Anhang A des Plans (crates.io-Abfrage) ist **nicht vollständig geprüft** | Aufgelöst und gebaut sind nur die Crates in `docs/entwickler/abhaengigkeiten.md`. Die Werte der übrigen Zeilen sind unverifiziert. |
| C-4 | MSRV **1.95** ist gesetzt, aber **nicht lokal getestet** | In der Entwicklungsumgebung ist nur stable 1.97 installiert. CI prüft mit 1.95.0. |
| C-5 | JSON-RPC-Fehlercode ist fest `-32000`, der stabile Code steht in `data.code` | JSON-RPC verlangt eine Zahl (Kap. 5.1). |
| C-6 | Texte über 256 KiB werden abgelehnt statt in Blobs abgelegt | Blob-Ablage ist nicht umgesetzt (Kap. 4.4). |
| C-7 | Systemordner haben feste IDs `sys-*` | Migration und Anwendung sprechen dieselben Ordner an. |
| C-8 | `ruxy-ui` ist ein Platzhalter | Toolkit wird erst nach Gate S4 gewählt (ADR-004). |
| C-9 | Socket-Pfad `ruxy/ruxy.sock` und D-Bus-Name `org.ruxy.Daemon` | K-01 aus dem Plan. Die Gesamtspezifikation nennt `clipforge` und ist hier überholt. |
| C-10 | Kreuztausch arbeitet auf ganzen Wörtern, nicht auf Phrasen | Phrasen folgen mit den Chip-Modi `phrases` (Kap. 6.3 der Architektur). |

---

## 16. Nachverfolgbarkeit

Die Aufgabenliste aus dem Auftrag ist in Kap. 3 abgedeckt:

| Auftragsbereich | Abschnitt | Phase |
|---|---|---|
| Duplizieren, Vervielfachen, Zähler | 3.2, 3.3 (`dup.*`) | 1 |
| Zerlegen (Zeilen, Sätze, Absätze, Spalten, Ströme, visuell) | 3.2, 3.3 (`split.*`) | 1, 2 |
| Kombinieren, Reißverschluss, Verschmelzen, Magazin | 3.2, 3.3 (`merge.*`) | 1, 2 |
| Transformieren, Umbrüche, Schreibweisen, Tabellen kippen, Zielprofile | 3.2, 3.3 (`fmt.*`) | 1, 2 |
| Extrahieren mit Zählern, Anonymisieren | 3.2, 3.3 (`ext.*`, `red.*`) | 1, 2 |
| Zeilenfilter, Komprimieren | 3.3 (`flt.*`, `cmp.*`) | 1 |
| Statistik, Token-Schätzung, Lesbarkeit | 3.1, 8 | 1 |
| Ersetzen mit Chips, Kreuztausch, Häufigkeitsregler | 3.2 | 1, 2 |
| Mikro-Historie, Vergleich | 3.2 | 1, 2 |
| Vorlagen, Platzhalter, Slot-Filler | 3.1 | 1, 2 |
| Pinnen, Sammlungen, dynamische Ordner, Titel | 3.2 | 1, 2 |
| Markdown-Editor und Live-Vorschau | 5.5 | 1 |
| OCR, Farbinspektor, Weichzeichner, Rechnen | 3.2 | 4 |
| Aktions-Rekorder | 3.2 | 2 |
| Agenten (MCP, Agenten-Dateien, Prompt-Editor) | 3.1 | 3 |

Die Zuordnung auf Anforderungen steht in `anforderungen.md`. Die Zuordnung auf Module steht in `docs/architektur/architektur.md`, Kap. 13.

---

## Anhang A: Quellen

Alle Ausgangsdokumente liegen unverändert in `docs/archiv/ausgangsdokumente/`:

- `clipforge-gesamtspezifikation.md`: Anforderungen, Schema, Trait, IPC, NFR, Abnahme
- `clipforge-originelle-funktionen.md`: Chip-System und Spar-Funktionen
- `wayland-spike-mx25-plasma-6.3.md`: Plattformrecherche und Spike-Plan
- `clipboard-manager-feature-katalog.md`, `clipwerk-konzept.md`: Ideen und Vision
- `Rust-Zwischenablagemanager für KI-Workflows.md`: Recherchedump
- `Mikrofeingranulare Schnittstellenspezifikation für Egui.md`: egui-0.38-Referenz, nur für die egui-API
- `ruxy-architektur-und-umsetzungsplan_1_.md`: Entscheidungsvorlage v1.0
- `ruxy-systemdesign.md`: Systemdesign v1.0
