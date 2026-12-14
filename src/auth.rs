use chrono::{Duration,Utc};
use rand_core::{OsRng,RngCore};
use sha2::{Digest,Sha256};
use sqlx::{PgPool,Row};
use uuid::Uuid;

#[derive(Clone,Debug,serde::Serialize)]
#[serde(rename_all="camelCase")]
pub struct SessionUser{pub id:Uuid,pub email:String}

fn hex(bytes:&[u8])->String{const HEX:&[u8;16]=b"0123456789abcdef";let mut out=String::with_capacity(bytes.len()*2);for b in bytes{out.push(HEX[(b>>4)as usize]as char);out.push(HEX[(b&15)as usize]as char);}out}
pub fn token_hash(token:&str)->Vec<u8>{Sha256::digest(token.as_bytes()).to_vec()}
fn new_token()->(String,Vec<u8>){let mut bytes=[0u8;32];OsRng.fill_bytes(&mut bytes);let token=hex(&bytes);let hash=token_hash(&token);(token,hash)}
async fn create_session(pool:&PgPool,user_id:Uuid)->Result<String,String>{let(token,hash)=new_token();let expires=Utc::now()+Duration::days(30);sqlx::query("INSERT INTO sessions(account_id,token_hash,expires_at) VALUES($1,$2,$3)").bind(user_id).bind(hash).bind(expires).execute(pool).await.map_err(|e|e.to_string())?;Ok(token)}

pub async fn register(pool:&PgPool,email:&str,password:&str)->Result<(String,SessionUser),String>{
 let email=email.trim().to_lowercase();if email.len()>254||!email.contains('@')||email.starts_with('@')||email.ends_with('@'){return Err("Enter a valid email address.".into())}
 let password_hash=crate::security::hash_password(password)?;
 let mut tx=pool.begin().await.map_err(|e|e.to_string())?;
 let user_id=sqlx::query_scalar::<_,Uuid>("INSERT INTO accounts(email,password_hash) VALUES($1,$2) RETURNING id").bind(&email).bind(password_hash).fetch_one(&mut *tx).await.map_err(|_|"An account with this email may already exist.".to_string())?;
 sqlx::query("INSERT INTO profiles(account_id,name,avatar,is_child,language,sort_order,is_owner) VALUES($1,'Main Profile','🙂',false,'en',0,true)").bind(user_id).execute(&mut *tx).await.map_err(|e|e.to_string())?;
 tx.commit().await.map_err(|e|e.to_string())?;
 let token=create_session(pool,user_id).await?;Ok((token,SessionUser{id:user_id,email}))
}
pub async fn login(pool:&PgPool,email:&str,password:&str)->Result<(String,SessionUser),String>{
 let row=sqlx::query("SELECT id,email,password_hash FROM accounts WHERE lower(email)=lower($1)").bind(email.trim()).fetch_optional(pool).await.map_err(|e|e.to_string())?.ok_or_else(||"Email or password is incorrect.".to_string())?;
 let id:Uuid=row.try_get("id").map_err(|e|e.to_string())?;let email:String=row.try_get("email").map_err(|e|e.to_string())?;let hash:String=row.try_get("password_hash").map_err(|e|e.to_string())?;
 if !crate::security::verify_password(password,&hash){return Err("Email or password is incorrect.".into())}
 let token=create_session(pool,id).await?;Ok((token,SessionUser{id,email}))
}
pub async fn current_user(pool:&PgPool,token:&str)->Option<SessionUser>{
 if token.len()!=64{return None}let hash=Sha256::digest(token.as_bytes()).to_vec();
 let row=sqlx::query("SELECT a.id,a.email FROM sessions s JOIN accounts a ON a.id=s.account_id WHERE s.token_hash=$1 AND s.expires_at>now()").bind(hash).fetch_optional(pool).await.ok()??;
 Some(SessionUser{id:row.try_get("id").ok()?,email:row.try_get("email").ok()?})
}
pub async fn logout(pool:&PgPool,token:&str){if token.len()==64{let hash=token_hash(token);let _=sqlx::query("DELETE FROM profile_unlocks WHERE session_token_hash=$1").bind(&hash).execute(pool).await;let _=sqlx::query("DELETE FROM adult_mode_unlocks WHERE session_token_hash=$1").bind(&hash).execute(pool).await;let _=sqlx::query("DELETE FROM sessions WHERE token_hash=$1").bind(hash).execute(pool).await;}}
