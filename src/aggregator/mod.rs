mod providers;mod search;mod types;pub mod adult;
pub use types::{FeedResponse,ProviderStatus,SourceStatus};
use crate::domain::media::MediaItem;
use reqwest::Client;
use serde::Deserialize;
use std::collections::{HashMap,HashSet};
#[derive(Clone,Deserialize,Default)]pub struct ProviderConfig{pub keys:HashMap<String,String>,pub disabled_providers:Vec<String>}
pub async fn run_search(c:&Client,q:&str,country:&str,platform:Option<&str>,cfg:&ProviderConfig)->FeedResponse{let q=q.trim();if q.len()<2||q.len()>100{return FeedResponse::error(country,"search",Some(q))}let(mut items,sources)=collect(providers::search_all(c,q,country,platform,cfg).await);search::rank(&mut items,q);items.truncate(200);FeedResponse::new(items,sources,country,"search",Some(q))}
pub async fn run_feed(c:&Client,filter:&str,country:&str,platform:Option<&str>,cfg:&ProviderConfig)->FeedResponse{if !["trending","latest","popular","shorts","live"].contains(&filter){return FeedResponse::error(country,filter,None)}let(lists,sources)=collect(providers::feed_all(c,filter,country,platform,cfg).await);FeedResponse::new(merge(lists,filter),sources,country,filter,None)}
fn collect(out:Vec<(SourceStatus,Vec<MediaItem>)>)->(Vec<MediaItem>,Vec<SourceStatus>){let mut all=vec![];let mut statuses=vec![];for(s,i)in out{all.extend(i);statuses.push(s)}(all,statuses)}
fn merge(items:Vec<MediaItem>,filter:&str)->Vec<MediaItem>{let mut seen=HashSet::new();let mut v:Vec<_>=items.into_iter().filter(|x|seen.insert(x.id.clone())).collect();match filter{"latest"=>v.sort_by(|a,b|b.published_at.cmp(&a.published_at)),"popular"=>v.sort_by_key(|x|std::cmp::Reverse(x.views.or(x.likes).unwrap_or(0))),_=>{}}v.truncate(200);v}
pub fn provider_status()->Vec<ProviderStatus>{providers::status()}
