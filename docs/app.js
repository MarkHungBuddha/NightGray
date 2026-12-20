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
 document.querySelector("figure img").src=en?"panel-en.png?v=11":"panel.png?v=11";
 document.querySelector(".brand").href=en?"?lang=en":"?lang=zh";
 document.querySelector(".switch").setAttribute("aria-label",en?"Preview daily screen tints":"護眼排程預覽");
 language.lang=en?'zh-Hant-TW':'en';
 labels.forEach(el=>el.textContent=en?el.dataset.en:el.dataset.zh);
 document.title=en?'NightGray — Flexible eye comfort schedules for Windows':title;
 document.getElementById('guide').href='https://github.com/MarkHungBuddha/NightGray/blob/main/README'+(en?'.en':'')+'.md';
}
const choice=new URLSearchParams(location.search).get('lang');
displayEnglish(choice ? choice==='en' : !navigator.language.startsWith('zh'));
language.onclick=()=>{
 const en=document.documentElement.lang!=='en';
 displayEnglish(en);
 history.replaceState(null,'',location.pathname+(en?'?lang=en':'?lang=zh')+location.hash);
};
