mod providers;mod search;mod types;pub mod adult;
pub use types::{FeedResponse,ProviderStatus,SourceStatus};
use crate::domain::media::MediaItem;
use reqwest::Client;
use serde::Deserialize;
use std::collections::{HashMap,HashSet};
#[derive(Clone,Deserialize,Default)]pub struct ProviderConfig{pub keys:HashMap<String,String>,pub disabled_providers:Vec<String>}

pub async fn run_search(c:&Client,q:&str,country:&str,platform:Option<&str>,cfg:&ProviderConfig)->FeedResponse{
 let q=q.trim();
 if q.len()<2||q.len()>100{return FeedResponse::error(country,"search",Some(q))}
 let(lists,sources)=collect(providers::search_all(c,q,country,platform,cfg).await);
 let mut items=merge(lists,"search");
 search::rank(&mut items,q);items.truncate(200);
 FeedResponse::new(items,sources,country,"search",Some(q))
}
pub async fn run_feed(c:&Client,filter:&str,country:&str,platform:Option<&str>,cfg:&ProviderConfig)->FeedResponse{
 if !["trending","latest","popular","shorts","live"].contains(&filter){return FeedResponse::error(country,filter,None)}
 let(lists,sources)=collect(providers::feed_all(c,filter,country,platform,cfg).await);
 FeedResponse::new(merge(lists,filter),sources,country,filter,None)
}
fn collect(out:Vec<(SourceStatus,Vec<MediaItem>)>)->(Vec<Vec<MediaItem>>,Vec<SourceStatus>){
 let mut lists=Vec::new();let mut statuses=Vec::new();
 for(status,items)in out{lists.push(items);statuses.push(status);}
 (lists,statuses)
}
fn merge(lists:Vec<Vec<MediaItem>>,filter:&str)->Vec<MediaItem>{
 let mut combined=if filter=="latest"||filter=="popular"{
  let mut items:Vec<MediaItem>=lists.into_iter().flatten().collect();
  if filter=="latest"{items.sort_by(|a,b|b.published_at.cmp(&a.published_at));}
  else{items.sort_by_key(|item|std::cmp::Reverse(item.views.or(item.likes).unwrap_or(0)));}
  items
 }else{
  let longest=lists.iter().map(Vec::len).max().unwrap_or(0);let mut items=Vec::new();
  for index in 0..longest{for list in &lists{if let Some(item)=list.get(index){items.push(item.clone());}}}
  items
 };
 let mut seen=HashSet::new();
 combined.retain(|item|seen.insert((item.platform_id.clone(),item.id.clone())));
 combined.truncate(200);combined
}
pub fn provider_status()->Vec<ProviderStatus>{providers::status()}

#[cfg(test)]
mod merge_tests{
 use super::*;
 fn item(platform:&str,id:&str,title:&str,published:Option<&str>,views:Option<u64>)->MediaItem{
  let mut value=MediaItem::new(platform,id,title.to_string(),"Creator".to_string(),format!("https://example.test/{id}"));
  value.published_at=published.map(str::to_owned);value.views=views;value
 }
 #[test]
 fn trending_interleaves_provider_results(){
  let lists=vec![vec![item("a","1","A1",None,None),item("a","2","A2",None,None)],vec![item("b","1","B1",None,None),item("b","2","B2",None,None)]];
  let merged=merge(lists,"trending");
  assert_eq!(merged.iter().map(|x|x.title.as_str()).collect::<Vec<_>>(),vec!["A1","B1","A2","B2"]);
 }
 #[test]
 fn latest_sorts_by_publication_time(){
  let lists=vec![vec![item("a","1","Older",Some("2025-01-01T00:00:00Z"),None)],vec![item("b","1","Newer",Some("2026-01-01T00:00:00Z"),None)]];
  let merged=merge(lists,"latest");assert_eq!(merged[0].title,"Newer");
 }
 #[test]
 fn popular_sorts_by_views_then_likes(){
  let lists=vec![vec![item("a","1","Low",None,Some(10))],vec![item("b","1","High",None,Some(100))]];
  let merged=merge(lists,"popular");assert_eq!(merged[0].title,"High");
 }
 #[test]
 fn removes_duplicate_ids_from_the_same_provider(){
  let lists=vec![vec![item("a","same","First",None,None)],vec![item("a","same","Duplicate",None,None)]];
  let merged=merge(lists,"trending");assert_eq!(merged.len(),1);
 }
 #[test]
 fn preserves_matching_ids_from_different_providers(){
  let lists=vec![vec![item("youtube","123","YouTube video",None,None)],vec![item("dailymotion","123","Dailymotion video",None,None)]];
  let merged=merge(lists,"trending");
  assert_eq!(merged.len(),2);
  assert_eq!(merged.iter().map(|x|x.title.as_str()).collect::<Vec<_>>(),vec!["YouTube video","Dailymotion video"]);
 }
}
