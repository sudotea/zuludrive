CREATE TABLE users (
  id                    TEXT PRIMARY KEY,
  email                 TEXT NOT NULL UNIQUE COLLATE NOCASE,
  display_name          TEXT NOT NULL DEFAULT '',
  password_hash         TEXT,
  is_admin              INTEGER NOT NULL DEFAULT 0,
  quota_bytes           INTEGER,
  quota_is_custom       INTEGER NOT NULL DEFAULT 0,
  quota_warning_level   INTEGER NOT NULL DEFAULT 0,
  disabled_at           INTEGER,
  last_login_at         INTEGER,
  avatar_blob_id        TEXT,
  two_factor_enabled_at INTEGER,
  must_change_password  INTEGER NOT NULL DEFAULT 0,
  password_changed_at   INTEGER,
  created_at            INTEGER NOT NULL,
  updated_at            INTEGER NOT NULL
);

CREATE TABLE user_groups (
  id              TEXT PRIMARY KEY,
  name            TEXT NOT NULL,
  description     TEXT NOT NULL DEFAULT '',
  icon            TEXT NOT NULL DEFAULT 'users-three',
  color           TEXT NOT NULL DEFAULT 'indigo',
  quota_bytes     INTEGER,
  quota_is_custom INTEGER NOT NULL DEFAULT 0,
  created_by      TEXT REFERENCES users(id) ON DELETE SET NULL,
  created_at      INTEGER NOT NULL,
  updated_at      INTEGER NOT NULL
);

CREATE TABLE group_members (
  group_id TEXT NOT NULL REFERENCES user_groups(id) ON DELETE CASCADE,
  user_id  TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  role     TEXT NOT NULL CHECK (role IN ('member', 'manager')),
  added_at INTEGER NOT NULL,
  PRIMARY KEY (group_id, user_id)
);

CREATE INDEX group_members_user ON group_members(user_id);

CREATE TABLE nodes (
  id                 TEXT PRIMARY KEY,
  owner_user_id      TEXT REFERENCES users(id),
  owner_group_id     TEXT REFERENCES user_groups(id),
  parent_id          TEXT REFERENCES nodes(id),
  name               TEXT NOT NULL,
  kind               TEXT NOT NULL CHECK (kind IN ('file', 'folder')),
  category           TEXT NOT NULL DEFAULT 'other',
  current_version_id TEXT,
  size_bytes         INTEGER NOT NULL DEFAULT 0,
  mime               TEXT,
  color              TEXT,
  created_by         TEXT REFERENCES users(id) ON DELETE SET NULL,
  created_at         INTEGER NOT NULL,
  updated_at         INTEGER NOT NULL,
  trashed_at         INTEGER,
  trashed_by         TEXT REFERENCES users(id) ON DELETE SET NULL,
  CHECK ((owner_user_id IS NULL) <> (owner_group_id IS NULL))
);

CREATE UNIQUE INDEX nodes_unique_name
  ON nodes(COALESCE(owner_user_id, owner_group_id), COALESCE(parent_id, ''), name)
  WHERE trashed_at IS NULL;

CREATE INDEX nodes_parent ON nodes(parent_id) WHERE trashed_at IS NULL;
CREATE INDEX nodes_owner_user ON nodes(owner_user_id);
CREATE INDEX nodes_owner_group ON nodes(owner_group_id);
CREATE INDEX nodes_trashed ON nodes(trashed_at) WHERE trashed_at IS NOT NULL;
CREATE INDEX nodes_owner_updated ON nodes(owner_user_id, updated_at) WHERE trashed_at IS NULL;

CREATE TABLE file_versions (
  id           TEXT PRIMARY KEY,
  node_id      TEXT NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,
  blob_id      TEXT NOT NULL,
  size_bytes   INTEGER NOT NULL,
  sha256       TEXT NOT NULL,
  mime         TEXT,
  label        TEXT,
  keep_forever INTEGER NOT NULL DEFAULT 0,
  created_by   TEXT REFERENCES users(id) ON DELETE SET NULL,
  created_at   INTEGER NOT NULL
);

CREATE INDEX file_versions_node ON file_versions(node_id, created_at);
CREATE INDEX file_versions_blob ON file_versions(blob_id);

CREATE TABLE uploads (
  id             TEXT PRIMARY KEY,
  user_id        TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  parent_id      TEXT REFERENCES nodes(id) ON DELETE CASCADE,
  name           TEXT NOT NULL,
  target         TEXT NOT NULL DEFAULT 'root',
  on_conflict    TEXT NOT NULL DEFAULT 'fail',
  total_bytes    INTEGER,
  received_bytes INTEGER NOT NULL DEFAULT 0,
  created_at     INTEGER NOT NULL,
  expires_at     INTEGER NOT NULL
);

CREATE INDEX uploads_expires ON uploads(expires_at);

CREATE TABLE node_grants (
  id         TEXT PRIMARY KEY,
  node_id    TEXT NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,
  user_id    TEXT REFERENCES users(id) ON DELETE CASCADE,
  group_id   TEXT REFERENCES user_groups(id) ON DELETE CASCADE,
  role       TEXT NOT NULL CHECK (role IN ('viewer', 'commenter', 'editor')),
  created_by TEXT REFERENCES users(id) ON DELETE SET NULL,
  created_at INTEGER NOT NULL,
  CHECK ((user_id IS NULL) <> (group_id IS NULL))
);

CREATE UNIQUE INDEX node_grants_unique ON node_grants(node_id, COALESCE(user_id, group_id));
CREATE INDEX node_grants_user ON node_grants(user_id) WHERE user_id IS NOT NULL;
CREATE INDEX node_grants_group ON node_grants(group_id) WHERE group_id IS NOT NULL;

CREATE TABLE shares (
  id             TEXT PRIMARY KEY,
  node_id        TEXT NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,
  token_hash     TEXT NOT NULL UNIQUE,
  link_type      TEXT NOT NULL DEFAULT 'download'
                 CHECK (link_type IN ('view', 'download', 'upload_only', 'upload_and_view')),
  link_role      TEXT NOT NULL DEFAULT 'viewer'
                 CHECK (link_role IN ('viewer', 'commenter', 'editor')),
  password_hash  TEXT,
  expires_at     INTEGER,
  download_limit INTEGER,
  download_count INTEGER NOT NULL DEFAULT 0,
  uploader_name  TEXT NOT NULL DEFAULT 'off',
  max_file_bytes INTEGER,
  created_by     TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  created_at     INTEGER NOT NULL,
  revoked_at     INTEGER
);

CREATE INDEX shares_node ON shares(node_id);
CREATE INDEX shares_created_by ON shares(created_by);

CREATE TABLE share_access_log (
  id            INTEGER PRIMARY KEY AUTOINCREMENT,
  share_id      TEXT NOT NULL REFERENCES shares(id) ON DELETE CASCADE,
  action        TEXT NOT NULL,
  node_id       TEXT,
  client_ip     TEXT,
  user_agent    TEXT,
  uploader_name TEXT,
  created_at    INTEGER NOT NULL
);

CREATE INDEX share_access_log_share ON share_access_log(share_id, created_at);

CREATE TABLE audit_log (
  id            INTEGER PRIMARY KEY AUTOINCREMENT,
  actor_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  action        TEXT NOT NULL,
  target_kind   TEXT,
  target_id     TEXT,
  client_ip     TEXT,
  details       TEXT,
  created_at    INTEGER NOT NULL
);

CREATE INDEX audit_log_created ON audit_log(created_at);
CREATE INDEX audit_log_actor ON audit_log(actor_user_id, created_at);
CREATE INDEX audit_log_target ON audit_log(target_kind, target_id, created_at);

CREATE TABLE server_settings (
  key        TEXT PRIMARY KEY,
  value      TEXT NOT NULL,
  updated_by TEXT REFERENCES users(id) ON DELETE SET NULL,
  updated_at INTEGER NOT NULL
);

CREATE TABLE user_preferences (
  user_id    TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  key        TEXT NOT NULL,
  value      TEXT NOT NULL,
  updated_at INTEGER NOT NULL,
  PRIMARY KEY (user_id, key)
);

CREATE TABLE sessions (
  id           TEXT PRIMARY KEY,
  token_hash   TEXT NOT NULL UNIQUE,
  user_id      TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  csrf_token   TEXT NOT NULL,
  client_ip    TEXT,
  user_agent   TEXT,
  created_at   INTEGER NOT NULL,
  last_seen_at INTEGER NOT NULL,
  expires_at   INTEGER NOT NULL
);

CREATE INDEX sessions_user ON sessions(user_id);
CREATE INDEX sessions_expires ON sessions(expires_at);

CREATE TABLE stars (
  user_id    TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  node_id    TEXT NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,
  created_at INTEGER NOT NULL,
  PRIMARY KEY (user_id, node_id)
);

CREATE INDEX stars_node ON stars(node_id);

CREATE TABLE user_totp (
  user_id          TEXT PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
  secret_encrypted TEXT NOT NULL,
  confirmed_at     INTEGER,
  last_used_step   INTEGER NOT NULL DEFAULT 0,
  created_at       INTEGER NOT NULL
);

CREATE TABLE recovery_codes (
  id         TEXT PRIMARY KEY,
  user_id    TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  code_hash  TEXT NOT NULL,
  used_at    INTEGER,
  created_at INTEGER NOT NULL
);

CREATE INDEX recovery_codes_user ON recovery_codes(user_id);

CREATE TABLE user_identities (
  id           TEXT PRIMARY KEY,
  user_id      TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  provider     TEXT NOT NULL,
  subject      TEXT NOT NULL,
  email        TEXT,
  created_at   INTEGER NOT NULL,
  last_used_at INTEGER
);

CREATE UNIQUE INDEX user_identities_provider_subject ON user_identities(provider, subject);
CREATE UNIQUE INDEX user_identities_user_provider ON user_identities(user_id, provider);

CREATE TABLE previews (
  version_id TEXT NOT NULL,
  size       TEXT NOT NULL,
  status     TEXT NOT NULL CHECK (status IN ('ready', 'failed')),
  blob_id    TEXT,
  mime       TEXT,
  width      INTEGER,
  height     INTEGER,
  error      TEXT,
  created_at INTEGER NOT NULL,
  PRIMARY KEY (version_id, size)
);

CREATE TABLE mail_log (
  id         TEXT PRIMARY KEY,
  recipient  TEXT NOT NULL,
  subject    TEXT NOT NULL,
  kind       TEXT NOT NULL,
  status     TEXT NOT NULL CHECK (status IN ('sent', 'failed')),
  error      TEXT,
  created_at INTEGER NOT NULL
);

CREATE INDEX mail_log_created ON mail_log(created_at);

CREATE TABLE tags (
  id            TEXT PRIMARY KEY,
  owner_user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  name          TEXT NOT NULL,
  color         TEXT NOT NULL,
  created_at    INTEGER NOT NULL
);

CREATE UNIQUE INDEX tags_owner_name ON tags(owner_user_id, name COLLATE NOCASE);

CREATE TABLE node_tags (
  node_id TEXT NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,
  tag_id  TEXT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
  PRIMARY KEY (node_id, tag_id)
);

CREATE INDEX node_tags_tag ON node_tags(tag_id);

CREATE TABLE password_reset_tokens (
  token_hash TEXT PRIMARY KEY,
  user_id    TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  expires_at INTEGER NOT NULL,
  created_at INTEGER NOT NULL
);

CREATE INDEX password_reset_tokens_user ON password_reset_tokens(user_id);

CREATE TABLE invites (
  id          TEXT PRIMARY KEY,
  token_hash  TEXT NOT NULL UNIQUE,
  email       TEXT,
  is_admin    INTEGER NOT NULL DEFAULT 0,
  quota_bytes INTEGER,
  created_by  TEXT REFERENCES users(id) ON DELETE SET NULL,
  created_at  INTEGER NOT NULL,
  expires_at  INTEGER NOT NULL,
  used_at     INTEGER,
  used_by     TEXT REFERENCES users(id) ON DELETE SET NULL
);

CREATE INDEX invites_pending ON invites(used_at, expires_at);

CREATE TABLE node_activity (
  id            INTEGER PRIMARY KEY AUTOINCREMENT,
  node_id       TEXT NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,
  parent_id     TEXT,
  actor_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  action        TEXT NOT NULL,
  details       TEXT NOT NULL DEFAULT '{}',
  created_at    INTEGER NOT NULL
);

CREATE INDEX node_activity_node ON node_activity(node_id, created_at);
CREATE INDEX node_activity_parent ON node_activity(parent_id, created_at);

CREATE TABLE notifications (
  id            TEXT PRIMARY KEY,
  user_id       TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  kind          TEXT NOT NULL,
  title         TEXT NOT NULL,
  body          TEXT NOT NULL DEFAULT '',
  link          TEXT,
  actor_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  read_at       INTEGER,
  created_at    INTEGER NOT NULL
);

CREATE INDEX notifications_user ON notifications(user_id, created_at);

CREATE TABLE ssh_keys (
  id           TEXT PRIMARY KEY,
  user_id      TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  name         TEXT NOT NULL,
  public_key   TEXT NOT NULL,
  fingerprint  TEXT NOT NULL UNIQUE,
  created_at   INTEGER NOT NULL,
  last_used_at INTEGER
);

CREATE INDEX ssh_keys_user ON ssh_keys(user_id);

CREATE TABLE app_passwords (
  id            TEXT PRIMARY KEY,
  user_id       TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  name          TEXT NOT NULL,
  password_hash TEXT NOT NULL,
  created_at    INTEGER NOT NULL,
  last_used_at  INTEGER
);

CREATE INDEX app_passwords_user ON app_passwords(user_id);

CREATE TABLE oidc_providers (
  id                      TEXT PRIMARY KEY,
  display_name            TEXT NOT NULL,
  issuer_url              TEXT NOT NULL,
  client_id               TEXT NOT NULL,
  client_secret_encrypted TEXT NOT NULL,
  auto_create_accounts    INTEGER NOT NULL DEFAULT 0,
  enabled                 INTEGER NOT NULL DEFAULT 1,
  created_at              INTEGER NOT NULL,
  updated_at              INTEGER NOT NULL
);

CREATE TABLE branding_assets (
  kind       TEXT PRIMARY KEY,
  mime       TEXT NOT NULL,
  bytes      BLOB NOT NULL,
  updated_at INTEGER NOT NULL
);

CREATE TABLE user_passkeys (
  id            TEXT PRIMARY KEY,
  user_id       TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  name          TEXT NOT NULL,
  credential_id TEXT NOT NULL UNIQUE,
  passkey_json  TEXT NOT NULL,
  created_at    INTEGER NOT NULL,
  last_used_at  INTEGER
);

CREATE INDEX user_passkeys_user ON user_passkeys(user_id);

CREATE TABLE node_opens (
  user_id   TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  node_id   TEXT NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,
  opened_at INTEGER NOT NULL,
  PRIMARY KEY (user_id, node_id)
) WITHOUT ROWID;

CREATE INDEX node_opens_recent ON node_opens(user_id, opened_at);
CREATE INDEX node_opens_node ON node_opens(node_id);

CREATE TABLE saved_searches (
  id         TEXT PRIMARY KEY,
  user_id    TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  name       TEXT NOT NULL,
  query      TEXT NOT NULL,
  created_at INTEGER NOT NULL
);

CREATE INDEX saved_searches_user ON saved_searches(user_id, created_at);

CREATE TABLE content_index (
  node_id    TEXT PRIMARY KEY REFERENCES nodes(id) ON DELETE CASCADE,
  version_id TEXT NOT NULL,
  status     TEXT NOT NULL,
  indexed_at INTEGER NOT NULL
);

CREATE VIRTUAL TABLE content_fts USING fts5(
  body,
  tokenize = 'trigram remove_diacritics 1'
);

CREATE TRIGGER content_fts_after_node_delete AFTER DELETE ON nodes BEGIN
  DELETE FROM content_fts WHERE rowid = old.rowid;
END;

CREATE VIRTUAL TABLE nodes_fts USING fts5(
  name,
  content = 'nodes',
  content_rowid = 'rowid',
  tokenize = 'trigram remove_diacritics 1'
);

CREATE TRIGGER nodes_fts_after_insert AFTER INSERT ON nodes BEGIN
  INSERT INTO nodes_fts (rowid, name) VALUES (new.rowid, new.name);
END;

CREATE TRIGGER nodes_fts_after_delete AFTER DELETE ON nodes BEGIN
  INSERT INTO nodes_fts (nodes_fts, rowid, name) VALUES ('delete', old.rowid, old.name);
END;

CREATE TRIGGER nodes_fts_after_rename AFTER UPDATE OF name ON nodes BEGIN
  INSERT INTO nodes_fts (nodes_fts, rowid, name) VALUES ('delete', old.rowid, old.name);
  INSERT INTO nodes_fts (rowid, name) VALUES (new.rowid, new.name);
END;

CREATE TABLE node_comments (
  id             TEXT PRIMARY KEY,
  node_id        TEXT NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,
  thread_id      TEXT REFERENCES node_comments(id) ON DELETE CASCADE,
  author_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  guest_name     TEXT,
  body           TEXT NOT NULL,
  anchor_from    INTEGER,
  anchor_to      INTEGER,
  quote          TEXT,
  suggestion     TEXT,
  created_at     INTEGER NOT NULL,
  edited_at      INTEGER,
  resolved_at    INTEGER,
  resolved_by    TEXT REFERENCES users(id) ON DELETE SET NULL
);

CREATE INDEX node_comments_node ON node_comments(node_id, created_at);
CREATE INDEX node_comments_thread ON node_comments(thread_id);

CREATE TABLE node_locks (
  node_id       TEXT PRIMARY KEY REFERENCES nodes(id) ON DELETE CASCADE,
  password_hash TEXT NOT NULL,
  created_by    TEXT REFERENCES users(id) ON DELETE SET NULL,
  created_at    INTEGER NOT NULL
);

CREATE TABLE node_unlocks (
  user_id    TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  node_id    TEXT NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,
  expires_at INTEGER NOT NULL,
  PRIMARY KEY (user_id, node_id)
);

CREATE TABLE encrypted_folders (
  node_id     TEXT PRIMARY KEY REFERENCES nodes(id) ON DELETE CASCADE,
  salt        TEXT NOT NULL,
  iterations  INTEGER NOT NULL,
  wrapped_key TEXT NOT NULL,
  created_at  INTEGER NOT NULL,
  updated_at  INTEGER NOT NULL
);
