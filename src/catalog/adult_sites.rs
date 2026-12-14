use crate::domain::adult::AdultSite;
use serde::Deserialize;
#[derive(Deserialize)]struct Catalogue{#[serde(rename="adultSites")]adult_sites:Vec<AdultSite>}
pub fn all()->Vec<AdultSite>{serde_json::from_str::<Catalogue>(include_str!("adult-sites.json")).expect("Adult Mode site catalogue").adult_sites}
pub fn video_sites()->Vec<AdultSite>{all().into_iter().filter(|s|s.kind=="video"&&s.watch_url.is_some()&&s.search_url.is_some()).collect()}
#[cfg(test)]mod tests{use super::*;#[test]fn imports_original_adult_site_catalogue(){assert_eq!(all().len(),99);}#[test]fn video_adapter_count_matches_source(){assert_eq!(video_sites().len(),11);}}
