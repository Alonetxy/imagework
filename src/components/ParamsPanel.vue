<script setup lang="ts">
import { computed } from 'vue';
import type { OutputFormat, ResizeMode } from '../types';

const mode = defineModel<ResizeMode>('mode', { required: true });
const format = defineModel<OutputFormat>('format', { required: true });
const quality = defineModel<number>('quality', { required: true });
const targetSizeKb = defineModel<number | null>('targetSizeKb', { required: true });
const disabled = defineModel<boolean>('disabled', { default: false });

type ModeKind = ResizeMode['kind'];

function switchMode(kind: ModeKind) {
  switch (kind) {
    case 'percent': mode.value = { kind: 'percent', value: 50 }; break;
    case 'maxSide': mode.value = { kind: 'maxSide', px: 1920 }; break;
    case 'exact': mode.value = { kind: 'exact', w: 800, h: 600, keepRatio: true }; break;
    case 'none': mode.value = { kind: 'none' }; break;
  }
}

const targetAllowed = computed(() =>
  format.value === 'jpeg' || format.value === 'webp',
);

const useTarget = computed({
  get: () => targetSizeKb.value !== null,
  set: (v: boolean) => {
    targetSizeKb.value = v ? 500 : null;
  },
});
</script>

<template>
  <section class="params" :class="{ disabled }">
    <fieldset :disabled="disabled">
      <h3>尺寸规则</h3>
      <div class="mode-tabs">
        <button :class="{ active: mode.kind === 'percent' }" @click="switchMode('percent')">百分比</button>
        <button :class="{ active: mode.kind === 'maxSide' }" @click="switchMode('maxSide')">限制最长边</button>
        <button :class="{ active: mode.kind === 'exact' }" @click="switchMode('exact')">指定宽×高</button>
        <button :class="{ active: mode.kind === 'none' }" @click="switchMode('none')">原尺寸</button>
      </div>

      <div class="mode-body">
        <label v-if="mode.kind === 'percent'">
          缩放百分比（%）
          <input type="number" min="1" v-model.number="(mode as any).value" />
        </label>
        <label v-else-if="mode.kind === 'maxSide'">
          最长边像素
          <input type="number" min="1" v-model.number="(mode as any).px" />
        </label>
        <template v-else-if="mode.kind === 'exact'">
          <label>宽 <input type="number" min="1" v-model.number="(mode as any).w" /></label>
          <label>高 <input type="number" min="1" v-model.number="(mode as any).h" /></label>
          <label class="checkbox">
            <input type="checkbox" v-model="(mode as any).keepRatio" /> 保持比例
          </label>
        </template>
        <p v-else class="hint">不改变尺寸，仅重新编码压缩</p>
      </div>

      <h3>输出格式</h3>
      <div class="mode-tabs">
        <button :class="{ active: format === 'keep' }" @click="format = 'keep'">保持原格式</button>
        <button :class="{ active: format === 'jpeg' }" @click="format = 'jpeg'">JPEG</button>
        <button :class="{ active: format === 'webp' }" @click="format = 'webp'">WebP</button>
        <button :class="{ active: format === 'png' }" @click="format = 'png'">PNG</button>
      </div>

      <div class="quality-row" v-if="format !== 'png'">
        <label class="checkbox">
          <input type="checkbox" v-model="useTarget" :disabled="!targetAllowed" />
          按目标文件大小压缩
        </label>
        <template v-if="useTarget">
          <label>目标大小（KB）
            <input type="number" min="1" v-model.number="(targetSizeKb as number)" />
          </label>
        </template>
        <template v-else>
          <label>质量：{{ quality }}
            <input type="range" min="1" max="100" v-model.number="quality" />
          </label>
        </template>
      </div>
      <p v-else class="hint">PNG 为无损格式，质量与目标大小不适用</p>

      <p class="limit-note">已知限制：GIF 输出为静帧（第一帧）；不支持 HEIC。</p>
    </fieldset>
  </section>
</template>

<style scoped>
.params fieldset { border: 1px solid #e5e5e5; border-radius: 10px; padding: 14px 16px; }
.params.disabled fieldset { opacity: 0.6; }
h3 { font-size: 14px; margin: 10px 0 8px; }
.mode-tabs { display: flex; gap: 6px; flex-wrap: wrap; }
.mode-tabs button {
  border: 1px solid #d5d5d5; background: #fff; border-radius: 6px;
  padding: 5px 12px; cursor: pointer; font-size: 13px;
}
.mode-tabs button.active { background: #2563eb; border-color: #2563eb; color: #fff; }
.mode-body { display: flex; gap: 12px; align-items: center; margin-top: 8px; flex-wrap: wrap; }
label { font-size: 13px; display: flex; align-items: center; gap: 6px; }
input[type='number'] { width: 90px; padding: 4px 6px; border: 1px solid #ccc; border-radius: 6px; }
input[type='range'] { width: 180px; }
.checkbox { cursor: pointer; }
.quality-row { display: flex; gap: 16px; align-items: center; margin-top: 10px; flex-wrap: wrap; }
.hint { color: #999; font-size: 13px; margin: 4px 0; }
.limit-note { color: #b45309; font-size: 12px; margin: 12px 0 0; }
</style>
