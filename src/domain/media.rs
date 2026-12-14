use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaItem {
    pub provider_id: String,
    pub id: String,
    pub title: String,
    pub url: String,
    pub embed_url: Option<String>,
    pub thumbnail_url: Option<String>,
    pub creator: Option<String>,
    pub description: Option<String>,
    pub tags: Vec<String>,
    pub duration_seconds: Option<u64>,
    pub published_at: Option<String>,
}

impl MediaItem {
    pub fn dedup_key(&self) -> String { format!("{}:{}", self.provider_id, self.id) }
}
