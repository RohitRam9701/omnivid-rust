use serde::{Deserialize,Serialize};
use uuid::Uuid;

#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct LibraryEntry { pub id:Uuid,pub profile_id:Uuid,pub mode:String,pub entry_type:String,pub subject_id:Option<String>,pub payload:serde_json::Value,pub created_at:String }
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct SavedVideo { pub id:String,pub title:String,pub creator:String,pub url:String,pub platform_id:String,pub thumbnail:Option<String>,pub saved_at:String }
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Collection { pub id:Uuid,pub name:String,pub description:Option<String>,pub video_ids:Vec<String>,pub created_at:String }
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Playlist { pub id:Uuid,pub name:String,pub video_ids:Vec<String>,pub created_at:String }
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct VideoNote { pub id:Uuid,pub video_id:String,pub video_title:String,pub content:String,pub created_at:String }
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Bookmark { pub id:Uuid,pub video_id:String,pub video_title:String,pub category_ids:Vec<String>,pub created_at:String }
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct WatchHistoryEntry { pub id:Uuid,pub video_id:String,pub video_title:String,pub url:String,pub platform_id:String,pub creator:String,pub thumbnail:Option<String>,pub watched_at:String,pub progress_seconds:u64 }
