-- Supporting tables used by the profile, channel, custom-platform and Adult Mode APIs.
-- These are separated from the initial domain schema so existing development databases
-- can be upgraded safely through SQLx migrations.

CREATE TABLE IF NOT EXISTS profile_unlocks (
  profile_id UUID NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
  account_id UUID NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  session_token_hash BYTEA NOT NULL,
  unlocked_until TIMESTAMPTZ NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  PRIMARY KEY (profile_id, session_token_hash)
);
CREATE INDEX IF NOT EXISTS profile_unlocks_expiry_idx
  ON profile_unlocks(unlocked_until);

CREATE TABLE IF NOT EXISTS profile_pin_attempts (
  profile_id UUID NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
  session_token_hash BYTEA NOT NULL,
  failed_attempts SMALLINT NOT NULL DEFAULT 0 CHECK (failed_attempts >= 0),
  locked_until TIMESTAMPTZ,
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  PRIMARY KEY (profile_id, session_token_hash)
);

CREATE TABLE IF NOT EXISTS adult_mode_unlocks (
  profile_id UUID NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
  account_id UUID NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  session_token_hash BYTEA NOT NULL,
  unlocked_until TIMESTAMPTZ NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  PRIMARY KEY (profile_id, session_token_hash)
);
CREATE INDEX IF NOT EXISTS adult_mode_unlocks_expiry_idx
  ON adult_mode_unlocks(unlocked_until);

CREATE TABLE IF NOT EXISTS profile_active_channels (
  profile_id UUID NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
  mode TEXT NOT NULL CHECK (mode IN ('normal', 'adult')),
  channel_id UUID NOT NULL REFERENCES channels(id) ON DELETE CASCADE,
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  PRIMARY KEY (profile_id, mode)
);
INSERT INTO profile_active_channels(profile_id, mode, channel_id)
SELECT DISTINCT ON (profile_id, mode) profile_id, mode, id
FROM channels
ORDER BY profile_id, mode, created_at, id
ON CONFLICT (profile_id, mode) DO NOTHING;

CREATE TABLE IF NOT EXISTS profile_custom_platforms (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  profile_id UUID NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  url TEXT NOT NULL,
  icon TEXT,
  color TEXT,
  categories JSONB NOT NULL DEFAULT '[]'::jsonb,
  country TEXT,
  region TEXT,
  access TEXT NOT NULL DEFAULT 'link' CHECK (access IN ('link', 'api')),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS profile_custom_platforms_profile_idx
  ON profile_custom_platforms(profile_id, created_at);
