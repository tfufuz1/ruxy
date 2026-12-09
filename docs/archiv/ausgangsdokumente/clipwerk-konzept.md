# ClipWerk – Konzept für einen Zwischenablage-Manager für das KI-Zeitalter

**Arbeitstitel:** ClipWerk
**Technologie:** Rust, egui/eframe
**Zielplattform:** MX Linux, KDE Plasma 6, Wayland
**Status:** Konzeptphase, Version 0.1

---

## 1. Vision

Die Zwischenablage ist seit Jahrzehnten ein passiver Puffer. Man kopiert, man fügt ein, und der Inhalt verschwindet beim nächsten Kopiervorgang. Im Alltag mit Sprachmodellen, Coding-Agenten und Chatbots ist sie jedoch ein zentrales Werkzeug: Prompts entstehen aus Fragmenten, Kontext wird aus Dateien, Webseiten und Terminal-Ausgaben zusammengesetzt, Antworten werden zurück in Dokumente und Code übernommen.

ClipWerk macht die Zwischenablage zu einer aktiven Werkbank. Inhalte lassen sich vor dem Einfügen zerlegen, bereinigen, transformieren, anonymisieren, kombinieren und zu Kontextpaketen für LLMs und Agenten zusammenstellen. Das Ziel ist, den Weg vom Gedanken über den Prompt bis zur Antwort kürzer, kontextschonender und fehlerärmer zu machen.

Die Software ist zunächst für den eigenen produktiven Einsatz gedacht. Sie soll Klipper als Standard-Zwischenablagemanager von KDE ersetzen, schnell starten, wenig Speicher benötigen und ohne Cloud auskommen.

## 2. Zielgruppe und Nutzungsszenarien

Die primäre Zielgruppe sind Menschen, die täglich mit LLMs, Agenten und Dokumentation arbeiten: Entwickler mit Claude Code oder Gemini Antigravity, Wissensarbeiter mit Claude oder ChatGPT im Browser, und Autoren von Prompts, Systemanweisungen und technischen Dokumenten. Die Hauptformate sind Markdown und Plain Text, ergänzt um YAML, TOML und XML.

Typische Szenarien sind die folgenden. Ein Entwickler kopiert mehrere Dateien und Fehlermeldungen, bündelt sie in ein Kontextpaket mit Token-Budget und fügt es in Claude Code ein. Ein Autor zerlegt eine lange Meeting-Notiz in Einzelaussagen, ordnet sie in Ordner und verdichtet sie zu einem Prompt. Ein Anwender kopiert eine Kundenmail mit personenbezogenen Daten, anonymisiert sie mit konsistenten Platzhaltern und übergibt sie an ein externes Modell. Eine Antwort des Modells wird anschließend mit einem Klick zurückübersetzt.

## 3. Leitprinzipien

Das Werkzeug folgt fünf Grundsätzen. Erstens arbeitet es lokal und offline, Cloud-Anbindungen sind optional und explizit aktiviert. Zweitens ist jede Transformation verlustfrei, da das Original immer erhalten bleibt. Drittens stehen Tastatur und Geschwindigkeit vor Mausbedienung, jede häufige Aktion braucht maximal drei Tastendrücke. Viertens werden Ergebnisse vor dem Einfügen in der Vorschau gezeigt. Fünftens ist die Software ressourcenschonend und bleibt im Hintergrund nahezu unsichtbar.

## 4. Begriffe und Datenmodell auf der Oberfläche

**Element** ist ein kopierter Inhalt, also Text, Bild, Dateiliste oder strukturierte Daten. Jedes Element besitzt Metadaten: Titel, Notiz, Tooltip, Tags, Farbe, Kategorie, Typ, Erstellungs- und Verwendungszeitpunkt sowie eine Mikro-Historie.

**Ordner** ist eine Struktur mit Elementen und Unterordnern. Der Standardordner heißt „Eingang“. Dort landet jeder neue Kopiervorgang, sofern keine Regel greift.

**Sammlung** ist eine Gruppe von Elementen über Ordnergrenzen hinweg, die manuell oder über Regeln gefüllt wird. Sammlungen eignen sich für Projekte, Kunden oder Prompt-Bibliotheken.

**Vorlage** ist ein Element mit benannten Platzhaltern, die beim Einfügen über ein kleines Eingabefenster ausgefüllt werden.

**Aktion** ist eine einzelne Transformation, zum Beispiel „Zerlegen nach Absätzen“.

**Pipeline** ist eine Kette von Aktionen, die vom Aktions-Rekorder aufgezeichnet und als eigener Befehl gespeichert wird.

## 5. Funktionsumfang

### 5.1 Erfassung und Verwaltung

ClipWerk überwacht die Zwischenablage für Text, Bilder und Dateilisten. Doppelte Einträge werden erkannt und nicht erneut angelegt, sondern als Verwendung gezählt. Passwortmanager-Einträge werden über die von KDE und Wayland bereitgestellten Hinweise erkannt und standardmäßig nicht gespeichert.

Die Liste lässt sich nach Erstellungsdatum, Name, Verwendungsdatum, Zeichenanzahl, Stichwort, Farbe, Kategorie und Typ sortieren. Elemente können über Tastatur oder Ziehen in Ordner und Sammlungen verschoben, gepinnt oder mehrfach getaggt werden. Mehrere Elemente lassen sich auswählen und als gemeinsamer Inhalt zusammenkopieren oder in neuer Reihenfolge anordnen.

Pinnen gibt es in drei Varianten: dauerhaft, zeitgesteuert mit automatischem Lösen nach einer Stunde oder zum Feierabend, und anwendungsbezogen. Letzteres zeigt Bausteine nur dann ganz oben an, wenn das passende Programm im Vordergrund liegt, etwa ein E-Mail-Client oder der Browser.

Regelbasierte Ordner sortieren neue Einträge automatisch nach Quell-App, Webseite, Schlüsselwörtern oder Dateityp. Beim Ablegen generiert ClipWerk sprechende Kurztitel aus Überschriften, Funktionsnamen oder der ersten Kernaussage. Bei ähnlich benannten Einträgen hängt es automatisch Unterscheidungsmerkmale wie Uhrzeit, Quelle oder Wortanzahl an.

### 5.2 Editor mit Markdown-Unterstützung

Der integrierte Editor bietet Live-Vorschau für Markdown, Syntax-Hervorhebung für Plain Text, YAML, TOML und XML sowie Zeilennummern, Einzug-Steuerung und Suchen im Element. Eine Editor-Leiste mit aktivierbaren Schnellfunktionen stellt Überschriften, Fett, Kursiv, Code, Listen, Tabellen, Links und Checklisten bereit. Welche Schaltflächen sichtbar sind, konfiguriert der Nutzer selbst.

Die Vorschau nutzt ein Markdown-Rendering mit Tabellen, Code-Blöcken und Aufgabenlisten, etwa über das Crate egui_commonmark. Die Vorschau wird nur neu berechnet, wenn sich der Text tatsächlich ändert, um die Last gering zu halten.

### 5.3 Suchen und Ersetzen mit Chips

Diese Funktion ist das Herzstück der Textbearbeitung. Beim Öffnen der Ersetzungsfunktion analysiert ClipWerk den Inhalt in Echtzeit und zeigt anklickbare Chips an, sortiert nach Häufigkeit. Angeboten werden einzelne Wörter, wiederkehrende Wortgruppen, Trennzeichen, Zahlen und Großbuchstaben-Wörter.

Ein Klick auf einen Chip hebt alle Treffer im Text hervor und erlaubt das sofortige Überschreiben. Zieht man einen Chip auf einen anderen, entsteht ein Kreuztausch: Beide Begriffe wechseln gleichzeitig ihre Plätze, ohne dass ein temporärer Platzhalter nötig ist. Dies lässt sich intern als Ersetzung über eine einzige Durchlaufiteration mit einer Zuordnungstabelle umsetzen.

Kleine Filter neben den Chips zeigen gezielt Eigennamen, Verben, Zahlenwerte, Füllwörter oder Großbuchstaben-Wörter. Die Wortarterkennung erfolgt regelbasiert mit Wortlisten für Füllwörter und Stoppwörter, für Eigennamen über Großschreibung im Satzinneren, und optional über ein kleines lokales Modell. Ein Häufigkeitsregler markiert zu oft wiederholte Begriffe farblich, sodass sich Wortwiederholungen gezielt ausmerzen lassen.

### 5.4 Zerlegen

Das Zerlegen versteht die innere Struktur eines Inhalts. Eine Tabelle, erkannt an Markdown-Pipes, Tabulatoren oder CSV-Mustern, lässt sich in einzelne Zeilen- oder Spalten-Elemente aufsplitten. Fließtext zerfällt in Sätze, Absätze oder Zitate. Code wird nach Funktions- oder Klassenblöcken getrennt, Logs nach Zeitstempeln, Dokumente nach Kapitelnummern.

Gemischte Inhalte lassen sich in Ströme trennen. Alle URLs wandern in ein neues Element, alle E-Mail-Adressen in ein weiteres, und der bereinigte Rest bleibt im Original. Der visuelle Schnittmodus erlaubt es, im Vorschaufenster direkt zwischen Wörter oder Zeichen zu klicken und Schnittmarken zu setzen. Die Schnittmarken werden als Position im Text gespeichert und bleiben bei späteren Änderungen bis zur Bestätigung sichtbar.

### 5.5 Kombinieren

Neben dem klassischen Zusammenfügen mit frei wählbarem Trennzeichen bietet ClipWerk folgende Modi:

| Modus | Beschreibung | Beispielhafter Anwendungsfall |
|---|---|---|
| Verketten | Elemente mit Trennzeichen oder Nummerierung hintereinanderhängen | Mehrere Dateien als Kontext bündeln |
| Reißverschluss | Zwei Elemente zeilenweise abwechselnd verweben | Schlüssel und Werte, Fragen und Antworten, Übersetzungen paarweise |
| Verschmelzen | Ähnliche Entwürfe zusammenführen, identische Abschnitte nur einmal übernehmen | Zwei Versionen eines Prompts vereinen |
| Kontextpaket | Mehrere Elemente mit Überschriften, Quellangaben und Token-Budget kombinieren | Gesamtkontext für einen Agenten erstellen |

Die Einfüge-Warteschlange lädt mehrere ausgewählte Elemente wie ein Magazin. Jeder Druck auf die Einfügen-Tastenkombination übergibt das nächste Element, bis die Reihe leer ist. Eine Anzeige im Systray zeigt den Fortschritt.

### 5.6 Transformieren

Transformationen laufen mit Live-Vorschau und sind verlustfrei rückgängig zu machen. Dazu gehören:

Die Bereinigung von PDF-Kopien, bei der falsche Zeilenumbrüche und zerrissene Silbentrennungen entfernt werden, echte Absätze jedoch erhalten bleiben. Dies arbeitet über eine Heuristik: Eine Zeile ohne Satzzeichen am Ende, gefolgt von einer kleingeschriebenen Zeile, wird zusammengeführt, eine Leerzeile bleibt als Absatzgrenze stehen.

Schreibweisen wie Groß- und Kleinschreibung, Titel-Schreibweise, Snake_Case, kebab-case, camelCase und PascalCase lassen sich ineinander umwandeln. Weitere Operationen sind Zeilen umkehren, Zeilen zufällig mischen, Zeilen sortieren, Tabellen kippen (Zeilen zu Spalten), Duplikate entfernen sowie Einrückung und Leerzeichen normalisieren.

Kontextbewusste Anpassung beim Einfügen erkennt das Zielprogramm und passt den Inhalt an. Die Zielerkennung erfolgt über den aktiven Fenstertitel und die Anwendungskennung. In einer Tabellenkalkulation werden Zahlenformate korrigiert, in einer Notiz-App werden Links in saubere Verknüpfungen umgewandelt, in einem Terminal oder Code-Editor werden unsichtbare Steuerzeichen entfernt. Die Regeln sind erweiterbar und pro Programm konfigurierbar.

Für wiederkehrende Umformungen gibt es einen visuellen Regex-Baukasten. Muster werden aus Bausteinen wie Ziffernfolge, Wort, Zeilenanfang, Gruppe oder Alternative zusammengesetzt. Eine Live-Vorschau zeigt, welche Teile getroffen werden, und die Ersetzung wird als Regel gespeichert.

### 5.7 Extrahieren und Filtern

Sobald ein Element markiert wird, zeigt eine dezente Leiste Zähler-Abzeichen für gefundene Informationen an: E-Mail-Adressen, Telefonnummern, IBAN, Datumsangaben, Geldbeträge, Farbcodes, URLs, Dateipfade, IP-Adressen und Versionsnummern. Ein Klick auf ein Abzeichen zieht die Treffer dedupliziert als neues Element heraus.

Der Zeilenfilter behält oder verwirft Zeilen nach Mindestlänge, enthaltenen Zahlen, Duplikaten, Regex oder Ausschlusswörtern. Die Filter lassen sich kombinieren und zeigen live an, wie viele Zeilen übrig bleiben.

### 5.8 Anonymisierung und Rückübersetzung

Diese Funktion ist der Datenschutzfilter für die Zusammenarbeit mit externen Modellen. Sensible Daten wie Namen, Kontonummern, IP-Adressen, API-Schlüssel, Anschriften und Telefonnummern werden per Klick durch konsistente Platzhalter ersetzt, etwa Person A, Person B, Konto 1 oder IP 1. Gleiche Begriffe bekommen immer denselben Platzhalter.

Die Zuordnung wird in einer lokalen, verschlüsselten Tabelle pro Sitzung gespeichert. Fügt man die Antwort eines Modells ein, lassen sich die Platzhalter mit einem Klick zurückübersetzen. Die Erkennung kombiniert Muster für strukturierte Daten mit einer Liste bekannter Namen aus dem Nutzerwörterbuch. Eine Vorschau zeigt jede Ersetzung vor der Anwendung. Ergänzend warnt ClipWerk, wenn in einem Element noch Schlüssel-Muster wie Präfixe typischer API-Tokens vorkommen.

### 5.9 Statistiken

Die Statistik zeigt Wörter, Zeichen, Lesezeit, Sprechzeit, Sätze, die durchschnittliche Satzlänge und einen Lesbarkeitsindex. Die Spracherkennung erfolgt über eine leichtgewichtige Heuristik, etwa mit dem Crate whatlang.

Die geschätzte Token-Anzahl ist für KI-Werkzeuge besonders wichtig. Da sich Tokenizer je Modellfamilie unterscheiden, arbeitet ClipWerk standardmäßig mit einer Schätzung auf Basis der Zeichen- und Wortzahl, kalibriert für Deutsch, Englisch und Code. Optional lässt sich ein exakter Tokenizer für bestimmte Modelle hinterlegen. Die Ausgabe nennt immer, ob es sich um eine Schätzung handelt.

Warnungen erscheinen bei unsichtbaren Sonderzeichen wie Zero-Width-Spaces, bei fehlerhafter Kodierung, bei Mischung von Zeilenenden und bei überflüssigen Leerzeichen. Eine Balkenleiste oder Wortwolke zeigt die dominanten Begriffe.

### 5.10 Komprimieren

Die Komprimierung arbeitet über einen stufenlosen Regler. Auf niedriger Stufe werden Füllwörter und Redundanzen entfernt, auf mittlerer Stufe werden Sätze gekürzt und Wiederholungen zusammengefasst, auf hoher Stufe entsteht eine dichte Kernaussage. Weitere Modi sind das Trimmen auf ein exaktes Zeichen- oder Tokenlimit, das Entfernen von Kommentaren und Einrückungen aus Code sowie das Entfernen von Leerzeilen in Konfigurationsdateien.

Die regelbasierten Stufen funktionieren ohne Modell. Eine optionale Verdichtung über ein lokales Sprachmodell wie über Ollama ist als Erweiterung vorgesehen und immer explizit auszulösen. Die Ausgabe wird mit der Originalzahl von Tokens verglichen, sodass der Spareffekt sichtbar ist.

### 5.11 Historie, Versionierung und Vergleich

Jedes Element besitzt eine Mikro-Historie. Jede Transformation, Kürzung oder Ersetzung legt einen Zwischenstand ab, ohne das Original zu überschreiben. Ein kleiner Zeitschieberegler im Element erlaubt es, jede Zwischenstufe wiederherzustellen oder als eigenständiges Element abzuzweigen. Die Historie wird komprimiert gespeichert, da Zwischenstände oft nur Differenzen sind.

Der Duplizierassistent erzeugt Kopien mit automatisch hochgezählten Nummern, Datumsangaben oder Versionsbezeichnungen. Aus einer Vorlage für Tag eins entstehen so in Sekunden Varianten für die gesamte Woche.

Beim Vergleich zweier Elemente oder zweier Versionen desselben Elements erscheinen beide nebeneinander. Ergänzungen, Streichungen und verschobene Blöcke werden farblich markiert. Verschobene Blöcke erkennt der Vergleich über ein Zeilen-Matching mit anschließender Blockzuordnung.

### 5.12 Vorlagen und Textbausteine

Vorlagen funktionieren in beide Richtungen. Der Nutzer markiert Wörter oder Zahlen in einem Text und wandelt sie mit einem Klick in benannte Variablen um. Umgekehrt lassen sich bestehende Elemente per Ziehen in eine Vorlage übernehmen, wobei intelligente Platzhalter den Inhalt nach Datentyp zuordnen. Ein kopierter Name landet in der Anrede, ein Link im Quellenfeld, ein Datum in der Kopfzeile.

Beim Einfügen einer Vorlage öffnet sich ein schlankes Formular mit Auswahlmenüs, Kalenderfeldern oder Rechenfeldern. Leere Lücken schlägt ClipWerk aus den letzten fünf Historieneinträgen vor.

Textbausteine sind als Komponenten wiederverwendbar. Eine Komponente kann in mehreren Vorlagen verwendet werden, und Änderungen an der Komponente wirken sich auf alle Vorlagen aus, sofern dies gewünscht ist. Die Syntax der Platzhalter ist bewusst einfach gehalten, etwa `{{name}}` mit optionalem Typ `{{datum:date}}`.

### 5.13 Kontext- und Prompt-Funktionen für LLMs und Agenten

Dieser Abschnitt bildet den Kern der KI-Ausrichtung. Ein Kontextpaket fasst mehrere Elemente zusammen und zeigt dabei sofort die geschätzte Tokenzahl gegen ein wählbares Budget an. Überschreitet das Paket das Budget, schlägt ClipWerk vor, die ältesten oder längsten Elemente zu komprimieren oder auszulassen.

Die Ausgabeformate sind wählbar: einfacher Markdown-Abschnitt mit Überschriften je Quelle, XML-Blöcke mit Quellattributen, YAML-Struktur oder reiner Fließtext. Für Agenten wie Claude Code lassen sich Pfade und Zeilennummern als Quellenangaben einbinden.

Prompt-Bausteine sind in einer Bibliothek organisiert: Rollenbeschreibung, Aufgabe, Kontext, Beispiele, Einschränkungen und Ausgabeformat. Diese Kategorien lassen sich als Vorlagen kombinieren. Eine Prüffunktion kontrolliert Prompts auf häufige Probleme wie widersprüchliche Anweisungen, fehlendes Ausgabeformat oder überlange Abschnitte.

Für Chatbots im Browser gibt es einen Einfüge-Modus, der Zeilenumbrüche und Formatierungen so anpasst, dass Eingabefelder sie korrekt übernehmen. Für Terminals und Agenten-Eingaben gibt es einen Modus, der Mehrzeilen-Prompts in eine saubere Eingabe überführt und Sonderzeichen maskiert.

### 5.14 Spezialfunktionen

Kopierte Bilder und Screenshots durchlaufen eine lokale Texterkennung. Dafür eignet sich das reine Rust-Projekt ocrs, alternativ Tesseract. Erkannter Text und erkannte Tabellen stehen anschließend als bearbeitbare Elemente bereit.

Der Farbinspektor liest aus einem Bild die dominanten Farben aus und stellt sie als anklickbare Chips bereit, wahlweise als HEX, RGB oder HSL.

Der Schnell-Weichzeichner macht Bereiche auf Screenshots direkt im Fenster unkenntlich. Ein Rechteck wird aufgezogen, die Auswahl wird verpixelt oder geschwärzt, und das Ergebnis lässt sich als neues Bild kopieren.

Erkennt ClipWerk im Text eine Rechenaufgabe, eine Preisliste, eine fremde Währung, Maßeinheiten oder eine fremde Zeitzone, zeigt die Vorschau das Ergebnis als kopierbaren Zusatz-Chip. Die Umrechnung für Währungen benötigt Kurse, die lokal gecacht und manuell aktualisiert werden, damit kein stiller Netzwerkzugriff entsteht.

Der Aktions-Rekorder zeichnet beliebige Ketten aus Zerlegen, Bereinigen, Anonymisieren, Sortieren und Einsetzen auf. Die Pipeline wird als TOML-Datei gespeichert und lässt sich über einen eigenen Knopf, eine globale Tastenkombination oder einen Eintrag im Kontextmenü starten. Pipelines sind teilbar, weil sie einfache Textdateien sind.

## 6. Benutzeroberfläche

Die Oberfläche besteht aus einem schmalen Hauptfenster mit Verlauf und einem Arbeitsbereich. Der Verlauf zeigt Elemente als Karten mit Titel, Vorschau, Typ-Symbol, Farbmarkierung und Tokenzahl. Der Arbeitsbereich zeigt den Editor oder die aktive Funktion. Ein Befehlsfeld, erreichbar per Tastenkombination, führt alle Aktionen aus, ähnlich wie die Befehlspalette in VS Code.

Das Layout ist konfigurierbar: Die Seitenleiste kann eingeklappt werden, der Arbeitsbereich lässt sich geteilt darstellen, und jede Funktion kann als eigenes, abdockbares Fenster geöffnet werden. Das Design folgt dem KDE-Farbschema, Hell- und Dunkelmodus werden automatisch übernommen. Die Schriftgröße ist unabhängig von der Systemschrift einstellbar, und für Monospace-Schriften gibt es eine eigene Auswahl.

Die Bedienung ist vollständig über Tastatur möglich. Standard-Kürzel werden an KDE-Konventionen angelehnt, Eigene lassen sich frei belegen. Im Tray-Icon sind Schnellaktionen für die letzten Elemente verfügbar.

## 7. Technische Architektur

### 7.1 Schichten

Die Software gliedert sich in fünf Schichten, die über klar definierte Schnittstellen miteinander sprechen. Die Erfassungsschicht überwacht die Zwischenablage und liefert neue Ereignisse. Die Speicherschicht verwaltet Elemente, Ordner, Metadaten und Historie. Die Verarbeitungsschicht enthält alle Aktionen als reine Funktionen ohne Oberflächenabhängigkeit. Die Oberflächenschicht basiert auf egui und zeigt den Zustand an. Die Integrationsschicht kümmert sich um Tray, globale Tastenkombinationen, Zielprogramm-Erkennung und das Einfügen.

Die Verarbeitungsschicht ist bewusst von der Oberfläche getrennt. Jede Aktion ist eine Funktion mit klar definierten Ein- und Ausgaben. Dadurch lassen sich Aktionen testen, in Pipelines kombinieren und in Zukunft über eine Kommandozeile oder ein Plugin-System ansprechen.

### 7.2 Vorgeschlagene Crates

| Bereich | Crate | Begründung |
|---|---|---|
| Oberfläche | eframe, egui, egui_extras | Immediate-Mode-GUI, Tabellen und Bilder |
| Markdown-Vorschau | egui_commonmark | Rendering im Editor |
| Syntax-Hervorhebung | syntect | Breite Sprachunterstützung |
| Speicher | rusqlite mit Feature bundled und FTS5 | Volltextsuche, eine Datei, transaktional |
| Serialisierung | serde, toml, serde_yaml | Konfiguration und Pipelines |
| Wayland-Zwischenablage | wl-clipboard-rs | Lesen, Schreiben und Überwachen unter Wayland |
| Tray | ksni | StatusNotifierItem, funktioniert unter KDE |
| D-Bus | zbus | KDE-Integration, globale Kürzel |
| Textanalyse | unicode-segmentation, regex, whatlang | Wörter, Sätze, Sprache |
| Diff | similar | Vergleich und Verschmelzung |
| Bilder | image | Farbinspektor und Weichzeichner |
| OCR | ocrs | Rein in Rust, alternativ Tesseract |
| Verschlüsselung | chacha20poly1305 oder age | Anonymisierungstabellen |
| Tokenschätzung | tiktoken-rs optional | Exakte Zählung für bestimmte Modelle |

Die Auswahl ist ein Vorschlag und muss in einer frühen Prototyp-Phase auf Reife, Wartung und Lizenz geprüft werden.

### 7.3 Nebenläufigkeit

Die Oberfläche läuft im Hauptthread, da winit und egui dies verlangen. Die Zwischenablage-Überwachung, Speicherzugriffe, OCR und Analysen laufen in Hintergrund-Threads und senden Ergebnisse über Kanäle an die Oberfläche. Lange Operationen wie OCR oder Verdichtung zeigen einen Fortschrittsindikator und blockieren die Bedienung nicht. Tokio ist nicht vorgesehen, da die Last überschaubar ist und ein Thread-Modell den Speicherbedarf niedrig hält.

## 8. Datenmodell

Die Daten liegen in einer SQLite-Datenbank im Verzeichnis `~/.local/share/clipwerk/`. Die Haupttabellen sind `elements`, `folders`, `element_folder`, `tags`, `element_tags`, `history`, `templates`, `pipelines` und `settings`. Die Volltextsuche läuft über eine FTS5-Tabelle auf Titel, Notiz, Tags und Inhalt.

Große Binärdaten wie Bilder werden als Dateien im Unterverzeichnis `blobs/` abgelegt und über ihren Hash referenziert. Dadurch bleibt die Datenbank schlank und Duplikate werden automatisch zusammengeführt.

Die Historie speichert Zwischenstände als Differenzen auf Basis von `similar`. Nur der aktuelle Stand liegt vollständig vor, ältere Stände werden bei Bedarf rekonstruiert. Eine Obergrenze pro Element verhindert unbegrenztes Wachstum, die Standardgrenze liegt bei 50 Versionen.

Export und Import erfolgen über einfache Dateien. Jeder Ordner lässt sich als Verzeichnis mit Markdown-Dateien und einer YAML-Metadatei exportieren. Diese Form ist ein wichtiger Ausstiegspfad, da die Daten dann auch ohne ClipWerk lesbar bleiben.

## 9. Integration mit KDE Plasma und Wayland

### 9.1 Zwischenablage-Überwachung

Unter Wayland darf eine Anwendung die Zwischenablage nicht einfach mitlesen, wie es unter X11 möglich war. Stattdessen existieren Protokolle wie `wlr-data-control` und `ext-data-control`. Die Unterstützung durch KWin muss zu Projektbeginn gegen die aktuelle Plasma-Version geprüft werden. Falls kein Protokoll verfügbar ist, gibt es Ausweichlösungen: über die Klipper-D-Bus-Schnittstelle oder über das Portal für die Zwischenablage. Diese Frage ist die wichtigste technische Vorabprüfung des Projekts.

### 9.2 Ersetzen von Klipper

Klipper ist der Standard-Zwischenablagemanager von KDE. ClipWerk muss beim Start prüfen, ob Klipper läuft, und den Nutzer bitten, dessen Autostart zu deaktivieren. Ein paralleler Betrieb führt zu Konflikten und doppelten Einträgen. Optional kann ClipWerk die Klipper-Schnittstelle nachbilden, damit bestehende Plasma-Widgets weiter funktionieren.

### 9.3 Einfügen in Anwendungen

Das Setzen der Zwischenablage ist unter Wayland problemlos möglich. Das automatische Auslösen von Strg+V in einer fremden Anwendung ist dagegen eingeschränkt. Wege dafür sind das Portal für Fernsteuerung, das eine Nutzerbestätigung verlangt, oder ein virtuelles Eingabegerät über uinput, das Berechtigungen erfordert. Die Standardlösung ist daher: Inhalt wird in die Zwischenablage gelegt, der Nutzer fügt mit der gewohnten Taste ein. Die Warteschlange setzt bei jedem Druck das nächste Element, sodass dies dennoch schnell bleibt. Eine automatische Einfügung wird als optionale Funktion mit klarer Berechtigungsanfrage geplant.

### 9.4 Globale Tastenkombinationen

Globale Kürzel unter Wayland laufen über die Schnittstelle kglobalaccel von KDE oder über das Portal für globale Kurzbefehle. Die Registrierung erfolgt beim Start, Konflikte mit bestehenden Kürzeln werden angezeigt. Die Kürzel sind in den KDE-Systemeinstellungen einsehbar.

### 9.5 Zielprogramm-Erkennung

Die Erkennung des aktiven Fensters ist unter Wayland ebenfalls eingeschränkt. KWin stellt Informationen über eine Skript-Schnittstelle oder D-Bus bereit, die für ClipWerk genutzt werden kann. Ist keine Information verfügbar, bleibt die kontextbewusste Anpassung deaktiviert und die übrigen Funktionen arbeiten unverändert.

## 10. Performance und Ressourcen

Das Werkzeug soll im Hintergrund kaum auffallen. Als Zielwerte werden die folgenden Größen angestrebt, die in den Prototypen gemessen werden müssen:

| Kenngröße | Zielwert |
|---|---|
| Kaltstart bis zum Tray-Icon | unter 300 ms |
| Speicher im Leerlauf (nur Hintergrund) | unter 30 MB |
| Speicher mit geöffnetem Fenster | unter 120 MB |
| CPU im Leerlauf | nahezu 0 % |
| Reaktionszeit Chip-Klick bei 100 KB Text | unter 50 ms |
| Analyse neuer Text bis 1 MB | unter 200 ms im Hintergrund |
| Datenbank bei 10.000 Elementen | Suche unter 50 ms |

Der Hauptdruck entsteht durch lange Texte und Bilder. Deshalb werden Vorschauen gecacht, lange Texte nur sichtbar gerendert, Bilder als verkleinerte Miniaturen gespeichert und Analysen mit einer Verzögerung nach der letzten Eingabe angestoßen. Die Release-Konfiguration nutzt LTO und optimiert auf Größe, ohne Laufzeitkosten zu verursachen, wo sie relevant sind.

## 11. Sicherheit und Datenschutz

Die Zwischenablage enthält oft Passwörter, Tokens und Geheimnisse. ClipWerk speichert daher standardmäßig keine Inhalte, die aus Passwortmanagern stammen oder als vertraulich markiert sind. Ausschlusslisten für Anwendungen sind konfigurierbar.

Die Datenbank wird wahlweise verschlüsselt gespeichert, etwa mit SQLCipher oder einer Verschlüsselung auf Dateiebene. Der Schlüssel liegt im KDE-Wallet oder im Secret Service. Anonymisierungstabellen sind immer verschlüsselt.

Es gibt keine Telemetrie und keinen automatischen Netzwerkzugriff. Netzwerkfunktionen wie Währungskurse oder Anbindung an lokale Modelle sind einzeln aktivierbar und in den Einstellungen sichtbar. Ein Protokoll zeigt, welche Verbindungen aufgebaut wurden.

Die Speicherdauer ist konfigurierbar, etwa nach Anzahl, nach Alter oder pro Ordner. Ein Sperrmodus pausiert die Überwachung für eine bestimmte Zeit, etwa bei der Eingabe sensibler Daten.

## 12. Erweiterbarkeit

Die Verarbeitungsschicht soll sich erweitern lassen, ohne den Kern zu verändern. Zunächst sind eingebaute Aktionen vorgesehen. In einer späteren Phase können Erweiterungen als TOML-Pipelines mit Skriptaufrufen oder als WebAssembly-Module eingebunden werden. WebAssembly bietet Sicherheit durch Sandboxing, ist jedoch aufwendiger. Diese Entscheidung wird vertagt, bis die Kernfunktionen stabil sind.

Eine Kommandozeilenschnittstelle ist sinnvoll, damit Skripte und Agenten ClipWerk ansprechen können, etwa `clipwerk paste --folder projekt --format xml --budget 4000`. Dies verbindet das Werkzeug direkt mit Coding-Agenten, die über Shell-Befehle arbeiten.

## 13. Roadmap

### Phase 0: Machbarkeitsprüfung (ca. 2 Wochen)

Prüfung des Wayland-Zugriffs auf die Zwischenablage unter KWin auf MX Linux, Test des Tray-Icons mit ksni, Test globaler Kürzel über kglobalaccel, Test eines minimalen egui-Fensters mit Editor und Markdown-Vorschau. Ergebnis ist eine Entscheidung, ob die Architektur so tragfähig ist.

### Phase 1: MVP (ca. 6 bis 8 Wochen)

Überwachung für Text, Speicherung mit SQLite, Verlauf mit Suche, Ordner, Pinnen, Markdown-Editor mit Vorschau, Basistransformationen (Groß-/Kleinschreibung, Zeilen, Duplikate, Bereinigung von PDF-Umbrüchen), Chip-basiertes Ersetzen mit Häufigkeitsanzeige, Tray, globale Kürzel, Einfüge-Warteschlange, Zählstatistik mit Tokenschätzung.

### Phase 2: Werkbank (ca. 2 bis 3 Monate)

Zerlegen mit Mustern und visuellem Schnittmodus, Kombinieren in allen vier Modi, Extraktion mit Zähler-Abzeichen, Zeilenfilter, Anonymisierung mit Rückübersetzung, Mikro-Historie mit Zeitschieberegler, Vergleich, Vorlagen mit Platzhaltern, Kontextpakete mit Token-Budget.

### Phase 3: Intelligenz und Spezialfunktionen (ca. 3 bis 4 Monate)

OCR, Farbinspektor, Weichzeichner, Rechen- und Einheiten-Chips, regelbasierte Ordner, Regex-Baukasten, Aktions-Rekorder mit Pipelines, Zielprogramm-Anpassung, Kommandozeilenschnittstelle, optionale Verdichtung über ein lokales Modell.

### Phase 4: Reife (laufend)

Erweiterungssystem, Import und Export, Feinschliff der Performance, Dokumentation, Veröffentlichung als Open-Source-Projekt, falls gewünscht.

## 14. Offene Entscheidungen

Mehrere Punkte müssen vor dem Start geklärt werden. Zunächst die Frage, ob ClipWerk unter einer Open-Source-Lizenz veröffentlicht wird. Diese Entscheidung beeinflusst die Wahl der Abhängigkeiten, etwa bei OCR-Modellen und Schriften.

Weiter ist zu klären, ob die Wortarterkennung rein regelbasiert bleiben soll oder ein kleines lokales Modell erhält. Das Modell erhöht die Qualität, kostet aber Speicher und Startzeit.

Ebenso offen ist die Behandlung von Bildern in der Datenbank: Sollen sie vollständig gespeichert oder nur als Verweis mit begrenzter Aufbewahrung gehalten werden?

Schließlich muss die Frage der automatischen Einfügung entschieden werden. Sie ist komfortabel, erfordert aber erhöhte Berechtigungen. Die Standardeinstellung sollte die sichere Variante sein.

## 15. Risiken

Das größte technische Risiko ist die Wayland-Zwischenablage. Sollte KWin kein geeignetes Protokoll bereitstellen, wird die Überwachung schwieriger und die Architektur muss angepasst werden. Die Phase 0 dient genau dieser Prüfung.

Ein weiteres Risiko ist die Textbearbeitung in egui. Das eingebaute Textfeld ist für große Texte und komplexe Auswahl nur eingeschränkt geeignet. Möglicherweise muss ein eigener Editor-Widget entwickelt oder ein bestehendes Crate geprüft werden. Dies wird in Phase 0 mit einem Test für Texte ab einer Megabyte bewertet.

Der Funktionsumfang ist sehr groß. Die Gefahr liegt darin, dass das Projekt in Breite statt Tiefe wächst. Deshalb folgt die Roadmap konsequent einer Reihenfolge, in der jede Phase für den produktiven Einsatz bereits nützlich ist.

Schließlich besteht ein Risiko bei der Pflege lokaler Modelle und Tokenizer. Die Schätzung über Zeichen und Wörter ist robust genug für den Alltag und vermeidet Abhängigkeiten, die schnell veralten.

## 16. Fazit

ClipWerk verbindet eine schlanke Rust-Basis mit einer Oberfläche, die für Texttransformation und KI-Arbeit gebaut ist. Der größte Gewinn liegt nicht in einzelnen Funktionen, sondern im Zusammenspiel: Ein Element wird gesammelt, bereinigt, anonymisiert, mit anderen kombiniert, mit Token-Budget zu einem Kontextpaket verdichtet und mit einem Tastendruck in Claude Code, Antigravity oder einen Chatbot eingefügt. Die Pipeline lässt sich danach als Befehl speichern und wiederverwenden.

Der nächste Schritt ist die Phase 0. Sie klärt in überschaubarer Zeit die kritischen Fragen zu Wayland, Tray und Editor, bevor größere Entwicklungsarbeit beginnt.
