CREATE TABLE IF NOT EXISTS profile_active_channels (
  profile_id UUID NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
  mode TEXT NOT NULL CHECK (mode IN ('normal','adult')),
  channel_id UUID NOT NULL REFERENCES channels(id) ON DELETE CASCADE,
  PRIMARY KEY(profile_id, mode)
);
