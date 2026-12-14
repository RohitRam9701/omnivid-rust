CREATE TABLE IF NOT EXISTS adult_mode_unlocks (
  profile_id UUID NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
  account_id UUID NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  session_token_hash BYTEA NOT NULL,
  unlocked_until TIMESTAMPTZ NOT NULL,
  PRIMARY KEY(profile_id, session_token_hash)
);
CREATE INDEX IF NOT EXISTS adult_mode_unlocks_expiry_idx ON adult_mode_unlocks(unlocked_until);
