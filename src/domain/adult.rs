use serde::{Deserialize,Serialize};

#[derive(Clone,Debug,Deserialize,Serialize)]
#[serde(rename_all="camelCase")]
pub struct AdultSite {
    pub id:String,pub name:String,pub url:String,
    #[serde(default)]pub categories:Vec<String>,
    #[serde(default)]pub kind:String,
    pub search_url:Option<String>,pub watch_url:Option<String>,
    pub embed_url:Option<String>,pub thumb_pattern:Option<String>,
}
#[derive(Clone,Debug,Deserialize,Serialize)]
#[serde(rename_all="camelCase")]
pub struct AdultCategoryTopic {pub name:String,#[serde(default)]pub sub_related_terms:Vec<String>}
#[derive(Clone,Debug,Deserialize,Serialize)]
pub struct AdultCategorySubcategory {pub id:String,pub name:String,#[serde(default)]pub topics:Vec<AdultCategoryTopic>}
#[derive(Clone,Debug,Deserialize,Serialize)]
pub struct AdultCategorySubject {pub id:String,pub name:String,pub icon:String,pub color:String,pub description:String,#[serde(default)]pub subcategories:Vec<AdultCategorySubcategory>}
