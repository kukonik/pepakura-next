<script setup lang="ts">
import { ref, watch, computed, nextTick } from 'vue';

// size = габариты модели в исходных единицах [X, Y, Z]; scale = мм на единицу
const props = defineProps<{ open: boolean; size: [number, number, number]; scale: number; maxScale?: number }>();
const emit = defineEmits<{ (e: 'apply', scale: number): void; (e: 'cancel'): void; (e: 'auto'): void }>();

const EPS = 1e-12;
const MAX_MM = 100000;
const k = ref(1);
const text = ref({ h: '', w: '', d: '', k: '' });
const root = ref<HTMLElement | null>(null);
const sizes = computed(() => ({ w: props.size[0], h: props.size[1], d: props.size[2] }));

const fmt = (v: number, n: number) => (Number.isFinite(v) ? v.toFixed(n) : '');
const parse = (s: string) => Number(String(s).trim().replace(',', '.'));
const refresh = () => {
  text.value = {
    h: fmt(sizes.value.h * k.value, 2),
    w: fmt(sizes.value.w * k.value, 2),
    d: fmt(sizes.value.d * k.value, 2),
    k: fmt(k.value, 6),
  };
};
const fits = (nk: number) => Number.isFinite(nk) && nk > 0 && nk * Math.max(...props.size) <= MAX_MM;

watch(() => [props.open, props.scale] as const, ([open]) => {
  if (!open) return;
  k.value = props.scale > 0 ? props.scale : 1;
  refresh();
  nextTick(() => root.value?.focus());
}, { immediate: true });

const commitAxis = (axis: 'h' | 'w' | 'd') => {
  const v = parse(text.value[axis]);
  const src = sizes.value[axis];
  if (!(v > 0) || src <= EPS) { refresh(); return; }
  const nk = v / src;
  if (!fits(nk)) { refresh(); return; }
  k.value = nk;
  refresh();
};
const commitScale = () => {
  const nk = parse(text.value.k);
  if (!fits(nk)) { refresh(); return; }
  k.value = nk;
  refresh();
};
const setOthers = (nk: number, skip: 'h' | 'w' | 'd' | 'k') => {
  const t = { ...text.value };
  if (skip !== 'h') t.h = fmt(sizes.value.h * nk, 2);
  if (skip !== 'w') t.w = fmt(sizes.value.w * nk, 2);
  if (skip !== 'd') t.d = fmt(sizes.value.d * nk, 2);
  if (skip !== 'k') t.k = fmt(nk, 6);
  text.value = t;
};
const liveAxis = (axis: 'h' | 'w' | 'd') => {
  const v = parse(text.value[axis]); const src = sizes.value[axis];
  if (!(v > 0) || src <= EPS) return;
  const nk = v / src; if (!fits(nk)) return;
  setOthers(nk, axis);
};
const liveScale = () => { const nk = parse(text.value.k); if (fits(nk)) setOthers(nk, 'k'); };
const overMax = computed(() => !!props.maxScale && parse(text.value.k) > props.maxScale * 1.0005);
const setMax = () => { if (props.maxScale && fits(props.maxScale)) { k.value = props.maxScale; refresh(); } };
const ok = () => { if (fits(k.value)) emit('apply', k.value); };
const onEnter = (what: 'h' | 'w' | 'd' | 'k') => { if (what === 'k') commitScale(); else commitAxis(what); ok(); };
</script>

<template>
  <div v-if="open" class="msd-overlay">
    <div ref="root" class="msd-dialog" role="dialog" aria-modal="true" tabindex="-1" @keydown.esc.stop="emit('cancel')">
      <div class="msd-title">Размеры модели</div>
      <div class="msd-fields">
        <label>Высота <input v-model="text.h" inputmode="decimal" :disabled="sizes.h <= EPS" @input="liveAxis('h')" @change="commitAxis('h')" @keydown.enter.stop.prevent="onEnter('h')" /> mm</label>
        <label>Ширина <input v-model="text.w" inputmode="decimal" :disabled="sizes.w <= EPS" @input="liveAxis('w')" @change="commitAxis('w')" @keydown.enter.stop.prevent="onEnter('w')" /> mm</label>
        <label>Глубина <input v-model="text.d" inputmode="decimal" :disabled="sizes.d <= EPS" @input="liveAxis('d')" @change="commitAxis('d')" @keydown.enter.stop.prevent="onEnter('d')" /> mm</label>
      </div>
      <div class="msd-scale">
        <div>Масштаб</div>
        <label>1 единица в исходных данных = <input v-model="text.k" inputmode="decimal" @input="liveScale" @change="commitScale" @keydown.enter.stop.prevent="onEnter('k')" /> mm</label>
      </div>
      <div v-if="maxScale" class="msd-hint" :class="{ 'msd-warn': overMax }">Макс. без разрезов: {{ maxScale.toFixed(2) }} мм/ед. <button type="button" class="msd-btn msd-mini" @click="setMax">Макс.</button><span v-if="overMax"> — самые крупные детали не влезут в лист A4 и выйдут за границы</span></div>
      <div class="msd-actions">
        <button type="button" class="msd-btn" @click="ok">OK</button>
        <button type="button" class="msd-btn" title="Вернуться к авто-подгонке под лист A4" @click="emit('auto')">Авто</button>
        <button type="button" class="msd-btn" @click="emit('cancel')">Отмена</button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.msd-overlay { position: fixed; inset: 0; background: rgba(0,0,0,0.35); display: flex; align-items: center; justify-content: center; z-index: 10000; }
.msd-dialog { background: #f3f3f3; color: #111; border: 1px solid #888; border-radius: 6px; padding: 14px 18px; min-width: 300px; outline: none; font-size: 13px; }
.msd-title { font-weight: 600; margin-bottom: 10px; }
.msd-fields label, .msd-scale label { display: flex; align-items: center; gap: 8px; margin: 6px 0; }
.msd-fields label { justify-content: space-between; }
.msd-fields input { width: 80px; text-align: right; }
.msd-scale { margin-top: 12px; }
.msd-scale input { width: 100px; text-align: right; }
.msd-actions { display: flex; justify-content: center; gap: 14px; margin-top: 14px; }
.msd-hint { margin-top: 8px; font-size: 12px; }
.msd-warn { color: #b00020; }
.msd-mini { min-width: 0 !important; margin-left: 6px; padding: 1px 6px; }
.msd-btn { min-width: 90px; padding: 4px 10px; }
</style>