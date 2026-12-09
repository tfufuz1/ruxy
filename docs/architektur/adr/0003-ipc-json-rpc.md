# ADR-003: IPC mit JSON-RPC 2.0 über NDJSON auf einem Unix-Socket

- **Status:** Akzeptiert
- **Datum:** 09.12.2026

## Kontext
CLI, UI und später MCP-Clients sprechen mit dem Daemon. Die Schnittstelle muss versioniert, prüfbar und in Shell und Agenten einfach zu nutzen sein.

## Entscheidung
JSON-RPC 2.0, eine Nachricht je Zeile (NDJSON), Unix-Socket unter `$XDG_RUNTIME_DIR/ruxy/ruxy.sock` mit Peer-Credential-Prüfung. Höchstens 16 MiB je Nachricht. Ein Handshake prüft `api_version` (Hauptversion muss gleich sein). Fehler tragen den JSON-RPC-Code -32000 und den stabilen Code in `data.code`.

## Konsequenzen
- Große Inhalte gehen über `blob.read` und `blob.write` in Stücken.
- Ereignisse über Abonnement mit begrenzter Warteschlange und `seq`.
- Die Schnittstelle ist für Skripte mit `socat` oder `nc` lesbar.

## Alternativen
- **gRPC:** verworfen, weil es eine große Abhängigkeit und Build-Komplexität bringt.
- **D-Bus:** verworfen wegen Größenbegrenzungen und Komplexität für die Nutzung in Skripten. D-Bus bleibt für Desktop-Integration (Tray, Portale).
