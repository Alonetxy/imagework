<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import FileSection from './components/FileSection.vue';
import ParamsPanel from './components/ParamsPanel.vue';
import ExportSection from './components/ExportSection.vue';
import { useFileList } from './composables/useFileList';
import { validateParams } from './utils/params';
import type {
  OutputFormat,
  ProcessArgs,
  ProcessSummary,
  ProgressPayload,
  ResizeMode,
} from './types';

const { files, count } = useFileList();

const mode = ref<ResizeMode>({ kind: 'percent', value: 50 });
const format = ref<OutputFormat>('keep');
const quality = ref(80);
const targetSizeKb = ref<number | null>(null);

const busy = ref(false);
const progress = ref<ProgressPayload | null>(null);
const summary = ref<ProcessSummary | null>(null);
const paramError = ref('');

const validationError = computed(() =>
  validateParams({
    mode: mode.value,
    format: format.value,
    quality: quality.value,
    targetSizeKb: targetSizeKb.value,
  }),
);

let unlisten: (() => void) | null = null;

onMounted(async () => {
  unlisten = await listen<ProgressPayload>('progress', (e) => {
    progress.value = e.payload;
  });
});

onUnmounted(() => unlisten?.());

async function doExport(target: 'dir' | 'subDir') {
  paramError.value = validationError.value ?? '';
  if (paramError.value) return;
  if (count.value === 0) return;

  let output: ProcessArgs['output'];
  if (target === 'dir') {
    const dir = await invoke<string | null>('pick_output_dir');
    if (!dir) return; // 用户取消
    output = { kind: 'dir', path: dir };
  } else {
    output = { kind: 'subDir' };
  }

  busy.value = true;
  summary.value = null;
  progress.value = null;
  try {
    const args: ProcessArgs = {
      files: files.value.map((f) => f.path),
      resize: mode.value,
      format: format.value,
      quality: quality.value,
      targetSizeKb: targetSizeKb.value,
      output,
    };
    summary.value = await invoke<ProcessSummary>('process_images', { args });
  } catch (e) {
    paramError.value = String(e);
  } finally {
    busy.value = false;
    progress.value = null;
  }
}
</script>

<template>
  <main class="app">
    <h1>Image Worker</h1>
    <FileSection />
    <ParamsPanel
      v-model:mode="mode"
      v-model:format="format"
      v-model:quality="quality"
      v-model:target-size-kb="targetSizeKb"
      :disabled="busy"
    />
    <p v-if="paramError" class="error">{{ paramError }}</p>
    <p v-else-if="validationError" class="error">{{ validationError }}</p>
    <ExportSection
      v-model:busy="busy"
      v-model:progress="progress"
      v-model:summary="summary"
      :can-export="count > 0 && !validationError"
      @export="doExport"
    />
  </main>
</template>

<style scoped>
.app {
  max-width: 880px;
  margin: 0 auto;
  padding: 24px;
  display: flex;
  flex-direction: column;
  gap: 20px;
}
h1 { font-size: 20px; margin: 0; }
.error { color: #dc2626; font-size: 13px; margin: 0; }
</style>
