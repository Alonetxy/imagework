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
const toast = ref<{ msg: string; ok: boolean } | null>(null);
let toastTimer: ReturnType<typeof setTimeout> | null = null;

function showToast(msg: string, ok: boolean) {
  toast.value = { msg, ok };
  if (toastTimer) clearTimeout(toastTimer);
  toastTimer = setTimeout(() => (toast.value = null), 4000);
}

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
    if (summary.value.failed.length === 0) {
      showToast(`处理完成：成功 ${summary.value.succeeded} 张`, true);
    } else if (summary.value.succeeded > 0) {
      showToast(
        `处理完成：成功 ${summary.value.succeeded} 张，失败 ${summary.value.failed.length} 张`,
        false,
      );
    } else {
      showToast(`处理失败：${summary.value.failed.length} 张均未成功`, false);
    }
  } catch (e) {
    paramError.value = String(e);
    showToast(`处理出错：${String(e)}`, false);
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

    <div v-if="toast" class="toast" :class="toast.ok ? 'toast-ok' : 'toast-err'">
      {{ toast.msg }}
    </div>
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
.toast {
  position: fixed;
  left: 50%;
  bottom: 28px;
  transform: translateX(-50%);
  padding: 10px 20px;
  border-radius: 8px;
  font-size: 14px;
  color: #fff;
  box-shadow: 0 4px 16px rgba(0, 0, 0, 0.15);
  z-index: 100;
}
.toast-ok { background: #16a34a; }
.toast-err { background: #d97706; }
</style>
