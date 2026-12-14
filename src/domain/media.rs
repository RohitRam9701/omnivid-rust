use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all="camelCase")]
pub struct MediaItem {
    pub id:String,
    pub platform_id:String,
    pub title:String,
    pub creator:String,
    pub url:String,
    #[serde(skip_serializing_if="Option::is_none")] pub thumbnail:Option<String>,
    #[serde(skip_serializing_if="Option::is_none")] pub embed_url:Option<String>,
    #[serde(skip_serializing_if="Option::is_none")] pub description:Option<String>,
    #[serde(skip_serializing_if="Option::is_none")] pub tags:Option<Vec<String>>,
    #[serde(skip_serializing_if="Option::is_none")] pub duration_seconds:Option<u64>,
    #[serde(skip_serializing_if="Option::is_none")] pub views:Option<u64>,
    #[serde(skip_serializing_if="Option::is_none")] pub likes:Option<u64>,
    #[serde(skip_serializing_if="Option::is_none")] pub viewers:Option<u64>,
    #[serde(skip_serializing_if="Option::is_none")] pub published_at:Option<String>,
    pub is_live:bool,
    pub kind:String,
    #[serde(skip_serializing_if="Option::is_none")] pub note:Option<String>,
}
impl MediaItem {
    pub fn new(platform:&str,id:&str,title:String,creator:String,url:String)->Self {
        Self{id:format!("{platform}:{id}"),platform_id:platform.into(),title,creator,url,thumbnail:None,embed_url:None,description:None,tags:None,duration_seconds:None,views:None,likes:None,viewers:None,published_at:None,is_live:false,kind:"long".into(),note:None}
    }
}
