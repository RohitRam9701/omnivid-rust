use gloo_net::http::Request;
use leptos::{prelude::*,task::spawn_local};
use serde::{Deserialize,Serialize};
use crate::domain::media::MediaItem;

#[derive(Clone,Debug,Deserialize,Serialize,PartialEq)]
#[serde(rename_all="camelCase")]
struct PlaylistPayload{name:String,#[serde(default)]video_ids:Vec<String>}
#[derive(Clone,Debug,PartialEq)]
struct Playlist{id:String,payload:PlaylistPayload}
#[derive(Deserialize)]struct LibraryEntry<T>{id:String,payload:T}
#[derive(Deserialize)]struct LibraryResponse<T>{entries:Vec<LibraryEntry<T>>}
#[derive(Serialize)]#[serde(rename_all="camelCase")]
struct CreateBody{mode:String,entry_type:String,subject_id:Option<String>,payload:PlaylistPayload}
#[derive(Serialize)]#[serde(rename_all="camelCase")]
struct UpdateBody{mode:String,payload:PlaylistPayload}

fn profile_id()->Option<String>{web_sys::window()?.session_storage().ok()??.get_item("omnivid.profileId").ok()?}
async fn get_library<T:for<'de>Deserialize<'de>>(profile:&str,mode:&str,entry_type:&str)->Result<Vec<LibraryEntry<T>>,String>{
 let url=format!("/api/profiles/{profile}/library?mode={mode}&type={entry_type}&limit=100");
 let response=Request::get(&url).send().await.map_err(|e|e.to_string())?;
 if !response.ok(){return Err(format!("Library request failed: HTTP {}",response.status()))}
 Ok(response.json::<LibraryResponse<T>>().await.map_err(|e|e.to_string())?.entries)
}
async fn get_playlists(profile:&str,mode:&str)->Result<Vec<Playlist>,String>{
 Ok(get_library::<PlaylistPayload>(profile,mode,"playlist").await?.into_iter().map(|e|Playlist{id:e.id,payload:e.payload}).collect())
}
async fn get_media(profile:&str,mode:&str,entry_type:&str)->Result<Vec<MediaItem>,String>{
 Ok(get_library::<MediaItem>(profile,mode,entry_type).await?.into_iter().map(|e|e.payload).collect())
}
async fn create_playlist(profile:&str,mode:&str,name:String)->Result<(),String>{
 let body=CreateBody{mode:mode.into(),entry_type:"playlist".into(),subject_id:None,payload:PlaylistPayload{name,video_ids:vec![]}};
 let raw=serde_json::to_string(&body).map_err(|e|e.to_string())?;
 let request=Request::post(&format!("/api/profiles/{profile}/library")).header("Content-Type","application/json").body(raw).map_err(|e|e.to_string())?;
 let response=request.send().await.map_err(|e|e.to_string())?;
 if response.ok(){Ok(())}else{Err(format!("Playlist creation failed: HTTP {}",response.status()))}
}
async fn update_playlist(profile:&str,mode:&str,playlist:&Playlist)->Result<(),String>{
 let body=UpdateBody{mode:mode.into(),payload:playlist.payload.clone()};
 let raw=serde_json::to_string(&body).map_err(|e|e.to_string())?;
 let request=Request::put(&format!("/api/profiles/{profile}/library/{}",playlist.id)).header("Content-Type","application/json").body(raw).map_err(|e|e.to_string())?;
 let response=request.send().await.map_err(|e|e.to_string())?;
 if response.ok(){Ok(())}else{Err(format!("Playlist update failed: HTTP {}",response.status()))}
}
async fn delete_playlist(profile:&str,playlist_id:&str)->Result<(),String>{
 let response=Request::delete(&format!("/api/profiles/{profile}/library/{playlist_id}")).send().await.map_err(|e|e.to_string())?;
 if response.ok(){Ok(())}else{Err(format!("Playlist deletion failed: HTTP {}",response.status()))}
}

#[component]
pub fn AddToPlaylist(item:MediaItem,mode:String,active_profile_id:ReadSignal<Option<String>>)->impl IntoView{
 let (playlists,set_playlists)=signal(Vec::<Playlist>::new());
 let (selected,set_selected)=signal(String::new());
 let (notice,set_notice)=signal(String::new());
 let (busy,set_busy)=signal(false);
 let load_mode=mode.clone();let add_mode=mode.clone();
 Effect::new(move |_|{
  let _=active_profile_id.get();
  if let Some(profile)=profile_id(){let m=load_mode.clone();spawn_local(async move{if let Ok(list)=get_playlists(&profile,&m).await{set_playlists.set(list);if let Some(first)=set_playlists.get_untracked().first(){set_selected.set(first.id.clone());}}});}
 });
 let add=move |_|{
  let Some(profile)=profile_id()else{set_notice.set("Sign in and select a profile first.".into());return};
  let Some(mut playlist)=playlists.get().into_iter().find(|p|p.id==selected.get())else{set_notice.set("Create a playlist first.".into());return};
  if playlist.payload.video_ids.contains(&item.id){set_notice.set("This video is already in that playlist.".into());return}
  playlist.payload.video_ids.push(item.id.clone());let m=add_mode.clone();set_busy.set(true);set_notice.set(String::new());
  spawn_local(async move{match update_playlist(&profile,&m,&playlist).await{Ok(_)=>{set_notice.set(format!("Added to {}.",playlist.payload.name));set_playlists.update(|all|if let Some(p)=all.iter_mut().find(|p|p.id==playlist.id){*p=playlist;});},Err(e)=>set_notice.set(e)}set_busy.set(false);});
 };
 view!{
  <div class="add-playlist-row">
   <select prop:value=move || selected.get() on:change=move |ev|set_selected.set(event_target_value(&ev))>
    <option value="">"Select playlist"</option>
    <For each=move || playlists.get() key=|p|p.id.clone() children=move |p|view!{<option value=p.id>{p.payload.name}</option>}/>
   </select>
   <button class="secondary" disabled=move || busy.get()||playlists.get().is_empty() on:click=add>"Add to playlist"</button>
   <small>{move || notice.get()}</small>
  </div>
 }
}

#[component]
pub fn PlaylistsPanel(active_profile_id:ReadSignal<Option<String>>,on_play:Callback<MediaItem>)->impl IntoView{
 let (playlists,set_playlists)=signal(Vec::<Playlist>::new());
 let (mode,set_mode)=signal("normal".to_string());
 let (name,set_name)=signal(String::new());
 let (open_playlist,set_open_playlist)=signal(None::<Playlist>);
 let (detail_items,set_detail_items)=signal(Vec::<MediaItem>::new());
 let (busy,set_busy)=signal(false);
 let (loading_detail,set_loading_detail)=signal(false);
 let (error,set_error)=signal(String::new());
 let (notice,set_notice)=signal(String::new());
 let refresh=move ||{
  let Some(profile)=profile_id()else{set_playlists.set(Vec::new());set_error.set("Choose a profile first.".into());return};
  let m=mode.get();set_busy.set(true);set_error.set(String::new());
  spawn_local(async move{match get_playlists(&profile,&m).await{Ok(list)=>set_playlists.set(list),Err(e)=>set_error.set(e)}set_busy.set(false);});
 };
 Effect::new(move |_|{let _=active_profile_id.get();let _=mode.get();refresh();});
 let create=move |_|{
  let Some(profile)=profile_id()else{set_error.set("Choose a profile first.".into());return};
  let playlist_name=name.get().trim().to_string();if playlist_name.is_empty(){set_error.set("Enter a playlist name.".into());return}
  let m=mode.get();set_busy.set(true);set_error.set(String::new());
  spawn_local(async move{match create_playlist(&profile,&m,playlist_name).await{Ok(_)=>{set_name.set(String::new());set_notice.set("Playlist created.".into());refresh();},Err(e)=>set_error.set(e)}set_busy.set(false);});
 };
 let open=move |playlist:Playlist|{
  let Some(profile)=profile_id()else{return};let m=mode.get();set_open_playlist(Some(playlist.clone()));set_loading_detail(true);set_detail_items(Vec::new());
  spawn_local(async move{
   let mut all=Vec::new();
   for kind in ["saved","liked","watch_history"]{if let Ok(mut items)=get_media(&profile,&m,kind).await{all.append(&mut items);}}
   let mut seen=std::collections::HashSet::new();all.retain(|item|seen.insert(item.id.clone()));
   set_detail_items(all);set_loading_detail(false);
  });
 };
 let remove_playlist=move |id:String|{
  let Some(profile)=profile_id()else{return};set_busy.set(true);let m=mode.get();
  spawn_local(async move{match delete_playlist(&profile,&id).await{Ok(_)=>{set_notice.set("Playlist deleted.".into());set_open_playlist(None);refresh();},Err(e)=>set_error.set(e)}set_busy.set(false);});
 };
 let remove_item=move |video_id:String|{
  let Some(profile)=profile_id()else{return};let Some(mut playlist)=open_playlist.get()else{return};let m=mode.get();
  playlist.payload.video_ids.retain(|id|id!=&video_id);set_busy.set(true);
  spawn_local(async move{match update_playlist(&profile,&m,&playlist).await{Ok(_)=>{set_open_playlist(Some(playlist.clone()));set_notice.set("Video removed from playlist.".into());},Err(e)=>set_error.set(e)}set_busy.set(false);});
 };
 view!{
  <section class="section-detail playlists-panel">
   <div class="eyebrow">"PERSONAL COLLECTION"</div><h2>"Playlists"</h2>
   <p>"Create profile-specific playlists and add videos from the player. Playlists are stored separately for normal and Adult Mode."</p>
   <label class="mode-select">"Library space"<select prop:value=move || mode.get() on:change=move |ev|{set_mode.set(event_target_value(&ev));set_open_playlist(None);}><option value="normal">"Normal"</option><option value="adult">"Adult Mode"</option></select></label>
   <div class="playlist-create"><input placeholder="New playlist name" maxlength="80" prop:value=move || name.get() on:input=move |ev|set_name.set(event_target_value(&ev)) on:keydown=move |ev|if ev.key()=="Enter"{create(())}/><button class="primary" disabled=move || busy.get() on:click=create>"＋ Create"</button></div>
   <div class="playlist-list">
    <Show when=move || playlists.get().is_empty() fallback=|| ()><p class="setting-note">"No playlists yet. Create one above."</p></Show>
    <For each=move || playlists.get() key=|p|p.id.clone() children=move |playlist|{
     let open_value=playlist.clone();let delete_id=playlist.id.clone();
     view!{<article class="playlist-row"><button class="playlist-open" on:click=move |_|open(open_value.clone())><strong>{playlist.payload.name.clone()}</strong><small>{format!("{} videos",playlist.payload.video_ids.len())}</small></button><button class="secondary danger" disabled=move || busy.get() on:click=move |_|remove_playlist(delete_id.clone())>"Delete"</button></article>}
    }/>
   </div>
   <Show when=move || open_playlist.get().is_some() fallback=|| ()>
    <div class="playlist-detail">
     <div class="playlist-detail-head"><strong>{move || open_playlist.get().map(|p|p.payload.name).unwrap_or_default()}</strong><button class="secondary" on:click=move |_|set_open_playlist(None)>"Close"</button></div>
     <Show when=move || loading_detail.get() fallback=|| ()><p class="setting-note">"Loading playlist videos…"</p></Show>
     <For each=move || open_playlist.get().map(|p|p.payload.video_ids).unwrap_or_default() key=|id|id.clone() children=move |video_id|{
      let id_for_remove=video_id.clone();
      let found=detail_items.get().into_iter().find(|item|item.id==video_id);
      view!{<div class="playlist-video-row">
       <div class="playlist-video-meta"><strong>{found.as_ref().map(|i|i.title.clone()).unwrap_or_else(||format!("Video {}",video_id))}</strong><small>{found.as_ref().map(|i|i.creator.clone()).unwrap_or_else(||"Video is no longer in saved/history/liked records.".into())}</small></div>
       {if let Some(item)=found{view!{<button class="secondary" on:click=move |_|on_play.run(item.clone())>"Play"</button>}.into_any()}else{().into_any()}}
       <button class="secondary danger" disabled=move || busy.get() on:click=move |_|remove_item(id_for_remove.clone())>"Remove"</button>
      </div>}
     }/>
    </div>
   </Show>
   <button class="secondary" disabled=move || busy.get() on:click=move |_|refresh()>"Refresh"</button>
   <p class="setting-note">{move || error.get()}</p><p class="setting-note">{move || notice.get()}</p>
  </section>
 }
}
