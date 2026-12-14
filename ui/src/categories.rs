use gloo_net::http::Request;
use leptos::{prelude::*,task::spawn_local};
use serde::{Deserialize,Serialize};

#[derive(Clone,Debug,Deserialize,PartialEq)]
#[serde(rename_all="camelCase")]
struct Category{id:String,name:String,icon:String,color:String,description:String,subcategories:Vec<serde_json::Value>}
#[derive(Deserialize)]struct CategoryResponse{categories:Vec<Category>}
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct CategoryBody{id:Option<String>,name:String,icon:String,color:String,description:String,subcategories:Vec<serde_json::Value>}

fn profile_id()->Option<String>{web_sys::window()?.session_storage().ok()??.get_item("omnivid.profileId").ok()?}
async fn fetch_categories(profile:&str)->Result<Vec<Category>,String>{
 let response=Request::get(&format!("/api/profiles/{profile}/categories")).send().await.map_err(|e|e.to_string())?;
 if !response.ok(){return Err(format!("Category request failed: HTTP {}",response.status()))}
 Ok(response.json::<CategoryResponse>().await.map_err(|e|e.to_string())?.categories.into_iter().filter(|c|c.id.starts_with("custom-")).collect())
}
async fn save_category(profile:&str,id:Option<&str>,body:&CategoryBody)->Result<(),String>{
 let raw=serde_json::to_string(body).map_err(|e|e.to_string())?;
 let url=if let Some(id)=id{format!("/api/profiles/{profile}/categories/{id}")}else{format!("/api/profiles/{profile}/categories")};
 let request=if id.is_some(){Request::put(&url)}else{Request::post(&url)}.header("Content-Type","application/json").body(raw).map_err(|e|e.to_string())?;
 let response=request.send().await.map_err(|e|e.to_string())?;
 if response.ok(){Ok(())}else{Err(format!("Save failed: HTTP {}",response.status()))}
}
async fn delete_category(profile:&str,id:&str)->Result<(),String>{
 let response=Request::delete(&format!("/api/profiles/{profile}/categories/{id}")).send().await.map_err(|e|e.to_string())?;
 if response.ok(){Ok(())}else{Err(format!("Delete failed: HTTP {}",response.status()))}
}

#[component]
pub fn CategoriesPanel(active_profile_id:ReadSignal<Option<String>>)->impl IntoView{
 let (categories,set_categories)=signal(Vec::<Category>::new());
 let (editing,set_editing)=signal(None::<String>);
 let (name,set_name)=signal(String::new());let (icon,set_icon)=signal("✦".to_string());
 let (color,set_color)=signal("#4f9d82".to_string());let (description,set_description)=signal(String::new());
 let (busy,set_busy)=signal(false);let (error,set_error)=signal(String::new());let (notice,set_notice)=signal(String::new());
 let refresh=move ||{let Some(profile)=profile_id()else{set_categories.set(Vec::new());set_error.set("Choose a profile first.".into());return};set_busy.set(true);set_error.set(String::new());spawn_local(async move{match fetch_categories(&profile).await{Ok(v)=>set_categories.set(v),Err(e)=>set_error.set(e)}set_busy.set(false);});};
 Effect::new(move |_|{let _=active_profile_id.get();refresh();});
 let reset=move ||{set_editing.set(None);set_name.set(String::new());set_icon.set("✦".into());set_color.set("#4f9d82".into());set_description.set(String::new());};
 let save=move |_|{let Some(profile)=profile_id()else{set_error.set("Choose a profile first.".into());return};let category_name=name.get().trim().to_string();if category_name.is_empty(){set_error.set("Category name is required.".into());return}
 let id=editing.get();let current=id.as_ref().and_then(|id|categories.get().into_iter().find(|c|&c.id==id));
 let body=CategoryBody{id:id.clone(),name:category_name,icon:icon.get(),color:color.get(),description:description.get(),subcategories:current.map(|c|c.subcategories).unwrap_or_default()};
 set_busy.set(true);set_error.set(String::new());spawn_local(async move{match save_category(&profile,id.as_deref(),&body).await{Ok(_)=>{set_notice.set("Custom category saved.".into());reset();refresh();},Err(e)=>set_error.set(e)}set_busy.set(false);});
 };
 let edit=move |category:Category|{set_editing.set(Some(category.id));set_name.set(category.name);set_icon.set(category.icon);set_color.set(category.color);set_description.set(category.description);set_notice.set(String::new());};
 let remove=move |id:String|{let Some(profile)=profile_id()else{return};set_busy.set(true);set_error.set(String::new());spawn_local(async move{match delete_category(&profile,&id).await{Ok(_)=>{set_notice.set("Custom category deleted.".into());refresh();},Err(e)=>set_error.set(e)}set_busy.set(false);});};
 view!{
  <section class="section-detail category-admin">
   <div class="eyebrow">"PROFILE TAXONOMY"</div><h2>"Custom categories"</h2>
   <p>"Add profile-specific subjects alongside the 26 built-in categories. Built-in taxonomy entries remain read-only."</p>
   <div class="category-admin-list">
    <Show when=move || categories.get().is_empty() fallback=|| ()><p class="setting-note">"No custom categories yet."</p></Show>
    <For each=move || categories.get() key=|c|c.id.clone() children=move |category|{
     let edit_value=category.clone();let delete_id=category.id.clone();
     view!{<article class="category-admin-row"><span>{category.icon.clone()}</span><div><strong>{category.name.clone()}</strong><small>{category.description.clone()}</small></div><button class="secondary" disabled=move || busy.get() on:click=move |_|edit(edit_value.clone())>"Edit"</button><button class="secondary danger" disabled=move || busy.get() on:click=move |_|remove(delete_id.clone())>"Delete"</button></article>}
    }/>
   </div>
   <div class="section-form"><h3>{move || if editing.get().is_some(){"Edit category"}else{"Create category"}}</h3>
    <label>"Name"<input maxlength="80" prop:value=move || name.get() on:input=move |ev|set_name.set(event_target_value(&ev))/></label>
    <label>"Icon"<input maxlength="8" prop:value=move || icon.get() on:input=move |ev|set_icon.set(event_target_value(&ev))/></label>
    <label>"Color"<input type="color" prop:value=move || color.get() on:input=move |ev|set_color.set(event_target_value(&ev))/></label>
    <label>"Description"<textarea maxlength="500" prop:value=move || description.get() on:input=move |ev|set_description.set(event_target_value(&ev))></textarea></label>
    <div class="account-actions"><button class="primary" disabled=move || busy.get() on:click=save>"Save category"</button><button class="secondary" on:click=move |_|reset()>"New / Cancel"</button><button class="secondary" on:click=move |_|refresh()>"Refresh"</button></div>
    <p class="setting-note">{move || error.get()}</p><p class="setting-note">{move || notice.get()}</p>
   </div>
  </section>
 }
}
