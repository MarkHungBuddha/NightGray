// Draw the same landscape once at a fixed resolution so switching tints is instant.
const canvas=document.querySelector('canvas');
canvas.width=2880; canvas.height=1440;
const ctx=canvas.getContext('2d');
ctx.scale(2,2);
let seed=28;
function rand(){ seed=(Math.imul(seed,1664525)+1013904223)>>>0;return seed/4294967296 }
function gradient(y,h,...colors){
 const g=ctx.createLinearGradient(0,y,0,h);
 colors.forEach((c,i)=>g.addColorStop(i/(colors.length-1),c));return g
}
function box(x,y,w,h,color){ctx.fillStyle=color;ctx.fillRect(x,y,w,h)}
function disc(x,y,r,color){ctx.beginPath();ctx.arc(x,y,r,0,Math.PI*2);ctx.fillStyle=color;ctx.fill()}
function glow(x,y,r,c){const g=ctx.createRadialGradient(x,y,0,x,y,r);g.addColorStop(0,c);g.addColorStop(1,'transparent');disc(x,y,r,g)}
function poly(coords,c){ctx.fillStyle=c;ctx.beginPath();for(let i=0;i<coords.length;i+=2)ctx.lineTo(coords[i],coords[i+1]);ctx.closePath();ctx.fill()}
box(0,0,1440,720,gradient(0,490,'#080f23','#172452','#394f92','#9879bb','#ffc4a4'));
glow(1040,340,380,'#fe91b545');
for(let i=0;i<1200;i++){
 const x=rand()*1440,y=rand()*390;
 ctx.globalAlpha=rand()*(1-y/450);disc(x,y,rand()**5*1.1+.35,'#fffbed');
 if(i%51===0){poly([x-4,y,x-.7,y-.7,x,y-5,x+.7,y-.7,x+4,y,x+.7,y+.7,x,y+5,x-.7,y+.7],'white')}
}
ctx.globalAlpha=1;
for(const [x,y,w] of [[813,215,112],[1203,146,61],[540,128,49]]){
 let streak=ctx.createLinearGradient(x,y,x+w,y-w*.43);
 streak.addColorStop(0,'#fff9');streak.addColorStop(1,'#fff0');
 poly([x,y,x+w,y-w*.43,x,y+1.5],streak);glow(x,y,5,'#fff9')
}
const mx=1027;
glow(mx,222,175,'#ffe7b13b');glow(mx,222,92,'#ffeac339');
ctx.beginPath();ctx.arc(mx,222,58,-1.7,0.46,true);ctx.bezierCurveTo(mx-5,259,mx-40,200,mx+58*Math.cos(-1.7),222+58*Math.sin(-1.7));ctx.fillStyle='#fff1d0';ctx.fill();
for(let i=0;i<115;i++){
 let x=rand()*1440,y=300+rand()*155,w=rand()*220;poly([x,y,x+w*.63,y-rand()*6,x+w,y,x+w*.4,y+rand()*2],'#ffd6d61c')
}
function pine(x,y,h,c){
 box(x-h*.012,y-h*.8,h*.024,h*.8,c);
 for(let i=0;i<12;i++){
 const p=i/13,w=h*(.018+p*.15)*(.72+rand()*.5),a=y-h+p*h*.88;
 for(let side of [-1,1]){
 const b=a+h*(.09+rand()*.09);
 poly([x,a-h*.03,x+side*w*.53,b-h*.045,x+side*w,b,x+side*w*.43,b-h*.017,x+side*w*.52,b,x,b-h*.033],c)
 }
 }
}
function ridge(points,c,trees=0,noise=1){
 const heights=[];
 function split(a,b,l,r){
 if(b-a<=1){heights[a]=l;return}
 const m=Math.floor((a+b)/2),h=(l+r)*.5+(rand()-.5)*Math.pow(b-a,.7)*noise;
 split(a,m,l,h);split(m,b,h,r)
 }
 for(let i=2;i<points.length;i+=2)split(...[points[i-2],points[i],points[i-1],points[i+1]]);
 const coords=[0,720];heights.forEach((h,x)=>coords.push(x,h));poly([...coords,1440,720],c);
 if(trees)for(let x=0;x<1440;x+=1+Math.floor(rand()*trees*.21))pine(x,heights[x]+3,trees*(.24+rand()),c)
}
ridge([0,373,500,390,680,305,775,395,840,355,946,422,1060,366,1110,392,1230,320,1440,370],gradient(320,475,'#514980','#bc82a1'),0,1.7);
ridge([0,340,480,420,645,361,830,444,913,405,1000,456,1220,370,1290,387,1440,260],gradient(300,490,'#292d60','#8a679a'),0,1.25);
ridge([0,348,650,419,885,470,1010,479,1145,433,1280,394,1440,341],gradient(365,495,'#202959','#574e87'),8);
ridge([0,377,630,415,778,470,1010,493,1210,454,1440,372],gradient(380,490,'#131d46','#383867'),15);
box(0,490,1440,230,gradient(490,705,'#de99a1','#795e95','#35457b','#121e40','#0a1224'));
for(let i=0;i<3000;i++){
 let dy=rand()*210,x=rand()*1440;
 box(x,491+dy,rand()*55+2,rand()*1.35,rand()>.52?'#121c432e':'#ffdbed15')
}
for(let i=0;i<430;i++){
 let dy=rand()**2*175;
 ctx.globalAlpha=rand()*(1-dy/178)*.87;
 box(mx+(rand()-.5)*(50+dy*1.35)-10,490+dy,rand()*34+1,rand()*1.5,'#ffe0ae')
}
ctx.globalAlpha=1;
ctx.save();ctx.beginPath();ctx.rect(0,0,1440,540);ctx.clip();ridge([0,343,410,424,720,505,835,527,904,540,905,720,1440,720],'#141e41',21,.45);
ctx.restore();ctx.save();ctx.beginPath();ctx.rect(0,0,1440,528);ctx.clip();ridge([0,720,1100,720,1101,528,1250,501,1440,447],'#111c3a',24,.23);
ctx.restore();ridge([0,398,420,529,692,615,980,720,1150,645,1440,499],'#09132a',38);
for(const [x,h] of [[1440,354],[1384,281],[1345,185],[1306,230],[1278,144],[1230,102],[1190,74],[46,220],[724,128],[756,86],[817,69]]){
 pine(x,640,h,'#09132a')
}
ridge([0,615,700,692,1120,686,1310,619,1440,603],'#080f20',22,.5);
const grain=ctx.getImageData(0,0,2880,1440);
for(let i=0;i<grain.data.length;i+=4){const d=(rand()-.5)*8;for(let n=i;n<i+3;n++)grain.data[n]+=d}
ctx.putImageData(grain,0,0);
