<template>
  <div ref="containerRef" style="width: 100%; height: 100%; overflow: hidden; background-color: #1e1e1e;"></div>
</template>

<script setup lang="ts">
import { ref, onMounted, onUnmounted, watch } from 'vue';
import * as THREE from 'three';
import { OBJLoader } from 'three/examples/jsm/loaders/OBJLoader.js';
import { MTLLoader } from 'three/examples/jsm/loaders/MTLLoader.js';
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';
import { TransformControls } from 'three/examples/jsm/controls/TransformControls.js'; // [GIZMO1]
import { LineSegments2 } from 'three/examples/jsm/lines/LineSegments2.js'; // [SEAM3D2]
import { LineSegmentsGeometry } from 'three/examples/jsm/lines/LineSegmentsGeometry.js'; // [SEAM3D2]
import { LineMaterial } from 'three/examples/jsm/lines/LineMaterial.js'; // [SEAM3D2]

interface Props {
  meshData: string | null;
  mtlData: string | null;
  textureMap: Record<string, string> | null;
  textureMappingMode?: 'strict' | 'heuristic';
  showWireframe?: boolean; // [WIRE-TOGGLE1]
  hoveredFace?: number; // [HOVER-SYNC1]
  cutMode?: boolean; // [CUT3D1]
  pendingCuts?: number[]; // [CUT3D4]
  pendingJoins?: number[]; // [CUT3D4]
  bgColor?: string; // [THEME-3D1]
  gizmoPfx?: string | null; gizmoMode?: string; gizmoCenter?: number[]; gizmoFaces?: number[]; partFaces?: number[]; gizmoKind?: string; gizmoFaceList?: number[]; // [GIZMO1] [PARTS1] [PARTS2]
  selectedFaces?: number[]; // [SEL-PIECE1]
  facePieces?: number[]; // [SEAM3D1]
}

const props = withDefaults(defineProps<Props>(), {
  meshData: null,
  mtlData: null,
  textureMap: () => null,
  textureMappingMode: 'heuristic',
  showWireframe: false,
  hoveredFace: -1,
  bgColor: '#e5e7eb',
  selectedFaces: () => [],
  facePieces: () => []
});
const emit = defineEmits<{ (e: 'hover-face', fi: number): void; (e: 'click-face', fi: number): void; (e: 'edge-click', eids: number[]): void; (e: 'model-transform', p: { pfx: string; dp: number[]; q: number[] }): void; (e: 'part-transform', p: { kind: string; dp: number[]; q: number[] }): void }>(); // [HOVER-SYNC1] [SEL-PIECE1]

const containerRef = ref<HTMLDivElement | null>(null);

let scene: THREE.Scene;
let camera: THREE.PerspectiveCamera;
let renderer: THREE.WebGLRenderer;
let controls: OrbitControls;
let animationFrameId: number;
let currentModel: THREE.Group | null = null;

// [HOVER-3D1]
let hoverMesh: THREE.Mesh | null = null;
let selPieceMesh3D: THREE.Mesh | null = null; // [SEL-PIECE1]
let downPos3D = { x: 0, y: 0 }; // [SEL-PIECE1]
let pickMeshes: THREE.Mesh[] = [];
let faceMap3D: Array<{ mesh: THREE.Mesh; a: number; b: number; c: number } | null> = []; // [HOVER-SYNC1]
const hoverRay = new THREE.Raycaster();
let adj3D: Map<number, Set<number>> | null = null; let nv3D = 0; let objVerts3D: number[][] = []; let faceVerts3D: number[][] = []; // [CUT3D1]
const hoverPointer = new THREE.Vector2();

function showHoverTri3D(mesh: THREE.Mesh, a: number, b: number, c: number) {
  if (!hoverMesh) return;
  const position = mesh.geometry.getAttribute('position');
  if (!position) return;
  const points = new Float32Array(9);
  [a, b, c].forEach((index, i) => {
    const v = new THREE.Vector3().fromBufferAttribute(position, index).applyMatrix4(mesh.matrixWorld);
    points.set([v.x, v.y, v.z], i * 3);
  });
  hoverMesh.geometry.setAttribute('position', new THREE.BufferAttribute(points, 3));
  hoverMesh.geometry.computeBoundingSphere();
  hoverMesh.visible = true;
}
function clearHover3D(silent = false) {
  if (hoverMesh) hoverMesh.visible = false;
  if (!silent) emit('hover-face', -1);
}

function moveHover3D(event: PointerEvent) {
  if (!currentModel || !hoverMesh || event.buttons !== 0) {
    clearHover3D();
    return;
  }

  const rect = renderer.domElement.getBoundingClientRect();
  if (!rect.width || !rect.height) return;

  hoverPointer.set(
    ((event.clientX - rect.left) / rect.width) * 2 - 1,
    -((event.clientY - rect.top) / rect.height) * 2 + 1
  );

  scene.updateMatrixWorld(true);
  camera.updateMatrixWorld(true);
  hoverRay.setFromCamera(hoverPointer, camera);

  const hit = hoverRay.intersectObjects(pickMeshes, false)[0];
  if (!hit || !hit.face) {
    clearHover3D();
    return;
  }

  const mesh = hit.object as THREE.Mesh;
  showHoverTri3D(mesh, hit.face.a, hit.face.b, hit.face.c);
  const lut = (mesh.userData as any).triToFi as number[] | undefined;
  const fi = (lut && hit.faceIndex !== undefined && hit.faceIndex >= 0) ? (lut[hit.faceIndex] ?? -1) : -1;
  emit('hover-face', fi);
}

function addWire3D(model: THREE.Group) {
  pickMeshes = [];

  model.traverse(child => {
    if ((child as THREE.Mesh).isMesh) {
      pickMeshes.push(child as THREE.Mesh);
    }
  });

  for (const mesh of pickMeshes) {
    const wire = new THREE.LineSegments(
      new THREE.WireframeGeometry(mesh.geometry),
      new THREE.LineBasicMaterial({
        color: 0x202020,
        transparent: true,
        opacity: 0.45,
        depthWrite: false
      })
    );
    wire.raycast = () => {};
    wire.userData.pepaWire = true;
    wire.visible = props.showWireframe;
    mesh.add(wire);
  }
}

const init = () => {
  if (!containerRef.value) return;

  scene = new THREE.Scene();
  scene.background = new THREE.Color(0x1e1e1e);

  const aspect = containerRef.value.clientWidth / containerRef.value.clientHeight;
  camera = new THREE.PerspectiveCamera(45, aspect, 0.1, 1000);
  camera.position.set(0, 5, 15);

  renderer = new THREE.WebGLRenderer({ antialias: true });
  renderer.setSize(containerRef.value.clientWidth, containerRef.value.clientHeight);
  renderer.setPixelRatio(window.devicePixelRatio);
  renderer.outputColorSpace = THREE.SRGBColorSpace;
  renderer.toneMapping = THREE.ACESFilmicToneMapping;
  renderer.toneMappingExposure = 1.0;
  containerRef.value.appendChild(renderer.domElement);

  hoverMesh = new THREE.Mesh(
    new THREE.BufferGeometry(),
    new THREE.MeshBasicMaterial({
      color: 0xffb020,
      transparent: true,
      opacity: 0.65,
      side: THREE.DoubleSide,
      depthWrite: false,
      polygonOffset: true,
      polygonOffsetFactor: -2,
      polygonOffsetUnits: -2
    })
  );
  hoverMesh.visible = false;
  hoverMesh.renderOrder = 10;
  scene.add(hoverMesh);
  selPieceMesh3D = new THREE.Mesh(
    new THREE.BufferGeometry(),
    new THREE.MeshBasicMaterial({
      color: 0x40c0e0,
      transparent: true,
      opacity: 0.75,
      side: THREE.DoubleSide,
      depthWrite: false,
      polygonOffset: true,
      polygonOffsetFactor: -1,
      polygonOffsetUnits: -1
    })
  );
  selPieceMesh3D.visible = false;
  selPieceMesh3D.renderOrder = 9;
  scene.add(selPieceMesh3D);

  renderer.domElement.addEventListener('pointermove', moveHover3D);
  // [CUT3D1] режим резов в 3D: подсветка ближайшего ребра и клик по нему
  const cutRay3D = new THREE.Raycaster(); const cutPtr3D = new THREE.Vector2(); let edgeHoverLine3D: any = null; let cutDown3D: any = null; let cutEid3D = -1;
  const hideEdge3D = () => { if (edgeHoverLine3D) edgeHoverLine3D.visible = false; cutEid3D = -1; };
  const pickEdge3D = (ev: PointerEvent) => {
    if (!currentModel || !faceVerts3D.length) return null;
    const rect = renderer.domElement.getBoundingClientRect();
    cutPtr3D.set(((ev.clientX - rect.left) / rect.width) * 2 - 1, -((ev.clientY - rect.top) / rect.height) * 2 + 1);
    cutRay3D.setFromCamera(cutPtr3D, camera);
    const hit: any = cutRay3D.intersectObjects(pickMeshes, false)[0];
    if (!hit || hit.faceIndex === undefined || hit.faceIndex < 0) return null;
    const lut = (hit.object.userData as any).triToFi as number[] | undefined;
    const fi = lut ? (lut[hit.faceIndex] ?? -1) : -1;
    const rec: any = fi >= 0 ? faceMap3D[fi] : null; const fv = fi >= 0 ? faceVerts3D[fi] : null;
    if (!rec || !fv) return null;
    const pos: any = rec.mesh.geometry.getAttribute('position');
    const gis: number[] = [rec.a, rec.b, rec.c];
    const ov: number[] = gis.map((gi: number) => {
      let best = -1, bd = Infinity;
      for (const vi of fv) { const v = objVerts3D[vi]; if (!v) continue; const d = (v[0] - pos.getX(gi)) ** 2 + (v[1] - pos.getY(gi)) ** 2 + (v[2] - pos.getZ(gi)) ** 2; if (d < bd) { bd = d; best = vi; } }
      return best;
    });
    const wp: THREE.Vector3[] = gis.map((gi: number) => new THREE.Vector3().fromBufferAttribute(pos, gi).applyMatrix4(rec.mesh.matrixWorld));
    let bi = -1, bdist = Infinity;
    for (let i = 0; i < 3; i++) {
      const a = wp[i], b = wp[(i + 1) % 3]; const ab = new THREE.Vector3().subVectors(b, a);
      const t = Math.max(0, Math.min(1, new THREE.Vector3().subVectors(hit.point, a).dot(ab) / Math.max(ab.lengthSq(), 1e-18)));
      const d = a.clone().addScaledVector(ab, t).distanceTo(hit.point);
      if (d < bdist) { bdist = d; bi = i; }
    }
    const va = ov[bi], vb = ov[(bi + 1) % 3];
    if (va < 0 || vb < 0 || va === vb) return null;
    return { eid: Math.min(va, vb) * nv3D + Math.max(va, vb), a: wp[bi], b: wp[(bi + 1) % 3], va, vb };
  };
    // [CUT3D3] цепочка рёбер (двойной клик) и отложенный одиночный клик
  let clickTimer3D: any = null; let clickEid3D = -1; const CHAIN_COS = 0.8;
  const buildAdj3D = () => {
    if (adj3D) return adj3D;
    const mp = new Map<number, Set<number>>();
    const add = (x: number, y: number) => { let s = mp.get(x); if (!s) { s = new Set<number>(); mp.set(x, s); } s.add(y); };
    for (const fv of faceVerts3D) { if (!fv) continue; for (let i = 0; i < 3; i++) { const a = fv[i], b = fv[(i + 1) % 3]; add(a, b); add(b, a); } }
    adj3D = mp; return mp;
  };
  const chain3D = (va: number, vb: number): number[] => {
    const adj = buildAdj3D();
    const dir = (a: number, b: number) => { const p = objVerts3D[a], q = objVerts3D[b]; const d = [q[0] - p[0], q[1] - p[1], q[2] - p[2]]; const l = Math.hypot(d[0], d[1], d[2]) || 1; return [d[0] / l, d[1] / l, d[2] / l]; };
    const eidOf = (a: number, b: number) => Math.min(a, b) * nv3D + Math.max(a, b);
    const first = eidOf(va, vb); const seen = new Set<number>([first]); const res: number[] = [first];
    const walk = (from: number, to: number) => {
      let a = from, b = to;
      for (let n = 0; n < 400; n++) {
        const d0 = dir(a, b); let best = -1, bc = CHAIN_COS; const nb = adj.get(b); if (!nb) break;
        nb.forEach((w: number) => { if (w === a) return; const e = eidOf(b, w); if (seen.has(e)) return; const d1 = dir(b, w); const c = d0[0] * d1[0] + d0[1] * d1[1] + d0[2] * d1[2]; if (c > bc) { bc = c; best = w; } });
        if (best < 0) break;
        const e2 = eidOf(b, best); seen.add(e2); res.push(e2); a = b; b = best;
      }
    };
    walk(va, vb); walk(vb, va);
    return res;
  };  const showEdge3D = (a: THREE.Vector3, b: THREE.Vector3, eid: number) => {
    const g = new LineSegmentsGeometry(); g.setPositions([a.x, a.y, a.z, b.x, b.y, b.z]);
    if (!edgeHoverLine3D) {
      const lm = new LineMaterial({ color: 0xff00ff, linewidth: 5 }); lm.depthTest = false;
      const sz = renderer.getSize(new THREE.Vector2()); lm.resolution.set(sz.x, sz.y);
      edgeHoverLine3D = new LineSegments2(g, lm); edgeHoverLine3D.renderOrder = 30; scene.add(edgeHoverLine3D);
    } else { edgeHoverLine3D.geometry.dispose(); edgeHoverLine3D.geometry = g; }
    edgeHoverLine3D.visible = true; cutEid3D = eid;
  };
  renderer.domElement.addEventListener('pointermove', (ev: PointerEvent) => {
    if (!props.cutMode) { if (edgeHoverLine3D && edgeHoverLine3D.visible) hideEdge3D(); return; }
    if (ev.buttons !== 0) { hideEdge3D(); return; }
    const r = pickEdge3D(ev); if (!r) { hideEdge3D(); return; }
    if (r.eid !== cutEid3D) showEdge3D(r.a, r.b, r.eid);
  });
  renderer.domElement.addEventListener('pointerdown', (ev: PointerEvent) => { if (ev.button === 0) cutDown3D = { x: ev.clientX, y: ev.clientY }; });
  renderer.domElement.addEventListener('pointerup', (ev: PointerEvent) => {
    if (!props.cutMode || ev.button !== 0 || !cutDown3D) return;
    const moved = Math.hypot(ev.clientX - cutDown3D.x, ev.clientY - cutDown3D.y); cutDown3D = null;
    if (moved > 4) return;
    const r = pickEdge3D(ev); if (!r) return;
    console.log('[CUT3D1] eid', r.eid, 'nv', nv3D);
    hideEdge3D();
    if (clickTimer3D) { clearTimeout(clickTimer3D); clickTimer3D = null; if (clickEid3D === r.eid) { const ch = chain3D(r.va, r.vb); console.log('[CUT3D3] цепочка из ' + ch.length + ' рёбер'); emit('edge-click', ch); return; } emit('edge-click', [clickEid3D]); }
    clickEid3D = r.eid; const one = r.eid; clickTimer3D = setTimeout(() => { clickTimer3D = null; emit('edge-click', [one]); }, 260);
  });
  watch(() => props.cutMode, (v) => { if (!v) hideEdge3D(); else emit('click-face', -1); }); // [CUT-SEL2]
  // [CUT3D4] накопленные (ещё не применённые) резы и склейки
  let pendLineCut3D: any = null; let pendLineJoin3D: any = null;
  const buildPending3D = () => {
    const mk = (old: any, ids: number[] | undefined, color: number) => {
      if (old) { scene.remove(old); old.geometry.dispose(); old.material.dispose(); }
      if (!ids || !ids.length || !nv3D) return null;
      const rec0: any = faceMap3D.find((r: any) => !!r); if (!rec0) return null;
      scene.updateMatrixWorld(true);
      const mw = rec0.mesh.matrixWorld; const arr: number[] = []; const va = new THREE.Vector3(); const vb = new THREE.Vector3();
      ids.forEach((eid: number) => {
        const a = Math.floor(eid / nv3D), b = eid % nv3D; const pa = objVerts3D[a], pb = objVerts3D[b]; if (!pa || !pb) return;
        va.set(pa[0], pa[1], pa[2]).applyMatrix4(mw); vb.set(pb[0], pb[1], pb[2]).applyMatrix4(mw);
        arr.push(va.x, va.y, va.z, vb.x, vb.y, vb.z);
      });
      if (!arr.length) return null;
      const g = new LineSegmentsGeometry(); g.setPositions(arr);
      const lm = new LineMaterial({ color, linewidth: 5 }); const sz = renderer.getSize(new THREE.Vector2()); lm.resolution.set(sz.x, sz.y);
      const ls = new LineSegments2(g, lm); ls.renderOrder = 25; scene.add(ls); return ls;
    };
    pendLineCut3D = mk(pendLineCut3D, props.pendingCuts, 0xff00ff);
    pendLineJoin3D = mk(pendLineJoin3D, props.pendingJoins, 0x22c55e);
  };
  watch(() => [props.pendingCuts, props.pendingJoins], buildPending3D, { deep: true });
  renderer.domElement.addEventListener('pointerleave', clearHover3D);
  const onPointerDown3D = (e: PointerEvent) => { if (e.button === 0) downPos3D = { x: e.clientX, y: e.clientY }; clearHover3D(); };
  const onPointerUp3D = (e: PointerEvent) => {
    if (e.button !== 0 || !currentModel) return;
    if (Math.hypot(e.clientX - downPos3D.x, e.clientY - downPos3D.y) > 4) return;
    const rect = renderer.domElement.getBoundingClientRect();
    if (!rect.width || !rect.height) return;
    hoverPointer.set(((e.clientX - rect.left) / rect.width) * 2 - 1, -((e.clientY - rect.top) / rect.height) * 2 + 1);
    scene.updateMatrixWorld(true); camera.updateMatrixWorld(true);
    hoverRay.setFromCamera(hoverPointer, camera);
    const hit = hoverRay.intersectObjects(pickMeshes, false)[0];
    if (!hit || !hit.face) { emit('click-face', -1); return; }
    const mesh = hit.object as THREE.Mesh;
    const lut = (mesh.userData as any).triToFi as number[] | undefined;
    const fi = (lut && hit.faceIndex !== undefined && hit.faceIndex >= 0) ? (lut[hit.faceIndex] ?? -1) : -1;
    emit('click-face', fi);
  };
  renderer.domElement.addEventListener('pointerdown', onPointerDown3D);
  renderer.domElement.addEventListener('pointerup', onPointerUp3D);

  controls = new OrbitControls(camera, renderer.domElement); initGizmo();
  controls.enableDamping = true;
  controls.dampingFactor = 0.05;

  const ambientLight = new THREE.AmbientLight(0xffffff, 0.8);
  scene.add(ambientLight);

  const dirLight1 = new THREE.DirectionalLight(0xffffff, 1.0);
  dirLight1.position.set(5, 10, 7);
  scene.add(dirLight1);

  const dirLight2 = new THREE.DirectionalLight(0xffffff, 0.4);
  dirLight2.position.set(-5, -5, -5);
  scene.add(dirLight2);

  const gridHelper = new THREE.GridHelper(20, 20, 0x888888, 0x444444);
  scene.add(gridHelper);

  const axesHelper = new THREE.AxesHelper(5);
  scene.add(axesHelper);

  animate();
};

const animate = () => {
  animationFrameId = requestAnimationFrame(animate);
  controls.update();
  renderer.render(scene, camera);
};

const disposeModel = (obj: THREE.Object3D) => {
  obj.traverse(child => {
    if ((child as THREE.LineSegments).isLineSegments) {
      const line = child as THREE.LineSegments;
      line.geometry.dispose();
      const materials = Array.isArray(line.material)
        ? line.material : [line.material];
      materials.forEach(material => material.dispose());
    }
  });
  obj.traverse((child) => {
    if ((child as THREE.Mesh).isMesh) {
      const mesh = child as THREE.Mesh;
      mesh.geometry.dispose();
      if (Array.isArray(mesh.material)) {
        mesh.material.forEach(mat => mat.dispose());
      } else {
        mesh.material.dispose();
      }
    }
  });
};
// [GIZMO1] TransformControls: перемещение/вращение отдельной модели (меши определяются по префиксу материала m2_, m3_...)
let tctl: any = null;
let gizPivot: THREE.Object3D | null = null;
let gizDragMeshes: THREE.Object3D[] = [];
const gizStartPos = new THREE.Vector3();
const gizMeshPfx = (m: any): string => {
  const mm = Array.isArray(m.material) ? m.material[0] : m.material;
  const r = /^(m\d+_)/.exec((mm && mm.name) || '');
  return r ? r[1] : '';
};
const gizMeshInRange = (m: any): boolean => {
  const r: any = props.gizmoFaces;
  const lut: number[] | undefined = m.userData && m.userData.triToFi;
  if (!r || r.length !== 2 || !lut) return false;
  for (let i = 0; i < lut.length; i++) { if (lut[i] >= 0) return lut[i] >= r[0] && lut[i] < r[1]; }
  return false;
};
// [PARTS2] гизмо частей: вращение вокруг шарнира (временный сдвиг вершин части и потомков) и перенос шарнира
let gizVerts: Array<{ mesh: any; idx: number[]; orig: Float32Array }> = [];
const gizCollectVerts = () => {
  gizVerts = [];
  const per = new Map<any, Set<number>>();
  for (const fi of (props.gizmoFaceList || [])) {
    const rec: any = faceMap3D[fi];
    if (!rec) continue;
    let st = per.get(rec.mesh);
    if (!st) { st = new Set<number>(); per.set(rec.mesh, st); }
    st.add(rec.a); st.add(rec.b); st.add(rec.c);
  }
  per.forEach((st, mesh) => {
    const pos = mesh.geometry.getAttribute('position');
    const idx = Array.from(st);
    const orig = new Float32Array(idx.length * 3);
    idx.forEach((vi, j) => { orig[j * 3] = pos.getX(vi); orig[j * 3 + 1] = pos.getY(vi); orig[j * 3 + 2] = pos.getZ(vi); });
    gizVerts.push({ mesh, idx, orig });
  });
};
const gizApplyRot = () => {
  if (!gizPivot) return;
  const P = gizPivot.position, Q = gizPivot.quaternion;
  const tmp = new THREE.Vector3();
  const inv = new THREE.Matrix4();
  scene.updateMatrixWorld(true);
  for (const g of gizVerts) {
    inv.copy(g.mesh.matrixWorld).invert();
    const pos = g.mesh.geometry.getAttribute('position');
    g.idx.forEach((vi: number, j: number) => {
      tmp.set(g.orig[j * 3], g.orig[j * 3 + 1], g.orig[j * 3 + 2]).applyMatrix4(g.mesh.matrixWorld);
      tmp.sub(P).applyQuaternion(Q).add(P).applyMatrix4(inv);
      pos.setXYZ(vi, tmp.x, tmp.y, tmp.z);
    });
    pos.needsUpdate = true;
  }
};
const updateGizmo = () => {
  if (!tctl || !gizPivot) return;
  const c: any = props.gizmoCenter;
  if (props.gizmoPfx == null || !currentModel || !c || c.length !== 3) { tctl.detach(); return; }
  currentModel.updateMatrixWorld(true);
  gizPivot.position.copy(currentModel.localToWorld(new THREE.Vector3(c[0], c[1], c[2])));
  gizPivot.quaternion.identity();
  const kind = props.gizmoKind || 'model';
  tctl.setMode(kind === 'part-rot' ? 'rotate' : kind === 'part-pivot' ? 'translate' : (props.gizmoMode === 'rotate' ? 'rotate' : 'translate'));
  tctl.setSpace('world');
  tctl.attach(gizPivot);
};
const initGizmo = () => {
  if (tctl) return;
  tctl = new TransformControls(camera, renderer.domElement);
  gizPivot = new THREE.Object3D();
  scene.add(gizPivot);
  scene.add((tctl.getHelper ? tctl.getHelper() : tctl) as THREE.Object3D);
  tctl.addEventListener('objectChange', () => { if (props.gizmoKind === 'part-rot' && gizVerts.length) gizApplyRot(); });
  tctl.addEventListener('dragging-changed', (e: any) => {
    controls.enabled = !e.value;
    if (!gizPivot || !currentModel) return;
    const kind = props.gizmoKind || 'model';
    if (e.value) {
      gizStartPos.copy(gizPivot.position);
      if (kind === 'part-rot') { gizCollectVerts(); return; }
      if (kind === 'part-pivot') return;
      gizDragMeshes = [];
      currentModel.traverse((ch: any) => { if (ch.isMesh && gizMeshInRange(ch)) gizDragMeshes.push(ch); });
      scene.updateMatrixWorld(true);
      for (const m of gizDragMeshes) gizPivot.attach(m);
    } else {
      const s = currentModel.scale.x || 1;
      const d = gizPivot.position.clone().sub(gizStartPos).divideScalar(s);
      const q = gizPivot.quaternion;
      const moved = d.length() > 1e-9 || Math.abs(q.w) < 0.9999999;
      if (kind === 'model') {
        scene.updateMatrixWorld(true);
        for (const m of gizDragMeshes) currentModel.attach(m);
        gizDragMeshes = [];
        if (moved) emit('model-transform', { pfx: props.gizmoPfx ?? '', dp: [d.x, d.y, d.z], q: [q.x, q.y, q.z, q.w] });
      } else {
        gizVerts = [];
        if (moved) emit('part-transform', { kind, dp: [d.x, d.y, d.z], q: [q.x, q.y, q.z, q.w] });
      }
    }
  });
};
watch(() => [props.gizmoPfx, props.gizmoMode, props.gizmoCenter, props.gizmoKind], updateGizmo, { deep: true });

// [LOADQ1] очередь загрузок: без наслоения старой модели на новую при асинхронной загрузке текстур
let loadGen = 0;
let loadChain: Promise<void> = Promise.resolve();
const loadModel = (objText: string, mtlText: string | null, texMap: Record<string, string> | null): Promise<void> => {
  const gen = ++loadGen;
  loadChain = loadChain.then(async () => {
    if (gen !== loadGen) return;
    try { await loadModelImpl(objText, mtlText, texMap); } catch (e) { console.error('[LOADQ1]', e); }
  });
  return loadChain;
};
const loadModelImpl = async (objText: string, mtlText: string | null, texMap: Record<string, string> | null) => {
  clearHover3D();
  pickMeshes = [];
  if (currentModel) {
    scene.remove(currentModel);
    disposeModel(currentModel);
    currentModel = null;
  }

  let parsedObj: THREE.Group;

  if (mtlText) {
    const mtlLoader = new MTLLoader();
    const materials = mtlLoader.parse(mtlText, '');
    materials.preload();
    parsedObj = new OBJLoader().setMaterials(materials).parse(objText);
  } else {
    parsedObj = new OBJLoader().parse(objText);
  }

  // Collect all texture loading promises
  const texturePromises: Promise<void>[] = [];
  const mtlTexByMat: Record<string, string> = {}; // [TEX-MTL1] newmtl -> имя файла map_Kd
  if (mtlText) {
    let curMtl = '';
    for (const ln of mtlText.split(/\r?\n/)) {
      const s = ln.trim();
      const m1 = /^newmtl\s+(.+)$/i.exec(s);
      if (m1) { curMtl = m1[1].trim(); continue; }
      const m2 = /^map_Kd\s+(.+)$/i.exec(s);
      if (m2 && curMtl) {
        const parts = m2[1].trim().split(/\s+/);
        mtlTexByMat[curMtl] = (parts[parts.length - 1].split(/[\\/]/).pop() || '').toLowerCase();
      }
    }
  }

  if (texMap && Object.keys(texMap).length > 0) {
    const texKeys = Object.keys(texMap);
    const isHeuristic = props.textureMappingMode === 'heuristic';

    parsedObj.traverse((child) => {
      if ((child as THREE.Mesh).isMesh) {
        const mesh = child as THREE.Mesh;
        const mat = mesh.material as THREE.MeshPhongMaterial;

        if (!mesh.geometry.attributes.uv) return;

        let targetUrl: string | null = null;

        if (mat.name) {
          if (texMap[mat.name]) {
            targetUrl = texMap[mat.name];
          }

          if (!targetUrl && isHeuristic) {
            const nameTokens = mat.name.toLowerCase().split(/[^a-z0-9]+/).filter(t => t.length >= 3);
            for (const key of texKeys) {
              const keyLower = key.toLowerCase();
              for (const token of nameTokens) {
                if (keyLower === token || keyLower.includes(token) || token.includes(keyLower)) {
                  targetUrl = texMap[key];
                  break;
                }
              }
              if (targetUrl) break;
            }
          }
        }

        if (!targetUrl && mat.name && mtlTexByMat[mat.name]) { // [TEX-MTL1]
          const want = mtlTexByMat[mat.name];
          const k = texKeys.find((x) => (x.split(/[\\/]/).pop() || '').toLowerCase() === want);
          if (k) targetUrl = texMap[k];
        }

        if (!targetUrl && isHeuristic && texKeys.length === 1 && !mat.map) {
          targetUrl = texMap[texKeys[0]];
        }

        if (targetUrl) {
          // Create promise for this texture
          const promise = new Promise<void>((resolve) => {
            const img = new Image();
            img.onload = () => {
              const tex = new THREE.Texture(img);
              tex.colorSpace = THREE.SRGBColorSpace;
              tex.anisotropy = renderer.capabilities.getMaxAnisotropy(); // [TEX-B] анизотропная фильтрация — убирает размытие текстуры под углом
              tex.generateMipmaps = true; tex.minFilter = THREE.LinearMipmapLinearFilter; tex.magFilter = THREE.LinearFilter; // [TEX-B]
              // [U1-v2] tiling support for intentional UV repeats (eyes etc.)
              tex.wrapS = THREE.RepeatWrapping;
              tex.wrapT = THREE.RepeatWrapping;
              tex.needsUpdate = true;

              // [U1-v2] RepeatWrapping handles intentional repeats (1..4);
              // only real pixel-space UVs (> 4 repeats) are normalized by the texture size
              const UV_REPEAT_LIMIT = 4.0;
              const uvs = mesh.geometry.attributes.uv;
              let maxU = -Infinity, maxV = -Infinity;
              for (let i = 0; i < uvs.count; i++) {
                const u = uvs.getX(i);
                const v = uvs.getY(i);
                if (u > maxU) maxU = u;
                if (v > maxV) maxV = v;
              }

              if (maxU > UV_REPEAT_LIMIT || maxV > UV_REPEAT_LIMIT) {
                const texW = img.width > 0 ? img.width : 1;
                const texH = img.height > 0 ? img.height : 1;

                for (let i = 0; i < uvs.count; i++) {
                  uvs.setXY(i, uvs.getX(i) / texW, uvs.getY(i) / texH);
                }
                uvs.needsUpdate = true;
              }

              mat.map = tex;
              mat.color.set(0xffffff);

              if (mat.name?.toLowerCase().includes('eye')) {
                mat.transparent = true;
                mat.alphaTest = 0.1;
              }

              mat.needsUpdate = true;
              resolve();
            };
            img.onerror = () => resolve(); // Resolve even on error to not block
            img.src = targetUrl!;
          });
          texturePromises.push(promise);
        }
      }
    });
  }

  // Wait for all textures to load before adding model to scene
  await Promise.all(texturePromises);
  { // [TEX-3D] диагностика: какие материалы получили текстуру
    const assigned: string[] = [];
    const missed: string[] = [];
    let meshCount = 0;
    parsedObj.traverse((child: any) => {
      if ((child as any).isMesh) {
        meshCount++;
        const mm: any = (child as any).material;
        const nm = Array.isArray(mm) ? mm.map((x: any) => (x && x.name) || '(anon)').join('+') : ((mm && mm.name) || '(без имени)');
        const hasMap = Array.isArray(mm) ? mm.some((x: any) => x && x.map) : !!(mm && mm.map);
        (hasMap ? assigned : missed).push(nm);
      }
    });
    console.log('[TEX-3D] мешей: ' + meshCount + ' | с текстурой: ' + JSON.stringify(assigned) + ' | БЕЗ текстуры: ' + JSON.stringify(missed) + ' | ключи texMap: ' + JSON.stringify(texMap ? Object.keys(texMap) : []));
  }

  const box = new THREE.Box3().setFromObject(parsedObj);
  const center = box.getCenter(new THREE.Vector3());
  const size = box.getSize(new THREE.Vector3());
  const maxDim = Math.max(size.x, size.y, size.z);
  const scale = maxDim > 0 ? 10 / maxDim : 1;

  parsedObj.scale.setScalar(scale);
  parsedObj.position.x -= center.x * scale;
  parsedObj.position.z -= center.z * scale;
  parsedObj.position.y -= box.min.y * scale;

  addWire3D(parsedObj);
  // [HOVER-SYNC1] точное сопоставление треугольников OBJ <-> Three.js (поиск по соседним ячейкам + d2)
  faceMap3D = []; faceVerts3D = []; objVerts3D = []; nv3D = 0; adj3D = null;
  if (objText) {
    const vs: number[][] = [];
    const objTris: Array<{ cx: number; cy: number; cz: number; used: boolean }> = [];
    const grid = new Map<string, number[]>();
    const cell = 0.005;
    for (const raw of objText.split(/\r?\n/)) {
      const ln = raw.trim();
      if (ln.startsWith('v ')) {
        const p = ln.slice(2).trim().split(/\s+/);
        vs.push([parseFloat(p[0]) || 0, parseFloat(p[1]) || 0, parseFloat(p[2]) || 0]);
      } else if (ln.startsWith('f ')) {
        const idx = ln.slice(2).trim().split(/\s+/).map(t => { let k = parseInt(t.split('/')[0], 10); return k < 0 ? vs.length + k : k - 1; });
        for (let k = 1; k + 1 < idx.length; k++) {
          const a = vs[idx[0]], b = vs[idx[k]], c = vs[idx[k + 1]];
          const fi = objTris.length;
          if (a && b && c) {
            const cx = (a[0] + b[0] + c[0]) / 3, cy = (a[1] + b[1] + c[1]) / 3, cz = (a[2] + b[2] + c[2]) / 3;
            objTris.push({ cx, cy, cz, used: false });
            const gk = Math.floor(cx / cell) + '_' + Math.floor(cy / cell) + '_' + Math.floor(cz / cell);
            let arr = grid.get(gk); if (!arr) { arr = []; grid.set(gk, arr); }
            arr.push(fi);
          } else {
            objTris.push({ cx: 1e9, cy: 1e9, cz: 1e9, used: true });
          }
          faceMap3D.push(null); faceVerts3D[fi] = [idx[0], idx[k], idx[k + 1]];
        }
      }
    }
    objVerts3D = vs; nv3D = vs.length; let matched = 0;
    for (const pm of pickMeshes) {
      const pos = pm.geometry.getAttribute('position');
      if (!pos) continue;
      const idxAttr = pm.geometry.index;
      const triCnt = idxAttr ? Math.floor(idxAttr.count / 3) : Math.floor(pos.count / 3);
      const lut = new Array<number>(triCnt).fill(-1);
      for (let ti = 0; ti < triCnt; ti++) {
        const i0 = idxAttr ? idxAttr.getX(ti * 3) : ti * 3;
        const i1 = idxAttr ? idxAttr.getX(ti * 3 + 1) : ti * 3 + 1;
        const i2 = idxAttr ? idxAttr.getX(ti * 3 + 2) : ti * 3 + 2;
        const cx = (pos.getX(i0) + pos.getX(i1) + pos.getX(i2)) / 3;
        const cy = (pos.getY(i0) + pos.getY(i1) + pos.getY(i2)) / 3;
        const cz = (pos.getZ(i0) + pos.getZ(i1) + pos.getZ(i2)) / 3;
        const gx = Math.floor(cx / cell), gy = Math.floor(cy / cell), gz = Math.floor(cz / cell);
        let bestFi = -1, bestD2 = 1e-6;
        for (let dx = -1; dx <= 1; dx++) for (let dy = -1; dy <= 1; dy++) for (let dz = -1; dz <= 1; dz++) {
          const arr = grid.get((gx + dx) + '_' + (gy + dy) + '_' + (gz + dz));
          if (!arr) continue;
          for (const fi of arr) {
            const ot = objTris[fi];
            if (ot.used) continue;
            const d2 = (ot.cx - cx) * (ot.cx - cx) + (ot.cy - cy) * (ot.cy - cy) + (ot.cz - cz) * (ot.cz - cz);
            if (d2 < bestD2) { bestD2 = d2; bestFi = fi; }
          }
        }
        if (bestFi >= 0) {
          objTris[bestFi].used = true;
          lut[ti] = bestFi;
          faceMap3D[bestFi] = { mesh: pm, a: i0, b: i1, c: i2 };
          matched++;
        }
      }
      (pm.userData as any).triToFi = lut;
    }
    console.log('[HOVER-SYNC1] сматчено граней 3D <-> 2D: ' + matched + '/' + objTris.length);
  }
  scene.add(parsedObj);
  currentModel = parsedObj;

  controls.target.set(0, (size.y * scale) / 2, 0);
  camera.position.set(0, (size.y * scale) / 2, 15); updateGizmo();
  controls.update();
};;

watch(() => props.partFaces, (fis) => { // [PARTS1] подсветка части при наведении в панели
  if (!selPieceMesh3D) return;
  if (!fis || !fis.length) { selPieceMesh3D.visible = false; return; }
  scene.updateMatrixWorld(true);
  const pts = new Float32Array(fis.length * 9);
  let w = 0;
  const v = new THREE.Vector3();
  for (const fi of fis) {
    const rec = faceMap3D[fi]; if (!rec) continue;
    const pos = rec.mesh.geometry.getAttribute('position'); if (!pos) continue;
    for (const idx of [rec.a, rec.b, rec.c]) {
      v.fromBufferAttribute(pos, idx).applyMatrix4(rec.mesh.matrixWorld);
      pts[w++] = v.x; pts[w++] = v.y; pts[w++] = v.z;
    }
  }
  if (!w) { selPieceMesh3D.visible = false; return; }
  selPieceMesh3D.geometry.setAttribute('position', new THREE.BufferAttribute(pts.subarray(0, w), 3));
  selPieceMesh3D.geometry.computeBoundingSphere();
  selPieceMesh3D.visible = true;
});
watch(() => props.selectedFaces, (fis) => {
  if (!selPieceMesh3D) return;
  const hasSel = fis && fis.length > 0; if (currentModel) { currentModel.traverse((ch: any) => { if (ch.isMesh) { const ms = Array.isArray(ch.material) ? ch.material : [ch.material]; ms.forEach((m: any) => { if (m) { m.transparent = hasSel; m.opacity = hasSel ? 0.35 : 1.0; m.needsUpdate = true; } }); } }); }
  if (!fis || !fis.length) { selPieceMesh3D.visible = false; return; }
  scene.updateMatrixWorld(true);
  const pts = new Float32Array(fis.length * 9);
  let w = 0;
  const v = new THREE.Vector3();
  for (const fi of fis) {
    const rec = faceMap3D[fi]; if (!rec) continue;
    const pos = rec.mesh.geometry.getAttribute('position'); if (!pos) continue;
    for (const idx of [rec.a, rec.b, rec.c]) {
      v.fromBufferAttribute(pos, idx).applyMatrix4(rec.mesh.matrixWorld);
      pts[w++] = v.x; pts[w++] = v.y; pts[w++] = v.z;
    }
  }
  if (!w) { selPieceMesh3D.visible = false; return; }
  selPieceMesh3D.geometry.setAttribute('position', new THREE.BufferAttribute(pts.subarray(0, w), 3));
  selPieceMesh3D.geometry.computeBoundingSphere();
  selPieceMesh3D.visible = true;
}, { deep: true });
// [SEAM3D1] красные швы на 3D: рёбра между гранями разных деталей развёртки
let seamLines3D: any = null; let foldLines3D: any = null; const SEAM_W3D = 4.0; // [SEAM3D2] [SEAM3D3] толщина шва в пикселях
let seamTries3D = 0;
const rebuildSeams3D = () => {
  if (foldLines3D) { scene.remove(foldLines3D); foldLines3D.geometry.dispose(); foldLines3D.material.dispose(); foldLines3D = null; } // [SEAM3D3]
  if (seamLines3D) { scene.remove(seamLines3D); seamLines3D.geometry.dispose(); (seamLines3D.material as THREE.Material).dispose(); seamLines3D = null; }
  const fp = props.facePieces || [];
  if (!fp.length || !currentModel) return;
  const fmCount = Array.isArray(faceMap3D) ? faceMap3D.length : Object.keys(faceMap3D || {}).length;
  if (!fmCount) { if (seamTries3D++ < 12) setTimeout(rebuildSeams3D, 300); return; }
  if (fmCount !== fp.length) { console.log('[SEAM3D1] размеры не совпали: граней 3D ' + fmCount + ', face_pieces ' + fp.length); return; }
  seamTries3D = 0;
  scene.updateMatrixWorld(true);
  currentModel.traverse((ch: any) => {
    if (!ch.isMesh) return;
    const ms = Array.isArray(ch.material) ? ch.material : [ch.material];
    ms.forEach((m: any) => { if (m) { m.polygonOffset = true; m.polygonOffsetFactor = 1; m.polygonOffsetUnits = 1; m.needsUpdate = true; } });
  });
  const keyOf = (p: THREE.Vector3) => Math.round(p.x * 1e4) + ',' + Math.round(p.y * 1e4) + ',' + Math.round(p.z * 1e4);
  const edges = new Map<string, { fi: number; a: THREE.Vector3; b: THREE.Vector3; n: THREE.Vector3 }[]>();
  for (let fi = 0; fi < fp.length; fi++) {
    const rec = faceMap3D[fi]; if (!rec) continue;
    const pos = rec.mesh.geometry.getAttribute('position'); if (!pos) continue;
    const pts = [rec.a, rec.b, rec.c].map((idx: number) => new THREE.Vector3().fromBufferAttribute(pos, idx).applyMatrix4(rec.mesh.matrixWorld));
    const nrm = new THREE.Vector3().subVectors(pts[1], pts[0]).cross(new THREE.Vector3().subVectors(pts[2], pts[0])).normalize(); // [SEAM3D3]
    for (let i = 0; i < 3; i++) {
      const a = pts[i], b = pts[(i + 1) % 3];
      const ka = keyOf(a), kb = keyOf(b);
      const ek = ka < kb ? ka + '|' + kb : kb + '|' + ka;
      const lst = edges.get(ek);
      if (lst) lst.push({ fi, a, b, n: nrm }); else edges.set(ek, [{ fi, a, b, n: nrm }]);
    }
  }
  const out: number[] = []; const foldOut: number[] = []; // [SEAM3D3]
  edges.forEach((lst) => {
    if (lst.length < 2) return;
    const first = lst[0];
    for (let k = 1; k < lst.length; k++) {
      if (fp[first.fi] !== fp[lst[k].fi]) { out.push(first.a.x, first.a.y, first.a.z, first.b.x, first.b.y, first.b.z); break; } else if (k === 1 && first.n.dot(lst[k].n) < 0.9995) { foldOut.push(first.a.x, first.a.y, first.a.z, first.b.x, first.b.y, first.b.z); }
    }
  });
  if (!out.length) { console.log('[SEAM3D1] швов не найдено'); return; }
  const g = new LineSegmentsGeometry();
  g.setPositions(out);
  const lm = new LineMaterial({ color: 0xcc0000, linewidth: SEAM_W3D }); const sz = renderer.getSize(new THREE.Vector2()); lm.resolution.set(sz.x, sz.y); seamLines3D = new LineSegments2(g, lm);
  seamLines3D.renderOrder = 8;
  scene.add(seamLines3D);
  if (foldOut.length) { // [SEAM3D3] синие линии сгиба внутри деталей
    const fg = new LineSegmentsGeometry(); fg.setPositions(foldOut);
    const fm = new LineMaterial({ color: 0x2060e0, linewidth: 1.0 }); fm.resolution.set(sz.x, sz.y);
    foldLines3D = new LineSegments2(fg, fm); foldLines3D.renderOrder = 7; scene.add(foldLines3D);
  }
  console.log('[SEAM3D1] швов в 3D (рёбер): ' + (out.length / 6));
};
watch(() => props.facePieces, () => { seamTries3D = 0; rebuildSeams3D(); });
window.addEventListener('resize', () => { setTimeout(() => { if (seamLines3D && renderer) { const z = renderer.getSize(new THREE.Vector2()); seamLines3D.material.resolution.set(z.x, z.y); if (foldLines3D) foldLines3D.material.resolution.set(z.x, z.y); } }, 150); }); // [SEAM3D2]
watch([() => props.meshData, () => props.mtlData, () => Object.keys(props.textureMap || {}).length], () => { seamTries3D = 0; setTimeout(rebuildSeams3D, 1200); });
watch(() => props.hoveredFace, (fi) => {
  if (fi === undefined || fi === null || fi < 0) { clearHover3D(true); return; }
  const rec = faceMap3D[fi];
  if (!rec) { clearHover3D(true); return; }
  scene.updateMatrixWorld(true);
  showHoverTri3D(rec.mesh, rec.a, rec.b, rec.c);
});
watch(() => props.bgColor, (col) => {
  if (scene && col) scene.background = new THREE.Color(col);
});
watch(() => props.showWireframe, visible => {
  currentModel?.traverse(child => {
    if (child.userData.pepaWire) child.visible = visible;
  });
});

const handleResize = () => {
  if (!containerRef.value) return;
  const width = containerRef.value.clientWidth;
  const height = containerRef.value.clientHeight;
  camera.aspect = width / height;
  camera.updateProjectionMatrix();
  renderer.setSize(width, height);
};

watch([() => props.meshData, () => props.mtlData, () => props.textureMap], () => { if (props.meshData) { loadModel(props.meshData, props.mtlData, props.textureMap); } });
  watch(() => Object.keys(props.textureMap || {}).length, () => { if (props.meshData) { loadModel(props.meshData, props.mtlData, props.textureMap); } }); // [TEX-R2] перезапуск, когда текстуры дозаполнились

onMounted(() => {
  init();
  window.addEventListener('resize', handleResize);
  if (props.meshData) {
    loadModel(props.meshData, props.mtlData, props.textureMap);
  }
});

onUnmounted(() => {
  window.removeEventListener('resize', handleResize);
  if (animationFrameId) cancelAnimationFrame(animationFrameId);
  if (currentModel) disposeModel(currentModel);
  controls?.dispose();

  if (selPieceMesh3D) {
    selPieceMesh3D.geometry.dispose();
    (selPieceMesh3D.material as THREE.Material).dispose();
  }
  if (hoverMesh) {
    hoverMesh.geometry.dispose();
    (hoverMesh.material as THREE.Material).dispose();
  }

  if (renderer) {
    renderer.domElement.removeEventListener('pointermove', moveHover3D);
    renderer.domElement.removeEventListener('pointerleave', clearHover3D);
    renderer.domElement.removeEventListener('pointerdown', clearHover3D);
    renderer.dispose();
  }
});
</script>
