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
  access TEXT NOT NULL DEFAULT 'link' CHECK (access IN ('link','api')),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS profile_custom_platforms_profile_idx ON profile_custom_platforms(profile_id);
