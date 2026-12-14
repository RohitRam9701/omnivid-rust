use gloo_net::http::Request;
use leptos::{prelude::*,task::spawn_local};
use serde::{Deserialize,Serialize};

#[derive(Clone,Debug,Deserialize,PartialEq)]
#[serde(rename_all="camelCase")]
struct Channel{id:String,name:String,avatar:Option<String>,mode:String,is_active:bool}
#[derive(Deserialize)]struct ChannelResponse{channels:Vec<Channel>}
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct ChannelBody{name:String,avatar:Option<String>,mode:String}
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct ActiveBody{channel_id:String,mode:String}

fn profile_id()->Option<String>{web_sys::window()?.session_storage().ok()??.get_item("omnivid.profileId").ok()?}
async fn fetch_channels(profile:&str,mode:&str)->Result<Vec<Channel>,String>{
 let response=Request::get(&format!("/api/profiles/{profile}/channels?mode={mode}")).send().await.map_err(|e|e.to_string())?;
 if !response.ok(){return Err(format!("Channel request failed: HTTP {}",response.status()))}
 Ok(response.json::<ChannelResponse>().await.map_err(|e|e.to_string())?.channels)
}
async fn send_json(url:&str,method:&str,body:&impl Serialize)->Result<(),String>{
 let raw=serde_json::to_string(body).map_err(|e|e.to_string())?;
 let request=match method{"POST"=>Request::post(url),"PUT"=>Request::put(url),_=>return Err("Unsupported method".into())}.header("Content-Type","application/json").body(raw).map_err(|e|e.to_string())?;
 let response=request.send().await.map_err(|e|e.to_string())?;
 if response.ok(){Ok(())}else{Err(format!("Channel update failed: HTTP {}",response.status()))}
}

#[component]
pub fn ChannelsPanel(active_profile_id:ReadSignal<Option<String>>)->impl IntoView{
 let (channels,set_channels)=signal(Vec::<Channel>::new());
 let (mode,set_mode)=signal("normal".to_string());
 let (editing,set_editing)=signal(None::<String>);
 let (name,set_name)=signal(String::new());
 let (avatar,set_avatar)=signal(String::new());
 let (busy,set_busy)=signal(false);
 let (error,set_error)=signal(String::new());
 let (notice,set_notice)=signal(String::new());
 let refresh=move ||{
  let Some(profile)=profile_id()else{set_channels.set(Vec::new());set_error.set("Choose a profile first.".into());return};
  let current_mode=mode.get();set_busy.set(true);set_error.set(String::new());
  spawn_local(async move{match fetch_channels(&profile,&current_mode).await{Ok(list)=>set_channels.set(list),Err(e)=>set_error.set(e)}set_busy.set(false);});
 };
 Effect::new(move |_|{let _=active_profile_id.get();let _=mode.get();refresh();});
 let reset=move ||{set_editing.set(None);set_name.set(String::new());set_avatar.set(String::new());};
 let save=move |_|{
  let Some(profile)=profile_id()else{set_error.set("Choose a profile first.".into());return};
  let channel_name=name.get().trim().to_string();if channel_name.is_empty(){set_error.set("Channel name is required.".into());return}
  let current_mode=mode.get();let avatar_value=avatar.get().trim().to_string();let body=ChannelBody{name:channel_name,avatar:if avatar_value.is_empty(){None}else{Some(avatar_value)},mode:current_mode};
  let editing_id=editing.get();let url=if let Some(id)=&editing_id{format!("/api/profiles/{profile}/channels/{id}")}else{format!("/api/profiles/{profile}/channels")};
  let method=if editing_id.is_some(){"PUT"}else{"POST"};
  set_busy.set(true);set_error.set(String::new());
  spawn_local(async move{match send_json(&url,method,&body).await{Ok(_)=>{set_notice.set("Channel saved.".into());reset();refresh();},Err(e)=>set_error.set(e)}set_busy.set(false);});
 };
 let activate=move |id:String|{
  let Some(profile)=profile_id()else{return};let current_mode=mode.get();set_busy.set(true);
  spawn_local(async move{let body=ActiveBody{channel_id:id,mode:current_mode};match send_json(&format!("/api/profiles/{profile}/channels/active"),"PUT",&body).await{Ok(_)=>{set_notice.set("Active channel changed.".into());refresh();},Err(e)=>set_error.set(e)}set_busy.set(false);});
 };
 let remove=move |id:String|{
  let Some(profile)=profile_id()else{return};let current_mode=mode.get();set_busy.set(true);
  spawn_local(async move{let response=Request::delete(&format!("/api/profiles/{profile}/channels/{id}?mode={current_mode}")).send().await;match response{Ok(r)if r.ok()=>{set_notice.set("Channel deleted.".into());refresh();},Ok(r)=>set_error.set(format!("Delete failed: HTTP {}",r.status())),Err(e)=>set_error.set(e.to_string())}set_busy.set(false);});
 };
 let edit=move |channel:Channel|{set_editing.set(Some(channel.id));set_name.set(channel.name);set_avatar.set(channel.avatar.unwrap_or_default());set_notice.set(String::new());};
 view!{
  <section class="section-detail channels-panel">
   <div class="eyebrow">"PROFILE CHANNELS"</div><h2>"Your channels"</h2>
   <p>"Each profile has separate normal and Adult Mode channels. The active channel identifies your own uploaded videos."</p>
   <label class="mode-select">"Channel space"<select prop:value=move || mode.get() on:change=move |ev|{set_mode.set(event_target_value(&ev));reset();}><option value="normal">"Normal"</option><option value="adult">"Adult Mode"</option></select></label>
   <div class="channels-list">
    <Show when=move || channels.get().is_empty() fallback=|| ()><p class="setting-note">"No channels found for this space."</p></Show>
    <For each=move || channels.get() key=|c|c.id.clone() children=move |channel|{
     let activate_id=channel.id.clone();let edit_channel=channel.clone();let delete_id=channel.id.clone();
     view!{<article class="channel-row">
      <span class="channel-avatar">{channel.avatar.clone().unwrap_or_else(||"◉".into())}</span>
      <div class="channel-main"><strong>{channel.name.clone()}</strong><small>{if channel.is_active{"Active channel"}else{"Inactive channel"}}</small></div>
      {if channel.is_active{view!{<span class="active-label">"Active"</span>}.into_any()}else{view!{<button class="secondary" disabled=move || busy.get() on:click=move |_|activate(activate_id.clone())>"Switch"</button>}.into_any()}}
      <button class="secondary" disabled=move || busy.get() on:click=move |_|edit(edit_channel.clone())>"Edit"</button>
      <button class="secondary danger" disabled=move || busy.get()||channels.get().len()<=1 on:click=move |_|remove(delete_id.clone())>"Delete"</button>
     </article>}
    }/>
   </div>
   <div class="section-form">
    <h3>{move || if editing.get().is_some(){"Edit channel"}else{"Create channel"}}</h3>
    <label>"Channel name"<input maxlength="50" prop:value=move || name.get() on:input=move |ev|set_name.set(event_target_value(&ev))/></label>
    <label>"Avatar (emoji or short text)"<input maxlength="12" prop:value=move || avatar.get() on:input=move |ev|set_avatar.set(event_target_value(&ev))/></label>
    <div class="account-actions"><button class="primary" disabled=move || busy.get() on:click=save>"Save channel"</button><button class="secondary" on:click=move |_|reset()>"New / Cancel"</button><button class="secondary" on:click=move |_|refresh()>"Refresh"</button></div>
    <p class="setting-note">{move || error.get()}</p><p class="setting-note">{move || notice.get()}</p>
   </div>
  </section>
 }
}
