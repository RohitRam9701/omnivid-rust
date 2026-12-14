use crate::domain::media::MediaItem;
const STOPWORDS:&[&str]=&["a","an","and","the","of","to","in","on","for","with","is","are","at","by","be","this","that","it","or","as","from","you","how","what","about","vs"];
pub fn tokenize(query:&str)->Vec<String>{query.to_lowercase().split(|c:char|!c.is_alphanumeric()).filter(|s|s.chars().count()>1&&!STOPWORDS.contains(s)).map(str::to_owned).collect()}
pub fn score(item:&MediaItem,terms:&[String])->u32{
 let title=item.title.to_lowercase();let creator=item.creator.to_lowercase();let desc=item.description.as_deref().unwrap_or("").to_lowercase();let tags=item.tags.as_deref().unwrap_or(&[]).join(" ").to_lowercase();
 let phrase=terms.join(" ");let mut score=if title.contains(&phrase){25}else{0};let mut matched=0;
 for term in terms {let title_match=if title.split(|c:char|!c.is_alphanumeric()).any(|w|w==term){12}else if title.contains(term){6}else{0};if title_match>0{matched+=1;}score+=title_match;
 score+=if creator.split(|c:char|!c.is_alphanumeric()).any(|w|w==term){7}else if creator.contains(term){3}else{0};
 if tags.contains(term){score+=5;}if desc.contains(term){score+=3;}}
 if terms.len()>1&&matched==terms.len(){score+=10;}score
}
pub fn rank(items:&mut [MediaItem],query:&str){let terms=tokenize(query);if terms.is_empty(){return;}items.sort_by(|a,b|score(b,&terms).cmp(&score(a,&terms)).then_with(||a.platform_id.cmp(&b.platform_id)).then_with(||a.id.cmp(&b.id)));}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn stop_words_removed(){assert_eq!(tokenize("the best video about rust"),vec!["best","video","rust"]);}
 #[test]fn empty_query_preserves_provider_order(){
  let mut items=vec![
   MediaItem::new("z","1","First".into(),"Creator".into(),"https://example.test/1".into()),
   MediaItem::new("a","2","Second".into(),"Creator".into(),"https://example.test/2".into())
  ];
  rank(&mut items,"the and of");
  assert_eq!(items[0].title,"First");assert_eq!(items[1].title,"Second");
 }
}
