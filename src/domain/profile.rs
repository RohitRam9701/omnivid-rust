use serde::{Deserialize,Serialize};
use uuid::Uuid;

#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Account { pub id:Uuid, pub email:String, pub profiles:Vec<Profile> }

#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Profile {
    pub id:Uuid,
    pub name:String,
    pub avatar:String,
    pub is_child:bool,
    pub language:String,
    pub sort_order:i32,
    pub sections:Vec<CustomSection>,
    pub channels:Vec<Channel>,
    pub provider_settings:Vec<ProviderSettingSummary>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct CustomSection { pub id:Uuid,pub name:String,pub icon:String,pub description:Option<String>,pub tags:Vec<String>,pub category_ids:Vec<String>,pub video_urls:Vec<StoredVideoUrl>,pub sort_order:i32 }
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct StoredVideoUrl { pub id:Uuid,pub url:String,pub title:String,pub thumbnail:Option<String>,pub platform:Option<String>,pub creator:Option<String>,pub description:Option<String>,pub tags:Vec<String> }
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Channel { pub id:Uuid,pub name:String,pub avatar:Option<String>,pub mode:String }
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct ProviderSettingSummary { pub provider_id:String,pub disabled:bool,pub configured:bool }
