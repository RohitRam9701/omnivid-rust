use gloo_net::http::Request;
use leptos::{prelude::*,task::spawn_local};
use serde::{Deserialize,Serialize};

#[derive(Clone,Debug,Deserialize,PartialEq)]
#[serde(rename_all="camelCase")]
struct Section{id:String,name:String,icon:String,description:Option<String>,tags:Vec<String>,category_ids:Vec<String>,video_urls:Vec<serde_json::Value>,sort_order:i32}
#[derive(Deserialize)]struct SectionResponse{sections:Vec<Section>}
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct SectionBody{name:String,icon:String,description:String,tags:Vec<String>,category_ids:Vec<String>,video_urls:Vec<serde_json::Value>,sort_order:i32}

fn profile_id()->Option<String>{web_sys::window()?.session_storage().ok()??.get_item("omnivid.profileId").ok()?}
async fn request_json<T:for<'de>Deserialize<'de>,B:Serialize>(method:&str,url:&str,body:&B)->Result<T,String>{
 let raw=serde_json::to_string(body).map_err(|e|e.to_string())?;
 let req=match method{"POST"=>Request::post(url),"PUT"=>Request::put(url),_=>return Err("Unsupported method".into())};
 let request=req.header("Content-Type","application/json").body(raw).map_err(|e|e.to_string())?;
 let response=request.send().await.map_err(|e|e.to_string())?;
 if !response.ok(){return Err(format!("Request failed: HTTP {}",response.status()))}
 response.json::<T>().await.map_err(|e|e.to_string())
}
async fn fetch_sections(profile:&str)->Result<Vec<Section>,String>{
 let response=Request::get(&format!("/api/profiles/{profile}/sections")).send().await.map_err(|e|e.to_string())?;
 if !response.ok(){return Err(format!("Sections request failed: HTTP {}",response.status()))}
 Ok(response.json::<SectionResponse>().await.map_err(|e|e.to_string())?.sections)
}
async fn delete_section(profile:&str,id:&str)->Result<(),String>{
 let response=Request::delete(&format!("/api/profiles/{profile}/sections/{id}")).send().await.map_err(|e|e.to_string())?;
 if response.ok(){Ok(())}else{Err(format!("Delete failed: HTTP {}",response.status()))}
}

#[component]
pub fn SectionsPanel(active_profile_id:ReadSignal<Option<String>>)->impl IntoView{
 let (sections,set_sections)=signal(Vec::<Section>::new());
 let (editing,set_editing)=signal(None::<String>);
 let (name,set_name)=signal(String::new());
 let (icon,set_icon)=signal("📁".to_string());
 let (description,set_description)=signal(String::new());
 let (tags,set_tags)=signal(String::new());
 let (busy,set_busy)=signal(false);
 let (error,set_error)=signal(String::new());
 let (notice,set_notice)=signal(String::new());

 let refresh=move ||{
  let Some(profile)=profile_id()else{set_sections.set(Vec::new());set_error.set("Choose a profile first.".into());return};
  set_error.set(String::new());set_busy.set(true);
  spawn_local(async move{match fetch_sections(&profile).await{Ok(list)=>set_sections.set(list),Err(e)=>set_error.set(e)}set_busy.set(false);});
 };
 Effect::new(move |_|{let _=active_profile_id.get();refresh();});

 let reset=move ||{set_editing.set(None);set_name.set(String::new());set_icon.set("📁".into());set_description.set(String::new());set_tags.set(String::new());};
 let save=move |_|{
  let Some(profile)=profile_id()else{set_error.set("Choose a profile first.".into());return};
  let section_name=name.get().trim().to_string();if section_name.is_empty(){set_error.set("Section name is required.".into());return}
  let tag_values=tags.get().split(',').map(str::trim).filter(|v|!v.is_empty()).map(str::to_owned).collect::<Vec<_>>();
  let editing_id=editing.get();
  let current=editing_id.as_ref().and_then(|id|sections.get().into_iter().find(|s|&s.id==id));
  let body=SectionBody{name:section_name,icon:icon.get(),description:description.get(),tags:tag_values,category_ids:current.as_ref().map(|s|s.category_ids.clone()).unwrap_or_default(),video_urls:current.as_ref().map(|s|s.video_urls.clone()).unwrap_or_default(),sort_order:current.as_ref().map(|s|s.sort_order).unwrap_or(sections.get().len() as i32)};
  let url=if let Some(id)=editing_id{format!("/api/profiles/{profile}/sections/{id}")}else{format!("/api/profiles/{profile}/sections")};
  let method=if editing.get().is_some(){"PUT"}else{"POST"};
  set_busy.set(true);set_error.set(String::new());
  spawn_local(async move{match request_json::<serde_json::Value,_>(method,&url,&body).await{Ok(_)=>{set_notice.set("Section saved.".into());reset();refresh();},Err(e)=>set_error.set(e)}set_busy.set(false);});
 };
 let move_section=move |id:String,direction:i32|{
  let Some(profile)=profile_id()else{return};
  let mut ordered=sections.get();ordered.sort_by_key(|s|s.sort_order);
  let Some(index)=ordered.iter().position(|s|s.id==id)else{return};
  let target=index as i32+direction;if target<0||target as usize>=ordered.len(){return}
  ordered.swap(index,target as usize);set_busy.set(true);set_error.set(String::new());
  spawn_local(async move{
   for (position,section) in ordered.iter().enumerate(){
    let body=SectionBody{name:section.name.clone(),icon:section.icon.clone(),description:section.description.clone().unwrap_or_default(),tags:section.tags.clone(),category_ids:section.category_ids.clone(),video_urls:section.video_urls.clone(),sort_order:position as i32};
    let url=format!("/api/profiles/{profile}/sections/{}",section.id);
    if let Err(e)=request_json::<serde_json::Value,_>("PUT",&url,&body).await{set_error.set(e);break}
   }
   refresh();set_busy.set(false);
  });
 };
 let remove=move |id:String|{
  let Some(profile)=profile_id()else{return};set_busy.set(true);set_error.set(String::new());
  spawn_local(async move{match delete_section(&profile,&id).await{Ok(_)=>{set_notice.set("Section deleted.".into());refresh();},Err(e)=>set_error.set(e)}set_busy.set(false);});
 };
 let start_edit=move |section:Section|{set_editing.set(Some(section.id));set_name.set(section.name);set_icon.set(section.icon);set_description.set(section.description.unwrap_or_default());set_tags.set(section.tags.join(", "));set_notice.set(String::new());};

 view!{
  <section class="section-detail sections-panel">
   <div class="eyebrow">"PROFILE ORGANIZATION"</div>
   <h2>"Custom sections"</h2>
   <p>"Create and organize profile-specific collections. Sections can hold tags, category links and saved video URLs."</p>
   <div class="sections-list">
    <Show when=move || sections.get().is_empty() fallback=|| ()><p class="setting-note">"No custom sections yet."</p></Show>
    <For each=move || {let mut v=sections.get();v.sort_by_key(|s|s.sort_order);v} key=|s|s.id.clone() children=move |section|{
     let id=section.id.clone();let up_id=section.id.clone();let down_id=section.id.clone();let delete_id=section.id.clone();
     view!{<article class="section-row">
      <span class="section-icon">{section.icon.clone()}</span>
      <div class="section-main"><strong>{section.name.clone()}</strong><small>{section.description.clone().unwrap_or_default()}</small><small>{format!("{} tags · {} video URLs",section.tags.len(),section.video_urls.len())}</small></div>
      <button class="secondary" disabled=move || busy.get() on:click=move |_|move_section(up_id.clone(),-1)>"↑"</button>
      <button class="secondary" disabled=move || busy.get() on:click=move |_|move_section(down_id.clone(),1)>"↓"</button>
      <button class="secondary" disabled=move || busy.get() on:click=move |_|start_edit(section.clone())>"Edit"</button>
      <button class="secondary danger" disabled=move || busy.get() on:click=move |_|remove(delete_id.clone())>"Delete"</button>
     </article>}
    }/>
   </div>
   <div class="section-form">
    <h3>{move || if editing.get().is_some(){"Edit section"}else{"Create section"}}</h3>
    <label>"Name"<input maxlength="60" prop:value=move || name.get() on:input=move |ev|set_name.set(event_target_value(&ev))/></label>
    <label>"Icon"<input maxlength="8" prop:value=move || icon.get() on:input=move |ev|set_icon.set(event_target_value(&ev))/></label>
    <label>"Description"<textarea maxlength="500" prop:value=move || description.get() on:input=move |ev|set_description.set(event_target_value(&ev))></textarea></label>
    <label>"Tags (comma separated)"<input prop:value=move || tags.get() on:input=move |ev|set_tags.set(event_target_value(&ev))/></label>
    <div class="account-actions">
     <button class="primary" disabled=move || busy.get() on:click=save>{move || if busy.get(){"Saving…"}else{"Save section"}}</button>
     <button class="secondary" on:click=move |_|reset()>"New / Cancel"</button>
     <button class="secondary" on:click=move |_|refresh()>"Refresh"</button>
    </div>
    <p class="setting-note">{move || error.get()}</p><p class="setting-note">{move || notice.get()}</p>
   </div>
  </section>
 }
}
