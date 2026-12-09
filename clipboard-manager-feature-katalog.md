# Feature-Katalog: Zwischenablagemanager für das KI-Zeitalter

**Arbeitstitel:** ClipForge (Platzhalter)
**Zielplattform:** MX Linux, KDE Plasma (X11 und Wayland)
**Stack:** Rust, lokal, ressourcenschonend
**Primäre Formate:** Markdown, Plain-Text. Sekundär: yaml, toml, xml, json
**Hinweis zur Methodik:** Dieser Katalog entstand aus Fachwissen, ohne Live-Recherche. Crate-Namen und Plattformdetails (insbesondere Wayland-Protokolle) vor der Umsetzung gegen aktuelle Versionen prüfen. Unsichere Punkte sind mit *(prüfen)* markiert.

---

## 0. Leitprinzipien

1. **Zwischenablage als Werkbank, nicht als Archiv.** Jedes Element ist direkt bearbeitbar, zerlegbar und kombinierbar, ohne Umweg über einen Editor.
2. **Tastatur zuerst, Maus erlaubt.** Jede Aktion hat einen Shortcut und ist über eine Befehlspalette (Fuzzy-Suche) erreichbar.
3. **Nichtdestruktiv.** Jede Transformation erzeugt eine Version. Das Original bleibt erhalten (Undo/Historie pro Element).
4. **Kontextschonung als Kernmetrik.** Token-Zähler und Kontextbudget sind überall sichtbar.
5. **Deterministisch zuerst, KI optional.** Alle Kernfunktionen laufen offline und ohne LLM. Lokale oder Remote-LLMs sind ein optionales Plugin.
6. **Privacy by default.** Alles lokal, Secrets werden erkannt, sensible Quellen ausgeschlossen.
7. **Pipelines statt Einzelaktionen.** Häufige Aktionsketten werden speicher- und teilbar.
8. **Leichtgewichtig.** Ziel: Leerlauf unter ca. 30 MB RAM, Start unter 200 ms, Aktionen auf 1-MB-Texten unter 50 ms.

---

## 1. Datenmodell

### 1.1 Begriffe

| Begriff | Bedeutung |
|---|---|
| **Element** | Kopierter Inhalt (Text, Bild, Dateiliste, Rich-Text) mit Metadaten |
| **Version** | Ein Zustand eines Elements (Original, nach Transformation) |
| **Ordner** | Hierarchische Struktur mit Elementen. Ein Element kann in mehreren Ordnern liegen (Referenz statt Kopie, optional) |
| **Sammlung** | Dynamische Ansicht (gespeicherte Abfrage) oder manuell kuratierte Menge |
| **Tag** | Freies oder hierarchisches Label (`projekt/alpha`, `rolle:system-prompt`) |
| **Vorlage** | Text mit Platzhaltern, in die Elemente eingesetzt werden |
| **Pipeline** | Gespeicherte Kette von Aktionen |
| **Stapel (Stack)** | Temporäre, geordnete Arbeitsmenge (Warenkorb-Prinzip) |
| **Slot** | Fester Kurzzugriff (Slot 1-9) für Elemente |

### 1.2 Metadaten pro Element

- Zeitstempel (Erstellt, Zuletzt genutzt, Nutzungszähler)
- Quell-App und Fenstertitel, bei Browsern URL *(prüfen, je nach Plattform)*
- MIME-Typen (alle vorhandenen Repräsentationen speichern)
- Erkannter Inhaltstyp: Markdown, Code (Sprache), JSON, YAML, TOML, XML, URL, Pfad, Stacktrace, Log, Diff, E-Mail, Tabelle, Prosa
- Sprache (de/en/...), Zeichen-, Wort-, Zeilenzahl
- Token-Schätzung pro Zielmodell
- Hash (Deduplizierung), Größe
- Flags: gepinnt, sensibel, schreibgeschützt, flüchtig (Auto-Löschen)
- Herkunftskette: aus welchen Elementen abgeleitet (Provenienz)
- Freie Notiz und Titel (auto-generiert, editierbar)

### 1.3 Standard-Ordner (Default)

- **Eingang** (Inbox): alles Neue landet hier
- **Gepinnt**
- **Arbeitsstapel**
- **Prompts** (Bausteine)
- **Agent-Kontext** (CLAUDE.md, AGENTS.md, Regeln)
- **Snippets**
- **Ergebnisse** (LLM-Antworten)
- **Papierkorb** (mit Frist)
- **Tresor** (verschlüsselt, siehe Sicherheit)

---

## 2. Erfassung

### 2.1 Überwachung
- Primäre Auswahl (Selection) und Clipboard getrennt oder gekoppelt erfassbar
- Mehrere Repräsentationen (text/plain, text/html, image/png, text/uri-list) zusammen speichern
- Rich-Text beim Einfügen wahlweise zu Markdown konvertieren (HTML nach Markdown)
- Pro-App-Regeln: Erfassen ja/nein, Standard-Ordner, Auto-Tags, Auto-Transformation
- Pausenmodus (global per Shortcut, mit Tray-Anzeige)
- Ignorieren von Passwortmanagern über den KDE-Hinweis `x-kde-passwordManagerHint` und App-Blacklist
- Mindest- und Maximalgröße, Bildlimit, Duplikat-Fenster
- Intelligente Deduplizierung: identisch, normalisiert identisch (Whitespace), ähnlich (Fuzzy) → zusammenführen oder verknüpfen

### 2.2 Auto-Erkennung und Auto-Aktion beim Kopieren
- Inhaltstyp erkennen und passenden Ordner/Tag vergeben
- Regeln der Form *Wenn Quelle = Terminal und Typ = Stacktrace dann Tag `fehler`*
- Auto-Bereinigung (ANSI-Codes entfernen, Trailing-Whitespace, Prompt-Zeichen `$ ` entfernen)
- Auto-Titel aus erster Zeile oder Überschrift
- Auto-Maskierung von Secrets (siehe Sicherheit)

### 2.3 Weitere Eingänge
- **Mehrfach-Sammelmodus:** mehrere Kopiervorgänge fortlaufend in einen Stapel, am Ende zusammenführen
- **Dateien per Drag-and-drop** ins Fenster importieren (txt, md, yaml, toml, xml, json)
- **Ordner importieren** (rekursiv, mit Glob-Filter, z. B. `**/*.md`)
- **Screenshot-OCR:** Bild in der Zwischenablage zu Text (Tesseract oder `ocrs`) *(prüfen)*
- **Eingang per CLI/Pipe:** `echo foo | clipforge add --folder prompts`
- **Eingang per lokalem Socket/HTTP** für Skripte und Agenten
- **Browser-Erweiterung (optional):** Seite oder Auswahl als Markdown übernehmen

---

## 3. Der Aktionskatalog

Jede Aktion arbeitet auf: **einem Element, einer Auswahl, einem Ordner oder dem Stapel**. Ergebnis wahlweise: *neues Element*, *neue Version*, *direkt in die Zwischenablage*, *an Zielposition einfügen*.

### 3.1 Duplizieren und Vervielfachen
- Duplizieren (Kopie mit neuem Titel)
- Variante erzeugen (Duplikat plus sofortiger Bearbeitungsmodus)
- **N-fach vervielfachen** mit Laufvariable (`{{i}}`, `{{item}}`) → Massenerzeugung aus einer Vorlage
- Vervielfachen mit Liste (jedes Listenelement erzeugt eine Kopie mit Platzhalterersetzung)
- Vervielfachen mit Tabelle (CSV/TSV-Zeilen als Variablensätze)
- Duplizieren in anderen Ordner (Referenz oder echte Kopie)
- Snapshot (eingefrorene Version vor riskanter Bearbeitung)
- A/B-Variante für Prompts (zwei Versionen markieren und später vergleichen)
- Kopie mit Provenienz-Hinweis (Quelle als Kommentar oder Frontmatter)

### 3.2 Zerlegen
Nach Struktur:
- Nach Markdown-Überschriften (Ebene wählbar, H1/H2/H3)
- Nach Codeblöcken (jeder Block ein Element, Sprache als Tag)
- Nach Absätzen, Sätzen, Zeilen
- Nach Listenpunkten oder Tabellenzeilen
- Nach Trennzeilen (`---`, `###`, Leerzeilen-Mehrfach)
- Nach Regex oder Delimiter (frei)
- Nach XML-Knoten, YAML-Top-Level-Keys, TOML-Tabellen, JSON-Array-Einträgen
- Nach Dateiabschnitten in Diffs (pro Datei oder pro Hunk)
- Nach Rollen in Chat-Verläufen (User/Assistant/System/Tool)

Nach Größe (für Kontextfenster):
- In **Chunks nach Token-Limit** (z. B. max. 4000 Tokens)
- Mit Überlappung (Overlap in Tokens oder Sätzen)
- Semantisch ausgerichtet (an Überschriften und Absatzgrenzen schneiden, nie mitten im Codeblock)
- In **N gleich große Teile** (z. B. für parallele Agenten)
- Mit automatischer Nummerierung (`Teil 3/7`) und optionalem Verbindungsprompt („Dies ist Teil x von y, antworte erst nach Teil y“)

Sonstiges:
- **Zerlegen und Einfügen nacheinander** (Stapel-Paste: jeder Shortcut fügt das nächste Teilstück ein)
- Zerlegen in Schlüssel-Wert-Paare
- Zerlegen von Frontmatter und Body

### 3.3 Transformieren

**Formatkonvertierung**
- Markdown ⇄ Plain-Text (Formatierung entfernen oder aufbauen)
- Markdown ⇄ HTML
- YAML ⇄ TOML ⇄ JSON ⇄ XML (strukturerhaltend, mit Warnung bei Verlust)
- CSV/TSV ⇄ Markdown-Tabelle ⇄ JSON ⇄ YAML
- Liste ⇄ Fließtext, Aufzählung ⇄ Nummerierung ⇄ Checkliste (`- [ ]`)
- Überschriftenebenen verschieben (alle H2 → H3)
- Codeblock-Fences hinzufügen/entfernen, Sprache setzen
- Markdown „glätten“ (Setext → ATX, einheitliche Listenmarker, `*` → `-`)
- Tabellen automatisch ausrichten
- Zeilenumbruch hart/weich (reflow auf Spaltenbreite oder Absätze zu einer Zeile)
- Einrückung ändern (Tabs ⇄ Spaces, Ebene +/-)
- Zeilenenden normalisieren (LF/CRLF)

**Strukturieren und Einhüllen (Prompt-Engineering)**
- In **XML-Tags einhüllen** (`<document>`, `<context>`, `<example>`, `<instructions>`), Tag-Namen frei wählbar
- In Codeblock einhüllen (mit passender Fence-Länge, wenn Inhalt selbst Fences enthält)
- Mit Frontmatter versehen (YAML-Header mit Titel, Datum, Tags, Quelle)
- Als `<documents>`-Block mit Index, Quelle und Inhalt (Claude-Langkontext-Muster)
- Als Few-Shot-Beispiel (Eingabe/Ausgabe-Paare)
- Als Rollen-Nachrichten (system/user/assistant) formatieren
- Als JSON-String escapen oder unescapen (für API-Aufrufe)
- Als Heredoc/Shell-sicher quoten (`cat <<'EOF'`)
- Als Chat-Transkript (Sprecher-Präfixe)
- Als Markdown-Zitat (`> `) mit Quellenangabe
- Als Issue/PR-Beschreibung, Commit-Message, Changelog-Eintrag

**Textbearbeitung**
- Groß-/Kleinschreibung (UPPER, lower, Title, Sentence, camelCase, snake_case, kebab-case, PascalCase, SCREAMING)
- Trimmen (Zeilenanfang/-ende), Leerzeilen reduzieren, mehrfache Spaces
- Typografie normalisieren (Smart-Quotes, Gedankenstriche, Unicode-Normalisierung NFC/NFKC, unsichtbare Zeichen und Zero-Width entfernen)
- Zeilen nummerieren oder Nummerierung entfernen
- Zeilen sortieren (alphabetisch, numerisch, nach Länge, natürlich, zufällig), umkehren, mischen
- Duplikate entfernen (Zeilen, Absätze, Sätze)
- Präfix/Suffix pro Zeile
- Suchen/Ersetzen (Regex, Mehrfach-Regelsätze, Capture-Gruppen, Vorschau mit Treffer-Highlighting)
- Wörterbuch-Ersetzungen (Glossar anwenden, z. B. Begriffe vereinheitlichen)
- Spalten bearbeiten (Spalten extrahieren, umordnen, vertauschen) bei tabellarischem Text
- Wrap/Unwrap, Zentrieren, Rahmen (ASCII-Box)
- Umschreiben von Pfaden (absolut ⇄ relativ), Platzhalter für Benutzernamen

**Kodierung**
- Base64, URL-Encoding, HTML-Entities, Unicode-Escapes, Hex
- Hashes (SHA-256, MD5) und UUID-Erzeugung
- Zeitstempel konvertieren (ISO, Unix, lokal)

**Optionale KI-Transformationen (Plugin, lokal oder Remote)**
- Umformulieren, Tonalität ändern, übersetzen (de ⇄ en usw.)
- Zusammenfassen, Titel generieren, Tags vorschlagen
- Zu Prompt optimieren (Rohnotiz → strukturierter Prompt)
- Prompt kritisieren (Mehrdeutigkeit, fehlende Randbedingungen, Widersprüche)
- Fehler im Stacktrace erklären
- Alle KI-Aktionen zeigen vorab Token-Menge und Zielendpunkt an und erfordern Bestätigung bei sensiblen Elementen

### 3.4 Kombinieren
- Zusammenführen mit wählbarem Trenner (Leerzeile, `---`, Überschrift pro Element, Nummerierung)
- Zusammenführen als `<documents>`-Block mit Metadaten
- Zusammenführen in Reihenfolge der Auswahl, Zeit, Titel oder manuell (Drag-and-drop)
- Interleaving (abwechselnd Zeile für Zeile oder Absatz für Absatz aus zwei Elementen)
- Zusammenführen mit Duplikat-Filter (identische Absätze nur einmal)
- **Zeilenweises Verknüpfen (Zip):** Liste A und B → `A[i] : B[i]`
- **Kreuzprodukt:** alle Kombinationen aus zwei Listen
- Anhängen/Voranstellen (Append/Prepend) an bestehendes Element, auch per Shortcut „Zwischenablage an Element anhängen“
- Einfügen an Marker (`<!-- HIER -->`)
- Zusammenführen von Strukturdaten (YAML/JSON/TOML Deep-Merge, mit Konfliktstrategie)
- Merge zweier Versionen (3-Wege-Diff, Konfliktmarker)
- Zusammenführen nach Tag, nach Ordner oder nach Sammlung in einem Schritt
- Sammel-Stapel: „Alles im Stapel zu einem Prompt-Paket kompilieren“

### 3.5 Extrahieren
Muster-basiert:
- URLs, E-Mails, IP-Adressen, Pfade, Datei- und Funktionsnamen, Versionsnummern, Zahlen, Daten, Hashtags, Zitate
- Regex-Extraktion mit Gruppen → Liste, Tabelle oder JSON
- Alle Codeblöcke (optional nach Sprache), nur Code ohne Fences
- Alle Überschriften (Inhaltsverzeichnis/Gliederung)
- Alle Listenpunkte, Checklisten (offen/erledigt), Tabellen
- Alle Zeilen mit Schlüsselwort (TODO, FIXME, ERROR)
- Links und Bilder aus Markdown (mit Alt-Text)
- Frontmatter-Felder
- Bestimmte Schlüssel/Pfade aus YAML/TOML/JSON/XML (`jq`-, `yq`- und XPath-ähnlich)
- Spalten aus Tabellen
- Dateinamen aus Diffs, geänderte Zeilen aus Diffs
- Fehlerzeilen und Stacktrace-Kern aus Logs
- Entitäten (Namen, Orte, Organisationen) und Schlüsselwörter *(optional per lokalem Modell)*
- Glossar aus Text (häufige Fachbegriffe)
- Fragen aus Text, Aufgaben/Action Items
- Zitierte Quellen und Referenzen

Struktur-basiert:
- Ausschnitt nach Zeilen-/Zeichenbereich
- Abschnitt unter einer bestimmten Überschrift
- Erste/letzte N Zeilen/Absätze/Wörter (head/tail)
- Zeilen zwischen zwei Markern

### 3.6 Filtern
- Zeilen behalten/entfernen nach Text, Regex, Länge, Leer, Duplikat
- Kommentare entfernen (je nach Sprache: `//`, `#`, `/* */`, `<!-- -->`)
- Leerzeilen, Zeilenummern, Prompt-Präfixe entfernen
- **ANSI-/Terminal-Escape-Sequenzen entfernen**
- Log-Rauschen entfernen (Zeitstempel, Fortschrittsbalken, wiederholte Zeilen kollabieren: *„123× gleiche Zeile“*)
- Stacktrace auf eigenen Code reduzieren (Frames aus Bibliotheken ausblenden, Muster konfigurierbar)
- Nur Codeblöcke/nur Prosa behalten
- Nur bestimmte Markdown-Elemente (nur Überschriften, nur Tabellen)
- Bilder, Links, HTML-Reste, Emojis entfernen
- Stoppwörter entfernen (für Keyword-Ansichten)
- Nach Sprache filtern (Zeilen nur de/en)
- Filter-Sets speichern und benennen (z. B. „Terminal-Output säubern“)
- **Sensible Daten filtern** (siehe Sicherheit: Redaction)
- Live-Vorschau bei jedem Filter (Diff-Ansicht Vorher/Nachher mit Zeilenzählern und eingesparten Tokens)

### 3.7 Statistik und Analyse
- Zeichen, Wörter, Zeilen, Absätze, Sätze, Codeblöcke
- **Token-Zählung** für wählbare Modelle (Claude, GPT-Familie, Gemini, Llama usw.). Schätzwerte klar als solche kennzeichnen, Abweichungen zwischen Tokenizern anzeigen
- Kosten-Schätzung (frei konfigurierbarer Preis pro 1M Tokens, Eingabe/Ausgabe)
- **Kontextbudget-Balken:** Auswahl vs. Kontextfenster des Zielmodells (z. B. 200k), mit Warnschwelle
- Token-Verteilung nach Abschnitt (welcher Teil frisst am meisten? Heatmap)
- Häufigste Wörter/Begriffe, Wiederholungsanteil (Redundanzgrad)
- Lesbarkeitsindex (Flesch/Wiener Sachtextformel für de)
- Sprache erkennen
- Struktur-Übersicht: Gliederungsbaum mit Zeilen- und Token-Zahlen pro Knoten
- Format-Validität (YAML/TOML/XML/JSON valide? Fehler mit Zeilennummer)
- Markdown-Lint (Überschriftenfolge, tote Links nur syntaktisch, uneinheitliche Listen)
- Ähnlichkeit zweier Elemente (Jaccard, Levenshtein, Embedding optional)
- Diff-Statistik (+/- Zeilen)
- Statistik über Ordner/Sammlung (Gesamttokens, Anzahl, Typen)
- Nutzungsstatistik (welche Elemente/Aktionen wie oft, Einsparung durch Kompaktierung kumuliert)
- Prompt-Check: Vorhandensein von Rolle, Ziel, Format, Beispielen, Randbedingungen (regelbasiert)
- Platzhalter-Check: unaufgelöste `{{variablen}}` finden

### 3.8 Komprimieren und Kompaktieren (Kontextschonung)

**Verlustfrei (Standard)**
- Whitespace- und Leerzeilen-Normalisierung
- Redundante Trenner und Dekor entfernen (`=====`, ASCII-Rahmen)
- Markdown verschlanken (Emphasis, überflüssige Escapes, HTML-Kommentare)
- Tabellen kompakt (ohne Padding)
- JSON/YAML minifizieren oder kompakt serialisieren
- Duplikate und wiederholte Blöcke zusammenfassen
- Pfade kürzen (gemeinsamen Präfix ersetzen: `$ROOT/...`)
- Log-Zeilen-Kollabierung mit Zähler
- Lange Zeilen/Base64-Blobs/Minified-Code durch Platzhalter ersetzen (`[base64, 12 KB]`)

**Verlustbehaftet (mit Vorschau und Rückgängig)**
- Kommentare und Docstrings entfernen
- Kürzen auf Zeilen-/Token-Limit: Anfang+Ende behalten, Mitte ersetzen (`… 840 Zeilen ausgelassen …`)
- Nur Signaturen behalten (Funktions-/Klassenköpfe, über `tree-sitter`), Rumpf weglassen → Code-Skelett/Repo-Map
- Nur Überschriften plus erster Satz pro Abschnitt
- Extraktive Zusammenfassung (Schlüsselsätze, ohne LLM)
- Stoppwort- und Füllwort-Reduktion (nur für Maschinenleser, mit Warnung)
- Abkürzungs-Glossar (häufige lange Begriffe → Kürzel mit Legende am Anfang)
- Zielgrößen-Modus: *„Bring das auf 2000 Tokens“*, wendet nacheinander die mildesten Maßnahmen an, bis das Ziel erreicht ist, und zeigt das Protokoll
- Abstraktive Zusammenfassung per optionalem LLM (Lokal/Remote)
- Kompaktierung von Chat-Verläufen: ältere Turns zusammenfassen, letzte N Turns wörtlich behalten, Entscheidungen und offene Punkte separat sichern („Handoff“-Format)

**Kompaktierungs-Profile**
- Profile je Zielsystem: *Claude Code Kontext*, *Chatbot-Web*, *API-Aufruf*, *Mensch lesbar*
- Anzeige: Vorher/Nachher-Tokens, Einsparung in Prozent

### 3.9 Pinnen
- Pin per Shortcut oder Klick, Pins bleiben bei Aufräumaktionen und Historienlimit erhalten
- Pin-Gruppen (Farben), Pin-Reihenfolge per Drag-and-drop
- **Slots 1-9:** globale Shortcuts `Meta+1..9` fügen das Element ein
- Pin „nur für diese App“ (kontextabhängige Pins, z. B. nur in Konsole)
- Temporäre Pins (verfallen nach Zeit oder Sitzung)
- Pin-Leiste als schwebendes, immer sichtbares Panel (optional)
- Angepinnte Elemente als Bausteine direkt in Vorlagen referenzierbar (Live-Verknüpfung: Änderung am Pin ändert die Vorlage)

### 3.10 Einordnen, Sortieren, Organisieren
- Drag-and-drop zwischen Ordnern, Mehrfachauswahl, Shortcut „Verschieben nach…“ mit Fuzzy-Ordnersuche
- Mehrfach-Zugehörigkeit (Element in mehreren Ordnern/Sammlungen)
- Tags hinzufügen/entfernen per Schnell-Eingabe (`#tag`), Tag-Vorschläge aus Inhalt und Quelle
- Hierarchische und Schlüssel-Wert-Tags (`status:entwurf`, `modell:claude`)
- **Smarte Sammlungen:** gespeicherte Abfragen wie `tag:prompt AND typ:markdown AND tokens<2000 AND zuletzt<7d`
- Automatik-Regeln (Quelle, Inhaltstyp, Regex, Größe → Ordner/Tag/Aktion)
- Sortierung in Ordnern: manuell, Datum, Nutzung, Titel, Größe, Tokens, Typ, Relevanz
- **Sortieren und Zusammenfügen in einem Schritt:** Auswahl sortieren → kombinieren → Ergebnis in neuen Ordner
- Ordner-Vorlagen (z. B. „Neues Projekt“ legt Unterordner Kontext/Prompts/Ergebnisse an)
- Farben, Icons, Emojis für Ordner und Tags
- Archivieren, Papierkorb mit Frist, Wiederherstellen
- Auto-Aufräumen (Elemente im Eingang älter als N Tage → Archiv, außer gepinnt/getaggt)
- Zusammenführen doppelter Ordner, Tags umbenennen/zusammenlegen (global)
- Ordner exportieren als Verzeichnisbaum aus `.md`-Dateien (siehe Export)

### 3.11 Umbenennen und Differenzieren
- Automatische Titel (erste Zeile, Überschrift, Schlüsselphrase, optional LLM)
- Namensschema pro Ordner (`{datum}-{typ}-{titel}`)
- **Massen-Umbenennung** mit Mustern, Regex, Nummerierung und Vorschau
- **Differenzieren ähnlicher Elemente:** bei Namenskollision automatisch eindeutige Suffixe aus dem unterscheidenden Merkmal (`prompt-v2`, `prompt-nur-de`) statt `(1)`, `(2)`
- Unterschiedsansicht zweier/mehrerer ähnlicher Elemente (Diff, Wort-Diff, Absatz-Diff)
- Versionsketten visualisieren (Original → Transformationen)
- Slug-Erzeugung für Dateinamen beim Export

### 3.12 Vorlagen und Prompt-Bausteine
- Vorlagen mit Platzhaltern: `{{clipboard}}`, `{{selection}}`, `{{element:ordner/name}}`, `{{date}}`, `{{input:Frage}}`, `{{choice:a|b|c}}`, `{{file:pfad}}`, `{{stack}}`, `{{stack.join("\n---\n")}}`
- Formularmodus: Vorlage zeigt beim Einsetzen ein Eingabeformular für Variablen
- Zwischenablage-Inhalt per Shortcut direkt in Vorlage einsetzen und Ergebnis in die Zwischenablage legen („Einsetzen & Kopieren“)
- Vorlagenbibliothek (mitgelieferte Startersammlung):
  - Code-Review, Bug-Analyse, Refactoring-Auftrag, Testgenerierung
  - Zusammenfassung, Übersetzung, Umformulierung, Meeting-Notizen → Aufgaben
  - Agent-Auftrag (Ziel, Randbedingungen, Akzeptanzkriterien, Nicht-Ziele)
  - Handoff/Zwischenbericht zwischen Sitzungen
  - Rollen-/System-Prompts (Gerüst)
  - Commit-Message, PR-Beschreibung, Issue-Vorlage
- Verschachtelte Vorlagen (Vorlage enthält Vorlage)
- Bedingte Blöcke (`{{#if tests}}…{{/if}}`) und Schleifen über Stapel/Liste
- Vorlagen-Varianten pro Zielmodell (Claude bevorzugt XML-Tags, andere Modelle ggf. Markdown)
- Versionierung von Vorlagen und Vergleich der Ergebnisqualität (manuelle Bewertung 👍/👎 am Ergebnis-Element)
- **Prompt-Zusammenbau-Editor:** Bausteine (Rolle, Kontext, Aufgabe, Format, Beispiele, Constraints) per Drag-and-drop anordnen, live Token-Zähler
- Prompt-Linter: unaufgelöste Variablen, doppelte Anweisungen, Widersprüche (regelbasiert), fehlendes Ausgabeformat
- Import/Export von Vorlagen als einzelne `.md`-Dateien mit Frontmatter

### 3.13 Verknüpfen mit Ordnern, Tags, Sammlungen (Schnellaktionen)
- „Schnellablage“-Dialog: Tastenkürzel → Fuzzy-Auswahl Ordner/Tag → Enter
- Zuletzt benutzte Ziele, Favoritenziele
- Mehrfachziel (Ordner + 3 Tags in einem Schritt)
- Pro-Ziel-Shortcuts (`Alt+P` = Ordner Prompts)
- Rückgängig für jede Ablage

---

## 4. Paste- und Ausgabe-Funktionen

- **Paste-Modi:** wie kopiert, als Plain-Text, als Markdown, als Codeblock, als Zitat, als Zeile (alles in eine Zeile), als Liste
- **Paste-Transformation on the fly:** Shortcut + Modus, ohne das Element zu verändern
- **Sequenz-Paste (Stack):** Element für Element nacheinander einfügen (FIFO/LIFO), auch aufgeteilte Chunks
- **Mehrfach-Paste:** mehrere Elemente mit Trenner in einem Rutsch
- Einfügen per Simulation (xdotool unter X11; unter Wayland je nach Compositor `ydotool`, Portal oder `wtype`) *(prüfen)*
- Tippen statt Einfügen (für Felder, die Paste blockieren)
- Einfügen mit Verzögerung/Auto-Enter (für Terminal und Chat-Eingaben)
- Paste-Vorschau (Popup am Cursor mit gewähltem Modus)
- **Zielprofile:** Terminal (Bracketed Paste beachten, keine unbeabsichtigte Ausführung), Browser-Chat, Editor, IDE
- Bei mehrzeiligem Einfügen ins Terminal Warnung/Bestätigung (Schutz vor Befehlsausführung)
- Ausgabe in Datei (neu/anhängen) direkt aus dem Element
- Als Datei bereitstellen (Drag-out in Chatfenster/Dateimanager als `.md`, `.txt`, `.yaml`)
- Zwischenablage-Inhalt als Dateianhang für Chatbots (große Texte als Datei statt Paste)

---

## 5. LLM- und Agenten-spezifische Funktionen

### 5.1 Kontext-Engineering
- **Kontext-Paket (Bundle):** Auswahl von Elementen/Dateien → ein Paket mit Inhaltsverzeichnis, Metadaten, Token-Summe und Reihenfolge-Optimierung
- Reihenfolge-Strategien: Lange Dokumente zuerst, Frage zuletzt (bekannte Empfehlung für Langkontext), wichtige Informationen an Anfang/Ende platzieren
- **Repo-Map/Projektübersicht:** Verzeichnisbaum plus Signaturen als kompakter Kontext (aus gewähltem Ordner)
- **Datei-Bundler:** mehrere Dateien mit Pfad-Header zu einem Block (`### path/to/file.rs`), `.gitignore` respektieren
- Kontext-Diet: Auswahl iterativ verkleinern bis Zielbudget (siehe Kompaktierung)
- Duplikat-Erkennung über Elemente hinweg im Paket (gleiche Passagen nur einmal)
- Kontext-Budget-Planer: Anteile für System-Prompt, Dokumente, Verlauf, Antwortreserve
- Prompt-Caching-Hilfe: stabile Teile nach vorn, variable Teile nach hinten sortieren und Cache-Grenze markieren *(modellabhängig prüfen)*
- Notizen/Memory-Elemente: dauerhafte Fakten (Projekt-Konventionen) als wiederverwendbare Kontextbausteine mit Aktualitätsdatum
- Kontext-Snapshots pro Aufgabe (Projektzustand einfrieren und wieder laden)
- Sitzungs-Handoff: Kontext + offene Punkte + Entscheidungen als Übergabedokument für neue Chat-/Agentensitzung

### 5.2 Agent-Dateien und Konventionen
- Editor/Generator für `CLAUDE.md`, `AGENTS.md`, `GEMINI.md`, `.cursorrules` und ähnliche Dateien (Vorlagen, Abschnitte, Linter auf Länge/Redundanz)
- Regel-Baukasten: Bausteine (Stil, Tests, Git-Regeln, Sicherheitsregeln) kombinieren und in mehrere Zielformate exportieren
- Vergleich: gleiche Regeln in verschiedenen Agent-Formaten synchron halten (eine Quelle, mehrere Ausgaben)
- Skill-/Slash-Command-Dateien (Markdown mit Frontmatter) erstellen und prüfen
- Auftragsvorlagen für Agenten (Ziel, Dateien, Akzeptanzkriterien, Verbote, Ausgabeformat)
- Planungs-Vorlagen (Schritte, Risiken, Rückfallpunkte)
- Subagenten-Aufträge: Aufgabe in N Teilaufträge zerlegen mit je eigenem Kontextpaket
- Review-Vorlagen für Agenten-Ergebnisse (Checkliste)
- Prüfung von Agenten-Anweisungen auf Widersprüche und Überlänge

### 5.3 Ergebnisse verarbeiten
- LLM-Antwort bereinigen: Floskeln am Anfang/Ende entfernen („Gerne! Hier ist…“), nur Codeblöcke extrahieren
- Codeblöcke einer Antwort einzeln in Dateien speichern (Dateiname aus Kommentar/Fence-Info)
- Diff aus Antwort extrahieren und auf Zwischenablage-Datei anwenden (`patch`-ähnlich, Vorschau)
- Tool-Call-/JSON-Blöcke extrahieren und validieren
- Gedankenblöcke/`<thinking>`-Abschnitte ein- oder ausblenden
- Antworten verschiedener Modelle nebeneinander (Side-by-Side) und Diff
- Ergebnis-Bewertung und Notizen (was funktionierte, welcher Prompt gehörte dazu)
- Verknüpfung Prompt ⇄ Antwort (Ergebnis-Element zeigt seinen Prompt, Version und Modell)
- Antwort in Aufgabenliste/Checkliste überführen
- Chat-Export einlesen (Claude/ChatGPT-Exportformate als JSON/Markdown) und nach Turns zerlegen, Turns einzeln wiederverwenden *(Formate prüfen)*

### 5.4 Fehler- und Terminalarbeit
- Terminal-Output bereinigen (ANSI, Fortschritt, Wiederholungen)
- Stacktrace-Reduzierer und Sprach-Erkennung (Rust, Python, JS, Java usw.)
- Fehlerpaket bauen: Fehlermeldung + relevanter Code-Ausschnitt + Umgebungsinfo (Version, OS) aus Vorlage
- Kommando + Ausgabe als Paar speichern (`$ cmd` / Output)
- Diff-Hilfen: `git diff` kompakt, nur Dateiliste, nur Hunk-Köpfe
- Pfad- und Benutzernamen-Anonymisierung im Log

### 5.5 Mensch ⇄ LLM Kommunikation
- „Kopieren für Chatbot“-Profil: Markdown, Codeblöcke korrekt umzäunt, Länge geprüft
- „Kopieren für Agent“-Profil: Pfade absolut, Kontext knapp, Anweisungen am Ende
- „Kopieren für Mensch“-Profil: Antwort ohne Prompt-Artefakte, formatiert für E-Mail/Dokument
- Vorlagen für Rückfragen (Klärungsfragen), Korrekturen („Das ist nicht gemeint, weil …“)
- Follow-up-Bausteine („Fasse zusammen und liste offene Punkte“)
- Sprachwechsel: Prompt auf Englisch umsetzen, Antwort auf Deutsch zurückholen (mit Fachbegriff-Glossar)

---

## 6. Pipelines, Makros und Automatisierung

- **Pipeline-Editor:** Aktionen als Kacheln aneinanderreihen (Filter → Extrahieren → Komprimieren → In Vorlage → Kopieren), mit Zwischenvorschau pro Schritt
- Pipelines als Text definierbar (YAML/TOML), versionierbar, teilbar
- Auslöser: Shortcut, Befehlspalette, beim Kopieren (Regel), Zeitplan, CLI, Ordner-Eintrag
- Parameter pro Pipeline (z. B. `max_tokens`, `ziel_ordner`)
- Verzweigung nach Inhaltstyp (wenn Stacktrace, dann A; sonst B)
- Batch-Modus: Pipeline auf alle Elemente einer Auswahl/eines Ordners anwenden, Fortschritt und Fehlerprotokoll
- Trockenlauf mit Diff-Ansicht, danach Anwenden
- Rückgängig als ganzer Lauf
- Mitgelieferte Pipelines:
  - *Terminal → Prompt-fertig*
  - *Webseite (HTML) → kompaktes Markdown*
  - *Chat-Antwort → nur Code speichern*
  - *Mehrere Notizen → ein Briefing*
  - *Log → Fehlerkern*
  - *Lange Datei → Chunks mit Nummerierung*
- **Skripting:** eingebettete Sprache (z. B. Rhai oder Lua) für eigene Aktionen, mit Sandbox und Zeitlimit *(prüfen)*
- **Externe Befehle als Aktionen:** beliebiges Programm mit stdin/stdout einbinden (`jq`, `pandoc`, `sed`, `fabric`, `llm`-CLI) mit Konfigurationseintrag
- **Plugins:** WASM-Module für sichere, sprachunabhängige Aktionen *(Aufwand: hoch, später)*
- Hotkey-Sets pro Anwendung
- Zeitgesteuerte Aufräumregeln

---

## 7. Suche und Wiederfinden

- Volltextsuche mit Index (SQLite FTS5 oder `tantivy`), Ergebnis in Millisekunden
- Fuzzy-Suche, Regex-Suche, Phrasensuche, Negation
- Filter: Typ, Tag, Ordner, Quelle-App, Zeitraum, Größe, Tokens, gepinnt, sensibel
- Suchsyntax: `tag:prompt typ:md app:konsole zuletzt:7d "genauer Satz"`
- Gespeicherte Suchen als Sammlung
- Treffer-Kontext und Highlighting im Element
- Semantische Suche (lokale Embeddings, optional) *(Aufwand und RAM prüfen)*
- „Ähnliche Elemente“-Vorschlag
- Schnellstart-Popup (globaler Shortcut), sofort tippen, Enter fügt ein
- Verlauf der zuletzt genutzten Aktionen und Ziele
- Suche innerhalb von Versionen/Provenienz
- Zeitleiste/Kalenderansicht („Was habe ich am Dienstag kopiert?“)
- Sitzungen/Projekte als Kontext: Ansicht nach Projekt filtern, aktives Projekt setzen (alle neuen Elemente erhalten automatisch dessen Tag/Ordner)

---

## 8. Oberfläche (GUI)

### 8.1 Layout
- **Schnell-Popup** (am Cursor/zentriert): Suche, letzte Elemente, Aktionsleiste, Vorschau
- **Hauptfenster:** Ordnerbaum links, Elementliste Mitte, Vorschau/Editor rechts, Aktionen/Inspector
- **Befehlspalette** (`Ctrl+Shift+P`-Stil): alle Aktionen, Ordner, Vorlagen, Pipelines per Fuzzy-Suche
- **Pin-/Slot-Leiste** als optionales Seitenpanel
- **Stapel-Panel:** Arbeitsmenge mit Drag-Sortierung, Live-Summe (Tokens), Button „Kompilieren“
- Kompakt-, Normal-, Detail-Ansicht der Liste
- Mehrfach-Fenster/Tabs (z. B. Stapel separat)

### 8.2 Editor und Vorschau
- Eingebauter Editor (Plain und Markdown), Syntax-Highlighting (`syntect` oder `tree-sitter`)
- Split-Ansicht: Quelltext ⇄ gerendertes Markdown
- Diff-Ansichten: Inline, Side-by-Side, Wort-Diff
- Tabellen-Ansicht für CSV/TSV
- Baum-Ansicht für YAML/TOML/JSON/XML (falten/entfalten, Pfad kopieren)
- Gliederungsleiste (Outline) für Markdown, Klick springt
- Zeilennummern, Zeilen-Selektion → „Auswahl als eigenes Element“
- **Markierungen:** Textpassagen farbig markieren, mit Notiz versehen, nur Markierungen extrahieren/kombinieren (Highlights → Briefing)
- Multi-Cursor und Block-Auswahl (Basis)
- Token-Heatmap-Overlay (teure Abschnitte hervorheben)
- Anzeige unsichtbarer Zeichen
- Undo/Redo pro Element, Versionsverlauf mit Zeitschieber

### 8.3 Bedienung
- Vollständig tastaturbedienbar, konfigurierbare Shortcuts, Vim-/Emacs-Modus optional
- Kontextmenü mit Top-Aktionen je Inhaltstyp (kontextabhängig: bei Markdown andere Aktionen als bei Log)
- **Aktions-Vorschläge:** Zeigt anhand des Inhalts die 3-5 wahrscheinlichsten Aktionen (regelbasiert, lernt aus Nutzung)
- Drag-and-drop überall (Elemente, Ordner, Tags, Aktionen auf Elemente)
- Mehrfachauswahl mit Shift/Ctrl, Auswahl invertieren, nach Kriterium auswählen
- Vorschau vor Anwenden bei jeder destruktiven oder verlustbehafteten Aktion
- Toast mit Rückgängig-Schaltfläche
- Hell/Dunkel, Anpassung an KDE-Farbschema, Schriftarten, Dichte
- Barrierefreiheit: Tastaturfokus, Screenreader-Labels, Kontrast
- Deutsch und Englisch lokalisiert
- Onboarding: Beispiel-Pipelines, Tour, Import aus Klipper/CopyQ/Diodon

---

## 9. KDE- und Linux-Integration

- **Ersatz für Klipper:** Klipper deaktivieren oder dessen Verlauf übernehmen *(Koexistenz klären: zwei Manager gleichzeitig verursachen Konflikte)*
- Systemtray über StatusNotifierItem (Rust: `ksni`), Statusanzeige (aktiv/pausiert, Stapelgröße)
- **Globale Shortcuts** über KGlobalAccel (D-Bus) bzw. XDG Global Shortcuts Portal; Einträge erscheinen in den Plasma-Systemeinstellungen
- Wayland: Zwischenablage-Überwachung über Data-Control-Protokolle (`wlr-data-control`, `ext-data-control`) *(Unterstützung durch KWin je nach Plasma-Version prüfen)*; X11: XFixes-Selection-Events
- Rust-Crates für Zwischenablage: `wl-clipboard-rs`, `arboard`, `x11-clipboard` *(Eignung prüfen)*
- D-Bus-Schnittstelle (`zbus`) für Fernsteuerung und KRunner/Plasmoid-Integration
- **KRunner-Plugin:** Elemente per Alt+Leertaste suchen und einfügen *(Aufwand prüfen)*
- Plasma-Widget (optional, später) als Schnellzugriff
- Autostart über `.desktop`-Datei/systemd-User-Service
- Dolphin-Dienstmenü: Datei → „An Zwischenablage-Manager senden“ / „Inhalt als Element“
- Benachrichtigungen über freedesktop/KNotification
- MX-Linux: Paketierung als `.deb`, optional AppImage; keine systemd-Abhängigkeit voraussetzen (MX nutzt standardmäßig SysVinit/systemd wählbar) → Autostart über XDG-Autostart statt nur systemd *(prüfen)*
- Konfiguration unter `~/.config/clipforge/`, Daten unter `~/.local/share/clipforge/` (XDG-konform)
- Drag-and-drop-Interop mit Chatfenstern im Browser (Dateien und Text)
- Mehrere Bildschirme/HiDPI korrekt

---

## 10. CLI, API und Integrationen

- **CLI `clipforge`:** `add`, `get`, `list`, `search`, `run <pipeline>`, `paste`, `stack push/pop`, `export`, `stats --tokens`
- Pipe-freundlich (`clipforge get --last | clipforge run terminal-clean | wl-copy`)
- Lokaler Unix-Socket (kein offener Netzwerkport als Default)
- **MCP-Server:** Agenten (Claude Code, Gemini-Tools u. a.) können kontrolliert Elemente lesen/schreiben, suchen, Pipelines auslösen. Strikte Rechte pro Ordner (Standard: nur Ordner „Agent-Kontext“ lesbar), Bestätigungsabfrage für Zugriff auf andere Ordner *(Protokolldetails prüfen)*
- Shell-Integration: Ausgabe des letzten Befehls ins Element (`clipforge capture-last`) für bash/zsh/fish
- Editor-Integration (Neovim/VS Code/Kate): Auswahl senden, Element einfügen
- Git-Integration: aktuellen Diff, Branch, letzte Commits als Kontextelement
- Ordner-Sync mit Dateisystem: Ordner ⇄ Verzeichnis aus `.md`-Dateien (bidirektional, `notify`-Dateiüberwachung) → nutzbar mit Obsidian/Git
- Webhook-/Skript-Hooks bei Ereignissen (neues Element, Pipeline fertig)
- Optionale LLM-Anbindung: lokale Modelle (Ollama, llama.cpp-Server) und Remote-APIs, API-Schlüssel im KDE Wallet/Secret Service
- Token-Zähler offline (eingebettete Tokenizer-Daten, `tiktoken-rs`, `tokenizers`) *(Genauigkeit je Modell prüfen)*

---

## 11. Import, Export, Sicherung

- Export: Element, Auswahl, Ordner, Sammlung als `.md`, `.txt`, `.yaml`, `.toml`, `.xml`, `.json`
- Export als Verzeichnisbaum mit Frontmatter (Titel, Tags, Datum, Quelle)
- Export als ein einzelnes Kontextdokument
- Import aus Klipper, CopyQ, Diodon, Textdateien, Markdown-Ordnern, Obsidian-Vault
- Vollständiges Backup/Restore (verschlüsselbar), automatische Sicherung
- Datenbank-Wartung: Kompaktieren, Integritätsprüfung, Größenlimit mit Auto-Bereinigung
- Teilen: Element als Datei/Share-Link ist bewusst nicht Teil des Kerns (lokal-first). Optional: Export-Paket für Dritte mit Secret-Prüfung vor Weitergabe

---

## 12. Sicherheit und Datenschutz

- **Secret-Scanner:** erkennt API-Schlüssel, Tokens, Private Keys, Passwörter, `.env`-Zeilen, JWTs, Kreditkarten, IBANs (Regex + Entropie-Heuristik)
- **Redaction:** automatisch oder per Aktion maskieren (`[REDACTED:api_key]`) mit Option, Platzhalter später wiederherzustellen (lokale Zuordnungstabelle)
- **Pseudonymisierung:** Namen, E-Mails, Hostnamen, Pfade durch konsistente Platzhalter ersetzen, nach der LLM-Antwort rückübersetzen (Round-Trip)
- Warnung vor dem Einfügen oder Senden, wenn sensible Inhalte erkannt wurden (besonders bei KI-Aktionen und MCP-Zugriff)
- Als sensibel markierte Elemente: nie im Popup-Vorschautext, nie über MCP/CLI ohne Bestätigung, Auto-Löschen nach X Sekunden/Minuten
- **Flüchtige Elemente:** Passwortmanager-Einträge nicht speichern oder nach kurzer Zeit löschen
- **Tresor:** verschlüsselte Ablage (SQLCipher oder `age`/XChaCha20, Schlüssel aus Passphrase oder Secret Service), automatische Sperre bei Inaktivität/Bildschirmsperre
- Datenbank-Verschlüsselung optional für alles
- App-Blacklist/Whitelist, Domain-/Fenstertitel-Regeln (z. B. „Banking“ nie erfassen)
- Protokoll der KI-/MCP-Zugriffe (wer hat was gelesen)
- Keine Telemetrie, keine Cloud, keine Netzwerkzugriffe ohne explizite Aktivierung
- Prompt-Injection-Hinweise: Kennzeichnung von Elementen aus fremder Quelle (Web, E-Mail) beim Einspeisen in Agentenkontexte, optionaler Scan auf typische Injection-Muster („ignoriere alle vorherigen Anweisungen“)
- Sichere Löschung (Überschreiben im SQLite-Free-Space mit `secure_delete`)

---

## 13. Zusatzideen (Kür)

- **Zwischenablage-Verlauf als Timeline** mit Sitzungs-Gruppierung („Debug-Session 14:00-15:30“)
- **Multi-Clipboard-Slots als „Benannte Register“** (wie Vim: `"a`, `"b`)
- **Automatische Sitzungs-Zusammenfassung** am Tagesende (optional, lokal)
- **Prompt-Bibliothek mit Metriken:** wie oft genutzt, durchschnittliche Tokenzahl, Bewertung
- **Glossar-/Terminologie-Manager** für konsistente Fachbegriffe in Prompts
- **Beispiel-Bank (Few-Shot):** gute Ein-/Ausgabepaare sammeln, per Tag auswählen, automatisch in Prompt einsetzen
- **Checklisten-Modus:** Element als abhakbare Liste mit Fortschritt
- **Zeitlich gebundene Elemente:** „Erinnere mich an dieses Element in 2 h“
- **Quell-Tracking:** Element merkt sich Datei+Zeilenbereich, Rück-Sprung in den Editor
- **Reverse-Lookup:** „Wo habe ich dieses Snippet schon einmal benutzt?“
- **Kontext-Alterung:** Warnung, wenn ein Kontextelement älter als X Tage ist (veraltete Projektinfos)
- **Diff gegen Datei:** Element mit aktuellem Dateistand auf der Platte vergleichen
- **Mehrsprachige Rechtschreib-/Grammatikprüfung** (lokal, z. B. `nlprule` oder LanguageTool optional) *(prüfen)*
- **Sprach-/Diktat-Eingabe** über lokales Whisper (ein Element per Sprache erzeugen) *(optional, später)*
- **Bild-Funktionen:** Bild verkleinern/komprimieren vor Upload an Chatbots, Screenshot beschneiden/markieren, Bild → Text (OCR), Bildbeschreibung per Vision-Modell (optional)
- **QR-Code** aus Element erzeugen (Übergabe ans Handy), QR aus Bild lesen
- **Formel-/LaTeX-Helfer:** LaTeX ⇄ Unicode, Mermaid-Diagramm-Vorschau
- **Mermaid-/PlantUML-Blöcke** aus Text extrahieren und rendern
- **Zufalls-/Platzhalterdaten** erzeugen (Lorem, UUIDs, Testdatensätze) für Prompts und Tests
- **Einheiten-/Währungs-/Zeitzonen-Umrechnung** im Text (erkannte Werte inline)
- **Taschenrechner:** markierten Ausdruck auswerten
- **Gamification-freie Produktivitätsansicht:** Einsparung durch Kompaktierung (Tokens, Euro) über Zeit

---

## 14. Priorisierung

### Phase 1: MVP (Kern, Alltagstauglichkeit)
1. Erfassung (X11/Wayland), SQLite-Speicher, Dedup, Ausschlussregeln für Passwortmanager
2. Popup mit Fuzzy-Suche, Einfügen, Pins, Ordner, Tags
3. Aktionen: Duplizieren, Zusammenführen, Zerlegen (Überschrift/Absatz/Zeile/Codeblock), Filter (Zeilen, ANSI, Leerzeilen), Extraktion (Regex, Codeblöcke, URLs)
4. Token-Zähler und Statistik, Diff-Vorschau, Undo/Versionen
5. Vorlagen mit Platzhaltern (`{{clipboard}}`)
6. Befehlspalette, Tastatur-Shortcuts, Tray, Autostart
7. Verlustfreie Kompaktierung

### Phase 2: Power-Funktionen
1. Pipelines (Editor + Dateiformat), Batch-Modus
2. Stapel/Sequenz-Paste, Chunking nach Tokens, Kontext-Bundles
3. Format-Konvertierungen (YAML/TOML/JSON/XML/Markdown/HTML)
4. Smarte Sammlungen, Automatik-Regeln, Massen-Umbenennung
5. Secret-Scanner, Redaction, Pseudonymisierung
6. CLI, lokaler Socket, Ordner-⇄-Verzeichnis-Sync
7. Verlustbehaftete Kompaktierung (Skeleton via tree-sitter, Zielgrößen-Modus)

### Phase 3: Agenten-Ökosystem
1. MCP-Server mit Rechtesystem
2. Agent-Datei-Generator (CLAUDE.md/AGENTS.md/GEMINI.md), Regel-Baukasten
3. Prompt-Zusammenbau-Editor, Prompt-Linter
4. Ergebnis-Verarbeitung (Code extrahieren, Diff anwenden, Turn-Zerlegung)
5. Optionale LLM-Anbindung (lokal/remote), KI-Transformationen
6. Tresor/Verschlüsselung

### Phase 4: Kür
Scripting (Rhai/Lua), WASM-Plugins, KRunner/Plasmoid, semantische Suche, OCR, Sprache, Rest aus Abschnitt 13.

---

## 15. Rust-Architekturskizze

### 15.1 Struktur (Cargo-Workspace)
- `core`: Datenmodell, Versionierung, Aktionsengine (rein, ohne GUI, gut testbar)
- `actions`: Aktionen als Traits (`Action: Input → Output + Vorschau + Undo`)
- `pipeline`: Parser (YAML/TOML), Ausführung, Trockenlauf
- `store`: SQLite (`rusqlite`), FTS5, Migrationen, optional SQLCipher
- `capture`: Backend für X11/Wayland, Normalisierung der MIME-Typen
- `tokens`: Tokenizer-Abstraktion, Modelltabelle (Kontextfenster, Preise, konfigurierbar)
- `detect`: Inhaltstyp-Erkennung, Spracherkennung, Secret-Scanner
- `gui`: Oberfläche
- `cli`: Kommandozeile
- `ipc`: Unix-Socket, D-Bus, MCP

### 15.2 Bibliotheken (Kandidaten, prüfen)
| Bereich | Kandidaten |
|---|---|
| GUI | `iced`, `egui`, `slint`, oder Qt via `cxx-qt` (bessere KDE-Optik, größere Abhängigkeit) |
| Zwischenablage | `wl-clipboard-rs`, `arboard`, `x11rb` |
| Markdown | `comrak`, `pulldown-cmark` |
| Strukturformate | `serde_yaml`/`serde_yml`, `toml`/`toml_edit`, `quick-xml`, `serde_json` |
| Code-Parsing | `tree-sitter` + Grammatiken |
| Highlighting | `syntect` |
| Diff | `similar` |
| Regex | `regex`, `fancy-regex` |
| Tokenizer | `tiktoken-rs`, `tokenizers` |
| Suche | SQLite FTS5, `tantivy`, `nucleo` (Fuzzy) |
| Parallelität | `rayon`, `tokio` |
| D-Bus/Tray | `zbus`, `ksni` |
| Hotkeys | KGlobalAccel via `zbus`, XDG-Portal (`ashpd`) |
| Skripting | `rhai`, `mlua` |
| Plugins | `wasmtime` |
| Dateiüberwachung | `notify` |
| Verschlüsselung | SQLCipher, `age`, `chacha20poly1305` |
| HTML → Markdown | `htmd`, `html2md` |

### 15.3 Designentscheidungen
- Aktionen sind reine Funktionen auf Text/Struktur → leicht testbar, leicht als Pipeline-Schritte nutzbar
- Große Texte als Rope/Slices bearbeiten (`ropey`), keine unnötigen Kopien
- Versionen als Delta oder komprimierte Blobs (zstd) speichern
- Tokenizer lazy laden (RAM)
- Aktionen in Hintergrund-Threads, GUI bleibt flüssig, Abbruch möglich
- Konfiguration als Dateien (TOML), Vorlagen/Pipelines als `.md`/`.yaml` → gut in Git ablegbar
- Plug-in-Schnittstelle früh als Trait definieren, auch wenn Plugins später kommen
- Property-Tests (`proptest`) für Transformationen (z. B. „verlustfreie Kompaktierung ist umkehrbar, wo versprochen“)

---

## 16. Offene Entscheidungen (bitte klären)

1. **GUI-Toolkit:** Native KDE-Optik (Qt/`cxx-qt`) oder rein Rust (`iced`/`egui`/`slint`) mit leichterem Build?
2. **Wayland oder X11 als Hauptziel?** Das bestimmt Erfassung, globale Shortcuts und Einfüge-Simulation.
3. **Daten-Hoheit:** SQLite als Wahrheit oder Dateisystem (Markdown-Ordner) als Wahrheit mit SQLite als Index?
4. **KI-Anbindung im Kern oder erst als Plugin?** Empfehlung: Plugin.
5. **Welche Zielmodelle** für Token-Zähler zuerst (Claude, GPT, Gemini, Llama)?
6. **Soll ein MCP-Server von Anfang an eingeplant werden?** Empfehlung: Architektur ja, Umsetzung Phase 3.
7. **Koexistenz oder Ersatz von Klipper** (Import des bestehenden Verlaufs)?
8. **Umfang des Editors:** reines Bearbeiten für Elemente oder Anspruch eines kleinen Markdown-Editors?

---

## 17. Mögliche nächste Schritte

1. Funktionen mit **Aufwand (S/M/L)** und **Nutzen (1-5)** bewerten und das MVP final schneiden.
2. Datenmodell (SQLite-Schema) und Aktions-Trait konkret entwerfen.
3. Proof of Concept: Erfassung unter deinem Desktop-Setup (Wayland/X11), Popup mit Suche, 5 Kernaktionen.
4. Pipeline-Format (YAML) spezifizieren.
5. Eine Test-Suite mit realen Beispielen (Terminal-Output, Chat-Export, Markdown) für die Kernaktionen anlegen.
