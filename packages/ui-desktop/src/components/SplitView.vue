<template>
  <!-- [UI-BARS1] 4 панели: сверху — основные, слева — 3D, справа — 2D, снизу — информация -->
  <div :class="'theme-' + themeMode" style="display: flex; flex-direction: column; height: 100vh; background: var(--bg-root); color: var(--fg-root); font-family: sans-serif;">
    <!-- [UI-BARS4] ручки выдвижных панелей поверх канвасов -->
    <button @click="toggleTopBar" style="position: fixed; top: 0px; left: 50%; transform: translateX(-50%); z-index: 61; border: 1px solid #3a3a3e; background: #252526; color: #ccc; cursor: pointer; padding: 1px 16px; font-size: 12px; border-radius: 0 0 8px 8px;">{{ topOpen ? '▲' : '▼' }}</button>
    <button @click="toggleLeftBar" style="position: fixed; top: 50%; left: 0px; transform: translateY(-50%); z-index: 61; border: 1px solid #3a3a3e; background: #252526; color: #ccc; cursor: pointer; padding: 14px 1px; font-size: 12px; border-radius: 0 8px 8px 0;">{{ leftOpen ? '◀' : '▶' }}</button>
    <button @click="toggleRightBar" style="position: fixed; top: 50%; right: 0px; transform: translateY(-50%); z-index: 61; border: 1px solid #3a3a3e; background: #252526; color: #ccc; cursor: pointer; padding: 14px 1px; font-size: 12px; border-radius: 8px 0 0 8px;">{{ rightOpen ? '▶' : '◀' }}</button>
    <button @click="toggleBottomBar" style="position: fixed; bottom: 0px; left: 50%; transform: translateX(-50%); z-index: 61; border: 1px solid #3a3a3e; background: #252526; color: #ccc; cursor: pointer; padding: 1px 16px; font-size: 12px; border-radius: 8px 8px 0 0;">{{ bottomOpen ? '▼' : '▲' }}</button>
    <div :style="{ transform: topOpen ? 'translateY(0)' : 'translateY(-105%)' }" style="position: fixed; top: 0px; left: 0px; right: 0px; z-index: 60; display: flex; gap: 8px; align-items: center; padding: 22px 10px 8px 10px; background: #252526; border-bottom: 1px solid #333; flex-wrap: wrap; transition: transform 0.2s ease;">
      <button @click="handleLoadObj" style="padding: 7px 12px; cursor: pointer; background: #0e639c; color: white; border: none; border-radius: 6px; font-size: 12px;">📂 Загрузить .obj</button>
      <button @click="doUnfold" :disabled="!objData || isUnfolding" style="padding: 7px 12px; cursor: pointer; background: #333; color: white; border: 1px solid #555; border-radius: 6px; font-size: 12px;">{{ isUnfolding ? 'Обработка...' : 'Развернуть (MST-Seam)' }}</button>
      <input v-model.number="simplifyTarget" type="number" min="100" max="200000" step="100" title="Целевое число треугольников (100-200000)" style="width: 130px; padding: 6px; background: #1e1e1e; color: #fff; border: 1px solid #555; border-radius: 6px; font-size: 12px;" />
      <button @click="doSimplify" :disabled="!objData || isSimplifying" style="padding: 7px 12px; cursor: pointer; background: #1e5a3a; color: #fff; border: 1px solid #2e7a54; border-radius: 6px; font-size: 12px;">{{ isSimplifying ? 'Уменьшение...' : 'Уменьшить полигоны' }}</button>
      <button v-if="originalObjData" @click="doRestoreOriginal" style="padding: 7px 12px; cursor: pointer; background: #5a4a1e; color: #fff; border: 1px solid #7a6a2e; border-radius: 6px; font-size: 12px;">Вернуть оригинал</button>
      <button @click="handleExport" style="padding: 7px 12px; cursor: pointer; background: #0e639c; color: white; border: none; border-radius: 6px; font-size: 12px;">📄 Экспорт PDF</button>
      <button @click="exportPdfPages55" style="padding: 7px 12px; cursor: pointer; background: #1e80ff; color: white; border: none; border-radius: 6px; font-size: 12px;">🖨 PDF текстурный (A4)</button>
      <button @click="callOrchestrator" :disabled="!objData || isAiThinking" style="padding: 7px 12px; cursor: pointer; background: #5a1e1e; color: white; border: 1px solid #771e1e; border-radius: 6px; font-size: 12px;">{{ isAiThinking ? 'AI думает...' : '🤖 AI Анализ' }}</button>
      <span style="flex: 1;"></span>
      <div style="display: flex; gap: 2px; background: rgba(128,128,128,0.14); padding: 2px; border-radius: 7px;">
        <button class="pepa-hud-btn" :class="{ active: leftOpen }" @click="toggleLeftBar" title="Панель 3D">◧ 3D</button>
        <button class="pepa-hud-btn" :class="{ active: rightOpen }" @click="toggleRightBar" title="Панель 2D">◨ 2D</button>
        <button class="pepa-hud-btn" :class="{ active: bottomOpen }" @click="toggleBottomBar" title="Инфо-панель">ℹ</button>
      </div>
      <div style="display: flex; gap: 2px; background: rgba(128,128,128,0.14); padding: 2px; border-radius: 7px;">
        <button class="pepa-hud-btn" :class="{ active: viewMode === 'split' }" @click="setViewMode('split')">3D+2D</button>
        <button class="pepa-hud-btn" :class="{ active: viewMode === '3d' }" @click="setViewMode('3d')">3D</button>
        <button class="pepa-hud-btn" :class="{ active: viewMode === '2d' }" @click="setViewMode('2d')">2D</button>
      </div>
      <button class="pepa-hud-btn" @click="toggleTheme">{{ themeMode === 'dark' ? '☀ Светлая' : '☾ Тёмная' }}</button>
    </div>
    <div style="flex: 1; display: flex; min-height: 0;">
      <div :style="{ transform: leftOpen ? 'translateX(0)' : 'translateX(-105%)' }" style="position: fixed; top: 0px; bottom: 0px; left: 0px; width: 33vw; min-width: 320px; z-index: 60; overflow-y: auto; background: var(--bg-drawer); color: var(--fg-hud); border-right: 1px solid var(--bd-hud); padding-left: 18px; transition: transform 0.2s ease;">
        <div style="width: 100%; height: 100%; padding: 10px; box-sizing: border-box; display: flex; flex-direction: column; gap: 8px;">
          <span style="font-size: 12px; font-weight: bold;">3D Модель</span>
          <label style="font-size: 12px; display: flex; align-items: center; gap: 4px;"><input type="checkbox" v-model="showWireframe3D"> Сетка</label>
          <button class="pepa-hud-btn" style="text-align: left;" :class="{ active: tool2DUi === 'cut' }" @click="setTool2D(tool2DUi === 'cut' ? 'view' : 'cut')" title="&#1056;&#1077;&#1079;&#1099; &#1088;&#1105;&#1073;&#1077;&#1088; (3D)">&#9986;&#65039; &#1056;&#1077;&#1079;&#1099;</button> <!-- [CUT3D-LEFT1] -->
          <button class="pepa-hud-btn" style="text-align: left;" @click="openSizeDlg">&#128208; Размеры модели</button>
          <button class="pepa-hud-btn" style="text-align: left;" :disabled="!objData" @click="handleAddObj">&#10133; Добавить модель</button>
          <button v-if="models.length" class="pepa-hud-btn" style="text-align: left;" @click="modelsOpen = !modelsOpen">&#9776; Модели ({{ models.length }})</button>
          <div v-if="models.length && modelsOpen" style="margin-top:4px;width:100%;min-width:280px;box-sizing:border-box;font-size:11px;line-height:1.2;color:#1b1f27;background:#f4f6fa;padding:6px 8px;border-radius:6px;border:1px solid #b8c0cc;">
            <div v-for="(m, mi) in models" :key="m.id" :style="{ borderTop: mi ? '1px solid #d5dae2' : 'none', padding: '3px 0' }">
              <div style="display:flex;align-items:center;gap:4px;">
                <div style="flex:1;min-width:0;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;font-weight:600;">{{ mi + 1 }}. {{ m.name }} <span style="color:#5b6472;font-weight:400;">{{ fmtDim(m) }}</span></div>
                <button title="Переместить в 3D" :style="{ border: '1px solid #b8c0cc', borderRadius: '4px', padding: '0 6px', height: '18px', cursor: 'pointer', background: (gizPfx === m.pfx && gizMode === 'translate') ? '#2563eb' : '#fff', color: (gizPfx === m.pfx && gizMode === 'translate') ? '#fff' : '#1b1f27' }" @click="toggleGiz(m, 'translate')">&#8596;</button>
                <button title="Повернуть в 3D" :style="{ border: '1px solid #b8c0cc', borderRadius: '4px', padding: '0 6px', height: '18px', cursor: 'pointer', background: (gizPfx === m.pfx && gizMode === 'rotate') ? '#2563eb' : '#fff', color: (gizPfx === m.pfx && gizMode === 'rotate') ? '#fff' : '#1b1f27' }" @click="toggleGiz(m, 'rotate')">&#10227;</button>
              </div>
              <div v-for="r in sliderRows(m)" :key="r.key" style="display:grid;grid-template-columns:30px 1fr 56px;gap:4px;align-items:center;">
                <span style="color:#1b1f27;">{{ r.label }}</span>
                <input type="range" :min="r.min" :max="r.max" :step="r.step" :value="r.val" @input="liveM(m, r.key, $event)" @change="setM(m, r.key, $event)" style="width:100%;min-width:0;margin:0;height:14px;accent-color:#2563eb;">
                <input type="number" step="any" :value="r.val" @change="setM(m, r.key, $event)" style="width:56px;box-sizing:border-box;padding:0 2px;font-size:11px;height:18px;color:#1b1f27;background:#fff;border:1px solid #b8c0cc;border-radius:3px;">
              </div>
              <div style="margin-top:2px;"><button class="pepa-hud-btn" style="padding:1px 6px;font-size:11px;color:#1b1f27;" @click="togglePartsUi(m)">{{ m.showParts ? '[-]' : '[+]' }} Части{{ m.parts ? ' (' + m.parts.length + ')' : '' }}</button></div>
              <div v-if="m.showParts && m.parts" style="max-height:240px;overflow-y:auto;border:1px solid #d5dae2;border-radius:4px;padding:2px 4px;background:#fff;">
                <div v-if="m.parts.length < 2" style="color:#b45309;">Модель — единая сетка. Для позы её нужно разделить на части (следующий шаг).</div>
                <div v-for="p in m.parts" :key="p.id" style="border-bottom:1px solid #eceff3;" @mouseenter="hoverPart(m, p)" @mouseleave="partHi = []">
                  <div style="cursor:pointer;display:flex;justify-content:space-between;gap:6px;" @click="openPart = (openPart === m.id + ':' + p.id) ? '' : (m.id + ':' + p.id)">
                    <span>P{{ p.id + 1 }} · {{ p.nTri }} гр.</span>
                    <span style="color:#5b6472;">{{ p.parent >= 0 ? 'от P' + (p.parent + 1) : 'корень' }}{{ (p.rot[0] || p.rot[1] || p.rot[2]) ? ' · повёрнут' : '' }}</span>
                  </div>
                  <div v-if="openPart === m.id + ':' + p.id" style="padding:2px 0 4px;">
                    <div style="display:grid;grid-template-columns:52px 1fr;gap:4px;align-items:center;">
                      <span>Родитель</span>
                      <select :value="p.parent" @change="setPartParent(m, p, $event)" style="font-size:11px;height:18px;color:#1b1f27;background:#fff;border:1px solid #b8c0cc;">
                        <option :value="-1">— нет —</option>
                        <option v-for="q in partOptions(m, p)" :key="q.id" :value="q.id">P{{ q.id + 1 }} ({{ q.nTri }} гр.)</option>
                      </select>
                    </div>
                    <div style="display:grid;grid-template-columns:52px 1fr 1fr 1fr;gap:3px;align-items:center;margin-top:2px;">
                      <span>Шарнир</span>
                      <input v-for="k in [0, 1, 2]" :key="k" type="number" step="any" :value="+p.pivot[k].toFixed(4)" @change="setPartPivot(m, p, k, $event)" style="width:100%;min-width:0;box-sizing:border-box;padding:0 2px;font-size:11px;height:18px;color:#1b1f27;background:#fff;border:1px solid #b8c0cc;border-radius:3px;">
                    </div>
                    <div v-for="k in [0, 1, 2]" :key="'r' + k" style="display:grid;grid-template-columns:30px 1fr 56px;gap:4px;align-items:center;">
                      <span>{{ ['rX', 'rY', 'rZ'][k] }}</span>
                      <input type="range" min="-180" max="180" step="1" :value="p.rot[k]" @input="livePartRot(p, k, $event)" @change="setPartRot(m, p, k, $event)" style="width:100%;min-width:0;margin:0;height:14px;accent-color:#2563eb;">
                      <input type="number" step="any" :value="p.rot[k]" @change="setPartRot(m, p, k, $event)" style="width:56px;box-sizing:border-box;padding:0 2px;font-size:11px;height:18px;color:#1b1f27;background:#fff;border:1px solid #b8c0cc;border-radius:3px;">
                    </div>
                    <button class="pepa-hud-btn" style="padding:1px 6px;font-size:11px;color:#1b1f27;" @click="resetPart(m, p)">Сбросить часть</button>
                    <div style="display:flex;gap:4px;margin-top:3px;">
                      <button :style="{ border: '1px solid #b8c0cc', borderRadius: '4px', padding: '1px 6px', fontSize: '11px', cursor: 'pointer', background: partGizOn(m, p, 'part-rot') ? '#2563eb' : '#fff', color: partGizOn(m, p, 'part-rot') ? '#fff' : '#1b1f27' }" @click="togglePartGiz(m, p, 'part-rot')">&#10227; Гизмо вращения</button>
                      <button :style="{ border: '1px solid #b8c0cc', borderRadius: '4px', padding: '1px 6px', fontSize: '11px', cursor: 'pointer', background: partGizOn(m, p, 'part-pivot') ? '#2563eb' : '#fff', color: partGizOn(m, p, 'part-pivot') ? '#fff' : '#1b1f27' }" @click="togglePartGiz(m, p, 'part-pivot')">&#8982; Гизмо шарнира</button>
                    </div>
                  </div>
                </div>
              </div>
            </div>
            <button v-if="models.length > 1" class="pepa-hud-btn" style="margin-top:4px;" @click="removeLastModel">Удалить последнюю</button>
            <div style="display:flex;gap:4px;margin-top:4px;">
              <button class="pepa-hud-btn" style="padding:2px 8px;font-size:11px;" :disabled="!models.length" @click="savePoseJson">Сохранить позу</button>
              <button class="pepa-hud-btn" style="padding:2px 8px;font-size:11px;" :disabled="!models.length" @click="loadPoseJson">Загрузить позу</button>
            </div>
          </div>
          <button class="pepa-hud-btn" style="text-align: left;" :disabled="busy3D || !(pendCut3D.length + pendJoin3D.length)" @click="applyCuts3D">&#9989; Применить резы ({{ pendCut3D.length + pendJoin3D.length }})</button>
          <button class="pepa-hud-btn" style="text-align: left;" :disabled="!(pendCut3D.length + pendJoin3D.length)" @click="clearCuts3D">&#10006; Сбросить отметки</button>
          <label style="font-size: 12px; display: flex; align-items: center; gap: 4px;"><input type="checkbox" v-model="autoApply3D" @change="schedCuts3D"> Автоприменение (2,5 с)</label>
        </div>
      </div>
      <div style="flex: 1; display: flex; min-width: 0;">
        <div v-show="viewMode !== '2d'" :style="viewMode === 'split' ? 'flex: 1 1 50%; border-right: 1px solid #333;' : 'flex: 1 1 100%;'" style="min-width: 0; overflow: hidden; position: relative;">
          <div v-if="isDraggingObj3D" style="position: absolute; inset: 8px; z-index: 45; border: 2px dashed #38bdf8; border-radius: 10px; background: rgba(14,165,233,0.14); display: flex; align-items: center; justify-content: center; pointer-events: none; color: #e0f2fe; font-size: 14px; font-weight: 600;">Отпустите .obj файл для загрузки в 3D</div>
          <div v-if="busy3D" style="position: absolute; top: 10px; left: 50%; transform: translateX(-50%); z-index: 50; padding: 4px 12px; border-radius: 6px; background: rgba(14,99,156,0.92); color: #fff; font-size: 12px; pointer-events: none;">&#9203; &#1055;&#1077;&#1088;&#1077;&#1089;&#1095;&#1105;&#1090;&#8230;</div>
          <ModelSizeDialog :open="sizeDlgOpen" :size="dlgSize" :max-scale="dlgMax" :scale="dlgScale" @apply="onSizeApply" @auto="onSizeAuto" @cancel="sizeDlgOpen = false" /> <ModelViewer3D :gizmoPfx="gizPfx" :gizmoMode="gizMode" :gizmoCenter="gizCenter2" :gizmoKind="gizKind" :gizmoFaceList="gizFaceList" @part-transform="onPartTransform" :gizmoFaces="gizFaces" :partFaces="partHi" @model-transform="onModelTransform" :pendingCuts="pendCut3D" :pendingJoins="pendJoin3D" :cutMode="tool2DUi === 'cut'" @edge-click="onEdge3D" :meshData="objData" :mtlData="mtlData" :textureMap="textureMap" :showWireframe="showWireframe3D" :hoveredFace="hoveredFaceSync" :selectedFaces="selectedPieceFaces3D" :facePieces="facePieces3D" :bgColor="themeMode === 'dark' ? '#1e1e1e' : '#e5e7eb'" @hover-face="onHoverFace3D" @click-face="onClickFace3D" />
        </div>
        <div v-show="viewMode !== '3d'" :style="viewMode === 'split' ? 'flex: 1 1 50%;' : 'flex: 1 1 100%;'" style="min-width: 0; overflow: hidden; display: flex; flex-direction: column; background: #ffffff;">
          <div style="flex: 1; position: relative;">
            <div v-if="busy3D" style="position: absolute; top: 10px; left: 50%; transform: translateX(-50%); z-index: 50; padding: 4px 12px; border-radius: 6px; background: rgba(14,99,156,0.92); color: #fff; font-size: 12px; pointer-events: none;">&#9203; &#1055;&#1077;&#1088;&#1077;&#1089;&#1095;&#1105;&#1090;&#8230;</div>
            <canvas ref="canvas2D" @wheel="handle2DWheel" style="width: 100%; height: 100%; display: block;"></canvas>
          </div>
        </div>
      </div>
      <div :style="{ transform: rightOpen ? 'translateX(0)' : 'translateX(105%)' }" style="position: fixed; top: 0px; bottom: 0px; right: 0px; width: 205px; z-index: 60; overflow-y: auto; background: #252526; border-left: 1px solid #333; padding-right: 18px; transition: transform 0.2s ease;">
        <div style="width: 190px; height: 100%; padding: 10px; box-sizing: border-box; display: flex; flex-direction: column; gap: 8px;">
          <span style="font-size: 12px; font-weight: bold;">2D Развёртка</span>
          <label style="font-size: 12px; display: flex; align-items: center; gap: 4px;"><input type="checkbox" v-model="showWireframe2D" @change="redraw2D"> Сетка</label>
          <label style="font-size: 12px; display: flex; align-items: center; gap: 4px;"><input type="checkbox" v-model="showIslands2D" @change="redraw2D"> Острова</label>
          <label style="font-size: 12px; display: flex; flex-direction: column; gap: 4px;">Части:
            <select v-model="partsMode" style="font-size: 12px; background: #333; color: #ccc; border: 1px solid #555; border-radius: 6px; padding: 4px;">
              <option value="auto">авто</option>
              <option value="materials">из файла</option>
              <option value="off">выкл</option>
            </select>
          </label>
          <span style="font-size: 12px; font-weight: bold; margin-top: 6px;">Инструменты</span>
          <button class="pepa-hud-btn" style="text-align: left;" :class="{ active: tool2DUi === 'view' }" @click="setTool2D('view')">&#128070; Просмотр</button>
          <button class="pepa-hud-btn" style="text-align: left;" :class="{ active: tool2DUi === 'cut' }" @click="setTool2D('cut')">&#9986;&#65039; Резы</button>
          <button class="pepa-hud-btn" style="text-align: left;" :class="{ active: tool2DUi === 'move' }" @click="setTool2D('move')">&#9995;&#65039; Перемещение</button>
          <button class="pepa-hud-btn" style="text-align: left;" :disabled="!undoCount2D" @click="undoSeamUi">&#8617;&#65039; Отменить действие</button>
          <button class="pepa-hud-btn" style="text-align: left;" :disabled="!hasSel2D" @click="rotateSel2D">&#128260; Повернуть 90&deg;</button>
          <button class="pepa-hud-btn" style="text-align: left;" :disabled="busy3D || !(pendCut3D.length + pendJoin3D.length)" @click="applyCuts3D">&#9989; Применить резы ({{ pendCut3D.length + pendJoin3D.length }})</button>
          <button class="pepa-hud-btn" style="text-align: left;" :disabled="!(pendCut3D.length + pendJoin3D.length)" @click="clearCuts3D">&#10006; Сбросить отметки</button>
          <label style="font-size: 12px; display: flex; align-items: center; gap: 4px;"><input type="checkbox" v-model="autoApply3D" @change="schedCuts3D"> Автоприменение (2,5 с)</label>
          <span style="font-size: 11px; color: #9ca3af; line-height: 1.35;">{{ toolHint2D }}</span>
        </div>
      </div>
    </div>
    <div :style="{ transform: bottomOpen ? 'translateY(0)' : 'translateY(105%)' }" style="position: fixed; bottom: 0px; left: 0px; right: 0px; z-index: 60; max-height: 140px; overflow-y: auto; background: #252526; border-top: 1px solid #333; padding: 6px 10px 22px 10px; font-family: monospace; font-size: 11px; transition: transform 0.2s ease;">
      <div v-if="!objData" style="color: #666;">Файл не загружен</div>
      <div v-if="simplifyInfo" style="color: #99ccff;">{{ simplifyInfo }}</div>
      <div v-if="rustResult" style="color: #9cdcfe; white-space: pre-wrap;">{{ rustResult }}</div>
      <div v-if="aiError" style="color: #f48771;">AI Ошибка: {{ aiError }}</div>
      <div v-if="aiResult" style="color: #b5cea8; white-space: pre-wrap;">🤖 {{ aiResult }}</div>
    </div>
  </div>
</template>
<script setup lang="ts">
import { initCam, applyCam, autoFitCam } from '../cam.js';

// import { calcEdgeCounts, drawSeams } from '../seams.js';
import { unref,  ref, nextTick, onMounted, watch, reactive } from 'vue';
const unfoldData = ref(null);
import { invoke } from '@tauri-apps/api/core';
import { getCurrentWebview } from '@tauri-apps/api/webview'; import { getCurrentWindow } from '@tauri-apps/api/window'; // [DND-TEX4]
import { open, save } from '@tauri-apps/plugin-dialog';
import { computed as vueComputedG } from 'vue'; // [GIZMO1]
import { readTextFile, readFile } from '@tauri-apps/plugin-fs';
// [DND-V7B] drag&drop .obj: сырые слушатели tauri://drag-* (webview + окно) -> loadObjFromPath
if (!(window as any).__pepaDndInit) { (window as any).__pepaDndInit = true; } // [DND-V7B] глушим старый блок [DND-WHEEL2]/[DND-DIAG5]
if (!(window as any).__pepaDndV7b) {
  (window as any).__pepaDndV7b = true;
  const __pepaGetOv = (): HTMLDivElement => {
    let ov = document.getElementById('pepa-dnd-overlay') as HTMLDivElement | null;
    if (!ov) {
      ov = document.createElement('div');
      ov.id = 'pepa-dnd-overlay';
      ov.style.cssText = 'position:fixed;left:0;top:0;right:0;bottom:0;display:none;align-items:center;justify-content:center;background:rgba(14,99,156,0.25);border:3px dashed #0e639c;color:#ffffff;font:600 20px sans-serif;z-index:9999;pointer-events:none;';
      ov.textContent = 'Отпустите файл .obj — модель загрузится с материалами';
      document.body.appendChild(ov);
    }
    return ov as HTMLDivElement;
  };
  const __pepaShowOv = (on: boolean) => { try { __pepaGetOv().style.display = on ? 'flex' : 'none'; } catch (err) { console.log('[DND-V7B] ov:', err); } };
  const __pepaDebug = (msg: string) => { try { rustResult.value = '[DND] ' + msg; } catch (err) { console.log('[DND-V7B]', msg); } };
  let __pepaLastDrop = 0;
  const __pepaDrop = async (paths: string[]) => {
    const now = Date.now();
    if (now - __pepaLastDrop < 600) return;
    __pepaLastDrop = now;
    try {
      if (!paths || !paths.length) { __pepaDebug('drop: список файлов пуст'); return; }
      const objFile = (paths.find((p: string) => String(p).toLowerCase().endsWith('.obj')) || paths[0]) as string;
      __pepaDebug('drop: ' + objFile);
      console.log('[DND-V7B] drop:', objFile);
      if (viewMode.value === '2d' && typeof setViewMode === 'function') await setViewMode('split');
      await loadObjFromPath(objFile);
      __pepaDebug('загружено: ' + objFile);
    } catch (e: any) {
      __pepaDebug('ошибка drop: ' + String(e));
    }
  };
  (async () => {
    try {
      const wv: any = getCurrentWebview() as any;
      await wv.listen('tauri://drag-enter', () => { console.log('[DND-V7B] evt: enter'); __pepaShowOv(true); });
      await wv.listen('tauri://drag-over', () => { __pepaShowOv(true); });
      await wv.listen('tauri://drag-leave', () => { console.log('[DND-V7B] evt: leave'); __pepaShowOv(false); });
      await wv.listen('tauri://drag-drop', (e: any) => {
        console.log('[DND-V7B] evt: drop');
        const p: any = (e && e.payload) || {};
        const paths: string[] = Array.isArray(p) ? p : (p.paths || []);
        __pepaShowOv(false);
        __pepaDrop(paths);
      });
      console.log('[DND-V7B] raw-слушатели tauri://drag-* (webview) установлены');
      try {
        const win: any = getCurrentWindow() as any;
        await win.listen('tauri://drag-drop', (e2: any) => {
          console.log('[DND-V7B] evt: drop (window-target)');
          const p2: any = (e2 && e2.payload) || {};
          const ps: string[] = Array.isArray(p2) ? p2 : (p2.paths || []);
          __pepaDrop(ps);
        });
        console.log('[DND-V7B] raw-слушатель (окно) установлен');
      } catch (e2: any) { console.log('[DND-V7B] window-probe недоступен:', e2); }
      setTimeout(() => { __pepaDebug('слушатель установлен — тащи .obj на окно'); }, 400);
    } catch (e: any) {
      console.log('[DND-V7B] слушатели недоступны:', e);
      __pepaDebug('слушатели недоступны: ' + String(e));
    }
  })();
  setTimeout(() => { if (typeof resize2D === 'function') { window.addEventListener('resize', () => { try { resize2D(); } catch (err) {} }); } }, 0);
}
// [DND-V8] HTML5 drag&drop (при dragDropEnabled:false): drop -> File.path -> loadObjFromPath, фолбэк - по содержимому
if (!(window as any).__pepaDndV8Html) {
  (window as any).__pepaDndV8Html = true;
  const __pepaOv = (): HTMLDivElement => {
    let ov = document.getElementById('pepa-dnd-overlay') as HTMLDivElement | null;
    if (!ov) {
      ov = document.createElement('div');
      ov.id = 'pepa-dnd-overlay';
      ov.style.cssText = 'position:fixed;left:0;top:0;right:0;bottom:0;display:none;align-items:center;justify-content:center;background:rgba(14,99,156,0.25);border:3px dashed #0e639c;color:#ffffff;font:600 20px sans-serif;z-index:9999;pointer-events:none;';
      ov.textContent = 'Отпустите файл .obj — модель загрузится с материалами';
      document.body.appendChild(ov);
    }
    return ov as HTMLDivElement;
  };
  const __pepaOvShow = (on: boolean) => { try { __pepaOv().style.display = on ? 'flex' : 'none'; } catch (err) {} };
  const __pepaLog = (msg: string) => { try { rustResult.value = '[DND] ' + msg; } catch (err) { console.log('[DND-V8]', msg); } };
  const __pepaFiles = async (files: File[]) => {
    try {
      if (!files || !files.length) return;
      const paths: string[] = [];
      for (const fl of files) { const p = (fl as any).path; if (p && typeof p === 'string' && p.length > 0) paths.push(p); }
      if (paths.length) {
        console.log('[DND-V8] html-drop с путями:', paths.join(', '));
        if (viewMode.value === '2d' && typeof setViewMode === 'function') await setViewMode('split');
        const objP = (paths.find((x: string) => x.toLowerCase().endsWith('.obj')) || paths[0]) as string;
        __pepaLog('drop: ' + objP);
        await loadObjFromPath(objP);
        __pepaLog('загружено: ' + objP);
        return;
      }
      const objF = files.find((fl: File) => /\.obj$/i.test(fl.name));
      if (!objF) { __pepaLog('в перетащенном нет .obj файла'); return; }
      console.log('[DND-V8] пути недоступны, читаю содержимое');
      // [DND-V14] фолбэк: obj -> mtl -> текстуры из перетащенных картинок
      objData.value = await objF.text();
      const mtlF = files.find((fl: File) => /\.mtl$/i.test(fl.name));
      if (mtlF) mtlData.value = await mtlF.text();
      const imgs = files.filter((fl: File) => /\.(png|jpe?g|bmp|webp|gif)$/i.test(fl.name));
      if (imgs.length) {
        const tm: Record<string, string> = {};
        for (const im of imgs) {
          try {
            tm[im.name] = await new Promise<string>((res, rej) => { const r = new FileReader(); r.onload = () => res(String(r.result)); r.onerror = () => rej(r.error); r.readAsDataURL(im); });
          } catch (err) { console.log('[DND-V14] текстура не прочитана:', im.name); }
        }
        await new Promise<void>((r) => setTimeout(() => r(), 300));
        textureMap.value = tm;
        console.log('[DND-V14] текстуры:', Object.keys(tm).join(', '));
      }
      if (viewMode.value === '2d' && typeof setViewMode === 'function') await setViewMode('split');
      __pepaLog('загружено из содержимого: ' + objF.name);
    } catch (e: any) {
      __pepaLog('ошибка html-drop: ' + String(e));
    }
  };
  window.addEventListener('dragenter', (e: any) => { try { e.preventDefault(); __pepaOvShow(true); } catch (err) {} });
  window.addEventListener('dragover', (e: any) => { try { e.preventDefault(); __pepaOvShow(true); } catch (err) {} });
  window.addEventListener('dragleave', (e: any) => { try { if (!e.relatedTarget) __pepaOvShow(false); } catch (err) {} });
  window.addEventListener('drop', (e: any) => {
    try {
      e.preventDefault(); e.stopPropagation();
      __pepaOvShow(false);
      const fl = Array.from((e.dataTransfer && e.dataTransfer.files) || []) as File[];
      console.log('[DND-V8] drop, файлов:', fl.length);
      __pepaFiles(fl);
    } catch (err) { console.log('[DND-V8] drop err:', err); }
  }, true); // [DND-V13] capture-фаза: drop не перехватывается элементами UI
  console.log('[DND-V8] HTML5 drag&drop слушатели установлены');
}
import ModelViewer3D from './ModelViewer3D.vue';
import ModelSizeDialog from './ModelSizeDialog.vue'; // [SCALE-USER1]

function arrayBufferToBase64(buffer) {
  let binary = '';
  const bytes = new Uint8Array(buffer);
  for (let i = 0; i < bytes.byteLength; i++) {
    binary += String.fromCharCode(bytes[i]);
  }
  return btoa(binary);
}


const objData = ref('');
// === SIMPLIFY-1A v1 state ===
const originalObjData = ref<string>('');
const isSimplifying = ref(false);
const simplifyTarget = ref<number | string>(5000);
const simplifyInfo = ref('');
// === END SIMPLIFY-1A v1 state ===
const rustResult = ref('');
const aiResult = ref('');
const aiError = ref('');
const isUnfolding = ref(false);
const isAiThinking = ref(false);

const canvas2D = ref<HTMLCanvasElement | null>(null);
const mtlData = ref<string | null>(null)
const textureMap = ref<Record<string, string>>({})
const showWireframe3D = ref(false); // [WIRE-TOGGLE1]
const showWireframe2D = ref(false);
const showIslands2D = ref(false);
const partsMode = ref('auto'); // [82-A] режим разбиения на части
const uiActions2D: any = {}; const tool2DUi = ref('view'); const undoCount2D = ref(0); const hasSel2D = ref(false); const toolHint2D = ref(''); // [PANEL3]
const setTool2D = (t: string) => { if (uiActions2D.setTool) uiActions2D.setTool(t); }; const undoSeamUi = () => { if (uiActions2D.undo) uiActions2D.undo(); }; const rotateSel2D = () => { if (uiActions2D.rotate) uiActions2D.rotate(); }; const redraw2D = () => { if (uiActions2D.draw) uiActions2D.draw(); }; // [PANEL3]
const drawerOpen = ref(false); // [UI-FULL1] скрытая панель управления
const viewMode = ref<'split' | '3d' | '2d'>('split'); // [UI-FULL1] режимы
const themeMode = ref<'dark' | 'light'>('light'); // [UI-FULL1] тема
let pageZoomBtns: Array<{ no: number; x: number; y: number; w: number; h: number; pg: any; pw: number; ph: number }> = [];
let hoveredPageBtn: number = -1;
let zoomedPageNo: number = -1;
const fitAll2D = () => { zoomedPageNo = -1; (window as any).__frozenBase = null; view2D.scale = 1; view2D.offsetX = 0; view2D.offsetY = 0; draw2D(); };
const zoomToPageA4 = (pg: any, pw: number, ph: number) => {
  if (!xform2D || !canvas2D.value) return;
  if (zoomedPageNo === pg.no) { fitAll2D(); return; }
  const W = canvas2D.value.width, H = canvas2D.value.height;
  const baseScale = xform2D.totalScale / Math.max(1e-9, view2D.scale || 1);
  const targetTotal = Math.min((W - 48) / Math.max(1e-9, pw), (H - 48) / Math.max(1e-9, ph));
  const newScale = Math.max(0.1, Math.min(20, targetTotal / Math.max(1e-9, baseScale)));
  const ts = baseScale * newScale;
  view2D.scale = newScale;
  view2D.offsetX = (W - pw * ts) / 2 - (pg.x - xform2D.minX) * ts - xform2D.pad;
  view2D.offsetY = (H - ph * ts) / 2 - (pg.y - xform2D.minY) * ts - xform2D.pad;
  zoomedPageNo = pg.no;
  draw2D();
};
const setViewMode = async (mode: 'split' | '3d' | '2d') => {
  viewMode.value = mode; await nextTick(); window.dispatchEvent(new Event('resize')); if (mode !== '3d') draw2D(); setTimeout(() => { window.dispatchEvent(new Event('resize')); if (mode !== '3d') draw2D(); }, 260); // [UI-BARS6]
};
const leftOpen = ref(false); // [UI-BARS5] выдвижная левая панель
const rightOpen = ref(false); // [UI-BARS5] выдвижная правая панель
const bottomOpen = ref(false); // [UI-BARS5] выдвижная нижняя панель
const topOpen = ref(false); // [UI-BARS5] выдвижная верхняя панель
const toggleLeftBar = () => { leftOpen.value = !leftOpen.value; setTimeout(() => window.dispatchEvent(new Event('resize')), 230); }; // [UI-BARS5]
const toggleRightBar = () => { rightOpen.value = !rightOpen.value; setTimeout(() => window.dispatchEvent(new Event('resize')), 230); }; // [UI-BARS5]
const busy3D = ref(false); const pendCut3D = ref<number[]>([]); const pendJoin3D = ref<number[]>([]); const autoApply3D = ref(false); const applyCuts3D = () => { window.dispatchEvent(new Event('pepa-apply3d')); }; const clearCuts3D = () => { pendCut3D.value = []; pendJoin3D.value = []; }; const schedCuts3D = () => { window.dispatchEvent(new Event('pepa-sched3d')); };
// [SCALE-USER1] диалог «Размеры модели»: единый масштаб (мм на единицу) для 2D-раскладки и PDF
const sizeDlgOpen = ref(false);
const dlgSize = ref<[number, number, number]>([1, 1, 1]);
const dlgScale = ref(1);
const dlgMax = ref(0);
const modelScaleMm = ref<number | null>(null);
const objBounds3D = (): [number, number, number] | null => {
  const src = String(objData.value || '');
  const mn = [Infinity, Infinity, Infinity], mx = [-Infinity, -Infinity, -Infinity];
  let n = 0;
  for (const line of src.split('\n')) {
    if (line.charCodeAt(0) !== 118 || line.charCodeAt(1) !== 32) continue;
    const p = line.trim().split(/\s+/);
    if (p.length < 4) continue;
    const c = [Number(p[1]), Number(p[2]), Number(p[3])];
    if (!c.every((x) => Number.isFinite(x))) continue;
    for (let i = 0; i < 3; i++) { if (c[i] < mn[i]) mn[i] = c[i]; if (c[i] > mx[i]) mx[i] = c[i]; }
    n++;
  }
  return n ? [mx[0] - mn[0], mx[1] - mn[1], mx[2] - mn[2]] : null;
};
const openSizeDlg = () => {
  const sz = objBounds3D(); if (!sz) return;
  const auto = Number((window as any).__pageInfo55?.mmpu) || Number((window as any).__mmpu55prev) || 1;
  dlgSize.value = sz; dlgMax.value = Number((window as any).__maxFitK55) || 0; dlgScale.value = modelScaleMm.value ?? auto; sizeDlgOpen.value = true;
};
const fitScaleLoop = async () => { // [SCALE-SPLIT2]
  const w: any = window; w.__maxPieceFaces55 = 0; w.__skipTex55 = true;
  try {
    await doUnfold();
    const k = Number(w.__userScaleMm) || 0;
    if (k > 0) {
      let lim = 400; let prev = Number(w.__maxFitK55) || 0;
      for (let i = 0; i < 4; i++) {
        if (prev <= 0 || prev >= k * 0.999) break;
        const next = Math.floor(lim * 0.6); if (next < 60) break;
        lim = next; w.__maxPieceFaces55 = lim;
        await doUnfold();
        const cur = Number(w.__maxFitK55) || 0;
        if (cur <= prev * 1.01) { w.__maxPieceFaces55 = 0; await doUnfold(); break; }
        prev = cur;
      }
      console.log('[SCALE-SPLIT2] k=' + k.toFixed(3) + ' лимит граней=' + (w.__maxPieceFaces55 || 'по умолчанию') + ' предел масштаба=' + (Number(w.__maxFitK55) || 0).toFixed(2));
    }
  } finally {
    w.__skipTex55 = false;
    try { loadTexImages(); scheduleTex55(); } catch (e) { console.warn('[SCALE-TEX1] ' + e); }
  }
};
const relayoutScale = () => {
  (window as any).__mmpu55prev = null; (window as any).__keepView2D = false; busy3D.value = true;
  fitScaleLoop().finally(() => { busy3D.value = false; });
};
const onSizeApply = (k: number) => { sizeDlgOpen.value = false; modelScaleMm.value = k; (window as any).__userScaleMm = k; relayoutScale(); };
const onSizeAuto = () => { sizeDlgOpen.value = false; modelScaleMm.value = null; (window as any).__userScaleMm = 0; relayoutScale(); }; const onEdge3D = (eids: number[]) => { window.dispatchEvent(new CustomEvent('pepa-edge3d', { detail: { eids } })); }; // [CUT3D3]
const toggleBottomBar = () => { bottomOpen.value = !bottomOpen.value; setTimeout(() => window.dispatchEvent(new Event('resize')), 230); }; // [UI-BARS5]
const toggleTopBar = () => { topOpen.value = !topOpen.value; setTimeout(() => window.dispatchEvent(new Event('resize')), 230); }; // [UI-BARS5]
const toggleTheme = () => { themeMode.value = themeMode.value === 'dark' ? 'light' : 'dark'; draw2D(); };
const togglePanel = async () => { drawerOpen.value = !drawerOpen.value; await nextTick(); window.dispatchEvent(new Event('resize')); }; // [UI-FULL2]

let vertices2D: number[][] = [];
let faces2D: number[][] = [];
let islandIds: number[] = [];
let degenerateIslands: number[] = [];

let lastMetrics = {
  vertex_count: 0,
  face_count: 0,
  islands: 0,
  total_area: 0
};

const isDraggingObj3D = ref(false); // [DND-WHEEL1]
const loadObjFromPath = async (filePath: string) => { // [DND-WHEEL1]
  filePath = String(filePath || '').replace(/^\\\\\?\\/, ''); // [DND-DIAG5]
  if (!filePath) return;
  if (!filePath.toLowerCase().endsWith('.obj')) {
    rustResult.value = 'Поддерживаются только .obj файлы (получен: ' + filePath + ')';
    return;
  }
  objData.value = '';
  mtlData.value = null;
  textureMap.value = {};
  rustResult.value = '';
  aiError.value = '';
  aiResult.value = '';
  try {
    const text = await readTextFile(filePath);
    objData.value = text;
    console.log('[VUE LOAD] readTextFile returned. Length:', text?.length); /* [SCALE-RESET1] новая модель: сброс пользовательского масштаба */ { const w0: any = window; w0.__userScaleMm = 0; w0.__maxPieceFaces55 = 0; w0.__mmpu55prev = null; modelScaleMm.value = null; sizeDlgOpen.value = false; }
    const mtlMatch = text.match(/mtllib\s+(.+)/);
    if (mtlMatch) {
      const objDir = filePath.substring(0, Math.max(filePath.lastIndexOf('\\'), filePath.lastIndexOf('/')) + 1);
      const mtlPath = objDir + mtlMatch[1].trim();
      try {
        const mtlText = await readTextFile(mtlPath);
        const lines = mtlText.split(/\r?\n/);
        let currentMtl: string | null = null;
        const texCache: Record<string, string> = reactive({});
        mtlData.value = mtlText;
        for (const rawLine of lines) {
          const line = rawLine.trim();
          if (!line || line.startsWith('#')) continue;
          const newMtlMatch = line.match(/^newmtl\s+(.+)/i);
          if (newMtlMatch) { currentMtl = newMtlMatch[1].trim(); continue; }
          const mapMatch = line.match(/^map_Kd\s+(.+)/i);
          if (mapMatch && currentMtl) {
            try {
              const texName = mapMatch[1].trim();
              if (!texCache[texName]) {
                const texPath = objDir + texName;
                const texBytes = await readFile(texPath);
                const tb = texBytes as Uint8Array;
                const mime = (tb.length > 2 && tb[0] === 0xFF && tb[1] === 0xD8) ? 'image/jpeg' : 'image/png';
                texCache[texName] = 'data:' + mime + ';base64,' + arrayBufferToBase64(texBytes);
              }
              textureMap.value[currentMtl] = texCache[texName];
            } catch (texErr) { console.warn('[TEX-R1] текстура не прочитана: ' + currentMtl + ' — ' + String(texErr)); }
          }
        }
      } catch (e) { console.error('Ошибка загрузки MTL/текстур:', e); }
    }
    rustResult.value = 'Файл загружен. Длина: ' + text.length + ' символов'; (window as any).__addModelCnt = 1; models.value = [makeModelRec(filePath, text, mtlData.value, { ...textureMap.value }, '')]; gizPfx.value = null; gizPart.value = null; /* [MODELS1] */
  } catch (e: any) {
    rustResult.value = 'Ошибка загрузки: ' + e.toString();
  }
};
const handleLoadObj = async () => {
  try {
    const filePath = await open({
      multiple: false,
      filters: [{ name: '3D Models', extensions: ['obj'] }]
    });
    if (filePath) await loadObjFromPath(filePath as string);
  } catch (e: any) {
    rustResult.value = 'Ошибка диалога: ' + e.toString();
  }
};

// [MODELS1] список моделей: у каждой масштаб/сдвиг/поворот, сцена собирается composeObj()
const models = ref<any[]>([]);
const modelsOpen = ref(false);
let modelIdSeq = 0;
const fmtNum = (x: number) => String(+x.toPrecision(9));
const modelBBox = (txt: string) => {
  const mn = [Infinity, Infinity, Infinity], mx = [-Infinity, -Infinity, -Infinity];
  for (const ln of txt.split('\n')) {
    if (ln.charCodeAt(0) === 118 && ln.charCodeAt(1) === 32) {
      const p = ln.trim().split(/\s+/);
      for (let k = 0; k < 3; k++) { const x = parseFloat(p[k + 1]); if (isFinite(x)) { if (x < mn[k]) mn[k] = x; if (x > mx[k]) mx[k] = x; } }
    }
  }
  return { mn, mx };
};
const countTris = (txt: string) => {
  let n = 0;
  for (const ln of txt.split('\n')) { const t = ln.trim(); if (t.startsWith('f ')) { const k = t.split(/\s+/).length - 1; if (k >= 3) n += k - 2; } }
  return n;
};
const makeModelRec = (name: string, obj: string, mtl: string | null, tex: Record<string, string>, pfx: string) => ({
  id: ++modelIdSeq, name: String(name || 'model').split(/[\\/]/).pop(), obj, mtl, tex, pfx,
  s: 1, px: 0, py: 0, pz: 0, rx: 0, ry: 0, rz: 0, bb: modelBBox(obj), nTri: countTris(obj), parts: null as any, showParts: false
});
// [PARTS1] поза жёсткими частями: части = связные компоненты, иерархия, шарниры
const partVMap = new Map<number, Int32Array>();
const partVNMap = new Map<number, Int32Array>();
const partHi = ref<number[]>([]);
const openPart = ref('');
const buildParts = (txt: string) => {
  const vs: number[][] = [];
  let nvnCnt = 0, tri = 0;
  const faces: { vi: number[]; vn: number[]; t0: number; nt: number }[] = [];
  for (const raw of txt.split(/\r?\n/)) {
    const ln = raw.trim();
    if (ln.startsWith('v ')) { const p = ln.split(/\s+/); vs.push([parseFloat(p[1]) || 0, parseFloat(p[2]) || 0, parseFloat(p[3]) || 0]); }
    else if (ln.startsWith('vn ')) nvnCnt++;
    else if (ln.startsWith('f ')) {
      const vi: number[] = [], vn: number[] = [];
      for (const tk of ln.slice(2).trim().split(/\s+/)) {
        const pp = tk.split('/');
        const a = parseInt(pp[0], 10);
        vi.push(a < 0 ? vs.length + a : a - 1);
        const c = pp.length > 2 && pp[2] ? parseInt(pp[2], 10) : NaN;
        vn.push(isFinite(c) ? (c < 0 ? nvnCnt + c : c - 1) : -1);
      }
      const nt = Math.max(0, vi.length - 2);
      faces.push({ vi, vn, t0: tri, nt });
      tri += nt;
    }
  }
  const par = new Int32Array(vs.length);
  for (let i = 0; i < par.length; i++) par[i] = i;
  const find = (x: number): number => { while (par[x] !== x) { par[x] = par[par[x]]; x = par[x]; } return x; };
  for (const f of faces) for (let i = 1; i < f.vi.length; i++) {
    if (f.vi[0] < 0 || f.vi[i] < 0 || f.vi[0] >= vs.length || f.vi[i] >= vs.length) continue;
    const a = find(f.vi[0]), b = find(f.vi[i]);
    if (a !== b) par[a] = b;
  }
  const rootPart = new Map<number, number>();
  const parts: any[] = [];
  const vPart = new Int32Array(vs.length).fill(-1);
  const vnPart = new Int32Array(nvnCnt).fill(-1);
  for (const f of faces) {
    if (f.vi[0] < 0 || f.vi[0] >= vs.length) continue;
    const r = find(f.vi[0]);
    let pi = rootPart.get(r);
    if (pi === undefined) {
      pi = parts.length; rootPart.set(r, pi);
      parts.push({ id: pi, nTri: 0, ranges: [] as number[], mn: [Infinity, Infinity, Infinity], mx: [-Infinity, -Infinity, -Infinity], parent: -1, pivot: [0, 0, 0], rot: [0, 0, 0] });
    }
    const P = parts[pi];
    P.nTri += f.nt;
    if (f.nt) P.ranges.push(f.t0, f.nt);
    for (let i = 0; i < f.vi.length; i++) {
      const v = f.vi[i]; if (v >= 0 && v < vs.length) vPart[v] = pi;
      const n = f.vn[i]; if (n >= 0 && n < nvnCnt) vnPart[n] = pi;
    }
  }
  for (let v = 0; v < vs.length; v++) {
    const pi = vPart[v]; if (pi < 0) continue;
    const P = parts[pi];
    for (let k = 0; k < 3; k++) { if (vs[v][k] < P.mn[k]) P.mn[k] = vs[v][k]; if (vs[v][k] > P.mx[k]) P.mx[k] = vs[v][k]; }
  }
  for (const P of parts) P.pivot = [0, 1, 2].map((k) => (P.mn[k] + P.mx[k]) / 2);
  return { parts, vPart, vnPart };
};
const ensureParts = (m: any) => {
  if (m.parts) return;
  const r = buildParts(m.obj);
  m.parts = r.parts;
  partVMap.set(m.id, r.vPart);
  partVNMap.set(m.id, r.vnPart);
};
const togglePartsUi = (m: any) => { m.showParts = !m.showParts; if (m.showParts) ensureParts(m); };
const hasPose = (m: any): boolean => !!(m.parts && m.parts.some((p: any) => p.rot[0] || p.rot[1] || p.rot[2]));
const partMatsOf = (m: any): any[] | null => {
  if (!hasPose(m)) return null;
  const ps = m.parts;
  const cache: any[] = [];
  const get = (i: number, depth: number): any => {
    if (cache[i]) return cache[i];
    const p = ps[i];
    const R = eulerMat(p.rot[0], p.rot[1], p.rot[2]);
    const c = p.pivot;
    const Rc = [0, 1, 2].map((r) => R[r][0] * c[0] + R[r][1] * c[1] + R[r][2] * c[2]);
    let M = R;
    let t = [c[0] - Rc[0], c[1] - Rc[1], c[2] - Rc[2]];
    if (p.parent >= 0 && p.parent !== i && depth < 64) {
      const P = get(p.parent, depth + 1);
      const tt = [0, 1, 2].map((r) => P.M[r][0] * t[0] + P.M[r][1] * t[1] + P.M[r][2] * t[2] + P.t[r]);
      M = mul3(P.M, M); t = tt;
    }
    cache[i] = { M, t };
    return cache[i];
  };
  return ps.map((_: any, i: number) => get(i, 0));
};
const modelFaceOffset = (m: any): number => { let a = 0; for (const x of models.value) { if (x === m) return a; a += x.nTri; } return a; };
const hoverPart = (m: any, p: any) => {
  const a = modelFaceOffset(m), out: number[] = [];
  for (let i = 0; i < p.ranges.length; i += 2) for (let j = 0; j < p.ranges[i + 1]; j++) out.push(a + p.ranges[i] + j);
  partHi.value = out;
};
const partOptions = (m: any, p: any) => m.parts.filter((q: any) => q.id !== p.id);
const setPartParent = (m: any, p: any, ev: Event) => {
  const v = parseInt((ev.target as HTMLSelectElement).value, 10);
  if (!isFinite(v) || v === p.id) return;
  let c = v;
  for (let i = 0; i < 200 && c >= 0; i++) { if (c === p.id) return; c = m.parts[c].parent; }
  p.parent = v;
  if (v >= 0) {
    const q = m.parts[v];
    p.pivot = [0, 1, 2].map((k) => Math.min(Math.max((q.mn[k] + q.mx[k]) / 2, p.mn[k]), p.mx[k]));
  } else {
    p.pivot = [0, 1, 2].map((k) => (p.mn[k] + p.mx[k]) / 2);
  }
  applyModels();
};
const setPartPivot = (m: any, p: any, k: number, ev: Event) => {
  const v = parseFloat((ev.target as HTMLInputElement).value);
  if (!isFinite(v)) return;
  p.pivot[k] = v;
  applyModels();
};
const livePartRot = (p: any, k: number, ev: Event) => { const v = parseFloat((ev.target as HTMLInputElement).value); if (isFinite(v)) p.rot[k] = v; };
const setPartRot = (m: any, p: any, k: number, ev: Event) => { livePartRot(p, k, ev); applyModels(); };
const resetPart = (m: any, p: any) => { p.rot = [0, 0, 0]; applyModels(); };
const composeObj = (): string => {
  const ms = models.value;
  if (!ms.length) return '';
  const isId = (m: any) => !hasPose(m) && m.s === 1 && !m.px && !m.py && !m.pz && !m.rx && !m.ry && !m.rz;
  if (ms.length === 1 && isId(ms[0])) return ms[0].obj;
  let ov = 0, ovt = 0, ovn = 0, first = true;
  const out: string[] = [];
  const d2r = Math.PI / 180;
  for (const m of ms) {
    const c = [0, 1, 2].map((k) => (m.bb.mn[k] + m.bb.mx[k]) / 2);
    const cx = Math.cos(m.rx * d2r), sx = Math.sin(m.rx * d2r), cy = Math.cos(m.ry * d2r), sy = Math.sin(m.ry * d2r), cz = Math.cos(m.rz * d2r), sz = Math.sin(m.rz * d2r);
    const rot = (x: number, y: number, z: number) => {
      const y1 = y * cx - z * sx, z1 = y * sx + z * cx;
      const x2 = x * cy + z1 * sy, z2 = -x * sy + z1 * cy;
      return [x2 * cz - y1 * sz, x2 * sz + y1 * cz, z2];
    };
    const remap = (tok: string) => tok.split('/').map((p, i) => { if (!p) return p; const v = parseInt(p, 10); if (!isFinite(v) || v < 0) return p; return String(v + (i === 0 ? ov : i === 1 ? ovt : ovn)); }).join('/');
    let nv = 0, nvt = 0, nvn = 0; const pmats = partMatsOf(m); const vpa = partVMap.get(m.id); const vnpa = partVNMap.get(m.id);
    out.push('o model_' + m.id); /* [GIZMO2] отдельный объект на модель */
    for (const raw of m.obj.split(/\r?\n/)) {
      const ln = raw.trim();
      if (!ln || ln.startsWith('#')) continue;
      if (ln.startsWith('mtllib')) { if (first) out.push(ln); continue; }
      if (ln.startsWith('v ')) {
        nv++;
        const p = ln.split(/\s+/);
        const x = parseFloat(p[1]), y = parseFloat(p[2]), z = parseFloat(p[3]);
        if (!isFinite(x) || !isFinite(y) || !isFinite(z)) { out.push(ln); continue; }
        let px0 = x, py0 = y, pz0 = z;
        if (pmats && vpa) { const pi = vpa[nv - 1]; if (pi >= 0 && pmats[pi]) { const pm = pmats[pi]; px0 = pm.M[0][0] * x + pm.M[0][1] * y + pm.M[0][2] * z + pm.t[0]; py0 = pm.M[1][0] * x + pm.M[1][1] * y + pm.M[1][2] * z + pm.t[1]; pz0 = pm.M[2][0] * x + pm.M[2][1] * y + pm.M[2][2] * z + pm.t[2]; } }
        const r = rot((px0 - c[0]) * m.s, (py0 - c[1]) * m.s, (pz0 - c[2]) * m.s);
        out.push('v ' + fmtNum(r[0] + c[0] + m.px) + ' ' + fmtNum(r[1] + c[1] + m.py) + ' ' + fmtNum(r[2] + c[2] + m.pz) + (p.length > 4 ? ' ' + p.slice(4).join(' ') : ''));
      } else if (ln.startsWith('vn ')) {
        nvn++;
        const p = ln.split(/\s+/);
        const x = parseFloat(p[1]), y = parseFloat(p[2]), z = parseFloat(p[3]);
        if (!isFinite(x) || !isFinite(y) || !isFinite(z)) { out.push(ln); continue; }
        let nx0 = x, ny0 = y, nz0 = z;
        if (pmats && vnpa) { const pi = vnpa[nvn - 1]; if (pi >= 0 && pmats[pi]) { const pm = pmats[pi]; nx0 = pm.M[0][0] * x + pm.M[0][1] * y + pm.M[0][2] * z; ny0 = pm.M[1][0] * x + pm.M[1][1] * y + pm.M[1][2] * z; nz0 = pm.M[2][0] * x + pm.M[2][1] * y + pm.M[2][2] * z; } }
        const r = rot(nx0, ny0, nz0);
        out.push('vn ' + fmtNum(r[0]) + ' ' + fmtNum(r[1]) + ' ' + fmtNum(r[2]));
      } else if (ln.startsWith('vt ')) { nvt++; out.push(ln); }
      else if (ln.startsWith('f ')) out.push('f ' + ln.slice(2).trim().split(/\s+/).map(remap).join(' '));
      else out.push(ln);
    }
    ov += nv; ovt += nvt; ovn += nvn; first = false;
  }
  return out.join('\n') + '\n';
};
const applyModels = async () => {
  const w: any = window; const ms = models.value;
  mtlData.value = ms.some((m: any) => m.mtl) ? ms.map((m: any) => m.mtl || '').join('\n') : null;
  const tm: Record<string, string> = {};
  for (const m of ms) Object.assign(tm, m.tex);
  textureMap.value = tm;
  w.__keepView2D = false; w.__mmpu55prev = null; w.__prevFaceXY = null; w.__stickyPrev = null;
  const composed = composeObj();
  objData.value = ''; /* [MODELS2] как при загрузке: очистка сцены перед новой */
  await new Promise((r) => setTimeout(r, 60));
  objData.value = composed;
};
const fmtDim = (m: any) => [0, 1, 2].map((k) => ((m.bb.mx[k] - m.bb.mn[k]) * m.s).toFixed(2)).join(' x ');
const setM = (m: any, key: string, ev: Event) => {
  const v = parseFloat((ev.target as HTMLInputElement).value);
  if (!isFinite(v)) return;
  if (key === 's') { if (v <= 0) return; m.s = v / 100; } else { m[key] = v; }
  applyModels();
};
const liveM = (m: any, key: string, ev: Event) => {
  const v = parseFloat((ev.target as HTMLInputElement).value);
  if (!isFinite(v)) return;
  if (key === 's') { if (v <= 0) return; m.s = v / 100; } else { m[key] = v; }
};
const sliderRows = (m: any) => {
  let ext = 0;
  for (const mm of models.value) ext += Math.max(...[0, 1, 2].map((k) => mm.bb.mx[k] - mm.bb.mn[k]), 1e-6) * mm.s;
  const R = Math.max(ext * 2, 1e-6);
  const st = +(R / 400).toPrecision(2);
  return [
    { key: 's', label: 'Мас%', val: +(m.s * 100).toFixed(1), min: 5, max: 400, step: 1 },
    { key: 'px', label: 'X', val: +m.px.toFixed(4), min: -R, max: R, step: st },
    { key: 'py', label: 'Y', val: +m.py.toFixed(4), min: -R, max: R, step: st },
    { key: 'pz', label: 'Z', val: +m.pz.toFixed(4), min: -R, max: R, step: st },
    { key: 'rx', label: 'rX', val: m.rx, min: -180, max: 180, step: 1 },
    { key: 'ry', label: 'rY', val: m.ry, min: -180, max: 180, step: 1 },
    { key: 'rz', label: 'rZ', val: m.rz, min: -180, max: 180, step: 1 }
  ];
};
// [GIZMO1] гизмо: выбранная модель, режим, центр, перевод дельты вьювера в поля модели
const gizPfx = ref<string | null>(null);
const gizMode = ref<'translate' | 'rotate'>('translate');
const gizCenter = vueComputedG(() => {
  const m: any = models.value.find((x: any) => x.pfx === gizPfx.value);
  if (!m) return undefined;
  const c = [0, 1, 2].map((k) => (m.bb.mn[k] + m.bb.mx[k]) / 2);
  return [c[0] + m.px, c[1] + m.py, c[2] + m.pz];
});
const gizFaces = vueComputedG(() => {
  let a = 0;
  for (const x of models.value) { const b = a + x.nTri; if (x.pfx === gizPfx.value) return [a, b]; a = b; }
  return undefined;
});
// [PARTS2] гизмо частей скелета + сохранение позы в JSON
const gizPart = ref<{ mid: number; pid: number; kind: 'part-rot' | 'part-pivot' } | null>(null);
const gizKind = vueComputedG(() => (gizPart.value ? gizPart.value.kind : 'model'));
const transpose3 = (a: number[][]) => [0, 1, 2].map((i) => [0, 1, 2].map((j) => a[j][i]));
const quatToMat = (q: number[]) => {
  const x = q[0], y = q[1], z = q[2], w = q[3];
  return [
    [1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
    [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
    [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]
  ];
};
const matToEulerZYX = (M: number[][]) => {
  const ey = Math.asin(-Math.max(-1, Math.min(1, M[2][0])));
  let ex = 0, ez = 0;
  if (Math.abs(M[2][0]) < 0.9999999) { ex = Math.atan2(M[2][1], M[2][2]); ez = Math.atan2(M[1][0], M[0][0]); }
  else { ex = 0; ez = Math.atan2(-M[0][1], M[1][1]); }
  const k = 180 / Math.PI;
  return [+(ex * k).toFixed(2), +(ey * k).toFixed(2), +(ez * k).toFixed(2)];
};
const modelXform = (m: any, v: number[]) => {
  const c = [0, 1, 2].map((k) => (m.bb.mn[k] + m.bb.mx[k]) / 2);
  const R = eulerMat(m.rx, m.ry, m.rz);
  const d = [(v[0] - c[0]) * m.s, (v[1] - c[1]) * m.s, (v[2] - c[2]) * m.s];
  const pos = [m.px, m.py, m.pz];
  return [0, 1, 2].map((r) => R[r][0] * d[0] + R[r][1] * d[1] + R[r][2] * d[2] + c[r] + pos[r]);
};
const parentPoseOf = (m: any, p: any) => {
  const mats = partMatsOf(m);
  if (mats && p.parent >= 0 && mats[p.parent]) return mats[p.parent];
  return { M: [[1, 0, 0], [0, 1, 0], [0, 0, 1]], t: [0, 0, 0] };
};
const partPoseCenter = (m: any, p: any): number[] => {
  const P = parentPoseOf(m, p);
  const pv = p.pivot;
  const pt = [0, 1, 2].map((r) => P.M[r][0] * pv[0] + P.M[r][1] * pv[1] + P.M[r][2] * pv[2] + P.t[r]);
  return modelXform(m, pt);
};
const gizCenter2 = vueComputedG(() => {
  const gp = gizPart.value;
  if (!gp) return gizCenter.value;
  const m: any = models.value.find((x: any) => x.id === gp.mid);
  if (!m || !m.parts || !m.parts[gp.pid]) return undefined;
  return partPoseCenter(m, m.parts[gp.pid]);
});
const gizFaceList = vueComputedG(() => {
  const gp = gizPart.value;
  const out: number[] = [];
  if (!gp || gp.kind !== 'part-rot') return out;
  const m: any = models.value.find((x: any) => x.id === gp.mid);
  if (!m || !m.parts) return out;
  const sel = new Set<number>([gp.pid]);
  let ch = true;
  while (ch) { ch = false; for (const q of m.parts) { if (!sel.has(q.id) && q.parent >= 0 && sel.has(q.parent)) { sel.add(q.id); ch = true; } } }
  const a = modelFaceOffset(m);
  sel.forEach((id) => { const P = m.parts[id]; for (let i = 0; i < P.ranges.length; i += 2) for (let j = 0; j < P.ranges[i + 1]; j++) out.push(a + P.ranges[i] + j); });
  return out;
});
const partGizOn = (m: any, p: any, kind: string) => !!(gizPart.value && gizPart.value.mid === m.id && gizPart.value.pid === p.id && gizPart.value.kind === kind);
const togglePartGiz = (m: any, p: any, kind: 'part-rot' | 'part-pivot') => {
  if (partGizOn(m, p, kind)) { gizPart.value = null; gizPfx.value = null; return; }
  gizPart.value = { mid: m.id, pid: p.id, kind };
  gizPfx.value = m.pfx;
  (gizMode as any).value = 'part';
};
const onPartTransform = (e: { kind: string; dp: number[]; q: number[] }) => {
  const gp = gizPart.value;
  if (!gp) return;
  const m: any = models.value.find((x: any) => x.id === gp.mid);
  if (!m || !m.parts) return;
  const p = m.parts[gp.pid];
  if (!p) return;
  const Rm = eulerMat(m.rx, m.ry, m.rz);
  const RmT = transpose3(Rm);
  const pm = parentPoseOf(m, p);
  if (e.kind === 'part-rot') {
    const Ql = mul3(RmT, mul3(quatToMat(e.q), Rm));
    const Rn = mul3(transpose3(pm.M), mul3(Ql, mul3(pm.M, eulerMat(p.rot[0], p.rot[1], p.rot[2]))));
    p.rot = matToEulerZYX(Rn);
  } else if (e.kind === 'part-pivot') {
    const dl = [0, 1, 2].map((r) => (RmT[r][0] * e.dp[0] + RmT[r][1] * e.dp[1] + RmT[r][2] * e.dp[2]) / (m.s || 1));
    const cur = [0, 1, 2].map((r) => pm.M[r][0] * p.pivot[0] + pm.M[r][1] * p.pivot[1] + pm.M[r][2] * p.pivot[2] + pm.t[r]);
    const d2 = [cur[0] + dl[0] - pm.t[0], cur[1] + dl[1] - pm.t[1], cur[2] + dl[2] - pm.t[2]];
    p.pivot = [0, 1, 2].map((r) => pm.M[0][r] * d2[0] + pm.M[1][r] * d2[1] + pm.M[2][r] * d2[2]);
  }
  applyModels();
};
const poseToJson = () => JSON.stringify({
  version: 1, app: 'pepakura-next',
  models: models.value.map((m: any) => ({
    name: m.name, faces: m.nTri, s: m.s, px: m.px, py: m.py, pz: m.pz, rx: m.rx, ry: m.ry, rz: m.rz,
    parts: m.parts ? m.parts.map((p: any) => ({ id: p.id, nTri: p.nTri, parent: p.parent, pivot: p.pivot, rot: p.rot })) : null
  }))
}, null, 2);
const savePoseJson = async () => {
  try {
    if (!models.value.length) return;
    const fp = await save({ filters: [{ name: 'Pose JSON', extensions: ['json'] }], defaultPath: 'pose.json' });
    if (!fp) return;
    const json = poseToJson();
    try {
      const fsm: any = await import('@tauri-apps/plugin-fs');
      await fsm.writeTextFile(fp as string, json);
      rustResult.value = 'Поза сохранена: ' + fp;
    } catch (e: any) {
      try { await navigator.clipboard.writeText(json); } catch (e2) { /* нет доступа к буферу */ }
      rustResult.value = 'Не удалось записать файл (' + String(e) + '). JSON скопирован в буфер обмена.';
    }
  } catch (e: any) { rustResult.value = 'Ошибка сохранения позы: ' + e.toString(); }
};
const loadPoseJson = async () => {
  try {
    const fp = await open({ multiple: false, filters: [{ name: 'Pose JSON', extensions: ['json'] }] });
    if (!fp) return;
    const data = JSON.parse(await readTextFile(fp as string));
    const arr: any[] = Array.isArray(data && data.models) ? data.models : [];
    let applied = 0, skippedParts = 0;
    arr.forEach((sm: any, i: number) => {
      const m: any = models.value[i];
      if (!m) return;
      for (const k of ['s', 'px', 'py', 'pz', 'rx', 'ry', 'rz']) { if (typeof sm[k] === 'number' && isFinite(sm[k])) m[k] = sm[k]; }
      if (!(m.s > 0)) m.s = 1;
      if (Array.isArray(sm.parts)) {
        ensureParts(m);
        if (m.parts.length === sm.parts.length) {
          sm.parts.forEach((sp: any, j: number) => {
            const p = m.parts[j];
            if (p.nTri !== sp.nTri) { skippedParts++; return; }
            if (typeof sp.parent === 'number' && sp.parent >= -1 && sp.parent < m.parts.length && sp.parent !== j) p.parent = sp.parent;
            if (Array.isArray(sp.pivot) && sp.pivot.length === 3 && sp.pivot.every((x: any) => isFinite(x))) p.pivot = sp.pivot.slice();
            if (Array.isArray(sp.rot) && sp.rot.length === 3 && sp.rot.every((x: any) => isFinite(x))) p.rot = sp.rot.slice();
          });
        } else { skippedParts += sm.parts.length; }
      }
      applied++;
    });
    applyModels();
    rustResult.value = 'Поза загружена: моделей ' + applied + (skippedParts ? ', пропущено частей: ' + skippedParts : '');
  } catch (e: any) { rustResult.value = 'Ошибка загрузки позы: ' + e.toString(); }
};
const toggleGiz = (m: any, mode: 'translate' | 'rotate') => {
  gizPart.value = null;
  if (gizPfx.value === m.pfx && gizMode.value === mode) gizPfx.value = null;
  else { gizPfx.value = m.pfx; gizMode.value = mode; }
};
const mul3 = (a: number[][], b: number[][]) => a.map((_, i) => [0, 1, 2].map((j) => a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j]));
const eulerMat = (rx: number, ry: number, rz: number) => {
  const d = Math.PI / 180;
  const cx = Math.cos(rx * d), sx = Math.sin(rx * d), cy = Math.cos(ry * d), sy = Math.sin(ry * d), cz = Math.cos(rz * d), sz = Math.sin(rz * d);
  const Rx = [[1, 0, 0], [0, cx, -sx], [0, sx, cx]];
  const Ry = [[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]];
  const Rz = [[cz, -sz, 0], [sz, cz, 0], [0, 0, 1]];
  return mul3(Rz, mul3(Ry, Rx));
};
const onModelTransform = (p: { pfx: string; dp: number[]; q: number[] }) => {
  const m: any = models.value.find((x: any) => x.pfx === p.pfx);
  if (!m) return;
  m.px += p.dp[0]; m.py += p.dp[1]; m.pz += p.dp[2];
  const x = p.q[0], y = p.q[1], z = p.q[2], w = p.q[3];
  const Q = [
    [1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
    [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
    [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]
  ];
  const M = mul3(Q, eulerMat(m.rx, m.ry, m.rz));
  const ey = Math.asin(-Math.max(-1, Math.min(1, M[2][0])));
  let ex = 0, ez = 0;
  if (Math.abs(M[2][0]) < 0.9999999) { ex = Math.atan2(M[2][1], M[2][2]); ez = Math.atan2(M[1][0], M[0][0]); }
  else { ex = 0; ez = Math.atan2(-M[0][1], M[1][1]); }
  const r2d = 180 / Math.PI;
  m.rx = +(ex * r2d).toFixed(2); m.ry = +(ey * r2d).toFixed(2); m.rz = +(ez * r2d).toFixed(2);
  applyModels();
};
const removeLastModel = () => { if (models.value.length <= 1) return; models.value.pop(); applyModels(); };
const appendObjFromPath = async (filePath: string) => {
  filePath = String(filePath || '').replace(/^\\\\\?\\/, '');
  if (!filePath || !objData.value) return;
  if (!filePath.toLowerCase().endsWith('.obj')) { rustResult.value = 'Поддерживаются только .obj файлы (получен: ' + filePath + ')'; return; }
  try {
    const w: any = window;
    if (!models.value.length) models.value = [makeModelRec('model', objData.value, mtlData.value, { ...textureMap.value }, '')];
    const n = (w.__addModelCnt = (w.__addModelCnt || 1) + 1);
    const pfx = 'm' + n + '_';
    const newText = await readTextFile(filePath);
    const prepared = newText.split(/\r?\n/).map((l) => { const t = l.trim(); return t.startsWith('usemtl ') ? 'usemtl ' + pfx + t.slice(7).trim() : l; }).join('\n');
    let mtlOut: string | null = null;
    const tex: Record<string, string> = {};
    const mtlMatch = newText.match(/mtllib\s+(.+)/);
    if (mtlMatch) {
      const objDir = filePath.substring(0, Math.max(filePath.lastIndexOf('\\'), filePath.lastIndexOf('/')) + 1);
      try {
        const mtlText = await readTextFile(objDir + mtlMatch[1].trim());
        const texCache: Record<string, string> = {};
        let cur: string | null = null;
        const renamed: string[] = [];
        for (const rawLine of mtlText.split(/\r?\n/)) {
          const line = rawLine.trim();
          const nm = line.match(/^newmtl\s+(.+)/i);
          if (nm) { cur = nm[1].trim(); renamed.push('newmtl ' + pfx + cur); continue; }
          renamed.push(rawLine);
          const mm = line.match(/^map_Kd\s+(.+)/i);
          if (mm && cur) {
            try {
              const texName = mm[1].trim();
              if (!texCache[texName]) {
                const tb = (await readFile(objDir + texName)) as Uint8Array;
                const mime = (tb.length > 2 && tb[0] === 0xFF && tb[1] === 0xD8) ? 'image/jpeg' : 'image/png';
                texCache[texName] = 'data:' + mime + ';base64,' + arrayBufferToBase64(tb);
              }
              tex[pfx + cur] = texCache[texName];
            } catch (texErr) { console.warn('[MODELS1] текстура не прочитана: ' + cur + ' — ' + String(texErr)); }
          }
        }
        mtlOut = renamed.join('\n');
      } catch (e) { console.error('[MODELS1] MTL/текстуры:', e); }
    }
    const rec = makeModelRec(filePath, prepared, mtlOut, tex, pfx);
    const cb = modelBBox(composeObj());
    if (isFinite(cb.mx[0]) && isFinite(rec.bb.mn[0])) {
      const span = cb.mx[0] - cb.mn[0];
      rec.px = cb.mx[0] - rec.bb.mn[0] + span * 0.1;
      rec.py = cb.mn[1] - rec.bb.mn[1];
      rec.pz = (cb.mn[2] + cb.mx[2]) / 2 - (rec.bb.mn[2] + rec.bb.mx[2]) / 2;
    }
    models.value.push(rec);
    modelsOpen.value = true;
    applyModels();
    rustResult.value = 'Добавлена модель: ' + rec.name + ' (всего моделей: ' + models.value.length + ')';
    console.log('[MODELS1] добавлено ' + rec.name + ' pos=' + [rec.px, rec.py, rec.pz].map((x: number) => x.toFixed(3)).join(',') + ' pfx=' + pfx);
  } catch (e: any) {
    rustResult.value = 'Ошибка добавления модели: ' + e.toString();
  }
};
const handleAddObj = async () => {
  try {
    const filePath = await open({ multiple: false, filters: [{ name: '3D Models', extensions: ['obj'] }] });
    if (filePath) await appendObjFromPath(filePath as string);
  } catch (e: any) {
    rustResult.value = 'Ошибка диалога: ' + e.toString();
  }
};
// === SIMPLIFY-1A v1 funcs ===
function triCountObj(s: string): number {
  let n = 0;
  const ls = String(s || '').split(/\r?\n/);
  for (let i = 0; i < ls.length; i++) {
    const t = ls[i].trim();
    if (t.length < 3 || t.charAt(0) !== 'f' || t.charAt(1) !== ' ') continue;
    const parts = t.slice(2).trim().split(/\s+/).filter(Boolean);
    if (parts.length >= 3) n += parts.length - 2;
  }
  return n;
}
async function doSimplify() {
  if (isSimplifying.value) return;
  const src = String(originalObjData.value || (objData as any).value || '');
  if (!src) return;
  const origTri = triCountObj(src);
  const target = Math.round(Number(simplifyTarget.value) || 0);
  if (!Number.isFinite(target) || target < 100 || target > 200000) { alert('[SIMPLIFY] Целевое число треугольников должно быть в диапазоне 100-200000'); return; }
  if (origTri > 0 && target >= origTri) { alert('[SIMPLIFY] В модели ' + origTri + ' треугольников; задайте целевое значение меньше текущего'); return; }
  isSimplifying.value = true;
  const t0 = performance.now();
  try {
    const res: any = await invoke('simplify_mesh_cmd', { objData: src, targetFaces: target });
    let out = '';
    let rustStats = '';
    if (typeof res === 'string') { out = res; }
    else if (res && typeof res === 'object') {
      out = String(res.obj || res.obj_text || res.text || res.data || '');
      const fo = Number(res.faces_original || 0);
      const fr = Number(res.faces_result || 0);
      const rm = Number(res.removed || 0);
      const ms = Number(res.elapsed_ms || 0);
      if (fo > 0 || fr > 0) rustStats = ' | Rust: ' + fr + '/' + fo + ' граней, удалено ' + rm + ', ' + ms + ' мс';
    }
    if (!(out.startsWith('v ') || out.indexOf('\nv ') >= 0)) throw new Error('пустой результат упрощения');
    if (!originalObjData.value) originalObjData.value = src;
    (objData as any).value = out;
    const curTri = triCountObj(out);
    const dt = (performance.now() - t0) / 1000;
    const pct = origTri > 0 ? Math.max(0, Math.round((1 - curTri / origTri) * 100)) : 0;
    simplifyInfo.value = 'Треугольники: ' + origTri + ' -> ' + curTri + ' (-' + pct + '%), время ' + dt.toFixed(2) + ' с.' + rustStats + ' Теперь нажмите "Развернуть (MST-Seam)".';
    console.log('[SIMPLIFY] исходные:', origTri, 'полученные:', curTri, 'pct:', pct, 'время с:', dt.toFixed(2));
  } catch (e) {
    alert('[SIMPLIFY] Ошибка уменьшения полигонов: ' + String(e));
  } finally {
    isSimplifying.value = false;
  }
}
function doRestoreOriginal() {
  if (!originalObjData.value) { alert('[SIMPLIFY] Оригинал не сохранён: сначала выполните "Уменьшить полигоны"'); return; }
  (objData as any).value = originalObjData.value;
  originalObjData.value = '';
  try { (unfoldData as any).value = null; } catch { }
  simplifyInfo.value = 'Возвращён оригинал, развёртка сброшена. Нажмите "Развернуть (MST-Seam)" для новой развёртки.';
  console.log('[SIMPLIFY] оригинал возвращён, развёртка очищена');
}
// === END SIMPLIFY-1A v1 funcs ===
const doUnfold = async () => {
  if (!objData.value) return;
  isUnfolding.value = true;
  rustResult.value = '';
  aiError.value = '';
  aiResult.value = '';

  try {
    rustResult.value = 'Выполняю MST-Seam развёртку...\n';

    const currentObjData = String(objData.value || '');

    console.log('[VUE DEBUG] objData type:', typeof objData.value, "len:", objData.value?.length, "val:", objData.value?.substring(0, 50));
  (window as any).__unfoldT055 = performance.now(); (window as any).__unfoldMs55 = 0; // [SPD-1] таймер развёртки
    const r = await invoke('unfold_mesh', {
  objData: currentObjData,
  config: { algorithm: 'smart', parts: { mode: partsMode.value, concave_deg: 45, force_cut_ids: Array.from(seamForceCutIds), never_cut_ids: Array.from(seamNeverCutIds), max_piece_faces: Number((window as any).__maxPieceFaces55) || 0 } } // [82-A]
});
unfoldData.value = r;
    console.log("[RUST RAW RESPONSE] pieces:", (r as any)?.pieces?.length, "faces_2d:", (r as any)?.faces_2d?.length, "edge_pairs:", (r as any)?.edge_pairs?.length); // [PERF-LOG1] без JSON.stringify всего ответа
    if (true) {
      // lastMetrics deprecated
      rustResult.value += '✅ Развёртка выполнена\nДвижок: ' + r.engine_used + '\nДеталей: ' + (r.pieces?.length || 0) + '\nЧасти: ' + (((r.parts || []).map(pp => pp.name + ' [' + pp.face_count + 'гр]').join(', ')) || '—') + '\nВершин 2D: ' + (r.vertices_2d?.length || 0) + '\nГраней: ' + (r.faces?.length || 0);
      vertices2D = r.vertices_2d || [];
        faces2D = r.faces_2d || [];
        console.log('[PROF] Rust+IPC (invoke вернулся): ' + Math.round(performance.now() - (window as any).__unfoldT055) + ' мс'); islandIds = r.face_pieces || []; facePieces3D.value = r.face_pieces || []; // [SEAM3D1]
        (r.vertices_2d || []).forEach((v: any) => { v[1] = -v[1]; }); // [TEX-M] ядро отдаёт y вверх (unfold_hinge n2=[-uy,ux]), рендер рисует y вниз — разворачиваем данные один раз при загрузке
        (r.pieces || []).forEach((p: any) => { (p.outline_2d || []).forEach((v: any) => { v[1] = -v[1]; }); (p.cut_lines || []).forEach((s: any) => { s[0][1] = -s[0][1]; s[1][1] = -s[1][1]; }); (p.fold_lines || []).forEach((s: any) => { s[0][1] = -s[0][1]; s[1][1] = -s[1][1]; }); (p.flat_lines || []).forEach((s: any) => { s[0][1] = -s[0][1]; s[1][1] = -s[1][1]; }); // [FLAT-FLIP1]
    }); // [TEX-M]
        buildTexFaces(unref(currentObjData)); // [TEX-A] UV из OBJ (до раскладки)
        hoveredFace2D = -1; hoveredFaceSync.value = -1; selectedPieceId2D = null; selectedPieceFaces3D.value = []; // [HOVER-2D1] [SEL-PIECE1] сброс подсветки при новой развёртке
        pieces2D = layoutPieces78(r.pieces || []); // [80-A] раскладка полками
        loadTexImages(); // [TEX-A] картинки + текстурный слой
        lastMetrics = { vertex_count: (r.vertices_2d || []).length, face_count: (r.faces || []).length, islands: new Set(r.face_pieces || []).size, total_area: 0 }; // FIX40
        if (!(window as any).__keepView2D) { (window as any).__frozenBase = null; view2D.scale = 1; view2D.offsetX = 0; view2D.offsetY = 0; } view2D.autoFitDone = true; // [SEAM-EDIT2] при правке шва сохраняем масштаб и сдвиг
      // islandIds deprecated
      // degenerateIslands deprecated
      await nextTick();
draw2D();
    } else {
        rustResult.value = r.message;
    }
  } catch (e: any) {
      rustResult.value = 'Ошибка Rust:\n' + e.toString();
  } finally { isUnfolding.value = false; }
};

const islandColors = [
  'rgba(0, 122, 204, 0.5)', 'rgba(204, 0, 122, 0.5)', 'rgba(122, 204, 0, 0.5)',
  'rgba(204, 122, 0, 0.5)', 'rgba(0, 204, 204, 0.5)', 'rgba(204, 204, 0, 0.5)',
  'rgba(122, 0, 204, 0.5)', 'rgba(0, 204, 122, 0.5)', 'rgba(204, 80, 80, 0.5)',
  'rgba(80, 204, 80, 0.5)'
];

let pieces2D = [];
let view2D = { scale: 1, offsetX: 0, offsetY: 0, isDragging: false, lastX: 0, lastY: 0 };
let hoveredFace2D: number = -1; // [HOVER-2D1] индекс грани под курсором на 2D-развёртке
let hoveredCutId2D: number = -1; // [CUT-PAIR1]
const seamForceCutIds = new Set<number>(); const seamNeverCutIds = new Set<number>(); const seamUndoStack: any[] = []; // [UNDO1] // [SEAM-EDIT1] ручные правки швов (id рёбер меша)
let editMode2D = false; let hoveredFoldId2D = -1; // [EDIT-MODE1]
const hoveredFaceSync = ref<number>(-1);
const facePieces3D = ref<number[]>([]); // [SEAM3D1] // [HOVER-SYNC1] синхронный индекс грани 2D <-> 3D
const onHoverFace3D = (fi: number) => { if (hoveredFace2D !== fi) { hoveredFace2D = fi; draw2D(); } }; // [HOVER-SYNC1]
let selectedPieceId2D: number | null = null; // [SEL-PIECE1] ID выделенной детали на развёртке
const selectedPieceFaces3D = ref<number[]>([]); // [SEL-PIECE1] список граней выбранной детали для 3D
let downPos2D = { x: 0, y: 0 }; // [SEL-PIECE1]
const selectPieceByFace = (fi: number) => {
  if (fi < 0 || !islandIds || fi >= islandIds.length) {
    selectedPieceId2D = null; selectedPieceFaces3D.value = []; draw2D(); return;
  }
  const pid = islandIds[fi];
  if (selectedPieceId2D === pid) {
    selectedPieceId2D = null; selectedPieceFaces3D.value = []; draw2D(); return;
  }
  selectedPieceId2D = pid;
  const list: number[] = [];
  for (let i = 0; i < islandIds.length; i++) { if (islandIds[i] === pid) list.push(i); }
  selectedPieceFaces3D.value = list;
  draw2D();
};
const onClickFace3D = (fi: number) => { if (tool2DUi.value === 'cut' && fi >= 0) return; selectPieceByFace(fi); }; // [CUT-SEL2]
let xform2D: any = null; // [HOVER-2D1] актуальные параметры перевода экран <-> развёртка
let is2DInteractive = false;

const handle2DWheel = (e) => {
  e.preventDefault();
  e.stopPropagation();
  const canvas = canvas2D.value as HTMLCanvasElement;
  if (!canvas) return;
  const rect = canvas.getBoundingClientRect();
  const mouseX = e.clientX - rect.left;
  const mouseY = e.clientY - rect.top;
  const delta = e.deltaY > 0 ? 0.9 : 1.1;
  const newScale = Math.max(0.1, Math.min(view2D.scale * delta, 50));
  const scaleRatio = newScale / view2D.scale;
  view2D.offsetX = mouseX - (mouseX - view2D.offsetX) * scaleRatio;
  view2D.offsetY = mouseY - (mouseY - view2D.offsetY) * scaleRatio;
  view2D.scale = newScale;
  draw2D();
};

const handle2DMouseDown = (e) => {
  view2D.isDragging = true;
  view2D.lastX = e.clientX;
  view2D.lastY = e.clientY;
};

const handle2DMouseMove = (e) => {
  if (!view2D.isDragging) return;
  view2D.offsetX += e.clientX - view2D.lastX;
  view2D.offsetY += e.clientY - view2D.lastY;
  view2D.lastX = e.clientX;
  view2D.lastY = e.clientY;
  draw2D();
};

const handle2DMouseUp = () => {
  view2D.isDragging = false;
};

// ===== [TEX-A] текстурирование 2D-развёртки по UV исходного OBJ =====
let texFaces: any[] = [];
let texReady: any = false;
let texImgs: any = new Map();
let texLayer: any = null;
let texMtlMap: any = new Map();
let texMtlParsed: any = false;
const texMapGet = (): any => { try { const v: any = unref(textureMap); return (v && typeof v === "object") ? v : null; } catch (e) { return null; } };
const texNormKey = (s: any) => String(s || "").toLowerCase().replace(/^.*[\\\/]/, "").replace(/\.[a-z0-9]+$/, "").trim();
function parseMtlMapKd(mtlText: any): any {
  const map: any = new Map(); let cur: any = "";
  if (typeof mtlText !== "string") { return map; }
  mtlText.split(/\r?\n/).forEach((raw: any) => { const line: any = String(raw).trim(); if (line.startsWith("newmtl ")) { cur = line.slice(7).trim(); } else if (line.startsWith("map_Kd") && cur) { const f: any = line.slice(6).trim().split(/\s+/).pop(); if (f) { map.set(cur, String(f).replace(/^.*[\\\/]/, "")); } } });
  return map;
}
function resolveTexUrl(mat: any): any {
  const tm: any = texMapGet();
  if (!tm || !mat) { return null; }
  if (!texMtlParsed) { texMtlParsed = true; texMtlMap = parseMtlMapKd(unref(mtlData)); }
  const keys: any = Object.keys(tm);
  if (tm[mat]) { return tm[mat]; }
  const file: any = texMtlMap.get(mat);
  if (file) { if (tm[file]) { return tm[file]; } const f2: any = keys.find((k: any) => texNormKey(k) === texNormKey(file)); if (f2) { return tm[f2]; } }
  const m: any = texNormKey(mat);
  let hit: any = keys.find((k: any) => texNormKey(k) === m);
  if (!hit) { hit = keys.find((k: any) => { const nk: any = texNormKey(k); return nk && (m.indexOf(nk) >= 0 || nk.indexOf(m) >= 0); }); }
  return hit ? tm[hit] : null;
}
function buildTexFaces(objText: any) {
  texFaces = []; texReady = false;
  try {
    if (typeof objText !== "string" || !objText.length) { console.warn("[TEX-A] нет текста OBJ"); return; }
    if (!faces2D || !faces2D.length) { console.warn("[TEX-A] faces2D пуст"); return; }
    const vt: any[] = []; const out: any[] = []; let mat: any = "";
    objText.split(/\r?\n/).forEach((raw: any) => {
      const line: any = String(raw).trim();
      if (line.startsWith("vt ")) { const p: any = line.slice(3).trim().split(/\s+/); vt.push([parseFloat(p[0]) || 0, parseFloat(p[1]) || 0]); }
      else if (line.startsWith("usemtl ")) { mat = line.slice(7).trim(); }
      else if (line.startsWith("f ")) {
        const vv: any = line.slice(2).trim().split(/\s+/).map((tok: any) => { const q: any = tok.split("/"); if (q.length < 2 || !q[1]) { return null; } let t: any = parseInt(q[1], 10); if (isNaN(t)) { return null; } if (t < 0) { t = vt.length + t; } return t - 1; });
        for (let k = 1; k + 1 < vv.length; k++) { const ix: any = [vv[0], vv[k], vv[k + 1]]; const okq: any = ix.every((z: any) => z !== null && z >= 0 && z < vt.length); out.push(okq ? { uv: ix.map((z: any) => [vt[z][0], vt[z][1]]), mat: mat } : { uv: null, mat: mat }); }
      }
    });
    texFaces = out;
    texReady = vt.length > 0 && out.length === faces2D.length && out.some((t: any) => !!t.uv);
    if (!texReady) { console.warn("[TEX-A] UV отключены: vt=" + vt.length + " objFaces=" + out.length + " unfoldFaces=" + faces2D.length); } else { console.log("[TEX-A] UV готовы: граней=" + out.length + " vt=" + vt.length); }
  } catch (e) { console.warn("[TEX-A] ошибка разбора OBJ: " + e); }
}
function drawTexTri(g: any, img: any, src: any, dst: any) {
  const dx1: any = src[1][0] - src[0][0]; const dy1: any = src[1][1] - src[0][1]; const dx2: any = src[2][0] - src[0][0]; const dy2: any = src[2][1] - src[0][1];
  const det: any = dx1 * dy2 - dx2 * dy1;
  if (!isFinite(det) || Math.abs(det) < 1e-9) { return; }
  const du1: any = dst[1][0] - dst[0][0]; const dv1: any = dst[1][1] - dst[0][1]; const du2: any = dst[2][0] - dst[0][0]; const dv2: any = dst[2][1] - dst[0][1];
  const a: any = (du1 * dy2 - du2 * dy1) / det; const c: any = (dx1 * du2 - dx2 * du1) / det;
  const b: any = (dv1 * dy2 - dv2 * dy1) / det; const d: any = (dx1 * dv2 - dx2 * dv1) / det;
  const e: any = dst[0][0] - a * src[0][0] - c * src[0][1]; const f: any = dst[0][1] - b * src[0][0] - d * src[0][1];
  g.save(); g.beginPath(); g.moveTo(dst[0][0], dst[0][1]); g.lineTo(dst[1][0], dst[1][1]); g.lineTo(dst[2][0], dst[2][1]); g.closePath(); g.clip();
  g.transform(a, b, c, d, e, f); g.drawImage(img, 0, 0); g.restore();
}
function buildTexLayer() {
  if ((window as any).__skipTex55) { texLayer = null; return; } // [SCALE-SPLIT2]
  texLayer = null;
  if (!texReady || !faces2D || !faces2D.length || !vertices2D || !vertices2D.length) { return; }
  let minX: any = Infinity; let minY: any = Infinity; let maxX: any = -Infinity; let maxY: any = -Infinity;
  faces2D.forEach((f: any) => { if (!f) { return; } f.forEach((vi: any) => { const v: any = vertices2D[vi]; if (!v || !isFinite(v[0]) || !isFinite(v[1])) { return; } if (v[0] < minX) { minX = v[0]; } if (v[0] > maxX) { maxX = v[0]; } if (v[1] < minY) { minY = v[1]; } if (v[1] > maxY) { maxY = v[1]; } }); });
  if (!isFinite(minX) || !isFinite(minY)) { return; }
  const spanX: any = Math.max(1e-9, maxX - minX); const spanY: any = Math.max(1e-9, maxY - minY);
  const ppmm: any = Math.min(1024, 4096 / spanX, 4096 / spanY); // [TEX-L] cap 1024 px/юнит — старый cap 16 давал слой 90x45px
  const cnv: any = document.createElement("canvas");
  cnv.width = Math.max(1, Math.min(4096, Math.ceil(spanX * ppmm))); cnv.height = Math.max(1, Math.min(4096, Math.ceil(spanY * ppmm))); // [TEX-R] слой 4K
  const g: any = cnv.getContext("2d"); g.imageSmoothingEnabled = true; g.imageSmoothingQuality = "high";
  const lx: any = (x: any) => (x - minX) * ppmm; const ly: any = (y: any) => (y - minY) * ppmm;
  const inflate = (tri: any, px: any) => { const cx: any = (tri[0][0] + tri[1][0] + tri[2][0]) / 3; const cy: any = (tri[0][1] + tri[1][1] + tri[2][1]) / 3; return tri.map((p: any) => { const vx: any = p[0] - cx; const vy: any = p[1] - cy; const len: any = Math.hypot(vx, vy) || 1; const k: any = (len + px) / len; return [cx + vx * k, cy + vy * k]; }); };
  let drawn: any = 0;
  let mir: any = 0; // [TEX-E1] счётчик зеркальных граней (det(src)*det(dst)<0)
  for (let i = 0; i < faces2D.length; i++) {
    const tf: any = texFaces[i];
    if (!tf || !tf.uv || !tf.mat) { continue; }
    const url: any = texImgs.get("m:" + tf.mat); const img: any = url ? texImgs.get("u:" + url) : null;
    if (!img || !img.complete || !img.naturalWidth) { continue; }
    const f: any = faces2D[i];
    const va: any = vertices2D[f[0]]; const vb: any = vertices2D[f[1]]; const vc: any = vertices2D[f[2]];
    if (!va || !vb || !vc) { continue; }
    const iw: any = img.naturalWidth; const ih: any = img.naturalHeight;
    const wrap01 = (x: number) => ((x % 1) + 1) % 1; const src: any = tf.uv.map((p: any) => [wrap01(p[0]) * iw, (1 - wrap01(p[1])) * ih]); // [TEX-EYE-UV]
    const dst: any = inflate([[lx(va[0]), ly(va[1])], [lx(vb[0]), ly(vb[1])], [lx(vc[0]), ly(vc[1])]], 0.6);
    const s55: any = (src[1][0] - src[0][0]) * (src[2][1] - src[0][1]) - (src[2][0] - src[0][0]) * (src[1][1] - src[0][1]); const d55: any = (dst[1][0] - dst[0][0]) * (dst[2][1] - dst[0][1]) - (dst[2][0] - dst[0][0]) * (dst[1][1] - dst[0][1]); if (s55 * d55 < 0) { mir++; } // [TEX-E2] отражение UV->2D
    drawTexTri(g, img, src, dst); drawn++;
  }
  texLayer = { canvas: cnv, minX: minX, minY: minY, w: spanX, h: spanY, drawn: drawn, mir: mir }; // [TEX-E3a]
  console.log('[PROF] текстурный слой готов: ' + Math.round(performance.now() - (window as any).__unfoldT055) + ' мс'); console.log("[TEX-A] слой: " + drawn + "/" + faces2D.length + " граней, " + cnv.width + "x" + cnv.height + "px");
  console.log("[TEX-E3b] зеркальных граней: " + mir + "/" + drawn + " (если > 0 — в модели зеркальные UV-копии, текстура на них отражена)"); // [TEX-E3b]
}
function scheduleTex55() { if ((window as any).__texQ55) { return; } (window as any).__texQ55 = 1; setTimeout(() => { (window as any).__texQ55 = 0; buildTexLayer(); draw2D(); }, 120); } // [TEX-Q] один прогон слоя на пачку onload вместо N+1
function loadTexImages() {
  if (!texReady) { buildTexLayer(); return; }
  const mats: any = new Map();
  texFaces.forEach((t: any) => { if (t && t.mat && !mats.has(t.mat)) { mats.set(t.mat, true); } });
  mats.forEach((_v: any, mat: any) => {
    let url: any = resolveTexUrl(mat); // [TEX-D] let — для fallback атласа
    if (!url) { const tk: any = texMapGet(); const kk: any = tk ? Object.keys(tk) : []; if (kk.length === 1) { url = tk[kk[0]]; console.warn("[TEX-D] материал " + mat + " без своей текстуры — беру единственную (атлас): " + kk[0]); } else { console.warn("[TEX-A] материал без текстуры: " + mat); return; } }
    texImgs.set("m:" + mat, url);
    if (texImgs.get("u:" + url) === undefined) {
      const im: any = new Image(); texImgs.set("u:" + url, im);
      im.onload = () => { scheduleTex55(); };
      im.onerror = () => { console.warn("[TEX-A] картинка не загрузилась: " + url); };
      im.src = url;
    }
  });
  const noTex55: any = []; const seen55: any = new Map(); texFaces.forEach((t: any) => { if (t && t.mat && !seen55.has(t.mat)) { seen55.set(t.mat, true); if (!texImgs.has("m:" + t.mat)) { noTex55.push(t.mat); } } }); // [TEX-F] материалы без текстуры
  console.log("[TEX-F] без текстуры: " + noTex55.length + " " + JSON.stringify(noTex55) + " | ключи textureMap: " + JSON.stringify(Object.keys(texMapGet() || {})) + " | map_Kd: " + JSON.stringify(Array.from(texMtlMap.entries()))); // [TEX-F]
  scheduleTex55(); // [TEX-Q]
}
// ===== [PDF-B] текстурированный многостраничный PDF (A4, 200 dpi) =====
const PDF55_DPI: any = 300; // [PDF-D] 300 DPI — резче линии и текстура на печати (страница 2480x3508)
const PDF55_PXMM: any = PDF55_DPI / 25.4;
const PDF55_PATH: any = "G:\\Dev\\pepakura-next\\unfold_tex.pdf";
function pdf55PackPieces(): any {
  const items: any[] = [];
  (pieces2D || []).forEach((p: any, pi: any) => {
    let minX: any = Infinity; let minY: any = Infinity; let maxX: any = -Infinity; let maxY: any = -Infinity;
    const up = (x: any, y: any) => { if (typeof x !== "number" || typeof y !== "number" || !isFinite(x) || !isFinite(y)) { return; } if (x < minX) { minX = x; } if (x > maxX) { maxX = x; } if (y < minY) { minY = y; } if (y > maxY) { maxY = y; } };
    (p.outline_2d || []).forEach((v: any) => { up(v[0], v[1]); });
    (p.cut_lines || []).forEach((s: any) => { up(s[0][0], s[0][1]); up(s[1][0], s[1][1]); });
    (p.fold_lines || []).forEach((s: any) => { up(s[0][0], s[0][1]); up(s[1][0], s[1][1]); });
    if (!isFinite(minX)) { return; }
    items.push({ p: p, pi: pi, minX: minX, minY: minY, w: Math.max(1e-6, maxX - minX), h: Math.max(1e-6, maxY - minY), wmm: 0, hmm: 0, x: 0, y: 0 });
  });
  if (!items.length) { return null; }
  let maxW: any = 0; let maxH: any = 0;
  items.forEach((it: any) => { if (it.w > maxW) { maxW = it.w; } if (it.h > maxH) { maxH = it.h; } });
  const mmPerUnit: any = Math.max(2, Math.min(400, Math.min(170 / maxW, 270 / maxH)));
  items.forEach((it: any) => { it.wmm = it.w * mmPerUnit; it.hmm = it.h * mmPerUnit; });
  items.sort((a: any, b: any) => b.hmm - a.hmm);
  const PW: any = 190; const PH: any = 277;
  const pgs: any[] = [];
  let cur: any = null; let cx: any = 0; let cy: any = 0; let rowH: any = 0;
  items.forEach((it: any) => {
    if (it.wmm > PW) { it.wmm = PW; }
    if (cur && cx > 0 && cx + it.wmm > PW) { cx = 0; cy += rowH + 4; rowH = 0; }
    if (cur && cur.items.length > 0 && cy + it.hmm > PH) { cur = null; }
    if (!cur) { cur = { items: [] }; pgs.push(cur); cx = 0; cy = 0; rowH = 0; }
    it.x = cx; it.y = cy;
    cur.items.push(it);
    cx += it.wmm + 4; if (it.hmm > rowH) { rowH = it.hmm; }
  });
  return { pgs: pgs, mmPerUnit: mmPerUnit };
}
function pdf55FaceGroups(): any {
  // [TEX-G] face groups from islandIds+faces2D (same source as screen): fixes white eye pieces in PDF
  const groups: any = new Map();
  if (islandIds && islandIds.length && faces2D && faces2D.length) {
    for (let fi = 0; fi < Math.min(islandIds.length, faces2D.length); fi++) {
      const k: any = islandIds[fi];
      if (!groups.has(k)) { groups.set(k, []); }
      groups.get(k).push(fi);
    }
  }
  const idVals: any = new Set(islandIds || []);
  (pieces2D || []).forEach((p: any, i: any) => {
    p.__k55 = idVals.has(p.id) ? p.id : (idVals.has(p.part_id) ? p.part_id : i);
    if (!groups.has(p.__k55)) { groups.set(p.__k55, []); }
    const g: any = groups.get(p.__k55);
    if (g.length === 0 && p.face_ids && p.face_ids.length) { p.face_ids.forEach((f2: any) => g.push(f2)); }
  });
  let gsum55 = 0;
  groups.forEach((v: any) => { gsum55 += v.length; });
  console.log("[TEX-G] граней в группах PDF: " + gsum55 + "/" + (faces2D ? faces2D.length : 0) + " | деталей с пустыми группами: " + (pieces2D || []).filter((p: any) => !groups.get(p.__k55) || groups.get(p.__k55).length === 0).length);
  return groups;
}
function pdf55DrawPiece(g: any, it: any, ox: any, oy: any, mmpu: any, groups: any) {
  const X: any = (x: any) => ox + (x - it.minX) * mmpu * PDF55_PXMM;
  const Y: any = (y: any) => oy + (y - it.minY) * mmpu * PDF55_PXMM;
  const outline: any = it.p.outline_2d || [];
  if (outline.length >= 3) {
    g.beginPath(); g.moveTo(X(outline[0][0]), Y(outline[0][1]));
    for (let i = 1; i < outline.length; i++) { g.lineTo(X(outline[i][0]), Y(outline[i][1])); }
    g.closePath(); g.fillStyle = "#ffffff"; g.fill(); g.strokeStyle = "#b0b0b0"; g.lineWidth = 1; g.stroke();
  }
  g.save(); if (outline.length >= 3) { g.beginPath(); g.moveTo(X(outline[0][0]), Y(outline[0][1])); for (let i2 = 1; i2 < outline.length; i2++) { g.lineTo(X(outline[i2][0]), Y(outline[i2][1])); } g.closePath(); g.clip(); } // [TEX-C] текстура клипится по контуру детали — не заходит на клапаны
  const arr: any = (it.p.__k55 === null || it.p.__k55 === undefined) ? null : groups.get(it.p.__k55);
  if (arr) {
    arr.forEach((fi: any) => {
      const tf: any = texFaces[fi];
      if (!tf || !tf.uv || !tf.mat) { return; }
      const url: any = texImgs.get("m:" + tf.mat); const img: any = url ? texImgs.get("u:" + url) : null;
      if (!img || !img.complete || !img.naturalWidth) { return; }
      const f: any = faces2D[fi]; if (!f) { return; }
      const va: any = vertices2D[f[0]]; const vb: any = vertices2D[f[1]]; const vc: any = vertices2D[f[2]];
      if (!va || !vb || !vc) { return; }
      const iw: any = img.naturalWidth; const ih: any = img.naturalHeight;
      const src: any = tf.uv.map((q: any) => [q[0] * iw, (1 - q[1]) * ih]);
      const dst: any = [[X(va[0]), Y(va[1])], [X(vb[0]), Y(vb[1])], [X(vc[0]), Y(vc[1])]];
      drawTexTri(g, img, src, dst);
    });
  }
  g.restore(); // [TEX-C] конец клипа текстуры
  g.strokeStyle = "#e02020"; g.lineWidth = 2.2; g.setLineDash([]); g.beginPath();
  (it.p.cut_lines || []).forEach((s: any) => { g.moveTo(X(s[0][0]), Y(s[0][1])); g.lineTo(X(s[1][0]), Y(s[1][1])); });
  g.stroke();
  g.strokeStyle = "#2060e0"; g.lineWidth = 1.6; g.setLineDash([6, 4]); g.beginPath();
  (it.p.fold_lines || []).forEach((s: any) => { g.moveTo(X(s[0][0]), Y(s[0][1])); g.lineTo(X(s[1][0]), Y(s[1][1])); });
  g.stroke(); g.setLineDash([]);
}
async function exportPdfPages55() {
  try {
    if (!pieces2D || !pieces2D.length) { alert("PDF: \u0441\u043D\u0430\u0447\u0430\u043B\u0430 \u0432\u044B\u043F\u043E\u043B\u043D\u0438\u0442\u0435 \u0440\u0430\u0437\u0432\u0451\u0440\u0442\u043A\u0443"); return; }
    const groups: any = pdf55FaceGroups();
    const MARG: any = 10;
    const jpgs: any[] = [];
    const pi55: any = (window as any).__pageInfo55;
    if (pi55 && pi55.list && pi55.list.length && pi55.mmpu && pi55.w && pi55.h) {
      // [PDF-D] snapshot of each preview sheet: page = sheet (WYSIWYG), fill% in page label
      const ti55: any = (window as any).__tileInfo55;
      const fillTxt: any = (ti55 && typeof ti55.fill === "number") ? ("  |  \u0437\u0430\u043F\u043E\u043B\u043D\u0435\u043D\u0438\u0435 " + ti55.fill + "%") : "";
      for (let k = 0; k < pi55.list.length; k++) {
        const ox: any = pi55.list[k].x, oy: any = pi55.list[k].y;
        const cnv: any = document.createElement("canvas");
        cnv.width = Math.round(210 * PDF55_PXMM); cnv.height = Math.round(297 * PDF55_PXMM);
        const g: any = cnv.getContext("2d");
        g.fillStyle = "#ffffff"; g.fillRect(0, 0, cnv.width, cnv.height);
        g.imageSmoothingEnabled = true; g.imageSmoothingQuality = "high";
        const X: any = (x: any) => (MARG + (x - ox) * pi55.mmpu) * PDF55_PXMM;
        const Y: any = (y: any) => (MARG + (y - oy) * pi55.mmpu) * PDF55_PXMM;
        // [PDF-D] frames: sheet border solid + pieces zone 170x270 dashed
        g.strokeStyle = "#c8c8c8"; g.lineWidth = 1; g.setLineDash([5, 4]);
        g.strokeRect(MARG * PDF55_PXMM, MARG * PDF55_PXMM, 170 * PDF55_PXMM, 270 * PDF55_PXMM);
        g.setLineDash([]);
        g.strokeRect(0.5, 0.5, cnv.width - 1, cnv.height - 1);
        // [PDF-D] ruler 100 mm drawn BEFORE pieces (never covers them)
        g.strokeStyle = "#808080"; g.lineWidth = 2; g.beginPath();
        const ry55: any = cnv.height - Math.round(16 * PDF55_PXMM); const rx55: any = cnv.width / 2 - 50 * PDF55_PXMM;
        g.moveTo(rx55, ry55); g.lineTo(rx55 + 100 * PDF55_PXMM, ry55);
        g.moveTo(rx55, ry55 - 6); g.lineTo(rx55, ry55 + 6);
        g.moveTo(rx55 + 100 * PDF55_PXMM, ry55 - 6); g.lineTo(rx55 + 100 * PDF55_PXMM, ry55 + 6);
        g.stroke(); g.fillStyle = "#808080"; g.font = "20px sans-serif"; g.textAlign = "left";
        g.fillText("100 \u043C\u043C", rx55 + 100 * PDF55_PXMM + 10, ry55 + 7);
        pieces2D.forEach((p: any) => {
          let mnx = Infinity, mny = Infinity, mxx = -Infinity, mxy = -Infinity;
          const up9: any = (x: any, y: any) => { if (x < mnx) mnx = x; if (x > mxx) mxx = x; if (y < mny) mny = y; if (y > mxy) mxy = y; };
          (p.outline_2d || []).forEach((v: any) => up9(v[0], v[1]));
          (p.cut_lines || []).forEach((s: any) => { up9(s[0][0], s[0][1]); up9(s[1][0], s[1][1]); });
          (p.fold_lines || []).forEach((s: any) => { up9(s[0][0], s[0][1]); up9(s[1][0], s[1][1]); });
          if (!isFinite(mnx)) { return; }
          if (mxx < ox - 1e-9 || mnx > ox + pi55.w + 1e-9 || mxy < oy - 1e-9 || mny > oy + pi55.h + 1e-9) { return; }
          pdf55DrawPieceWorld(g, p, X, Y, groups);
          // [PDF-D] piece label at top-left of its bbox
          g.fillStyle = "#707070"; g.font = "14px sans-serif"; g.textAlign = "left";
          g.fillText("#" + p.id + (p.part ? " " + p.part : ""), X(mnx), Y(mny) - 4);
        });
        g.fillStyle = "#909090"; g.font = "22px sans-serif"; g.textAlign = "center";
        g.fillText("\u0441\u0442\u0440. " + (k + 1) + "/" + pi55.list.length + "  |  \u043C\u0430\u0441\u0448\u0442\u0430\u0431 " + pi55.mmpu.toFixed(2) + " \u043C\u043C \u043D\u0430 \u0435\u0434\u0438\u043D\u0438\u0446\u0443 \u043C\u043E\u0434\u0435\u043B\u0438" + fillTxt, cnv.width / 2, cnv.height - Math.round(6 * PDF55_PXMM));
        jpgs.push(cnv.toDataURL("image/jpeg", 0.95)); // [PDF-D] quality 0.95
      }
    } else {
      // [PDF-D] fallback: old packing if __pageInfo55 not found
      const pack: any = pdf55PackPieces();
      if (!pack) { alert("PDF: \u043D\u0435\u0442 \u0434\u0435\u0442\u0430\u043B\u0435\u0439"); return; }
      for (let pg = 0; pg < pack.pgs.length; pg++) {
        const cnv: any = document.createElement("canvas");
        cnv.width = Math.round(210 * PDF55_PXMM); cnv.height = Math.round(297 * PDF55_PXMM);
        const g: any = cnv.getContext("2d");
        g.fillStyle = "#ffffff"; g.fillRect(0, 0, cnv.width, cnv.height);
        g.imageSmoothingEnabled = true; g.imageSmoothingQuality = "high";
        pack.pgs[pg].items.forEach((it: any) => {
          pdf55DrawPiece(g, it, (MARG + it.x) * PDF55_PXMM, (MARG + it.y) * PDF55_PXMM, pack.mmPerUnit, groups);
        });
        g.fillStyle = "#909090"; g.font = "22px sans-serif"; g.textAlign = "center";
        g.fillText("\u0441\u0442\u0440. " + (pg + 1) + "/" + pack.pgs.length + "  |  \u043C\u0430\u0441\u0448\u0442\u0430\u0431 " + pack.mmPerUnit.toFixed(2) + " \u043C\u043C \u043D\u0430 \u0435\u0434\u0438\u043D\u0438\u0446\u0443 \u043C\u043E\u0434\u0435\u043B\u0438", cnv.width / 2, cnv.height - Math.round(6 * PDF55_PXMM));
        jpgs.push(cnv.toDataURL("image/jpeg", 0.95));
      }
      console.log("[PDF-D] fallback packing (no __pageInfo55)");
    }
    const r: any = await invoke("export_pdf", { vertices: [], faces: [], islandIds: null, path: PDF55_PATH, pages: jpgs });
    console.log("[PDF-B] " + r);
    alert("PDF \u0441\u043E\u0445\u0440\u0430\u043D\u0451\u043D: " + PDF55_PATH + "\n\u0441\u0442\u0440\u0430\u043D\u0438\u0446: " + jpgs.length);
  } catch (e) { console.error("[PDF-B] \u043E\u0448\u0438\u0431\u043A\u0430: " + e); alert("PDF \u043E\u0448\u0438\u0431\u043A\u0430: " + e); }
}
(window as any).__pdf55export = exportPdfPages55;
if (false) { // [PDF-C] плавающая кнопка отключена — кнопка перенесена в панель
  (window as any).__pdf55wired = true;
  window.addEventListener("keydown", (ev: any) => { if (ev.ctrlKey && (ev.code === "KeyP" || ev.key === "p" || ev.key === "P")) { ev.preventDefault(); exportPdfPages55(); } });
  const b: any = document.createElement("button");
  b.textContent = "PDF текстурный [Ctrl+P]";
  b.setAttribute("style", "position:fixed;top:8px;right:8px;z-index:99999;padding:6px 10px;background:#1e80ff;color:#ffffff;border:none;border-radius:6px;font:13px sans-serif;cursor:pointer;opacity:0.9;");
  b.onclick = () => { exportPdfPages55(); };
  document.body.appendChild(b);
}
// [80-A] раскладка деталей полками (без пересечений): сортировка по высоте, укладка рядами
const layoutPieces78 = (pieces) => {
  if (!pieces || pieces.length < 2) return pieces;
  const boxes = pieces.map(p => {
    let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity;
    const up = (x, y) => {
      if (typeof x !== 'number' || typeof y !== 'number' || !isFinite(x) || !isFinite(y)) return;
      if (x < minX) minX = x;
      if (x > maxX) maxX = x;
      if (y < minY) minY = y;
      if (y > maxY) maxY = y;
    };
    (p.outline_2d || []).forEach(v => up(v[0], v[1]));
    (p.cut_lines || []).forEach(s => { up(s[0][0], s[0][1]); up(s[1][0], s[1][1]); });
    (p.fold_lines || []).forEach(s => { up(s[0][0], s[0][1]); up(s[1][0], s[1][1]); });
    if (!isFinite(minX)) { minX = 0; minY = 0; maxX = 0; maxY = 0; }
    return { p, minX, minY, w: maxX - minX, h: maxY - minY };
  });
  boxes.sort((a, b) => b.h - a.h);
  const gap = boxes[0].h * 0.12 + 1e-9;
  const perRow = Math.ceil(Math.sqrt(boxes.length));
  const shift = (p, dx, dy) => {
    (p.outline_2d || []).forEach(v => { v[0] += dx; v[1] += dy; });
    (p.cut_lines || []).forEach(s => { s[0][0] += dx; s[0][1] += dy; s[1][0] += dx; s[1][1] += dy; });
    (p.fold_lines || []).forEach(s => { s[0][0] += dx; s[0][1] += dy; s[1][0] += dx; s[1][1] += dy; });
    (p.flat_lines || []).forEach((s: any) => { s[0][0] += dx; s[0][1] += dy; s[1][0] += dx; s[1][1] += dy; }); // [FLAT1]
  };
  // [TEX-A] сдвигаем 2D-грани вместе с деталями (текстуры совпадают с раскладкой)
  const idSetT: any = new Map();
  if (islandIds && islandIds.length) { islandIds.forEach((v: any) => { idSetT.set(v, true); }); }
  const pieceKeyOf = (p: any, i: any) => { if (idSetT.has(p.id)) { return p.id; } if (idSetT.has(p.part_id)) { return p.part_id; } if (idSetT.has(i)) { return i; } return null; };
  let texShiftHits: any = 0;
  const shiftFacesOf = (pid: any, dx: any, dy: any) => {
    if (!islandIds || !islandIds.length || !faces2D || !faces2D.length || !vertices2D || !vertices2D.length) { return; }
    const doneV: any = new Map();
    for (let fi = 0; fi < Math.min(islandIds.length, faces2D.length); fi++) {
      if (islandIds[fi] !== pid) { continue; }
      const f: any = faces2D[fi];
      if (!f) { continue; }
      texShiftHits++;
      f.forEach((vi: any) => { if (doneV.has(vi)) { return; } doneV.set(vi, true); const v: any = vertices2D[vi]; if (v) { v[0] += dx; v[1] += dy; } });
    }
  };
  // [PAG-1] постраничная раскладка A4 (WYSIWYG с PDF55): масштаб по крупнейшей детали, страницы 190x277мм, сетка страниц
  let maxW55: any = 0; let maxH55: any = 0;
  boxes.forEach((b: any) => { if (b.w > maxW55) { maxW55 = b.w; } if (b.h > maxH55) { maxH55 = b.h; } });
  { let kf = Infinity, bi = -1; boxes.forEach((b: any, i: number) => { const w = Math.max(b.w, 1e-9), h = Math.max(b.h, 1e-9); const c = Math.max(Math.min(170 / w, 270 / h), Math.min(270 / w, 170 / h)); if (c < kf) { kf = c; bi = i; } }); (window as any).__maxFitK55 = Number.isFinite(kf) ? kf : 0; if (bi >= 0) { const lb: any = boxes[bi]; console.log("[SCALE-LIMIT1] самая крупная деталь #" + bi + ": " + lb.w.toFixed(3) + " x " + lb.h.toFixed(3) + " ед., предел масштаба " + kf.toFixed(2)); } } // [SCALE-FIT1]
  const mmpu55: any = ((window as any).__userScaleMm > 0) ? (window as any).__userScaleMm : (((window as any).__keepView2D && (window as any).__mmpu55prev) ? (window as any).__mmpu55prev : (Math.max(2, Math.min(400, ((window as any).__maxFitK55 || Math.min(170 / maxW55, 270 / maxH55)))))); (window as any).__mmpu55prev = mmpu55; // [SCALE-KEEP1]
  // [PAG-5] аспект-подгонка отключена (давала полосу); аспект области пишется при отрисовке
  // [PAG-8] A4 page layout: sheet 190x277mm (A4 minus printer margins), pieces zone 170x270mm (tab reserve)
  // [PAG-8] zoom knob: __a4Zoom55 in app console (0.5 = half scale, fewer sheets)
  const zoomW55: any = ((window as any).__userScaleMm > 0) ? 1 : Math.max(0.05, Math.min(1, (window as any).__a4Zoom55 || 1)); // [SCALE-USER1]
  const mmpuP8: any = mmpu55 * zoomW55;
  const PAGEW8: any = 190 / mmpuP8, PAGEH8: any = 277 / mmpuP8; // sheet frame, units
  const CW8: any = 170 / mmpuP8, CH8: any = 270 / mmpuP8; // pieces zone, units
  // [PAG-9] compact packing: MaxRects (BSSF) + optional 90-deg rotation; knob __a4Rotate55=false
  // [PAG-9] compact packing: MaxRects (BSSF) + optional 90-deg rotation; knob __a4Rotate55=false
  const gapP8: any = 8 / mmpuP8; // [PAG-9b] gap 8 mm in units (bylo 0.5 UNITA = 72 mm - glavnyy bag)
  const rotOn9: any = (window as any).__a4Rotate55 !== false;
  const pick9 = (rects: any, dw: any, dh: any) => {
    let lb: any = null;
    for (const r of rects) for (let o = 0; o < 2; o++) {
      if (o === 1 && (!rotOn9 || Math.abs(dw - dh) < 1e-9)) continue;
      const w = (o === 0 ? dw : dh) + gapP8, h = (o === 0 ? dh : dw) + gapP8;
      if (w > r.w + 1e-9 || h > r.h + 1e-9) continue;
      const c: any = { x: r.x, y: r.y, w: o ? dh : dw, h: o ? dw : dh, rot: !!o, s0: Math.min(r.w - w, r.h - h), s1: Math.max(r.w - w, r.h - h), ry: r.y, rx: r.x };
      if (!lb || c.s0 < lb.s0 - 1e-9 || (Math.abs(c.s0 - lb.s0) <= 1e-9 && (c.s1 < lb.s1 - 1e-9 || (Math.abs(c.s1 - lb.s1) <= 1e-9 && (c.ry < lb.ry - 1e-9 || (Math.abs(c.ry - lb.ry) <= 1e-9 && c.rx < lb.rx)))))) lb = c;
    }
    return lb;
  };
  const pagesR9: any = [], placeP9: any = [];
  boxes.map((_b: any, i: any) => i).sort((i: any, j: any) => { const a = boxes[i].w * boxes[i].h, b = boxes[j].w * boxes[j].h; return a !== b ? b - a : boxes[j].h - boxes[i].h; }).forEach((bi: any) => {
    const b: any = boxes[bi];
    let best: any = null, pg = -1;
    for (let p = 0; p < pagesR9.length && !best; p++) { const t = pick9(pagesR9[p], b.w, b.h); if (t) { best = t; pg = p; } }
    if (!best) { pagesR9.push([{ x: 0, y: 0, w: CW8 + gapP8, h: CH8 + gapP8 }]); /* [SCALE-GAP1] зазор нужен только между деталями */ pg = pagesR9.length - 1; best = pick9(pagesR9[pg], b.w, b.h); }
    if (!best) best = { x: 0, y: 0, w: b.w, h: b.h, rot: false };
    const hx0 = best.x, hy0 = best.y, hx1 = best.x + best.w + gapP8, hy1 = best.y + best.h + gapP8, keep9: any = [];
    for (const f of pagesR9[pg]) {
      const ix0 = Math.max(f.x, hx0), iy0 = Math.max(f.y, hy0), ix1 = Math.min(f.x + f.w, hx1), iy1 = Math.min(f.y + f.h, hy1);
      if (ix1 <= ix0 + 1e-9 || iy1 <= iy0 + 1e-9) { keep9.push(f); continue; }
      if (hx0 - f.x > 1e-9) keep9.push({ x: f.x, y: f.y, w: hx0 - f.x, h: f.h });
      if (f.x + f.w - hx1 > 1e-9) keep9.push({ x: hx1, y: f.y, w: f.x + f.w - hx1, h: f.h });
      if (hy0 - f.y > 1e-9) keep9.push({ x: f.x, y: f.y, w: f.w, h: hy0 - f.y });
      if (f.y + f.h - hy1 > 1e-9) keep9.push({ x: f.x, y: hy1, w: f.w, h: f.y + f.h - hy1 });
    }
    pagesR9[pg] = keep9.filter((a: any) => !keep9.some((c: any) => c !== a && c.x <= a.x + 1e-9 && c.y <= a.y + 1e-9 && c.x + c.w >= a.x + a.w - 1e-9 && c.y + c.h >= a.y + a.h - 1e-9 && (c.w * c.h > a.w * a.h + 1e-9 || (Math.abs(c.w - a.w) < 1e-9 && Math.abs(c.h - a.h) < 1e-9 && keep9.indexOf(c) < keep9.indexOf(a)))));
    placeP9.push({ bi, page: pg, x: best.x, y: best.y, rot: best.rot });
  });
  const nP8: any = pagesR9.length, colsP8: any = Math.max(1, Math.ceil(Math.sqrt(nP8))), PGAP8: any = Math.max(0.05 * maxW55, 0.5);
  let areaP9 = 0; boxes.forEach((b: any) => { areaP9 += b.w * b.h; });
  const fillP9: any = nP8 > 0 ? Math.round(100 * areaP9 / (nP8 * CW8 * CH8)) : 0;
  // [PAG-9] apply: rotate geometry+texture faces together (UV untouched), then shift to slot
  texShiftHits = 0;
  const rot90cw = (p: any) => { const rp = (t: any) => { const x = t[0], y = t[1]; t[0] = y; t[1] = -x; }; (p.outline_2d || []).forEach(rp); (p.cut_lines || []).forEach((s: any) => { rp(s[0]); rp(s[1]); }); (p.fold_lines || []).forEach((s: any) => { rp(s[0]); rp(s[1]); }); (p.flat_lines || []).forEach((s: any) => { rp(s[0]); rp(s[1]); }); };
  const rotFacesOf = (pid: any) => {
    if (!islandIds || !islandIds.length || !faces2D || !faces2D.length || !vertices2D || !vertices2D.length) return;
    const doneR: any = new Map();
    for (let fi = 0; fi < Math.min(islandIds.length, faces2D.length); fi++) { if (islandIds[fi] !== pid) continue; const f: any = faces2D[fi]; if (!f) continue; f.forEach((vi: any) => { if (doneR.has(vi)) return; doneR.set(vi, true); const v: any = vertices2D[vi]; if (v) { const x = v[0], y = v[1]; v[0] = y; v[1] = -x; } }); }
  };
  const bb9 = (p: any) => { let mnx = Infinity, mny = Infinity, mxx = -Infinity, mxy = -Infinity; const u = (x: any, y: any) => { if (x < mnx) mnx = x; if (x > mxx) mxx = x; if (y < mny) mny = y; if (y > mxy) mxy = y; }; (p.outline_2d || []).forEach((v: any) => u(v[0], v[1])); (p.cut_lines || []).forEach((s: any) => { u(s[0][0], s[0][1]); u(s[1][0], s[1][1]); }); (p.fold_lines || []).forEach((s: any) => { u(s[0][0], s[0][1]); u(s[1][0], s[1][1]); }); return isFinite(mnx) ? [mnx, mny, mxx, mxy] : [0, 0, 0, 0]; };
  const listP8: any = [];
  console.log('[PROF] до STICKY1 (упаковка листов): ' + Math.round(performance.now() - (window as any).__unfoldT055) + ' мс'); const stk: any = (window as any).__stickyPrev; // [STICKY1]
  if ((window as any).__keepView2D && stk && stk.owner && islandIds && islandIds.length) {
    let okAll = true; const info: any[] = [];
    placeP9.forEach((pl: any) => { const b: any = boxes[pl.bi]; const pk = pieceKeyOf(b.p, pl.bi); if (pk === null) { okAll = false; return; } const votes: any = new Map(); let cnt = 0; for (let fi = 0; fi < islandIds.length; fi++) { if (islandIds[fi] !== pk) continue; cnt++; const r = stk.owner.get(fi); if (r !== undefined) votes.set(r, (votes.get(r) || 0) + 1); } let best = -1, bv = 0; votes.forEach((v: any, r: any) => { if (v > bv) { bv = v; best = r; } }); info.push({ pl, cnt, best }); });
    if (okAll) { const claimed: any = new Set(); const occ: any[] = []; const sorted: any[] = info.sort((a: any, b: any) => b.cnt - a.cnt); sorted.forEach((o: any) => { const rec = stk.recs[o.best]; if (!rec || claimed.has(o.best)) return; claimed.add(o.best); o.pl.rot = rec.rot; o.pl.abs = { x: rec.x, y: rec.y }; o.done = true; const bb0: any = boxes[o.pl.bi]; const ww0 = o.pl.rot ? bb0.h : bb0.w, hh0 = o.pl.rot ? bb0.w : bb0.h; occ.push({ x: rec.x, y: rec.y, w: Math.min(rec.w, ww0), h: Math.min(rec.h, hh0) }); }); sorted.forEach((o: any) => { if (o.done) return; const rec = stk.recs[o.best]; const b: any = boxes[o.pl.bi]; const w = o.pl.rot ? b.h : b.w, h = o.pl.rot ? b.w : b.h; const g = gapP8; const par: any = rec ? { x: rec.x, y: rec.y, w: rec.w, h: rec.h } : null; const srcs: any[] = par ? [par].concat(occ) : occ; const cands: any[] = []; srcs.forEach((r: any) => { cands.push({ x: r.x + r.w + g, y: r.y }, { x: r.x - w - g, y: r.y }, { x: r.x, y: r.y + r.h + g }, { x: r.x, y: r.y - h - g }); }); if (par) { const st = Math.max(Math.min(w, h) / 6, g); for (let k = 1; k <= 120; k++) { const rr = k * st; for (let an0 = 0; an0 < 16; an0++) { const an = an0 * Math.PI / 8; cands.push({ x: par.x + rr * Math.cos(an), y: par.y + rr * Math.sin(an) }); } } } const hit = (c: any) => occ.some((r: any) => c.x < r.x + r.w + g * 0.5 && c.x + w + g * 0.5 > r.x && c.y < r.y + r.h + g * 0.5 && c.y + h + g * 0.5 > r.y); const cx0 = par ? par.x + par.w / 2 : 0, cy0 = par ? par.y + par.h / 2 : 0; let bestC: any = null, bd = Infinity; const PWd = PAGEW8 + PGAP8, PHd = PAGEH8 + PGAP8; const pcol = Math.max(0, Math.floor(cx0 / PWd)), prow = Math.max(0, Math.floor(cy0 / PHd)); const fits = (c: any) => { if (c.x < pcol * PWd - 1e-9 || c.y < prow * PHd - 1e-9) return false; return c.x - pcol * PWd + w <= PAGEW8 + 1e-9 && c.y - prow * PHd + h <= PAGEH8 + 1e-9; }; cands.forEach((c: any) => { if (!fits(c) || hit(c)) return; const d = (c.x + w / 2 - cx0) * (c.x + w / 2 - cx0) + (c.y + h / 2 - cy0) * (c.y + h / 2 - cy0); if (d < bd) { bd = d; bestC = c; } }); if (!bestC) { bestC = par ? { x: par.x + par.w * 0.5, y: par.y + par.h * 0.5 } : { x: 0, y: 0 }; } o.pl.abs = { x: bestC.x, y: bestC.y }; occ.push({ x: bestC.x, y: bestC.y, w, h }); }); } // [FREESPOT1]
    console.log('[STICKY1] okAll=' + okAll + ' ' + JSON.stringify(info.map((o: any) => ({ cnt: o.cnt, best: o.best, abs: o.pl.abs, rot: o.pl.rot })))); // [STICKY-LOG1]
    console.log('[PROF] до KEEP-POS1 (после STICKY1): ' + Math.round(performance.now() - (window as any).__unfoldT055) + ' мс'); const prevXY: any = (window as any).__prevFaceXY; (window as any).__prevFaceXY = null; // [KEEP-POS1]
    if (prevXY) {
      const fits: any[] = [];
      info.forEach((o: any) => {
        const b: any = boxes[o.pl.bi]; const pk = pieceKeyOf(b.p, o.pl.bi); if (pk === null) return;
        const P: number[][] = [], Q: number[][] = []; let bad = false;
        for (let fi = 0; fi < Math.min(islandIds.length, faces2D.length) && !bad; fi++) {
          if (islandIds[fi] !== pk) continue;
          const q: any = prevXY.get(fi); const f: any = faces2D[fi];
          if (!q || !f || q.length !== f.length * 2) { bad = true; break; }
          for (let j = 0; j < f.length; j++) { const v: any = vertices2D[f[j]]; if (!v) { bad = true; break; } P.push([v[0], v[1]]); Q.push([q[2 * j], q[2 * j + 1]]); }
        }
        if (bad || !P.length) return;
        let mpx = 0, mpy = 0, mqx = 0, mqy = 0; const n = P.length;
        for (let i = 0; i < n; i++) { mpx += P[i][0]; mpy += P[i][1]; mqx += Q[i][0]; mqy += Q[i][1]; }
        mpx /= n; mpy /= n; mqx /= n; mqy /= n;
        let cc = 0, ss = 0;
        for (let i = 0; i < n; i++) { const px = P[i][0] - mpx, py = P[i][1] - mpy, qx = Q[i][0] - mqx, qy = Q[i][1] - mqy; cc += px * qx + py * qy; ss += px * qy - py * qx; }
        const th = Math.atan2(ss, cc); let cs = Math.cos(th), sn = Math.sin(th);
        const isId = Math.abs(th) < 1e-4, isR = Math.abs(th + Math.PI / 2) < 1e-4;
        if (isId) { cs = 1; sn = 0; } else if (isR) { cs = 0; sn = -1; }
        const tx = mqx - (cs * mpx - sn * mpy), ty = mqy - (sn * mpx + cs * mpy);
        let err = 0; for (let i = 0; i < n; i++) { const ex = cs * P[i][0] - sn * P[i][1] + tx - Q[i][0], ey = sn * P[i][0] + cs * P[i][1] + ty - Q[i][1]; err = Math.max(err, Math.hypot(ex, ey)); }
        if (err > 1e-3) return;
        const bb: any = bb9(b.p); let abs: any, w: number, h: number, rot = false;
        if (isId) { abs = { x: bb[0] + tx, y: bb[1] + ty }; w = bb[2] - bb[0]; h = bb[3] - bb[1]; }
        else if (isR) { abs = { x: bb[1] + tx, y: -bb[2] + ty }; w = bb[3] - bb[1]; h = bb[2] - bb[0]; rot = true; }
        else {
          const RT = (v: any) => { const x = v[0], y = v[1]; v[0] = cs * x - sn * y + tx; v[1] = sn * x + cs * y + ty; };
          (b.p.outline_2d || []).forEach(RT);
          [b.p.cut_lines, b.p.fold_lines, b.p.flat_lines].forEach((ls: any) => (ls || []).forEach((s: any) => { RT(s[0]); RT(s[1]); }));
          const seenV: any = new Set();
          for (let fi = 0; fi < Math.min(islandIds.length, faces2D.length); fi++) { if (islandIds[fi] !== pk) continue; const f: any = faces2D[fi]; if (!f) continue; f.forEach((vi: number) => { if (seenV.has(vi)) return; seenV.add(vi); const v: any = vertices2D[vi]; if (v) RT(v); }); }
          const bb2: any = bb9(b.p); abs = { x: bb2[0], y: bb2[1] }; w = bb2[2] - bb2[0]; h = bb2[3] - bb2[1];
        }
        fits.push({ o, abs, w, h, rot });
      });
      const grp: any = new Map();
      fits.forEach((r: any) => { const k = r.o.best; if (!grp.has(k)) grp.set(k, []); grp.get(k).push(r); });
      grp.forEach((arr: any[]) => { if (arr.length < 2) return; arr.sort((a: any, b: any) => b.o.cnt - a.o.cnt); const A: any = arr[0]; const ax = A.abs.x + A.w / 2, ay = A.abs.y + A.h / 2; for (let i = 1; i < arr.length; i++) { const r: any = arr[i]; const dx = r.abs.x + r.w / 2 - ax, dy = r.abs.y + r.h / 2 - ay; const L = Math.hypot(dx, dy) || 1; const d = Math.max(gapP8 * 2, 0.02); r.abs.x += dx / L * d; r.abs.y += dy / L * d; } });
      fits.forEach((r: any) => { r.o.pl.rot = r.rot; r.o.pl.abs = r.abs; r.o.done = true; });
      console.log('[KEEP-POS1] подогнано ' + fits.length + ' из ' + info.length);
    }
  } // [STICKY1]
  placeP9.forEach((pl: any) => {
    const ox: any = (pl.page % colsP8) * (PAGEW8 + PGAP8), oy: any = Math.floor(pl.page / colsP8) * (PAGEH8 + PGAP8), b: any = boxes[pl.bi];
    if (pl.rot) { rot90cw(b.p); const pk0 = pieceKeyOf(b.p, pl.bi); if (pk0 !== null) rotFacesOf(pk0); }
    const q = bb9(b.p), dx: any = (pl.abs ? pl.abs.x : ox + pl.x) - q[0], dy: any = (pl.abs ? pl.abs.y : oy + pl.y) - q[1];
    shift(b.p, dx, dy);
    const pk = pieceKeyOf(b.p, pl.bi); if (pk !== null) shiftFacesOf(pk, dx, dy);
  });
  { const owner: any = new Map(), recs: any[] = []; if (islandIds && islandIds.length) { placeP9.forEach((pl: any) => { const b: any = boxes[pl.bi]; const pk = pieceKeyOf(b.p, pl.bi); if (pk === null) return; const q = bb9(b.p); const id = recs.length; recs.push({ x: q[0], y: q[1], w: q[2] - q[0], h: q[3] - q[1], rot: !!pl.rot }); for (let fi = 0; fi < islandIds.length; fi++) { if (islandIds[fi] === pk) owner.set(fi, id); } }); } (window as any).__stickyPrev = { owner, recs }; } // [STICKY1]
  for (let k = 0; k < nP8; k++) listP8.push({ x: (k % colsP8) * (PAGEW8 + PGAP8), y: Math.floor(k / colsP8) * (PAGEH8 + PGAP8), no: k + 1 });
  (window as any).__pageInfo55 = { count: nP8, cols: colsP8, rows: Math.ceil(nP8 / colsP8), w: PAGEW8, h: PAGEH8, mmpu: mmpuP8, list: listP8 }; // [PAG-8] sheet frames for draw2D78
  console.log("[PAG-9] \u043B\u0438\u0441\u0442\u043E\u0432 " + nP8 + ", \u0434\u0435\u0442\u0430\u043B\u0435\u0439 " + boxes.length + ", \u0437\u0430\u043F\u043E\u043B\u043D\u0435\u043D\u0438\u0435 " + fillP9 + "%, \u043C\u0430\u0441\u0448\u0442\u0430\u0431 " + mmpuP8.toFixed(2) + " \u043C\u043C/\u044E\u043D\u0438\u0442"); // [PAG-9]
  const rowsT55: any = nP8; const maxXT55: any = colsP8 * (PAGEW8 + PGAP8); const maxYT55: any = Math.ceil(nP8 / colsP8) * (PAGEH8 + PGAP8); // [PAG-8] legacy aliases
  (window as any).__tileInfo55 = { n: boxes.length, pages: nP8, w: PAGEW8, h: PAGEH8, mmpu: mmpuP8, fill: fillP9 }; // [PAG-8] info line data
  console.log("[TEX-A] сдвинутых граней: " + texShiftHits + "/" + (faces2D ? faces2D.length : 0)); // [FIX71B] перенесён из loadTexImages: там texShiftHits вне scope (ReferenceError)
  let cx = 0, cy = 0, rowH = 0, placed = 0; // [PAG-1] переменные старой раскладки (цикл отключён ниже)
  boxes.slice(0, 0).forEach((b: any, bi: any) => { // [PAG-1] старая раскладка полками отключена
    shift(b.p, cx - b.minX, cy - b.minY);
    const pk = pieceKeyOf(b.p, bi); // [TEX-A]
    if (pk !== null) { shiftFacesOf(pk, cx - b.minX, cy - b.minY); }
    cx += b.w + gap;
    if (b.h > rowH) rowH = b.h;
    placed++;
    if (placed % perRow === 0) { cx = 0; cy += rowH + gap; rowH = 0; }
  });
  return pieces;
};

const draw2D78 = () => {
  const canvas = canvas2D.value;
  if (!canvas || !canvas.getContext) return;
  const ctx = canvas.getContext('2d');
  const W = canvas.width, H = canvas.height;
  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.fillStyle = themeMode.value === 'light' ? '#e5e7eb' : '#18181b';
  ctx.fillRect(0, 0, W, H);
  const pieces = pieces2D || [];
  if (!pieces.length) return;

  // [79-A] габариты по реальным полям Rust: outline_2d / cut_lines / fold_lines
  let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity;
  const updB = (x, y) => {
    if (typeof x !== 'number' || typeof y !== 'number' || !isFinite(x) || !isFinite(y)) return;
    if (x < minX) minX = x;
    if (x > maxX) maxX = x;
    if (y < minY) minY = y;
    if (y > maxY) maxY = y;
  };
  pieces.forEach(p => {
    (p.outline_2d || []).forEach(v => updB(v[0], v[1]));
    (p.cut_lines || []).forEach(seg => { updB(seg[0][0], seg[0][1]); updB(seg[1][0], seg[1][1]); });
    (p.fold_lines || []).forEach(seg => { updB(seg[0][0], seg[0][1]); updB(seg[1][0], seg[1][1]); });
  });
  if (!isFinite(minX)) return;

  // вписываем развёртку в канвас, поверх действует зум/панорама пользователя
  const pad = 24;
  const baseScale = Math.min(
    (W - 2 * pad) / Math.max(1e-9, maxX - minX),
    (H - 2 * pad) / Math.max(1e-9, maxY - minY)
  );
  const __fz: any = (window as any).__frozenBase; const baseScaleU = __fz ? __fz.baseScale : baseScale; if (__fz) { minX = __fz.minX; minY = __fz.minY; } (window as any).__lastBase = { baseScale: baseScaleU, minX, minY }; const totalScale = baseScaleU * (view2D.scale || 1); // [FREEZE1]
  const tx = (x) => (x - minX) * totalScale + (view2D.offsetX || 0) + pad;
  const ty = (y) => (y - minY) * totalScale + (view2D.offsetY || 0) + pad;
  xform2D = { minX, minY, totalScale, pad, ox: view2D.offsetX || 0, oy: view2D.offsetY || 0 }; // [HOVER-2D1]

  // заливка деталей белым (читаемость)
  ctx.fillStyle = 'rgba(255,255,255,0.9)';
  pieces.forEach(p => {
    const outline = p.outline_2d || [];
    if (outline.length < 3) return;
    ctx.beginPath();
    ctx.moveTo(tx(outline[0][0]), ty(outline[0][1]));
    for (let i = 1; i < outline.length; i++) ctx.lineTo(tx(outline[i][0]), ty(outline[i][1]));
    ctx.closePath();
    ctx.fill();
  });

  // [TEX-A] текстурный слой (под линиями реза/сгибов)
  if (texLayer && texLayer.canvas && texLayer.drawn > 0) {
    ctx.drawImage(texLayer.canvas, tx(texLayer.minX), ty(texLayer.minY), texLayer.w * totalScale, texLayer.h * totalScale);
  }
  // [VIEW-FLAGS1] Острова / Сетка
  if (showIslands2D.value) { ctx.save(); (pieces || []).forEach((p: any, idx: number) => { const o: any = p.outline_2d || []; if (o.length < 3) return; ctx.beginPath(); ctx.moveTo(tx(o[0][0]), ty(o[0][1])); for (let i = 1; i < o.length; i++) ctx.lineTo(tx(o[i][0]), ty(o[i][1])); ctx.closePath(); ctx.fillStyle = 'hsla(' + ((idx * 47) % 360) + ', 70%, 55%, 0.28)'; ctx.fill(); }); ctx.restore(); }
  if (showWireframe2D.value && faces2D && vertices2D) { ctx.save(); ctx.strokeStyle = 'rgba(60,60,60,0.45)'; ctx.lineWidth = 0.6; ctx.beginPath(); for (let fi = 0; fi < faces2D.length; fi++) { const f: any = faces2D[fi]; if (!f || f.length < 3) continue; for (let k = 0; k < f.length; k++) { const a: any = vertices2D[f[k]], b: any = vertices2D[f[(k + 1) % f.length]]; if (!a || !b) continue; ctx.moveTo(tx(a[0]), ty(a[1])); ctx.lineTo(tx(b[0]), ty(b[1])); } } ctx.stroke(); ctx.restore(); }
  // [SEL-PIECE1] подсветка всей выбранной детали на 2D-развёртке
  if (selectedPieceId2D !== null && islandIds && faces2D && vertices2D) {
    ctx.save();
    ctx.beginPath();
    for (let fi = 0; fi < Math.min(islandIds.length, faces2D.length); fi++) {
      if (islandIds[fi] !== selectedPieceId2D) continue;
      const f: any = faces2D[fi]; if (!f || f.length < 3) continue;
      const va: any = vertices2D[f[0]], vb: any = vertices2D[f[1]], vc: any = vertices2D[f[2]];
      if (!va || !vb || !vc) continue;
      ctx.moveTo(tx(va[0]), ty(va[1]));
      ctx.lineTo(tx(vb[0]), ty(vb[1]));
      ctx.lineTo(tx(vc[0]), ty(vc[1]));
      ctx.closePath();
    }
    ctx.fillStyle = 'rgba(0, 170, 255, 0.28)';
    ctx.fill();
    const selPiece = (pieces || []).find((p: any, idx: number) => p.id === selectedPieceId2D || p.part_id === selectedPieceId2D || idx === selectedPieceId2D);
    const ol = selPiece?.outline_2d || [];
    if (ol.length >= 3) {
      ctx.beginPath();
      ctx.moveTo(tx(ol[0][0]), ty(ol[0][1]));
      for (let k = 1; k < ol.length; k++) ctx.lineTo(tx(ol[k][0]), ty(ol[k][1]));
      ctx.closePath();
      ctx.strokeStyle = '#0088ff';
      ctx.lineWidth = 2.4;
      ctx.stroke();
    }
    ctx.restore();
  }
  // [HOVER-2D1] подсветка полигона под курсором (в стиле [HOVER-3D1])
  if (hoveredFace2D >= 0 && faces2D && faces2D[hoveredFace2D] && vertices2D) {
    const hf: any = faces2D[hoveredFace2D];
    const va: any = vertices2D[hf[0]], vb: any = vertices2D[hf[1]], vc: any = vertices2D[hf[2]];
    if (va && vb && vc) {
      ctx.save();
      ctx.beginPath();
      ctx.moveTo(tx(va[0]), ty(va[1]));
      ctx.lineTo(tx(vb[0]), ty(vb[1]));
      ctx.lineTo(tx(vc[0]), ty(vc[1]));
      ctx.closePath();
      ctx.fillStyle = 'rgba(255, 176, 32, 0.55)';
      ctx.fill();
      ctx.strokeStyle = '#ff8c00';
      ctx.lineWidth = 1.6;
      ctx.stroke();
      ctx.restore();
    }
  }
  // [CUT-PAIR1] подсветка реза под курсором и его парной стороны (одинаковый cut_edge_id)
  if (hoveredCutId2D >= 0) { ctx.save(); ctx.strokeStyle = '#ff00ff'; ctx.fillStyle = '#ff00ff'; ctx.lineWidth = 4; ctx.lineCap = 'round'; const runs: any[] = []; ctx.beginPath(); (pieces || []).forEach((p: any) => { const ids: any = p.cut_edge_ids || []; let cur: any = null; (p.cut_lines || []).forEach((s: any, i: number) => { if (ids[i] === hoveredCutId2D) { ctx.moveTo(tx(s[0][0]), ty(s[0][1])); ctx.lineTo(tx(s[1][0]), ty(s[1][1])); if (!cur || cur.last !== i - 1) { cur = { sx: 0, sy: 0, n: 0, last: i }; runs.push(cur); } cur.sx += tx((s[0][0] + s[1][0]) / 2); cur.sy += ty((s[0][1] + s[1][1]) / 2); cur.n++; cur.last = i; } }); }); ctx.stroke();
    if (runs.length >= 2) { const a: any = runs[0], b: any = runs[1]; const ax = a.sx / a.n, ay = a.sy / a.n, bx = b.sx / b.n, by = b.sy / b.n; const ang = Math.atan2(by - ay, bx - ax); const head = (x: number, y: number, th: number) => { ctx.beginPath(); ctx.moveTo(x, y); ctx.lineTo(x - 14 * Math.cos(th - 0.4), y - 14 * Math.sin(th - 0.4)); ctx.lineTo(x - 14 * Math.cos(th + 0.4), y - 14 * Math.sin(th + 0.4)); ctx.closePath(); ctx.fill(); }; ctx.lineWidth = 2; ctx.setLineDash([8, 5]); ctx.beginPath(); ctx.moveTo(ax, ay); ctx.lineTo(bx, by); ctx.stroke(); ctx.setLineDash([]); head(bx, by, ang); head(ax, ay, ang + Math.PI); }
    ctx.restore(); } // [CUT-PAIR2] стрелка между парными сторонами реза
  { const w: any = window; const ps: any[] = pieces || []; const sig = ps.length + ":" + ps.reduce((s: number, p: any) => s + (p.flat_lines ? p.flat_lines.length : -1000), 0); if (w.__flatDbg !== sig) { w.__flatDbg = sig; console.log("[FLAT-DBG] pieces", ps.length, "flat_lines", ps.map((p: any) => (p.flat_lines ? p.flat_lines.length : "нет")), "flat_ids", ps.map((p: any) => (p.flat_edge_ids ? p.flat_edge_ids.length : "нет")), "fold", ps.map((p: any) => (p.fold_lines ? p.fold_lines.length : 0))); } } // [FLAT-DBG]
{ const w: any = window; const ps: any[] = pieces || []; const sig = ps.length + ":" + ps.reduce((s: number, p: any) => s + (p.flat_lines ? p.flat_lines.length : -1000), 0); if (w.__flatDbg !== sig) { w.__flatDbg = sig; console.log("[FLAT-DBG] pieces", ps.length, "flat_lines", ps.map((p: any) => (p.flat_lines ? p.flat_lines.length : "нет")), "flat_ids", ps.map((p: any) => (p.flat_edge_ids ? p.flat_edge_ids.length : "нет")), "fold", ps.map((p: any) => (p.fold_lines ? p.fold_lines.length : 0))); } } // [FLAT-DBG]
{ const w: any = window; const ps: any[] = pieces || []; const sig2 = ps.length + ':' + ps.reduce((s: number, p: any) => s + (p.flat_lines ? p.flat_lines.length : 0) + (p.fold_lines ? p.fold_lines.length : 0), 0); if (w.__ghostSig !== sig2) { w.__ghostSig = sig2; const rep: any[] = []; ps.forEach((p: any, pi: number) => { const o: any = p.outline_2d || []; if (o.length < 3) return; let a = Infinity, b = Infinity, c = -Infinity, d = -Infinity; o.forEach((v: any) => { if (v[0] < a) a = v[0]; if (v[0] > c) c = v[0]; if (v[1] < b) b = v[1]; if (v[1] > d) d = v[1]; }); const m = 0.02 * Math.max(c - a, d - b) + 1e-6; let out = 0, tot = 0; [p.fold_lines, p.flat_lines, p.cut_lines].forEach((ls: any) => (ls || []).forEach((s: any) => { tot++; [s[0], s[1]].forEach((q: any) => { if (q[0] < a - m || q[0] > c + m || q[1] < b - m || q[1] > d + m) out++; }); })); if (out > 0) rep.push({ pi, out, tot, id: p.id }); }); console.log('[GHOST-DBG] деталей с линиями вне контура:', rep.length, JSON.stringify(rep.slice(0, 20))); } }
  if (hoveredFoldId2D >= 0) { ctx.save(); ctx.strokeStyle = '#ff8c00'; ctx.lineWidth = 4; ctx.lineCap = 'round'; const hv: any = (window as any).__hov2 || { mx: 0, my: 0 }; let bs: any = null, bdd = Infinity, nm = 0; (pieces || []).forEach((p: any) => { [[p.fold_edge_ids, p.fold_lines], [p.flat_edge_ids, p.flat_lines]].forEach(([ids0, ln0]: any) => { const ids: any = ids0 || []; (ln0 || []).forEach((s: any, i: number) => { if (ids[i] !== hoveredFoldId2D) return; nm++; const x0 = tx(s[0][0]), y0 = ty(s[0][1]), x1 = tx(s[1][0]), y1 = ty(s[1][1]); const dx = x1 - x0, dy = y1 - y0; const l2 = dx * dx + dy * dy; let u = l2 > 0 ? ((hv.mx - x0) * dx + (hv.my - y0) * dy) / l2 : 0; u = Math.max(0, Math.min(1, u)); const d = Math.hypot(x0 + u * dx - hv.mx, y0 + u * dy - hv.my); if (d < bdd) { bdd = d; bs = [x0, y0, x1, y1]; } }); }); }); if (nm > 1 && (window as any).__dupLog !== hoveredFoldId2D) { (window as any).__dupLog = hoveredFoldId2D; console.log('[FOLD-DUP] id', hoveredFoldId2D, 'сегментов', nm); } if (bs && bdd < 14) { ctx.beginPath(); ctx.moveTo(bs[0], bs[1]); ctx.lineTo(bs[2], bs[3]); ctx.stroke(); } ctx.restore(); } // [EDIT-MODE2]
  // [PAG-2] рамки страниц A4 + номера страниц (постраничный вид)
  { const wasMs55: any = (window as any).__unfoldMs55; if ((window as any).__unfoldT055 > 0 && !wasMs55) { (window as any).__unfoldMs55 = Math.round(performance.now() - (window as any).__unfoldT055); console.log("[SPD-2] развёртка: " + ((window as any).__unfoldMs55 / 1000).toFixed(1) + " с"); } } // [SPD-1]+[FIX72]
  (window as any).__viewAspect55 = ctx.canvas.width / Math.max(1, ctx.canvas.height); // [PAG-4] аспект области 2D для раскладки
  { const ti55: any = (window as any).__tileInfo55; if (ti55) { ctx.fillStyle = "#707070"; ctx.font = "12px sans-serif"; ctx.fillText("\u0434\u0435\u0442\u0430\u043B\u0435\u0439 " + ti55.n + " | \u043B\u0438\u0441\u0442\u043E\u0432 A4 " + ti55.pages + " | \u043B\u0438\u0441\u0442 190x277 \u043C\u043C | " + ti55.mmpu.toFixed(1) + " \u043C\u043C/\u044E\u043D\u0438\u0442", 12, H - 12); } }
  // [PAG-8b] A4 sheet frames from pi55.list in world coords (same tx/ty as pieces)
  {
    const pf55: any = (window as any).__pageInfo55;
    if (pf55 && pf55.list && pf55.list.length) {
      ctx.save();
      ctx.strokeStyle = "#c0c0c0"; ctx.lineWidth = 1; ctx.setLineDash([8, 6]);
      ctx.font = "11px sans-serif";
      pf55.list.forEach((pg: any) => {
        const x0: any = tx(pg.x), y0: any = ty(pg.y), x1: any = tx(pg.x + pf55.w), y1: any = ty(pg.y + pf55.h);
        ctx.fillStyle = "rgba(255,255,255,0.05)";
        ctx.fillRect(x0, y0, x1 - x0, y1 - y0);
        ctx.strokeRect(x0, y0, x1 - x0, y1 - y0);
      });
              pageZoomBtns = [];
        pf55.list.forEach((pg: any) => {
          const x0: any = tx(pg.x), y0: any = ty(pg.y), x1: any = tx(pg.x + pf55.w);
          ctx.fillStyle = themeMode.value === 'light' ? '#52525b' : '#a1a1aa';
          ctx.fillText("стр. " + pg.no + " / " + pf55.count, x0 + 6, y0 + 15);
          const bw = 22, bh = 20, bx = x1 - bw - 4, by = y0 + 4;
          if (x1 - x0 > 46) {
            pageZoomBtns.push({ no: pg.no, x: bx, y: by, w: bw, h: bh, pg, pw: pf55.w, ph: pf55.h });
            const isHov = hoveredPageBtn === pg.no || zoomedPageNo === pg.no;
            ctx.save(); ctx.setLineDash([]);
            ctx.fillStyle = isHov ? '#0e639c' : (themeMode.value === 'light' ? 'rgba(255,255,255,0.92)' : 'rgba(39,39,42,0.9)');
            ctx.strokeStyle = isHov ? '#38bdf8' : '#71717a'; ctx.lineWidth = 1;
            ctx.beginPath(); ctx.roundRect(bx, by, bw, bh, 4); ctx.fill(); ctx.stroke();
            ctx.fillStyle = isHov ? '#ffffff' : (themeMode.value === 'light' ? '#18181b' : '#e4e4e7');
            ctx.font = 'bold 12px sans-serif';
            ctx.fillText(zoomedPageNo === pg.no ? '⊟' : '⛶', bx + 5, by + 14);
            ctx.restore();
          }
        });
      ctx.restore();
    }
  }
  const pi55: any = (window as any).__pageInfo55;
  if (false) { // [PAG-8b] legacy frame drawer disabled (own grid, mismatched pieces)
    ctx.strokeStyle = "#c0c0c0"; ctx.lineWidth = 1; ctx.setLineDash([8, 6]);
    for (let k55 = 0; k55 < pi55.count; k55++) {
      const cc55: any = (k55 >= (pi55.lastRow || 0) * pi55.cols) ? ((pi55.cols - (pi55.lastLen || pi55.cols)) / 2) : 0;
      const gx55: any = ((k55 % pi55.cols) + cc55) * (196 / pi55.mmpu) - 10 / pi55.mmpu; // [PAG-4] центрирование последнего ряда
      const gy55: any = Math.floor(k55 / pi55.cols) * (283 / pi55.mmpu) - 10 / pi55.mmpu;
      ctx.strokeRect(tx(gx55), ty(gy55), (210 / pi55.mmpu) * totalScale, (297 / pi55.mmpu) * totalScale);
      ctx.fillStyle = "#a0a0a0"; ctx.font = "11px sans-serif";
      ctx.fillText("стр. " + (k55 + 1) + "/" + pi55.count + " | масштаб " + pi55.mmpu.toFixed(1) + " мм/юнит" + ((window as any).__unfoldMs55 ? " | развёртка " + ((window as any).__unfoldMs55 / 1000).toFixed(1) + "с" : ""), tx(gx55) + 6, ty(gy55) + 14); // [SPD-1]
    }
    ctx.setLineDash([]);
  }
  // [82-A] резы по частям: каждая часть своим цветом (внутри части - один путь)
  const PART_COLORS = ['#e02020', '#e08a20', '#20a020', '#a020c0', '#20c0a0', '#c02080', '#806020', '#2050c0', '#c05020', '#508030'];
  const partColorOf = (pid) => {
    const ids = [];
    const seen = {};
    pieces.forEach(p => { const k = p.part_id || 0; if (!seen[k]) { seen[k] = true; ids.push(k); } });
    ids.sort((a, b) => a - b);
    const idx = ids.indexOf(pid);
    return PART_COLORS[(idx < 0 ? 0 : idx) % PART_COLORS.length];
  };
  ctx.lineWidth = 1.4;
  ctx.setLineDash([]);
  ctx.lineJoin = 'round';
  ctx.lineCap = 'round';
  const byPart = {};
  pieces.forEach(p => {
    const k = p.part_id || 0;
    if (!byPart[k]) byPart[k] = [];
    (p.cut_lines || []).forEach(seg => byPart[k].push(seg));
  });
  Object.keys(byPart).forEach(k => {
    ctx.strokeStyle = partColorOf(Number(k));
    ctx.beginPath();
    byPart[k].forEach(seg => {
      ctx.moveTo(tx(seg[0][0]), ty(seg[0][1]));
      ctx.lineTo(tx(seg[1][0]), ty(seg[1][1]));
    });
    ctx.stroke();
  });

  // сгибы — синим пунктиром
  ctx.strokeStyle = '#2060e0';
  ctx.lineWidth = 1.1;
  ctx.setLineDash([6, 4]);
  ctx.beginPath();
  pieces.forEach(p => {
    (p.fold_lines || []).forEach(seg => {
      ctx.moveTo(tx(seg[0][0]), ty(seg[0][1]));
      ctx.lineTo(tx(seg[1][0]), ty(seg[1][1]));
    });
  });
  ctx.stroke();
  ctx.setLineDash([]);

  // номер детали в центре её габарита
  ctx.fillStyle = '#909090';
  ctx.font = '11px sans-serif';
  pieces.forEach(p => {
    const outline = p.outline_2d || [];
    if (!outline.length) return;
    let sx = 0, sy = 0;
    outline.forEach(v => { sx += v[0]; sy += v[1]; });
    ctx.fillText('#' + p.id + ' ' + (p.part || ''), tx(sx / outline.length), ty(sy / outline.length));
  });
};

// [79-A] draw2D теперь рисует по реальным полям Rust (pieces: outline_2d/cut_lines/fold_lines).
const draw2D = () => { draw2D78(); };

const draw2D_legacy_unused = () => {
  const canvas = canvas2D.value;
  if (!canvas || !canvas.getContext) return;
  const ctx = canvas.getContext('2d');
  const width = canvas.width;
  const height = canvas.height;

  ctx.clearRect(0, 0, width, height);
  ctx.fillStyle = '#f0f0f0';
  ctx.fillRect(0, 0, width, height);

  if (!unfoldData.value) {
    ctx.fillStyle = 'red';
    ctx.font = '16px Arial';
    ctx.fillText('Ошибка: нет данных от Rust (unfoldData пуст).', 20, 30);
    return;
  }

  let res = unfoldData.value;
  if (typeof res === 'string') {
    try {
      res = JSON.parse(res);
    } catch (e) {
      ctx.fillStyle = 'red';
      ctx.font = '16px Arial';
      ctx.fillText('Ошибка: unfoldData is string but not JSON. Смотреть консоль.', 20, 30);
      console.error('Failed to parse JSON string in draw2D:', e, res);
      return;
    }
  }

  let minX = Infinity, maxX = -Infinity, minY = Infinity, maxY = -Infinity;
  const points = [];

  if (res.pieces && res.pieces.length > 0) {
    res.pieces.forEach(p => {
      if (p.outline && p.outline.points) {
        p.outline.points.forEach(pt => points.push(pt));
      }
    });
  } else if (res.vertices_2d && res.faces) {
    res.vertices_2d.forEach(v => points.push({ x: v[0], y: v[1] }));
  } else {
    ctx.fillStyle = 'red';
    ctx.font = '16px Arial';
    ctx.fillText('Ошибка: в объекте ответа нет pieces или vertices_2d/faces.', 20, 30);
    console.error('Некорректный ответ Rust (нет данных для отрисовки):', res);
    return;
  }

  points.forEach(p => {
    minX = Math.min(minX, p.x);
    maxX = Math.max(maxX, p.x);
    minY = Math.min(minY, p.y);
    maxY = Math.max(maxY, p.y);
  });

  if (minX === Infinity || maxX === -Infinity || minY === Infinity || maxY === -Infinity) {
    ctx.fillStyle = 'red';
    ctx.font = '16px Arial';
    ctx.fillText('Ошибка: Не удалось вычислить границы 2D-проекции.', 20, 30);
    return;
  }

  const padding = 50;
  const meshWidth = maxX - minX;
  const meshHeight = maxY - minY;
  const scaleX = (width - padding * 2) / meshWidth;
  const scaleY = (height - padding * 2) / meshHeight;
  // FIX40: зум/пан через view2D
  const fitScale = Math.min(scaleX, scaleY);
  if (!view2D.autoFitDone) { view2D.scale = 1; view2D.offsetX = 0; view2D.offsetY = 0; view2D.autoFitDone = true; }
  const scale = fitScale * view2D.scale;
  
  const fitOffsetX = (width - meshWidth * fitScale) / 2 - minX * fitScale;
  const offsetX = fitOffsetX * view2D.scale + view2D.offsetX;
  const fitOffsetY = (height - meshHeight * fitScale) / 2 - minY * fitScale;
  const offsetY = fitOffsetY * view2D.scale + view2D.offsetY;

  const tx = (x) => x * scale + offsetX;
  const ty = (y) => y * scale + offsetY;

  if (res.pieces && res.pieces.length > 0) {
    res.pieces.forEach((piece) => {
      if (piece.outline && piece.outline.points.length > 2) {
        ctx.beginPath();
        const p0 = piece.outline.points[0];
        ctx.moveTo(tx(p0.x), ty(p0.y));
        for (let i = 1; i < piece.outline.points.length; i++) {
          const p = piece.outline.points[i];
          ctx.lineTo(tx(p.x), ty(p.y));
        }
        ctx.closePath();
        
        ctx.fillStyle = 'rgba(255, 255, 255, 0.9)';
        ctx.fill();
        
        ctx.strokeStyle = '#000000';
        ctx.lineWidth = 2;
        ctx.setLineDash([]);
        ctx.stroke();
      }

      if (piece.folds && piece.folds.length > 0) {
        ctx.strokeStyle = '#ff0000';
        ctx.lineWidth = 1.5;
        ctx.setLineDash([6, 4]); 
        ctx.beginPath();
        
        piece.folds.forEach(fold => {
          if (fold.start && fold.end) {
            ctx.moveTo(tx(fold.start.x), ty(fold.start.y));
            ctx.lineTo(tx(fold.end.x), ty(fold.end.y));
          } else if (fold.points && fold.points.length === 2) {
            ctx.moveTo(tx(fold.points[0].x), ty(fold.points[0].y));
            ctx.lineTo(tx(fold.points[1].x), ty(fold.points[1].y));
          }
        });
        
        ctx.stroke();
        ctx.setLineDash([]); 
      }
    });
  } else if (res.vertices_2d && res.faces) {
    ctx.strokeStyle = '#0055ff';
    ctx.lineWidth = 1;
    ctx.setLineDash([]);
    
    res.faces.forEach(face => {
      ctx.beginPath();
      face.forEach((idx, i) => {
        const v = res.vertices_2d[idx];
        if (v) {
          if (i === 0) ctx.moveTo(tx(v[0]), ty(v[1]));
          else ctx.lineTo(tx(v[0]), ty(v[1]));
        }
      });
      ctx.closePath();
      ctx.stroke();
    });
  }
  
  ctx.setLineDash([]);
};;;;;;;;;;;;;;

const callOrchestrator = async () => {
  if (!objData.value) return;
  isAiThinking.value = true;
  aiError.value = ''; aiResult.value = 'Запрос к AI Orchestrator (localhost:3000/api/analyze)...';

  try {
    const meshStats = 'Vertices: ' + lastMetrics.vertex_count + ', Faces: ' + lastMetrics.face_count + ', Islands: ' + lastMetrics.islands + ', Area: ' + lastMetrics.total_area;
    const userPrompt = "Analyze this papercraft unfolding. Why does it have " + lastMetrics.islands + " islands? How to optimize for paper crafting?";

    const response = await fetch('http://127.0.0.1:3000/api/analyze', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ mesh_stats: meshStats, user_prompt: userPrompt })
    });

    if (!response.ok) throw new Error('HTTP error! status: ' + response.status);
    const data = await response.json();

    if (data.ai_advice) {
      aiResult.value = data.ai_advice;
    } else if (data.error) {
      aiError.value = data.error;
    } else {
      aiResult.value = JSON.stringify(data, null, 2);
    }
  } catch (e: any) {
    aiError.value = 'Ошибка подключения:\n' + e.toString() + '\n\nУбедитесь, что запущен AI Orchestrator.';
    aiResult.value = '';
  } finally {
    isAiThinking.value = false;
  }
};


const handleExport = async () => {
  try {
    console.log('[Export] pieces2D:', pieces2D.length, 'vertices2D:', vertices2D.length, 'faces2D:', faces2D.length);
    if (pieces2D.length === 0 && (vertices2D.length === 0 || faces2D.length === 0)) {
      alert('Нет данных развёртки для экспорта.');
      return;
    }
    console.log('[Export] sample vertices2D[0..2]:', vertices2D.slice(0,3));
    console.log('[Export] sample faces2D[0..2]:', faces2D.slice(0,3));
    // FIX42: если системный диалог save() недоступен (нет плагина/прав) — пишем в фиксированный путь
    let filePath: string | null = null;
    try {
      filePath = await save({
        filters: [{ name: 'PDF', extensions: ['pdf'] }],
        defaultPath: 'unfold.pdf'
      });
    } catch (eDialog) {
      console.error('[Export] save() недоступен, пишу в фиксированный путь:', eDialog);
      filePath = 'G:\\Dev\\pepakura-next\\assets\\models\\unfold.pdf';
    }
    if (!filePath) { console.log('[Export] отменено пользователем'); return; }
    if (pieces2D.length > 0) {
      console.log('[Export] export_pieces_pdf, pieces:', pieces2D.length);
      const res78 = await invoke<string>('export_pieces_pdf', { pieces: pieces2D, path: filePath });
      console.log('[Export] invoke result:', res78);
      alert('[EXP78] ' + String(res78));
    } else {
      console.log('[Export] export_pdf_cmd fallback, vertices:', vertices2D.length);
      const res44 = await invoke<string>('export_pdf_cmd', {
        vertices: vertices2D,
        faces: faces2D,
        islandIds: islandIds,
        path: filePath
      });
      console.log('[Export] invoke result:', res44);
      alert('[EXP44] ' + String(res44));
    }
  } catch (e) {
    console.error('[Export] invoke error:', e);
    alert('Ошибка экспорта: ' + e);
  }
};

//
// === PATCH: интерактивность 2D canvas, добавлено PowerShell ===
onMounted(() => {
  // [DND-WHEEL2] Нативный Tauri + HTML5 drag&drop .obj файлов
  if (!(window as any).__pepaDndInit) {
    (window as any).__pepaDndInit = true;
    const handleDroppedPaths = async (paths: string[]) => {
      if (!paths || !paths.length) return;
      const objFile = paths.find((p: string) => p.toLowerCase().endsWith('.obj')) || paths[0];
      if (viewMode.value === '2d') await setViewMode('split');
      await loadObjFromPath(objFile);
    };
    // [DND-DIAG5] Нативный drag&drop Tauri с диагностикой в нижнюю панель
    let lastDropKey = '';
    const onNativeDnd = async (event: any) => {
      const t = event?.payload?.type;
      if (t === 'enter' || t === 'over') { isDraggingObj3D.value = true; }
      else if (t === 'leave') { isDraggingObj3D.value = false; }
      else if (t === 'drop') {
        isDraggingObj3D.value = false;
        bottomOpen.value = true;
        const paths: string[] = event?.payload?.paths || [];
        rustResult.value = '[DND] drop paths: ' + JSON.stringify(paths);
        const key = paths.join('|');
        if (!key || key === lastDropKey) return;
        lastDropKey = key;
        setTimeout(() => { lastDropKey = ''; }, 500);
        await handleDroppedPaths(paths);
      }
    };
    getCurrentWebview().onDragDropEvent(onNativeDnd).catch((e) => { bottomOpen.value = true; rustResult.value = 'DND webview err: ' + String(e); });
    getCurrentWindow().onDragDropEvent(onNativeDnd).catch((e) => { bottomOpen.value = true; rustResult.value = 'DND window err: ' + String(e); });
    window.addEventListener('dragover', (e: DragEvent) => {
      e.preventDefault();
      if (e.dataTransfer) e.dataTransfer.dropEffect = 'copy';
      isDraggingObj3D.value = true;
    }, true);
    window.addEventListener('dragleave', (e: DragEvent) => {
      if (!e.relatedTarget) isDraggingObj3D.value = false;
    }, true);
    // [DND-FIX3] HTML5 drop: поддержка .obj + сопутствующих .mtl и текстур
    window.addEventListener('drop', async (e: DragEvent) => {
      e.preventDefault();
      e.stopPropagation();
      isDraggingObj3D.value = false;
      const files = Array.from(e.dataTransfer?.files || []);
      if (!files.length) return;
      const objF = files.find(f => f.name.toLowerCase().endsWith('.obj'));
      if (!objF) { rustResult.value = 'Перетащите файл .obj (получено: ' + files.map(f => f.name).join(', ') + ')'; return; }
      const anyPath = (objF as any).path;
      if (anyPath) { await handleDroppedPaths([anyPath]); return; }
      if (viewMode.value === '2d') await setViewMode('split');
      objData.value = ''; mtlData.value = null; textureMap.value = {};
      const text = await objF.text();
      objData.value = text;
      const mtlF = files.find(f => f.name.toLowerCase().endsWith('.mtl'));
      if (mtlF) {
        const mtlText = await mtlF.text();
        mtlData.value = mtlText;
        const imgFiles = files.filter(f => /\.(png|jpe?g|webp|bmp)$/i.test(f.name));
        const byName: Record<string, File> = {};
        for (const im of imgFiles) byName[im.name.toLowerCase()] = im;
        let curMtl: string | null = null;
        for (const raw of mtlText.split(/\r?\n/)) {
          const ln = raw.trim();
          const mNew = ln.match(/^newmtl\s+(.+)/i);
          if (mNew) { curMtl = mNew[1].trim(); continue; }
          const mMap = ln.match(/^map_Kd\s+(.+)/i);
          if (mMap && curMtl) {
            const base = mMap[1].trim().split(/[\\/]/).pop()?.toLowerCase() || '';
            const fImg = byName[base];
            if (fImg) {
              const buf = await fImg.arrayBuffer();
              const mime = fImg.type || (base.endsWith('.jpg') || base.endsWith('.jpeg') ? 'image/jpeg' : 'image/png');
              textureMap.value[curMtl] = 'data:' + mime + ';base64,' + arrayBufferToBase64(buf);
            }
          }
        }
      }
      rustResult.value = 'Загружен (D&D): ' + objF.name + ' (' + text.length + ' симв.)';
    }, true);
  }
  const canvas = canvas2D?.value;
  if (!canvas) return;
  // FIX40: размер битмапа = размеру элемента (иначе рисуем в 300x150 и растягиваем)
  const resize2D = () => {
    const rect = canvas.getBoundingClientRect();
    canvas.width = Math.max(1, Math.floor(rect.width));
    canvas.height = Math.max(1, Math.floor(rect.height));
    draw2D();
  };
  resize2D();
  if (!(canvas as any).__fix40r) { (canvas as any).__fix40r = true; window.addEventListener('resize', resize2D); } // FIX41

  const undoSeam = () => { if ((window as any).__seamBusy) return; const u: any = seamUndoStack.pop(); if (!u) return; if (u.t) { undoPiece2D(u); return; } const rs = (x: any) => { if (x.f) seamForceCutIds.add(x.eid); else seamForceCutIds.delete(x.eid); if (x.n) seamNeverCutIds.add(x.eid); else seamNeverCutIds.delete(x.eid); }; rs(u); if (u.g !== undefined) { while (seamUndoStack.length) { const top: any = seamUndoStack[seamUndoStack.length - 1]; if (top.t || top.g !== u.g) break; seamUndoStack.pop(); rs(top); } } console.log('[SEAM-UNDO1]', u.eid, 'force=', seamForceCutIds.size, 'never=', seamNeverCutIds.size, 'осталось', seamUndoStack.length); (window as any).__seamBusy = true; try { snapFaceXY2D(); } catch (e) { } (window as any).__frozenBase = (window as any).__lastBase || null; (window as any).__keepView2D = true; doUnfold().finally(() => { (window as any).__keepView2D = false; (window as any).__seamBusy = false; }); }; window.addEventListener('keydown', (e: any) => { const tg = document.activeElement?.tagName; if (tg === 'INPUT' || tg === 'TEXTAREA') return; if ((e.ctrlKey || e.metaKey) && !e.shiftKey && (e.key === 'z' || e.key === 'Z' || e.key === '\u044f' || e.key === '\u042f')) { e.preventDefault(); undoSeam(); } }); // [UNDO1]
let moveMode2D = false; let selPiece2D: any = null; let pieceDrag2D: any = null; // [PANEL1]
const pieceKeyFor2D = (p: any, i: number, ids: Set<any>): any => { if (ids.has(p.id)) return p.id; if (ids.has(p.part_id)) return p.part_id; if (ids.has(i)) return i; return null; }; // [PANEL1]
const pieceAtFace2D = (fi: number): any => { if (fi < 0 || !islandIds || fi >= islandIds.length) return null; const pk = islandIds[fi]; const ids = new Set<any>(islandIds as any); const ps: any[] = (pieces2D as any) || []; for (let i = 0; i < ps.length; i++) { if (pieceKeyFor2D(ps[i], i, ids) === pk) return { p: ps[i], pk }; } return null; }; // [PANEL1]
const pieceVerts2D = (pk: any): number[] => { const out: number[] = []; const seen = new Set<number>(); const n = Math.min(islandIds.length, faces2D.length); for (let fi = 0; fi < n; fi++) { if (islandIds[fi] !== pk) continue; const f: any = faces2D[fi]; if (!f) continue; f.forEach((vi: number) => { if (!seen.has(vi)) { seen.add(vi); out.push(vi); } }); } return out; }; // [PANEL1]
const mapPiece2D = (p: any, vs: number[], fn: (v: number[]) => void) => { (p.outline_2d || []).forEach((v: any) => fn(v)); [p.cut_lines, p.fold_lines, p.flat_lines].forEach((ls: any) => (ls || []).forEach((s: any) => { fn(s[0]); fn(s[1]); })); vs.forEach((vi: number) => { const v: any = vertices2D[vi]; if (v) fn(v); }); }; // [PANEL1]
const pieceBox2D = (p: any): number[] => { let mnx = Infinity, mny = Infinity, mxx = -Infinity, mxy = -Infinity; const u = (x: number, y: number) => { if (x < mnx) mnx = x; if (x > mxx) mxx = x; if (y < mny) mny = y; if (y > mxy) mxy = y; }; (p.outline_2d || []).forEach((v: any) => u(v[0], v[1])); (p.cut_lines || []).forEach((s: any) => { u(s[0][0], s[0][1]); u(s[1][0], s[1][1]); }); (p.fold_lines || []).forEach((s: any) => { u(s[0][0], s[0][1]); u(s[1][0], s[1][1]); }); return isFinite(mnx) ? [mnx, mny, mxx, mxy] : [0, 0, 0, 0]; }; // [PANEL1]
const stickyRec2D = (pk: any): any => { const stk: any = (window as any).__stickyPrev; if (!stk || !stk.owner) return null; const n = Math.min(islandIds.length, faces2D.length); for (let fi = 0; fi < n; fi++) { if (islandIds[fi] === pk) { const rid = stk.owner.get(fi); return rid === undefined ? null : (stk.recs[rid] || null); } } return null; }; // [PANEL1]
const syncSticky2D = (p: any, pk: any) => { const r: any = stickyRec2D(pk); if (!r) return; const q = pieceBox2D(p); r.x = q[0]; r.y = q[1]; r.w = q[2] - q[0]; r.h = q[3] - q[1]; }; // [PANEL1]
const clampToPage2D = (p: any, pk: any) => { const pi: any = (window as any).__pageInfo55; if (!pi || !pi.list || !pi.list.length) return; const q = pieceBox2D(p); const cx = (q[0] + q[2]) / 2, cy = (q[1] + q[3]) / 2; let best: any = null, bd = Infinity; pi.list.forEach((pg: any) => { const ddx = Math.max(pg.x - cx, 0, cx - (pg.x + pi.w)), ddy = Math.max(pg.y - cy, 0, cy - (pg.y + pi.h)); const d = ddx * ddx + ddy * ddy; if (d < bd) { bd = d; best = pg; } }); if (!best) return; const w = q[2] - q[0], h = q[3] - q[1]; const nx = w >= pi.w ? best.x : Math.min(Math.max(q[0], best.x), best.x + pi.w - w); const ny = h >= pi.h ? best.y : Math.min(Math.max(q[1], best.y), best.y + pi.h - h); const dx = nx - q[0], dy = ny - q[1]; if (Math.abs(dx) < 1e-12 && Math.abs(dy) < 1e-12) return; mapPiece2D(p, pieceVerts2D(pk), (v: number[]) => { v[0] += dx; v[1] += dy; }); }; // [PANEL1]
const rotatePiece2D = (p: any, pk: any) => { if (!(window as any).__noUndoPush) { const q0 = pieceBox2D(p); seamUndoStack.push({ t: 'rot', fi: faceOfPiece2D(pk), x: q0[0], y: q0[1] }); } const rec: any = stickyRec2D(pk); const cw = !(rec && rec.rot); const q = pieceBox2D(p); const cx = (q[0] + q[2]) / 2, cy = (q[1] + q[3]) / 2; mapPiece2D(p, pieceVerts2D(pk), (v: number[]) => { const x = v[0] - cx, y = v[1] - cy; if (cw) { v[0] = cx + y; v[1] = cy - x; } else { v[0] = cx - y; v[1] = cy + x; } }); clampToPage2D(p, pk); syncSticky2D(p, pk); const r2: any = stickyRec2D(pk); if (r2) r2.rot = cw; buildTexLayer(); draw2D(); }; // [PANEL1]
const snapFaceXY2D = () => { const m = new Map<number, number[]>(); const n = faces2D ? faces2D.length : 0; for (let fi = 0; fi < n; fi++) { const f: any = faces2D[fi]; if (!f || f.length < 3) continue; const arr: number[] = []; let ok = true; for (let j = 0; j < f.length; j++) { const v: any = vertices2D[f[j]]; if (!v) { ok = false; break; } arr.push(v[0], v[1]); } if (ok) m.set(fi, arr); } (window as any).__prevFaceXY = m; }; // [KEEP-POS1]
const faceOfPiece2D = (pk: any): number => { const n = Math.min(islandIds.length, faces2D.length); for (let fi = 0; fi < n; fi++) { if (islandIds[fi] === pk) return fi; } return -1; }; // [UNDO2]
const undoPiece2D = (u: any) => { const hit = pieceAtFace2D(u.fi); if (!hit) return; if (u.t === 'rot') { (window as any).__noUndoPush = true; try { rotatePiece2D(hit.p, hit.pk); } finally { (window as any).__noUndoPush = false; } } const q = pieceBox2D(hit.p); const dx = u.x - q[0], dy = u.y - q[1]; mapPiece2D(hit.p, pieceVerts2D(hit.pk), (v: number[]) => { v[0] += dx; v[1] += dy; }); syncSticky2D(hit.p, hit.pk); buildTexLayer(); draw2D(); console.log('[UNDO2]', u.t, 'осталось', seamUndoStack.length); }; // [UNDO2]
canvas.addEventListener('mousedown', (e: any) => { if (!moveMode2D || e.button !== 0) return; const rect = canvas.getBoundingClientRect(); const hit = pieceAtFace2D(pickFace2D(e.clientX - rect.left, e.clientY - rect.top)); if (!hit) return; selPiece2D = hit; texLayer = null; pieceDrag2D = { p: hit.p, pk: hit.pk, vs: pieceVerts2D(hit.pk), q0: pieceBox2D(hit.p), lx: e.clientX, ly: e.clientY }; e.stopImmediatePropagation(); e.preventDefault(); canvas.style.cursor = 'move'; }, true); // [PANEL1]
window.addEventListener('mousemove', (e: any) => { const d: any = pieceDrag2D; const xf: any = xform2D; if (!d || !xf) return; const dx = (e.clientX - d.lx) / xf.totalScale, dy = (e.clientY - d.ly) / xf.totalScale; d.lx = e.clientX; d.ly = e.clientY; mapPiece2D(d.p, d.vs, (v: number[]) => { v[0] += dx; v[1] += dy; }); draw2D(); }); // [PANEL1]
window.addEventListener('mouseup', () => { const d: any = pieceDrag2D; if (!d) return; pieceDrag2D = null; clampToPage2D(d.p, d.pk); syncSticky2D(d.p, d.pk); { const q1 = pieceBox2D(d.p); if (Math.abs(q1[0] - d.q0[0]) > 1e-9 || Math.abs(q1[1] - d.q0[1]) > 1e-9) seamUndoStack.push({ t: 'move', fi: faceOfPiece2D(d.pk), x: d.q0[0], y: d.q0[1] }); } buildTexLayer(); draw2D(); canvas.style.cursor = moveMode2D ? 'move' : 'grab'; }); // [PANEL1]
canvas.addEventListener('contextmenu', (e: any) => { e.preventDefault(); if (!moveMode2D) return; const rect = canvas.getBoundingClientRect(); const hit = pieceAtFace2D(pickFace2D(e.clientX - rect.left, e.clientY - rect.top)); if (!hit) return; selPiece2D = hit; rotatePiece2D(hit.p, hit.pk); }); // [PANEL1]
const syncUi2D = () => { if (editMode2D && moveMode2D) moveMode2D = false; if (selPiece2D && !((pieces2D as any[]) || []).includes(selPiece2D.p)) selPiece2D = null; const cur = editMode2D ? 'cut' : (moveMode2D ? 'move' : 'view'); tool2DUi.value = cur; undoCount2D.value = seamUndoStack.length; hasSel2D.value = !!selPiece2D; toolHint2D.value = cur === 'cut' ? 'Клик по сгибу или плоскому ребру разрезает деталь, клик по шву склеивает.' : (cur === 'move' ? 'Тяните деталь левой кнопкой, правый клик поворачивает на 90\u00B0.' : 'Клик выбирает деталь, перетаскивание двигает вид.'); }; // [PANEL2]
uiActions2D.setTool = (t: string) => { editMode2D = t === 'cut'; moveMode2D = t === 'move'; hoveredFace2D = -1; hoveredFaceSync.value = -1; hoveredCutId2D = -1; hoveredFoldId2D = -1; canvas.style.cursor = moveMode2D ? 'move' : (editMode2D ? 'crosshair' : 'grab'); syncUi2D(); draw2D(); }; // [PANEL2]
    // [CUT3D1] рез/склейка ребра, выбранного в 3D-виде
        // [CUT3D3] очередь рёбер из 3D, индикатор пересчёта
    const q3D: number[][] = []; let poll3D: any = null;
    const setBusy3D = (v: boolean) => { busy3D.value = v; document.body.style.cursor = v ? 'progress' : ''; };
    const apply3D = (batches: number[][]) => {
      const cutNow = new Set<number>();
      ((pieces2D as any[]) || []).forEach((p: any) => { (p.cut_edge_ids || []).forEach((x: number) => cutNow.add(x)); });
      let n = 0;
      batches.forEach((b: number[]) => {
        const ids = Array.from(new Set(b)).filter((x: number) => typeof x === 'number' && x >= 0);
        if (!ids.length) return;
        const join = cutNow.has(ids[0]); const gid3D = (((window as any).__grp3D || 0) + 1); (window as any).__grp3D = gid3D;
        ids.forEach((eid: number) => {
          seamUndoStack.push({ g: gid3D, eid, f: seamForceCutIds.has(eid), n: seamNeverCutIds.has(eid) });
          if (join) { seamNeverCutIds.add(eid); seamForceCutIds.delete(eid); cutNow.delete(eid); } else { seamForceCutIds.add(eid); seamNeverCutIds.delete(eid); cutNow.add(eid); }
          n++;
        });
        console.log('[CUT3D3]', join ? 'join' : 'cut', ids.length, 'рёбер, первое', ids[0], 'force=', seamForceCutIds.size, 'never=', seamNeverCutIds.size);
      });
      if (!n) { if (!q3D.length) setBusy3D(false); return; }
      try { syncUi2D(); } catch (e) { }
      (window as any).__seamBusy = true; try { snapFaceXY2D(); } catch (e) { } (window as any).__frozenBase = (window as any).__lastBase || null; (window as any).__keepView2D = true;
      doUnfold().finally(() => { (window as any).__keepView2D = false; (window as any).__seamBusy = false; if (q3D.length) flush3D(); else setBusy3D(false); });
    };
    const flush3D = () => {
      if (!q3D.length) return;
      if ((window as any).__seamBusy) { if (!poll3D) poll3D = setInterval(() => { if (!(window as any).__seamBusy) { clearInterval(poll3D); poll3D = null; flush3D(); } }, 120); return; }
      apply3D(q3D.splice(0));
    };
        // [CUT3D4] накопление резов (pending) и применение кнопкой / автопаузой
    let autoTimer3D: any = null; let poll4D: any = null;
    const cutSetNow3D = () => { const st = new Set<number>(); ((pieces2D as any[]) || []).forEach((p: any) => { (p.cut_edge_ids || []).forEach((x: number) => st.add(x)); }); return st; };
    const applyPending3D = () => {
      if (autoTimer3D) { clearTimeout(autoTimer3D); autoTimer3D = null; }
      if (!pendCut3D.value.length && !pendJoin3D.value.length) return;
      if ((window as any).__seamBusy) { if (!poll4D) poll4D = setInterval(() => { if (!(window as any).__seamBusy) { clearInterval(poll4D); poll4D = null; applyPending3D(); } }, 150); return; }
      const cuts: number[] = pendCut3D.value.slice(); const joins: number[] = pendJoin3D.value.slice();
      pendCut3D.value = []; pendJoin3D.value = [];
      const gid = (((window as any).__grp3D || 0) + 1); (window as any).__grp3D = gid;
      cuts.forEach((eid: number) => { seamUndoStack.push({ g: gid, eid, f: seamForceCutIds.has(eid), n: seamNeverCutIds.has(eid) }); seamForceCutIds.add(eid); seamNeverCutIds.delete(eid); });
      joins.forEach((eid: number) => { seamUndoStack.push({ g: gid, eid, f: seamForceCutIds.has(eid), n: seamNeverCutIds.has(eid) }); seamNeverCutIds.add(eid); seamForceCutIds.delete(eid); });
      console.log('[CUT3D4] применено: резов', cuts.length, 'склеек', joins.length, 'force=', seamForceCutIds.size, 'never=', seamNeverCutIds.size);
      setBusy3D(true);
      try { syncUi2D(); } catch (e) { }
      (window as any).__seamBusy = true; try { snapFaceXY2D(); } catch (e) { } (window as any).__frozenBase = (window as any).__lastBase || null; (window as any).__keepView2D = true;
      doUnfold().finally(() => { (window as any).__keepView2D = false; (window as any).__seamBusy = false; setBusy3D(false); });
    };
    const scheduleAuto3D = () => {
      if (autoTimer3D) { clearTimeout(autoTimer3D); autoTimer3D = null; }
      if (autoApply3D.value && (pendCut3D.value.length || pendJoin3D.value.length)) autoTimer3D = setTimeout(() => { autoTimer3D = null; applyPending3D(); }, 2500);
    };
    window.addEventListener('pepa-apply3d', () => { applyPending3D(); });
    window.addEventListener('pepa-sched3d', () => { scheduleAuto3D(); });
    window.addEventListener('keydown', (e: any) => {
      const tg = document.activeElement?.tagName; if (tg === 'INPUT' || tg === 'TEXTAREA') return;
      if (tool2DUi.value === 'cut' && e.key === 'Enter') { e.preventDefault(); applyPending3D(); }
    });
    window.addEventListener('pepa-edge3d', (ev: any) => {
      const ids0 = ev && ev.detail ? ev.detail.eids : null;
      if (!Array.isArray(ids0) || !ids0.length) return;
      const ids: number[] = Array.from(new Set<number>(ids0.filter((x: any) => typeof x === 'number' && x >= 0)));
      if (!ids.length) return;
      let pc: number[] = pendCut3D.value.slice(); let pj: number[] = pendJoin3D.value.slice();
      if (pc.includes(ids[0]) || pj.includes(ids[0])) {
        const del = new Set<number>(ids); pc = pc.filter((x: number) => !del.has(x)); pj = pj.filter((x: number) => !del.has(x));
      } else {
        const now = cutSetNow3D(); const join = now.has(ids[0]);
        const use: number[] = ids.filter((x: number) => join ? now.has(x) : !now.has(x));
        const us = new Set<number>(use);
        if (join) { pc = pc.filter((x: number) => !us.has(x)); use.forEach((x: number) => { if (!pj.includes(x)) pj.push(x); }); }
        else { pj = pj.filter((x: number) => !us.has(x)); use.forEach((x: number) => { if (!pc.includes(x)) pc.push(x); }); }
      }
      pendCut3D.value = pc; pendJoin3D.value = pj;
      scheduleAuto3D();
    });    window.addEventListener('pepa-edge3d-old2', (ev: any) => {
      const ids = ev && ev.detail ? ev.detail.eids : null;
      if (!Array.isArray(ids) || !ids.length) return;
      q3D.push(ids); setBusy3D(true); flush3D();
    });    window.addEventListener('pepa-edge3d-old', (ev: any) => {
      const eid = ev && ev.detail ? ev.detail.eid : -1;
      if (typeof eid !== 'number' || eid < 0) return;
      if ((window as any).__seamBusy) return;
      let isCut = false;
      ((pieces2D as any[]) || []).forEach((p: any) => { if ((p.cut_edge_ids || []).includes(eid)) isCut = true; });
      seamUndoStack.push({ eid, f: seamForceCutIds.has(eid), n: seamNeverCutIds.has(eid) });
      if (isCut) { seamNeverCutIds.add(eid); seamForceCutIds.delete(eid); } else { seamForceCutIds.add(eid); seamNeverCutIds.delete(eid); }
      console.log('[CUT3D1]', isCut ? 'join' : 'cut', eid, 'force=', seamForceCutIds.size, 'never=', seamNeverCutIds.size);
      try { syncUi2D(); } catch (e) { }
      (window as any).__seamBusy = true; try { snapFaceXY2D(); } catch (e) { } (window as any).__frozenBase = (window as any).__lastBase || null; (window as any).__keepView2D = true; doUnfold().finally(() => { (window as any).__keepView2D = false; (window as any).__seamBusy = false; });
    });
uiActions2D.undo = () => { undoSeam(); }; uiActions2D.draw = () => { draw2D(); }; // [PANEL2]
uiActions2D.rotate = () => { if (selPiece2D) rotatePiece2D(selPiece2D.p, selPiece2D.pk); }; // [PANEL2]
if (!(canvas as any).__ui2D) { (canvas as any).__ui2D = true; setInterval(syncUi2D, 300); syncUi2D(); } // [PANEL2]
canvas.addEventListener('mousedown', (e) => {
    if (e.button === 0) downPos2D = { x: e.clientX, y: e.clientY };
    view2D.isDragging = true;
    view2D.lastX = e.clientX;
    view2D.lastY = e.clientY;
    canvas.style.cursor = 'grabbing';
  });
    const hitPageBtn = (mx: number, my: number) => pageZoomBtns.find(b => mx >= b.x && mx <= b.x + b.w && my >= b.y && my <= b.y + b.h);
  canvas.addEventListener('mouseup', (e) => {
    if (e.button === 0 && Math.hypot(e.clientX - downPos2D.x, e.clientY - downPos2D.y) <= 4) {
      const rect = canvas.getBoundingClientRect();
      const mx = e.clientX - rect.left, my = e.clientY - rect.top;
      const pb = hitPageBtn(mx, my);
      if (pb) { zoomToPageA4(pb.pg, pb.pw, pb.ph); return; }
      if (editMode2D) { // [SEAM-EDIT1] Shift+клик: рез -> сгиб (Join), сгиб -> рез (Disjoin)
        const xf: any = xform2D;
        if (xf && pieces2D) {
          const wx = (mx - xf.ox - xf.pad) / xf.totalScale + xf.minX;
          const wy = (my - xf.oy - xf.pad) / xf.totalScale + xf.minY;
          let best = 6 / xf.totalScale; let kind = ''; let eid = -1;
          (pieces2D || []).forEach((p: any) => {
            const srcs: any[] = [[p.cut_lines, p.cut_edge_ids, 'cut'], [p.fold_lines, p.fold_edge_ids, 'fold'], [p.flat_lines, p.flat_edge_ids, 'fold']];
            srcs.forEach((sr: any) => {
              const lines: any = sr[0] || [], ids: any = sr[1] || [];
              lines.forEach((s: any, i: number) => {
                if (ids[i] === undefined) return;
                const dx = s[1][0] - s[0][0], dy = s[1][1] - s[0][1]; const l2 = dx * dx + dy * dy;
                let u = l2 > 0 ? ((wx - s[0][0]) * dx + (wy - s[0][1]) * dy) / l2 : 0; u = Math.max(0, Math.min(1, u));
                const d = Math.hypot(s[0][0] + u * dx - wx, s[0][1] + u * dy - wy);
                if (d < best) { best = d; kind = sr[2]; eid = ids[i]; }
              });
            });
          });
          if (eid >= 0) {
            seamUndoStack.push({ eid, f: seamForceCutIds.has(eid), n: seamNeverCutIds.has(eid) }); if (kind === 'cut') { seamNeverCutIds.add(eid); seamForceCutIds.delete(eid); } else { seamForceCutIds.add(eid); seamNeverCutIds.delete(eid); }
            console.log('[SEAM-EDIT1]', kind, eid, 'force=', seamForceCutIds.size, 'never=', seamNeverCutIds.size);
            if ((window as any).__seamBusy) { return; } (window as any).__seamBusy = true; try { snapFaceXY2D(); } catch (e) { } (window as any).__frozenBase = (window as any).__lastBase || null; (window as any).__keepView2D = true; doUnfold().finally(() => { (window as any).__keepView2D = false; (window as any).__seamBusy = false; }); // [FREESPOT1]
            return;
          }
        }
      }
      const hit = pickFace2D(mx, my);
      if (!editMode2D) selectPieceByFace(hit);
    }
  });

  window.addEventListener('mousemove', (e) => {
    if (!view2D.isDragging) return;
    view2D.offsetX += e.clientX - view2D.lastX;
    view2D.offsetY += e.clientY - view2D.lastY;
    view2D.lastX = e.clientX;
    view2D.lastY = e.clientY;
    draw2D();
  });

  window.addEventListener('mouseup', () => {
    view2D.isDragging = false;
    canvas.style.cursor = 'grab';
  });

  // [HOVER-2D1] поиск треугольника faces2D под курсором мыши
  const pickFace2D = (mx: number, my: number): number => {
    if (!xform2D || !faces2D || !faces2D.length || !vertices2D || !vertices2D.length) return -1;
    const wx = (mx - xform2D.ox - xform2D.pad) / xform2D.totalScale + xform2D.minX;
    const wy = (my - xform2D.oy - xform2D.pad) / xform2D.totalScale + xform2D.minY;
    for (let fi = faces2D.length - 1; fi >= 0; fi--) {
      const f: any = faces2D[fi]; if (!f || f.length < 3) continue;
      const a: any = vertices2D[f[0]], b: any = vertices2D[f[1]], c: any = vertices2D[f[2]];
      if (!a || !b || !c) continue;
      const d1 = (wx - b[0]) * (a[1] - b[1]) - (a[0] - b[0]) * (wy - b[1]);
      const d2 = (wx - c[0]) * (b[1] - c[1]) - (b[0] - c[0]) * (wy - c[1]);
      const d3 = (wx - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (wy - a[1]);
      if (!((d1 < 0 || d2 < 0 || d3 < 0) && (d1 > 0 || d2 > 0 || d3 > 0))) return fi;
    }
    return -1;
  };
    canvas.addEventListener('mousemove', (e) => {
    if (view2D.isDragging) return;
    const rect = canvas.getBoundingClientRect();
    const mx = e.clientX - rect.left, my = e.clientY - rect.top;
    const pb = hitPageBtn(mx, my);
    (window as any).__hov2 = { mx, my }; const pNo = pb ? pb.no : -1;
    if (pNo !== hoveredPageBtn) { hoveredPageBtn = pNo; canvas.style.cursor = pNo >= 0 ? 'pointer' : 'grab'; draw2D(); }
    if (pNo >= 0) return;
    const hit = ((e.shiftKey || editMode2D) ? -1 : pickFace2D(mx, my));
    let cutId = -1; // [CUT-PAIR1]
    { const xf: any = xform2D; if (xf && pieces2D) { const wx = (mx - xf.ox - xf.pad) / xf.totalScale + xf.minX; const wy = (my - xf.oy - xf.pad) / xf.totalScale + xf.minY; let best = 6 / xf.totalScale; (pieces2D || []).forEach((p: any) => { const ids: any = p.cut_edge_ids || []; (p.cut_lines || []).forEach((s: any, i: number) => { if (ids[i] === undefined) return; const dx = s[1][0] - s[0][0], dy = s[1][1] - s[0][1]; const l2 = dx * dx + dy * dy; let u = l2 > 0 ? ((wx - s[0][0]) * dx + (wy - s[0][1]) * dy) / l2 : 0; u = Math.max(0, Math.min(1, u)); const d = Math.hypot(s[0][0] + u * dx - wx, s[0][1] + u * dy - wy); if (d < best) { best = d; cutId = ids[i]; } }); }); } }
    if (cutId !== hoveredCutId2D) { hoveredCutId2D = cutId; draw2D(); }
    let foldId = -1; // [EDIT-MODE1]
    if (editMode2D) { const xf2: any = xform2D; if (xf2 && pieces2D) { const wx2 = (mx - xf2.ox - xf2.pad) / xf2.totalScale + xf2.minX; const wy2 = (my - xf2.oy - xf2.pad) / xf2.totalScale + xf2.minY; let best2 = 6 / xf2.totalScale; (pieces2D || []).forEach((p: any) => { [[p.fold_edge_ids, p.fold_lines], [p.flat_edge_ids, p.flat_lines]].forEach(([ids0, ln0]: any) => { const ids: any = ids0 || []; (ln0 || []).forEach((s: any, i: number) => { if (ids[i] === undefined) return; const dx = s[1][0] - s[0][0], dy = s[1][1] - s[0][1]; const l2 = dx * dx + dy * dy; let u = l2 > 0 ? ((wx2 - s[0][0]) * dx + (wy2 - s[0][1]) * dy) / l2 : 0; u = Math.max(0, Math.min(1, u)); const d = Math.hypot(s[0][0] + u * dx - wx2, s[0][1] + u * dy - wy2); if (d < best2) { best2 = d; foldId = ids[i]; } }); }); }); } }
    if (foldId !== hoveredFoldId2D) { hoveredFoldId2D = foldId; draw2D(); }
    if (hit !== hoveredFace2D) { hoveredFace2D = hit; hoveredFaceSync.value = hit; canvas.style.cursor = hit >= 0 ? 'pointer' : 'grab'; draw2D(); }
  });
  window.addEventListener('keydown', (e) => { if (e.key === 'Tab' && document.activeElement?.tagName !== 'INPUT') { e.preventDefault(); drawerOpen.value = !drawerOpen.value; } });
  window.addEventListener('keydown', (e: any) => { const tg = document.activeElement?.tagName; if (tg === 'INPUT' || tg === 'TEXTAREA') return; const k = String(e.key || ''); const toggle = (k === 'e' || k === 'E' || k === '\u0443' || k === '\u0423'); if (!toggle && !(k === 'Escape' && editMode2D)) return; editMode2D = toggle ? !editMode2D : false; hoveredFace2D = -1; hoveredFaceSync.value = -1; hoveredCutId2D = -1; hoveredFoldId2D = -1; canvas.style.cursor = editMode2D ? 'crosshair' : 'grab'; draw2D(); }); // [EDIT-MODE1] E - переключатель просмотр/редактирование

  draw2D();
});
// === END PATCH ===
;
// ===================== [TAB-F] PDF-экспорт: клапаны 5 мм + номера пар + текстуры + упаковка =====================
// [SFC-FIX1] Код TAB-F находится внутри основного блока скрипта.
// Старый экспорт не трогает: перехватывает клики по кнопкам с "PDF" в надписи (capture-фаза).
;(function () {
  const W: any = window as any;
  if (W.__tabF55) { console.log('[TAB-F] уже установлен, повторная вставка пропущена'); return; }
  W.__tabF55 = true;

  const TABF = { PXMM: 8, PAGEW: 210, PAGEH: 297, ZX: 12, ZY: 12, ZW: 186, ZH: 270, TAB: 5.0, GAP: 3.0 };

  const hyp2 = (dx: number, dy: number) => Math.sqrt(dx * dx + dy * dy);
  const key2 = (p: any) => Math.round(p[0] * 1e5) + ',' + Math.round(p[1] * 1e5);
  const clamp1 = (x: number) => Math.max(-1, Math.min(1, x));

  // аффинное преобразование: Source-треугольник -> Target-треугольник
  function aff(T: any, S: any): any {
    const det = (S[1][0] - S[0][0]) * (S[2][1] - S[0][1]) - (S[2][0] - S[0][0]) * (S[1][1] - S[0][1]);
    if (Math.abs(det) < 1e-12) return null;
    const a = ((T[1][0] - T[0][0]) * (S[2][1] - S[0][1]) - (T[2][0] - T[0][0]) * (S[1][1] - S[0][1])) / det;
    const c = ((T[2][0] - T[0][0]) * (S[1][0] - S[0][0]) - (T[1][0] - T[0][0]) * (S[2][0] - S[0][0])) / det;
    const b = ((T[1][1] - T[0][1]) * (S[2][1] - S[0][1]) - (T[2][1] - T[0][1]) * (S[1][1] - S[0][1])) / det;
    const d = ((T[2][1] - T[0][1]) * (S[1][0] - S[0][0]) - (T[1][1] - T[0][1]) * (S[2][0] - S[0][0])) / det;
    return [a, b, c, d, T[0][0] - a * S[0][0] - c * S[0][1], T[0][1] - b * S[0][0] - d * S[0][1]];
  }

  // парсер OBJ: v / vt / usemtl / f (квады веером в треугольники)
  function parseObj(text: string): any {
    const verts: any[] = []; const uvs: any[] = []; const faces: any[] = [];
    let curMat: any = null;
    const lines = String(text || '').split(/\r?\n/);
    for (const raw of lines) {
      const L = raw.trim(); if (!L || L.charAt(0) === '#') continue;
      const t = L.split(/\s+/);
      if (t[0] === 'v' && t.length >= 4) verts.push([parseFloat(t[1]), parseFloat(t[2]), parseFloat(t[3])]);
      else if (t[0] === 'vt' && t.length >= 3) uvs.push([parseFloat(t[1]), parseFloat(t[2])]);
      else if (t[0] === 'usemtl' && t.length >= 2) curMat = t.slice(1).join(' ');
      else if (t[0] === 'f' && t.length >= 4) {
        const vi: any[] = []; const vti: any[] = []; let bad = false;
        for (let i = 1; i < t.length; i++) {
          const parts = t[i].split('/');
          const a = parseInt(parts[0], 10);
          if (!isFinite(a) || a === 0) { bad = true; break; }
          vi.push(a > 0 ? a - 1 : verts.length + a);
          const u = parseInt(parts[1] || '0', 10);
          vti.push(u > 0 ? u - 1 : (u < 0 ? uvs.length + u : -1));
        }
        if (bad || vi.length < 3) continue;
        for (let i = 1; i + 1 < vi.length; i++) faces.push({ vi: [vi[0], vi[i], vi[i + 1]], vti: [vti[0], vti[i], vti[i + 1]], mat: curMat });
      }
    }
    return { verts, uvs, faces };
  }

  // загрузка картинки: прямой URL -> convertFileSrc -> readBinaryFile (base64)
  async function loadTexFlex(url0: string): Promise<any> {
    const tries: string[] = [String(url0)];
    try {
      if (/^[a-zA-Z]:\\/.test(url0) || url0.indexOf('\\\\') === 0) {
        try { const m: any = await import('@tauri-apps/api/core'); tries.push(m.convertFileSrc(url0)); } catch (e) {} // [TAB-F2] Tauri v2
        try {
          const fs: any = await import('@tauri-apps/plugin-fs');
          const bytes: Uint8Array = await fs.readFile(url0); // [TAB-F2] Tauri v2
          let bin = '';
          for (let i = 0; i < bytes.length; i += 0x8000) bin += String.fromCharCode.apply(null, Array.from(bytes.subarray(i, i + 0x8000)) as any);
          tries.push('data:image/png;base64,' + btoa(bin));
        } catch (e) {}
      }
    } catch (e) {}
    for (const u of tries) {
      const img = await new Promise<any>((res) => { const im = new Image(); im.onload = () => res(im); im.onerror = () => res(null); im.src = u; });
      if (img) return img;
    }
    return null;
  }

  // упаковка MaxRects (полки не нужны): резерв = bbox + GAP, вырезы из свободных прямоугольников
  function packPieces(items: any[]): any {
    const pages: any[] = [[{ x: 0, y: 0, w: TABF.ZW, h: TABF.ZH }]];
    const placed: any[] = [];
    for (const it of items) {
      let pg = -1, best: any = null, bestScore = Infinity;
      for (let p = 0; p < pages.length && pg < 0; p++) {
        for (const r of pages[p]) {
          for (const rot of [false, true]) {
            const w = (rot ? it.h : it.w) + TABF.GAP, h = (rot ? it.w : it.h) + TABF.GAP;
            if (w > r.w + 1e-9 || h > r.h + 1e-9) continue;
            const score = Math.min(r.w - w, r.h - h);
            if (score < bestScore) { bestScore = score; best = { x: r.x, y: r.y, w: rot ? it.h : it.w, h: rot ? it.w : it.h, rot }; pg = p; }
          }
        }
      }
      if (!best) { pages.push([{ x: 0, y: 0, w: TABF.ZW, h: TABF.ZH }]); pg = pages.length - 1; best = { x: 0, y: 0, w: it.w, h: it.h, rot: false }; }
      const fx0 = best.x, fy0 = best.y, fx1 = best.x + best.w + TABF.GAP, fy1 = best.y + best.h + TABF.GAP;
      const out: any[] = [];
      for (const r of pages[pg]) {
        const ix0 = Math.max(r.x, fx0), iy0 = Math.max(r.y, fy0), ix1 = Math.min(r.x + r.w, fx1), iy1 = Math.min(r.y + r.h, fy1);
        if (ix1 <= ix0 + 1e-9 || iy1 <= iy0 + 1e-9) { out.push(r); continue; }
        if (r.y < fy0 - 1e-9) out.push({ x: r.x, y: r.y, w: r.w, h: fy0 - r.y });
        if (r.y + r.h > fy1 + 1e-9) out.push({ x: r.x, y: fy1, w: r.w, h: r.y + r.h - fy1 });
        if (r.x < fx0 - 1e-9) out.push({ x: r.x, y: Math.max(r.y, fy0), w: fx0 - r.x, h: Math.min(r.y + r.h, fy1) - Math.max(r.y, fy0) });
        if (r.x + r.w > fx1 + 1e-9) out.push({ x: fx1, y: Math.max(r.y, fy0), w: r.x + r.w - fx1, h: Math.min(r.y + r.h, fy1) - Math.max(r.y, fy0) });
      }
      pages[pg] = out;
      placed.push({ page: pg, x: best.x, y: best.y, rot: best.rot, w: it.w, h: it.h, g: it.g });
    }
    return { pages, placed };
  }

  // главный экспорт
  async function tabFExport(): Promise<void> {
    try {
      const UD: any = (typeof unfoldData !== 'undefined' && unfoldData && (unfoldData as any).value) ? (unfoldData as any).value : null;
      const P2D: any[] = (typeof pieces2D !== 'undefined' && pieces2D && (pieces2D as any).length) ? pieces2D as any : ((UD && UD.pieces) || []);
      const V2: any[] = (typeof vertices2D !== 'undefined' && vertices2D && (vertices2D as any).length) ? vertices2D as any : ((UD && UD.vertices_2d) || []).map((v: any) => [v[0], -v[1]]); // [TAB-F2] fallback тоже y-down ([TEX-M])
      const F2: any[] = (typeof faces2D !== 'undefined' && faces2D && (faces2D as any).length) ? faces2D as any : ((UD && (UD.faces_2d || UD.faces)) || []);
      const ISO: any[] = (typeof islandIds !== 'undefined' && islandIds && (islandIds as any).length) ? islandIds as any : ((UD && UD.face_pieces) || []);
      if (!P2D.length || !V2.length || !F2.length || !ISO.length) { alert('[TAB-F] нет данных развёртки: сначала загрузите OBJ и нажмите "Развернуть"'); return; }

      const obj = parseObj(String((typeof objData !== 'undefined' && objData && (objData as any).value) || ''));
      if (obj.faces.length !== F2.length) console.warn('[TAB-F] OBJ-граней ' + obj.faces.length + ' != faces_2d ' + F2.length + ' (на квадах текстура может сместиться)');

      // масштаб: 2 итерации (bbox граней -> +клапаны -> снова масштаб)
      const faceBB = new Map<number, any>();
      for (let fi = 0; fi < F2.length; fi++) {
        const t = F2[fi]; if (!t || t[0] === t[1]) continue;
        const pid = ISO[fi]; if (pid === undefined || pid === null) continue;
        let bb = faceBB.get(pid); if (!bb) { bb = [1e18, 1e18, -1e18, -1e18]; faceBB.set(pid, bb); }
        for (const idx of t) { const v = V2[idx]; if (!v) continue; if (v[0] < bb[0]) bb[0] = v[0]; if (v[1] < bb[1]) bb[1] = v[1]; if (v[0] > bb[2]) bb[2] = v[0]; if (v[1] > bb[3]) bb[3] = v[1]; }
      }
      let mmpu = 1; // [TAB-F2] натуральный масштаб: 1 ед. = 1 мм; сжатие ТОЛЬКО если деталь с клапанами не влезает — клапаны всегда 5 мм на бумаге
      { let mw = 1e-9, mh = 1e-9; faceBB.forEach((bb: any) => { mw = Math.max(mw, bb[2] - bb[0]); mh = Math.max(mh, bb[3] - bb[1]); }); mmpu = Math.min(1, (TABF.ZW - 2 * TABF.TAB) / mw, (TABF.ZH - 2 * TABF.TAB) / mh); }
      if ((window as any).__userScaleMm > 0) { mmpu = (window as any).__userScaleMm; } // [SCALE-USER1]
      const twU = TABF.TAB / mmpu;

      // рёбра: экземпляры (деталь, грань, 2D-концы); сгибы = два экземпляра одной детали с равными 2D-концами
      const sameP = (p: any, q: any) => Math.abs(p[0] - q[0]) < 1e-7 && Math.abs(p[1] - q[1]) < 1e-7;
      const byKey = new Map<string, any[]>();
      for (let fi = 0; fi < F2.length; fi++) {
        const t = F2[fi]; if (!t || t[0] === t[1]) continue;
        const pid = ISO[fi]; if (pid === undefined || pid === null) continue;
        const P = [V2[t[0]], V2[t[1]], V2[t[2]]];
        if (!P[0] || !P[1] || !P[2]) continue;
        for (let k = 0; k < 3; k++) {
          const a = t[k], b = t[(k + 1) % 3];
          const key = a < b ? a + '_' + b : b + '_' + a;
          let arr = byKey.get(key); if (!arr) { arr = []; byKey.set(key, arr); }
          arr.push({ piece: pid, fi, a, b, pa: P[k], pb: P[(k + 1) % 3], d: null, n: null, tab: false, open: false, pair: 0, top1: null, top2: null });
        }
      }
      const consumed = new Map<string, Set<number>>();
      const foldRecsByPiece = new Map<number, any[]>();
      let foldCnt = 0;
      byKey.forEach((L: any[], key: string) => {
        for (let i = 0; i < L.length; i++) for (let j = i + 1; j < L.length; j++) {
          if (L[i].piece !== L[j].piece) continue;
          const eq = (sameP(L[i].pa, L[j].pa) && sameP(L[i].pb, L[j].pb)) || (sameP(L[i].pa, L[j].pb) && sameP(L[i].pb, L[j].pa));
          if (eq) {
            let s = consumed.get(key); if (!s) { s = new Set<number>(); consumed.set(key, s); }
            s.add(i); s.add(j);
            let fr = foldRecsByPiece.get(L[i].piece); if (!fr) { fr = []; foldRecsByPiece.set(L[i].piece, fr); }
            fr.push({ pa: L[i].pa, pb: L[i].pb, fi1: L[i].fi, fi2: L[j].fi });
            foldCnt++; j = L.length;
          }
        }
      });
      let pairCnt = 0;
      byKey.forEach((L: any[], key: string) => {
        const usedI = consumed.get(key) || new Set<number>();
        const rest = L.filter((x: any, idx: number) => !usedI.has(idx)).sort((x: any, y: any) => (x.piece - y.piece) || (x.fi - y.fi));
        if (!rest.length) return;
        if (rest.length >= 2) { pairCnt++; rest.forEach((r: any) => { r.pair = pairCnt; }); rest[0].tab = true; }
        else rest[0].open = true;
      });

      // границы деталей = все экземпляры, не входящие в сгибы
      const bnd = new Map<number, any[]>();
      byKey.forEach((L: any[], key: string) => {
        const usedI = consumed.get(key) || new Set<number>();
        L.forEach((inst: any, idx: number) => { if (usedI.has(idx)) return; let a = bnd.get(inst.piece); if (!a) { a = []; bnd.set(inst.piece, a); } a.push(inst); });
      });

      // клапаны: порт [FIX60B] из papercraft_adapter.rs (митры по углам границы)
      const pgData: any[] = [];
      bnd.forEach((segs: any[], pid: number) => {
        const pc: any = P2D[pid] || {};
        let cx = 0, cy = 0, cn = 0;
        for (let fi = 0; fi < F2.length; fi++) { if (ISO[fi] !== pid) continue; const t = F2[fi]; if (!t || t[0] === t[1]) continue; for (const idx of t) { const v = V2[idx]; if (!v) continue; cx += v[0]; cy += v[1]; cn++; } }
        const cen = cn ? [cx / cn, cy / cn] : [0, 0];
        for (const s of segs) {
          const dx = s.pb[0] - s.pa[0], dy = s.pb[1] - s.pa[1]; const el = hyp2(dx, dy);
          if (el < 1e-9) { s.d = [1, 0]; s.n = [0, 1]; continue; }
          s.d = [dx / el, dy / el]; s.n = [s.d[1], -s.d[0]];
          const tvI55: any = (F2[s.fi] ? [F2[s.fi][0], F2[s.fi][1], F2[s.fi][2]] : []).find((z: any) => z !== s.a && z !== s.b); // [TAB-F3] третья вершина грани = внутренняя сторона детали
          const tv55: any = (tvI55 !== undefined && tvI55 !== null) ? V2[tvI55] : null;
          const mx = tv55 ? ((s.pa[0] + s.pb[0]) / 2 - tv55[0]) : ((s.pa[0] + s.pb[0]) / 2 - cen[0]);
          const my = tv55 ? ((s.pa[1] + s.pb[1]) / 2 - tv55[1]) : ((s.pa[1] + s.pb[1]) / 2 - cen[1]);
          if (mx * s.n[0] + my * s.n[1] < 0) s.n = [-s.n[0], -s.n[1]];
        }
        const vtxE = new Map<number, number[]>();
        segs.forEach((s: any, i: number) => { let A = vtxE.get(s.a); if (!A) { A = []; vtxE.set(s.a, A); } A.push(i); let B = vtxE.get(s.b); if (!B) { B = []; vtxE.set(s.b, B); } B.push(i); });
        segs.forEach((s: any, ei: number) => {
          if (!s.tab) return;
          const el = hyp2(s.pb[0] - s.pa[0], s.pb[1] - s.pa[1]); if (el < 1e-9) return;
          let tw = Math.min(twU, 0.45 * el);
          const tFit = [0.3 * tw, 0.3 * tw]; const oms = [Math.PI, Math.PI];
          const ends: any[] = [[s.a, s.pa, 0], [s.b, s.pb, 1]];
          for (const ed of ends) {
            const v = ed[0], pV = ed[1], k = ed[2];
            const evs = vtxE.get(v); if (!evs || evs.length !== 2) continue;
            const oi = evs[0] === ei ? evs[1] : evs[0]; const o = segs[oi];
            let p2: any;
            if (o.a === v) p2 = o.pb; else if (o.b === v) p2 = o.pa; else continue;
            const dvx = p2[0] - pV[0], dvy = p2[1] - pV[1]; const lv = hyp2(dvx, dvy); if (lv < 1e-9) continue;
            const d2 = [dvx / lv, dvy / lv];
            const d1 = k === 0 ? s.d : [-s.d[0], -s.d[1]];
            const cr = d1[0] * d2[1] - d1[1] * d2[0], cs2 = d1[0] * d2[0] + d1[1] * d2[1];
            const sgn = s.d[0] * s.n[1] - s.d[1] * s.n[0];
            const ang = Math.atan2(cr, cs2); const TAU = Math.PI * 2;
            const om = sgn < 0 ? (ang < 0 ? -ang : TAU - ang) : (ang > 0 ? ang : TAU + ang);
            oms[k] = om;
            if (om < Math.PI && om > 1e-6) { const need = tw / Math.tan(om / 2); if (need > tFit[k]) tFit[k] = Math.min(need, 0.45 * el); }
          }
          for (let k = 0; k < 2; k++) { if (oms[k] < Math.PI && tFit[k] >= 0.45 * el - 1e-9) { const tw2 = tFit[k] * Math.tan(oms[k] / 2) * 0.95; if (tw2 < tw) tw = tw2; } }
          s.top1 = [s.pa[0] + s.n[0] * tw + s.d[0] * tFit[0], s.pa[1] + s.n[1] * tw + s.d[1] * tFit[0]];
          s.top2 = [s.pb[0] + s.n[0] * tw - s.d[0] * tFit[1], s.pb[1] + s.n[1] * tw - s.d[1] * tFit[1]];
        });

        // контур с клапанами: обход границы по 2D-точкам
        const byPt = new Map<string, number[]>();
        segs.forEach((s: any, i: number) => { const ka = key2(s.pa), kb = key2(s.pb); let A = byPt.get(ka); if (!A) { A = []; byPt.set(ka, A); } A.push(i); let B = byPt.get(kb); if (!B) { B = []; byPt.set(kb, B); } B.push(i); });
        const used = new Array(segs.length).fill(false);
        const loops: any[] = [];
        for (let i0 = 0; i0 < segs.length; i0++) {
          if (used[i0]) continue;
          const pts: any[] = []; const startKey = key2(segs[i0].pa);
          let cur = i0, flip = false, guard = 0;
          while (guard++ <= segs.length + 4) {
            used[cur] = true;
            const s = segs[cur];
            const pa = flip ? s.pb : s.pa, pb = flip ? s.pa : s.pb;
            const t1 = flip ? s.top2 : s.top1, t2 = flip ? s.top1 : s.top2;
            pts.push(pa); if (s.tab && s.top1 && s.top2) { pts.push(t1, t2); }
            pts.push(pb);
            const kb = key2(pb);
            if (kb === startKey && pts.length >= 3) break;
            const cands = (byPt.get(kb) || []).filter((j: number) => !used[j]);
            if (!cands.length) break;
            const sj = segs[cands[0]];
            flip = key2(sj.pa) === kb ? false : true;
            cur = cands[0];
          }
          if (pts.length >= 3) loops.push(pts);
        }

        // текстурные треугольники этой детали
        const tris: any[] = [];
        for (let fi = 0; fi < F2.length; fi++) {
          if (ISO[fi] !== pid) continue;
          const t = F2[fi]; if (!t || t[0] === t[1]) continue;
          const of = obj.faces[fi]; if (!of) continue;
          const T = [V2[t[0]], V2[t[1]], V2[t[2]]];
          if (!T[0] || !T[1] || !T[2]) continue;
          if (!of.vti || of.vti.length !== 3 || of.vti[0] < 0 || of.vti[1] < 0 || of.vti[2] < 0) continue;
          const uvT = [obj.uvs[of.vti[0]], obj.uvs[of.vti[1]], obj.uvs[of.vti[2]]];
          if (!uvT[0] || !uvT[1] || !uvT[2]) continue;
          tris.push({ T, uvT, mat: of.mat || '' });
        }

        // номера пар: на клапане и у ответной кромки
        const nums: any[] = [];
        for (const s of segs) {
          if (!s.pair) continue;
          const txt = String(s.pair);
          if (s.tab && s.top1 && s.top2) {
            const m = [(s.top1[0] + s.top2[0]) / 2, (s.top1[1] + s.top2[1]) / 2];
            let ang = Math.atan2(s.top2[1] - s.top1[1], s.top2[0] - s.top1[0]);
            if (ang > Math.PI / 2 || ang < -Math.PI / 2) ang += Math.PI;
            nums.push({ p: [m[0] - s.n[0] * 0.8 / mmpu, m[1] - s.n[1] * 0.8 / mmpu], ang, txt }); // [TAB-F3] отступ = печатные мм // [TAB-F2] номер ВНУТРИ клапана — не выходит за слот
          } else {
            const m = [(s.pa[0] + s.pb[0]) / 2, (s.pa[1] + s.pb[1]) / 2];
            let ang = Math.atan2(s.pb[1] - s.pa[1], s.pb[0] - s.pa[0]);
            if (ang > Math.PI / 2 || ang < -Math.PI / 2) ang += Math.PI;
            nums.push({ p: [m[0] - s.n[0] * 2.8 / mmpu, m[1] - s.n[1] * 2.8 / mmpu], ang, txt }); // [TAB-F3] отступ = печатные мм
          }
        }

        const fb = faceBB.get(pid) || [0, 0, 0, 0];
        const bb = [fb[0] - twU, fb[1] - twU, fb[2] + twU, fb[3] + twU];
        pgData.push({ pid, part: pc.part || ('Часть ' + ((pc.part_id !== undefined ? pc.part_id : 0) + 1)), loops, folds: foldRecsByPiece.get(pid) || [], nums, tris, bb });
      });
      console.log('[TAB-F] деталей: ' + pgData.length + ' | пар склейки: ' + pairCnt + ' | сгибов: ' + foldCnt + ' | масштаб ' + mmpu.toFixed(2) + ' мм/ед');

      // текстуры: material -> Image
      const tm: any = (typeof textureMap !== 'undefined' && textureMap && (textureMap as any).value) || {};
      const tmLow: any = {}; Object.keys(tm).forEach((k: string) => { tmLow[k.toLowerCase()] = tm[k]; });
      const needMats = new Set<string>();
      pgData.forEach((g: any) => g.tris.forEach((t: any) => { if (t.mat) needMats.add(t.mat); }));
      const texImgs: any = {};
      for (const m of Array.from(needMats)) {
        const u = tm[m] || tmLow[String(m).toLowerCase()];
        if (!u) continue;
        const img = await loadTexFlex(String(u));
        if (img) texImgs[m] = img;
      }
      console.log('[TAB-F] текстур загружено: ' + Object.keys(texImgs).length + '/' + needMats.size);

      // упаковка + поворот/сдвиг геометрии в слот
      const items = pgData.map((g: any) => ({ g, w: (g.bb[2] - g.bb[0]) * mmpu, h: (g.bb[3] - g.bb[1]) * mmpu, area: (g.bb[2] - g.bb[0]) * (g.bb[3] - g.bb[1]) })); // [TAB-F2] слоты упаковки в мм листа
      items.sort((a: any, b: any) => b.area - a.area);
      const res = packPieces(items);
      const placedList: any[] = [];
      const sc55 = (q: any) => [q[0] * mmpu, q[1] * mmpu]; // [TAB-F3] геометрия -> мм листа: масштаб применяем ЯВНО (иначе печать 1ед=1мм, детали-микробы)
      for (const pl of res.placed) {
        const g = pl.g;
        g.loops = g.loops.map((lp: any) => lp.map(sc55));
        g.folds = g.folds.map((f: any) => ({ pa: sc55(f.pa), pb: sc55(f.pb), fi1: f.fi1, fi2: f.fi2 }));
        g.tris = g.tris.map((t: any) => ({ T: t.T.map(sc55), uvT: t.uvT, mat: t.mat }));
        g.nums = g.nums.map((nm: any) => ({ p: sc55(nm.p), ang: nm.ang, txt: nm.txt }));
        if (pl.rot) {
          const rotP = (q: any) => [-q[1], q[0]];
          g.loops = g.loops.map((lp: any) => lp.map(rotP));
          g.folds = g.folds.map((f: any) => ({ pa: rotP(f.pa), pb: rotP(f.pb), fi1: f.fi1, fi2: f.fi2 }));
          g.tris = g.tris.map((t: any) => ({ T: t.T.map(rotP), uvT: t.uvT, mat: t.mat }));
          g.nums = g.nums.map((nm: any) => ({ p: rotP(nm.p), ang: nm.ang + Math.PI / 2, txt: nm.txt }));
        }
        let mnx = 1e18, mny = 1e18;
        const acc = (q: any) => { if (q[0] < mnx) mnx = q[0]; if (q[1] < mny) mny = q[1]; };
        g.loops.forEach((lp: any) => lp.forEach(acc)); g.tris.forEach((t: any) => t.T.forEach(acc)); g.folds.forEach((f: any) => { acc(f.pa); acc(f.pb); });
        if (mnx > 1e17) { mnx = 0; mny = 0; }
        const dx = pl.x - mnx, dy = pl.y - mny;
        const sh = (q: any) => [q[0] + dx, q[1] + dy];
        g.loops = g.loops.map((lp: any) => lp.map(sh));
        g.folds = g.folds.map((f: any) => ({ pa: sh(f.pa), pb: sh(f.pb), fi1: f.fi1, fi2: f.fi2 }));
        g.tris = g.tris.map((t: any) => ({ T: t.T.map(sh), uvT: t.uvT, mat: t.mat }));
        g.nums = g.nums.map((nm: any) => ({ p: sh(nm.p), ang: nm.ang, txt: nm.txt }));
        g.labelPos = [mnx + dx + 0.4, mny + dy + 2.4]; // [TAB-F2] подпись ВНУТРИ слота, под верхней кромкой
        placedList.push({ page: pl.page, g });
      }
      let usedArea = 0; for (const pl of res.placed) usedArea += pl.w * pl.h;
      const fillPct = Math.round(100 * usedArea / (res.pages.length * TABF.ZW * TABF.ZH));

      // гора/долина по 3D-нормалям OBJ
      function n3(vi: any): any { const A = obj.verts[vi[0]], B = obj.verts[vi[1]], C = obj.verts[vi[2]]; const u = [B[0] - A[0], B[1] - A[1], B[2] - A[2]], v = [C[0] - A[0], C[1] - A[1], C[2] - A[2]]; const w = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]; const l = Math.sqrt(w[0] * w[0] + w[1] * w[1] + w[2] * w[2]) || 1; return [w[0] / l, w[1] / l, w[2] / l]; }
      function foldKind(fi1: number, fi2: number): string {
        const of1 = obj.faces[fi1], of2 = obj.faces[fi2]; if (!of1 || !of2) return 'flat';
        const n1 = n3(of1.vi), n2 = n3(of2.vi);
        const cs = clamp1(n1[0] * n2[0] + n1[1] * n2[1] + n1[2] * n2[2]);
        const ang = Math.acos(cs) * 180 / Math.PI;
        if (ang < 6) return 'flat';
        return ang <= 92 ? 'mountain' : 'valley';
      }

      function loopPath(ctx: any, loops: any) { ctx.beginPath(); for (const lp of loops) { ctx.moveTo(lp[0][0], lp[0][1]); for (let i = 1; i < lp.length; i++) ctx.lineTo(lp[i][0], lp[i][1]); ctx.closePath(); } }
      function drawPiece(ctx: any, g: any) {
        ctx.save();
        ctx.fillStyle = '#ffffff';
        loopPath(ctx, g.loops); ctx.fill('evenodd');
        ctx.save(); loopPath(ctx, g.loops); ctx.clip('evenodd');
        for (const t of g.tris) {
          const img = texImgs[t.mat]; if (!img) continue;
          const S = t.uvT.map((uv: any) => [uv[0] * img.width, (1 - uv[1]) * img.height]);
          const m = aff(t.T, S); if (!m) continue;
          ctx.save(); ctx.transform(m[0], m[1], m[2], m[3], m[4], m[5]); ctx.drawImage(img, 0, 0); ctx.restore();
        }
        ctx.restore();
        ctx.strokeStyle = '#1a1a1a'; ctx.lineWidth = 0.25; ctx.setLineDash([]);
        loopPath(ctx, g.loops); ctx.stroke();
        for (const f of g.folds) {
          const kind = foldKind(f.fi1, f.fi2); if (kind === 'flat') continue;
          ctx.beginPath(); ctx.moveTo(f.pa[0], f.pa[1]); ctx.lineTo(f.pb[0], f.pb[1]);
          if (kind === 'mountain') { ctx.strokeStyle = '#c62828'; ctx.setLineDash([]); } else { ctx.strokeStyle = '#1565c0'; ctx.setLineDash([2.2, 1.4]); }
          ctx.lineWidth = 0.25; ctx.stroke();
        }
        ctx.setLineDash([]);
        ctx.fillStyle = '#111'; ctx.font = 'bold 2.6px sans-serif'; ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
        for (const nm of g.nums) { ctx.save(); ctx.translate(nm.p[0], nm.p[1]); ctx.rotate(nm.ang); ctx.fillText(nm.txt, 0, 0); ctx.restore(); }
        const lbl55 = '#' + (g.pid + 1) + ' ' + g.part; // [TAB-F2] белая подложка — читаемо поверх текстуры
        ctx.font = '2.2px sans-serif'; ctx.textAlign = 'left'; ctx.textBaseline = 'alphabetic';
        const lw55 = ctx.measureText(lbl55).width;
        ctx.fillStyle = 'rgba(255,255,255,0.85)'; ctx.fillRect(g.labelPos[0] - 0.3, g.labelPos[1] - 2.0, lw55 + 0.6, 2.6);
        ctx.fillStyle = '#555555'; ctx.fillText(lbl55, g.labelPos[0], g.labelPos[1]);
        ctx.restore();
      }

      // страницы A4 -> JPEG
      const pagesJ: string[] = [];
      for (let p = 0; p < res.pages.length; p++) {
        const cv = document.createElement('canvas');
        cv.width = TABF.PAGEW * TABF.PXMM; cv.height = TABF.PAGEH * TABF.PXMM;
        const ctx: any = cv.getContext('2d');
        ctx.setTransform(TABF.PXMM, 0, 0, TABF.PXMM, 0, 0);
        ctx.fillStyle = '#fff'; ctx.fillRect(0, 0, TABF.PAGEW, TABF.PAGEH);
        ctx.strokeStyle = '#bbb'; ctx.lineWidth = 0.2; ctx.strokeRect(4, 4, TABF.PAGEW - 8, TABF.PAGEH - 8);
        ctx.fillStyle = '#444'; ctx.font = '2.8px sans-serif'; ctx.textAlign = 'left'; ctx.textBaseline = 'alphabetic';
        ctx.fillText('стр. ' + (p + 1) + '/' + res.pages.length + '  |  масштаб ' + mmpu.toFixed(2) + ' мм/ед  |  заполнение ' + fillPct + '%  |  клапан ' + TABF.TAB + ' мм', TABF.ZX, 7.5);
        const leg: any[] = [['#1a1a1a', 'рез', false], ['#c62828', 'гора', false], ['#1565c0', 'долина', true]];
        let lx = 128; ctx.font = '2.2px sans-serif'; ctx.textBaseline = 'middle';
        for (const [c, nm, dash] of leg) {
          ctx.strokeStyle = c; if (dash) ctx.setLineDash([1.8, 1.1]); ctx.lineWidth = 0.3;
          ctx.beginPath(); ctx.moveTo(lx, 6.2); ctx.lineTo(lx + 5, 6.2); ctx.stroke(); ctx.setLineDash([]);
          ctx.fillStyle = '#333'; ctx.fillText(nm, lx + 6, 6.2); lx += 6 + ctx.measureText(nm).width + 4;
        }
        ctx.textBaseline = 'alphabetic';
        for (const pl of placedList) if (pl.page === p) drawPiece(ctx, pl.g);
        ctx.strokeStyle = '#333'; ctx.lineWidth = 0.3; ctx.beginPath();
        ctx.moveTo(55, 289); ctx.lineTo(155, 289); ctx.moveTo(55, 287.6); ctx.lineTo(55, 290.4);
        ctx.moveTo(155, 287.6); ctx.lineTo(155, 290.4); ctx.moveTo(105, 288.2); ctx.lineTo(105, 289.8); ctx.stroke();
        ctx.fillStyle = '#333'; ctx.font = '2.5px sans-serif'; ctx.textAlign = 'center'; ctx.fillText('100 мм', 105, 293.4);
        pagesJ.push(cv.toDataURL('image/jpeg', 0.95));
      }
      console.log('[TAB-F] страниц: ' + pagesJ.length + ' | заполнение ' + fillPct + '%');

      const filePath = await save({ filters: [{ name: 'PDF', extensions: ['pdf'] }], defaultPath: 'unfold_tex.pdf' }); // [TAB-F2] Tauri v2: save из plugin-dialog (v1-модуль api/dialog не существует)
      if (!filePath) return;
      await invoke('export_pdf', { vertices: [], faces: [], islandIds: [], path: filePath, pages: pagesJ });
      alert('PDF сохранён: ' + filePath + '\nстраниц: ' + pagesJ.length + ', клапаны ' + TABF.TAB + ' мм');
    } catch (e: any) {
      console.error('[TAB-F]', e);
      alert('[TAB-F] ошибка экспорта: ' + (e && e.message ? e.message : String(e)));
    }
  }

  // перехват кнопок PDF (capture-фаза на document: сработает раньше обработчиков Vue)
  document.addEventListener('click', (e: any) => {
    const t = e.target;
    const b = t && t.closest ? t.closest('button') : null;
    if (!b) return;
    const txt = String(b.textContent || '').toLowerCase();
    if (txt.indexOf('pdf') === -1) return;
    e.preventDefault(); e.stopPropagation();
    tabFExport();
  }, true);
  W.__tabFexport = tabFExport;
  console.log('[TAB-F] готов: перехват кнопок PDF активен');
})();
</script>

<style scoped>
/* [STYLE-59] прежний блок вызывал SyntaxError в vite dev (lang.css); заменён минимальным. Оригинал: SplitView.vue.bak_style59 */
</style>





























<style scoped>
.pepa-shell { position: relative; width: 100vw; height: 100vh; overflow: hidden; font-family: 'Segoe UI', system-ui, sans-serif; }
.theme-dark { --bg-root: #18181b; --fg-root: #cccccc; --bg-hud: rgba(30, 30, 34, 0.88); --bd-hud: rgba(255, 255, 255, 0.14); --fg-hud: #f4f4f5; --bg-drawer: rgba(28, 28, 32, 0.96); --bg-card: #27272a; --bd-card: #3f3f46; --fg-muted: #a1a1aa; --bg-input: #18181b; }
.theme-light { --bg-root: #e5e7eb; --fg-root: #18181b; --bg-hud: rgba(255, 255, 255, 0.92); --bd-hud: rgba(0, 0, 0, 0.15); --fg-hud: #18181b; --bg-drawer: rgba(250, 250, 252, 0.97); --bg-card: #ffffff; --bd-card: #d4d4d8; --fg-muted: #52525b; --bg-input: #f4f4f5; }
.pepa-hud { position: fixed; top: 12px; left: 12px; z-index: 40; display: flex; align-items: center; gap: 6px; padding: 5px; border-radius: 10px; background: var(--bg-hud); border: 1px solid var(--bd-hud); backdrop-filter: blur(10px); box-shadow: 0 8px 24px rgba(0,0,0,0.22); }
.pepa-hud-group { display: flex; gap: 2px; background: rgba(128,128,128,0.14); padding: 2px; border-radius: 7px; }
.pepa-hud-btn { border: none; background: transparent; color: var(--fg-hud); font-size: 12px; font-weight: 600; padding: 6px 10px; border-radius: 6px; cursor: pointer; transition: background 0.15s; white-space: nowrap; }
.pepa-hud-btn:hover { background: rgba(128,128,128,0.22); }
.pepa-hud-btn.active { background: #0e639c; color: #ffffff; }
.pepa-hud-menu { background: #0e639c; color: #ffffff; }
.pepa-hud-menu:hover { background: #1177bb; }
.pepa-stage { display: flex; width: 100%; height: 100%; }
.pepa-view { flex: 1; height: 100%; min-width: 0; position: relative; }
.pepa-view-3d { border-right: 1px solid var(--bd-hud); }
.pepa-canvas { width: 100%; height: 100%; display: block; cursor: grab; }
.pepa-drawer { position: fixed; top: 58px; left: 12px; bottom: 12px; width: 296px; z-index: 50; background: var(--bg-drawer); color: var(--fg-hud); border: 1px solid var(--bd-hud); border-radius: 12px; padding: 12px; display: flex; flex-direction: column; gap: 10px; overflow-y: auto; backdrop-filter: blur(12px); box-shadow: 0 16px 40px rgba(0,0,0,0.35); }
.pepa-drawer-head { display: flex; align-items: center; justify-content: space-between; font-size: 13px; font-weight: 700; padding-bottom: 4px; border-bottom: 1px solid var(--bd-card); }
.pepa-close-x { border: none; background: transparent; color: var(--fg-muted); font-size: 14px; cursor: pointer; padding: 2px 6px; border-radius: 4px; }
.pepa-close-x:hover { background: rgba(128,128,128,0.2); color: var(--fg-hud); }
.pepa-card { background: var(--bg-card); border: 1px solid var(--bd-card); border-radius: 8px; padding: 10px; display: flex; flex-direction: column; gap: 8px; }
.pepa-card-title { font-size: 11px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.04em; color: var(--fg-muted); }
.pepa-checks { display: flex; flex-wrap: wrap; gap: 10px; }
.pepa-check { font-size: 12px; display: flex; align-items: center; gap: 5px; cursor: pointer; }
.pepa-row-label { display: flex; align-items: center; justify-content: space-between; font-size: 12px; gap: 8px; }
.pepa-select, .pepa-input { padding: 6px 8px; background: var(--bg-input); color: var(--fg-hud); border: 1px solid var(--bd-card); border-radius: 5px; font-size: 12px; outline: none; }
.pepa-input { width: 100%; box-sizing: border-box; }
.pepa-label { font-size: 12px; color: var(--fg-muted); }
.pepa-btn-row { display: flex; gap: 6px; }
.pepa-btn { flex: 1; padding: 8px 10px; border-radius: 6px; font-size: 12px; font-weight: 600; cursor: pointer; border: none; color: #ffffff; text-align: center; }
.pepa-btn:disabled { opacity: 0.45; cursor: not-allowed; }
.pepa-btn-primary { background: #0e639c; }
.pepa-btn-accent { background: #2563eb; }
.pepa-btn-secondary { background: #4b5563; }
.pepa-btn-green { background: #15803d; }
.pepa-btn-amber { background: #b45309; }
.pepa-btn-ai { background: #7e22ce; }
.pepa-info-badge { font-size: 11px; color: #38bdf8; background: rgba(14,165,233,0.12); border: 1px solid rgba(56,189,248,0.3); border-radius: 5px; padding: 6px 8px; font-family: Consolas, monospace; word-break: break-word; }
.pepa-log-card { flex: 1; min-height: 120px; background: var(--bg-card); border: 1px solid var(--bd-card); border-radius: 8px; padding: 10px; display: flex; flex-direction: column; gap: 6px; }
.pepa-log-box { flex: 1; overflow-y: auto; background: var(--bg-input); border: 1px solid var(--bd-card); border-radius: 5px; padding: 8px; font-family: Consolas, monospace; font-size: 11px; line-height: 1.4; }
.pepa-log-ok { color: #0284c7; white-space: pre-wrap; margin-bottom: 6px; }
.pepa-log-err { color: #dc2626; white-space: pre-wrap; margin-bottom: 6px; }
.pepa-log-ai { color: #16a34a; white-space: pre-wrap; margin-bottom: 6px; }
.pepa-log-empty { color: var(--fg-muted); font-style: italic; }
</style>
