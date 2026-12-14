use crate::domain::media::MediaItem;
use serde::Serialize;
use chrono::Utc;
#[derive(Clone,Debug,Serialize)]
#[serde(rename_all="camelCase")]
pub struct SourceStatus{pub platform_id:String,pub name:String,pub state:String,pub count:usize,#[serde(skip_serializing_if="Option::is_none")]pub message:Option<String>}
#[derive(Clone,Debug,Serialize)]
#[serde(rename_all="camelCase")]
pub struct ProviderStatus{pub id:String,pub name:String,pub configured:bool,pub feeds:Vec<String>,pub search:bool,pub required_env:Vec<String>,pub optional_env:Vec<String>,pub countries:serde_json::Value}
#[derive(Clone,Debug,Serialize)]
#[serde(rename_all="camelCase")]
pub struct FeedResponse{pub items:Vec<MediaItem>,pub sources:Vec<SourceStatus>,pub country:String,pub filter:String,#[serde(skip_serializing_if="Option::is_none")]pub query:Option<String>,pub fetched_at:String,#[serde(skip_serializing_if="Option::is_none")]pub error:Option<String>}
impl FeedResponse{
 pub fn new(items:Vec<MediaItem>,sources:Vec<SourceStatus>,country:&str,filter:&str,query:Option<&str>)->Self{Self{items,sources,country:country.into(),filter:filter.into(),query:query.map(str::to_owned),fetched_at:Utc::now().to_rfc3339(),error:None}}
 pub fn error(country:&str,filter:&str,query:Option<&str>)->Self{Self{items:vec![],sources:vec![],country:country.into(),filter:filter.into(),query:query.map(str::to_owned),fetched_at:Utc::now().to_rfc3339(),error:Some("Search requires 2 to 100 characters, or an unsupported feed filter was supplied.".into())}}
}
