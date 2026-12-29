import * as THREE from 'three';
import { whole } from '../land.js';

const sphere = new THREE.SphereGeometry(1, 12, 8), box = new THREE.BoxGeometry(2, 2, 2);
function piece(group, geometry, color, x,y,z, a,b,c) {
  const mesh = new THREE.Mesh(geometry, new THREE.MeshStandardMaterial({color}));
  mesh.scale.set(a,b,c);
  mesh.position.set(x,y,z);
  group.add(mesh);
  return mesh;
}

export function concert(key, scene) {
  const group = new THREE.Group();
  scene.add(group);
  const wood = 0xb15021, black = 0x221912;
  if (key === 'violin') {
    piece(group,sphere,wood,-.09,1.48,-.17,.102,.046,.14);
    piece(group,sphere,wood,-.09,1.48,-.32,.08,.04,.11);
    piece(group,box,black,-.09,1.52,-.43,.022,.012,.22);
    piece(group,sphere,wood,-.09,1.52,-.66,.032,.031,.047);
    const bow = group.userData.bow = piece(group,box,0xe3bc87,-.08,1.555,-.27,.35,.006,.006);
    bow.rotation.z = -.14;
  } else {
    piece(group,box,black,.09,1.45,-.21,.021,.114,.021).rotation.z = .6;
    piece(group,sphere,0x737880,.03,1.54,-.21,.043,.05,.043);
  }
  return whole(group);
}

export function perform(p, group, time) {
  group.visible = true;
  group.position.set(p.x, p.y, p.z);
  group.rotation.y = -p.yaw;
  const bow = group.userData.bow, pulse = Math.sin(time * Math.PI * 3.2);
  if (bow) bow.position.x = -.025 + .13 * Math.sin(time * 5);
  const q = p.s0;
  q.at ??= [[0,0,0],[0,0,0]];
  q.at[0][0] = bow ? -.09 : -.26;
  q.at[0][1] = bow ? 1.48 : 1.25 + .16 * pulse;
  q.at[0][2] = bow ? -.52 : -.39;
  q.at[1][0] = bow ? bow.position.x + .33 : .11;
  q.at[1][1] = bow ? 1.5 : 1.43;
  q.at[1][2] = bow ? -.27 : -.21;
  p.gaze = bow ? .16 : .1 * pulse;
}

export function volley(scene) {
  return piece(scene,sphere,0xffcb37,0,0,0,.108,.108,.108);
}
