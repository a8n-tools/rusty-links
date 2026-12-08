-- LINKS-95: per-user link from a standalone account to an a8n Tools account
-- (LINKS-15). One row per linked user; unlink deletes it, and deleting the user
-- takes it with them.
--
-- The tokens are stored as given: they are replayed to a8n Tools on refresh, so
-- they cannot be hashed like refresh_tokens.token_hash. Both are nullable so a
-- refresh rejected by the provider can clear them and keep the link visible as
-- "re-link needed".
CREATE TABLE IF NOT EXISTS user_a8n_links (
    user_id                 UUID        PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    a8n_user_id             UUID        NOT NULL,
    email                   TEXT        NOT NULL,
    refresh_token           TEXT,
    access_token            TEXT,
    access_token_expires_at TIMESTAMPTZ,
    has_member_access       BOOLEAN     NOT NULL DEFAULT FALSE,
    linked_at               TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_refreshed_at       TIMESTAMPTZ
);
