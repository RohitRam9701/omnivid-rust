mod account;
mod providers;
mod sections;
mod channels;
mod categories;
mod adult_settings;
mod custom_platforms;
mod playlists;
use gloo_net::http::Request;
use leptos::{mount::mount_to_body, prelude::*, task::spawn_local};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all="camelCase")]
struct Country { code:String, name:String, continent:String }
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all="camelCase")]
struct SourceStatus { platform_id:String, name:String, state:String, count:usize, message:Option<String> }
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all="camelCase")]
struct MediaItem {
    id:String, platform_id:String, title:String, creator:String, url:String,
    thumbnail:Option<String>, embed_url:Option<String>, description:Option<String>,
    duration_seconds:Option<u64>, views:Option<u64>, likes:Option<u64>, viewers:Option<u64>,
    published_at:Option<String>, is_live:bool, kind:String, note:Option<String>
}
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all="camelCase")]
struct FeedResponse { items:Vec<MediaItem>, sources:Vec<SourceStatus>, #[serde(default)] error:Option<String> }
#[derive(Clone,Debug,Deserialize)]#[serde(rename_all="camelCase")]struct LibraryEntry{id:String,payload:MediaItem}
#[derive(Deserialize)]struct LibraryResponse{entries:Vec<LibraryEntry>}
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all="camelCase")]
struct CategoryTopic { name:String, sub_related_terms:Vec<String> }
#[derive(Clone, Debug, Deserialize, PartialEq)]
struct CategorySubcategory { id:String, name:String, topics:Vec<CategoryTopic> }
#[derive(Clone, Debug, Deserialize, PartialEq)]
struct CategorySubject { id:String, name:String, icon:String, color:String, description:String, subcategories:Vec<CategorySubcategory> }
#[derive(Deserialize)]struct CategoryResponse{categories:Vec<CategorySubject>}
#[derive(Clone,Debug,Deserialize)]#[serde(rename_all="camelCase")]struct AdultModeStatus{configured:bool,enabled:bool,unlocked:bool,locked:bool}
#[derive(Clone,Debug,Deserialize)]#[serde(rename_all="camelCase")]struct AdultSite{id:String,name:String,url:String,#[serde(default)]categories:Vec<String>,#[serde(default)]kind:String}
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all="camelCase")]
struct PlatformEntry { id:String, name:String, url:String, icon:String, color:String, description:String, access:String, access_note:String }
#[derive(Deserialize)]struct CustomPlatformResponse{platforms:Vec<CustomPlatform>}
#[derive(Deserialize)]#[serde(rename_all="camelCase")]struct CustomPlatform{id:String,name:String,url:String,icon:Option<String>,color:Option<String>,#[serde(default)]categories:Vec<String>,country:Option<String>,access:String}

async fn get_json<T:for<'de> Deserialize<'de>>(url:&str)->Result<T,String>{
    let response=Request::get(url).send().await.map_err(|e|e.to_string())?;
    if !response.ok(){return Err(format!("Request failed: HTTP {}",response.status()));}
    response.json::<T>().await.map_err(|e|e.to_string())
}
async fn post_json<T:for<'de> Deserialize<'de>,B:Serialize>(url:&str,body:&B)->Result<T,String>{
    let body=serde_json::to_string(body).map_err(|e|e.to_string())?;
    let request=Request::post(url).header("Content-Type","application/json").body(body).map_err(|e|e.to_string())?;
    let response=request.send().await.map_err(|e|e.to_string())?;
    if !response.ok(){return Err(format!("Request failed: HTTP {}",response.status()));}
    response.json::<T>().await.map_err(|e|e.to_string())
}
fn profile_id()->Option<String>{
    web_sys::window()?.session_storage().ok()??.get_item("omnivid.profileId").ok()?
}
fn duration(value:Option<u64>)->String{
    let Some(s)=value else{return String::new()};
    if s>=3600{format!("{}:{:02}:{:02}",s/3600,(s%3600)/60,s%60)}else{format!("{}:{:02}",s/60,s%60)}
}
fn load_platforms(country:String,platforms:WriteSignal<Vec<PlatformEntry>>,error:WriteSignal<String>){let endpoint=if country=="WORLD"{"/api/platforms".to_string()}else{format!("/api/platforms/{country}")};spawn_local(async move{let mut result=match get_json::<Vec<PlatformEntry>>(&endpoint).await{Ok(v)=>v,Err(e)=>{error.set(e);return}};if let Some(profile)=profile_id(){match get_json::<CustomPlatformResponse>(&format!("/api/profiles/{profile}/platforms")).await{Ok(data)=>{for p in data.platforms{if p.country.as_ref().is_some_and(|c|country!="WORLD"&&c!=&country){continue}result.push(PlatformEntry{id:format!("custom-{}",p.id),name:p.name,url:p.url,icon:p.icon.unwrap_or_else(||"↗".into()),color:p.color.unwrap_or_else(||"#64748b".into()),description:p.categories.join(", "),access:p.access,access_note:"Custom profile platform".into()});}},Err(e)=>error.set(e)}}platforms.set(result);});}

fn load_library(entry_type:String,mode:String,items:WriteSignal<Vec<MediaItem>>,entry_ids:WriteSignal<HashMap<String,String>>,loading:WriteSignal<bool>,error:WriteSignal<String>){
 let Some(profile)=profile_id()else{error.set("Choose a profile in the account menu first.".into());return};
 loading.set(true);error.set(String::new());
 spawn_local(async move{match get_json::<LibraryResponse>(&format!("/api/profiles/{profile}/library?mode={mode}&type={entry_type}")).await{Ok(data)=>{let mut ids=HashMap::new();let mut videos=Vec::new();for entry in data.entries{ids.insert(entry.payload.id.clone(),entry.id);videos.push(entry.payload);}entry_ids.set(ids);items.set(videos)},Err(e)=>error.set(e)}loading.set(false);});
}
async fn delete_saved(entry_id:String)->Result<(),String>{
 let profile=profile_id().ok_or("Choose a profile first.")?;
 let response=Request::delete(&format!("/api/profiles/{profile}/library/{entry_id}")).send().await.map_err(|e|e.to_string())?;
 if response.ok(){Ok(())}else{Err(format!("Remove failed: HTTP {}",response.status()))}
}


fn load_adult_feed(country:String,filter:String,items:WriteSignal<Vec<MediaItem>>,sources:WriteSignal<Vec<SourceStatus>>,loading:WriteSignal<bool>,error:WriteSignal<String>){let Some(profile)=profile_id()else{error.set("Choose a profile before entering Adult Mode.".into());return};loading.set(true);error.set(String::new());spawn_local(async move{let body=serde_json::json!({"profileId":profile,"filter":filter,"country":country});match post_json::<FeedResponse,_>("/api/adult/feed",&body).await{Ok(data)=>{items.set(data.items);sources.set(data.sources);if let Some(e)=data.error{error.set(e)}},Err(e)=>error.set(e)}loading.set(false);});}
fn load_adult_search(query:String,country:String,items:WriteSignal<Vec<MediaItem>>,sources:WriteSignal<Vec<SourceStatus>>,loading:WriteSignal<bool>,error:WriteSignal<String>){let Some(profile)=profile_id()else{error.set("Choose a profile before searching Adult Mode.".into());return};if query.trim().len()<2{error.set("Enter at least two characters to search.".into());return}loading.set(true);error.set(String::new());spawn_local(async move{let body=serde_json::json!({"profileId":profile,"q":query,"country":country});match post_json::<FeedResponse,_>("/api/adult/search",&body).await{Ok(data)=>{items.set(data.items);sources.set(data.sources);if let Some(e)=data.error{error.set(e)}},Err(e)=>error.set(e)}loading.set(false);});}
fn load_adult_assets(sites:WriteSignal<Vec<AdultSite>>,categories:WriteSignal<Vec<CategorySubject>>,error:WriteSignal<String>){let Some(profile)=profile_id()else{return};spawn_local(async move{match get_json::<Vec<AdultSite>>(&format!("/api/adult/sites?profileId={profile}")).await{Ok(v)=>sites.set(v),Err(e)=>error.set(e)}match get_json::<CategoryResponse>(&format!("/api/adult/categories?profileId={profile}")).await{Ok(v)=>categories.set(v.categories),Err(e)=>error.set(e)}});}

fn load_feed(country:String,filter:String,items:WriteSignal<Vec<MediaItem>>,sources:WriteSignal<Vec<SourceStatus>>,loading:WriteSignal<bool>,error:WriteSignal<String>){
    loading.set(true);error.set(String::new());
    spawn_local(async move{
        let body=serde_json::json!({"filter":filter,"country":country,"profileId":profile_id()});
        match post_json::<FeedResponse,_>("/api/feed",&body).await{
            Ok(data)=>{items.set(data.items);sources.set(data.sources);if let Some(e)=data.error{error.set(e)}},
            Err(e)=>error.set(e)
        }
        loading.set(false);
    });
}
fn load_search(query:String,country:String,items:WriteSignal<Vec<MediaItem>>,sources:WriteSignal<Vec<SourceStatus>>,loading:WriteSignal<bool>,error:WriteSignal<String>){
    if query.trim().len()<2{error.set("Enter at least two characters to search.".into());return;}
    loading.set(true);error.set(String::new());
    spawn_local(async move{
        let body=serde_json::json!({"q":query,"country":country,"profileId":profile_id()});
        match post_json::<FeedResponse,_>("/api/search",&body).await{
            Ok(data)=>{items.set(data.items);sources.set(data.sources);if let Some(e)=data.error{error.set(e)}},
            Err(e)=>error.set(e)
        }
        loading.set(false);
    });
}
async fn add_library_entry(item:MediaItem,entry_type:&str,mode:&str)->Result<(),String>{
 let profile=profile_id().ok_or("Choose a profile in the account menu first.")?;
 let body=serde_json::json!({"mode":mode,"entryType":entry_type,"subjectId":item.id,"payload":item});
 let raw=serde_json::to_string(&body).map_err(|e|e.to_string())?;
 let req=Request::post(&format!("/api/profiles/{profile}/library")).header("Content-Type","application/json").body(raw).map_err(|e|e.to_string())?;
 let response=req.send().await.map_err(|e|e.to_string())?;
 if response.ok(){Ok(())}else{Err(format!("Library update failed: HTTP {}",response.status()))}
}
async fn save_video(item:MediaItem,mode:&str)->Result<(),String>{add_library_entry(item,"saved",mode).await}
async fn like_video(item:MediaItem,mode:&str)->Result<(),String>{add_library_entry(item,"liked",mode).await}
fn open_player(item:MediaItem,selected:WriteSignal<Option<MediaItem>>,selected_mode:WriteSignal<String>,mode:String){
 selected.set(Some(item.clone()));selected_mode.set(mode.clone());
 if profile_id().is_some(){spawn_local(async move{let _=add_library_entry(item,"watch_history",&mode).await;});}
}


#[component]
fn App()->impl IntoView{
    let (country,set_country)=signal("WORLD".to_string());
    let (countries,set_countries)=signal(Vec::<Country>::new());
    let (filter,set_filter)=signal("trending".to_string());
    let (query,set_query)=signal(String::new());
    let (items,set_items)=signal(Vec::<MediaItem>::new());
    let (sources,set_sources)=signal(Vec::<SourceStatus>::new());
    let (categories,set_categories)=signal(Vec::<CategorySubject>::new());
    let (selected_category,set_selected_category)=signal(None::<CategorySubject>);
    let (platforms,set_platforms)=signal(Vec::<PlatformEntry>::new());
    let (custom_platform_name,set_custom_platform_name)=signal(String::new());
    let (custom_platform_url,set_custom_platform_url)=signal(String::new());
    let (custom_platform_categories,set_custom_platform_categories)=signal(String::new());
    let (selected,set_selected)=signal(None::<MediaItem>);
    let (selected_mode,set_selected_mode)=signal("normal".to_string());
    let (loading,set_loading)=signal(false);
    let (error,set_error)=signal(String::new());
    let (notice,set_notice)=signal(String::new());
    let (entry_ids,set_entry_ids)=signal(HashMap::<String,String>::new());
    let (view,set_view)=signal("browse".to_string());
    let (active_profile_id,set_active_profile_id)=signal(None::<String>);
    let (adult_enabled,set_adult_enabled)=signal(false);
    let (adult_unlocked,set_adult_unlocked)=signal(false);
    let (adult_pin,set_adult_pin)=signal(String::new());
    let (adult_unlock_open,set_adult_unlock_open)=signal(false);
    let (adult_sites,set_adult_sites)=signal(Vec::<AdultSite>::new());
    let (adult_categories,set_adult_categories)=signal(Vec::<CategorySubject>::new());

    let c1=country;let f1=filter;let q1=query;let v1=view;let i1=set_items;let s1=set_sources;let l1=set_loading;let e1=set_error;let ids1=set_entry_ids;let au1=adult_unlocked;let p1=active_profile_id;
    Effect::new(move |_|{
        let _profile=p1.get();
        match v1.get().as_str(){
            "browse"=>load_feed(c1.get(),f1.get(),i1,s1,l1,e1),
            "search"=>{let q=q1.get();if q.trim().len()>=2{load_search(q,c1.get(),i1,s1,l1,e1)}},
            "library"|"watch-later"|"manage:library"=>load_library("saved".into(),"normal".into(),i1,ids1,l1,e1),
            "history"=>load_library("watch_history".into(),"normal".into(),i1,ids1,l1,e1),
            "liked"=>load_library("liked".into(),"normal".into(),i1,ids1,l1,e1),
            "adult"=>if au1.get(){load_adult_feed(c1.get(),f1.get(),i1,s1,l1,e1)},
            _=>{}
        }
    });
    let profile_signal=active_profile_id;
    Effect::new(move |_|{
        let _profile=profile_signal.get();
        spawn_local(async move{
            match get_json::<Vec<Country>>("/api/countries").await{Ok(v)=>set_countries.set(v),Err(e)=>set_error.set(e)}
            if let Some(profile)=profile_id(){match get_json::<CategoryResponse>(&format!("/api/profiles/{profile}/categories")).await{Ok(v)=>set_categories.set(v.categories),Err(e)=>set_error.set(e)}}else{match get_json::<Vec<CategorySubject>>("/api/categories").await{Ok(v)=>set_categories.set(v),Err(e)=>set_error.set(e)}}
        });
    });

    Effect::new(move |_|{if let Some(profile)=active_profile_id.get(){spawn_local(async move{match get_json::<AdultModeStatus>(&format!("/api/profiles/{profile}/adult-mode")).await{Ok(status)=>{set_adult_enabled.set(status.configured&&status.enabled);set_adult_unlocked.set(status.unlocked);if status.locked{set_error.set("Adult Mode is temporarily locked after failed PIN attempts.".into())}if status.enabled&&status.unlocked{load_adult_assets(set_adult_sites,set_adult_categories,set_error)}},Err(e)=>{set_adult_enabled.set(false);set_adult_unlocked.set(false);set_error.set(e)}}});}else{set_adult_enabled.set(false);set_adult_unlocked.set(false);}});

    view!{
        <div class="app">
            <header class="topbar">
                <a class="brand" href="/">"omni"<span>"vid"</span></a>
                <div class="top-actions"><span class="edition">"RUST · LEPTOS"</span><account::AccountPanel on_profile_change=Callback::new(move |id|set_active_profile_id.set(id))/><providers::ProviderSettingsPanel/></div>
            </header>
            <div class="layout">
                <aside class="sidebar">
                    <div class="side-label">"DISCOVER"</div>
                    <button class=move || if view.get()=="browse"{"nav active"}else{"nav"} on:click=move |_|set_view.set("browse".into())>"⌂ "<span>"Browse"</span></button>
                    <button class=move || if view.get()=="search"{"nav active"}else{"nav"} on:click=move |_|set_view.set("search".into())>"⌕ "<span>"Search"</span></button>
                    <button class=move || if view.get()=="categories"{"nav active"}else{"nav"} on:click=move |_|set_view.set("categories".into())>"◈ "<span>"Categories"</span></button>
                    <button class=move || if view.get()=="platforms"{"nav active"}else{"nav"} on:click=move |_|{
                        set_view.set("platforms".into());
                        load_platforms(country.get(),set_platforms,set_error);
                    }>"▦ "<span>"Platforms"</span></button>
                    <button class=move || if view.get()=="library"{"nav active"}else{"nav"} on:click=move |_|set_view.set("library".into())>"▤ "<span>"Library"</span></button>
                    <button class=move || if view.get()=="history"{"nav active"}else{"nav"} on:click=move |_|set_view.set("history".into())>"◷ "<span>"History"</span></button>
                    <button class=move || if view.get()=="playlists"{"nav active"}else{"nav"} on:click=move |_|set_view.set("playlists".into())>"▣ "<span>"Playlists"</span></button>
                    <button class=move || if view.get()=="watch-later"{"nav active"}else{"nav"} on:click=move |_|set_view.set("watch-later".into())>"◴ "<span>"Watch later"</span></button>
                    <button class=move || if view.get()=="liked"{"nav active"}else{"nav"} on:click=move |_|set_view.set("liked".into())>"♡ "<span>"Liked videos"</span></button>
                    <button class=move || if view.get()=="my-videos"{"nav active"}else{"nav"} on:click=move |_|set_view.set("my-videos".into())>"⇧ "<span>"My videos"</span></button>
                    <button class=move || if view.get()=="clips"{"nav active"}else{"nav"} on:click=move |_|set_view.set("clips".into())>"▣ "<span>"Clips"</span></button>
                    <div class="side-label">"MANAGE"</div>
                    <button class=move || if view.get()=="manage:library"{"nav active"}else{"nav"} on:click=move |_|set_view.set("manage:library".into())>"▤ "<span>"Saved library"</span></button>
                    <button class=move || if view.get()=="manage:sections"{"nav active"}else{"nav"} on:click=move |_|set_view.set("manage:sections".into())>"▣ "<span>"Custom sections"</span></button>
                    <button class=move || if view.get()=="manage:channels"{"nav active"}else{"nav"} on:click=move |_|set_view.set("manage:channels".into())>"◉ "<span>"Channels"</span></button>
                    <button class=move || if view.get()=="manage:categories"{"nav active"}else{"nav"} on:click=move |_|set_view.set("manage:categories".into())>"✦ "<span>"Custom categories"</span></button>
                    <button class=move || if view.get()=="manage:platforms"{"nav active"}else{"nav"} on:click=move |_|set_view.set("manage:platforms".into())>"▦ "<span>"Custom platforms"</span></button>
                    <button class=move || if view.get()=="manage:adult-settings"{"nav active"}else{"nav"} on:click=move |_|set_view.set("manage:adult-settings".into())>"18+ "<span>"Adult Mode settings"</span></button>
                    <button class=move || if view.get()=="manage:ai"{"nav active"}else{"nav"} on:click=move |_|set_view.set("manage:ai".into())>"✧ "<span>"AI customization"</span></button>
                    <Show when=move || adult_enabled.get() fallback=|| ()>
                        <button class=move || if view.get()=="adult"{"nav active adult-nav"}else{"nav adult-nav"} on:click=move |_|{set_view.set("adult".into());if adult_unlocked.get(){load_adult_assets(set_adult_sites,set_adult_categories,set_error)}else{set_adult_unlock_open.set(true)}}>"18+ "<span>"Adult Mode"</span></button>
                    </Show>

                    <div class="side-label region-label">"REGION"</div>
                    <select on:change=move |ev|set_country.set(event_target_value(&ev))>
                        <option value="WORLD">"Worldwide"</option>
                        <For each=move || countries.get() key=|c|c.code.clone() children=move |c|view!{<option value=c.code>{format!("{} · {}",c.name,c.continent)}</option>}/>
                    </select>
                    <div class="side-label">"FEED TYPE"</div>
                    <div class="feed-filters">
                        {(if view.get()=="adult"{vec!["trending","latest","popular"]}else{vec!["trending","latest","popular","shorts","live"]}).into_iter().map(|f|{
                            let value=f.to_string();let active_value=value.clone();
                            view!{<button class=move || if filter.get()==active_value{"filter active"}else{"filter"} on:click=move |_|{if view.get()!="adult"{set_view.set("browse".into())}set_filter.set(value.clone())}>{f.to_string()}</button>}
                        }).collect_view()}
                    </div>
                    <div class="sidebar-foot">"Rust backend · Leptos UI"<br/><span>"Independent implementation"</span></div>
                </aside>
                <main class="main">
                    <section class="hero">
                        <div><div class="eyebrow">"ONE PLACE FOR VIDEO DISCOVERY"</div><h1>"Explore beyond"<br/><em>"one platform."</em></h1><p>"Search and discover videos across independent platforms in one place."</p></div>
                        <div class="hero-stat"><strong>"195"</strong><span>"COUNTRIES"</span></div>
                    </section>
                    <section class="searchbar">
                        <span>"⌕"</span>
                        <input type="search" placeholder="Search videos across platforms..." prop:value=move || query.get() on:input=move |ev|set_query.set(event_target_value(&ev))/>
                        <button on:click=move |_|{if view.get()=="adult"{load_adult_search(query.get(),country.get(),set_items,set_sources,set_loading,set_error)}else{set_view.set("search".into());load_search(query.get(),country.get(),set_items,set_sources,set_loading,set_error)}}>"Search"</button>
                    </section>
                    <Show when=move || view.get()=="browse"||view.get()=="search"||view.get()=="library"||view.get()=="watch-later"||view.get()=="history"||view.get()=="liked"||view.get()=="manage:library"||view.get()=="adult" fallback=|| ()>
                        <div class="section-head"><div><div class="eyebrow">{move || if view.get()=="adult"{"ADULT MODE · SEPARATE PROFILE SPACE"}else if view.get()=="search"{"UNIFIED SEARCH"}else if view.get()=="history"{"WATCH HISTORY"}else if view.get()=="liked"{"LIKED VIDEOS"}else if view.get()=="library"||view.get()=="watch-later"||view.get()=="manage:library"{"PERSONAL COLLECTION"}else{"YOUR VIDEO FEED"}}</div><h2>{move || if view.get()=="adult"{format!("Adult videos · {}",filter.get())}else if view.get()=="search"{"Search results".to_string()}else if view.get()=="history"{"Watch history".to_string()}else if view.get()=="liked"{"Liked videos".to_string()}else if view.get()=="watch-later"{"Watch later".to_string()}else if view.get()=="library"||view.get()=="manage:library"{"Saved videos".to_string()}else{format!("{} videos",filter.get())}}</h2></div><div class="result-meta">{move || format!("{} results",items.get().len())}</div></div>
                        <div class="sources"><For each=move || sources.get() key=|s|s.platform_id.clone() children=move |s|view!{<span class=move || format!("source-pill {}",s.state)>{format!("{} · {}{}",s.name,if s.state=="ok"{s.count.to_string()}else{s.state.clone()},s.message.as_deref().map(|m|format!(" · {m}")).unwrap_or_default())}</span>}/></div>
                        <p class="setting-note">{move || error.get()}</p>
                        <p class="setting-note">{move || notice.get()}</p>
                        <section class="video-grid">
                            <Show when=move || loading.get() fallback=|| ()><div class="loading">"Loading provider results…"</div></Show>
                            <Show when=move || !loading.get()&&items.get().is_empty() fallback=|| ()><div class="empty">"No videos found. Check provider status or search another term."</div></Show>
                            <For each=move || items.get() key=|v|v.id.clone() children=move |item|{
                                let item_for_player=item.clone();let item_for_save=item.clone();
                                view!{
                                    <article class="video-card">
                                        <div class="thumb">{if let Some(url)=item.thumbnail.clone(){view!{<img src=url alt="" loading="lazy"/>}.into_any()}else{view!{<span>"▶"</span>}.into_any()}}</div>
                                        <div class="video-info">
                                            <div class="video-title" title=item.description.clone().unwrap_or_default()>{item.title.clone()}</div>
                                            <div class="video-creator">{item.creator.clone()}</div>
                                            <div class="video-meta"><span>{if item.is_live{format!("LIVE · {} watching",item.viewers.unwrap_or(0))}else{format!("{} views",item.views.unwrap_or(0))}}</span><span>{duration(item.duration_seconds)}</span></div><div class="video-meta"><span>{item.likes.map(|v|format!("{v} likes")).unwrap_or_default()}</span><span>{item.published_at.clone().unwrap_or_default()}</span></div><div class="platform-tag">{item.kind.to_uppercase()}</div>
                                            <div class="platform-tag">{item.platform_id.to_uppercase()}</div>
                                            <button class="save-btn" on:click=move |_|{let v=item_for_save.clone();let item_id=v.id.clone();let n=set_notice;let current_view=view;let ids=entry_ids;let all_items=set_items;let all_ids=set_entry_ids;let load_error=set_error;let load_state=set_loading;spawn_local(async move{if ["library","watch-later","history","liked","manage:library"].contains(&current_view.get_untracked().as_str()){if let Some(id)=ids.get_untracked().get(&item_id).cloned(){n.set(match delete_saved(id).await{Ok(_)=>"Removed from your library.".into(),Err(e)=>e});let kind=match current_view.get_untracked().as_str(){"history"=>"watch_history","liked"=>"liked",_=>"saved"};load_library(kind.into(),"normal".into(),all_items,all_ids,load_state,load_error);}}else{let mode=if current_view.get_untracked()=="adult"{"adult"}else{"normal"};n.set(match save_video(v,mode).await{Ok(_)=>"Saved to profile library.".into(),Err(e)=>e});}});}>{move || if ["library","watch-later","history","liked","manage:library"].contains(&view.get().as_str()){"Remove"}else{"＋ Save"}}</button>
                                        </div>
                                        <button class="card-open" aria-label="Play video" on:click=move |_|open_player(item_for_player.clone(),set_selected,set_selected_mode,if view.get()=="adult"{"adult".into()}else{"normal".into()})></button>
                                    </article>
                                }
                            }/>
                        </section>
                    </Show>

                    <Show when=move || view.get()=="adult" fallback=|| ()>
                        <section class="adult-mode-content">
                            <div class="adult-banner"><div><div class="eyebrow">"PROFILE-ISOLATED CONTENT"</div><h2>"Adult Mode"</h2><p>"Separate adult catalogue and feed. Access is controlled by this profile's Adult Mode PIN and session unlock."</p></div><span>"18+"</span></div>
                            <div class="section-head"><div><div class="eyebrow">"CURATED SOURCES"</div><h2>"Adult platforms"</h2></div><div class="result-meta">{move || format!("{} listed",adult_sites.get().len())}</div></div>
                            <div class="adult-site-grid"><For each=move || adult_sites.get() key=|s|s.id.clone() children=move |site|view!{<a class="adult-site-card" href=site.url.clone() target="_blank" rel="noopener noreferrer"><strong>{site.name.clone()}</strong><small>{if site.kind=="video"{"Scraper-backed source"}else{"External site"}}{" · "}{site.categories.join(", ")}</small></a>}/></div>
                            <div class="section-head"><div><div class="eyebrow">"ADULT TAXONOMY"</div><h2>"Browse categories"</h2></div></div>
                            <div class="category-grid"><For each=move || adult_categories.get() key=|c|c.id.clone() children=move |category|{let cat=category.clone();view!{<button class="category-card" style:border-color=category.color.clone() on:click=move |_|set_selected_category.set(Some(cat.clone()))><span>{category.icon.clone()}</span><strong>{category.name.clone()}</strong><small>{category.description.clone()}</small></button>}}/></div>
                            {move || selected_category.get().map(|category|view!{<section class="category-detail"><h3>{category.name.clone()}</h3><For each=move || category.subcategories.clone() key=|s|s.id.clone() children=move |sub|view!{<div class="topic-group"><h4>{sub.name.clone()}</h4><For each=move || sub.topics.clone() key=|t|t.name.clone() children=move |topic|{let terms=topic.sub_related_terms.clone();let name=topic.name.clone();view!{<button class="topic-chip" title=terms.join(", ") on:click=move |_|{let q=std::iter::once(name.clone()).chain(terms.clone()).collect::<Vec<_>>().join(" ");set_query.set(q.clone());load_adult_search(q,country.get(),set_items,set_sources,set_loading,set_error)}>{topic.name.clone()}</button>}}/></div>}/></section>})}
                        </section>
                    </Show>

                    <Show when=move || view.get()=="categories" fallback=|| ()>
                        <div class="section-head"><div><div class="eyebrow">"SUBJECT NAVIGATION"</div><h2>"Explore by category"</h2></div></div>
                        <div class="category-grid">
                            <For each=move || categories.get() key=|c|c.id.clone() children=move |category|{
                                let c=category.clone();
                                view!{<button class="category-card" style:border-color=category.color.clone() on:click=move |_|set_selected_category.set(Some(c.clone()))><span>{category.icon.clone()}</span><strong>{category.name.clone()}</strong><small>{category.description.clone()}</small></button>}
                            }/>
                        </div>
                        {move || selected_category.get().map(|category|view!{
                            <section class="category-detail"><h3>{category.name.clone()}</h3>
                                <For each=move || category.subcategories.clone() key=|s|s.id.clone() children=move |sub|{
                                    view!{<div class="topic-group"><h4>{sub.name.clone()}</h4>
                                        <For each=move || sub.topics.clone() key=|t|t.name.clone() children=move |topic|{
                                            let terms=topic.sub_related_terms.clone();let name=topic.name.clone();
                                            view!{<button class="topic-chip" title=terms.join(", ") on:click=move |_|{let q=std::iter::once(name.clone()).chain(terms.clone()).collect::<Vec<_>>().join(" ");set_query.set(q.clone());set_view.set("search".into());load_search(q,country.get(),set_items,set_sources,set_loading,set_error)}>{topic.name.clone()}</button>}
                                        }/>
                                    </div>}
                                }/>
                            </section>
                        })}
                    </Show>
                    <Show when=move || view.get()=="manage:sections" fallback=|| ()><sections::SectionsPanel active_profile_id=active_profile_id/></Show>
                    <Show when=move || view.get()=="manage:platforms" fallback=|| ()><custom_platforms::CustomPlatformsPanel active_profile_id=active_profile_id/></Show>
                    <Show when=move || view.get()=="manage:adult-settings" fallback=|| ()><adult_settings::AdultSettingsPanel active_profile_id=active_profile_id on_status_change=Callback::new(move |(enabled,unlocked)|{set_adult_enabled.set(enabled);set_adult_unlocked.set(unlocked);})/></Show>
                    <Show when=move || view.get()=="manage:categories" fallback=|| ()><categories::CategoriesPanel active_profile_id=active_profile_id/></Show>
                    <Show when=move || view.get()=="manage:channels" fallback=|| ()><channels::ChannelsPanel active_profile_id=active_profile_id/></Show>
                    <Show when=move || view.get()=="playlists" fallback=|| ()><playlists::PlaylistsPanel active_profile_id=active_profile_id on_play=Callback::new(move |(item,mode)|{set_selected_mode.set(mode);set_selected.set(Some(item));}) /></Show>
                    <Show when=move || ["my-videos","clips","manage:ai"].contains(&view.get().as_str()) fallback=|| ()>
                        <section class="section-detail">
                            <div class="eyebrow">"FEATURE PORTING"</div>
                            <h2>{move || match view.get().as_str(){"my-videos"=>"Your videos","clips"=>"Clips","manage:ai"=>"AI customization",_=>"Feature"}}</h2>
                            <p>{move || match view.get().as_str(){"my-videos"=>"Native video upload and storage-provider integration are not ported yet.","clips"=>"Clip creation and time-range editing are not ported yet.","manage:ai"=>"The discovery assistant and AI customization workflow are not ported yet.",_=>""}}</p>
                        </section>
                    </Show>
                    <Show when=move || view.get()=="platforms" fallback=|| ()>
                        <div class="section-head"><div><div class="eyebrow">"DIRECTORY"</div><h2>"Platforms by country"</h2></div></div>
                        <Show when=move || profile_id().is_some() fallback=|| ()>
<div class="custom-platform-form">
<div><strong>"Add a custom platform"</strong><small>"Saved to the selected profile."</small></div>
<input placeholder="Platform name" prop:value=move || custom_platform_name.get() on:input=move |ev|set_custom_platform_name.set(event_target_value(&ev))/>
<input placeholder="https://platform.example" prop:value=move || custom_platform_url.get() on:input=move |ev|set_custom_platform_url.set(event_target_value(&ev))/>
<input placeholder="Categories, separated by commas" prop:value=move || custom_platform_categories.get() on:input=move |ev|set_custom_platform_categories.set(event_target_value(&ev))/>
<button class="primary" on:click=move |_|{let Some(profile)=profile_id()else{return};let name=custom_platform_name.get();let url=custom_platform_url.get();if name.trim().is_empty()||url.trim().is_empty(){set_error.set("Enter a platform name and URL.".into());return}let categories=custom_platform_categories.get().split(',').map(str::trim).filter(|x|!x.is_empty()).map(str::to_owned).collect::<Vec<_>>();let selected_country=country.get();spawn_local(async move{let body=serde_json::json!({"name":name,"url":url,"categories":categories,"access":"link"});match post_json::<serde_json::Value,_>(&format!("/api/profiles/{profile}/platforms"),&body).await{Ok(_)=>{set_custom_platform_name.set(String::new());set_custom_platform_url.set(String::new());set_custom_platform_categories.set(String::new());set_notice.set("Custom platform saved to this profile.".into());load_platforms(selected_country,set_platforms,set_error)},Err(e)=>set_error.set(e)}});}> "Add platform" </button>
</div>
</Show>
<div class="platform-grid"><For each=move || platforms.get() key=|p|p.id.clone() children=move |p|view!{<a class="platform-card" href=p.url target="_blank" rel="noopener noreferrer"><span class="platform-icon" style:background=p.color>{p.icon}</span><span><strong>{p.name}</strong><small title=p.description>{p.access_note}</small></span></a>}/></div>
                    </Show>
                </main>
            </div>

            <Show when=move || adult_unlock_open.get() fallback=|| ()>
                <div class="player-overlay">
                    <div class="adult-unlock-panel">
                        <div class="eyebrow">"RESTRICTED PROFILE AREA"</div><h2>"Unlock Adult Mode"</h2><p>"Enter the separate Adult Mode PIN. This unlock is scoped to the current authenticated session."</p>
                        <input type="password" inputmode="numeric" maxlength="8" placeholder="Adult Mode PIN" prop:value=move || adult_pin.get() on:input=move |ev|set_adult_pin.set(event_target_value(&ev))/>
                        <div class="account-actions"><button class="primary" on:click=move |_|{let Some(profile)=profile_id()else{set_error.set("Choose a profile first.".into());return};let pin=adult_pin.get();spawn_local(async move{let body=serde_json::json!({"pin":pin});match post_json::<serde_json::Value,_>(&format!("/api/profiles/{profile}/adult-mode/unlock"),&body).await{Ok(_)=>{set_adult_unlocked.set(true);set_adult_unlock_open.set(false);set_adult_pin.set(String::new());load_adult_assets(set_adult_sites,set_adult_categories,set_error);load_adult_feed(country.get(),filter.get(),set_items,set_sources,set_loading,set_error)},Err(e)=>set_error.set(e)}});}> "Unlock" </button><button class="secondary" on:click=move |_|set_adult_unlock_open.set(false)>"Cancel"</button></div>
                    </div>
                </div>
            </Show>

            {move || selected.get().map(|item|{let item_for_save=item.clone();let item_for_like=item.clone();view!{
                <div class="player-overlay" on:click=move |_|set_selected.set(None)>
                    <div class="player-panel" on:click=|ev|ev.stop_propagation()>
                        <button class="close" on:click=move |_|set_selected.set(None)>"✕"</button>
                        <h2>{item.title.clone()}</h2>
                        {if let Some(url)=item.embed_url.clone(){view!{<iframe src=url title=item.title.clone() allow="autoplay; encrypted-media; picture-in-picture; fullscreen" allowfullscreen=true></iframe>}.into_any()}else{view!{<p>{item.note.clone().unwrap_or_else(||"This source does not provide an embeddable player.".into())}</p><a class="primary" href=item.url.clone() target="_blank" rel="noopener noreferrer">"Watch on source platform ↗"</a>}.into_any()}}
                        <div class="player-actions">
                            <playlists::AddToPlaylist item=item.clone() mode=selected_mode.get() active_profile_id=active_profile_id/>
                            <button class="primary" on:click=move |_|{let value=item_for_save.clone();let mode=selected_mode.get();spawn_local(async move{set_notice.set(match save_video(value,&mode).await{Ok(_)=>"Saved to Watch later.".into(),Err(e)=>e});});}>"＋ Watch later"</button>
                            <button class="secondary" on:click=move |_|{let value=item_for_like.clone();let mode=selected_mode.get();spawn_local(async move{set_notice.set(match like_video(value,&mode).await{Ok(_)=>"Added to Liked videos.".into(),Err(e)=>e});});}>"♡ Like"</button>
                        </div>
                    </div>
                </div>
            }})}
        </div>
    }
}
fn main(){mount_to_body(||view!{<App/>});}
