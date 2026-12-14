use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Country { pub code: String, pub name: String, pub continent: String }
#[derive(Deserialize)] struct Catalogue { countries: Vec<Country> }
pub fn all() -> Vec<Country> { serde_json::from_str::<Catalogue>(include_str!("countries.json")).expect("country catalogue").countries }
#[cfg(test)] mod tests { use super::*; #[test] fn contains_195_countries() { assert_eq!(all().len(),195); } }
