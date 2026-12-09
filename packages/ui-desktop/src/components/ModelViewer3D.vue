<template>
  <div ref="containerRef" style="width: 100%; height: 100%; overflow: hidden; background-color: #1e1e1e;"></div>
</template>

<script setup lang="ts">
import { ref, onMounted, onUnmounted, watch } from 'vue';
import * as THREE from 'three';
import { OBJLoader } from 'three/examples/jsm/loaders/OBJLoader.js';
import { MTLLoader } from 'three/examples/jsm/loaders/MTLLoader.js';
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';

interface Props {
  meshData: string | null;
  mtlData: string | null;
  textureMap: Record<string, string> | null;
  textureMappingMode?: 'strict' | 'heuristic';
  showWireframe?: boolean; // [WIRE-TOGGLE1]
}

const props = withDefaults(defineProps<Props>(), {
  meshData: null,
  mtlData: null,
  textureMap: () => null,
  textureMappingMode: 'heuristic',
  showWireframe: false
});

const containerRef = ref<HTMLDivElement | null>(null);

let scene: THREE.Scene;
let camera: THREE.PerspectiveCamera;
let renderer: THREE.WebGLRenderer;
let controls: OrbitControls;
let animationFrameId: number;
let currentModel: THREE.Group | null = null;

// [HOVER-3D1]
let hoverMesh: THREE.Mesh | null = null;
let pickMeshes: THREE.Mesh[] = [];
const hoverRay = new THREE.Raycaster();
const hoverPointer = new THREE.Vector2();

function clearHover3D() {
  if (hoverMesh) hoverMesh.visible = false;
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
  const position = mesh.geometry.getAttribute('position');
  const points = new Float32Array(9);

  [hit.face.a, hit.face.b, hit.face.c].forEach((index, i) => {
    const v = new THREE.Vector3()
      .fromBufferAttribute(position, index)
      .applyMatrix4(mesh.matrixWorld);
    points.set([v.x, v.y, v.z], i * 3);
  });

  hoverMesh.geometry.setAttribute(
    'position', new THREE.BufferAttribute(points, 3)
  );
  hoverMesh.geometry.computeBoundingSphere();
  hoverMesh.visible = true;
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

  renderer.domElement.addEventListener('pointermove', moveHover3D);
  renderer.domElement.addEventListener('pointerleave', clearHover3D);
  renderer.domElement.addEventListener('pointerdown', clearHover3D);

  controls = new OrbitControls(camera, renderer.domElement);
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
const loadModel = async (objText: string, mtlText: string | null, texMap: Record<string, string> | null) => {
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
  scene.add(parsedObj);
  currentModel = parsedObj;

  controls.target.set(0, (size.y * scale) / 2, 0);
  camera.position.set(0, (size.y * scale) / 2, 15);
  controls.update();
};;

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
