use argon2::{password_hash::{PasswordHash,PasswordHasher,PasswordVerifier,SaltString},Argon2};
use chacha20poly1305::{aead::{Aead,KeyInit},XChaCha20Poly1305,XNonce};
use rand_core::{OsRng,RngCore};

pub fn hash_password(password:&str)->Result<String,String>{
 if password.len()<12{return Err("Password must contain at least 12 bytes.".into())}
 let salt=SaltString::generate(&mut OsRng);
 Argon2::default().hash_password(password.as_bytes(),&salt).map(|h|h.to_string()).map_err(|e|e.to_string())
}
pub fn verify_password(password:&str,encoded:&str)->bool{
 let Ok(hash)=PasswordHash::new(encoded) else{return false};
 Argon2::default().verify_password(password.as_bytes(),&hash).is_ok()
}
fn credential_key()->Result<[u8;32],String>{
 let raw=std::env::var("OMNIVID_CREDENTIALS_KEY").map_err(|_|"OMNIVID_CREDENTIALS_KEY must be configured before storing provider credentials".to_string())?;
 if raw.len()!=64{return Err("OMNIVID_CREDENTIALS_KEY must be 64 hexadecimal characters".into())}
 let mut key=[0u8;32];for i in 0..32{key[i]=u8::from_str_radix(&raw[i*2..i*2+2],16).map_err(|_|"Credential key is not valid hexadecimal")?;}Ok(key)
}
pub fn encrypt_secret(plaintext:&[u8])->Result<Vec<u8>,String>{
 let key=credential_key()?;let cipher=XChaCha20Poly1305::new_from_slice(&key).map_err(|_|"Credential encryption key is invalid")?;let mut nonce_bytes=[0u8;24];OsRng.fill_bytes(&mut nonce_bytes);let nonce=XNonce::from_slice(&nonce_bytes);
 let ciphertext=cipher.encrypt(nonce,plaintext).map_err(|_|"Credential encryption failed")?;
 let mut out=nonce_bytes.to_vec();out.extend(ciphertext);Ok(out)
}
pub fn decrypt_secret(ciphertext:&[u8])->Result<Vec<u8>,String>{
 if ciphertext.len()<24{return Err("Encrypted credential payload is invalid".into())}
 let key=credential_key()?;let cipher=XChaCha20Poly1305::new_from_slice(&key).map_err(|_|"Credential encryption key is invalid")?;let nonce=XNonce::from_slice(&ciphertext[..24]);
 cipher.decrypt(nonce,&ciphertext[24..]).map_err(|_|"Credential decryption failed".into())
}
#[cfg(test)]mod tests{use super::*;#[test]fn password_hash_verifies(){let h=hash_password("correct horse battery staple").unwrap();assert!(verify_password("correct horse battery staple",&h));assert!(!verify_password("wrong password",&h));}}
