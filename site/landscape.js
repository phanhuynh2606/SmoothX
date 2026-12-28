// Static mountain layers and rim refraction from the SmoothX design preview.
const scene = document.getElementById('desktop')
const sky = document.getElementById('sky')
const themes={
 rose:['#ffc0ce','#42233e','#9f596d','#ffbd95','#fff2bd','#ff9c9c','#b86677','#824059','#643359','#442345','#301e39','#24142b','#130f1f'],
 ice:['#9ad9ff','#295777','#74a4bd','#d6e6ec','#fffbda','#ebdfd9','#8bacc3','#587f9c','#436a8c','#2c5572','#183a54','#102e43','#0b1f30'],
 onyx:['#dbe4ff','#171922','#505566','#a3a6ac','#fef5e5','#bdc3dc','#75737b','#565463','#41414c','#303443','#23232e','#161822','#0a0c16'],
 violet:['#d0b2ff','#251742','#655486','#f29a96','#ffe8bc','#f39eac','#9a6181','#6a4e78','#433863','#322b51','#231e3d','#161831','#111022']
}
function wallpaper(){
 const c=sky.getContext('2d'),w=scene.clientWidth,h=scene.clientHeight,d=Math.min(1.7,devicePixelRatio)
 if(!w||!h)return
 sky.width=Math.round(w*d);sky.height=Math.round(h*d);c.scale(d,d)
 const [accent,zenith,middle,horizon,sun,halo,...tones]=themes[scene.dataset.palette]
 document.documentElement.style.setProperty('--accent',accent)
 let seed=162
 const rnd=()=> (seed=seed*16807%2147483647)/2147483647
 const grad=c.createLinearGradient(0,0,0,h*.72)
 grad.addColorStop(0,zenith);grad.addColorStop(.43,middle);grad.addColorStop(.91,horizon);grad.addColorStop(1,sun)
 c.fillStyle=grad;c.fillRect(0,0,w,h)
 const sx=w*.623,sy=h*.388,size=Math.min(h,w)
 function glow(x,y,r,t,alpha=1){
  let g=c.createRadialGradient(x,y,0,x,y,r);g.addColorStop(0,t);g.addColorStop(1,t+'00')
  c.globalAlpha=alpha;c.fillStyle=g;c.fillRect(x-r,y-r,r*2,r*2);c.globalAlpha=1
 }
 glow(sx,sy,h*.69,halo,.7);glow(sx,sy,h*.34,halo,.67);glow(sx,sy,h*.22,sun,.55)
 c.fillStyle=sun
 for(let i=0;i<80;i++){c.globalAlpha=rnd()*.33;c.beginPath();c.arc(rnd()*w,rnd()*h*.3,rnd()*.85,0,Math.PI*2);c.fill()}
 c.globalAlpha=.96;c.beginPath();c.arc(sx,sy,size*.053,0,2*Math.PI);c.fill()
 // Fine streaks of mist in the sky
 for(let i=0;i<52;i++){
  c.save();c.translate(rnd()*w,(.14+rnd()*.36)*h);c.scale(1,.01+rnd()*.04)
  glow(0,0,w*(.02+.23*rnd()),i%5?sun:middle,.018+rnd()*.09);c.restore()
 }
 c.strokeStyle=tones[5];c.globalAlpha=.78
 for(let [dx,dy,s] of [[-.18,-.08,1],[-.15,-.108,.72],[-.11,-.064,.63],[-.077,-.11,.45],[-.2,-.065,.5]]){
  let x=sx+dx*size,y=sy+dy*size
  c.save();c.translate(x,y);c.rotate(dx*.9);c.scale(s,s);c.lineWidth=1.4
  c.beginPath();c.moveTo(-7,-3);c.quadraticCurveTo(-2,-3,0,0);c.quadraticCurveTo(2,-3,7,-3);c.stroke();c.restore()
 }
 c.globalAlpha=1
 const banks=[
 [.46,.4,.34,.405,.35,.39,.43,.49,.47,.39,.41,.3,.32],
 [.29,.35,.45,.42,.48,.5,.55,.56,.5,.48,.43,.395,.38],
 [.44,.48,.53,.55,.58,.57,.54,.55,.51,.50,.435,.42,.46],
 [.41,.49,.515,.57,.60,.66,.69,.64,.625,.55,.5,.43,.37],
 [.52,.58,.62,.66,.68,.715,.69,.675,.65,.63,.59,.53,.52],
 [.555,.63,.66,.705,.78,.82,.9,.87,.78,.72,.66,.645,.575],
 [.78,.81,.885,.95,.97,.945,.87,.84,.78,.72,.68,.6,.54]
 ]
 banks.forEach((pts,i)=>{
  const noise=Array.from({length:7},(_,n)=>Array.from({length:2+(12<<n)},()=>rnd()-.5))
  const ridge=x=>{
   const u=Math.min(.999999,Math.max(0,x/w))*12,k=Math.floor(u)
   let y=pts[k]+(pts[k+1]-pts[k])*(u-k)
   noise.forEach((wave,n)=>{let v=u*2**n,j=Math.floor(v);y+=(wave[j]+(wave[j+1]-wave[j])*(v-j))*.045*.61**n})
   return y*h
  }
  c.beginPath();c.moveTo(0,h)
  for(let x=0;x<=w;x++)c.lineTo(x,ridge(x))
  c.lineTo(w,h);c.closePath()
  c.fillStyle=tones[i];c.fill()
  if(i>=3){
   const scale=[0,0,0,.007,.016,.055,.17][i]*size
   for(let x=0;x<w;x+=.6+rnd()*scale*.09){
    let foot=ridge(x)+1,z=scale*(.1+.89*rnd()**2)*(.65+.35*Math.sin(16*x/w+i))
    if(i==6) z*=.25+1.8*Math.abs(x/w-.46)
    c.beginPath();c.moveTo(x,foot-z)
    if(z>7){
     for(let side of [-1,1]){
      c.moveTo(x,foot-z)
      for(let j=1;j<=10;j++){let y=foot-z+j*z/10;c.lineTo(x+side*z*(.02+.013*j)*(.58+rnd()*.45),y);c.lineTo(x+side*z*.006*j,y-z*.055)}
      c.lineTo(x,foot+1);c.closePath()
     }
    }else{c.lineTo(x-z*.24,foot);c.lineTo(x+z*.24,foot)}
    c.fill()
   }
  }
  if(i<5){
   c.save();c.scale(1,.28)
   glow(w*(i%2?.32:.58),h*(.55+i*.059)/.28,w*.51,i<2?halo:middle,.53-i*.042)
   c.restore()
  }
 })
 // Slight grain avoids colour banding between the distant ridges.
 const pixels=c.getImageData(0,0,sky.width,sky.height),buf=pixels.data
 for(let i=0;i<buf.length;i+=4){let n=(rnd()-.5)*6;buf[i]+=n;buf[i+1]+=n;buf[i+2]+=n}
 c.putImageData(pixels,0,0)
 rimSource=buf.slice(0,sky.width*Math.min(sky.height,Math.ceil((h*.31+72)*d))*4)
 refract()
 const preview=document.getElementById('preview')
 if (!preview.src) preview.src=sky.toDataURL('image/jpeg',.86)
}
// Refract only a narrow band at the rim. The wallpaper is static between theme and size changes.
const rail=document.querySelector('.top'),lens=document.getElementById('refraction')
let rimSource
function refract(){
 if(scene.dataset.layout!=='liquid'||!sky.width||!rimSource)return
 const {width:w,height:h,left,top}=rail.getBoundingClientRect(),bg=sky.getBoundingClientRect(),d=sky.width/bg.width
 if(!w||!h||!d)return
 const rim=Math.min(6,h/6),radius=Math.min(h/2,21)
 lens.width=Math.round(w*d);lens.height=Math.round(h*d)
 const c=lens.getContext('2d'),img=c.createImageData(lens.width,lens.height)
 const source=rimSource
 for(let j=0;j<lens.height;j++){
  const y=(j+.5)/d
  for(let i=0;i<lens.width;i++){
   const x=(i+.5)/d
   if(y>rim&&y<h-rim&&x>radius+rim&&x<w-radius-rim){i=Math.max(i,Math.floor((w-radius-rim)*d)-1);continue}
   const dx=Math.abs(x-w*.5)-w*.5+radius,dy=Math.abs(y-h*.5)-h*.5+radius
   const dist=radius-Math.hypot(Math.max(dx,0),Math.max(dy,0))-Math.min(Math.max(dx,dy),0)
   if(dist<0||dist>=rim)continue
   const t=1-dist/rim,s=t*t,side=x<w/2?1:-1
   const u=Math.min(sky.width-1,Math.max(0,Math.round((left-bg.left+x+side*s*Math.max(dx,0)*1.6)*d)))
   const v=Math.min(sky.height-1,Math.max(0,Math.floor((top-bg.top+y*(1-s)+s*bg.height*.29)*d)))
   const from=(v*sky.width+u)*4,to=(j*lens.width+i)*4
   const glint=32+56*Math.pow(Math.cos(x/w*8+y/h*1.8),6)
   for(let k=0;k<3;k++)img.data[to+k]=source[from+k]+glint+(k===2?20:0)
   img.data[to+3]=Math.round(152*s)
  }
 }
 c.putImageData(img,0,0)
}
new ResizeObserver(refract).observe(rail)
rail.addEventListener('pointermove',e=>{
 if(scene.dataset.layout==='liquid'&&!matchMedia('(prefers-reduced-motion: reduce)').matches)
  rail.style.setProperty('--light',e.clientX-rail.getBoundingClientRect().left+'px')
})
rail.onpointerleave=()=>rail.style.removeProperty('--light')
new ResizeObserver(wallpaper).observe(scene)
