# ADR-005: Erfassung mit Doppel-Backend über wayland-client

- **Status:** Akzeptiert (Spikes S1 und S2 offen)
- **Datum:** 09.12.2026

## Kontext
Plasma 6 stellt `ext_data_control_manager_v1` bereit, ältere oder andere Compositoren oft nur `zwlr_data_control_manager_v1`. Der Daemon muss die Auswahl besitzen, um sie lazy auszuliefern und jede Leseanfrage zu sehen (ADR-016).

## Entscheidung
- Protokollwahl beim Start: erst `ext_data_control_v1`, dann `zwlr_data_control_v1`, sonst Modus `restricted` mit Tray-Hinweis.
- Umsetzung direkt über `wayland-client` und die Protokoll-Bindings. `wl-clipboard-rs` dient als Referenz im Spike und für `ruxy doctor`.

## Konsequenzen
- Mehr Code im Modul `ruxy-capture`, dafür volle Kontrolle über Besitz und MIME-Angebote.
- Plasma-Updates können das Protokoll ändern (R1). Daher Doppel-Backend und Plattformtests je Release.

## Alternativen
- **`wl-clipboard-rs` als Basis:** verworfen für die Erfassung, weil die Auswahl mit allen MIME-Typen nicht sauber besessen und verzögert ausgeliefert werden kann.
- **X11-XFixes:** nicht Ziel der Version (Phase 4).
