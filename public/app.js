const countrySelect=document.querySelector("#country");
const query=document.querySelector("#query");
const grid=document.querySelector("#platforms");
const count=document.querySelector("#count");
const countryCount=document.querySelector("#country-count");
let current=[];
async function loadCountries(){
 const response=await fetch("/api/countries");
 if(!response.ok) throw new Error("Country catalogue request failed");
 const countries=await response.json();
 countryCount.textContent=countries.length;
 for(const country of countries){const option=document.createElement("option");option.value=country.code;option.textContent=`${country.name} (${country.code})`;countrySelect.append(option);}
 countrySelect.value="IN";await loadPlatforms();
}
async function loadPlatforms(){
 const response=await fetch(`/api/platforms/${encodeURIComponent(countrySelect.value)}`);
 if(!response.ok) throw new Error("Platform catalogue request failed");
 current=await response.json();render();
}
function render(){
 const term=query.value.trim().toLowerCase();
 const list=current.filter(item=>item.name.toLowerCase().includes(term)||item.description.toLowerCase().includes(term));
 grid.replaceChildren();count.textContent=list.length;
 for(const item of list){
  const card=document.createElement("a");card.className="card";card.href=item.url;card.target="_blank";card.rel="noopener noreferrer";
  const icon=document.createElement("span");icon.className="icon";icon.style.background=item.color;icon.textContent=item.icon;
  const title=document.createElement("strong");title.textContent=item.name;
  const description=document.createElement("small");description.textContent=item.description;
  const tag=document.createElement("span");tag.className="tag";tag.textContent=item.access==="api"?"API IN ORIGINAL APP":item.access==="link"?"OFFICIAL WEBSITE":"FIND OFFICIAL SITE";
  card.append(icon,title,description,tag);grid.append(card);
 }
 if(!list.length){const empty=document.createElement("div");empty.className="empty";empty.textContent="No platforms found for this country and search.";grid.append(empty);}
}
countrySelect.addEventListener("change",()=>loadPlatforms().catch(showError));
query.addEventListener("input",render);
function showError(error){grid.textContent=`Unable to load catalogue: ${error.message}`;}
loadCountries().catch(showError);
