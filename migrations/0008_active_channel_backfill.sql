-- Ensure pre-existing profiles receive an active channel after the channel-selection table is introduced.
INSERT INTO profile_active_channels(profile_id, mode, channel_id)
SELECT DISTINCT ON (profile_id, mode) profile_id, mode, id
FROM channels
ORDER BY profile_id, mode, created_at, id
ON CONFLICT (profile_id, mode) DO NOTHING;
