# Wayland-Recherche und Spike-Plan: Zwischenablagemanager auf MX Linux 25.3 / Plasma 6.3.6

**Stand:** 09.12.2026
**Zielsystem:** MX Linux 25.3 (Debian 13 "trixie"), KDE Plasma 6.3.6, Frameworks 6.13.0, Qt 6.8.2, Wayland, Ryzen 5 3500U (8 Threads), 12 GiB RAM (9,7 GiB nutzbar), Vega 8
**Ergänzt:** `clipboard-manager-feature-katalog.md` (Abschnitte 4, 9, 15, 16 werden hiermit konkretisiert bzw. überschrieben)

**Kennzeichnung der Aussagen**
- **[belegt]** = durch Quellen im Anhang gestützt
- **[Schluss]** = meine Schlussfolgerung aus den Quellen, nicht direkt belegt
- **[offen]** = muss im Spike auf deinem Rechner gemessen/getestet werden

---

## 1. Kurzfassung (Management Summary)

1. **Erfassung geht auf deinem System.** KWin 6.3 bietet das ältere Protokoll `wlr-data-control-unstable-v1` an. Das neuere `ext-data-control-v1` kam erst mit Plasma 6.4 und löste das wlr-Protokoll in 6.5 ab. **[belegt]** Der Manager muss beide Protokolle sprechen, weil du später auf Plasma 6.4/6.5+ upgraden wirst.
2. **Klipper muss weg, aber nicht ersatzlos.** Wird das Klipper-Applet deaktiviert, geht kopierter Inhalt verloren, sobald die Quell-App schließt. **[belegt]** Dein Daemon muss deshalb die Zwischenablage selbst *besitzen und weiterreichen* (Persistenz übernehmen).
3. **Globale Shortcuts:** Der robusteste Weg ist ein **KDE-Befehlsshortcut**, der `clipforge toggle` aufruft (so empfiehlt es auch CopyQ). Das XDG-GlobalShortcuts-Portal wird von Plasma 6 unterstützt, wird in der Praxis aber teils als unzuverlässig berichtet. **[belegt]**
4. **Einfügen simulieren:** Auf Wayland nur über Portale/libei oder uinput. Für KDE ist **RemoteDesktop-Portal + libei** (Rust: `ashpd` + `reis`) der passende Weg. Die dauerhafte Freigabe über Restore-Token ist auf KDE **nicht zuverlässig** dokumentiert. **[belegt]** Fallback: Inhalt in die Zwischenablage legen, du drückst `Ctrl+V`.
5. **Quell-App-Erkennung und Popup an der Maus** gehen auf Wayland nicht direkt. CopyQ nennt Fenstertitel, Mausposition und Tastenmodifikatoren als nicht verfügbar. **[belegt]** Lösungswege: KWin-Skript (Fensterinfo), KWin-Fensterregel bzw. Layer-Shell (Popup).
6. **Zukunftssicherheit:** In Plasma 6.7.91 wurde Data-Control als *eingeschränkte Schnittstelle* markiert. **[belegt]** Der Manager braucht deshalb eine **installierte `.desktop`-Datei** (nicht nur ein Binary im Home), damit KWin ihm die Schnittstelle freigeben kann. **[Schluss]**
7. **Architektur-Empfehlung [Schluss]:** zwei Prozesse. Ein winziger Daemon ohne GUI (Erfassung, Speicher, Aktionen, Socket) und eine GUI, die nur bei Bedarf startet. Das hält den Leerlauf-RAM niedrig, unabhängig vom Toolkit.

---

## 2. Dein System: Fakten, die die Planung bestimmen

| Fakt | Bedeutung für das Projekt |
|---|---|
| MX 25 basiert auf Debian 13; KDE-Edition hat Plasma 6.3.6, Wayland ist Standard-Sitzung, X11 bleibt wählbar **[belegt]** | Zielplattform ist genau diese Kombination. Plasma 6.3.x ist **nicht** die neueste Version, daher Protokoll-Unterschiede beachten |
| KDE-Edition von MX 25 gibt es mit systemd; ab 25.1 ist laut Wikipedia wieder Dual-Init möglich **[belegt]** | Autostart per **XDG-Autostart** (`.desktop`) als Standard, optional zusätzlich systemd-User-Unit. Keine harte systemd-Abhängigkeit |
| Plasma 6.3.6 entspricht der Version in Debian 13 **[belegt]** | Debian-Paketstände sind eine verlässliche Referenz (Qt 6.8.2, Frameworks 6.13) |
| Kernel Liquorix (AHS-Variante) | Für Userspace-Entwicklung unerheblich. Relevant nur für uinput-Rechte (siehe 5.3) |
| Ryzen 5 3500U, Vega 8 (iGPU), 12 GiB RAM, davon 9,7 GiB nutzbar | Mittelklasse-Laptop, Speicher wird mit der iGPU geteilt. **[Schluss]** GPU-lastige Toolkits (wgpu/Vulkan) sind für ein Popup eher Overkill. Leerlauf-RAM und Startzeit **messen [offen]** |

---

## 3. Erfassung der Zwischenablage (Capture)

### 3.1 Protokolllage
- Plasma 6.3.90 (= 6.4 Beta) stellte KWin auf `ext-data-control` um und unterstützte `wlr-data-control` mit derselben Implementierung weiter. **[belegt]**
- Eine Quelle nennt: ext-data-control ab Plasma 6.4, das alte wlr-Protokoll gab es seit 5.20 und wurde in 6.5 entfernt. **[belegt, Einzelquelle, im Spike verifizieren]**
- Folgen aus der Praxis: Unter Plasma 6.5 brachen Tools wie CopyQ und `wl-paste --watch`, weil sie nur ein Protokoll erwarteten (Bugreports 510176, 513822). **[belegt]**

### 3.2 Konsequenz für dein Projekt
- **Doppel-Backend:** zur Laufzeit prüfen, welches Protokoll der Compositor ankündigt, und nutzen (ext bevorzugt, wlr als Fallback).
- Die Crate `wl-clipboard-rs` unterstützt laut Beschreibung ext- oder wlr-data-control und hat ein `watch`-Modul. **[belegt]** Zusätzlich gibt es `wayland-clipboard-listener` (ext standardmäßig, wlr per Feature, Lizenz GPL-3.0) und `lamco-data-control` (beide Protokolle, verzögertes Rendern). **[belegt]**
- **[Schluss]** Für den Spike `wl-clipboard-rs` verwenden. Für verzögertes Ausliefern (Daten erst bei Paste liefern) ggf. direkt auf `wayland-client` + `wayland-protocols`/`wayland-protocols-wlr` aufsetzen. Lizenzen der Crates vor Nutzung prüfen.

### 3.3 Persistenz: Warum der Daemon die Zwischenablage "besitzen" muss
- Unter Wayland liefert die Quell-App die Daten. Schließt sie, sind die Daten weg, **außer** ein Clipboard-Manager hat sie übernommen. Genau das tut Klipper standardmäßig. **[belegt]**
- KDE rät ausdrücklich davon ab, den Manager abzuschalten, ohne Ersatz. **[belegt]**
- **Anforderungen an deinen Daemon:**
  1. Bei jeder neuen Auswahl **alle MIME-Typen** lesen (Größenlimit beachten).
  2. Auswahl **selbst neu setzen** (`set_selection`) und Anfragen anderer Clients aus dem Speicher bedienen.
  3. Eigene Änderungen **nicht als neues Element** erfassen (Echo-Schutz).
  4. Beim Beenden den aktuellen Inhalt nicht verlieren (Daemon als Dienst mit sauberem Shutdown und Wiederaufbau aus der Datenbank).
- **Klipper-Koexistenz:** Laufen beide, besitzen beide abwechselnd die Auswahl (Ping-Pong). **[Schluss]** Klipper in den Systemtray-Einstellungen auf *Disabled* setzen (Eintrag "Clipboard"). **[belegt]**

### 3.4 Passwort-Hinweis und Datenschutz
- Passwortmanager markieren Kopiervorgänge mit dem MIME-Typ `x-kde-passwordManagerHint` und dem Wert `secret`. Klipper ignoriert solche Einträge. **[belegt]**
- Nicht alle Programme setzen den Hinweis (z. B. wird Bitwarden genannt, das ihn nicht setzt). KWalletManager setzt ihn seit 24.08. **[belegt]**
- **Umsetzung:** Beim Erfassen zuerst die **MIME-Liste** prüfen. Ist der Hinweis vorhanden: nicht speichern (oder nur flüchtig mit Auto-Löschen). Zusätzlich Secret-Scanner (Katalog Abschnitt 12) als zweite Verteidigungslinie.

### 3.5 Zukunft: Eingeschränkte Schnittstelle (Plasma 6.7.91+)
- Der Changelog zu 6.7.91 vermerkt "Mark data control as a restricted interface". **[belegt]**
- Andere Projekte lösen das für KWin-Zugriffe über Einträge in der installierten `.desktop`-Datei (z. B. `X-KDE-Wayland-Interfaces=...`, `X-KDE-DBUS-Restricted-Interfaces=...`). **[belegt für andere Schnittstellen, für Data-Control nicht direkt]**
- **[Schluss]** Die App als **.deb mit `/usr/share/applications/clipforge.desktop`** ausliefern und den Eintrag für Data-Control nach dem Upgrade auf 6.7+ ergänzen. Auf deinem 6.3.6 ist das noch nicht nötig, sollte aber eingeplant werden.

---

## 4. Globale Shortcuts

| Option | Bewertung | Status |
|---|---|---|
| **A. KDE-Befehlsshortcut** (Systemeinstellungen → Tastatur → Kurzbefehle → Befehl) ruft `clipforge toggle` auf | Funktioniert unabhängig von Portalen. CopyQ empfiehlt genau diesen Weg für Wayland-KDE | **MVP-Weg** **[belegt]** |
| **B. XDG-Portal GlobalShortcuts** (`ashpd`) | KDE Plasma 6 und GNOME 48+ implementieren die Schnittstelle. Ein Projekt berichtet aber wiederkehrende Popups bei jedem Start und Unzuverlässigkeit | Experimentell, optional **[belegt]** |
| **C. `.desktop` mit `X-KDE-Shortcuts`** | Persistenzfehler wurden in kglobalacceld behoben, Aktualisierungsverhalten bei Änderungen ist holprig (Neustart von kwin_wayland nötig laut Bug 487941) | Nur als Zusatz **[belegt]** |

**Empfehlung [Schluss]:** A für den Start. Die Shortcuts selbst dürfen nur schlanke Befehle sein (`clipforge toggle`, `clipforge paste-next`, `clipforge slot 3`), die über den lokalen Socket an den Daemon gehen. So bleibt die Logik im Daemon, und du kannst später B ergänzen, ohne etwas umzubauen.

Alle Befehlsshortcuts sollten zusätzlich als `clipforge`-Unterbefehle in der CLI existieren (Katalog Abschnitt 10).

---

## 5. Einfügen und Eingabesimulation

### 5.1 Was auf Wayland nicht mehr geht
- `xdotool`/XTEST-basierte Tools funktionieren nicht mehr zuverlässig. **[belegt]**
- CopyQ listet auf Wayland als nicht oder eingeschränkt verfügbar: Einfügen aus der App, Kopierbefehl an andere Apps senden, Fenstertitel, Tastenmodifikatoren, Mausposition. **[belegt]**

### 5.2 Optionen unter KDE Plasma 6.3
| Weg | Stand | Hinweis |
|---|---|---|
| **RemoteDesktop-Portal + libei** (Rust: `ashpd`, `reis`) | Ablauf: CreateSession → SelectDevices (Tastatur, persistent) → Start → ConnectToEIS. Auf KDE ab Plasma 6.1 mit libei **[belegt]** | Beim ersten Mal erscheint ein Freigabedialog |
| Persistenz per Restore-Token | Auf KDE nicht zuverlässig: ein Bugreport meldet, dass die Wiederherstellung auch unter Plasma 6.6.3 den Dialog erneut zeigt; KDE Connect arbeitet an Unterstützung **[belegt]** | **[offen]** auf 6.3.6 testen. Token sicher speichern (0600 oder Keyring) |
| `ydotool` / eigenes uinput | Funktioniert unabhängig vom Compositor, braucht Rechte auf `/dev/uinput` (udev/Gruppe) | Sicherheitsabwägung (jeder Prozess mit Zugriff kann Eingaben fälschen) **[Schluss]** |
| `wtype` (virtual-keyboard-Protokoll) | KWin bietet das Protokoll vermutlich nicht an **[offen]**, mit `wayland-info` prüfen | Wahrscheinlich nicht nutzbar |
| KWin-interne Fake-Input-Schnittstelle | Für normale Clients nicht freigegeben (eingeschränkt) | Nicht verwenden |

### 5.3 Empfohlene Strategie (Stufen)
1. **Stufe 0 (immer verfügbar):** Element in die Zwischenablage legen, Benachrichtigung "Bereit, mit `Ctrl+V` einfügen". Kein Berechtigungsproblem.
2. **Stufe 1:** Portal + libei, einmalig freigegeben, sendet nur `Ctrl+V` (bzw. `Ctrl+Shift+V` im Terminal). Ein Tastendruck statt Textzeichen-Tippen ist deutlich unkritischer. (Ein anderes Projekt maß beim Zeichentippen über das Portal nur 3-4 Zeichen pro Sekunde. **[belegt]**)
3. **Stufe 2 (optional):** uinput-Fallback, wenn das Portal ausfällt und du die Rechte bewusst vergibst.

**Tastenkürzel pro App:** Konsole nutzt `Ctrl+Shift+V`. Dafür braucht man die aktive App (Abschnitt 6). Alternative ohne App-Erkennung: Terminals über Bracketed Paste ansprechen, ist aber nicht zuverlässig. **[Schluss]**

---

## 6. Quell-App, aktives Fenster, Popup-Position

### 6.1 Aktive App/Fenstertitel
- Wayland erlaubt Clients keinen globalen Blick auf andere Fenster. **[belegt]**
- Projekte nutzen **KWin-Skripting** (Skript laden, Ergebnis per D-Bus zurückmelden), um Fensterdaten zu bekommen. **[belegt]**
- **[Schluss]** Ein kleines KWin-Skript meldet bei Fokuswechsel `resourceClass` und Titel per D-Bus an den Daemon. Das genügt für App-Regeln (Ausschluss, Auto-Tags, Paste-Taste).
- **[offen]** Prüfen, ob Skriptinstallation/-laden unter 6.3.6 ohne Eingriff in den KWin-Konfigdateien sauber funktioniert.

### 6.2 Popup am Mauszeiger
- Wayland-Clients bekommen die Mausposition nur, solange ihr eigenes Fenster den Fokus hat. **[belegt]**
- CopyQ hat dafür auf Wayland keine allgemeine Lösung. **[belegt]**
- **Optionen [Schluss]:**
  1. **KWin-Fensterregel** für das Popup: Platzierung "unter Mauszeiger", immer im Vordergrund, nicht in Taskleiste. In KWin lässt sich die Platzierung neuer Fenster auf "unter der Maus" stellen, und Fensterregeln können Position erzwingen (mit Wayland-Unschärfen laut Nutzerberichten).
  2. **Layer-Shell** (`wlr-layer-shell`): Projekte nutzen es auf KWin für Popups und Docks (kdock, warp-gui, jeweils mit Qt/`layer-shell-qt`). Damit lassen sich Ankerpositionen und Tastaturfokus gezielt steuern. **[belegt, dass es auf KWin genutzt wird]**
  3. **Zentriertes Popup** als Standard. Zuverlässig, keine Sonderrechte.
- **Fokus:** CopyQ dokumentiert, dass beim Zeigen des Fensters Fokus von der vorherigen App abgegeben wird und Nebeneffekte entstehen können. **[belegt]** Eine Lösung ohne Fokuswechsel ist das **Durchschalten per Shortcut** (`next`/`previous` ohne Fenster).

---

## 7. Tray, Benachrichtigungen, Autostart

- **Tray:** StatusNotifierItem (Rust: `ksni`; oder `tray-icon`). **[Schluss]** Unter Plasma 6 ist SNI der native Weg.
- **Benachrichtigungen:** freedesktop-Notifications (Rust: `notify-rust` oder `zbus`).
- **Autostart:** XDG-Autostart (`~/.config/autostart/clipforge.desktop`) als Standard. Zusätzlich optionale systemd-User-Unit. Begründung: KDE-Edition von MX 25 hat systemd, aber Dual-Init ist ab 25.1 wieder möglich. **[belegt]**
- **Single-Instance:** `clipforge toggle` auf laufende Instanz über Unix-Socket; startet sonst den Daemon.

---

## 8. GUI-Toolkit für dein System

### 8.1 Kandidaten
| Toolkit | Eindruck aus der Recherche | Eignung hier **[Schluss]** |
|---|---|---|
| **Qt 6 via `cxx-qt`** | Qt 6.8.2 ist auf deinem KDE-System bereits installiert; `layer-shell-qt`, KDE-Look und SNI sind natürlich verfügbar | Beste Integration (Look, Fokus, Wayland), aber Build-Komplexität (Dev-Pakete, C++-Brücke) |
| **Slint** | Hat stabile Releases; UI in `.slint`-Markup; Lizenz GPL-3.0 oder lizenzfrei mit Bedingungen oder kommerziell | Gut für schlankes Popup, Software-Renderer möglich. Lizenz für privaten Gebrauch prüfen |
| **iced** | Elm-Architektur, wgpu-Rendering, gut für viele Ansichten | Für komplexe UI geeignet, GPU-Pfad auf iGPU messen |
| **egui** | Schnell zu prototypen, Immediate Mode | Gut für den Spike, Tastatur/Fokus unter Wayland prüfen |

### 8.2 Empfehlung
- **Zwei-Prozess-Design:** Daemon ohne GUI (klein, immer aktiv) und GUI-Prozess, der nur bei Bedarf startet und danach beendet wird. Das macht die Toolkit-Wahl für Leerlauf-RAM unkritisch. **[Schluss]**
- **Entscheidung per Messung im Spike:** Ein identisches Popup (Suchfeld + Liste mit 1000 Einträgen + Vorschau) in zwei Toolkits bauen (z. B. `cxx-qt`/QML und Slint), dann messen: Startzeit, RAM, Fokusverhalten, Layer-Shell-Option. **[offen]**
- Vorläufige Tendenz: Wenn du den Qt-Build in Kauf nimmst, ist `cxx-qt` auf KDE-Wayland die geradlinigste Basis für Fokus, Tray und Look. Wenn du pures Rust ohne C++ möchtest, ist Slint der naheliegende Kandidat. **[Schluss]**

---

## 9. Auswirkungen auf den Funktionskatalog

| Katalogfunktion | Status auf deinem System | Anpassung |
|---|---|---|
| Erfassung inkl. mehrerer MIME-Typen | machbar | Doppel-Backend, Persistenz im Daemon |
| Passwort-Ausschluss | machbar | MIME-Hinweis prüfen + Secret-Scanner |
| Popup per globalem Shortcut | machbar | KDE-Befehlsshortcut → Socket |
| Popup an der Maus | nicht allgemein | Fensterregel / Layer-Shell / zentriert |
| Quell-App erkennen | nur über Umweg | KWin-Skript |
| Auto-Einfügen | eingeschränkt | Stufen 0-2 (Abschnitt 5.3) |
| Sequenz-Paste | machbar | Shortcut `paste-next` setzt nächsten Chunk in die Zwischenablage |
| Slots 1-9 | machbar | Befehlsshortcuts `clipforge slot N` |
| OCR/Screenshot | nur mit Portal | Nur Bilder aus der Zwischenablage verarbeiten |
| Primary Selection | abhängig von Protokollversion | Optional, getrennt aktivierbar |
| MCP-Server/CLI/Socket | unabhängig | wie geplant |
| Tray, Benachrichtigungen | machbar | SNI + freedesktop |

---

## 10. Spike-Plan (Phase 0)

**Ziel:** In wenigen Tagen alle Wayland-Risiken auf *deinem* Rechner klären, bevor Funktionen entwickelt werden.

### S0: Bestandsaufnahme (30 Minuten)
Befehle im Terminal ausführen und Ergebnisse notieren:

```bash
echo $XDG_SESSION_TYPE                       # erwartet: wayland
plasmashell --version
sudo apt install wayland-utils wl-clipboard   # falls nicht vorhanden
wayland-info | grep -iE "data_control|layer_shell|virtual_keyboard|fake_input|idle"
busctl --user list | grep -iE "portal|klipper|kglobalaccel"
busctl --user introspect org.freedesktop.portal.Desktop /org/freedesktop/portal/desktop | grep -iE "GlobalShortcuts|RemoteDesktop|Clipboard"
wl-paste --list-types                         # nach Kopieren aus KWalletManager/Browser testen
```

**Auswertung:**
- Erscheint `zwlr_data_control_manager_v1`? (Erwartung auf 6.3.6: ja, `ext_data_control_manager_v1`: vermutlich nein)
- Erscheint `zwlr_layer_shell_v1`? (entscheidet über Popup-Option 2)
- Sind GlobalShortcuts- und RemoteDesktop-Schnittstellen des Portals vorhanden?

### S1: Capture-Daemon (1-2 Tage)
- Rust-Binary: verbindet per `wl-clipboard-rs` (oder `wayland-client`) mit data-control, loggt jede neue Auswahl mit MIME-Liste.
- Prüfen: Text, Bild, Dateiliste, Browser-Kopie, Konsole, Kate, KWalletManager (Hinweis-MIME).
- Prüfen: Auswahl **selbst neu setzen** und `Ctrl+V` in einer anderen App nach Schließen der Quell-App.
- **Abnahme:** Inhalt bleibt verfügbar, kein Ping-Pong mit Klipper (Klipper vorher deaktivieren), kein Echo als neues Element.

### S2: Klipper-Ablösung
- System-Tray-Einstellungen: Clipboard auf *Disabled*. **[belegt]**
- Danach Alltagstest mehrere Stunden: Kopieren aus Apps, die geschlossen werden (Firefox, Dolphin).
- **Abnahme:** keine Verluste, kein Bild-Paste-Problem.

### S3: Shortcut → Socket → Fenster
- Unix-Socket im Daemon (`$XDG_RUNTIME_DIR/clipforge.sock`, Rechte 0600).
- `clipforge toggle` als KDE-Befehlsshortcut (z. B. `Meta+V`, vorher mit Klipper-Standard `Meta+V` kollidierend prüfen).
- **Abnahme:** Shortcut funktioniert aus jeder App heraus, Fenster erscheint in unter 200 ms nach Tastendruck (messen).

### S4: Popup-Prototyp in zwei Toolkits
- Gleiche Funktion: Suchfeld, Liste (1000 Einträge), Vorschau, Enter = in Zwischenablage legen.
- Messen: Startzeit, RAM nach 1 min, Fokus (bekommt das Suchfeld sofort Tastatur?), Verhalten bei Schließen mit `Esc`.
- Layer-Shell-Variante testen, falls in S0 vorhanden.
- **Abnahme:** Entscheidung für ein Toolkit, mit Zahlen begründet.

### S5: Einfügen simulieren
- `ashpd` + `reis`: RemoteDesktop-Sitzung (nur Tastatur), `Ctrl+V` senden, Restore-Token speichern.
- Prüfen: Dialog nur einmal? Neustart des Systems? Wiederherstellung funktioniert?
- Fallback-Kette testen (Stufe 0 → 1 → 2).
- **Abnahme:** Auto-Einfügen in Kate, Firefox, Konsole (mit `Ctrl+Shift+V`).

### S6: Quell-App über KWin-Skript
- Skript meldet `resourceClass` + Titel bei Fokuswechsel per D-Bus.
- **Abnahme:** Daemon kennt beim Kopieren die aktive App (Latenz unter 50 ms).

### S7: Aktionen und Token-Zähler (Mini-Pipeline)
- 5 Kernaktionen auf dem Text (Zerlegen nach Überschrift, Zusammenführen, ANSI entfernen, Regex-Extraktion, Codeblöcke) plus Token-Zähler.
- **Abnahme:** 1-MB-Text unter 50 ms bei den Aktionen.

### Abbruch-/Entscheidungskriterien
- Fällt S1 durch (Persistenz unmöglich), Projekt neu bewerten.
- Fällt S5 durch, bleibt Stufe 0 (Ctrl+V manuell) als Standard. Die restlichen Funktionen sind davon nicht betroffen.

---

## 11. Rust-Abhängigkeiten für den Spike (Kandidaten, vor Nutzung auf crates.io/docs.rs prüfen)

| Zweck | Crate |
|---|---|
| Zwischenablage (Wayland) | `wl-clipboard-rs`; alternativ `wayland-client` + `wayland-protocols` + `wayland-protocols-wlr` |
| Portale | `ashpd` |
| libei | `reis` |
| D-Bus | `zbus` |
| Tray | `ksni` |
| Async | `tokio` (nur falls nötig; Daemon kann auch mit einer Wayland-Event-Schleife + Threads auskommen) |
| Speicher | `rusqlite` (FTS5) |
| Token | `tiktoken-rs`, `tokenizers` |
| Diff | `similar` |
| Markdown | `comrak` oder `pulldown-cmark` |

**Build-Voraussetzungen unter MX 25 (Debian 13) [offen]:** Rust über `rustup`, `pkg-config`, `libwayland-dev`, bei Qt-Variante `qt6-base-dev`, `qt6-declarative-dev`, `layer-shell-qt`-Entwicklungspakete (Paketnamen vor Installation mit `apt search` prüfen).

---

## 12. Aktualisierte offene Entscheidungen

| Nr. | Frage | Stand |
|---|---|---|
| 1 | Wayland oder X11? | **Entschieden: Wayland** |
| 2 | Zielplattform | **Entschieden: MX 25.3 / Plasma 6.3.6**, Kompatibilität mit 6.4+ einplanen |
| 3 | Autostart | XDG-Autostart + optional systemd-User-Unit |
| 4 | GUI-Toolkit | **Offen, per Spike S4 entscheiden** |
| 5 | Auto-Einfügen | Stufenmodell, Portal-Persistenz in S5 prüfen |
| 6 | Klipper | Deaktivieren, Daemon übernimmt Persistenz |
| 7 | Daten-Hoheit (SQLite vs. Markdown-Ordner) | weiterhin offen |
| 8 | MCP-Server | Architektur einplanen, Umsetzung Phase 3 |

---

## 13. Risikoregister

| Risiko | Wahrscheinlichkeit | Wirkung | Gegenmaßnahme |
|---|---|---|---|
| Protokollwechsel bei Plasma-Updates (wlr → ext, eingeschränkte Schnittstelle) | hoch | Erfassung fällt aus | Doppel-Backend, `.desktop`-Datei, Regressionstest bei jedem Plasma-Upgrade |
| Portal-Freigabe wird nicht dauerhaft gespeichert | mittel | Dialog nervt, Auto-Einfügen unzuverlässig | Stufe 0 als Standard, Token-Test in S5 |
| Klipper und eigener Daemon konkurrieren | mittel | Doppelte Einträge, Ping-Pong | Klipper deaktivieren, Start-Prüfung im Daemon (Warnung) |
| Passwörter landen im Verlauf | mittel | Datenschutz | MIME-Hinweis, Secret-Scanner, Auto-Löschen, App-Ausschluss via KWin-Skript |
| Popup stiehlt Fokus | mittel | Einfügen im falschen Fenster | Layer-Shell, Durchschalt-Shortcuts, Test pro Zielapp |
| Hoher Speicherverbrauch durch GUI-Toolkit | niedrig bis mittel | Leerlauf-RAM steigt | Zwei-Prozess-Design, Messung in S4 |

---

## 14. Quellen (Recherchestand Dezember 2026)

**Protokolle und KWin**
- Plasma 6.3.90 Changelog (ext-data-control, wlr weiterhin unterstützt): https://kde.org/announcements/changelogs/plasma/6/6.3.5-6.3.90/
- KWin-Merge-Request zur Umstellung auf ext-data-control: https://invent.kde.org/plasma/kwin/-/merge_requests/6606
- Plasma 6.7.91 Changelog (Data-Control als eingeschränkte Schnittstelle): https://kde.org/announcements/changelogs/plasma/6/6.7.90-6.7.91/
- KDE Bug 510176 (CopyQ unter Plasma 6.5 Beta): https://bugs.kde.org/show_bug.cgi?id=510176
- KDE Bug 513822 (wl-paste --watch unter Plasma 6.5): https://bugs.kde.org/show_bug.cgi?id=513822
- Forschungsnotiz zu Hintergrund-Zwischenablage auf KDE/GNOME (Versionsangaben, Einzelquelle): https://github.com/aveterosystems/seam/issues/60

**Klipper, Persistenz, Passwort-Hinweis**
- KDE Bug 512144 (Klipper deaktivieren, Folgen): https://bugs.kde.org/show_bug.cgi?id=512144
- KDE Bug 503515 (Klipper an Applet gekoppelt): https://bugs.kde.org/show_bug.cgi?id=503515
- KDE Bug 508326 (Passwort-Hinweis, KWalletManager seit 24.08): https://bugs.kde.org/show_bug.cgi?id=508326
- KDE Bug 487359 (Hinweis `x-kde-passwordManagerHint`): https://bugs.kde.org/show_bug.cgi?id=487359
- Phabricator D12373 (Umsetzung des Hinweises, Wert `secret`): https://phabricator.kde.org/D12373
- Diskussion zum Ersetzen von Klipper durch CopyQ: https://discuss.kde.org/t/is-there-a-way-to-uninstall-klipper-fully-and-replace-it-with-something-else/31240

**Shortcuts, Portale, Eingabe**
- CopyQ Known Issues (Wayland-Einschränkungen): https://copyq.readthedocs.io/en/latest/known-issues.html
- Murmure-Diskussion (GlobalShortcuts-Portal, libei auf KDE ≥ 6.1): https://github.com/Kieirra/murmure/discussions/305
- NexQ Issue (GlobalShortcuts-Portal in Plasma 6): https://github.com/naxhq/NexQ/issues/222
- KDE Bug 480235 (RemoteDesktop-Persistenz): https://bugs.kde.org/show_bug.cgi?id=480235
- Beispiel RemoteDesktop + libei mit `ashpd`/`reis`: https://github.com/blackviperxiii-ui/GrokHub/pull/462
- KDE Bug 483214 (kglobalacceld, `.desktop`-Shortcuts): https://bugs.kde.org/show_bug.cgi?id=483214
- KDE Bug 487941 (Befehlsshortcuts neu laden): https://bugs.kde.org/show_bug.cgi?id=487941
- `kwin-mcp` (KWin-Skripting, EIS): https://github.com/isac322/kwin-mcp
- `kdock` (Layer-Shell, eingeschränkte KWin-Schnittstellen): https://github.com/yacolinux/kdock

**Rust-Crates**
- wl-clipboard-rs: https://lib.rs/crates/wl-clipboard-rs
- wayland-clipboard-listener: https://docs.rs/wayland-clipboard-listener/0.6.0/src/wayland_clipboard_listener/lib.rs.html
- lamco-data-control: https://docs.rs/crate/lamco-data-control/1.0.1/source/README.md
- lamco-portal: https://lib.rs/crates/lamco-portal
- Rust-GUI-Vergleich 2026: https://ruststudio.org/rust-gui-frameworks

**MX Linux 25**
- The Register zu MX Linux 25 (Plasma 6.3.6, systemd bei KDE): https://www.theregister.com/2025/11/13/mx_linux_25_infinity_released/
- Wikipedia MX Linux (Wayland und X11, Dual-Init ab 25.1): https://en.wikipedia.org/wiki/MX_Linux
- Debian-Paket plasma-workspace 6.3.6-2 (trixie): https://packages.debian.org/trixie/plasma-workspace

---

## 15. Hinweise zur Belastbarkeit

- Viele Aussagen stammen aus Bugreports, Projektdokumentationen und Foren, nicht aus offizieller KDE-Dokumentation. Wo nur eine Quelle vorlag, ist das vermerkt.
- Versionsangaben zu Protokollen (ext ab 6.4, wlr entfernt in 6.5) stützen sich teils auf Einzelquellen. **S0 des Spikes liefert den Beleg für dein System.**
- Nicht untersucht wurden: Klipper-Importformat (Verlaufsdatei), Primary-Selection-Besonderheiten auf KWin 6.3, KRunner-Integration unter Wayland, konkrete Paketnamen der Build-Abhängigkeiten in Debian 13.
