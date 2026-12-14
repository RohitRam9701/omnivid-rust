use super::{ProviderConfig,types::SourceStatus};
use crate::domain::media::MediaItem;
use reqwest::{Client,Url};
use serde_json::Value;
use std::time::Duration;

const PROVIDERS:&[(&str,&str,&[&str],&[&str])]=&[
 ("youtube","YouTube",&["trending","latest","popular","shorts","live"],&["YOUTUBE_API_KEY"]),
 ("dailymotion","Dailymotion",&["trending","latest","popular"],&[]),
 ("peertube","PeerTube",&["trending","latest","popular"],&[]),
 ("vimeo","Vimeo",&[],&["VIMEO_ACCESS_TOKEN"]),
 ("internet-archive","Internet Archive",&["trending","latest","popular"],&[]),
 ("twitch","Twitch",&["live"],&["TWITCH_CLIENT_ID","TWITCH_CLIENT_SECRET"]),
 ("reddit-video","Reddit",&["trending","latest","popular"],&[]),
 ("odysee","Odysee",&["trending","latest","popular"],&[]),
 ("bilibili","Bilibili",&["trending"],&[]),
 ("niconico","Niconico",&["trending","latest","popular"],&[]),
 ("tiktok","TikTok",&["trending","shorts"],&[]),
 ("instagram-reels","Instagram Reels",&["trending","shorts"],&[]),
 ("x-video","X",&["latest"],&["X_BEARER_TOKEN"]),
];
pub fn status()->Vec<super::types::ProviderStatus>{PROVIDERS.iter().map(|(id,name,feeds,keys)|super::types::ProviderStatus{id:(*id).into(),name:(*name).into(),configured:keys.is_empty()||keys.iter().all(|k|std::env::var(k).is_ok()),feeds:feeds.iter().map(|s|s.to_string()).collect(),search:["youtube","dailymotion","peertube","vimeo","internet-archive","reddit-video","bilibili","odysee","niconico","tiktok","instagram-reels","x-video"].contains(id),required_env:keys.iter().map(|s|s.to_string()).collect()}).collect()}
pub async fn search_all(c:&Client,q:&str,country:&str,platform:Option<&str>,cfg:&ProviderConfig)->Vec<(SourceStatus,Vec<MediaItem>)>{
 let mut jobs=Vec::new();for (id,name,_,keys) in PROVIDERS {if !["youtube","dailymotion","peertube","vimeo","internet-archive","reddit-video","bilibili"].contains(id){continue;}if platform.is_some_and(|p|p!=*id)||cfg.disabled_providers.iter().any(|x|x==id){continue;}let id=id.to_string();let name=name.to_string();let keys=keys.to_vec();let q=q.to_string();let country=country.to_string();let client=c.clone();let cfg=cfg.clone();jobs.push(async move{let work=search_provider(&client,&id,&q,&country,&cfg);run_one(&id,&name,&keys,&cfg,work).await});}
 futures::future::join_all(jobs).await
}
pub async fn feed_all(c:&Client,filter:&str,country:&str,platform:Option<&str>,cfg:&ProviderConfig)->Vec<(SourceStatus,Vec<MediaItem>)>{
 let mut jobs=Vec::new();for (id,name,feeds,keys) in PROVIDERS {if !feeds.contains(&filter)||platform.is_some_and(|p|p!=*id)||cfg.disabled_providers.iter().any(|x|x==id){continue;}let id=id.to_string();let name=name.to_string();let keys=keys.to_vec();let filter=filter.to_string();let country=country.to_string();let client=c.clone();let cfg=cfg.clone();jobs.push(async move{let work=feed_provider(&client,&id,&filter,&country,&cfg);run_one(&id,&name,&keys,&cfg,work).await});}
 futures::future::join_all(jobs).await
}
async fn run_one<Fut>(id:&str,name:&str,required:&[&str],cfg:&ProviderConfig,work:Fut)->(SourceStatus,Vec<MediaItem>)where Fut:std::future::Future<Output=Result<Vec<MediaItem>,String>>{
 let missing:Vec<_>=required.iter().filter(|k|!cfg.keys.get(**k).map(|v|!v.is_empty()).unwrap_or_else(||std::env::var(**k).map(|v|!v.is_empty()).unwrap_or(false))).copied().collect();
 if !missing.is_empty(){return(SourceStatus{platform_id:id.into(),name:name.into(),state:"no-key".into(),count:0,message:Some(format!("Configure {}",missing.join(", ")))},vec![]);}
 match tokio::time::timeout(Duration::from_secs(9),work).await {Ok(Ok(items))=>{let count=items.len();(SourceStatus{platform_id:id.into(),name:name.into(),state:if count>0{"ok"}else{"empty"}.into(),count,message:None},items)},Ok(Err(e))=>(SourceStatus{platform_id:id.into(),name:name.into(),state:"error".into(),count:0,message:Some(e)},vec![]),Err(_)=>(SourceStatus{platform_id:id.into(),name:name.into(),state:"error".into(),count:0,message:Some("Timed out".into())},vec![])}
}
async fn get(c:&Client,url:&str,headers:&[(&str,String)])->Result<Value,String>{let mut r=c.get(url);for(k,v)in headers{r=r.header(*k,v);}let res=r.send().await.map_err(|e|e.to_string())?;if !res.status().is_success(){return Err(format!("HTTP {}",res.status()));}res.json().await.map_err(|e|e.to_string())}
fn s(v:&Value,k:&str)->String{v.get(k).and_then(Value::as_str).unwrap_or("").to_string()}
fn n(v:&Value,k:&str)->Option<u64>{v.get(k).and_then(|x|x.as_u64().or_else(||x.as_str().and_then(|s|s.parse().ok())))}
fn item(platform:&str,id:String,title:String,creator:String,url:String)->MediaItem{MediaItem::new(platform,&id,if title.is_empty(){"Untitled video".into()}else{title},if creator.is_empty(){platform.into()}else{creator},url)}
fn kind(duration:Option<u64>,live:bool)->String{if live{"live".into()}else if duration.is_some_and(|d|d<=60){"short".into()}else{"long".into()}}
fn search_url(base:&str,params:&[(&str,String)])->String{let mut u=Url::parse(base).expect("provider URL");for(k,v)in params{if !v.is_empty(){u.query_pairs_mut().append_pair(k,v);}}u.to_string()}
async fn search_provider(c:&Client,id:&str,q:&str,country:&str,cfg:&ProviderConfig)->Result<Vec<MediaItem>,String>{
 match id {
 "youtube"=>{let key=key(cfg,"YOUTUBE_API_KEY")?;let url=search_url("https://www.googleapis.com/youtube/v3/search",&[("part","snippet".into()),("type","video".into()),("maxResults","25".into()),("q",q.into()),("regionCode",if country=="WORLD"{String::new()}else{country.into()}),("key",key.clone())]);let data=get(c,&url,&[]).await?;let ids:Vec<_>=data["items"].as_array().into_iter().flatten().filter_map(|x|x["id"]["videoId"].as_str()).collect();let mut out=Vec::new();for chunk in ids.chunks(50){let url=search_url("https://www.googleapis.com/youtube/v3/videos",&[("part","snippet,statistics,contentDetails".into()),("id",chunk.join(",")),("key",key.clone())]);let d=get(c,&url,&[]).await?;for v in d["items"].as_array().into_iter().flatten(){let vid=s(v,"id");let sn=&v["snippet"];let mut m=item(id,vid.clone(),s(sn,"title"),s(sn,"channelTitle"),format!("https://youtube.com/watch?v={vid}"));m.embed_url=Some(format!("https://youtube.com/embed/{vid}"));m.thumbnail=sn["thumbnails"]["high"]["url"].as_str().or(sn["thumbnails"]["medium"]["url"].as_str()).map(str::to_owned);m.description=Some(s(sn,"description"));m.views=n(&v["statistics"],"viewCount");m.likes=n(&v["statistics"],"likeCount");m.published_at=Some(s(sn,"publishedAt"));m.duration_seconds=parse_iso_duration(v["contentDetails"]["duration"].as_str().unwrap_or(""));m.kind=kind(m.duration_seconds,false);out.push(m);}}Ok(out)}
 "bilibili"=>bilibili_search(c,q).await,
 "dailymotion"=>{let url=search_url("https://api.dailymotion.com/videos",&[("search",q.into()),("country",if country=="WORLD"{String::new()}else{country.into()}),("limit","30".into()),("fields","id,title,description,owner.screenname,thumbnail_480_url,duration,views_total,likes_total,created_time".into())]);let d=get(c,&url,&[]).await?;Ok(d["list"].as_array().into_iter().flatten().map(|v|{let idv=s(v,"id");let mut m=item(id,idv.clone(),s(v,"title"),s(v,"owner.screenname"),format!("https://dailymotion.com/video/{idv}"));m.embed_url=Some(format!("https://www.dailymotion.com/embed/video/{idv}"));m.thumbnail=Some(s(v,"thumbnail_480_url"));m.description=Some(s(v,"description"));m.duration_seconds=n(v,"duration");m.views=n(v,"views_total");m.likes=n(v,"likes_total");m.kind=kind(m.duration_seconds,false);m}).collect())}
 "reddit-video"=>{let url=search_url("https://www.reddit.com/search.json",&[("q",format!("{q} is_video:true")),("type","link".into()),("limit","50".into()),("raw_json","1".into())]);let d=get(c,&url,&[("User-Agent","OmniVid/0.2 by OmniVidAggregator".into())]).await?;Ok(d["data"]["children"].as_array().into_iter().flatten().filter_map(|x|{let p=&x["data"];if p["over_18"].as_bool().unwrap_or(false)||!p["is_video"].as_bool().unwrap_or(false){return None;}let idv=s(p,"id");let permalink=s(p,"permalink");let mut m=item(id,idv.clone(),s(p,"title"),s(p,"subreddit_name_prefixed"),format!("https://reddit.com{permalink}"));m.thumbnail=p["preview"]["images"][0]["source"]["url"].as_str().map(|s|s.replace("&amp;","&"));m.note=Some("Reddit-hosted videos may not permit third-party embedding; open on Reddit when playback is blocked.".into());m.views=n(p,"score");m.kind="long".into();Some(m)}).collect())}
 "peertube"=>{let mut out=Vec::new();for host in ["framatube.org","peertube.tv","tube.tchncs.de","video.blender.org"]{let url=search_url(&format!("https://{host}/api/v1/search/videos"),&[("search",q.into()),("count","12".into()),("sort","-match".into()),("languageOneOf[]",language(country).into())]);if let Ok(d)=get(c,&url,&[]).await{for v in d["data"].as_array().into_iter().flatten(){let idv=s(v,"uuid");let page=s(v,"url");let mut m=item(id,idv.clone(),s(v,"name"),s(&v["channel"],"displayName"),page.clone());m.thumbnail=v["thumbnailPath"].as_str().map(|p|format!("https://{host}{p}"));m.embed_url=v["embedPath"].as_str().map(|p|format!("https://{host}{p}"));m.duration_seconds=n(v,"duration");m.views=n(v,"views");m.likes=n(v,"likes");m.description=Some(s(v,"description"));m.kind=kind(m.duration_seconds,v["isLive"].as_bool().unwrap_or(false));m.is_live=v["isLive"].as_bool().unwrap_or(false);out.push(m);}}}Ok(out)}
 "internet-archive"=>{let url=search_url("https://archive.org/advancedsearch.php",&[("q",format!("({q}) AND mediatype:movies")),("fl[]","identifier,title,creator,description,date".into()),("rows","30".into()),("page","1".into()),("output","json".into())]);let d=get(c,&url,&[]).await?;Ok(d["response"]["docs"].as_array().into_iter().flatten().map(|v|{let idv=s(v,"identifier");let mut m=item(id,idv.clone(),s(v,"title"),s(v,"creator"),format!("https://archive.org/details/{idv}"));m.embed_url=Some(format!("https://archive.org/embed/{idv}"));m.description=Some(s(v,"description"));m.published_at=Some(s(v,"date"));m}).collect())}
 "vimeo"=>{let token=key(cfg,"VIMEO_ACCESS_TOKEN")?;let url=search_url("https://api.vimeo.com/videos",&[("query",q.into()),("per_page","30".into())]);let d=get(c,&url,&[("Authorization",format!("Bearer {token}")),("Accept","application/vnd.vimeo.*+json;version=3.4".into())]).await?;Ok(d["data"].as_array().into_iter().flatten().map(|v|{let uri=s(v,"uri");let idv=uri.rsplit('/').next().unwrap_or("").to_string();let mut m=item(id,idv.clone(),s(v,"name"),s(&v["user"],"name"),s(v,"link"));m.embed_url=Some(format!("https://player.vimeo.com/video/{idv}"));m.duration_seconds=n(v,"duration");m.description=Some(s(v,"description"));m.published_at=Some(s(v,"release_time"));m.thumbnail=v["pictures"]["sizes"].as_array().and_then(|a|a.last()).map(|x|s(x,"link"));m.kind=kind(m.duration_seconds,false);m}).collect())}
 _=>Err("Provider adapter is registered but its Rust port is not implemented yet.".into())
 }
}
async fn youtube_feed(c:&Client,filter:&str,country:&str,cfg:&ProviderConfig)->Result<Vec<MediaItem>,String>{
 let key=key(cfg,"YOUTUBE_API_KEY")?;
 let endpoint=if filter=="trending"||filter=="popular"{"https://www.googleapis.com/youtube/v3/videos"}else{"https://www.googleapis.com/youtube/v3/search"};
 let mut params=vec![("regionCode",if country=="WORLD"{String::new()}else{country.into()}),("key",key.clone())];
 if endpoint.ends_with("/videos"){params.push(("part","snippet,statistics,contentDetails".into()));params.push(("chart","mostPopular".into()));params.push(("maxResults","50".into()));}
 else{params.push(("part","snippet".into()));params.push(("type","video".into()));params.push(("maxResults","50".into()));params.push(("order",if filter=="latest"{"date".into()}else{"relevance".into()}));if filter=="latest"{params.push(("q","videos".into()));}if filter=="shorts"{params.push(("q","shorts".into()));params.push(("videoDuration","short".into()));}if filter=="live"{params.push(("q","live".into()));params.push(("eventType","live".into()));}}
 let data=get(c,&search_url(endpoint,&params),&[]).await?;
 let ids:Vec<String>=data["items"].as_array().into_iter().flatten().filter_map(|x|{if endpoint.ends_with("/videos"){x["id"].as_str().map(str::to_owned)}else{x["id"]["videoId"].as_str().map(str::to_owned)}}).collect();
 let mut out=Vec::new();
 for chunk in ids.chunks(50){
  let url=search_url("https://www.googleapis.com/youtube/v3/videos",&[("part","snippet,statistics,contentDetails".into()),("id",chunk.join(",")),("key",key.clone())]);
  let details=get(c,&url,&[]).await?;
  for v in details["items"].as_array().into_iter().flatten(){
   let idv=s(v,"id");let sn=&v["snippet"];let mut m=item("youtube",idv.clone(),s(sn,"title"),s(sn,"channelTitle"),format!("https://youtube.com/watch?v={idv}"));
   m.embed_url=Some(format!("https://youtube.com/embed/{idv}"));m.thumbnail=sn["thumbnails"]["high"]["url"].as_str().or(sn["thumbnails"]["medium"]["url"].as_str()).map(str::to_owned);
   m.description=Some(s(sn,"description"));m.views=n(&v["statistics"],"viewCount");m.likes=n(&v["statistics"],"likeCount");m.published_at=Some(s(sn,"publishedAt"));m.duration_seconds=parse_iso_duration(v["contentDetails"]["duration"].as_str().unwrap_or(""));
   m.is_live=s(sn,"liveBroadcastContent")=="live";m.kind=if m.is_live{"live".into()}else{kind(m.duration_seconds,false)};
   if filter=="shorts"&&m.duration_seconds.is_some_and(|d|d>180){continue;}
   out.push(m);
  }
 }
 Ok(out)
}
async fn twitch_live(c:&Client,cfg:&ProviderConfig)->Result<Vec<MediaItem>,String>{
 let client_id=key(cfg,"TWITCH_CLIENT_ID")?;let secret=key(cfg,"TWITCH_CLIENT_SECRET")?;
 let token_response=c.post("https://id.twitch.tv/oauth2/token").query(&[("client_id",client_id.as_str()),("client_secret",secret.as_str()),("grant_type","client_credentials")]).send().await.map_err(|e|e.to_string())?;
 if !token_response.status().is_success(){return Err(format!("Twitch OAuth HTTP {}",token_response.status()));}
 let token_data:Value=token_response.json().await.map_err(|e|e.to_string())?;let token=s(&token_data,"access_token");if token.is_empty(){return Err("Twitch OAuth returned no access token".into())}
 let url=search_url("https://api.twitch.tv/helix/streams",&[("first","100".into())]);
 let data=get(c,&url,&[("Client-ID",client_id),("Authorization",format!("Bearer {token}"))]).await?;
 Ok(data["data"].as_array().into_iter().flatten().map(|v|{
  let login=s(v,"user_login");let idv=s(v,"id");let mut m=item("twitch",idv,s(v,"title"),s(v,"user_name"),format!("https://www.twitch.tv/{login}"));
  let thumb=s(v,"thumbnail_url").replace("{width}","320").replace("{height}","180");m.thumbnail=Some(thumb);m.viewers=n(v,"viewer_count");m.published_at=Some(s(v,"started_at"));m.is_live=true;m.kind="live".into();m.note=Some("Twitch playback opens on Twitch; its embed player requires a configured parent domain.".into());m
 }).collect())
}
async fn bilibili_search(c:&Client,q:&str)->Result<Vec<MediaItem>,String>{
 let url=search_url("https://api.bilibili.com/x/web-interface/search/type",&[("search_type","video".into()),("keyword",q.into()),("page","1".into())]);
 let d=get(c,&url,&[("Referer","https://www.bilibili.com/".into())]).await?;
 if d["code"].as_i64().unwrap_or(0)!=0{return Err(format!("Bilibili API: {}",d["message"].as_str().unwrap_or("unknown error")))}
 Ok(d["data"]["result"].as_array().into_iter().flatten().map(bilibili_item).collect())
}
async fn bilibili_trending(c:&Client)->Result<Vec<MediaItem>,String>{
 let d=get(c,"https://api.bilibili.com/x/web-interface/popular?ps=50&pn=1",&[("Referer","https://www.bilibili.com/".into())]).await?;
 if d["code"].as_i64().unwrap_or(0)!=0{return Err("Bilibili popular API returned an error".into())}
 Ok(d["data"]["list"].as_array().into_iter().flatten().map(bilibili_item).collect())
}
fn bilibili_item(v:&Value)->MediaItem{
 let idv=s(v,"bvid");let title=clean_text(&s(v,"title"));let url=if !s(v,"arcurl").is_empty(){s(v,"arcurl")}else{format!("https://www.bilibili.com/video/{idv}/")};
 let mut m=item("bilibili",idv.clone(),title,s(v,"author"),url);m.embed_url=Some(format!("https://player.bilibili.com/player.html?bvid={idv}&autoplay=0"));
 let pic=s(v,"pic");m.thumbnail=Some(if pic.starts_with("//"){format!("https:{pic}")}else{pic});
 m.description=Some(s(v,"description"));m.duration_seconds=parse_clock(&s(v,"duration"));m.views=n(v,"play");m.likes=n(v,"like");
 m.published_at=v["pubdate"].as_i64().and_then(|t|chrono::DateTime::from_timestamp(t,0)).map(|d|d.to_rfc3339());m.kind=kind(m.duration_seconds,false);m
}
fn clean_text(value:&str)->String{value.replace("&amp;","&").replace("&quot;","\"").replace("&#39;","'").replace("&lt;","<").replace("&gt;",">")}
fn parse_clock(value:&str)->Option<u64>{let mut total=0u64;let parts:Vec<_>=value.split(':').collect();if parts.is_empty()||parts.len()>3{return None}for p in parts{total=total.checked_mul(60)?.checked_add(p.parse::<u64>().ok()?)?;}Some(total)}

async fn feed_provider(c:&Client,id:&str,filter:&str,country:&str,cfg:&ProviderConfig)->Result<Vec<MediaItem>,String>{
 match id {
 "youtube"=>youtube_feed(c,filter,country,cfg).await,
 "twitch" if filter=="live"=>twitch_live(c,cfg).await,
 "bilibili" if filter=="trending"=>bilibili_trending(c).await,
 "youtube_legacy" if filter=="trending"=>{let key=key(cfg,"YOUTUBE_API_KEY")?;let url=search_url("https://www.googleapis.com/youtube/v3/videos",&[("part","snippet,statistics,contentDetails".into()),("chart","mostPopular".into()),("regionCode",country.into()),("maxResults","50".into()),("key",key)]);let d=get(c,&url,&[]).await?;Ok(d["items"].as_array().into_iter().flatten().map(|v|{let idv=s(v,"id");let sn=&v["snippet"];let mut m=item(id,idv.clone(),s(sn,"title"),s(sn,"channelTitle"),format!("https://youtube.com/watch?v={idv}"));m.embed_url=Some(format!("https://youtube.com/embed/{idv}"));m.thumbnail=sn["thumbnails"]["high"]["url"].as_str().map(str::to_owned);m.views=n(&v["statistics"],"viewCount");m.duration_seconds=parse_iso_duration(v["contentDetails"]["duration"].as_str().unwrap_or(""));m.kind=kind(m.duration_seconds,false);m.published_at=Some(s(sn,"publishedAt"));m}).collect())}
 "dailymotion"=>{let sort=match filter{"trending"=>"trending","latest"=>"recent","popular"=>"visited",_=>"trending"};let url=search_url("https://api.dailymotion.com/videos",&[("sort",sort.into()),("country",if country=="WORLD"{String::new()}else{country.into()}),("limit","30".into()),("fields","id,title,owner.screenname,thumbnail_480_url,duration,views_total,created_time".into())]);let d=get(c,&url,&[]).await?;Ok(d["list"].as_array().into_iter().flatten().map(|v|{let idv=s(v,"id");let mut m=item(id,idv.clone(),s(v,"title"),s(v,"owner.screenname"),format!("https://dailymotion.com/video/{idv}"));m.embed_url=Some(format!("https://www.dailymotion.com/embed/video/{idv}"));m.thumbnail=Some(s(v,"thumbnail_480_url"));m.duration_seconds=n(v,"duration");m.views=n(v,"views_total");m.kind=kind(m.duration_seconds,false);m}).collect())}
 "reddit-video"=>{let sort=match filter{"latest"=>"new","popular"=>"top",_=>"hot"};let subreddit=match country{"IN"=>"india+bollywood+IndiaSpeaks","GB"=>"unitedkingdom+videos","JP"=>"japan+videos","KR"=>"korea+videos","BR"=>"brasil+videos",_=>"videos"};let url=search_url(&format!("https://www.reddit.com/r/{subreddit}/{sort}.json"),&[("limit","50".into()),("raw_json","1".into())]);let d=get(c,&url,&[("User-Agent","OmniVid/0.2 by OmniVidAggregator".into())]).await?;Ok(d["data"]["children"].as_array().into_iter().flatten().filter_map(|x|{let p=&x["data"];if p["over_18"].as_bool().unwrap_or(false)||!p["is_video"].as_bool().unwrap_or(false){return None;}let idv=s(p,"id");let mut m=item(id,idv.clone(),s(p,"title"),s(p,"subreddit_name_prefixed"),format!("https://reddit.com{}",s(p,"permalink")));m.views=n(p,"score");m.note=Some("Playback opens on Reddit when embedding is unavailable.".into());Some(m)}).collect())}
 "peertube"=>{let mut out=Vec::new();for host in ["framatube.org","peertube.tv","tube.tchncs.de","video.blender.org"]{let sort=match filter{"latest"=>"-publishedAt","popular"=>"-views",_=>"-trending"};let url=search_url(&format!("https://{host}/api/v1/videos"),&[("count","15".into()),("sort",sort.into())]);if let Ok(d)=get(c,&url,&[]).await{for v in d["data"].as_array().into_iter().flatten(){let idv=s(v,"uuid");let page=s(v,"url");let mut m=item(id,idv.clone(),s(v,"name"),s(&v["channel"],"displayName"),page.clone());m.thumbnail=v["thumbnailPath"].as_str().map(|p|format!("https://{host}{p}"));m.embed_url=v["embedPath"].as_str().map(|p|format!("https://{host}{p}"));m.duration_seconds=n(v,"duration");m.views=n(v,"views");m.likes=n(v,"likes");m.kind=kind(m.duration_seconds,v["isLive"].as_bool().unwrap_or(false));m.is_live=v["isLive"].as_bool().unwrap_or(false);out.push(m);}}}Ok(out)}
 "internet-archive"=>{let sort=if filter=="latest"{"publicdate desc"}else{"downloads desc"};let url=search_url("https://archive.org/advancedsearch.php",&[("q",if country=="WORLD"{"mediatype:movies".into()}else{format!("mediatype:movies AND {}",country_name(country))}),("fl[]","identifier,title,creator,description,date".into()),("rows","30".into()),("sort[]",sort.into()),("output","json".into())]);let d=get(c,&url,&[]).await?;Ok(d["response"]["docs"].as_array().into_iter().flatten().map(|v|{let idv=s(v,"identifier");let mut m=item(id,idv.clone(),s(v,"title"),s(v,"creator"),format!("https://archive.org/details/{idv}"));m.embed_url=Some(format!("https://archive.org/embed/{idv}"));m.description=Some(s(v,"description"));m}).collect())}
 _=>Err("This provider feed has not been ported yet.".into())
 }
}
fn key(cfg:&ProviderConfig,name:&str)->Result<String,String>{cfg.keys.get(name).cloned().or_else(||std::env::var(name).ok()).filter(|s|!s.is_empty()).ok_or_else(||format!("{name} is not configured"))}
fn language(country:&str)->&'static str{match country{"IN"=>"hi","JP"=>"ja","KR"=>"ko","BR"=>"pt","FR"=>"fr","DE"=>"de","ES"|"MX"=>"es",_=>""}}
fn country_name(country:&str)->String{match country{"IN"=>"India","JP"=>"Japan","KR"=>"South Korea","BR"=>"Brazil","FR"=>"France","DE"=>"Germany","GB"=>"United Kingdom","US"=>"United States",_=>country}.to_string()}
fn parse_iso_duration(v:&str)->Option<u64>{let re=regex::Regex::new(r"^PT(?:(\d+)H)?(?:(\d+)M)?(?:(\d+)S)?$").ok()?;let c=re.captures(v)?;Some(c.get(1).and_then(|m|m.as_str().parse::<u64>().ok()).unwrap_or(0)*3600+c.get(2).and_then(|m|m.as_str().parse::<u64>().ok()).unwrap_or(0)*60+c.get(3).and_then(|m|m.as_str().parse::<u64>().ok()).unwrap_or(0))}
