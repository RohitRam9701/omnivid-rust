use crate::domain::media::MediaItem;
const STOP: &[&str] = &["a","an","and","the","of","to","in","on","for","with","is","are","at","by","be","this","that","it","or","as"];
pub fn tokenize(input: &str) -> Vec<String> { input.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|s| s.len()>1 && !STOP.contains(s)).map(str::to_owned).collect() }
pub fn score(item: &MediaItem, terms: &[String]) -> u32 { let title=item.title.to_lowercase(); let desc=item.description.as_deref().unwrap_or("").to_lowercase(); let tags=item.tags.join(" ").to_lowercase(); let mut n=0; for t in terms { if title.contains(t) {n+=10;} if tags.contains(t) {n+=5;} if desc.contains(t) {n+=2;} } n }
pub fn rank(mut items: Vec<MediaItem>, query: &str) -> Vec<MediaItem> { let terms=tokenize(query); items.sort_by_key(|x| std::cmp::Reverse(score(x,&terms))); items }
#[cfg(test)] mod tests { use super::*; #[test] fn removes_stop_words() { assert_eq!(tokenize("the best video about rust"),vec!["best","video","about","rust"]); } }
