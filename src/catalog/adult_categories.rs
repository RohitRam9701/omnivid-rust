use crate::domain::adult::AdultCategorySubject;
use serde::Deserialize;
#[derive(Deserialize)]struct Catalogue{categories:Vec<AdultCategorySubject>}
pub fn all()->Vec<AdultCategorySubject>{serde_json::from_str::<Catalogue>(include_str!("adult-categories.json")).expect("Adult Mode category catalogue").categories}
#[cfg(test)]mod tests{use super::*;#[test]fn imports_seven_adult_categories(){assert_eq!(all().len(),7);}}
