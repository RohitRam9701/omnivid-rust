use serde::{Deserialize,Serialize};
#[derive(Clone,Debug,Deserialize,Serialize)]#[serde(rename_all="camelCase")]pub struct CategoryTopic{pub name:String,pub sub_related_terms:Vec<String>}
#[derive(Clone,Debug,Deserialize,Serialize)]pub struct CategorySubcategory{pub id:String,pub name:String,pub topics:Vec<CategoryTopic>}
#[derive(Clone,Debug,Deserialize,Serialize)]pub struct CategorySubject{pub id:String,pub name:String,pub icon:String,pub color:String,pub description:String,pub subcategories:Vec<CategorySubcategory>}
#[derive(Deserialize)]struct Catalogue{categories:Vec<CategorySubject>}
pub fn built_in()->Vec<CategorySubject>{serde_json::from_str::<Catalogue>(include_str!("../catalog/categories.json")).expect("built-in categories").categories}
#[cfg(test)]mod tests{use super::*;#[test]fn all_source_categories_are_imported(){let c=built_in();assert_eq!(c.len(),26);assert!(c.iter().any(|x|x.name=="Education & Learning"));}}
