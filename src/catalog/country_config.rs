use serde::{Deserialize,Serialize};
#[derive(Clone,Debug,Default,Deserialize,Serialize)]
#[serde(rename_all="camelCase")]
pub struct CountryConfig{pub code:String,pub name:String,pub continent:Option<String>,pub keyword:String,#[serde(default)]pub languages:Vec<String>,#[serde(default)]pub reddit_subs:Vec<String>,#[serde(default)]pub archive_languages:Vec<String>}
#[derive(Deserialize)]struct Catalogue{global:CountryConfig,countries:Vec<CountryConfig>}
pub fn all()->Vec<CountryConfig>{let mut c=serde_json::from_str::<Catalogue>(include_str!("country-config.json")).expect("country config");c.countries.push(c.global);c.countries}
pub fn get(code:&str)->CountryConfig{let c=serde_json::from_str::<Catalogue>(include_str!("country-config.json")).expect("country config");if code=="WORLD"{return c.global}c.countries.into_iter().find(|x|x.code.eq_ignore_ascii_case(code)).unwrap_or(c.global)}
#[cfg(test)]mod tests{use super::*;#[test]fn imports_country_language_filters(){assert_eq!(get("IN").languages,vec!["hi","en"]);assert_eq!(get("JP").reddit_subs,vec!["japan","videos"]);assert_eq!(get("WORLD").code,"WORLD");}}
