CREATE TABLE IF NOT EXISTS profile_pin_attempts (
  profile_id UUID NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
  session_token_hash BYTEA NOT NULL,
  failed_attempts SMALLINT NOT NULL DEFAULT 0,
  locked_until TIMESTAMPTZ,
  PRIMARY KEY(profile_id, session_token_hash)
);
