-- ruxy Schema Version 1 (Grundlage Meilenstein M1).
--
-- Quelle: Gesamtspezifikation Kap. 5.2, mit den Korrekturen D-1 bis D-8 aus
-- docs/spezifikation/ruxy-spezifikation.md (Kap. 5). Die Pragmas journal_mode,
-- foreign_keys und user_version setzt der Migrationslauf in Rust, nicht dieses Skript.

CREATE TABLE item (
  id               TEXT PRIMARY KEY,
  title            TEXT NOT NULL DEFAULT '',
  kind             TEXT NOT NULL CHECK (kind IN ('text','markdown','code','json','yaml','toml','xml',
                                                  'url','path','log','diff','table','image','files','other')),
  lang             TEXT,
  created_at       INTEGER NOT NULL,
  updated_at       INTEGER NOT NULL,
  last_used_at     INTEGER,
  use_count        INTEGER NOT NULL DEFAULT 0,
  source_app       TEXT,
  source_title     TEXT,
  pinned           INTEGER NOT NULL DEFAULT 0,
  sensitive        INTEGER NOT NULL DEFAULT 0,
  vault            INTEGER NOT NULL DEFAULT 0,
  readonly         INTEGER NOT NULL DEFAULT 0,
  expires_at       INTEGER,
  trashed_at       INTEGER,
  note             TEXT,
  content_hash     BLOB NOT NULL,
  -- Aufschiebbar, weil Element und erste Version in einer Transaktion entstehen (D-3, Spec 5.2).
  current_version  TEXT NOT NULL REFERENCES version (id) DEFERRABLE INITIALLY DEFERRED
);

CREATE TABLE version (
  id              TEXT PRIMARY KEY,
  item_id         TEXT NOT NULL REFERENCES item (id) ON DELETE CASCADE,
  seq             INTEGER NOT NULL,
  parent_id       TEXT REFERENCES version (id),
  created_at      INTEGER NOT NULL,
  -- D-5: Herkunft in zwei Spalten statt Zeichenkette.
  origin          TEXT NOT NULL CHECK (origin IN ('capture','user','action','pipeline','import')),
  origin_ref      TEXT,
  action_params   TEXT,
  bytes_text      INTEGER NOT NULL DEFAULT 0,
  chars           INTEGER NOT NULL DEFAULT 0,
  lines           INTEGER NOT NULL DEFAULT 0,
  tokens_json     TEXT,
  UNIQUE (item_id, seq)
);

-- D-2: inhaltsadressierte Blobs, mehrere Versionen teilen sich einen Eintrag.
CREATE TABLE blob (
  hash     BLOB PRIMARY KEY,
  codec    TEXT NOT NULL DEFAULT 'none' CHECK (codec IN ('none','zstd')),
  size     INTEGER NOT NULL,
  refcount INTEGER NOT NULL DEFAULT 0
);

-- D-1: entweder data (inline, bis 256 KiB) oder blob_hash ist gesetzt.
CREATE TABLE representation (
  version_id TEXT NOT NULL REFERENCES version (id) ON DELETE CASCADE,
  mime       TEXT NOT NULL,
  codec      TEXT NOT NULL DEFAULT 'none' CHECK (codec IN ('none','zstd')),
  data       BLOB,
  blob_hash  BLOB REFERENCES blob (hash),
  size       INTEGER NOT NULL,
  is_primary INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (version_id, mime),
  CHECK (data IS NOT NULL OR blob_hash IS NOT NULL)
);

CREATE TABLE folder (
  id          TEXT PRIMARY KEY,
  parent_id   TEXT REFERENCES folder (id) ON DELETE CASCADE,
  name        TEXT NOT NULL,
  system_key  TEXT UNIQUE,
  sort_mode   TEXT NOT NULL DEFAULT 'manual',
  color       TEXT,
  icon        TEXT,
  name_scheme TEXT,
  UNIQUE (parent_id, name)
);

CREATE TABLE folder_item (
  folder_id TEXT NOT NULL REFERENCES folder (id) ON DELETE CASCADE,
  item_id   TEXT NOT NULL REFERENCES item (id) ON DELETE CASCADE,
  position  REAL NOT NULL,
  added_at  INTEGER NOT NULL,
  PRIMARY KEY (folder_id, item_id)
);

CREATE TABLE tag (
  id    TEXT PRIMARY KEY,
  name  TEXT NOT NULL UNIQUE,
  color TEXT
);

CREATE TABLE item_tag (
  item_id TEXT NOT NULL REFERENCES item (id) ON DELETE CASCADE,
  tag_id  TEXT NOT NULL REFERENCES tag (id) ON DELETE CASCADE,
  PRIMARY KEY (item_id, tag_id)
);

CREATE TABLE collection (
  id     TEXT PRIMARY KEY,
  name   TEXT NOT NULL,
  query  TEXT NOT NULL,
  manual INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE collection_item (
  collection_id TEXT NOT NULL REFERENCES collection (id) ON DELETE CASCADE,
  item_id       TEXT NOT NULL REFERENCES item (id) ON DELETE CASCADE,
  position      REAL NOT NULL,
  PRIMARY KEY (collection_id, item_id)
);

CREATE TABLE provenance (
  derived_item TEXT NOT NULL REFERENCES item (id) ON DELETE CASCADE,
  source_item  TEXT NOT NULL REFERENCES item (id) ON DELETE CASCADE,
  via          TEXT NOT NULL,
  at           INTEGER NOT NULL
);

CREATE TABLE template (
  id        TEXT PRIMARY KEY,
  name      TEXT NOT NULL UNIQUE,
  body      TEXT NOT NULL,
  meta_json TEXT,
  version   INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE pipeline (
  id         TEXT PRIMARY KEY,
  name       TEXT NOT NULL UNIQUE,
  definition TEXT NOT NULL,
  version    INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE slot (
  n       INTEGER PRIMARY KEY CHECK (n BETWEEN 1 AND 9),
  item_id TEXT REFERENCES item (id) ON DELETE SET NULL
);

CREATE TABLE stack_entry (
  item_id  TEXT PRIMARY KEY REFERENCES item (id) ON DELETE CASCADE,
  position REAL NOT NULL
);

-- D-7: Nutzungsereignisse für „zuletzt verwendet“ und App-bezogene Sortierung.
CREATE TABLE use_event (
  id      INTEGER PRIMARY KEY AUTOINCREMENT,
  item_id TEXT NOT NULL REFERENCES item (id) ON DELETE CASCADE,
  at      INTEGER NOT NULL,
  app     TEXT
);

-- D-8: Pinnen mit Modus permanent, timed oder app.
CREATE TABLE pin (
  id      INTEGER PRIMARY KEY AUTOINCREMENT,
  item_id TEXT NOT NULL REFERENCES item (id) ON DELETE CASCADE,
  mode    TEXT NOT NULL CHECK (mode IN ('permanent','timed','app')),
  until   INTEGER,
  app     TEXT,
  CHECK (mode <> 'timed' OR until IS NOT NULL),
  CHECK (mode <> 'app' OR app IS NOT NULL)
);

CREATE TABLE rule (
  id             TEXT PRIMARY KEY,
  name           TEXT,
  enabled        INTEGER NOT NULL DEFAULT 1,
  priority       INTEGER NOT NULL DEFAULT 100,
  trigger        TEXT NOT NULL CHECK (trigger IN ('on_capture','schedule','manual')),
  condition_json TEXT NOT NULL,
  action_json    TEXT NOT NULL
);

CREATE TABLE redaction_map (
  session_id  TEXT NOT NULL,
  placeholder TEXT NOT NULL,
  ciphertext  BLOB NOT NULL,
  created_at  INTEGER NOT NULL,
  PRIMARY KEY (session_id, placeholder)
);

CREATE TABLE audit_log (
  id     INTEGER PRIMARY KEY AUTOINCREMENT,
  at     INTEGER NOT NULL,
  actor  TEXT NOT NULL,
  op     TEXT NOT NULL,
  target TEXT,
  detail TEXT
);

CREATE TABLE setting (
  key   TEXT PRIMARY KEY,
  value TEXT NOT NULL
);

-- D-3: contentless FTS5 mit löschbaren Zeilen (SQLite >= 3.43). Pflege in derselben Transaktion.
CREATE VIRTUAL TABLE item_fts USING fts5(
  title, body, note, tags,
  content = '',
  contentless_delete = 1,
  tokenize = 'unicode61 remove_diacritics 2'
);

CREATE INDEX idx_item_created ON item (created_at DESC);
CREATE INDEX idx_item_hash ON item (content_hash);
CREATE INDEX idx_item_state ON item (trashed_at, pinned);
CREATE INDEX idx_folder_item_item ON folder_item (item_id);

-- Systemordner (Spec 5.4). Feste IDs, damit Migration und Anwendung dieselben Ordner ansprechen.
INSERT INTO folder (id, parent_id, name, system_key, sort_mode) VALUES
  ('sys-inbox',     NULL, 'Eingang',        'inbox',     'manual'),
  ('sys-pinned',    NULL, 'Gepinnt',        'pinned',    'manual'),
  ('sys-stack',     NULL, 'Arbeitsstapel',  'stack',     'manual'),
  ('sys-prompts',   NULL, 'Prompts',        'prompts',   'manual'),
  ('sys-agent_ctx', NULL, 'Agent-Kontext',  'agent_ctx', 'manual'),
  ('sys-snippets',  NULL, 'Snippets',       'snippets',  'manual'),
  ('sys-results',   NULL, 'Ergebnisse',     'results',   'manual'),
  ('sys-trash',     NULL, 'Papierkorb',     'trash',     'manual'),
  ('sys-vault',     NULL, 'Tresor',         'vault',     'manual');
