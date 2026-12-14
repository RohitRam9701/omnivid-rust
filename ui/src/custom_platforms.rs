use gloo_net::http::Request;
use leptos::{prelude::*,task::spawn_local};
use serde::{Deserialize,Serialize};

#[derive(Clone,Debug,Deserialize,PartialEq)]
#[serde(rename_all="camelCase")]
struct CustomPlatform{id:String,name:String,url:String,icon:Option<String>,color:Option<String>,categories:Vec<String>,country:Option<String>,region:Option<String>,access:String}
#[derive(Deserialize)]struct PlatformResponse{platforms:Vec<CustomPlatform>}
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct PlatformBody{name:String,url:String,icon:Option<String>,color:Option<String>,categories:Vec<String>,country:Option<String>,region:Option<String>,access:String}

fn profile_id()->Option<String>{web_sys::window()?.session_storage().ok()??.get_item("omnivid.profileId").ok()?}
async fn fetch_platforms(profile:&str)->Result<Vec<CustomPlatform>,String>{
 let response=Request::get(&format!("/api/profiles/{profile}/platforms")).send().await.map_err(|e|e.to_string())?;
 if !response.ok(){return Err(format!("Custom platform request failed: HTTP {}",response.status()))}
 Ok(response.json::<PlatformResponse>().await.map_err(|e|e.to_string())?.platforms)
}
async fn save_platform(profile:&str,id:Option<&str>,body:&PlatformBody)->Result<(),String>{
 let raw=serde_json::to_string(body).map_err(|e|e.to_string())?;
 let url=if let Some(id)=id{format!("/api/profiles/{profile}/platforms/{id}")}else{format!("/api/profiles/{profile}/platforms")};
 let request=if id.is_some(){Request::put(&url)}else{Request::post(&url)}.header("Content-Type","application/json").body(raw).map_err(|e|e.to_string())?;
 let response=request.send().await.map_err(|e|e.to_string())?;
 if response.ok(){Ok(())}else{Err(format!("Save failed: HTTP {}",response.status()))}
}
async fn delete_platform(profile:&str,id:&str)->Result<(),String>{
 let response=Request::delete(&format!("/api/profiles/{profile}/platforms/{id}")).send().await.map_err(|e|e.to_string())?;
 if response.ok(){Ok(())}else{Err(format!("Delete failed: HTTP {}",response.status()))}
}

#[component]
pub fn CustomPlatformsPanel(active_profile_id:ReadSignal<Option<String>>)->impl IntoView{
 let (platforms,set_platforms)=signal(Vec::<CustomPlatform>::new());
 let (editing,set_editing)=signal(None::<String>);
 let (name,set_name)=signal(String::new());let (url,set_url)=signal(String::new());
 let (icon,set_icon)=signal(String::new());let (color,set_color)=signal("#4f9d82".to_string());
 let (categories,set_categories)=signal(String::new());let (country,set_country)=signal(String::new());
 let (region,set_region)=signal(String::new());let (access,set_access)=signal("link".to_string());
 let (busy,set_busy)=signal(false);let (error,set_error)=signal(String::new());let (notice,set_notice)=signal(String::new());
 let refresh=move ||{let Some(profile)=profile_id()else{set_platforms.set(Vec::new());set_error.set("Choose a profile first.".into());return};set_busy.set(true);set_error.set(String::new());spawn_local(async move{match fetch_platforms(&profile).await{Ok(v)=>set_platforms.set(v),Err(e)=>set_error.set(e)}set_busy.set(false);});};
 Effect::new(move |_|{let _=active_profile_id.get();refresh();});
 let reset=move ||{set_editing.set(None);set_name.set(String::new());set_url.set(String::new());set_icon.set(String::new());set_color.set("#4f9d82".into());set_categories.set(String::new());set_country.set(String::new());set_region.set(String::new());set_access.set("link".into());};
 let save=move |_|{let Some(profile)=profile_id()else{set_error.set("Choose a profile first.".into());return};let platform_name=name.get().trim().to_string();let platform_url=url.get().trim().to_string();if platform_name.is_empty()||platform_url.is_empty(){set_error.set("Platform name and URL are required.".into());return}
 let id=editing.get();let body=PlatformBody{name:platform_name,url:platform_url,icon:if icon.get().trim().is_empty(){None}else{Some(icon.get())},color:if color.get().is_empty(){None}else{Some(color.get())},categories:categories.get().split(',').map(str::trim).filter(|v|!v.is_empty()).map(str::to_owned).collect(),country:if country.get().is_empty(){None}else{Some(country.get())},region:if region.get().is_empty(){None}else{Some(region.get())},access:access.get()};
 set_busy.set(true);set_error.set(String::new());spawn_local(async move{match save_platform(&profile,id.as_deref(),&body).await{Ok(_)=>{set_notice.set("Custom platform saved.".into());reset();refresh();},Err(e)=>set_error.set(e)}set_busy.set(false);});
 };
 let edit=move |platform:CustomPlatform|{set_editing.set(Some(platform.id));set_name.set(platform.name);set_url.set(platform.url);set_icon.set(platform.icon.unwrap_or_default());set_color.set(platform.color.unwrap_or_else(||"#4f9d82".into()));set_categories.set(platform.categories.join(", "));set_country.set(platform.country.unwrap_or_default());set_region.set(platform.region.unwrap_or_default());set_access.set(platform.access);};
 let remove=move |id:String|{let Some(profile)=profile_id()else{return};set_busy.set(true);set_error.set(String::new());spawn_local(async move{match delete_platform(&profile,&id).await{Ok(_)=>{set_notice.set("Custom platform deleted.".into());refresh();},Err(e)=>set_error.set(e)}set_busy.set(false);});};
 view!{
  <section class="section-detail custom-platforms-panel">
   <div class="eyebrow">"PROFILE DIRECTORY"</div><h2>"Custom platforms"</h2>
   <p>"Add official platform destinations to this profile's directory. A custom entry is a link or API source; adding it does not automatically create a video-search adapter."</p>
   <div class="custom-platform-list">
    <Show when=move || platforms.get().is_empty() fallback=|| ()><p class="setting-note">"No custom platforms yet."</p></Show>
    <For each=move || platforms.get() key=|p|p.id.clone() children=move |platform|{
     let edit_value=platform.clone();let delete_id=platform.id.clone();
     view!{<article class="category-admin-row"><span>{platform.icon.clone().unwrap_or_else(||"▦".into())}</span><div><strong>{platform.name.clone()}</strong><small>{platform.url.clone()}</small><small>{format!("{} · {}",platform.access,platform.categories.join(", "))}</small></div><button class="secondary" disabled=move || busy.get() on:click=move |_|edit(edit_value.clone())>"Edit"</button><button class="secondary danger" disabled=move || busy.get() on:click=move |_|remove(delete_id.clone())>"Delete"</button></article>}
    }/>
   </div>
   <div class="section-form"><h3>{move || if editing.get().is_some(){"Edit platform"}else{"Add platform"}}</h3>
    <label>"Platform name"<input maxlength="80" prop:value=move || name.get() on:input=move |ev|set_name.set(event_target_value(&ev))/></label>
    <label>"Official URL"<input type="url" placeholder="https://example.com" prop:value=move || url.get() on:input=move |ev|set_url.set(event_target_value(&ev))/></label>
    <label>"Icon"<input maxlength="32" prop:value=move || icon.get() on:input=move |ev|set_icon.set(event_target_value(&ev))/></label>
    <label>"Color"<input type="color" prop:value=move || color.get() on:input=move |ev|set_color.set(event_target_value(&ev))/></label>
    <label>"Categories (comma separated)"<input prop:value=move || categories.get() on:input=move |ev|set_categories.set(event_target_value(&ev))/></label>
    <label>"Country code (optional)"<input maxlength="2" placeholder="IN" prop:value=move || country.get() on:input=move |ev|set_country.set(event_target_value(&ev).to_uppercase())/></label>
    <label>"Region (optional)"<input maxlength="80" prop:value=move || region.get() on:input=move |ev|set_region.set(event_target_value(&ev))/></label>
    <label>"Access type"<select prop:value=move || access.get() on:change=move |ev|set_access.set(event_target_value(&ev))><option value="link">"Official link"</option><option value="api">"API"</option></select></label>
    <div class="account-actions"><button class="primary" disabled=move || busy.get() on:click=save>"Save platform"</button><button class="secondary" on:click=move |_|reset()>"New / Cancel"</button><button class="secondary" on:click=move |_|refresh()>"Refresh"</button></div>
    <p class="setting-note">{move || error.get()}</p><p class="setting-note">{move || notice.get()}</p>
   </div>
  </section>
 }
}
