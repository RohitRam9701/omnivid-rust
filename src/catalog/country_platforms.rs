use serde::Deserialize;
use std::collections::HashMap;
#[derive(Deserialize)] struct Catalogue { #[serde(rename="countryPlatforms")] country_platforms: HashMap<String,Vec<String>> }
pub fn for_country(code: &str) -> Vec<String> { let data: Catalogue = serde_json::from_str(include_str!("country-platforms.json")).expect("country platform mapping"); data.country_platforms.get(&code.to_uppercase()).cloned().unwrap_or_default() }
#[cfg(test)] mod tests { use super::*; #[test] fn india_has_entries() { assert!(for_country("IN").len() > 10); } }
