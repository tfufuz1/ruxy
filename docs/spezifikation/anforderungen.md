# ruxy: Anforderungskatalog

**Status:** generiert aus `docs/archiv/ausgangsdokumente/clipforge-gesamtspezifikation.md` (Stand Commit 3da4ba3). Der Wortlaut ist unverändert übernommen, nur die Tabellen wurden zusammengeführt.

**Regel:** Anforderungs-IDs bleiben stabil (Plan 6.4). Neue Anforderungen erhalten neue IDs, gestrichene werden als `entfällt` markiert. Änderungen am Wortlaut nur über ADR.

**Umfang:** 261 Anforderungen in 29 Gruppen.

Die Spalte *Angaben* enthält die Phase (Ph) und, wo vorhanden, weitere Angaben aus der Quelle.

## Übersicht

| Präfix | Gruppe | Anzahl |
|---|---|---|
| `FR-ARC` | Architektur und Nebenläufigkeit | 9 |
| `FR-DAT` | Datenmodell | 11 |
| `FR-CAP` | Erfassung | 15 |
| `FR-PER` | Persistenz und Besitz der Zwischenablage | 6 |
| `FR-ORG` | Organisation | 18 |
| `FR-ACT` | Aktionen | 9 |
| `FR-PIP` | Pipelines | 15 |
| `FR-TPL` | Vorlagen | 16 |
| `FR-SRC` | Suche | 10 |
| `FR-STA` | Statistik, Token, Kontextbudget | 16 |
| `FR-PST` | Paste und Ausgabe | 13 |
| `FR-LLM` | LLM- und Agenten-Funktionen | 26 |
| `FR-AI` | KI-Plugin (ai.*) | 6 |
| `FR-EXP` | Export | 6 |
| `FR-IMP` | Import | 2 |
| `FR-ENG` | Aktions-Engine | 10 |
| `FR-API` | IPC-API | 4 |
| `FR-CLI` | Kommandozeile | 4 |
| `FR-MCP` | MCP-Server | 6 |
| `FR-UI` | Oberfläche | 15 |
| `FR-PLT` | Plattform und KDE-Integration | 8 |
| `FR-SEC` | Sicherheit und Datenschutz | 13 |
| `NFR-PERF` | Leistung | 9 |
| `NFR-REL` | Zuverlässigkeit | 3 |
| `NFR-COMP` | Kompatibilität | 2 |
| `NFR-USE` | Bedienbarkeit | 1 |
| `NFR-MNT` | Wartbarkeit | 1 |
| `NFR-OBS` | Beobachtbarkeit | 1 |
| `FR-REL` | Release und Paketierung | 6 |

## FR-ARC: Architektur und Nebenläufigkeit

| ID | Anforderung | Angaben |
|---|---|---|
| FR-ARC-001 | Daemon MUSS ohne GUI-Toolkit-Abhängigkeit laufen | 1 |
| FR-ARC-002 | UI-Prozess MUSS ausschließlich über die IPC-Schnittstelle (Kap. 11) auf Daten zugreifen, nie direkt auf die Datenbank | 1 |
| FR-ARC-003 | Alle Aktionen MÜSSEN im Daemon (Engine) ausgeführt werden, UI und CLI rufen sie nur auf | 1 |
| FR-ARC-004 | Single-Instance: ein Daemon pro Benutzersitzung, `clipforge`-Befehle starten ihn bei Bedarf (Socket-Aktivierung/Start-Skript) | 1 |
| FR-ARC-005 | Daemon MUSS beim Beenden (SIGTERM) laufende Schreibvorgänge abschließen und Zwischenablage-Inhalt in der Datenbank sichern | 1 |
| FR-ARC-010 | Wayland-Event-Schleife läuft in eigenem Thread; schreibt Ereignisse in einen begrenzten Kanal (Kapazität 256) |  |
| FR-ARC-011 | Aktionen auf Texten > 256 KiB MÜSSEN abbrechbar sein (Cancel-Token) und dürfen den IPC-Thread nicht blockieren |  |
| FR-ARC-012 | Datenbankzugriffe über einen einzelnen Schreib-Thread (WAL-Modus), mehrere Lese-Verbindungen |  |
| FR-ARC-013 | Die Engine MUSS auf mehrere Kerne skalieren, wo sinnvoll (Batch-Pipelines über `rayon`), aber maximal `N-2` Threads nutzen |  |

## FR-DAT: Datenmodell

| ID | Anforderung | Angaben |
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

## FR-CAP: Erfassung

| ID | Anforderung | Angaben |
|---|---|---|
| FR-CAP-001 | Daemon MUSS Zwischenablage-Änderungen über Wayland-Data-Control erkennen | 1 |
| FR-CAP-002 | Protokollwahl zur Laufzeit: `ext_data_control_manager_v1` bevorzugt, sonst `zwlr_data_control_manager_v1`; fehlt beides, startet der Daemon im Modus "eingeschränkt" mit Warnung (Tray + Log) | 1 |
| FR-CAP-003 | Beim Erfassen MÜSSEN alle angebotenen MIME-Typen aufgelistet und anschließend nach Konfiguration gelesen werden (Standard: `text/plain;charset=utf-8`, `text/plain`, `text/html`, `text/uri-list`, `image/png`, `image/jpeg`) | 1 |
| FR-CAP-004 | Ist die MIME-Liste `x-kde-passwordManagerHint` (Wert `secret`) enthalten, MUSS das Element **nicht** gespeichert werden, außer Benutzer aktiviert "flüchtig speichern" (dann `expires_at` ≤ 60 s und nicht indiziert) | 1 |
| FR-CAP-005 | Erfassungsregeln pro Quell-App (sofern aus KWin-Skript bekannt): `ignore`, `store`, `store_ephemeral`, Ordner, Auto-Tags | 2 |
| FR-CAP-006 | Pausenmodus (global umschaltbar per `clipforge pause | resume`, Tray-Anzeige) · 1 |
| FR-CAP-007 | Größenlimits: Text max. 5 MiB (Default), Bild max. 10 MiB; Überschreitung MUSS protokolliert und optional ignoriert/gekürzt werden | 1 |
| FR-CAP-008 | Primary Selection getrennt konfigurierbar (Default: aus) | 2 |
| FR-CAP-009 | Inhaltstyp-Erkennung beim Erfassen (Markdown, Code+Sprache, JSON, YAML, TOML, XML, URL, Pfad, Stacktrace, Log, Diff, Tabelle, Prosa) | 1 |
| FR-CAP-010 | Auto-Bereinigungsregeln beim Erfassen (ANSI entfernen, Trailing-Whitespace, Prompt-Zeichen) konfigurierbar, Original bleibt als Version 1 erhalten | 2 |
| FR-CAP-011 | Rich-Text-zu-Markdown beim Erfassen optional (Config) | 2 |
| FR-CAP-012 | Ordner-Import (rekursiv, Glob-Filter) und Datei-Drop | 2 |
| FR-CAP-013 | Eingang per CLI/Pipe (`clipforge add`) | 1 |
| FR-CAP-014 | Mehrfach-Sammelmodus (Stapel füllt sich bei jedem Kopieren, bis beendet) | 2 |
| FR-CAP-015 | Bild-OCR (nur Bilder aus der Zwischenablage, kein Screen-Grabbing) | 4 |

## FR-PER: Persistenz und Besitz der Zwischenablage

| ID | Anforderung | Angaben |
|---|---|---|
| FR-PER-001 | Nach jedem Erfassen MUSS der Daemon die Auswahl **selbst neu setzen** und Anfragen anderer Clients aus seinem Speicher bedienen, damit Inhalte nach Beenden der Quell-App verfügbar bleiben | 1 |
| FR-PER-002 | Eigene `set_selection`-Aufrufe MÜSSEN als Echo erkannt werden (Marker oder Source-Handle) und dürfen kein neues Element erzeugen | 1 |
| FR-PER-003 | Beim Start MUSS der Daemon die zuletzt aktive Auswahl aus der Datenbank wieder anbieten (konfigurierbar) | 1 |
| FR-PER-004 | Beim Start MUSS erkannt werden, ob Klipper aktiv ist (D-Bus `org.kde.klipper` oder Tray-Konfiguration); falls ja, Warnung im Tray und Log, keine automatische Deaktivierung | 1 |
| FR-PER-005 | Verzögertes Rendern SOLL unterstützt werden: Große Repräsentationen werden erst bei Anfrage aus der Datenbank gelesen | 2 |
| FR-PER-006 | Eigene Repräsentation MUSS den Passwort-Hinweis weiterreichen, falls die Quelle ihn gesetzt hatte (nur bei flüchtiger Speicherung) | 1 |

## FR-ORG: Organisation

| ID | Anforderung | Angaben |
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

## FR-ACT: Aktionen

| ID | Anforderung | Angaben |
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

## FR-PIP: Pipelines

| ID | Anforderung | Angaben |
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
| FR-PIP-020 | Schritte laufen sequenziell; jeder Schritt erhält die Ausgabe des vorherigen |  |
| FR-PIP-021 | `when` wertet Felder `kind`, `lang`, `app`, `tokens`, `bytes`, `tag` aus (einfache Vergleiche, `and`/`or`) |  |
| FR-PIP-022 | Platzhalter `{{params.x}}`, `{{input.title}}`, `{{input.tokens}}` sind in `with` zulässig |  |
| FR-PIP-023 | Splitting-Aktionen (Ausgabe `Many`) lassen nachfolgende Schritte je Teilstück laufen (`foreach` implizit) oder wirken per `reduce: merge.join` zusammen |  |
| FR-PIP-024 | Unbekannte Aktions-`id` oder fehlende Parameter MÜSSEN beim Laden validiert werden (nicht erst beim Lauf) |  |

## FR-TPL: Vorlagen

| ID | Anforderung | Angaben |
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
| FR-TPL-020 | Escape: `\{{` ergibt literales `{{` |  |
| FR-TPL-021 | Unaufgelöste Platzhalter MÜSSEN vor dem Einsetzen gemeldet werden (Warnung, nicht stiller Leerstring) |  |
| FR-TPL-022 | `{{file:…}}` DARF nur Pfade lesen, die in `templates.allowed_roots` liegen |  |
| FR-TPL-023 | Rendering ist deterministisch und frei von Seiteneffekten (außer `input`) |  |
| FR-TPL-024 | Vorlagen-Metadaten (Frontmatter): `name`, `description`, `tags`, `variants`, `target_models` |  |

## FR-SRC: Suche

| ID | Anforderung | Angaben |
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

## FR-STA: Statistik, Token, Kontextbudget

| ID | Anforderung | Angaben |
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

## FR-PST: Paste und Ausgabe

| ID | Anforderung | Angaben |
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

## FR-LLM: LLM- und Agenten-Funktionen

| ID | Anforderung | Angaben |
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

## FR-AI: KI-Plugin (ai.*)

| ID | Anforderung | Angaben |
|---|---|---|
| FR-AI-001 | KI-Aktionen sind **per Default deaktiviert** (ADR-008) | 3 |
| FR-AI-002 | Anbieter: lokaler Endpunkt (z. B. Ollama/llama.cpp-kompatibel) und konfigurierbare Remote-Endpunkte; API-Schlüssel im Secret Service/KWallet, nie im Klartext in Config | 3 |
| FR-AI-003 | Vor jedem Aufruf Anzeige von Endpunkt, Token-Menge, Sensibilitätsstatus; Bestätigung bei `sensitive` oder Remote | 3 |
| FR-AI-004 | Aktionen: Umformulieren, Tonalität, Übersetzen, Zusammenfassen (abstraktiv), Titel/Tags, Prompt-Optimierung, Prompt-Kritik, Fehlererklärung | 3 |
| FR-AI-005 | Ausgaben tragen Provenienz (`ai:<provider>:<model>`) und Kennzeichnung `nondeterministic` | 3 |
| FR-AI-006 | Ein Element mit `sensitive=1` DARF NICHT an Remote-Endpunkte gesendet werden, ohne dass es zuvor `flt.redact` durchlaufen hat oder der Benutzer explizit zustimmt (Audit-Eintrag) | 3 |

## FR-EXP: Export

| ID | Anforderung | Angaben |
|---|---|---|
| FR-EXP-001 | Export Element/Auswahl/Ordner/Sammlung als `.md`, `.txt`, `.yaml`, `.toml`, `.xml`, `.json` | 2 |
| FR-EXP-002 | Export als Verzeichnisbaum mit Frontmatter (`title`, `tags`, `created`, `source`) | 2 |
| FR-EXP-003 | Export als einzelnes Kontextdokument | 2 |
| FR-EXP-004 | Vollbackup/Restore (optional verschlüsselt mit `age`), automatische Sicherung (Default täglich, 7 Stände) | 2 |
| FR-EXP-005 | Bidirektionaler Ordnersync Ordner ⇄ Verzeichnis (`notify`, Konfliktregel: neuere Datei gewinnt, Konflikt als Version) | 3 |
| FR-EXP-006 | Export-Paket mit Secret-Prüfung vor Weitergabe | 3 |

## FR-IMP: Import

| ID | Anforderung | Angaben |
|---|---|---|
| FR-IMP-001 | Import aus Textdateien und Markdown-Ordnern, Obsidian-Vault | 2 |
| FR-IMP-002 | Import aus CopyQ/Klipper/Diodon (Formate vor Umsetzung prüfen) | 3 |

## FR-ENG: Aktions-Engine

| ID | Anforderung | Angaben |
|---|---|---|
| FR-ENG-001 | Aktionen werden in einer Registry registriert; `id` ist stabil und versioniert (Breaking Change = neue `id` oder `since`/`deprecated`) |  |
| FR-ENG-002 | Parameter werden gegen das Schema validiert, Fehler MÜSSEN feldgenau gemeldet werden (`E_PARAM`) |  |
| FR-ENG-003 | `preview` MUSS ohne Seiteneffekte sein und bei großen Eingaben auf max. 100 000 Zeichen Vorschau begrenzen |  |
| FR-ENG-004 | `run` darf nur über `Ctx` auf Zeit/Zufall zugreifen (Testbarkeit) |  |
| FR-ENG-005 | Limits (Config): max. Eingabe 5 MiB, max. Ausgabeelemente 10 000 pro Lauf, max. Laufzeit 30 s (Abbruch → `E_TIMEOUT`) |  |
| FR-ENG-006 | Regex: Engine MUSS katastrophales Backtracking vermeiden (Rust-`regex`, `fancy-regex` nur mit Schrittlimit) |  |
| FR-ENG-007 | Struktur-Aktionen (Markdown/YAML/TOML/XML) MÜSSEN **verlustarm** arbeiten: Kommentare und Reihenfolge bleiben erhalten, wo Bibliothek es erlaubt (`toml_edit`); bei Verlust Warnung in der Vorschau |  |
| FR-ENG-008 | Markdown-Operationen MÜSSEN Codeblöcke respektieren (kein Zerschneiden, keine Ersetzung innerhalb, außer ausdrücklich gewünscht) |  |
| FR-ENG-009 | Aktionsfehler lassen das Element unverändert (atomar) |  |
| FR-ENG-010 | Batch-/Pipeline-Läufe sind transaktional pro Element; bei Fehler Abbruch-/Weiter-Strategie (`on_error: stop | skip`) |

## FR-API: IPC-API

| ID | Anforderung | Angaben |
|---|---|---|
| FR-API-001 | Alle Methoden MÜSSEN idempotent dokumentiert sein oder `idempotent:false` ausweisen | 1 |
| FR-API-002 | API-Version im Handshake (`daemon.status.api_version`), Rückwärtskompatibilität innerhalb Hauptversion | 1 |
| FR-API-003 | Langläufer (Batch, Import, Pipeline) liefern `job_id` und Fortschrittsevents | 2 |
| FR-API-004 | Fehlerobjekt: `code` (Kap. 7.2), `message` (lokalisierbar), `data` (Feld, Zeile) | 1 |

## FR-CLI: Kommandozeile

| ID | Anforderung | Angaben |
|---|---|---|
| FR-CLI-001 | CLI MUSS pipe-freundlich sein (stdin/stdout, Exit-Codes 0=ok, 1=Fehler, 2=Aufruffehler, 3=Daemon nicht erreichbar) | 1 |
| FR-CLI-002 | `clipforge toggle` startet den Daemon bei Bedarf und öffnet das Fenster in ≤ 300 ms (Daemon bereits aktiv: ≤ 150 ms bis Popup sichtbar) | 1 |
| FR-CLI-003 | `--json` liefert maschinenlesbare Ausgabe mit stabilem Schema | 1 |
| FR-CLI-004 | `clipforge doctor` prüft: Sitzungstyp, Protokolle, Klipper, Portale, KWin-Skript, Socket, Datenbank (Kap. 13.9) | 1 |

## FR-MCP: MCP-Server

| ID | Anforderung | Angaben |
|---|---|---|
| FR-MCP-001 | MCP-Server als separater Modus (`clipforged --mcp` oder `clipforge-mcp` über stdio/Socket); standardmäßig **deaktiviert** |  |
| FR-MCP-002 | Rechtesystem pro Ordner und Operation (`read`, `write`, `run_action`); **Default: nur Ordner `agent_ctx` lesbar** |  |
| FR-MCP-003 | Zugriff auf andere Ordner oder auf `sensitive`/`vault` erfordert Bestätigung in der UI (Benachrichtigung mit Freigabe/Ablehnen, Zeitlimit) |  |
| FR-MCP-004 | Alle MCP-Zugriffe werden im `audit_log` protokolliert (Akteur, Operation, Ziel) |  |
| FR-MCP-005 | Werkzeuge: `clip_search`, `clip_get`, `clip_add`, `clip_run_action` (nur Whitelist), `clip_stack_push`, `clip_template_render` |  |
| FR-MCP-006 | Eingaben aus MCP-Clients sind **nicht vertrauenswürdig** (Größen-, Raten-, Pfadlimits) |  |

## FR-UI: Oberfläche

| ID | Anforderung | Angaben |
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

## FR-PLT: Plattform und KDE-Integration

| ID | Anforderung | Angaben |
|---|---|---|
| FR-PLT-001 | Tray via StatusNotifierItem; Zustände: aktiv, pausiert, eingeschränkt, Warnung (Klipper aktiv) | 1 |
| FR-PLT-002 | Benachrichtigungen über freedesktop-Notifications (Paste-Hinweise, Warnungen) | 1 |
| FR-PLT-003 | Autostart: `~/.config/autostart/clipforge.desktop` (XDG), optional systemd-User-Unit `clipforged.service` | 1 |
| FR-PLT-004 | Installation als `.deb` mit `/usr/share/applications/clipforge.desktop` (für KWin-Schnittstellenfreigaben) und eigenem `X-KDE-Wayland-Interfaces`/Restricted-Interfaces-Eintrag, sobald Plasma dies für Data-Control verlangt | 2 |
| FR-PLT-005 | XDG-Pfade: Config `~/.config/clipforge/`, Daten `~/.local/share/clipforge/`, Laufzeit `$XDG_RUNTIME_DIR/clipforge/`, State `~/.local/state/clipforge/` | 1 |
| FR-PLT-006 | Dolphin-Dienstmenü "An ClipForge senden" | 3 |
| FR-PLT-007 | KRunner-Plugin | 4 |
| FR-PLT-008 | X11-Fallback-Backend (XFixes) | 4 |

## FR-SEC: Sicherheit und Datenschutz

| ID | Anforderung | Angaben |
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

## NFR-PERF: Leistung

| ID | Anforderung | Angaben |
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

## NFR-REL: Zuverlässigkeit

| ID | Anforderung | Angaben |
|---|---|---|
| NFR-REL-001 | Kein Datenverlust bei Absturz/Stromausfall (WAL, `synchronous=NORMAL`, Backups) | ja |
| NFR-REL-002 | Daemon MUSS nach Wayland-Verbindungsabbruch (Compositor-Neustart) automatisch neu verbinden (Backoff) | ja |
| NFR-REL-003 | Beschädigte Datenbank: Integritätsprüfung beim Start, Wiederherstellung aus letztem Backup mit Rückfrage | ja |

## NFR-COMP: Kompatibilität

| ID | Anforderung | Angaben |
|---|---|---|
| NFR-COMP-001 | Läuft auf Plasma 6.3.6; Kompatibilitätstests für 6.4+ in CI/manuell je Plasma-Release | ja |
| NFR-COMP-002 | MSRV und Abhängigkeitsversionen gemäß ADR-010, `cargo deny` (Lizenzen, Advisories) in CI | ja |

## NFR-USE: Bedienbarkeit

| ID | Anforderung | Angaben |
|---|---|---|
| NFR-USE-001 | Alle häufigen Abläufe (Einfügen, Suchen, Pinnen, Ablegen) mit höchstens 3 Tastendrücken nach Popup-Öffnen | ja |

## NFR-MNT: Wartbarkeit

| ID | Anforderung | Angaben |
|---|---|---|
| NFR-MNT-001 | Public API und Aktions-IDs dokumentiert, Changelog nach Keep-a-Changelog, Semantic Versioning | ja |

## NFR-OBS: Beobachtbarkeit

| ID | Anforderung | Angaben |
|---|---|---|
| NFR-OBS-001 | Strukturierte Logs (`tracing`), Ebenen konfigurierbar, Log-Rotation | ja |

## FR-REL: Release und Paketierung

| ID | Anforderung | Angaben |
|---|---|---|
| FR-REL-001 | Reproduzierbarer Build per `cargo build --release --locked` |  |
| FR-REL-002 | Paketformat `.deb` (Debian 13/MX 25), enthält Binaries, `.desktop`, Autostart-Vorlage, Manpages, Shell-Completion (bash/zsh/fish) |  |
| FR-REL-003 | Optional AppImage (ohne `.desktop`-Freigaben für KWin eingeschränkter Schnittstellen, daher nachrangig) |  |
| FR-REL-004 | Versionierung SemVer; Datenbankschema-Version getrennt (`user_version`) |  |
| FR-REL-005 | CI: Build, Tests, Lint, `cargo deny`, Benchmarks (nightly, nicht blockierend) |  |
| FR-REL-006 | Dokumentation: `README`, `docs/api.md`, `docs/actions.md` (aus Registry generiert), `docs/platform-tests.md`, `docs/security.md` |  |
