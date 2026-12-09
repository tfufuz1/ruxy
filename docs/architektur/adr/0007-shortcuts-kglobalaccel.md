# ADR-007: Shortcuts als KDE-Befehlsshortcuts

- **Status:** Akzeptiert
- **Datum:** 09.12.2026

## Kontext
Globale Tastenkürzel unter Wayland sind nur über den Compositor oder KGlobalAccel möglich. `Meta+V` ist bei aktiviertem Klipper belegt (K-11).

## Entscheidung
Jeder Shortcut ist ein KDE-Befehlsshortcut, der `ruxy <befehl>` aufruft. Die CLI reicht das Aktivierungs-Token weiter (Architektur Kap. 3.3). Standard ist `Meta+V`, das Klipper-Deaktivierung voraussetzt. `ruxy doctor --shortcuts` prüft Konflikte.

## Konsequenzen
- Keine eigene Tastaturerfassung. Das Verfahren ist stabil über Plasma-Versionen.
- Der Nutzer muss den Shortcut in den KDE-Einstellungen eintragen oder das Installationsskript tut es (offen, Frage 4 an den Auftraggeber).

## Alternativen
- **Eigene Tastaturerfassung über evdev:** verworfen, weil Rechte nötig sind und die Sicherheit leidet.
