import { U, project } from '../data.js';
import { H } from '../land.js';
import { Score } from '../sound/score.js';
import { itinerary, localWeek, stops } from './week.js';
import { concert, perform, volley } from './performance.js';

const distance = (a,b) => Math.hypot(a.x-b.x,a.z-b.z);
const places = Object.fromEntries(Object.entries(stops).map(([k,ll]) => {
  const [x,z] = project(...ll);
  return [k,{x,z}];
}));
const managed = () => {};
const musician = key => key === 'violin' ? 'student_f' : 'student_m';
function offset(o,a,b) {
  const c = Math.cos(o.yaw), s = Math.sin(o.yaw);
  return {x:o.x+a*c-b*s,z:o.z+a*s+b*c};
}
function hands(p,left,right,item) {
  p.L = p.s0.L = left;
  p.R = p.s0.R = right;
  if (left === 'talk' || right === 'talk') p.s0.own = [1,1];
  p.has = item ? [item] : [];
}

export class Routines {
  constructor(P,props,sound,play,street) {
    Object.assign(this,{P,props,sound,play,street});
    this.members = new Map();
    this.time = this.next = this.listen = 0;
    this.instruments = {};
    this.week = localWeek(0);
  }
  create(id,o) {
    const P = this.P;
    if (!P.B[id] || P.free.length < 6) return;
    return P.make({id,mode:'stand',how:'weekly',weekly:true,ctl:managed,scale:1,wide:1,style:0,pal:0,...o});
  }
  add(key,id,o) {
    let p = this.members.get(key);
    if (!p || p.gone) {
      p = this.create(id,o);
      if (!p) return;
      this.members.set(key,p);
    }
    p.keep = true;
    return p;
  }
  clearAt(x,z) {
    const s = this.P.s;
    return [1,3].includes(s.surface(x,z)) && !s.resolve({x,z},.38) && !s.bumpPosts({x,z},.33);
  }
  group(B,place,role,count) {
    const center = places[place];
    if (!center || distance(B,center)>60) return;
    for (let i=0;i<count;i++) {
      const key = role + place + i, existing = this.members.get(key);
      if (existing && !existing.gone) { existing.keep=true; continue; }
      const a = i * Math.PI*2/count, runner = role === 'run', photo = role === 'visit';
      const stage = role === 'beat' || role === 'violin';
      const id = stage ? musician(role) : runner ? (i%2?'runner_man':'runner_woman') :
        photo ? (i%2?'tourist_man':'tourist_woman') : ['student_m','dress_woman','student_f','polo_man','linen_woman'][i];
      for (let n=0;n<16;n++) {
        const x = center.x + Math.cos(a)*(stage?0:1.55) + Math.cos(n*2.4)*n*.72;
        const z = center.z + Math.sin(a)*(stage?0:1.55) + Math.sin(n*2.4)*n*.72;
        if (!this.clearAt(x,z) || [...this.members.values()].some(p=>distance(p,{x,z})<.85)) continue;
        const p = this.add(key,id,{x,z,yaw:stage ? Math.PI : photo ? 0 : a-Math.PI/2, role, colourSeed: 100+i});
        if (!p) break;
        if (photo && i%2===0) hands(p,'camera','camera','camera');
        else if (runner) hands(p,null,null);
        else hands(p,'talk','talk');
        if (runner || role==='party') {
          // Walk in together, then mingle. Only accept unobstructed approaches.
          let length=0;
          while (length<14 && this.clearAt(x,z+length+.5)) length+=.5;
          p.end=z; p.z+=length; p.length=length; p.face=p.yaw; p.yaw=0;
        }
        break;
      }
    }
  }
  tables(B,n) {
    this.cafe=null;
    if (!n) return;
    const things=this.props.L.things, near=[];
    for (const type of ['terrassa','terrassa_petita']) for (const o of things[type] || []) {
      const d=distance(B,o);
      if (d<38) near.push({o,d,small:type==='terrassa_petita'});
    }
    near.sort((a,b)=>a.d-b.d);
    for (const {o,small} of near.slice(0,2)) {
      this.cafe ||= o;
      for (let i=0;i<Math.min(n,small?4:10);i++) {
        const j=i>>1, side=i%2?1:-1;
        const at=offset(o,small? (j? .56:-.56) : (j-2)*1.03,(j%2?.07:-.05)+side*.55);
        const p=this.add('seat'+o.x+','+o.z+':'+i,['student_f','polo_man','tourist_man','dress_woman'][i%4],
          {...at,yaw:o.yaw+(side>0?0:Math.PI),sit:.44,mode:'sit',role:'cafe',style:undefined,pal:undefined});
        if (p && i%3===0) hands(p,'lap','talk');
      }
    }
  }
  court(B) {
    this.team=null;
    const beach=this.P.s.beaches;
    if (!this.week.volleyball || !beach) return;
    let net, best=60;
    for (const cell of beach.live.values()) for (const o of cell.items) {
      if (o.name==='volei' && distance(o,B)<best) { net=o; best=distance(o,B); }
    }
    if (!net) return;
    const prefix='court'+net.x+','+net.z+':';
    if (this.P.free.length<10 && !this.members.has(prefix+0)) return;
    const team=[];
    for (let i=0;i<4;i++) {
      const side=i%2?1:-1, at=offset(net,i<2?-1.5:1.5,side*3.7);
      const p=this.add(prefix+i,i===1||i===2?'beach_man':'beach_woman',
        {...at,yaw:net.yaw+(side>0?0:Math.PI),base:beach.height(at.x,at.z),role:'volley'});
      if (!p) return;
      hands(p,'talk','talk');
      p.s0.at ||= [[-.14,1,-.28],[.14,1,-.28]];
      team.push(p);
    }
    this.team=team;
    this.ball ||= volley(this.P.scene);
  }
  rally() {
    const t=this.time/1.65, turn=Math.floor(t), u=t-turn, a=this.team[turn%4], b=this.team[(turn+1)%4];
    for (const p of this.team) {
      const hit=Math.max(0,1-5*(p===a?u:p===b?1-u:1));
      p.y=p.base+.26*hit;
      p.gaze=-.46;
      for (const hand of p.s0.at) hand[1]=1.05+.85*hit;
    }
    const x=a.x+(b.x-a.x)*u, z=a.z+(b.z-a.z)*u;
    this.ball.position.set(x,a.base+(b.base-a.base)*u+2.25+9*u*(1-u),z);
    if (this.turn!==turn && u<.1) this.score?.hit(distance(a,this.P.cam.position));
    this.turn=turn;
  }
  update(B,dt,want) {
    this.time+=dt;
    if (this.time>=this.next) {
      this.next=this.time+.55;
      const w=this.week=localWeek(U.uWet.value), route=itinerary(w);
      for (const p of this.members.values()) p.keep=false;
      this.team=this.cafe=this.party=null;
      if (want>0) {
        if (w.street) this.group(B,route.stage,w.street,1);
        if (w.visit) this.group(B,route.visit,'visit',3);
        if (w.party) { this.party=places[route.friends]; this.group(B,route.friends,'party',5); }
        if (w.morning) this.group(B,route.friends,'run',2);
        this.court(B);
        this.tables(B,w.tables);
      }
      for (const [k,p] of this.members) if (!p.keep || p.gone) { p.gone=1; this.members.delete(k); }
    }
    this.artist=null;
    for (const p of this.members.values()) {
      if (p.gone) continue;
      if (p.role===this.week.street) this.artist=p;
      if (p.end!==undefined) {
        const run=p.role==='run';
        p.v=run?2.7:1.25;
        p.z-=Math.cos(p.yaw)*dt*p.v;
        if (p.z<=p.end || p.length<.5) {
          p.z=p.end;
          if (run && p.length) p.yaw=Math.PI;
          else { p.v=0; p.yaw=p.face; p.end=undefined; }
        } else if (run && p.z>=p.end+p.length) p.yaw=0;
      }
      if (p.role==='party' && !p.v) {
        const beat=Math.sin(p.t*10);
        p.s0.at ||= [[-.29,1,-.28],[.28,1,-.24]];
        p.s0.at[0][1]=1.39+.29*beat;
        p.s0.at[1][1]=1.31-.23*beat;
        p.gaze=.14*beat;
      } else if (p.role==='cafe') {
        p.gaze=.1*Math.sin(p.t*6);
        if (p.R==='talk') p.s0.own[1]=.5+.5*Math.sin(2*p.t);
      }
    }
    this.show(this.artist,this.P.scene,this.time);
    if (this.ball) this.ball.visible=!!this.team;
    if (this.team) this.rally();
  }
  show(p,scene,t) {
    if (this.prop) this.prop.visible=false;
    if (!p) return;
    const g=this.prop=this.instruments[p.role] ||= concert(p.role,scene);
    if (g.parent!==scene) scene.add(g);
    perform(p,g,t);
  }
  leaveMetro() {
    if (this.busker) this.P.free.push(this.busker.row);
    if (this.anchor) this.reserved?.delete(this.slot);
    this.reserved=null;
    this.busker=this.anchor=null;
    this.show(null);
  }
  metro(r) {
    if (!(this.check>r.t)) { this.check=r.t+.5; this.week=localWeek(U.uWet.value); }
    const key=this.week.metro, car=r.F.car, train=car?.train, me=r.F.pos;
    if (this.busker && this.busker.role!==key) this.leaveMetro();
    if (!key || !this.P.density) { if (this.busker) this.leaveMetro(); return; }
    let at;
    if (train) {
      const e=car.matrix.elements;
      at={x:e[12]+2*e[8],y:e[13]+2*e[9],z:e[14]+2*e[10],yaw:Math.atan2(-e[8],e[10])};
    } else {
      const zone=r.S.floors.now;
      if (zone?.[0]!=='p') { if (this.busker) this.leaveMetro(); return; }
      if (!this.anchor || this.zone!==zone) {
        if (!this.anchor && this.retry>r.t && this.zone===zone) return;
        this.retry=r.t+.5;
        if (this.busker) this.leaveMetro();
        this.zone=zone;
        const index=r.S.spots.findIndex((s,i)=>s.zone===zone && !s.buy && !r.used.has('p'+i) && distance(s,me)<28);
        this.anchor=r.S.spots[index];
        if (this.anchor) {
          this.reserved=r.used;
          this.slot='p'+index;
          r.used.add(this.slot);
        }
      }
      if (!this.anchor) return;
      at={...this.anchor,yaw:this.anchor.look ?? r.track(this.anchor)};
    }
    if (!this.busker) {
      this.busker=this.create(musician(key),{x:at.x,z:at.z,yaw:at.yaw,role:key});
      if (!this.busker) { this.leaveMetro(); return; }
      this.P.p.pop(); // Riders.frame uses a temporary draw list. Keep the row until leaveMetro.
      hands(this.busker,'talk','talk');
    }
    const p=this.busker;
    p.x=at.x; p.z=at.z; p.yaw=at.yaw;
    p.y=at.y-H(at.x,at.z);
    const visible=distance(me,p)>.55;
    if (visible) this.P.p.push(p);
    this.show(visible?p:null,r.b.scene,r.t);
  }
  mix(dt,mode) {
    if (!this.sound.m || this.sound.taping || (this.listen-=dt)>0) return;
    this.listen=.14;
    const P=this.P, cam=P.cam;
    if (!cam) return;
    const score=this.score ||= new Score(this.sound.m,__VOLTA_MUSIC__,__VOLTA_ZONES__.map(([lat,lon,radius])=>{
      const [x,z]=project(lat,lon);
      return {x,z,radius};
    }));
    const sounds=[], eye=cam.position, e=cam.matrixWorld.elements;
    function near(p,key,r,g) {
      if (!p || p.gone) return;
      const d=distance(p,eye);
      if (d<r) sounds.push({key,gain:g*(1-d/r)**2,pan:((p.x-eye.x)*e[0]+(p.z-eye.z)*e[2])/(d+1)});
    }
    const artist=P.lent?this.busker:this.artist;
    near(artist,artist?.role,26,.55);
    if (!P.lent) near(this.cafe,'terrace',20,this.week.tables*.055);
    const step=this.street.thieves?.job?.step;
    const chase=step==='run' || this.play.heat.stars>0 || this.play.drive?.chase.on;
    const party=!P.lent && this.party && distance(eye,this.party)<65;
    const tension=this.play.snatch.on || step==='stalk' || score.zones.some(o=>distance(eye,o)<o.radius);
    score.update({chase,party,tension,night:this.week.night},sounds,mode==='ride' || mode==='docked');
  }
}
