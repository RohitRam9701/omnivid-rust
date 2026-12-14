use gloo_net::http::Request;
use leptos::{prelude::*,task::spawn_local};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Clone,Debug,Deserialize,PartialEq)]
#[serde(rename_all="camelCase")]
struct ProviderSetting{
 id:String,name:String,required_env:Vec<String>,optional_env:Vec<String>,feeds:Vec<String>,configured:bool,disabled:bool,
 #[serde(skip)]credentials:HashMap<String,String>,
}
#[derive(Deserialize)]struct ProviderResponse{providers:Vec<ProviderSetting>}
#[derive(Deserialize)]struct TestResult{ok:bool,message:String}

fn profile_id()->Option<String>{web_sys::window()?.session_storage().ok()??.get_item("omnivid.profileId").ok()?}
async fn load_providers(profile:&str)->Result<Vec<ProviderSetting>,String>{
 let response=Request::get(&format!("/api/profiles/{profile}/providers")).send().await.map_err(|e|e.to_string())?;
 if !response.ok(){return Err(format!("Provider settings request failed: HTTP {}",response.status()))}
 let data=response.json::<ProviderResponse>().await.map_err(|e|e.to_string())?;Ok(data.providers)
}
async fn save_provider(profile:&str,provider:&ProviderSetting)->Result<(),String>{
 let body=serde_json::json!({"credentials":provider.credentials,"disabled":provider.disabled});
 let raw=serde_json::to_string(&body).map_err(|e|e.to_string())?;
 let request=Request::put(&format!("/api/profiles/{profile}/providers/{}",provider.id)).header("Content-Type","application/json").body(raw).map_err(|e|e.to_string())?;
 let response=request.send().await.map_err(|e|e.to_string())?;
 if response.ok(){Ok(())}else{Err(format!("Save failed: HTTP {}",response.status()))}
}
async fn clear_provider(profile:&str,provider:&ProviderSetting)->Result<(),String>{
 let body=serde_json::json!({"clearCredentials":true,"disabled":provider.disabled});
 let raw=serde_json::to_string(&body).map_err(|e|e.to_string())?;
 let request=Request::put(&format!("/api/profiles/{profile}/providers/{}",provider.id)).header("Content-Type","application/json").body(raw).map_err(|e|e.to_string())?;
 let response=request.send().await.map_err(|e|e.to_string())?;
 if response.ok(){Ok(())}else{Err(format!("Clear credentials failed: HTTP {}",response.status()))}
}
async fn test_vimeo(keys:HashMap<String,String>)->Result<TestResult,String>{
 let body=serde_json::json!({"providerId":"vimeo","profileId":profile_id(),"keys":keys});
 let raw=serde_json::to_string(&body).map_err(|e|e.to_string())?;
 let request=Request::post("/api/test-connection").header("Content-Type","application/json").body(raw).map_err(|e|e.to_string())?;
 let response=request.send().await.map_err(|e|e.to_string())?;
 response.json::<TestResult>().await.map_err(|e|e.to_string())
}

#[component]
pub fn ProviderSettingsPanel()->impl IntoView{
 let (open,set_open)=signal(false);
 let (providers,set_providers)=signal(Vec::<ProviderSetting>::new());
 let (loading,set_loading)=signal(false);
 let (busy,set_busy)=signal(false);
 let (error,set_error)=signal(String::new());
 let (notice,set_notice)=signal(String::new());
 let (test_result,set_test_result)=signal(String::new());
 let (test_ok,set_test_ok)=signal(false);

 let refresh=move ||{
  let Some(profile)=profile_id()else{set_error.set("Sign in and select a profile before configuring provider keys.".into());return};
  set_loading.set(true);set_error.set(String::new());set_notice.set(String::new());
  spawn_local(async move{match load_providers(&profile).await{Ok(list)=>set_providers.set(list),Err(e)=>set_error.set(e)}set_loading.set(false);});
 };
 view!{
  <>
   <button class="icon-btn" title="Provider settings" on:click=move |_|{set_open.set(true);refresh();}>"⚙"</button>
   <Show when=move || open.get() fallback=|| ()>
    <div class="player-overlay" on:click=move |_|set_open.set(false)>
     <section class="settings-dialog provider-settings-panel" on:click=|ev|ev.stop_propagation()>
      <button class="close" on:click=move |_|set_open.set(false)>"✕"</button>
      <div class="eyebrow">"PROFILE-SCOPED INTEGRATIONS"</div>
      <h2>"Video provider settings"</h2>
      <p>"Credentials are encrypted at rest and isolated by profile. Providers that do not require keys can still be disabled individually."</p>
      <div class="account-actions"><button class="secondary" disabled=move || loading.get() on:click=move |_|refresh()>"Refresh"</button><span class="setting-note">{move || if loading.get(){"Loading providers…".to_string()}else{format!("{} providers",providers.get().len())}}</span></div>
      <Show when=move || !loading.get() fallback=|| ()>
       <div class="provider-settings-list">
        <For each=move || providers.get() key=|p|p.id.clone() children=move |provider|{
         let id=provider.id.clone();let clear_id=provider.id.clone();let field_prefix=provider.id.clone();let value_id=provider.id.clone();let toggle_id=provider.id.clone();
         let envs=provider.required_env.iter().chain(provider.optional_env.iter()).cloned().collect::<Vec<_>>();let is_vimeo=provider.id=="vimeo";
         view!{
          <article class="provider-setting">
           <div class="provider-setting-head">
            <div><strong>{provider.name.clone()}</strong><div class="setting-note">{format!("Feeds: {}",provider.feeds.join(", "))}</div></div>
            <label class="provider-toggle"><input type="checkbox" prop:checked=provider.disabled on:change=move |ev|{let value=event_target_checked(&ev);set_providers.update(|all|if let Some(p)=all.iter_mut().find(|p|p.id==toggle_id){p.disabled=value;});}/>"Disabled"</label>
           </div>
           <div class="setting-note">{move || if provider.configured{"Configured on server or saved for this profile"}else{"Credentials not configured"}}</div>
           <For each=move || envs.clone() key=|key|key.clone() children=move |key|{
            let field_id=format!("provider-{}-{}",field_prefix,key);
            let provider_id=value_id.clone();let provider_id_change=value_id.clone();
            let key_value=key.clone();let key_change=key.clone();
            view!{
             <div class="key-row">
              <label for=field_id.clone()>{key.clone()}</label>
              <input id=field_id type="password" autocomplete="off" placeholder="Enter API key or token" prop:value=move || providers.get().iter().find(|p|p.id==provider_id).and_then(|p|p.credentials.get(&key_value).cloned()).unwrap_or_default() on:input=move |ev|{let value=event_target_value(&ev);set_providers.update(|all|if let Some(p)=all.iter_mut().find(|p|p.id==provider_id_change){p.credentials.insert(key_change.clone(),value);});}/>
             </div>
            }
           }/>
           <div class="provider-actions">
            <button class="primary" disabled=move || busy.get() on:click=move |_|{
             let Some(profile)=profile_id()else{set_error.set("Select a profile first.".into());return};
             let Some(current)=providers.get().into_iter().find(|p|p.id==id)else{return};
             set_busy.set(true);set_error.set(String::new());set_notice.set(String::new());
             spawn_local(async move{match save_provider(&profile,&current).await{Ok(_)=>set_notice.set(format!("{} settings saved.",current.name)),Err(e)=>set_error.set(e)}set_busy.set(false);});
            }>"Save"</button>
            {if !provider.required_env.is_empty()||!provider.optional_env.is_empty(){view!{<button class="secondary" disabled=move || busy.get() on:click=move |_|{
             let Some(profile)=profile_id()else{set_error.set("Select a profile first.".into());return};
             let Some(current)=providers.get().into_iter().find(|p|p.id==clear_id)else{return};
             set_busy.set(true);set_error.set(String::new());set_notice.set(String::new());
             spawn_local(async move{match clear_provider(&profile,&current).await{Ok(_)=>{match load_providers(&profile).await{Ok(list)=>set_providers.set(list),Err(e)=>set_error.set(e)}set_notice.set(format!("{} saved keys cleared.",current.name));},Err(e)=>set_error.set(e)}set_busy.set(false);});
            }>"Clear saved keys"</button>}.into_any()}else{().into_any()}}
            {if is_vimeo{view!{<button class="secondary" disabled=move || busy.get() on:click=move |_|{
             let Some(current)=providers.get().into_iter().find(|p|p.id=="vimeo")else{return};
             set_busy.set(true);set_test_result.set(String::new());
             spawn_local(async move{match test_vimeo(current.credentials).await{Ok(result)=>{set_test_ok.set(result.ok);set_test_result.set(result.message)},Err(e)=>{set_test_ok.set(false);set_test_result.set(e)}}set_busy.set(false);});
            }>"Test Vimeo token"</button>}.into_any()}else{().into_any()}}
           </div>
          </article>
         }
        }/>
       </div>
      </Show>
      <p class="setting-note">{move || error.get()}</p>
      <p class="setting-note">{move || notice.get()}</p>
      <p class=move || if test_ok.get(){"setting-note test-success"}else{"setting-note"}>{move || test_result.get()}</p>
     </section>
    </div>
   </Show>
  </>
 }
}
