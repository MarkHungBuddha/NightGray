const buttons=document.querySelectorAll('.switch button');
buttons.forEach((button,i)=>button.addEventListener('click',()=>{
 buttons.forEach(b=>b.setAttribute('aria-pressed',String(b===button)));
 document.querySelector('canvas').style.filter=['none','url(#warm)','url(#amber)'][i];
}));
const language=document.getElementById('lang');
const labels=document.querySelectorAll('[data-en]');
const title=document.title;
labels.forEach(el=>el.dataset.zh=el.textContent);
function displayEnglish(en){
 document.documentElement.lang=en?'en':'zh-Hant-TW';
 language.lang=en?'zh-Hant-TW':'en';
 labels.forEach(el=>el.textContent=en?el.dataset.en:el.dataset.zh);
 document.title=en?'NightGray — Screen tint and grayscale schedules for Windows':title;
 document.getElementById('guide').href='https://github.com/MarkHungBuddha/NightGray/blob/main/README'+(en?'.en':'')+'.md';
}
displayEnglish(location.search==='?lang=en');
language.onclick=()=>{
 const en=document.documentElement.lang!=='en';
 displayEnglish(en);
 history.replaceState(null,'',location.pathname+(en?'?lang=en':'')+location.hash);
};
