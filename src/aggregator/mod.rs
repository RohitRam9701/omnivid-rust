mod providers;
mod search;
mod types;
pub use types::{FeedResponse,ProviderStatus,SourceStatus};
use crate::domain::media::MediaItem;
use serde::Deserialize;
use std::collections::{HashMap,HashSet};
use reqwest::Client;

#[derive(Deserialize,Default)]
pub struct ProviderConfig { pub keys:HashMap<String,String>, pub disabled_providers:Vec<String> }

pub async fn run_search(client:&Client,query:&str,country:&str,platform:Option<&str>,config:&ProviderConfig)->FeedResponse {
    let q=query.trim();
    if q.len()<2 || q.len()>100 { return FeedResponse::error(country,"search",Some(q)); }
    let outcomes=providers::search_all(client,q,country,platform,config).await;
    let (mut items,sources)=collect(outcomes);
    search::rank(&mut items,q);
    FeedResponse::new(items,sources,country,"search",Some(q))
}
pub async fn run_feed(client:&Client,filter:&str,country:&str,platform:Option<&str>,config:&ProviderConfig)->FeedResponse {
    if !["trending","latest","popular","shorts","live"].contains(&filter) {return FeedResponse::error(country,filter,None);}
    let outcomes=providers::feed_all(client,filter,country,platform,config).await;
    let (lists,sources)=collect(outcomes);
    let items=merge(lists,filter);
    FeedResponse::new(items,sources,country,filter,None)
}
fn collect(outcomes:Vec<(SourceStatus,Vec<MediaItem>)>)->(Vec<MediaItem>,Vec<SourceStatus>){
    let mut all=Vec::new();let mut statuses=Vec::new();
    for (status,items) in outcomes {all.extend(items);statuses.push(status);}
    (all,statuses)
}
fn merge(items:Vec<MediaItem>,filter:&str)->Vec<MediaItem>{
    let mut unique=HashSet::new();let mut result:Vec<_>=items.into_iter().filter(|x|unique.insert(x.id.clone())).collect();
    match filter {"latest"=>result.sort_by(|a,b|b.published_at.cmp(&a.published_at)),"popular"=>result.sort_by_key(|x|std::cmp::Reverse(x.views.or(x.likes).unwrap_or(0))),_=>{}}
    result.truncate(200);result
}
pub fn provider_status()->Vec<ProviderStatus>{providers::status()}
