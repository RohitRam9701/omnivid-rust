use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Platform { name: String, url: String, icon: String, color: String, region: String, category: Vec<String>, description: String, access: String, access_note: String }
#[derive(Deserialize)]
struct Catalogue { #[serde(rename = "countryPlatforms")] country_platforms: HashMap<String, Vec<String>> }
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlatformEntry { pub name: String, pub url: String, pub icon: String, pub color: String, pub description: String, pub access: String, pub access_note: String }

pub fn for_country(code: &str) -> Vec<PlatformEntry> {
    let mappings: Catalogue = serde_json::from_str(include_str!("country-platforms.json")).expect("country platform mapping");
    let platforms: Vec<Platform> = serde_json::from_str(include_str!("platforms.json")).expect("platform catalogue");
    let names = mappings.country_platforms.get(&code.to_uppercase()).cloned().unwrap_or_default();
    names.into_iter().map(|name| {
        if let Some(p) = platforms.iter().find(|p| p.name.eq_ignore_ascii_case(&name)) {
            PlatformEntry { name, url: p.url.clone(), icon: p.icon.clone(), color: p.color.clone(), description: p.description.clone(), access: p.access.clone(), access_note: p.access_note.clone() }
        } else {
            let url = format!("https://www.google.com/search?q={}", urlencoding::encode(&format!("{} official website", name)));
            PlatformEntry { name, url, icon: "↗".into(), color: "#667085".into(), description: "This country entry is listed in the source catalogue; its official destination has not yet been matched.".into(), access: "search".into(), access_note: "Find the official website. Verify the result before relying on it.".into() }
        }
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn india_has_platforms() { assert!(for_country("IN").len() > 10); }
    #[test] fn known_platform_has_official_url() { let list = for_country("IN"); assert!(list.iter().any(|p| p.name == "JioHotstar" && p.url.starts_with("https://www.jiohotstar.com"))); }
}
