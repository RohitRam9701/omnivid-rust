use super::{types::SourceStatus, ProviderConfig};
use crate::domain::media::MediaItem;
use reqwest::{Client, Url};
use serde_json::Value;
use std::time::Duration;

#[derive(Clone, Copy)]
struct ProviderDefinition {
    id: &'static str,
    name: &'static str,
    feeds: &'static [&'static str],
    required_env: &'static [&'static str],
    optional_env: &'static [&'static str],
    search: bool,
    countries: Option<&'static [&'static str]>,
    country_aware: bool,
}
const PROVIDERS: &[ProviderDefinition] = &[
    ProviderDefinition { id:"youtube", name:"YouTube", feeds:&["trending","latest","popular","shorts","live"], required_env:&["YOUTUBE_API_KEY"], optional_env:&[], search:true, countries:None, country_aware:true },
    ProviderDefinition { id:"dailymotion", name:"Dailymotion", feeds:&["trending","latest","popular"], required_env:&[], optional_env:&["DAILYMOTION_PLAYER_ID"], search:true, countries:None, country_aware:true },
    ProviderDefinition { id:"peertube", name:"PeerTube", feeds:&["trending","latest","popular","live"], required_env:&[], optional_env:&[], search:true, countries:None, country_aware:false },
    ProviderDefinition { id:"vimeo", name:"Vimeo", feeds:&["trending","latest","popular"], required_env:&["VIMEO_ACCESS_TOKEN"], optional_env:&[], search:true, countries:None, country_aware:false },
    ProviderDefinition { id:"internet-archive", name:"Internet Archive", feeds:&["trending","latest","popular"], required_env:&[], optional_env:&[], search:true, countries:Some(&["IN","WORLD"]), country_aware:false },
    ProviderDefinition { id:"twitch", name:"Twitch", feeds:&["live"], required_env:&["TWITCH_CLIENT_ID","TWITCH_CLIENT_SECRET"], optional_env:&[], search:false, countries:None, country_aware:false },
    ProviderDefinition { id:"reddit-video", name:"Reddit", feeds:&["trending","latest","popular","shorts"], required_env:&[], optional_env:&[], search:true, countries:None, country_aware:false },
    ProviderDefinition { id:"odysee", name:"Odysee", feeds:&["trending","latest","popular"], required_env:&[], optional_env:&[], search:true, countries:Some(&["WORLD"]), country_aware:false },
    ProviderDefinition { id:"bilibili", name:"Bilibili", feeds:&["trending"], required_env:&[], optional_env:&[], search:true, countries:Some(&["WORLD"]), country_aware:false },
    ProviderDefinition { id:"niconico", name:"Niconico", feeds:&["trending","latest","popular"], required_env:&[], optional_env:&[], search:true, countries:Some(&["JP","WORLD"]), country_aware:false },
    ProviderDefinition { id:"tiktok", name:"TikTok", feeds:&["trending","shorts"], required_env:&[], optional_env:&[], search:true, countries:None, country_aware:false },
    ProviderDefinition { id:"instagram-reels", name:"Instagram Reels", feeds:&["trending","shorts"], required_env:&[], optional_env:&[], search:true, countries:None, country_aware:false },
    ProviderDefinition { id:"x-video", name:"X", feeds:&["latest"], required_env:&["X_BEARER_TOKEN"], optional_env:&[], search:true, countries:None, country_aware:false },
];

fn supports_country(provider: &ProviderDefinition, country: &str) -> bool {
    if country == "WORLD" {
        provider.countries.is_none_or(|codes| codes.contains(&"WORLD"))
    } else if provider.country_aware {
        true
    } else {
        provider.countries.is_some_and(|codes| codes.contains(&country))
    }
}

pub fn status() -> Vec<super::types::ProviderStatus> {
    PROVIDERS.iter().map(|p| super::types::ProviderStatus {
        id:p.id.into(), name:p.name.into(),
        configured:p.required_env.is_empty() || p.required_env.iter().all(|k| std::env::var(k).is_ok()),
        feeds:p.feeds.iter().map(|s|s.to_string()).collect(),
        search:p.search,
        required_env:p.required_env.iter().map(|s|s.to_string()).collect(),
        optional_env:p.optional_env.iter().map(|s|s.to_string()).collect(),
        countries:match p.countries { Some(codes)=>serde_json::json!(codes), None=>serde_json::json!("all") },
    }).collect()
}

pub async fn search_all(c:&Client,q:&str,country:&str,platform:Option<&str>,cfg:&ProviderConfig)->Vec<(SourceStatus,Vec<MediaItem>)> {
    let mut jobs=Vec::new();
    for p in PROVIDERS {
        if !p.search || platform.is_some_and(|id|id!=p.id) || cfg.disabled_providers.iter().any(|x|x==p.id) { continue; }
        let id=p.id.to_string(); let name=p.name.to_string(); let keys=p.required_env.to_vec();
        let q=q.to_string(); let country=country.to_string(); let client=c.clone(); let cfg=cfg.clone();
        let supported=supports_country(p,&country);
        jobs.push(async move {
            if !supported {
                return (SourceStatus { platform_id:id, name, state:"unsupported".into(), count:0,
                    message:Some(if country=="WORLD" {"Not available globally".into()} else {"Global only. No country-specific results.".into()}) }, vec![]);
            }
            let work=search_provider(&client,&id,&q,&country,&cfg);
            run_one(&id,&name,&keys,&cfg,work).await
        });
    }
    futures::future::join_all(jobs).await
}

pub async fn feed_all(c:&Client,filter:&str,country:&str,platform:Option<&str>,cfg:&ProviderConfig)->Vec<(SourceStatus,Vec<MediaItem>)> {
    let mut jobs=Vec::new();
    for p in PROVIDERS {
        if !p.feeds.contains(&filter) || platform.is_some_and(|id|id!=p.id) || cfg.disabled_providers.iter().any(|x|x==p.id) { continue; }
        let id=p.id.to_string(); let name=p.name.to_string(); let keys=p.required_env.to_vec();
        let filter=filter.to_string(); let country=country.to_string(); let client=c.clone(); let cfg=cfg.clone();
        let supported=p.countries.is_none_or(|codes|codes.contains(&country.as_str()));
        jobs.push(async move {
            if !supported {
                return (SourceStatus { platform_id:id, name, state:"unsupported".into(), count:0,
                    message:Some(if country=="WORLD" {"Not available globally".into()} else {"Global only. No country-specific results.".into()}) }, vec![]);
            }
            let work=feed_provider(&client,&id,&filter,&country,&cfg);
            run_one(&id,&name,&keys,&cfg,work).await
        });
    }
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
fn kind(duration:Option<u64>,live:bool)->String{if live{"live".into()}else if duration.is_some_and(|d|d<=180){"short".into()}else{"long".into()}}
fn search_url(base:&str,params:&[(&str,String)])->String{let mut u=Url::parse(base).expect("provider URL");for(k,v)in params{if !v.is_empty(){u.query_pairs_mut().append_pair(k,v);}}u.to_string()}

async fn post(c:&Client,url:&str,body:&Value,headers:&[(&str,String)])->Result<Value,String>{let mut r=c.post(url).json(body);for(k,v)in headers{r=r.header(*k,v);}let res=r.send().await.map_err(|e|e.to_string())?;if !res.status().is_success(){return Err(format!("HTTP {}",res.status()));}res.json().await.map_err(|e|e.to_string())}
fn first_line(value:&str)->String{value.lines().next().unwrap_or("").trim().to_string()}
fn country_languages(country:&str)->Vec<String>{crate::catalog::country_config::get(country).languages}
fn odysee_item(v:&Value)->Option<MediaItem>{if v["value"]["tags"].as_array().is_some_and(|a|a.iter().any(|t|t.as_str()==Some("mature"))){return None}let idv=s(v,"claim_id");let name=s(v,"name");if idv.is_empty()||name.is_empty(){return None}let canonical=s(v,"canonical_url").replace("lbry://","");let url=if canonical.is_empty(){format!("https://odysee.com/{name}:{idv}")}else{format!("https://odysee.com/{canonical}")};let creator=if s(&v["signing_channel"],"name").is_empty(){"Odysee".to_string()}else{s(&v["signing_channel"],"name")};let title=if s(&v["value"],"title").is_empty(){name.clone()}else{s(&v["value"],"title")};let mut m=item("odysee",idv.clone(),title,creator,url);m.embed_url=Some(format!("https://odysee.com/$/embed/{}/{}",urlencoding::encode(&name),idv));m.thumbnail=Some(s(&v["value"]["thumbnail"],"url")).filter(|x|!x.is_empty());m.description=v["value"]["tags"].as_array().map(|a|a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" "));m.tags=v["value"]["tags"].as_array().map(|a|a.iter().filter_map(Value::as_str).map(str::to_owned).collect()).filter(|a: &Vec<String>|!a.is_empty());m.duration_seconds=n(&v["value"]["video"],"duration");m.published_at=v["timestamp"].as_i64().and_then(|t|chrono::DateTime::from_timestamp(t,0)).map(|d|d.to_rfc3339());m.kind=kind(m.duration_seconds,false);Some(m)}
async fn odysee_claims(c:&Client,query:Option<&str>,order:Option<&str>)->Result<Vec<MediaItem>,String>{let mut params=serde_json::json!({"page_size":30,"claim_type":["stream"],"stream_types":["video"],"no_totals":true});if let Some(q)=query{params["text"]=Value::String(q.into())}if let Some(o)=order{params["order_by"]=serde_json::json!([o])}let body=serde_json::json!({"method":"claim_search","params":params});let d=post(c,"https://api.na-backend.odysee.com/api/v1/proxy",&body,&[]).await?;if let Some(e)=d["error"]["message"].as_str(){return Err(e.into())}Ok(d["result"]["items"].as_array().into_iter().flatten().filter_map(odysee_item).collect())}
fn niconico_item(v:&Value)->MediaItem{let idv=s(v,"contentId");let mut m=item("niconico",idv.clone(),s(v,"title"),"Niconico".into(),format!("https://www.nicovideo.jp/watch/{idv}"));m.embed_url=Some(format!("https://embed.nicovideo.jp/watch/{idv}"));m.thumbnail=Some(s(v,"thumbnailUrl")).filter(|x|!x.is_empty());m.views=n(v,"viewCounter");m.duration_seconds=n(v,"lengthSeconds");m.published_at=chrono::DateTime::parse_from_rfc3339(&s(v,"startTime")).ok().map(|d|d.to_rfc3339());m.kind=kind(m.duration_seconds,false);m}
async fn niconico_query(c:&Client,q:&str,search:bool)->Result<Vec<MediaItem>,String>{let mut u=Url::parse("https://snapshot.search.nicovideo.jp/api/v2/snapshot/video/contents/search").unwrap();{let mut p=u.query_pairs_mut();p.append_pair("q",q).append_pair("fields","contentId,title,viewCounter,startTime,lengthSeconds,thumbnailUrl").append_pair("_sort","-viewCounter").append_pair("_context","omnivid-aggregator").append_pair("_limit","30");if search{p.append_pair("targets","title,tags");}else{p.append_pair("filters[viewCounter][gte]","10000");}}let d=get(c,u.as_str(),&[]).await?;Ok(d["data"].as_array().into_iter().flatten().map(niconico_item).collect())}
fn tiktok_item(v:&Value)->Option<MediaItem>{let info=&v["itemInfo"];let idv=s(info,"itemID");if idv.is_empty(){return None}let author=&v["itemAuthorInfo"];let handle=if s(author,"handlerName").is_empty(){"tiktok".to_string()}else{s(author,"handlerName")};let creator=if handle.starts_with('@'){handle.clone()}else{format!("@{handle}")};let metrics=&v["itemMetrics"];let duration=n(info,"videoDuration");let title=if s(info,"itemTitle").is_empty(){s(info,"itemDesc")}else{s(info,"itemTitle")};let mut m=item("tiktok",idv.clone(),title,creator,format!("https://www.tiktok.com/@{handle}/video/{idv}"));m.embed_url=Some(format!("https://www.tiktok.com/player/v1/{idv}"));m.thumbnail=Some(s(info,"coverImage")).filter(|x|!x.is_empty());m.description=Some(s(info,"itemDesc"));m.duration_seconds=duration;m.views=n(metrics,"videoViews");m.likes=n(metrics,"likeCount");m.published_at=n(metrics,"createdAt").and_then(|t|chrono::DateTime::from_timestamp(t as i64,0)).map(|d|d.to_rfc3339());m.kind=kind(duration,false);Some(m)}
async fn tiktok_combo(c:&Client,order:u8,organic:&str,week:i64)->Result<Vec<MediaItem>,String>{let url=search_url("https://ads.us.tiktok.com/CreativeOne/Report/CreativeCenterGetTopContentsList",&[("countryCode","US".into()),("contentLabelIDs","".into()),("orderByMetric",order.to_string()),("organicOnly",organic.into()),("periodDimension","3".into()),("periodEndTimestamp",week.to_string()),("page","1".into()),("limit","20".into())]);let headers=[("Origin","https://ads.tiktok.com".into()),("Referer","https://ads.tiktok.com/".into()),("agw-js-conv","str".into()),("User-Agent","Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Safari/537.36".into())];let d=get(c,&url,&headers).await?;Ok(d["entityInfos"].as_array().into_iter().flatten().filter_map(tiktok_item).collect())}
async fn tiktok_trending(c:&Client)->Result<Vec<MediaItem>,String>{let headers=[("Origin","https://ads.tiktok.com".into()),("Referer","https://ads.tiktok.com/".into()),("agw-js-conv","str".into()),("User-Agent","Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Safari/537.36".into())];let overview=get(c,"https://ads.us.tiktok.com/CreativeOne/Report/GetTopContentsOverview",&headers).await?;let week=n(&overview,"lastWeeklyEndTimestamp").filter(|x|*x>0).ok_or("TikTok returned no weekly period")? as i64;let tasks=vec![tiktok_combo(c,1,"false",week),tiktok_combo(c,2,"false",week),tiktok_combo(c,1,"true",week),tiktok_combo(c,2,"true",week)];let mut items=Vec::new();for mut found in futures::future::join_all(tasks).await.into_iter().flatten(){items.append(&mut found)}let mut seen=std::collections::HashSet::new();items.retain(|x|seen.insert(x.id.clone()));Ok(items)}
fn instagram_item(v:&Value,username:&str)->Option<MediaItem>{if !v["is_video"].as_bool().unwrap_or(false){return None}let product=s(v,"product_type");if !product.is_empty()&&product!="clips"{return None}let idv=if s(v,"id").is_empty(){s(v,"shortcode")}else{s(v,"id")};if idv.is_empty(){return None}let caption=v["edge_media_to_caption"]["edges"][0]["node"]["text"].as_str().unwrap_or("");let title=if caption.is_empty(){format!("Reel by @{username}")}else{first_line(caption).chars().take(140).collect()};let shortcode=if s(v,"shortcode").is_empty(){idv.clone()}else{s(v,"shortcode")};let mut m=item("instagram-reels",idv.clone(),title,format!("@{username}"),format!("https://www.instagram.com/reel/{shortcode}"));m.embed_url=Some(format!("https://www.instagram.com/reel/{shortcode}/embed"));m.thumbnail=v["thumbnail_resources"].as_array().and_then(|a|a.iter().max_by_key(|x|x["height"].as_u64().unwrap_or(0))).and_then(|x|x["src"].as_str()).map(str::to_owned).or_else(||Some(s(v,"media_url")).filter(|x|!x.is_empty()));m.description=Some(caption.into());m.duration_seconds=n(v,"video_duration");m.likes=n(&v["edge_media_preview_like"],"count");m.published_at=n(v,"taken_at_timestamp").and_then(|t|chrono::DateTime::from_timestamp(t as i64,0)).map(|d|d.to_rfc3339());m.kind=kind(m.duration_seconds,false);Some(m)}
async fn instagram_profile(c:&Client,username:&str)->Result<Vec<MediaItem>,String>{let url=search_url("https://i.instagram.com/api/v1/users/web_profile_info",&[("username",username.into())]);let d=get(c,&url,&[("x-ig-app-id","936619743392459".into()),("User-Agent","Mozilla/5.0 (iPhone; CPU iPhone OS 16_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/16.0 Mobile/15E148 Safari/604.1".into())]).await?;let response_user=s(&d["data"],"username");let name=if response_user.is_empty(){username.to_string()}else{response_user};Ok(d["data"]["edge_owner_to_timeline_media"]["edges"].as_array().into_iter().flatten().filter_map(|x|instagram_item(&x["node"],&name)).collect())}
async fn instagram_trending(c:&Client)->Result<Vec<MediaItem>,String>{let names=["instagram","scout220","natgeo","nasa","nba"];let tasks=names.iter().map(|name|instagram_profile(c,name));let mut items=Vec::new();for mut found in futures::future::join_all(tasks).await.into_iter().flatten(){items.append(&mut found)}let mut seen=std::collections::HashSet::new();items.retain(|x|seen.insert(x.id.clone()));Ok(items)}
async fn x_search(c:&Client,q:&str,country:&str,cfg:&ProviderConfig)->Result<Vec<MediaItem>,String>{let token=key(cfg,"X_BEARER_TOKEN")?;let languages=country_languages(country);let language_clause=if languages.is_empty(){String::new()}else{format!("({})",languages.iter().map(|l|format!("lang:{l}")).collect::<Vec<_>>().join(" OR "))};let full=[q,language_clause.as_str(),"has:videos","-is:retweet"].into_iter().filter(|x|!x.is_empty()).collect::<Vec<_>>().join(" ");let url=search_url("https://api.x.com/2/tweets/search/recent",&[("query",full),("max_results","50".into()),("tweet.fields","created_at,public_metrics,author_id".into()),("expansions","attachments.media_keys,author_id".into()),("media.fields","type,preview_image_url,duration_ms".into()),("user.fields","username,name".into())]);let d=get(c,&url,&[("Authorization",format!("Bearer {token}"))]).await?;let media=d["includes"]["media"].as_array().cloned().unwrap_or_default();let users=d["includes"]["users"].as_array().cloned().unwrap_or_default();Ok(d["data"].as_array().into_iter().flatten().filter_map(|tweet|{let keys=tweet["attachments"]["media_keys"].as_array()?;let video=keys.iter().filter_map(|k|media.iter().find(|m|m["media_key"]==*k)).find(|m|s(m,"type")=="video")?;let idv=s(tweet,"id");let author=s(tweet,"author_id");let user=users.iter().find(|u|s(u,"id")==author);let username=user.map(|u|s(u,"username")).unwrap_or_default();let duration=n(video,"duration_ms").map(|v|v/1000);let url=if username.is_empty(){format!("https://x.com/i/status/{idv}")}else{format!("https://x.com/{username}/status/{idv}")};let mut m=item("x-video",idv.clone(),first_line(&s(tweet,"text")),if username.is_empty(){"X user".into()}else{format!("@{username}")},url);m.thumbnail=Some(s(video,"preview_image_url")).filter(|x|!x.is_empty());m.duration_seconds=duration;m.likes=n(&tweet["public_metrics"],"like_count");m.views=n(&tweet["public_metrics"],"impression_count");m.published_at=Some(s(tweet,"created_at"));m.kind=kind(duration,false);Some(m)}).collect())}

async fn search_provider(c:&Client,id:&str,q:&str,country:&str,cfg:&ProviderConfig)->Result<Vec<MediaItem>,String>{
 match id {
 "youtube"=>{let key=key(cfg,"YOUTUBE_API_KEY")?;let url=search_url("https://www.googleapis.com/youtube/v3/search",&[("part","snippet".into()),("type","video".into()),("maxResults","25".into()),("q",q.into()),("regionCode",if country=="WORLD"{String::new()}else{country.into()}),("key",key.clone())]);let data=get(c,&url,&[]).await?;let ids:Vec<_>=data["items"].as_array().into_iter().flatten().filter_map(|x|x["id"]["videoId"].as_str()).collect();let mut out=Vec::new();for chunk in ids.chunks(50){let url=search_url("https://www.googleapis.com/youtube/v3/videos",&[("part","snippet,statistics,contentDetails".into()),("id",chunk.join(",")),("key",key.clone())]);let d=get(c,&url,&[]).await?;for v in d["items"].as_array().into_iter().flatten(){let vid=s(v,"id");let sn=&v["snippet"];let mut m=item(id,vid.clone(),s(sn,"title"),s(sn,"channelTitle"),format!("https://youtube.com/watch?v={vid}"));m.embed_url=Some(format!("https://youtube.com/embed/{vid}"));m.thumbnail=sn["thumbnails"]["high"]["url"].as_str().or(sn["thumbnails"]["medium"]["url"].as_str()).map(str::to_owned);m.description=Some(s(sn,"description"));m.views=n(&v["statistics"],"viewCount");m.likes=n(&v["statistics"],"likeCount");m.published_at=Some(s(sn,"publishedAt"));m.duration_seconds=parse_iso_duration(v["contentDetails"]["duration"].as_str().unwrap_or(""));m.kind=kind(m.duration_seconds,false);out.push(m);}}Ok(out)}
 "bilibili"=>bilibili_search(c,q).await,
 "odysee"=>if country=="WORLD"{odysee_claims(c,Some(q),None).await}else{Ok(vec![])},
 "niconico"=>if country=="WORLD"||country=="JP"{niconico_query(c,q,true).await}else{Ok(vec![])},
 "tiktok"=>{let mut items=tiktok_trending(c).await?;let needle=q.to_lowercase();items.retain(|x|format!("{} {} {}",x.title,x.creator,x.description.as_deref().unwrap_or("")).to_lowercase().contains(&needle));Ok(items)},
 "instagram-reels"=>{let items=instagram_trending(c).await?;let needle=q.to_lowercase();let mut matched:Vec<_>=items.iter().filter(|x|format!("{} {} {}",x.title,x.creator,x.description.as_deref().unwrap_or("")).to_lowercase().contains(&needle)).cloned().collect();let username=q.trim_start_matches("@").to_lowercase();if !username.is_empty(){if let Ok(mut user)=instagram_profile(c,&username).await{matched.append(&mut user)}}let mut seen=std::collections::HashSet::new();matched.retain(|x|seen.insert(x.id.clone()));Ok(matched)},
 "x-video"=>x_search(c,q,country,cfg).await,
 "dailymotion"=>{let url=search_url("https://api.dailymotion.com/videos",&[("search",q.into()),("country",if country=="WORLD"{String::new()}else{country.into()}),("limit","30".into()),("fields","id,title,description,owner.screenname,thumbnail_480_url,duration,views_total,likes_total,created_time".into())]);let d=get(c,&url,&[]).await?;Ok(d["list"].as_array().into_iter().flatten().map(|v|dailymotion_item(v,cfg)).collect())}
 "reddit-video"=>{let url=search_url("https://www.reddit.com/search.json",&[("q",format!("{q} is_video:true")),("type","link".into()),("limit","50".into()),("raw_json","1".into())]);let d=get(c,&url,&[("User-Agent","OmniVid/0.2 by OmniVidAggregator".into())]).await?;Ok(d["data"]["children"].as_array().into_iter().flatten().filter_map(|x|{let p=&x["data"];if p["over_18"].as_bool().unwrap_or(false)||!p["is_video"].as_bool().unwrap_or(false){return None;}let idv=s(p,"id");let permalink=s(p,"permalink");let mut m=item(id,idv.clone(),s(p,"title"),s(p,"subreddit_name_prefixed"),format!("https://reddit.com{permalink}"));m.thumbnail=p["preview"]["images"][0]["source"]["url"].as_str().map(|s|s.replace("&amp;","&"));m.note=Some("Reddit-hosted videos may not permit third-party embedding; open on Reddit when playback is blocked.".into());m.views=n(p,"score");m.kind="long".into();Some(m)}).collect())}
 "peertube"=>{let mut out=Vec::new();for host in ["framatube.org","peertube.tv","tube.tchncs.de","video.blender.org"]{let url=search_url(&format!("https://{host}/api/v1/search/videos"),&[("search",q.into()),("count","12".into()),("sort","-match".into()),("languageOneOf[]",language(country))]);if let Ok(d)=get(c,&url,&[]).await{for v in d["data"].as_array().into_iter().flatten(){let idv=s(v,"uuid");let page=s(v,"url");let mut m=item(id,idv.clone(),s(v,"name"),s(&v["channel"],"displayName"),page.clone());m.thumbnail=v["thumbnailPath"].as_str().map(|p|format!("https://{host}{p}"));m.embed_url=v["embedPath"].as_str().map(|p|format!("https://{host}{p}"));m.duration_seconds=n(v,"duration");m.views=n(v,"views");m.likes=n(v,"likes");m.description=Some(s(v,"description"));m.kind=kind(m.duration_seconds,v["isLive"].as_bool().unwrap_or(false));m.is_live=v["isLive"].as_bool().unwrap_or(false);out.push(m);}}}Ok(out)}
 "internet-archive"=>{let languages=crate::catalog::country_config::get(country).archive_languages;let language_clause=if languages.is_empty(){String::new()}else{format!(" AND language:({})",languages.join(" OR "))};let url=search_url("https://archive.org/advancedsearch.php",&[("q",format!("({q}) AND mediatype:movies{language_clause}")),("fl[]","identifier,title,creator,description,date".into()),("rows","30".into()),("page","1".into()),("output","json".into())]);let d=get(c,&url,&[]).await?;Ok(d["response"]["docs"].as_array().into_iter().flatten().map(|v|{let idv=s(v,"identifier");let mut m=item(id,idv.clone(),s(v,"title"),s(v,"creator"),format!("https://archive.org/details/{idv}"));m.embed_url=Some(format!("https://archive.org/embed/{idv}"));m.description=Some(s(v,"description"));m.published_at=Some(s(v,"date"));m}).collect())}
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

fn search_url_owned(base:&str,params:&[(String,String)])->String{
 let mut url=Url::parse(base).expect("static provider URL");
 {let mut pairs=url.query_pairs_mut();for(k,v)in params{pairs.append_pair(k,v);}}
 url.to_string()
}
fn parse_clock(value:&str)->Option<u64>{let mut total=0u64;let parts:Vec<_>=value.split(':').collect();if parts.is_empty()||parts.len()>3{return None}for p in parts{total=total.checked_mul(60)?.checked_add(p.parse::<u64>().ok()?)?;}Some(total)}
fn clean_text(value:&str)->String{value.replace("&amp;","&").replace("&quot;","\"").replace("&#39;","'").replace("&lt;","<").replace("&gt;",">").replace("&#x27;","'")}
const BILIBILI_MIXIN_KEY_TABLE:[usize;64]=[
 46,47,18,2,53,8,23,32,15,50,10,31,58,3,45,35,27,43,5,49,33,9,42,19,29,28,14,39,12,38,41,13,
 37,48,7,16,24,55,40,61,26,17,0,1,60,51,30,4,22,25,54,21,56,59,6,63,57,62,11,36,20,34,44,52
];
const BILIBILI_USER_AGENT:&str="Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Safari/537.36";
fn bilibili_key_from_url(url:&str)->String{url.rsplit('/').next().unwrap_or("").split('.').next().unwrap_or("").to_string()}
fn bilibili_mixin_key(img:&str,sub:&str)->String{let raw=format!("{img}{sub}");BILIBILI_MIXIN_KEY_TABLE.iter().filter_map(|i|raw.chars().nth(*i)).take(32).collect()}
fn bilibili_wbi_sign(params:&[(&str,String)],mixin_key:&str,timestamp:i64)->Vec<(String,String)>{
 let mut signed:Vec<(String,String)>=params.iter().map(|(k,v)|(k.to_string(),v.clone())).collect();
 signed.push(("wts".into(),timestamp.to_string()));
 signed.sort_by(|a,b|a.0.cmp(&b.0));
 let encoded=signed.iter().map(|(k,v)|{let value:String=v.chars().filter(|c|!matches!(c,'!'|'\''|'('|')'|'*')).collect();format!("{}={}",urlencoding::encode(k),urlencoding::encode(&value))}).collect::<Vec<_>>().join("&");
 let digest=md5::compute(format!("{encoded}{mixin_key}"));
 signed.push(("w_rid".into(),format!("{digest:x}")));
 signed
}
async fn bilibili_search(c:&Client,q:&str)->Result<Vec<MediaItem>,String>{
 let user_agent=BILIBILI_USER_AGENT.to_string();
 let fingerprint=get(c,"https://api.bilibili.com/x/frontend/finger/spi",&[("User-Agent",user_agent.clone())]).await?;
 if fingerprint["code"].as_i64().unwrap_or(-1)!=0{return Err("Bilibili fingerprint endpoint returned an error".into())}
 let buvid3=s(&fingerprint["data"],"b_3");if buvid3.is_empty(){return Err("Bilibili fingerprint endpoint returned no buvid3".into())}
 let nav=get(c,"https://api.bilibili.com/x/web-interface/nav",&[("User-Agent",user_agent.clone())]).await?;
 if nav["code"].as_i64().unwrap_or(-1)!=0{return Err(format!("Bilibili nav error: {}",s(&nav,"message")))}
 let img=bilibili_key_from_url(&s(&nav["data"]["wbi_img"],"img_url"));
 let sub=bilibili_key_from_url(&s(&nav["data"]["wbi_img"],"sub_url"));
 if img.is_empty()||sub.is_empty(){return Err("Bilibili WBI keys are unavailable".into())}
 let mixin=bilibili_mixin_key(&img,&sub);
 let params=bilibili_wbi_sign(&[("search_type","video".into()),("keyword",q.into()),("page","1".into()),("order","totalrank".into())],&mixin,chrono::Utc::now().timestamp());
 let url=search_url_owned("https://api.bilibili.com/x/web-interface/wbi/search/type",&params);
 let data=get(c,&url,&[("User-Agent",user_agent),("Referer","https://search.bilibili.com".into()),("Cookie",format!("buvid3={buvid3}"))]).await?;
 if data["code"].as_i64().unwrap_or(-1)!=0{return Err(format!("Bilibili search error: {}",s(&data,"message")))}
 Ok(data["data"]["result"].as_array().into_iter().flatten().map(bilibili_item).collect())
}
async fn bilibili_trending(c:&Client)->Result<Vec<MediaItem>,String>{
 let d=get(c,"https://api.bilibili.com/x/web-interface/popular?ps=50&pn=1",&[("Referer","https://www.bilibili.com/".into())]).await?;
 if d["code"].as_i64().unwrap_or(0)!=0{return Err("Bilibili popular API returned an error".into())}
 Ok(d["data"]["list"].as_array().into_iter().flatten().map(bilibili_item).collect())
}

fn bilibili_item(v:&Value)->MediaItem{
 let idv=s(v,"bvid");let title=strip_html(&s(v,"title"));
 let url=if !s(v,"arcurl").is_empty(){s(v,"arcurl")}else{format!("https://www.bilibili.com/video/{idv}/")};
 let creator=if s(v,"author").is_empty(){s(&v["owner"],"name")}else{s(v,"author")};
 let mut m=item("bilibili",idv.clone(),title,creator,url);
 m.embed_url=Some(format!("https://player.bilibili.com/player.html?bvid={idv}&high_quality=1"));
 let pic=s(v,"pic");
 m.thumbnail=Some(if pic.starts_with("//"){format!("https:{pic}")}else{pic.replace("http://","https://")});
 let description=if s(v,"description").is_empty(){s(v,"desc")}else{s(v,"description")};
 m.description=Some(description);
 m.duration_seconds=n(v,"duration").or_else(||parse_clock(&s(v,"duration")));
 m.views=n(v,"play").or_else(||n(&v["stat"],"view"));
 m.likes=n(v,"like").or_else(||n(&v["stat"],"like"));
 m.tags=Some(s(v,"tag").split([',','，']).filter(|x|!x.is_empty()).map(str::to_owned).collect()).filter(|x: &Vec<String>|!x.is_empty());
 m.published_at=v["pubdate"].as_i64().and_then(|t|chrono::DateTime::from_timestamp(t,0)).map(|d|d.to_rfc3339());
 m.kind=kind(m.duration_seconds,false);m
}
fn strip_html(value:&str)->String{
 let mut out=String::new();let mut inside=false;
 for ch in value.chars(){if ch=='<'{inside=true}else if ch=='>'&&inside{inside=false}else if !inside{out.push(ch)}}
 clean_text(&out)
}

async fn vimeo_feed(c:&Client,filter:&str,country:&str,cfg:&ProviderConfig)->Result<Vec<MediaItem>,String>{
 let token=key(cfg,"VIMEO_ACCESS_TOKEN")?;
 let sort=match filter{"latest"=>"date",_=>"plays"};
 let keyword=crate::catalog::country_config::get(country).keyword;
 let mut params=vec![("per_page","30".to_string()),("sort",sort.to_string()),("direction","desc".to_string())];
 if country!="WORLD"&&!keyword.is_empty(){params.push(("query",keyword));}
 let url=search_url("https://api.vimeo.com/videos",&params);
 let data=get(c,&url,&[("Authorization",format!("Bearer {token}")),("Accept","application/vnd.vimeo.*+json;version=3.4".into())]).await?;
 Ok(data["data"].as_array().into_iter().flatten().map(|v|{
  let uri=s(v,"uri");let idv=uri.rsplit('/').next().unwrap_or("").to_string();
  let mut m=item("vimeo",idv.clone(),s(v,"name"),s(&v["user"],"name"),if s(v,"link").is_empty(){format!("https://vimeo.com/{idv}")}else{s(v,"link")});
  m.embed_url=Some(format!("https://player.vimeo.com/video/{idv}"));m.duration_seconds=n(v,"duration");
  m.views=n(&v["stats"],"plays");m.likes=n(&v["metadata"]["connections"]["likes"],"total");
  m.description=Some(s(v,"description"));m.published_at=Some(if s(v,"release_time").is_empty(){s(v,"created_time")}else{s(v,"release_time")});
  m.thumbnail=v["pictures"]["sizes"].as_array().and_then(|a|a.iter().find(|x|n(x,"width").unwrap_or(0)>=640).or_else(||a.last())).map(|x|s(x,"link"));
  m.kind=kind(m.duration_seconds,false);m
 }).collect())
}

async fn feed_provider(c:&Client,id:&str,filter:&str,country:&str,cfg:&ProviderConfig)->Result<Vec<MediaItem>,String>{
 match id {
 "youtube"=>youtube_feed(c,filter,country,cfg).await,
 "twitch" if filter=="live"=>twitch_live(c,cfg).await,
 "bilibili" if filter=="trending"=>bilibili_trending(c).await,
 "vimeo"=>vimeo_feed(c,filter,country,cfg).await,
 "odysee" if country=="WORLD"=>{let order=match filter{"trending"=>"trending_group","latest"=>"release_time","popular"=>"effective_amount",_=>"trending_group"};odysee_claims(c,None,Some(order)).await},
 "niconico" if country=="WORLD"||country=="JP"=>niconico_query(c,"",false).await,
 "niconico"=>Ok(vec![]),
 "odysee"=>Ok(vec![]),
 "tiktok" if filter=="trending"||filter=="shorts"=>{let mut items=tiktok_trending(c).await?;if filter=="shorts"{items.retain(|x|x.kind=="short")}Ok(items)},
 "instagram-reels" if filter=="trending"||filter=="shorts"=>{let mut items=instagram_trending(c).await?;if filter=="shorts"{items.retain(|x|x.kind=="short")}Ok(items)},
 "x-video" if filter=="latest"=>x_search(c,"",country,cfg).await,
 "youtube_legacy" if filter=="trending"=>{let key=key(cfg,"YOUTUBE_API_KEY")?;let url=search_url("https://www.googleapis.com/youtube/v3/videos",&[("part","snippet,statistics,contentDetails".into()),("chart","mostPopular".into()),("regionCode",country.into()),("maxResults","50".into()),("key",key)]);let d=get(c,&url,&[]).await?;Ok(d["items"].as_array().into_iter().flatten().map(|v|{let idv=s(v,"id");let sn=&v["snippet"];let mut m=item(id,idv.clone(),s(sn,"title"),s(sn,"channelTitle"),format!("https://youtube.com/watch?v={idv}"));m.embed_url=Some(format!("https://youtube.com/embed/{idv}"));m.thumbnail=sn["thumbnails"]["high"]["url"].as_str().map(str::to_owned);m.views=n(&v["statistics"],"viewCount");m.duration_seconds=parse_iso_duration(v["contentDetails"]["duration"].as_str().unwrap_or(""));m.kind=kind(m.duration_seconds,false);m.published_at=Some(s(sn,"publishedAt"));m}).collect())}
 "dailymotion"=>{let sort=match filter{"trending"=>"trending","latest"=>"recent","popular"=>"visited",_=>"trending"};let url=search_url("https://api.dailymotion.com/videos",&[("sort",sort.into()),("country",if country=="WORLD"{String::new()}else{country.into()}),("limit","30".into()),("fields","id,title,description,owner.screenname,thumbnail_480_url,duration,views_total,likes_total,created_time".into())]);let d=get(c,&url,&[]).await?;Ok(d["list"].as_array().into_iter().flatten().map(|v|dailymotion_item(v,cfg)).collect())}
 "reddit-video"=>{let sort=match filter{"latest"=>"new","popular"=>"top",_=>"hot"};let subreddit=crate::catalog::country_config::get(country).reddit_subs.join("+");let url=search_url(&format!("https://www.reddit.com/r/{subreddit}/{sort}.json"),&[("limit","50".into()),("raw_json","1".into())]);let d=get(c,&url,&[("User-Agent","OmniVid/0.2 by OmniVidAggregator".into())]).await?;Ok(d["data"]["children"].as_array().into_iter().flatten().filter_map(|x|{let p=&x["data"];if p["over_18"].as_bool().unwrap_or(false)||!p["is_video"].as_bool().unwrap_or(false){return None;}let idv=s(p,"id");let mut m=item(id,idv.clone(),s(p,"title"),s(p,"subreddit_name_prefixed"),format!("https://reddit.com{}",s(p,"permalink")));m.views=n(p,"score");m.likes=n(p,"score");m.published_at=n(p,"created_utc").and_then(|t|chrono::DateTime::from_timestamp(t as i64,0)).map(|d|d.to_rfc3339());let video=&p["media"]["reddit_video"];m.duration_seconds=n(video,"duration");let vertical=n(video,"height").unwrap_or(0)>n(video,"width").unwrap_or(0);m.kind=if vertical&&m.duration_seconds.is_some_and(|d|d<=180){"short".into()}else{"long".into()};m.note=Some("Playback opens on Reddit when embedding is unavailable.".into());Some(m)}).filter(|m|filter!="shorts"||m.kind=="short").collect())}
 "peertube"=>{let mut out=Vec::new();for host in ["framatube.org","peertube.tv","tube.tchncs.de","video.blender.org"]{let sort=match filter{"latest"=>"-publishedAt","popular"| "live"=>"-views",_=>"-trending"};let live=if filter=="live"{"true".into()}else{String::new()};let url=search_url(&format!("https://{host}/api/v1/videos"),&[("count","15".into()),("sort",sort.into()),("isLive",live)]);if let Ok(d)=get(c,&url,&[]).await{for v in d["data"].as_array().into_iter().flatten(){let idv=s(v,"uuid");let page=s(v,"url");let mut m=item(id,idv.clone(),s(v,"name"),s(&v["channel"],"displayName"),page.clone());m.thumbnail=v["thumbnailPath"].as_str().map(|p|format!("https://{host}{p}"));m.embed_url=v["embedPath"].as_str().map(|p|format!("https://{host}{p}"));m.duration_seconds=n(v,"duration");m.views=n(v,"views");m.likes=n(v,"likes");m.kind=kind(m.duration_seconds,v["isLive"].as_bool().unwrap_or(false));m.is_live=v["isLive"].as_bool().unwrap_or(false);out.push(m);}}}Ok(out)}
 "internet-archive"=>{let sort=if filter=="latest"{"publicdate desc"}else{"downloads desc"};let languages=crate::catalog::country_config::get(country).archive_languages;let language_clause=if languages.is_empty(){String::new()}else{format!(" AND language:({})",languages.join(" OR "))};let url=search_url("https://archive.org/advancedsearch.php",&[("q",format!("mediatype:movies{language_clause}")),("fl[]","identifier,title,creator,description,date".into()),("rows","30".into()),("sort[]",sort.into()),("output","json".into())]);let d=get(c,&url,&[]).await?;Ok(d["response"]["docs"].as_array().into_iter().flatten().map(|v|{let idv=s(v,"identifier");let mut m=item(id,idv.clone(),s(v,"title"),s(v,"creator"),format!("https://archive.org/details/{idv}"));m.embed_url=Some(format!("https://archive.org/embed/{idv}"));m.description=Some(s(v,"description"));m}).collect())}
 _=>Err("This provider feed has not been ported yet.".into())
 }
}
fn dailymotion_embed_url(id:&str,cfg:&ProviderConfig)->String{
 let player=cfg.keys.get("DAILYMOTION_PLAYER_ID").cloned().or_else(||std::env::var("DAILYMOTION_PLAYER_ID").ok()).filter(|v|!v.trim().is_empty()).unwrap_or_else(||"x8lr5".into());
 format!("https://geo.dailymotion.com/player/{player}.html?video={id}")
}
fn dailymotion_item(v:&Value,cfg:&ProviderConfig)->MediaItem{
 let idv=s(v,"id");let mut m=item("dailymotion",idv.clone(),s(v,"title"),s(v,"owner.screenname"),format!("https://www.dailymotion.com/video/{idv}"));
 m.embed_url=Some(dailymotion_embed_url(&idv,cfg));m.thumbnail=Some(s(v,"thumbnail_480_url"));m.description=Some(s(v,"description"));
 m.duration_seconds=n(v,"duration");m.views=n(v,"views_total");m.likes=n(v,"likes_total");
 m.published_at=n(v,"created_time").and_then(|t|chrono::DateTime::from_timestamp(t as i64,0)).map(|d|d.to_rfc3339());
 m.kind=kind(m.duration_seconds,false);m
}
fn key(cfg:&ProviderConfig,name:&str)->Result<String,String>{cfg.keys.get(name).cloned().or_else(||std::env::var(name).ok()).filter(|s|!s.is_empty()).ok_or_else(||format!("{name} is not configured"))}
fn language(country:&str)->String{crate::catalog::country_config::get(country).languages.first().cloned().unwrap_or_default()}
fn parse_iso_duration(v:&str)->Option<u64>{let re=regex::Regex::new(r"^PT(?:(\d+)H)?(?:(\d+)M)?(?:(\d+)S)?$").ok()?;let c=re.captures(v)?;Some(c.get(1).and_then(|m|m.as_str().parse::<u64>().ok()).unwrap_or(0)*3600+c.get(2).and_then(|m|m.as_str().parse::<u64>().ok()).unwrap_or(0)*60+c.get(3).and_then(|m|m.as_str().parse::<u64>().ok()).unwrap_or(0))}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_ids_are_unique() {
        let mut ids = std::collections::HashSet::new();
        assert!(PROVIDERS.iter().all(|provider| ids.insert(provider.id)));
    }

    #[test]
    fn regional_provider_availability_matches_source_contract() {
        let provider = |id: &str| PROVIDERS.iter().find(|p| p.id == id).unwrap();
        assert!(supports_country(provider("odysee"), "WORLD"));
        assert!(!supports_country(provider("odysee"), "IN"));
        assert!(supports_country(provider("niconico"), "JP"));
        assert!(!supports_country(provider("peertube"), "IN"));
        assert!(supports_country(provider("peertube"), "WORLD"));
        assert!(!supports_country(provider("vimeo"), "IN"));
        assert!(supports_country(provider("dailymotion"), "IN"));
        assert!(!supports_country(provider("niconico"), "IN"));
        assert!(supports_country(provider("internet-archive"), "IN"));
        assert!(!supports_country(provider("internet-archive"), "JP"));
        assert!(supports_country(provider("youtube"), "IN"));
    }

    #[test]
    fn provider_capabilities_are_explicit() {
        let provider = |id: &str| PROVIDERS.iter().find(|p| p.id == id).unwrap();
        assert!(provider("peertube").feeds.contains(&"live"));
        assert!(provider("reddit-video").feeds.contains(&"shorts"));
        assert!(!provider("twitch").search);
        assert!(provider("vimeo").required_env.contains(&"VIMEO_ACCESS_TOKEN"));
    }

    #[test]
    fn provider_status_includes_all_catalogued_providers() {
        assert_eq!(status().len(), 13);
        assert!(status().iter().any(|p| p.id == "odysee" && p.countries == serde_json::json!(["WORLD"])));
    }
}

#[cfg(test)]
mod bilibili_tests {
    use super::*;

    #[test]
    fn extracts_wbi_key_from_asset_url() {
        assert_eq!(bilibili_key_from_url("https://i0.hdslb.com/bfs/wbi/abc123.png"), "abc123");
    }

    #[test]
    fn derives_a_32_character_mixin_key() {
        let key=bilibili_mixin_key("0123456789abcdef0123456789abcdef","fedcba9876543210fedcba9876543210");
        assert_eq!(key.len(),32);
    }

    #[test]
    fn signs_sorted_wbi_parameters() {
        let signed=bilibili_wbi_sign(&[("keyword","rust video".into()),("search_type","video".into())],"0123456789abcdef0123456789abcdef",1_700_000_000);
        assert_eq!(signed.last().unwrap().0,"w_rid");
        assert_eq!(signed.iter().find(|(k,_)|k=="wts").unwrap().1,"1700000000");
        assert_eq!(signed.iter().find(|(k,_)|k=="w_rid").unwrap().1.len(),32);
        assert!(signed.windows(2).take(signed.len()-2).all(|w|w[0].0<=w[1].0));
    }

    #[test]
    fn maps_bilibili_popular_and_search_shapes() {
        let popular=serde_json::json!({"bvid":"BV1x","title":"<em>Rust</em> video","owner":{"name":"Creator"},"stat":{"view":1200,"like":90},"duration":75,"pic":"//i.example/thumb.jpg","desc":"Description"});
        let item=bilibili_item(&popular);
        assert_eq!(item.title,"Rust video");
        assert_eq!(item.creator,"Creator");
        assert_eq!(item.views,Some(1200));
        assert_eq!(item.likes,Some(90));
        assert_eq!(item.duration_seconds,Some(75));
        assert_eq!(item.thumbnail.as_deref(),Some("https://i.example/thumb.jpg"));
    }
}

#[cfg(test)]
mod dailymotion_tests {
    use super::*;

    #[test]
    fn uses_the_public_default_dailymotion_player_id() {
        let config=ProviderConfig::default();
        assert_eq!(dailymotion_embed_url("video123",&config),"https://geo.dailymotion.com/player/x8lr5.html?video=video123");
    }

    #[test]
    fn uses_a_profile_specific_dailymotion_player_id() {
        let mut config=ProviderConfig::default();
        config.keys.insert("DAILYMOTION_PLAYER_ID".into(),"custom-player".into());
        assert_eq!(dailymotion_embed_url("video123",&config),"https://geo.dailymotion.com/player/custom-player.html?video=video123");
    }

    #[test]
    fn exposes_dailymotion_player_id_as_optional_configuration() {
        let dailymotion=status().into_iter().find(|p|p.id=="dailymotion").unwrap();
        assert!(dailymotion.required_env.is_empty());
        assert!(dailymotion.optional_env.contains(&"DAILYMOTION_PLAYER_ID".to_string()));
    }
}

#[cfg(test)]
mod media_kind_tests {
    use super::*;
    #[test]
    fn classifies_short_form_up_to_three_minutes() {
        assert_eq!(kind(Some(60),false),"short");
        assert_eq!(kind(Some(180),false),"short");
        assert_eq!(kind(Some(181),false),"long");
        assert_eq!(kind(None,true),"live");
    }
}
