ALTER TABLE profiles ADD COLUMN IF NOT EXISTS is_owner BOOLEAN NOT NULL DEFAULT false;
UPDATE profiles p SET is_owner=true
WHERE p.id=(SELECT p2.id FROM profiles p2 WHERE p2.account_id=p.account_id ORDER BY p2.sort_order,p2.created_at LIMIT 1)
AND NOT EXISTS (SELECT 1 FROM profiles p3 WHERE p3.account_id=p.account_id AND p3.is_owner);
CREATE UNIQUE INDEX IF NOT EXISTS profiles_one_owner_per_account ON profiles(account_id) WHERE is_owner;
