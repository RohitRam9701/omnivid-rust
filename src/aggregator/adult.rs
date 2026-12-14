use crate::{catalog::adult_sites,domain::{adult::AdultSite,media::MediaItem}};
use super::types::{FeedResponse,ProviderStatus,SourceStatus};
use chrono::{Duration,Utc};
use futures::future::join_all;
use regex::Regex;
use reqwest::Client;
use std::sync::LazyLock;

pub fn provider_status()->Vec<ProviderStatus>{adult_sites::video_sites().into_iter().map(|site|ProviderStatus{id:site.id,name:site.name,configured:true,feeds:vec!["trending".into(),"latest".into(),"popular".into()],search:site.search_url.is_some(),required_env:vec![],optional_env:vec![],countries:serde_json::json!("all")}).collect()}
const PER_SITE:usize=30;
static TITLE:LazyLock<Regex>=LazyLock::new(||Regex::new(r#"(?i)title="([^"]{1,200})""#).unwrap());
static IMAGE:LazyLock<Regex>=LazyLock::new(||Regex::new(r#"(?i)(?:data-src|src)="(https?://[^"]+\.(?:jpg|jpeg|png|webp)(?:\?[^"]*)?)""#).unwrap());
static DURATION:LazyLock<Regex>=LazyLock::new(||Regex::new(r#"\b(\d{1,3}:\d{2}(?::\d{2})?)\b"#).unwrap());
static VIEWS:LazyLock<Regex>=LazyLock::new(||Regex::new(r#"(?i)([\d.,]+)\s*([KkMm]?)\s*(?:views|watches|watching|viewers)\b"#).unwrap());
static DATE_ISO:LazyLock<Regex>=LazyLock::new(||Regex::new(r#"\b(\d{4})[-/](\d{1,2})[-/](\d{1,2})\b"#).unwrap());
static DATE_RELATIVE:LazyLock<Regex>=LazyLock::new(||Regex::new(r#"(?i)\b(\d+)\s+(second|minute|hour|day|week|month|year)s?\s+ago\b"#).unwrap());

fn id_regex(template:&str)->Option<Regex>{
 let(before,after)=template.split_once("{id}")?;
 let path=if let Some((_,rest))=before.split_once("://"){rest.find('/').map(|i|&rest[i..]).unwrap_or("")}else{before};
 let pattern=format!(r#"(?i)(?:https?://[^/\s"'<>]+)?{}([\w-]+){}"#,regex::escape(path),regex::escape(after));
 Regex::new(&pattern).ok()
}
fn parse_runtime(value:&str)->Option<u64>{let mut total=0u64;let parts:Vec<_>=value.split(':').collect();if parts.is_empty()||parts.len()>3{return None}for p in parts{total=total.checked_mul(60)?.checked_add(p.parse::<u64>().ok()?)?;}Some(total)}
fn parse_count(value:&str)->Option<u64>{let m=VIEWS.captures(value)?;let n=m.get(1)?.as_str().replace(',',"").parse::<f64>().ok()?;let multiplier=m.get(2).map(|x|x.as_str().to_ascii_lowercase()).unwrap_or_default();let factor=match multiplier.as_str(){"k"=>1000.0,"m"=>1_000_000.0,_=>1.0};Some((n*factor).round() as u64)}
fn parse_published(window:&str)->Option<String>{
 if let Some(c)=DATE_ISO.captures(window){let y=c.get(1)?.as_str().parse::<i32>().ok()?;let m=c.get(2)?.as_str().parse::<u32>().ok()?;let d=c.get(3)?.as_str().parse::<u32>().ok()?;return chrono::NaiveDate::from_ymd_opt(y,m,d).and_then(|x|x.and_hms_opt(0,0,0)).map(|x|x.and_utc().to_rfc3339())}
 if let Some(c)=DATE_RELATIVE.captures(window){let n=c.get(1)?.as_str().parse::<i64>().ok()?;let unit=c.get(2)?.as_str().to_ascii_lowercase();let seconds=match unit.as_str(){"second"=>n,"minute"=>n*60,"hour"=>n*3600,"day"=>n*86400,"week"=>n*604800,"month"=>n*2_592_000,"year"=>n*31_536_000,_=>0};if seconds>0{return Some((Utc::now()-Duration::seconds(seconds)).to_rfc3339())}}
 None
}
fn decode_text(value:&str)->String{value.replace("&amp;","&").replace("&quot;","\"").replace("&#39;","'").replace("&lt;","<").replace("&gt;",">").replace("&#x27;","'")}
fn scrape_html(html:&str,site:&AdultSite,limit:usize)->Vec<MediaItem>{
 let Some(template)=site.watch_url.as_deref()else{return vec![]};let Some(re)=id_regex(template)else{return vec![]};let mut seen=std::collections::HashSet::new();let mut out=Vec::new();
 for cap in re.captures_iter(html){let Some(m)=cap.get(0)else{continue};let Some(id)=cap.get(1).map(|x|x.as_str())else{continue};if id.is_empty()||!seen.insert(id.to_string()){continue}
  let mut start=m.start().saturating_sub(600);let mut end=(m.start()+600).min(html.len());while start>0&&!html.is_char_boundary(start){start-=1;}while end<html.len()&&!html.is_char_boundary(end){end+=1;}let window=&html[start..end];
  let title=TITLE.captures(window).and_then(|c|c.get(1)).map(|x|decode_text(x.as_str().trim()));
  let thumbnail=IMAGE.captures(window).and_then(|c|c.get(1)).map(|x|x.as_str().to_owned());
  let duration_seconds=DURATION.captures(window).and_then(|c|c.get(1)).and_then(|x|parse_runtime(x.as_str()));
  let views=VIEWS.captures(window).and_then(|c|parse_count(c.get(0)?.as_str()));
  let published_at=parse_published(window);let is_live=site.kind=="live";
  let mut item=MediaItem::new(&site.id,id,title.clone().unwrap_or_else(||format!("{} video",site.name)),site.name.clone(),template.replace("{id}",id));
  item.embed_url=site.embed_url.as_ref().map(|x|x.replace("{id}",id));item.thumbnail=thumbnail;item.description=title.map(|t|format!("{t} — from {}",site.name));item.tags=if site.categories.is_empty(){None}else{Some(site.categories.clone())};item.duration_seconds=duration_seconds;item.views=views;item.published_at=published_at;item.is_live=is_live;item.kind=if is_live{"live".into()}else{"long".into()};out.push(item);if out.len()>=limit{break}
 }
 out
}
async fn scrape_site(client:&Client,site:AdultSite,query:Option<String>)->Result<Vec<MediaItem>,String>{
 let page=if let Some(q)=query{let template=site.search_url.as_deref().ok_or("Site does not expose a search URL")?;template.replace("{q}",&urlencoding::encode(&q))}else{site.url.clone()};
 let response=client.get(&page).header("User-Agent","Mozilla/5.0 (compatible; OmniVid/1.0; +https://github.com/RohitRam9701/omnivid-rust)").header("Accept","text/html,application/xhtml+xml").timeout(std::time::Duration::from_secs(8)).send().await.map_err(|e|e.to_string())?;
 if !response.status().is_success(){return Err(format!("HTTP {}",response.status()))}
 let html=response.text().await.map_err(|e|e.to_string())?;Ok(scrape_html(&html,&site,PER_SITE))
}
async fn collect(client:&Client,query:Option<String>)->(Vec<MediaItem>,Vec<SourceStatus>){
 let sites=adult_sites::video_sites();
 let tasks=sites.into_iter().map(|site|{
  let c=client.clone();let q=query.clone();
  async move{
   let id=site.id.clone();let name=site.name.clone();
   match scrape_site(&c,site,q).await{
    Ok(items)=>{let count=items.len();(SourceStatus{platform_id:id,name,state:if count>0{"ok".into()}else{"empty".into()},count,message:None},items)},
    Err(e)=>(SourceStatus{platform_id:id,name,state:"error".into(),count:0,message:Some(e)},vec![])
   }
  }
 });
 let mut lists=Vec::new();let mut sources=Vec::new();
 for(status,found)in join_all(tasks).await{sources.push(status);lists.push(found);}
 let longest=lists.iter().map(Vec::len).max().unwrap_or(0);let mut items=Vec::new();
 for index in 0..longest{for list in &lists{if let Some(item)=list.get(index){items.push(item.clone());}}}
 (items,sources)
}
pub async fn run_search(client:&Client,query:&str,country:&str)->FeedResponse{
 let q=query.trim();if q.len()<2||q.len()>100{return FeedResponse::error(country,"adult-search",Some(q))}
 let(mut items,sources)=collect(client,Some(q.to_string())).await;
 let mut seen=std::collections::HashSet::new();items.retain(|item|seen.insert(item.id.clone()));
 super::search::rank(&mut items,q);items.truncate(200);
 FeedResponse::new(items,sources,country,"adult-search",Some(q))
}
pub async fn run_feed(client:&Client,filter:&str,country:&str)->FeedResponse{
 if !["trending","latest","popular"].contains(&filter){return FeedResponse::error(country,filter,None)}
 let(mut items,sources)=collect(client,None).await;
 let mut seen=std::collections::HashSet::new();items.retain(|item|seen.insert(item.id.clone()));
 if filter=="latest"{items.sort_by(|a,b|b.published_at.cmp(&a.published_at));}
 else if filter=="popular"{items.sort_by_key(|item|std::cmp::Reverse(item.views.or(item.likes).unwrap_or(0)));}
 items.truncate(200);FeedResponse::new(items,sources,country,filter,None)
}

#[cfg(test)]mod tests{use super::*;#[test]fn matches_source_watch_url_template(){let r=id_regex("https://www.pornhub.com/view_video.php?viewkey={id}").unwrap();let c=r.captures("https://www.pornhub.com/view_video.php?viewkey=abc123").unwrap();assert_eq!(&c[1],"abc123");}#[test]fn parses_runtime(){assert_eq!(parse_runtime("1:02:03"),Some(3723));}#[test]fn parses_compact_views(){assert_eq!(parse_count("1.2M views"),Some(1_200_000));}#[test]fn scrapes_video_metadata(){let site=AdultSite{id:"example".into(),name:"Example".into(),url:"https://example.test".into(),categories:vec!["video-platforms".into()],kind:"video".into(),search_url:Some("https://example.test/search?q={q}".into()),watch_url:Some("https://example.test/watch/{id}".into()),embed_url:Some("https://example.test/embed/{id}".into()),thumb_pattern:None};let html=r#"<a href="https://example.test/watch/vid123" title="Test clip"><img src="https://example.test/thumb.jpg"></a>"#;let items=scrape_html(html,&site,30);assert_eq!(items.len(),1);assert_eq!(items[0].title,"Test clip");assert_eq!(items[0].embed_url.as_deref(),Some("https://example.test/embed/vid123"));}}

#[cfg(test)]mod status_tests{use super::*;#[test]fn adult_status_contains_only_scraper_video_sites(){let p=provider_status();assert_eq!(p.len(),11);assert!(p.iter().all(|x|x.required_env.is_empty()&&x.feeds.contains(&"trending".to_string())));}}
