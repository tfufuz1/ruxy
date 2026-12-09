# ClipForge: Originelle Smart-Funktionen (Ergänzung zur Gesamtspezifikation)

**Stand:** 09.12.2026
**Bezug:** Ergänzt `clipforge-gesamtspezifikation.md` (neues Kapitel 6.12 "Smart-Funktionen") und `clipboard-manager-feature-katalog.md`
**ID-Schema:** `FR-SMT-<Nr>` (Funktion), Phase **1-4** wie in der Gesamtspezifikation
**Hinweis:** Die Ideen sind eigene Konzepte. Ob einzelne davon anderswo schon existieren, habe ich nicht recherchiert. Der Anspruch ist Nutzen im Alltag mit LLMs, nicht Neuheit um jeden Preis.

---

## 1. Leitidee: Das Chip-Prinzip

> **Die Software liest den Inhalt und bietet die wahrscheinlichsten Parameter einer Aktion als Ein-Klick-Chips an, statt sie tippen zu lassen.**

Dein Beispiel (Ersetzen zeigt die häufigsten Wörter als Chips) ist der Spezialfall eines allgemeinen Bausteins. Fast jede Aktion hat Parameter, die sich aus dem Inhalt ableiten lassen. Ein **Chip-System** liefert sie lokal, deterministisch und ohne LLM.

### 1.1 Grundregeln für alle Chips
| ID | Regel | Ph |
|---|---|---|
| FR-SMT-001 | Jeder Aktionsparameter KANN einen **Chip-Anbieter** deklarieren (`suggest(input, param) → Vec<Chip>`) | 1 |
| FR-SMT-002 | Chips werden **im Daemon** berechnet (Methode `chips.suggest`), gecacht je Version, bei Änderung inkrementell aktualisiert | 1 |
| FR-SMT-003 | Ein Chip zeigt: **Text**, **Anzahl** (Badge), optional **Zusatzinfo** (z. B. "-120 Tokens") | 1 |
| FR-SMT-004 | **Klick** setzt den Parameter. **Strg+Klick** fügt zu einer Mehrfachliste hinzu. **Alt+Klick** schließt aus. **Rechtsklick** öffnet Optionen des Chips | 1 |
| FR-SMT-005 | **Hover** hebt alle Fundstellen in der Vorschau hervor und zeigt die ersten 3 Kontextschnipsel | 1 |
| FR-SMT-006 | **Tastatur:** jedes sichtbare Chip trägt einen Buchstaben-Hinweis (wie Vimium). Taste wählt den Chip, `Umschalt+Taste` = Mehrfachauswahl | 2 |
| FR-SMT-007 | Chips sind sortiert nach Relevanz-Score (je Chip-Typ definiert), maximal 24 sichtbar, "mehr…" klappt auf | 1 |
| FR-SMT-008 | Chip-Berechnung für 1 MiB Text MUSS ≤ 30 ms dauern (Median), für Vorschau-Aktualisierung während des Tippens ≤ 16 ms (aus Cache) | 1 |
| FR-SMT-009 | Chips DÜRFEN keine Inhalte außerhalb des Daemons senden (rein lokal) | 1 |
| FR-SMT-010 | Chips sind **konfigurierbar** (Mindestanzahl, Mindestlänge, Stoppwortlisten, Chip-Typen ein/aus) | 2 |

### 1.2 Chip-Typen (Katalog)
| Typ | Quelle | Beispiel |
|---|---|---|
| `word` | häufigste Wörter | `Kunde 14` |
| `identifier` | Bezeichner (camelCase, snake_case, kebab) | `userName 9` |
| `phrase` | häufige 2-3-Wort-Folgen | `der Benutzer 6` |
| `number` | häufige Zahlen/Versionen | `v1.4.2 5` |
| `path` / `url` | Pfade und URLs | `src/main.rs 4` |
| `quoted` | Text in Anführungszeichen | `"timeout" 3` |
| `entity` | erkannte Typen mit Anzahl | `URLs 23`, `E-Mails 5` |
| `delimiter` | erkannte Trennmuster | `--- 7`, `## 12`, `User: 18` |
| `lang` | Codeblock-Sprachen | `python 2`, `bash 3` |
| `tag` / `folder` | Vorschläge aus Inhalt und Historie | `#fehler`, `Prompts/` |
| `recent` | zuletzt genutzte Werte dieses Parameters | `[REDACTED]` |
| `clipboard` | aktueller Zwischenablage-Inhalt (gekürzt) | `📋 "neuer Name"` |
| `glossary` | Einträge aus dem Benutzerglossar | `Kunde → Mandant` |
| `saving` | Einsparvorschläge mit Tokenwirkung | `Leerzeilen -310 Tok` |

---

## 2. Ersetzen mit Chips (Referenzumsetzung)

### 2.1 Ablauf
1. Benutzer klickt **Ersetzen** (oder `Strg+H`).
2. Unter dem Feld **Suchen** erscheint eine Chip-Zeile mit den **häufigsten Wörtern** des Elements (Anzahl als Badge).
3. Klick auf ein Chip → Feld "Suchen" gefüllt, Fundstellen in der Vorschau hervorgehoben.
4. Unter dem Feld **Ersetzen durch** erscheint eine **zweite Chip-Zeile** mit Ersetzungsvorschlägen.
5. Klick → Vorschau zeigt Diff, `Enter` wendet an. Rückgängig per Toast.

### 2.2 Wireframe

```
┌─ Ersetzen ───────────────────────────────────────────────────────┐
│ Suchen:      [ Kunde_______________ ]   [Aa] [\b] [.*]           │
│ Häufig:  ⌈Kunde 14⌋ ⌈Auftrag 9⌋ ⌈Rechnung 7⌋ ⌈Betrag 6⌋ ⌈mehr…⌋  │
│ Modus:   (●Häufig) (○Auffällig) (○Bezeichner) (○Phrasen) (○Zahlen)│
│                                                                   │
│ Ersetzen durch: [ Mandant___________ ]                            │
│ Vorschläge: ⌈KUNDE⌋ ⌈kunde⌋ ⌈Kundin⌋ ⌈Kunde→Mandant (Glossar)⌋     │
│             ⌈📋 Zwischenablage⌋ ⌈{{kunde}}⌋ ⌈(leer)⌋ ⌈[REDACTED]⌋   │
│                                                                   │
│ Umfang: (●Alles) (○Auswahl) (○ohne Codeblöcke)    14 Treffer      │
│ [Vorschau-Diff ...............................................]   │
│                              [Abbrechen]  [Alle ersetzen ⏎]       │
└──────────────────────────────────────────────────────────────────┘
```

### 2.3 Anforderungen
| ID | Anforderung | Ph |
|---|---|---|
| FR-SMT-020 | Chip-Zeile "Häufig" zeigt die häufigsten Wörter, gruppiert **ohne Groß-/Kleinschreibung**, angezeigt in der häufigsten Schreibweise. Hover zeigt Verteilung der Schreibweisen | 1 |
| FR-SMT-021 | Stoppwörter (Sprache automatisch erkannt de/en, Listen konfigurierbar) sind standardmäßig ausgeblendet; Chip `Stoppwörter zeigen` schaltet um | 1 |
| FR-SMT-022 | Mindestlänge 3 Zeichen, Mindesthäufigkeit 2 (konfigurierbar). Zahlen und reine Satzzeichen nur im Modus "Zahlen" | 1 |
| FR-SMT-023 | **Modus-Schalter** über der Chip-Zeile: **Häufig** (reine Anzahl), **Auffällig** (TF-IDF gegen den eigenen Verlauf: Wörter, die hier häufig, sonst selten sind), **Bezeichner** (camelCase/snake_case als ganze Einheit), **Phrasen** (2-3 Wörter), **Zahlen/Versionen** | 2 |
| FR-SMT-024 | Score "Häufig" = Anzahl × log(1 + Länge). Score "Auffällig" = Anzahl × IDF (lokal berechnet, aus Verlauf, Cache) | 2 |
| FR-SMT-025 | **Ersetzungs-Chips** (zweite Zeile): Schreibvarianten (UPPER, lower, Title), Glossar-Treffer, zuletzt verwendete Ersetzungen für diesen Suchbegriff, **Zwischenablage-Inhalt**, Platzhalter `{{name}}` (aus Suchwort abgeleitet), `(leer)`, `[REDACTED]` | 1 |
| FR-SMT-026 | **Fall-Erhaltung (Smart Case):** Option "Schreibweise anpassen": ersetzt `Kunde`→`Mandant`, `kunde`→`mandant`, `KUNDE`→`MANDANT` je nach Fundstelle | 1 |
| FR-SMT-027 | **Wortgrenzen und Optionen** als Schalter (`Aa`, Ganzes Wort, Regex), Zustand wird je Chip-Klick beibehalten | 1 |
| FR-SMT-028 | **Umfang:** Alles, nur Auswahl im Vorschaufeld, ohne Codeblöcke, ohne Links/Pfade (Markdown-bewusst) | 1 |
| FR-SMT-029 | **Mehrfach-Ersetzungsliste:** Strg+Klick auf mehrere Chips erzeugt eine Tabelle (Suchen → Ersetzen je Zeile), die in **einem Durchlauf** angewendet wird (keine Kettenersetzung) | 2 |
| FR-SMT-030 | **Bezeichner-Familie umbenennen:** Beim Ersetzen eines Bezeichners (`userName`) schlägt das System **alle Schreibweisen derselben Familie** vor (`user_name`, `UserName`, `USER_NAME`, `user-name`) und ersetzt sie konsistent in der jeweiligen Stilform | 2 |
| FR-SMT-031 | **Flexionsgruppen** (optional, de/en): Option "Wortfamilie einbeziehen" (Plural/einfache Beugung) per regelbasiertem Stemmer, mit Vorschau der einbezogenen Formen | 3 |
| FR-SMT-032 | **Rezepte speichern:** ein Ersetzungssatz wird als Glossar-/Filter-Set gespeichert und später per Chip `Rezept: …` angeboten | 2 |
| FR-SMT-033 | Jede Ersetzung zeigt vor Anwendung **Trefferzahl**, **Token-Differenz** und **Diff** | 1 |
| FR-SMT-034 | Chips sind bei **Mehrfachauswahl von Elementen** über die **Gesamtmenge** berechnet (Anzahl pro Element im Tooltip) und die Ersetzung wirkt als Batch | 2 |

---

## 3. Chips in anderen Aktionen

Die gleiche Technik beschleunigt viele Aktionen:

| ID | Aktion | Chips | Wirkung | Ph |
|---|---|---|---|---|
| FR-SMT-040 | **Filtern: Zeilen ausblenden** | häufigste **Zeilenmuster** (Log-Templates: Zahlen, Zeiten, IDs durch Platzhalter ersetzt), z. B. `[INFO] request * done 412×` | Klick blendet alle Zeilen dieses Musters aus (mit Zähler "412 Zeilen") | 2 |
| FR-SMT-041 | **Filtern: Zeilen behalten** | gleiche Chips | Klick behält nur dieses Muster | 2 |
| FR-SMT-042 | **Zerlegen** | erkannte Trennmuster mit Anzahl (`## 12`, `--- 7`, `User: 18`, Datumszeilen, Leerzeilen-Blöcke) | Klick wählt Zerlegungsart, Vorschau zeigt Teilstücke | 1 |
| FR-SMT-043 | **Extrahieren** | Entitätstypen mit Anzahl (`URLs 23`, `E-Mails 5`, `Pfade 12`, `Codeblöcke 4`, `Zahlen 31`, `Datumsangaben 3`) | Klick extrahiert diesen Typ als Liste (neues Element) | 1 |
| FR-SMT-044 | **Einhüllen (XML-Tag)** | zuletzt genutzte Tag-Namen, Tag-Namen aus Vorlagen, Tag-Namen im Text | Klick wickelt Inhalt in `<name>` | 1 |
| FR-SMT-045 | **Tags vergeben** | Tags dieses Ordners, Tags ähnlicher Elemente, Wörter mit hohem Score | Klick vergibt Tag | 1 |
| FR-SMT-046 | **Ablegen in Ordner** | Ordner, in denen ähnliche Elemente liegen, zuletzt genutzte Ordner | Klick legt ab (mit Rückgängig) | 1 |
| FR-SMT-047 | **Kommentare entfernen** | erkannte Kommentarstile im Inhalt (`//`, `#`, `<!-- -->`, `/* */`) mit Anzahl | Klick wählt Stil | 2 |
| FR-SMT-048 | **Kürzen auf Ziel** | Zielgrößen-Chips (`500`, `1k`, `2k`, `4k Tokens`, `Modell-Budget 80 %`) | Klick setzt Ziel für `cmp.target` | 1 |
| FR-SMT-049 | **Sortieren** | erkannte Spalten/Schlüssel in Tabellen, Zeilenpräfixe | Klick wählt Sortierschlüssel | 2 |
| FR-SMT-050 | **Umbenennen/Titel** | Überschriften, erste Zeile, häufigstes Wort, Datum+Typ | Klick setzt Titel | 1 |
| FR-SMT-051 | **Variablen in Vorlage** | Chips für erkannte Werte (siehe Kap. 5.1 "Text zu Vorlage") | Klick macht Wert zur Variable | 2 |
| FR-SMT-052 | **Suche im Popup** | häufige Wörter/Tags der Treffer als **Facetten-Chips** (`Tag fehler 14`, `App konsole 22`, `heute 9`) | Klick verfeinert die Suche (UND) | 1 |

---

## 4. Spar-Funktionen (Kontext-Ökonomie)

Diese Funktionen nutzen **Token-Zahlen als Ranking** (Werte als Schätzung mit "≈" gekennzeichnet, siehe FR-STA-020).

| ID | Funktion | Beschreibung | Ph |
|---|---|---|---|
| FR-SMT-060 | **Spar-Chips** | Beim Öffnen der Kompaktierung zeigt eine Leiste Vorschläge **sortiert nach Einsparung**: `Leerzeilen -310 Tok`, `ANSI-Codes -85 Tok`, `Wiederholungen (23×) -640 Tok`, `Base64-Block (12 KB) -4 100 Tok`, `Kommentare -220 Tok`. Klick wendet an, Kachel verschwindet, Zähler aktualisiert | 1 |
| FR-SMT-061 | **Token-Röntgen** | Abschnittsleiste mit Token-Balken pro Überschrift/Block; Klick auf Abschnitt: [ausblenden] [kürzen] [Platzhalter] (ersetzt durch `[Abschnitt: Titel, 840 Tok ausgelassen]`) | 2 |
| FR-SMT-062 | **Kompressions-Regler** | Schieberegler (0-100 %) ordnet Maßnahmen nach Aggressivität (von verlustfrei bis kürzend); **Vorschau streicht durch**, was verschwinden würde; Tokenanzeige live. `Enter` übernimmt | 2 |
| FR-SMT-063 | **Duplikat-Radar** | Markiert Absätze, die **im selben Stapel/Paket schon vorkommen** (exakt oder ≥ 90 % ähnlich) mit Chip `Doppelt in „Notiz 3“`. Klick entfernt die Wiederholung oder ersetzt sie durch Verweis | 2 |
| FR-SMT-064 | **Kontext-Tetris** | Gegeben Budget (z. B. 12 000 Tokens), Elemente mit Priorität (Muss/Soll/Kann) und optionaler Kürzbarkeit: Algorithmus füllt das Budget optimal (Rucksack-Heuristik): Muss zuerst, Soll nach Wert/Token, Kann zuletzt; zeigt Ergebnis mit "ausgelassen: …" | 3 |
| FR-SMT-065 | **Prioritätsmarken** | Elemente im Stapel erhalten Marke 🔴 Muss / 🟡 Soll / ⚪ Kann; bei Budgetüberschreitung kürzt `stack.compile` automatisch von unten nach oben und protokolliert jede Kürzung | 3 |
| FR-SMT-066 | **Rausch-Barometer** | Anzeige je Element: Anteil an Wiederholung, Dekor, Boilerplate, langen Zeilen; **ein Klick: "Aufräumen"** wendet die verlustfreien Maßnahmen an | 2 |
| FR-SMT-067 | **Diff-Kompaktor** | Für Dateien/Elemente mit Änderungen: nur geänderte Bereiche mit ±N Zeilen Kontext und Zeilennummern senden (statt ganzer Datei), N per Chip `±3 / ±10 / ±30` | 3 |
| FR-SMT-068 | **Budget-Ampel im Stapel** | Farbige Anzeige (grün/gelb/rot) mit Prognose "noch X Tokens für Antwort frei" | 1 |
| FR-SMT-069 | **Was-wäre-wenn-Vorschau** | Beim Hover über Spar-Chip zeigt die Vorschau Ergebnis als Ghost-Overlay, ohne zu ändern | 2 |

---

## 5. Prompt- und Vorlagen-Intelligenz

### 5.1 Text zu Vorlage ("Platzhalter-Jäger")
| ID | Anforderung | Ph |
|---|---|---|
| FR-SMT-070 | Aktion `tpl.extract_variables`: erkennt **wiederkehrende konkrete Werte** (Namen, Pfade, Versionen, Zahlen, Projektnamen, Bezeichner) und zeigt sie als Chips mit Anzahl. Klick macht den Wert zur Variablen (`{{projekt}}`), alle Vorkommen werden ersetzt, Vorlage wird gespeichert | 2 |
| FR-SMT-071 | Variablennamen werden vorgeschlagen (aus Umgebung des Werts, z. B. `Projekt:` davor), editierbar | 2 |
| FR-SMT-072 | Gegenstück `tpl.fill_from_clipboard`: Werte aus mehreren aufeinanderfolgenden Kopiervorgängen füllen Platzhalter **in Reihenfolge** (siehe 6.1 "Slot-Filler") | 2 |

### 5.2 Variantenmatrix
| ID | Anforderung | Ph |
|---|---|---|
| FR-SMT-073 | **Matrix-Generator:** Vorlage mit Variablen + Wertelisten je Variable → **Kreuzprodukt** als N Elemente (Obergrenze konfigurierbar, Warnung ab 50) mit Token-Summe und Kostenvorschau | 2 |
| FR-SMT-074 | **A/B-Paar:** zwei Prompt-Varianten markieren, später Antworten daneben legen und bewerten (👍/👎, Notiz); Bewertungen fließen in die Vorlagen-Statistik | 3 |

### 5.3 Prompt-Prüfung und -Waage
| ID | Anforderung | Ph |
|---|---|---|
| FR-SMT-075 | **Prompt-Waage:** Balken zeigt Verhältnis **Anweisung / Kontext / Beispiele / Format** (regelbasiert über XML-Tags/Überschriften erkannt), mit Hinweis bei extremen Verhältnissen | 3 |
| FR-SMT-076 | **Pre-Flight-Check** vor Paste/Senden in Chat-Fenster: Ampel für Secrets, unaufgelöste `{{…}}`, ungeschlossene Codeblöcke, Gesamtgröße vs. Budget, gemischte Sprachen, Zeilenumbruch-Risiko im Terminal | 2 |
| FR-SMT-077 | **Fence-Reparatur:** erkennt ungeschlossene oder inkonsistente Codeblöcke und bietet Reparatur-Chip an | 2 |
| FR-SMT-078 | **Terminologie-Wächter:** Glossar mit bevorzugten/verbotenen Begriffen; Verstöße als Chips (`„Kunde“ statt „Mandant“ 14×`) mit Ein-Klick-Korrektur | 3 |
| FR-SMT-079 | **Floskel-Filter für Antworten:** pflegbare Phrasenliste (z. B. Einleitungen/Abschlüsse); erkannte Phrasen als Chips mit Anzahl, Klick entfernt | 2 |

### 5.4 Antworten weiterverarbeiten
| ID | Anforderung | Ph |
|---|---|---|
| FR-SMT-080 | **Antwort-Anker:** Passagen einer LLM-Antwort im Vorschaufeld markieren; Chip `Als Bezug in Folge-Prompt` erzeugt Block `<quote source="…">…</quote>` im Stapel | 3 |
| FR-SMT-081 | **Agenten-Bericht-Parser:** erkennt in Agentenausgaben Listen geänderter/erstellter Dateien, Befehle, Entscheidungen, offene Punkte. Chips: `12 Dateien`, `3 Befehle`, `4 offene Punkte` → Klick erzeugt Checkliste, Pfadliste oder Handoff-Notiz | 3 |
| FR-SMT-082 | **Entscheidungs-Log:** erkannte Entscheidungen ("wir verwenden X weil Y") werden als Memory-Elemente mit Datum abgelegt (nach Bestätigung) | 3 |
| FR-SMT-083 | **Rückfrage-Bausteine:** regelbasierte Vorlagen-Chips je Antworttyp (`Nur Code`, `Kürzer`, `Mit Quellen`, `Schritt für Schritt`, `Was habe ich übersehen?`) fügen Folgesatz an den Stapel an | 2 |
| FR-SMT-084 | **Zitat-Anker in Bundles:** jedes Teilstück erhält Quellmarke `[n]` mit Herkunft (Element, Datei, Zeilen), damit Aussagen später auf die Quelle rückführbar sind | 3 |

---

## 6. Workflow-Ideen rund ums Kopieren

| ID | Funktion | Beschreibung | Ph |
|---|---|---|---|
| FR-SMT-090 | **Slot-Filler** | Vorlage mit mehreren Platzhaltern wird "scharf geschaltet"; die nächsten N Kopiervorgänge füllen die Platzhalter der Reihe nach, danach fertiger Text in der Zwischenablage (Toast zeigt Fortschritt `2/3`) | 2 |
| FR-SMT-091 | **Variante erkennen:** Wird etwas kopiert, das einem vorhandenen Element zu ≥ 85 % ähnelt, erscheint ein Toast-Chip `Als Version von „…“ speichern` statt neues Element | 2 |
| FR-SMT-092 | **Diff-Chip nach Kopieren:** zeigt `+12 / -5 Zeilen gegenüber Vorversion`, Klick öffnet Diff | 2 |
| FR-SMT-093 | **Intent-Chips nach dem Kopieren:** kleine Benachrichtigung mit **Aktionsknöpfen** je Inhaltstyp (`An Stapel`, `Pin`, `In Vorlage`, `Als Fehler taggen`), ohne Fokusdiebstahl (Notification-Actions). Per App/Typ konfigurierbar, standardmäßig **aus** | 2 |
| FR-SMT-094 | **Zeitreise:** Popup-Ansicht "Zwischenablage am Dienstag 14:30" (Zeitregler) mit Wiederherstellung | 3 |
| FR-SMT-095 | **Projektgedächtnis:** aktives Projekt filtert Popup und vergibt Tags/Ordner automatisch; Wechsel per Chip in der Kopfzeile | 3 |
| FR-SMT-096 | **Fan-out-Paste:** ein Element nacheinander mit festem Trenner/Zielprofil in mehrere Ziele (z. B. 3 Chat-Fenster) über Sequenz-Shortcut | 3 |
| FR-SMT-097 | **Auswahl-Lasso:** Text im Vorschaufeld markieren → schwebende Chip-Leiste mit Aktionen **für die Auswahl** (`Als Element`, `Ersetzen…`, `Als Variable`, `Als Tag`, `Zitat`, `Anker`) | 2 |
| FR-SMT-098 | **Aufzeichnen zu Pipeline:** Eine Folge von Chip-Klicks/Aktionen kann aufgezeichnet und als Pipeline (YAML) gespeichert werden (`Aufnahme starten/beenden`) | 3 |
| FR-SMT-099 | **Adaptive Aktionsleiste:** Reihenfolge der Aktionen ergibt sich aus Inhaltstyp und lokaler Nutzungshäufigkeit (kein Netz, kein Training außer lokale Zähler) | 3 |

---

## 7. Sicherheits-Chips

| ID | Funktion | Beschreibung | Ph |
|---|---|---|---|
| FR-SMT-100 | **Geheimnis-Chips** | erkannte Secrets nach Typ mit Anzahl (`API-Schlüssel 2`, `E-Mail 5`, `IBAN 1`); Klick maskiert Typ, Hover markiert Fundstellen | 1 |
| FR-SMT-101 | **Pseudonym-Chips** | erkannte Namen/Hosts/Pfade mit Anzahl; Klick vergibt Platzhalter für die Sitzung (Rückübersetzung möglich, FR-SEC-004) | 3 |
| FR-SMT-102 | **Herkunfts-Chip** | zeigt Quelle (App, Zeit, Ordner) und Hinweis "fremde Quelle" für Web/Mail-Inhalte beim Zusammenstellen von Agentenkontext | 3 |

---

## 8. Technische Spezifikation des Chip-Systems

### 8.1 Schnittstelle (Erweiterung von Kap. 7 der Gesamtspezifikation)

```rust
pub struct Chip {
    pub kind: ChipKind,          // Word, Identifier, Phrase, Number, Entity, Delimiter, Recent, Clipboard, Glossary, Saving, ...
    pub label: String,           // Anzeigetext (gekürzt, ggf. maskiert bei sensiblen Daten)
    pub value: ParamValue,       // Wert, der beim Klick gesetzt wird
    pub count: Option<u32>,      // Badge
    pub score: f32,              // Sortierung
    pub info: Option<String>,    // z. B. "-120 Tok"
    pub spans: Option<Vec<Range<usize>>>, // Fundstellen (für Hover), begrenzt
}

pub trait ChipProvider: Send + Sync {
    fn kinds(&self) -> &[ChipKind];
    fn suggest(&self, doc: &Doc, param: &ParamSpec, cx: &ChipCtx) -> Vec<Chip>;
}
```

`ParamSpec` erhält ein Feld `chips: Vec<ChipKind>` (welche Anbieter für diesen Parameter gelten). IPC: `chips.suggest { item_id|text, action_id, param, mode, limit }`.

### 8.2 Wortzählung (Algorithmus für `word`/`identifier`/`phrase`)
1. **Tokenisierung** (Unicode, `\p{L}\p{N}`, Bindestriche/Apostrophe innerhalb von Wörtern erhalten). Modus `identifier`: zusätzlich ganze Bezeichner (`[A-Za-z_][A-Za-z0-9_]*`) und Teilwörter (camelCase/snake_case zerlegt) getrennt zählbar.
2. **Normalisierung:** Unicode NFC, Case-Folding für die Gruppierung. Anzeige in häufigster Schreibweise.
3. **Ausschluss:** Stoppwörter (Sprachprofil), Länge < Minimum, rein numerisch (außer Modus Zahlen), **Inhalt von Codeblöcken optional** (Chip-Schalter `Code zählen`).
4. **Zählung** über Hash-Map in einem Durchlauf; Speicherobergrenze (z. B. 200 000 verschiedene Tokens, danach Zählung nur für bereits bekannte Schlüssel).
5. **Score** je Modus (FR-SMT-024); Top-K per Heap.
6. **Phrasen:** n-Gramme (n=2,3) über bereits gefilterte Token, Mindesthäufigkeit 2, Unterphrasen mit gleicher Anzahl wie Oberphrase werden unterdrückt.
7. **Cache:** je `version_id` und Modus; Invalidierung bei neuer Version. Inkrementell beim Editieren nur für sichtbare Chips neu bewerten.
8. **Datenschutz:** Chips aus als `sensitive` markierten Elementen zeigen nur Häufigkeit und maskierten Text, außer der Benutzer hebt die Maskierung auf.

### 8.3 Zeilenmuster (Log-Templates, FR-SMT-040)
- Zeilen werden **normalisiert**: Zahlen → `<n>`, Hex/UUID → `<id>`, Zeitstempel → `<ts>`, Pfade → `<path>`, quotierte Strings → `<s>`.
- Gleiche Normalform = gleiches Muster. Anzeige mit **Beispielzeile** und Anzahl.
- Muster werden nach Anzahl × Zeilenlänge (Einsparpotenzial) sortiert.

### 8.4 Spar-Chips (FR-SMT-060)
Jede Maßnahme implementiert `estimate_saving(doc) → SavingEstimate { tokens_before, tokens_after, lossy }` ohne vollständige Anwendung (Schätzung per Zählung der betroffenen Bereiche). Anzeige sortiert nach Einsparung, verlustbehaftete Maßnahmen sind markiert.

### 8.5 Kennzahlen und Tests
| ID | Anforderung |
|---|---|
| FR-SMT-110 | Golden-File-Tests für Chip-Ausgaben (Text, Markdown, Log, Code, mehrsprachig de/en) |
| FR-SMT-111 | Property-Tests: Chip-Summen stimmen mit tatsächlicher Trefferzahl der Ersetzung überein (Anzahl im Badge = Ersetzungen) |
| FR-SMT-112 | Performance-Benchmarks für 100 KiB, 1 MiB, 5 MiB (NFR-PERF-konform) |
| FR-SMT-113 | Test: Ersetzen über Chips erzeugt dasselbe Ergebnis wie manuell eingegebene Parameter |
| FR-SMT-114 | Test: Sensible Elemente zeigen keine Klartext-Chips ohne Freigabe |

---

## 9. Bewertung und Priorisierung (Nutzen/Aufwand)

Skala: Nutzen 1-5 (für deinen Alltag mit LLM/Agenten, **Schätzung**), Aufwand S/M/L.

| Funktion | Nutzen | Aufwand | Empfehlung |
|---|---|---|---|
| Ersetzen mit Wort-Chips (FR-SMT-020..028) | 5 | S-M | **Phase 1** |
| Spar-Chips (060) | 5 | M | **Phase 1** |
| Extrahieren-/Zerlegen-Chips (042, 043) | 4 | S | **Phase 1** |
| Geheimnis-Chips (100) | 5 | S | **Phase 1** |
| Facetten-Chips in der Suche (052) | 4 | S | **Phase 1** |
| Budget-Ampel im Stapel (068) | 4 | S | **Phase 1** |
| Platzhalter-Jäger (070) | 5 | M | Phase 2 |
| Pre-Flight-Check (076) | 5 | M | Phase 2 |
| Slot-Filler (090) | 4 | M | Phase 2 |
| Log-Muster-Chips (040/041) | 5 | M | Phase 2 |
| Token-Röntgen (061) | 4 | M | Phase 2 |
| Kompressions-Regler (062) | 4 | M | Phase 2 |
| Duplikat-Radar (063) | 4 | M | Phase 2 |
| Auswahl-Lasso (097) | 4 | M | Phase 2 |
| Bezeichner-Familie umbenennen (030) | 4 | M | Phase 2 |
| Variantenmatrix (073) | 4 | M | Phase 2 |
| Aufzeichnen zu Pipeline (098) | 5 | L | Phase 3 |
| Kontext-Tetris + Prioritätsmarken (064/065) | 4 | M-L | Phase 3 |
| Agenten-Bericht-Parser (081) | 4 | M | Phase 3 |
| Antwort-Anker, Zitat-Anker (080/084) | 3 | M | Phase 3 |
| Zeitreise (094) | 3 | M | Phase 3 |
| Flexionsgruppen (031) | 2 | M | Phase 3 (nur wenn nötig) |
| Fan-out-Paste (096) | 2 | M | Phase 4 (Paste-Stufe 1 vorausgesetzt) |

**Faustregel:** Das Chip-System selbst (FR-SMT-001..010) gehört in den **MVP-Kern**, weil jede spätere Aktion davon profitiert. Es kostet wenig, wenn es von Anfang an in `ParamSpec` vorgesehen ist, aber viel, wenn es nachträglich eingebaut wird.

---

## 10. Integration in die Gesamtspezifikation

| Änderung | Wo |
|---|---|
| Neues **Kapitel 6.12 "Smart-Funktionen"** mit den Anforderungen FR-SMT-* | Kap. 6 |
| `ParamSpec` um `chips` erweitern, Trait `ChipProvider` ergänzen | Kap. 7.1 |
| IPC-Methode `chips.suggest` aufnehmen | Kap. 11.2 |
| UI-Bereiche: Chip-Zeile, Spar-Leiste, Token-Röntgen, Lasso-Leiste | Kap. 12 |
| Konfiguration `[chips]` (Mindestlänge, Mindesthäufigkeit, Stoppwortlisten, Typen ein/aus, `max_visible`) | Kap. 16 |
| Phase-1-Abnahme erweitern: Ersetzen-Dialog zeigt Chips in ≤ 30 ms, Badge-Zahl = Ersetzungszahl | Kap. 19 |
| Benchmarks `chips_1mib`, `lines_templates_1mib` | Kap. 17 |

Beispiel Konfiguration:
```toml
[chips]
enabled = true
max_visible = 24
min_len = 3
min_count = 2
stopwords = { de = "builtin", en = "builtin", extra = [] }
count_code = false
modes = ["frequent", "distinctive", "identifier", "phrases", "numbers"]
keyboard_hints = true
```

---

## 11. Weitere Ideen im Backlog (noch nicht ausgearbeitet)

- **Chip-Memory:** Das System merkt sich, welche Chips du bei welchem Inhaltstyp klickst, und sortiert sie danach (lokal).
- **Globaler Chip-Suchmodus:** in der Befehlspalette Chips aus *allen* Elementen eines Ordners (häufigste Begriffe im Projekt).
- **Konsistenz-Wächter:** erkennt im Bundle widersprüchliche Schreibweisen desselben Begriffs (`Login`/`Log-in`/`Anmeldung`) und bietet Vereinheitlichung als Chip.
- **Satzlängen-Chips:** zeigt überlange Sätze/Absätze, Klick kürzt/teilt.
- **Beispiel-Auswahl für Few-Shot:** wählt aus der Beispiel-Bank automatisch die zum Inhalt ähnlichsten Einträge (lexikalisch) als Chips.
- **Pfad-Verkürzer:** erkennt gemeinsame Pfadpräfixe in einem Log und bietet `$ROOT`-Ersetzung als Chip an (Einsparung angezeigt).
- **Chip-Export:** Die Chip-Liste (Wortliste mit Zahlen) als Element speichern, z. B. als Schlagwortverzeichnis für Dokumentation.
- **Gegenprobe-Modus:** nach Ersetzung zeigt ein Chip `Noch 3 Vorkommen in anderen Elementen`, Klick wendet die Ersetzung dort ebenfalls an (Batch mit Vorschau).

---

## 12. Offene Fragen zur Produktentscheidung

1. Sollen Chips standardmäßig **unter jedem Parameterfeld** erscheinen oder nur nach Klick auf ein Feld (ruhigere Oberfläche)? Empfehlung: standardmäßig sichtbar bei Ersetzen/Filtern/Zerlegen, bei anderen nach Fokus.
2. Soll "Auffällig" (TF-IDF) auf den **gesamten Verlauf** oder nur auf den **aktuellen Ordner** vergleichen? Empfehlung: Ordner, falls vorhanden, sonst Verlauf.
3. Sollen Intent-Chips nach dem Kopieren (FR-SMT-093) überhaupt eingebaut werden? Sie können stören; Empfehlung: Standard aus.
4. Welche Stoppwortlisten (de/en) sollen mitgeliefert werden, und willst du eine **eigene Wortliste** pflegen (z. B. Projektbegriffe, die nie als Chip erscheinen sollen)?
