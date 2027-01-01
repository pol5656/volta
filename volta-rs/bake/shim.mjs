import fs from 'node:fs';import {fileURLToPath} from 'node:url';
// the repository: as a path for files, and as a URL for import(), which on Windows takes no path that begins with a drive
import {BASE as base,ROOT as root} from './origin.mjs';export {base,root};export const own=fileURLToPath(new URL('../../',import.meta.url)).replaceAll('\\','/');
// with the original game (VOLTA_JS) the plants are still those of this repository: src/green, and the species that only src/models has here
if(root!==own){
  const {registerHooks}=await import('node:module'),GREEN=base+'src/green/',MODELS=base+'src/models/',ours=u=>own+decodeURIComponent(u.slice(base.length)),text=u=>fs.readFileSync(ours(u),'utf8');
  const species=fs.readdirSync(own+'src/models').filter(f=>!fs.existsSync(root+'src/models/'+f)&&text(MODELS+f).includes("'../green/grow.js'"));
  const mine=new Set([...fs.readdirSync(own+'src/green').map(f=>GREEN+f),...species.map(f=>MODELS+f)]),module=source=>({format:'module',source,shortCircuit:true});
  registerHooks({
    resolve:(s,c,next)=>{const u=/^(\.|file:)/.test(s)?new URL(s,c.parentURL).href:'';return mine.has(u)?{url:u,format:'module',shortCircuit:true}:next(s,c)},
    load:(u,c,next)=>mine.has(u)?module(text(u)):u===MODELS+'index.js'?module(fs.readFileSync(fileURLToPath(u),'utf8')+species.map((f,i)=>`\nimport * as own${i} from './${f}';`).join('')+`\nObject.assign(CAT,{${species.map((f,i)=>`${f.slice(0,-3)}:own${i}`)}});\n`):next(u,c)});
}
globalThis.self=globalThis;globalThis.window=globalThis;globalThis.location={href:'http://x/',search:'',hash:'',pathname:'/',host:'x',protocol:'http:'};
globalThis.addEventListener??=()=>{};globalThis.matchMedia=()=>({matches:false,addEventListener(){}});globalThis.localStorage={getItem:()=>null,setItem(){}};
const any=()=>new Proxy(function(){},{get:(t,k)=>k===Symbol.toPrimitive?()=>0:k==='width'?10:k==='data'?new Uint8ClampedArray(4*1024*1024):k==='then'?undefined:any(),apply:()=>any(),set:()=>true,construct:()=>any()});
const canvas=()=>({width:1,height:1,style:{},getContext:()=>any(),addEventListener(){},toDataURL:()=>''});
globalThis.document={createElement:canvas,createElementNS:canvas,addEventListener(){},querySelector:()=>null,getElementById:()=>null,documentElement:{style:{},classList:{add(){}}},body:{appendChild(){}},fonts:{load:async()=>{},ready:Promise.resolve(),add(){}},head:{appendChild(){}}};
globalThis.OffscreenCanvas=function(){return canvas()};
globalThis.Image=class{width=1;height=1;async decode(){}addEventListener(){}set src(v){this._s=v;this.onload&&setTimeout(()=>this.onload())}};
// newer versions of the browser game unpack people's pictures in a worker: that one runs here, the others stay silent
globalThis.Worker=class{constructor(u){if(/pixels-worker\.js$/.test(String(u)))this.job=new Function('postMessage',fs.readFileSync(fileURLToPath(u),'utf8').replace(/^onmessage = /m,'return ')+'\n')(data=>this.onmessage?.({data}))}postMessage(data){this.job?.({data})}addEventListener(){}terminate(){}};
globalThis.requestAnimationFrame=f=>setTimeout(f,0);
globalThis.webFetch=globalThis.fetch; // the real one, for steam.mjs
globalThis.fetch=async u=>{u=String(u?.url??u);const p=root+'public/'+u.replace(/^http:\/\/x\//,'').replace(/^\.?\//,'');if(/^https?:/.test(p.slice(root.length+7)))throw Error('offline');try{return new Response(fs.readFileSync(p))}catch{return new Response('',{status:404})}};
import {createRequire} from 'node:module';const sharp=createRequire(root+'package.json')('sharp');
export async function decode(buf){const {data,info}=await sharp(buf).ensureAlpha().raw().toBuffer({resolveWithObject:true});return{width:info.width,height:info.height,pixels:data,close(){}}}
globalThis.createImageBitmap=async b=>b.arrayBuffer?decode(Buffer.from(await b.arrayBuffer())):b;
globalThis.Path2D=class{addPath(){}moveTo(){}lineTo(){}};
// a canvas that can hold one decoded picture and give its dots back
const cv=()=>{const c={width:1,height:1,style:{},addEventListener(){},toDataURL:()=>'',getContext(){return new Proxy({canvas:c,drawImage(im,...a){const q=im.pixels?im:im.pic;if(a.length===8&&q?.pixels&&(a[0]||a[1]||a[2]!==q.width||a[3]!==q.height)){const[x,y,w,h]=a.map(Math.round),o=new Uint8Array(w*h*4);for(let j=0;j<h;j++)o.set(q.pixels.subarray(((y+j)*q.width+x)*4,((y+j)*q.width+x+w)*4),j*w*4);c.pic={width:w,height:h,pixels:o}}else c.pic=im},getImageData(x,y,w,h){const p=c.pic;const out=new Uint8ClampedArray(w*h*4);if(p?.pixels){if(p.width===w&&p.height===h)out.set(p.pixels);else for(let j=0;j<h;j++)for(let i=0;i<w;i++){const o=(Math.min(p.height-1,(y+j)*p.height/c.height|0)*p.width+Math.min(p.width-1,(x+i)*p.width/c.width|0))*4;out.set(p.pixels.subarray(o,o+4),(j*w+i)*4)}}return{data:out,width:w,height:h}},measureText:()=>({width:10})},{get:(t,k)=>k in t?t[k]:any(),set:(t,k,v)=>true})}};return c};
globalThis.document.createElement=cv;globalThis.document.createElementNS=cv;globalThis.OffscreenCanvas=function(w,h){const c=cv();c.width=w;c.height=h;return c};
globalThis.Image=class{width=1;height=1;async decode(){const m=/^data:[^,]*base64,(.*)$/s.exec(this._s);const b=m?Buffer.from(m[1],'base64'):fs.readFileSync(root+'public/'+this._s.replace(/^\.?\//,''));Object.assign(this,await decode(b));this.onload?.()}addEventListener(k,f){if(k=='load')this.onload=f}set src(v){this._s=v;setTimeout(()=>{if(this.onload&&!this.pixels)this.decode().catch(()=>{})})}get src(){return this._s}};
