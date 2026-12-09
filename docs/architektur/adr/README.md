# Architekturentscheidungen (ADR)

Jede Entscheidung mit Auswirkung auf Architektur, Schnittstellen, Datenmodell oder Sicherheit steht in einem ADR. Eine Entscheidung wird nicht still geändert. Ein neuer ADR ersetzt den alten und verweist darauf.

**Status:** Vorgeschlagen, Akzeptiert, Vorläufig (mit Gate), Offen, Ersetzt durch ADR-NNN.

| ADR | Titel | Status |
|---|---|---|
| [001](0001-zwei-prozesse.md) | Zwei Prozesse, Daemon und UI auf Abruf | Akzeptiert |
| [002](0002-sqlite-wahrheit.md) | SQLite ist die Quelle der Wahrheit | Akzeptiert |
| [003](0003-ipc-json-rpc.md) | IPC mit JSON-RPC 2.0 über NDJSON | Akzeptiert |
| [004](0004-egui-mit-gate.md) | egui als GUI-Toolkit, vorläufig mit Gate S4 | Vorläufig |
| [005](0005-capture-doppel-backend.md) | Erfassung mit Doppel-Backend | Akzeptiert (S1, S2 offen) |
| [006](0006-paste-stufen.md) | Einfügen in drei Stufen | Akzeptiert (Stufe 1 nach S5) |
| [007](0007-shortcuts-kglobalaccel.md) | Shortcuts als KDE-Befehlsshortcuts | Akzeptiert |
| [008](0008-ki-plugin-aus.md) | KI-Anbindung als optionales Plugin | Akzeptiert (Phase 3) |
| [009](0009-versionen-unveraenderlich.md) | Versionen sind unveränderlich | Akzeptiert |
| [010](0010-edition-msrv-deny.md) | Edition 2024, MSRV 1.95, Lizenzprüfung | Akzeptiert |
| [011](0011-utc-ulid.md) | Zeit in UTC-Millisekunden, IDs als ULID | Akzeptiert |
| [012](0012-utf8.md) | Text ist UTF-8 | Akzeptiert, Teilpunkt offen |
| [013](0013-ports-an-den-raendern.md) | Traits nur an den Rändern | Akzeptiert |
| [014](0014-keine-db-verschluesselung.md) | Keine Datenbankverschlüsselung im MVP | Vorgeschlagen |
| [015](0015-yaml-crate-offen.md) | YAML-Crate offen | Offen |
| [016](0016-besitz-zuerst.md) | Besitz vor Persistieren | Akzeptiert |
| [017](0017-herkunftsmarke.md) | Herkunftsmarke für eigene Angebote | Akzeptiert |
| [018](0018-registry-explizit.md) | Aktionsregistrierung explizit | Akzeptiert |
| [019](0019-zeit-jiff-offen.md) | Zeitzonen und Kalender, Crate offen | Vorgeschlagen |
