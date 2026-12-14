use gloo_net::http::Request;
use leptos::{prelude::*, task::spawn_local};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all="camelCase")]
struct Account { id:String, email:String }
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all="camelCase")]
struct Profile { id:String, name:String, avatar:String, is_child:bool, is_owner:bool, has_pin:bool }
#[derive(Deserialize)]
struct MeResponse { account:Account, profiles:Vec<Profile> }
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct AuthBody { email:String, password:String }
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct NewProfileBody { name:String, is_child:bool }

fn saved_profile_id()->Option<String>{
    web_sys::window()?.session_storage().ok()??.get_item("omnivid.profileId").ok()?
}
fn store_profile_id(id:Option<&str>){
    if let Some(storage)=web_sys::window().and_then(|w|w.session_storage().ok().flatten()){
        if let Some(value)=id{let _=storage.set_item("omnivid.profileId",value);}else{let _=storage.remove_item("omnivid.profileId");}
    }
}
async fn get_json<T:for<'de>Deserialize<'de>>(url:&str)->Result<T,String>{
    let response=Request::get(url).send().await.map_err(|e|e.to_string())?;
    if !response.ok(){return Err(format!("Request failed: HTTP {}",response.status()));}
    response.json::<T>().await.map_err(|e|e.to_string())
}
async fn post_json<T:for<'de>Deserialize<'de>,B:Serialize>(url:&str,body:&B)->Result<T,String>{
    let raw=serde_json::to_string(body).map_err(|e|e.to_string())?;
    let request=Request::post(url).header("Content-Type","application/json").body(raw).map_err(|e|e.to_string())?;
    let response=request.send().await.map_err(|e|e.to_string())?;
    if !response.ok(){return Err(format!("Request failed: HTTP {}",response.status()));}
    response.json::<T>().await.map_err(|e|e.to_string())
}
fn activate_profile(id:String,set_active:WriteSignal<Option<String>>,callback:Callback<Option<String>>,set_open:WriteSignal<bool>){
    store_profile_id(Some(&id));set_active.set(Some(id.clone()));callback.run(Some(id));set_open.set(false);
}
fn refresh_account(
    set_account:WriteSignal<Option<Account>>,
    set_profiles:WriteSignal<Vec<Profile>>,
    set_active:WriteSignal<Option<String>>,
    set_pending:WriteSignal<Option<String>>,
    callback:Callback<Option<String>>,
    set_error:WriteSignal<String>,
){
    spawn_local(async move{
        match get_json::<MeResponse>("/api/me").await{
            Ok(data)=>{
                set_account.set(Some(data.account));
                set_profiles.set(data.profiles.clone());
                let saved=saved_profile_id();
                let chosen=data.profiles.iter().find(|p|Some(p.id.clone())==saved).cloned().or_else(||data.profiles.first().cloned());
                if let Some(profile)=chosen{
                    if profile.has_pin{
                        set_pending.set(Some(profile.id.clone()));
                        set_active.set(None);
                        store_profile_id(None);
                        callback.run(None);
                    }else{
                        store_profile_id(Some(&profile.id));
                        set_active.set(Some(profile.id.clone()));
                        callback.run(Some(profile.id));
                        set_pending.set(None);
                    }
                }else{
                    store_profile_id(None);set_active.set(None);callback.run(None);set_pending.set(None);
                }
            },
            Err(e)=>{set_account.set(None);set_profiles.set(Vec::new());set_active.set(None);store_profile_id(None);callback.run(None);if e.contains("HTTP 401"){set_error.set(String::new())}else{set_error.set(e)}}
        }
    });
}

#[component]
pub fn AccountPanel(on_profile_change:Callback<Option<String>>)->impl IntoView{
    let (open,set_open)=signal(false);
    let (account,set_account)=signal(None::<Account>);
    let (profiles,set_profiles)=signal(Vec::<Profile>::new());
    let (active_id,set_active_id)=signal(None::<String>);
    let (pending_profile,set_pending_profile)=signal(None::<String>);
    let (pending_delete,set_pending_delete)=signal(None::<String>);
    let (email,set_email)=signal(String::new());
    let (password,set_password)=signal(String::new());
    let (register,set_register)=signal(false);
    let (profile_name,set_profile_name)=signal(String::new());
    let (child,set_child)=signal(false);
    let (pin,set_pin)=signal(String::new());
    let (new_pin,set_new_pin)=signal(String::new());
    let (busy,set_busy)=signal(false);
    let (error,set_error)=signal(String::new());

    Effect::new(move |_|refresh_account(set_account,set_profiles,set_active_id,set_pending_profile,on_profile_change,set_error));

    let sign_in=move |_|{
        set_error.set(String::new());set_busy.set(true);
        let body=AuthBody{email:email.get(),password:password.get()};
        let url=if register.get(){"/api/auth/register"}else{"/api/auth/login"};
        spawn_local(async move{
            match post_json::<serde_json::Value,_>(url,&body).await{
                Ok(_)=>{set_password.set(String::new());refresh_account(set_account,set_profiles,set_active_id,set_pending_profile,on_profile_change,set_error);}
                Err(e)=>set_error.set(e)
            }
            set_busy.set(false);
        });
    };
    let add_profile=move |_|{
        let name=profile_name.get().trim().to_string();
        if name.is_empty(){set_error.set("Enter a profile name.".into());return}
        set_error.set(String::new());set_busy.set(true);
        let body=NewProfileBody{name,is_child:child.get()};
        spawn_local(async move{
            match post_json::<serde_json::Value,_>("/api/profiles",&body).await{
                Ok(_)=>{set_profile_name.set(String::new());set_child.set(false);refresh_account(set_account,set_profiles,set_active_id,set_pending_profile,on_profile_change,set_error);}
                Err(e)=>set_error.set(e)
            }
            set_busy.set(false);
        });
    };
    let unlock=move |_|{
        let Some(id)=pending_profile.get()else{return};
        let pin_value=pin.get();
        set_error.set(String::new());set_busy.set(true);
        spawn_local(async move{
            let body=serde_json::json!({"pin":pin_value});
            match post_json::<serde_json::Value,_>(&format!("/api/profiles/{id}/unlock"),&body).await{
                Ok(_)=>{set_pin.set(String::new());set_pending_profile.set(None);activate_profile(id,set_active_id,on_profile_change,set_open);}
                Err(e)=>set_error.set(e)
            }
            set_busy.set(false);
        });
    };
    let save_profile_pin=move |_|{
        let Some(id)=active_id.get()else{set_error.set("Select a profile first.".into());return};
        let value=new_pin.get();
        if value.len()<4||value.len()>12||!value.chars().all(|c|c.is_ascii_digit()){set_error.set("Profile PIN must contain 4 to 12 digits.".into());return}
        set_busy.set(true);set_error.set(String::new());
        spawn_local(async move{
            let body=serde_json::json!({"pin":value});
            let raw=serde_json::to_string(&body).unwrap_or_default();
            let result=Request::put(&format!("/api/profiles/{id}/pin")).header("Content-Type","application/json").body(raw).map_err(|e|e.to_string());
            match result{Ok(req)=>match req.send().await{Ok(response)if response.ok()=>{set_new_pin.set(String::new());refresh_account(set_account,set_profiles,set_active_id,set_pending_profile,on_profile_change,set_error);},Ok(response)=>set_error.set(format!("PIN update failed: HTTP {}",response.status())),Err(e)=>set_error.set(e.to_string())},Err(e)=>set_error.set(e)}
            set_busy.set(false);
        });
    };
    let remove_profile_pin=move |_|{
        let Some(id)=active_id.get()else{return};
        set_busy.set(true);set_error.set(String::new());
        spawn_local(async move{
            let body=serde_json::json!({"pin":null});
            let raw=serde_json::to_string(&body).unwrap_or_default();
            let result=Request::put(&format!("/api/profiles/{id}/pin")).header("Content-Type","application/json").body(raw).map_err(|e|e.to_string());
            match result{Ok(req)=>match req.send().await{Ok(response)if response.ok()=>{set_new_pin.set(String::new());refresh_account(set_account,set_profiles,set_active_id,set_pending_profile,on_profile_change,set_error);},Ok(response)=>set_error.set(format!("PIN removal failed: HTTP {}",response.status())),Err(e)=>set_error.set(e.to_string())},Err(e)=>set_error.set(e)}
            set_busy.set(false);
        });
    };
    let confirm_delete=move |_|{
        let Some(id)=pending_delete.get()else{return};
        set_busy.set(true);set_error.set(String::new());
        spawn_local(async move{
            match Request::delete(&format!("/api/profiles/{id}")).send().await{
                Ok(response)if response.ok()=>{set_pending_delete.set(None);refresh_account(set_account,set_profiles,set_active_id,set_pending_profile,on_profile_change,set_error);},
                Ok(response)=>set_error.set(format!("Profile deletion failed: HTTP {}",response.status())),
                Err(e)=>set_error.set(e.to_string())
            }
            set_busy.set(false);
        });
    };
    let logout=move |_|{
        set_busy.set(true);
        spawn_local(async move{
            let result=Request::post("/api/auth/logout").send().await;
            if let Err(e)=result{set_error.set(e.to_string())}
            store_profile_id(None);set_account.set(None);set_profiles.set(Vec::new());set_active_id.set(None);set_pending_profile.set(None);on_profile_change.run(None);set_open.set(false);set_busy.set(false);
        });
    };

    view!{
        <button class="account-btn" on:click=move |_|{set_error.set(String::new());set_open.set(true);}> 
            {move || active_id.get().and_then(|id|profiles.get().into_iter().find(|p|p.id==id).map(|p|format!("{} · Profiles",p.name))).unwrap_or_else(||"Account / Profiles".into())}
        </button>
        <Show when=move || open.get() fallback=|| ()>
            <div class="player-overlay" on:click=move |_|set_open.set(false)>
                <section class="account-panel" on:click=|ev|ev.stop_propagation()>
                    <button class="close" on:click=move |_|set_open.set(false)>"✕"</button>
                    <div class="eyebrow">"ACCOUNT AND FAMILY PROFILES"</div>
                    <h2>{move || if account.get().is_some(){"Your profiles"}else if register.get(){"Create your OmniVid account"}else{"Sign in to OmniVid"}}</h2>
                    <Show when=move || account.get().is_none() fallback=|| ()>
                        <div class="account-fields">
                            <label>"Email"<input type="email" autocomplete="email" prop:value=move || email.get() on:input=move |ev|set_email.set(event_target_value(&ev))/></label>
                            <label>"Password"<input type="password" autocomplete=move || if register.get(){"new-password"}else{"current-password"} prop:value=move || password.get() on:input=move |ev|set_password.set(event_target_value(&ev))/></label>
                        </div>
                        <div class="account-actions">
                            <button class="primary" disabled=move || busy.get() on:click=sign_in>{move || if busy.get(){"Please wait…"}else if register.get(){"Create account"}else{"Sign in"}}</button>
                            <button class="secondary" on:click=move |_|set_register.update(|v|*v=!*v)>{move || if register.get(){"Use sign in"}else{"Create account"}}</button>
                        </div>
                        <p class="setting-note">"An account stores profiles and saved items on the server. Your provider API keys are encrypted per profile."</p>
                    </Show>
                    <Show when=move || account.get().is_some() fallback=|| ()>
                        <p class="setting-note">{move || account.get().map(|a|a.email).unwrap_or_default()}</p>
                        <div class="profile-list">
                            <For each=move || profiles.get() key=|p|p.id.clone() children=move |profile|{
                                let id=profile.id.clone();let selected=profile.id.clone();let delete_id=profile.id.clone();let can_delete=!profile.is_owner;
                                view!{
                                    <div class="profile-entry">
                                        <button class="profile-card" on:click=move |_|{
                                            if profile.has_pin{set_pending_profile.set(Some(id.clone()));set_pin.set(String::new());}
                                            else{activate_profile(id.clone(),set_active_id,on_profile_change,set_open);}
                                        }>
                                            <strong>{format!("{} {}",profile.avatar,profile.name)}</strong>
                                            <small>{if profile.is_owner{"Owner profile"}else if profile.is_child{"Child profile"}else{"Standard profile"}}{if profile.has_pin{" · PIN protected"}else{""}}</small>
                                            <small>{move || if active_id.get().as_deref()==Some(selected.as_str()){"Active"}else{"Switch profile"}}</small>
                                        </button>
                                        {if can_delete{view!{<button class="secondary danger" on:click=move |_|set_pending_delete.set(Some(delete_id.clone()))>"Delete"</button>}.into_any()}else{().into_any()}}
                                    </div>
                                }
                            }/>
                        </div>                     <Show when=move || pending_delete.get().is_some() fallback=|| ()>
                            <div class="pin-box">
                                <strong>"Delete this profile permanently?"</strong>
                                <p class="setting-note">"This removes its saved library, custom settings, channels and Adult Mode data."</p>
                                <button class="secondary danger" disabled=move || busy.get() on:click=confirm_delete>"Confirm delete"</button>
                                <button class="secondary" on:click=move |_|set_pending_delete.set(None)>"Cancel"</button>
                            </div>
                        </Show>
                        <Show when=move || pending_profile.get().is_some() fallback=|| ()>
                            <div class="pin-box">
                                <strong>"Unlock profile"</strong>
                                <input type="password" inputmode="numeric" maxlength="12" placeholder="Profile PIN" prop:value=move || pin.get() on:input=move |ev|set_pin.set(event_target_value(&ev))/>
                                <button class="primary" disabled=move || busy.get() on:click=unlock>"Unlock"</button>
                            </div>
                        </Show>
                        <div class="account-fields">
                            <label>"New profile name"<input maxlength="32" prop:value=move || profile_name.get() on:input=move |ev|set_profile_name.set(event_target_value(&ev))/></label>
                            <label class="check-label"><input type="checkbox" prop:checked=move || child.get() on:change=move |ev|set_child.set(event_target_checked(&ev))/>"Child profile"</label>
                        </div>
                        <Show when=move || active_id.get().is_some() fallback=|| ()>
                            <div class="pin-box">
                                <strong>{move || if active_id.get().and_then(|id|profiles.get().into_iter().find(|p|p.id==id).map(|p|p.has_pin)).unwrap_or(false){"Change profile PIN"}else{"Set profile PIN"}}</strong>
                                <input type="password" inputmode="numeric" maxlength="12" placeholder="4 to 12 digit PIN" prop:value=move || new_pin.get() on:input=move |ev|set_new_pin.set(event_target_value(&ev))/>
                                <button class="primary" disabled=move || busy.get() on:click=save_profile_pin>"Save PIN"</button>
                                <Show when=move || active_id.get().and_then(|id|profiles.get().into_iter().find(|p|p.id==id).map(|p|p.has_pin)).unwrap_or(false) fallback=|| ()>
                                    <button class="secondary" disabled=move || busy.get() on:click=remove_profile_pin>"Remove PIN"</button>
                                </Show>
                            </div>
                        </Show>
                        <div class="account-actions">
                            <button class="primary" disabled=move || busy.get() on:click=add_profile>"Add profile"</button>
                            <button class="secondary" disabled=move || busy.get() on:click=logout>"Sign out"</button>
                        </div>
                    </Show>
                    <p class="setting-note">{move || error.get()}</p>
                </section>
            </div>
        </Show>
    }
}
