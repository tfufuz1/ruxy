# ADR-010: Edition 2024, MSRV 1.95, Lizenz- und Quellenprüfung in CI

- **Status:** Akzeptiert (MSRV lokal nicht verifiziert)
- **Datum:** 09.12.2026

## Kontext
egui 0.38 setzt Rust 1.95 voraus (K-13). Debian 13 liefert eine ältere Toolchain. Der Plan verlangt Lizenzprüfung, weil `nucleo` MPL-2.0 ist und GPL-Abhängigkeiten ausgeschlossen werden sollen (R6).

## Entscheidung
- Rust-Edition 2024, Resolver 3, `rust-version = "1.95"`.
- `rust-toolchain.toml` pinnt 1.95.0 mit rustfmt und clippy.
- Die CI prüft fmt, clippy mit `-D warnings`, Tests, `cargo xtask check`, `cargo deny` und einen MSRV-Lauf mit 1.95.0.
- Das `.deb` entsteht im CI-Container, nicht auf dem Zielsystem (K-13).
- Lints im Workspace: `unwrap`, `expect`, `dbg!`, `todo!`, `unimplemented!` sind verboten. In Tests erlaubt über `clippy.toml`.

## Konsequenzen
- Lokale Entwickler brauchen `rustup`. Die lokale Installation von 1.95.0 scheiterte beim Erstellen dieses Stands. Verifikation der MSRV geschieht darum erst in der CI.

## Alternativen
- **Ältere MSRV:** verworfen, weil egui 0.38 dann nicht baut.
