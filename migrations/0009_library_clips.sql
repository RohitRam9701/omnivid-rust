-- Clips are profile-library entries with validated source metadata and time ranges.
ALTER TABLE library_entries DROP CONSTRAINT IF EXISTS library_entries_entry_type_check;
ALTER TABLE library_entries ADD CONSTRAINT library_entries_entry_type_check CHECK (entry_type IN ('saved','liked','collection','playlist','clip','note','bookmark','watch_history','search_history','followed_platform','recommendation','membership'));
