use gloo_net::http::Request;
use leptos::{prelude::*,task::spawn_local};
use serde::{Deserialize,Serialize};

#[derive(Clone,Debug,Deserialize,Default)]
#[serde(rename_all="camelCase")]
struct AdultStatus{configured:bool,enabled:bool,unlocked:bool,locked:bool}
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct SetupBody{date_of_birth:String,pin:String}
#[derive(Serialize)]
struct PinBody{pin:String}

fn profile_id()->Option<String>{web_sys::window()?.session_storage().ok()??.get_item("omnivid.profileId").ok()?}
async fn get_status(profile:&str)->Result<AdultStatus,String>{
 let response=Request::get(&format!("/api/profiles/{profile}/adult-mode")).send().await.map_err(|e|e.to_string())?;
 if !response.ok(){return Err(format!("Adult Mode status failed: HTTP {}",response.status()))}
 response.json::<AdultStatus>().await.map_err(|e|e.to_string())
}
async fn post_body(url:&str,body:&impl Serialize)->Result<(),String>{
 let raw=serde_json::to_string(body).map_err(|e|e.to_string())?;
 let request=Request::post(url).header("Content-Type","application/json").body(raw).map_err(|e|e.to_string())?;
 let response=request.send().await.map_err(|e|e.to_string())?;
 if response.ok(){Ok(())}else{Err(format!("Request failed: HTTP {}",response.status()))}
}
async fn delete_url(url:&str)->Result<(),String>{
 let response=Request::delete(url).send().await.map_err(|e|e.to_string())?;
 if response.ok(){Ok(())}else{Err(format!("Request failed: HTTP {}",response.status()))}
}

#[component]
pub fn AdultSettingsPanel(active_profile_id:ReadSignal<Option<String>>,on_status_change:Callback<(bool,bool)>)->impl IntoView{
 let (status,set_status)=signal(AdultStatus::default());
 let (dob,set_dob)=signal(String::new());let (pin,set_pin)=signal(String::new());
 let (busy,set_busy)=signal(false);let (error,set_error)=signal(String::new());let (notice,set_notice)=signal(String::new());
 let (confirm_delete,set_confirm_delete)=signal(false);
 let refresh=move ||{let Some(profile)=profile_id()else{set_status.set(AdultStatus::default());set_error.set("Choose a profile first.".into());on_status_change.run((false,false));return};set_busy.set(true);set_error.set(String::new());spawn_local(async move{match get_status(&profile).await{Ok(value)=>{on_status_change.run((value.enabled,value.unlocked));set_status.set(value)},Err(e)=>set_error.set(e)}set_busy.set(false);});};
 Effect::new(move |_|{let _=active_profile_id.get();refresh();});
 let setup=move |_|{let Some(profile)=profile_id()else{set_error.set("Choose a profile first.".into());return};let date=dob.get();let pin_value=pin.get();if date.is_empty(){set_error.set("Enter your date of birth.".into());return}if pin_value.len()<4||pin_value.len()>8||!pin_value.chars().all(|c|c.is_ascii_digit()){set_error.set("Adult Mode PIN must contain 4 to 8 digits.".into());return}set_busy.set(true);set_error.set(String::new());spawn_local(async move{let body=SetupBody{date_of_birth:date,pin:pin_value};match post_body(&format!("/api/profiles/{profile}/adult-mode"),&body).await{Ok(_)=>{set_notice.set("Adult Mode enabled. Unlock it separately before browsing.".into());set_pin.set(String::new());refresh();},Err(e)=>set_error.set(e)}set_busy.set(false);});};
 let unlock=move |_|{let Some(profile)=profile_id()else{return};let value=pin.get();set_busy.set(true);set_error.set(String::new());spawn_local(async move{let body=PinBody{pin:value};match post_body(&format!("/api/profiles/{profile}/adult-mode/unlock"),&body).await{Ok(_)=>{set_pin.set(String::new());set_notice.set("Adult Mode unlocked for this session.".into());refresh();},Err(e)=>set_error.set(e)}set_busy.set(false);});};
 let reenable=move |_|{let Some(profile)=profile_id()else{return};let value=pin.get();set_busy.set(true);set_error.set(String::new());spawn_local(async move{let body=PinBody{pin:value};match post_body(&format!("/api/profiles/{profile}/adult-mode/re-enable"),&body).await{Ok(_)=>{set_pin.set(String::new());set_notice.set("Adult Mode re-enabled and unlocked.".into());refresh();},Err(e)=>set_error.set(e)}set_busy.set(false);});};
 let disable=move |_|{let Some(profile)=profile_id()else{return};set_busy.set(true);set_error.set(String::new());spawn_local(async move{match delete_url(&format!("/api/profiles/{profile}/adult-mode")).await{Ok(_)=>{set_notice.set("Adult Mode disabled. Its settings are retained.".into());refresh();},Err(e)=>set_error.set(e)}set_busy.set(false);});};
 let remove_data=move |_|{let Some(profile)=profile_id()else{return};set_busy.set(true);set_error.set(String::new());spawn_local(async move{match delete_url(&format!("/api/profiles/{profile}/adult-mode/data")).await{Ok(_)=>{set_notice.set("Adult Mode settings and PIN data deleted.".into());refresh();},Err(e)=>set_error.set(e)}set_busy.set(false);});};
 view!{
  <section class="section-detail adult-settings">
   <div class="eyebrow">"ISOLATED PROFILE SPACE"</div><h2>"Adult Mode settings"</h2>
   <p>"Adult Mode is separate from normal feeds and library entries. It requires a profile PIN and a separate session unlock. Child profiles cannot enable it."</p>
   <Show when=move || !status.get().configured fallback=|| ()>
    <div class="section-form"><h3>"Enable Adult Mode"</h3>
     <label>"Date of birth"<input type="date" prop:value=move || dob.get() on:input=move |ev|set_dob.set(event_target_value(&ev))/></label>
     <label>"Create PIN (4 to 8 digits)"<input type="password" inputmode="numeric" maxlength="8" prop:value=move || pin.get() on:input=move |ev|set_pin.set(event_target_value(&ev))/></label>
     <button class="primary" disabled=move || busy.get() on:click=setup>"Enable Adult Mode"</button>
     <small>"Age eligibility is based on the date of birth you provide. Independent age verification is not implemented."</small>
    </div>
   </Show>
   <Show when=move || status.get().configured fallback=|| ()>
    <div class="adult-status-grid">
     <div><small>"MODE"</small><strong>{move || if status.get().enabled{"Enabled"}else{"Disabled"}}</strong></div>
     <div><small>"SESSION"</small><strong>{move || if status.get().unlocked{"Unlocked"}else if status.get().locked{"Temporarily locked"}else{"Locked"}}</strong></div>
    </div>
    <label>"Adult Mode PIN"<input type="password" inputmode="numeric" maxlength="8" placeholder="Enter PIN" prop:value=move || pin.get() on:input=move |ev|set_pin.set(event_target_value(&ev)) /></label>
    <div class="account-actions">
     <Show when=move || status.get().enabled&&!status.get().unlocked fallback=|| ()><button class="primary" disabled=move || busy.get()||status.get().locked on:click=unlock>"Unlock"</button></Show>
     <Show when=move || !status.get().enabled fallback=|| ()><button class="primary" disabled=move || busy.get()||status.get().locked on:click=reenable>"Re-enable and unlock"</button></Show>
     <Show when=move || status.get().enabled fallback=|| ()><button class="secondary" disabled=move || busy.get() on:click=disable>"Disable"</button></Show>
     <button class="secondary danger" disabled=move || busy.get() on:click=move |_|set_confirm_delete.set(true)>"Delete settings and PIN"</button>
    </div>
   </Show>
   <Show when=move || confirm_delete.get() fallback=|| ()>
    <div class="pin-box"><strong>"Permanently delete Adult Mode data?"</strong><p class="setting-note">"This removes the date of birth, PIN hash and unlock records. It cannot be undone."</p><button class="secondary danger" disabled=move || busy.get() on:click=move |_|{set_confirm_delete.set(false);remove_data(())}>"Confirm deletion"</button><button class="secondary" on:click=move |_|set_confirm_delete.set(false)>"Cancel"</button></div>
   </Show>
   <div class="account-actions"><button class="secondary" disabled=move || busy.get() on:click=move |_|refresh()>"Refresh status"</button></div>
   <p class="setting-note">{move || error.get()}</p><p class="setting-note">{move || notice.get()}</p>
  </section>
 }
}
