<script setup lang="ts">
import type { ProcessSummary, ProgressPayload } from '../types';

const busy = defineModel<boolean>('busy', { required: true });
const progress = defineModel<ProgressPayload | null>('progress', { required: true });
const summary = defineModel<ProcessSummary | null>('summary', { required: true });
const canExport = defineModel<boolean>('canExport', { required: true });

const emit = defineEmits<{ export: [target: 'dir' | 'subDir'] }>();
</script>

<template>
  <section class="export-section">
    <div class="actions" v-if="!busy">
      <button class="primary" :disabled="!canExport" @click="emit('export', 'dir')">
        导出到指定文件夹…
      </button>
      <button :disabled="!canExport" @click="emit('export', 'subDir')">
        导出到原目录下 resized/
      </button>
    </div>

    <div v-else class="progress">
      <div class="status-row">
        <span class="spinner"></span>
        <p v-if="progress">
          处理中 {{ progress.done }}/{{ progress.total }}：{{ progress.filename }}
        </p>
        <p v-else>正在处理图片，请稍候…</p>
      </div>
      <div class="bar">
        <div
          class="bar-fill"
          :style="{ width: progress ? `${(progress.done / progress.total) * 100}%` : '0%' }"
        ></div>
      </div>
    </div>

    <div v-if="summary" class="summary" :class="{ hasError: summary.failed.length > 0 }">
      <p>完成：成功 {{ summary.succeeded }} 张<template v-if="summary.failed.length">，失败 {{ summary.failed.length }} 张</template></p>
      <ul v-if="summary.failed.length">
        <li v-for="f in summary.failed" :key="f.path" :title="f.path">
          {{ f.path.split('/').pop() }}：{{ f.error }}
        </li>
      </ul>
    </div>
  </section>
</template>

<style scoped>
.export-section { display: flex; flex-direction: column; gap: 12px; }
.actions { display: flex; gap: 10px; }
button {
  border: 1px solid #d5d5d5; background: #fff; border-radius: 8px;
  padding: 9px 16px; cursor: pointer; font-size: 14px;
}
button:disabled { opacity: 0.5; cursor: not-allowed; }
button.primary { background: #2563eb; border-color: #2563eb; color: #fff; }
button.primary:hover:not(:disabled) { background: #1d4ed8; }
.bar { height: 10px; background: #e5e5e5; border-radius: 5px; overflow: hidden; }
.bar-fill { height: 100%; background: #2563eb; transition: width 0.2s; }
.progress { display: flex; flex-direction: column; gap: 8px; }
.status-row { display: flex; align-items: center; gap: 10px; }
.status-row p { font-size: 13px; color: #555; margin: 0; }
.spinner {
  width: 16px; height: 16px; flex-shrink: 0;
  border: 2px solid #dbeafe; border-top-color: #2563eb;
  border-radius: 50%; animation: spin 0.7s linear infinite;
}
@keyframes spin { to { transform: rotate(360deg); } }
.summary { font-size: 13px; }
.summary.hasError p { color: #b45309; }
.summary ul { margin: 6px 0 0; padding-left: 20px; max-height: 120px; overflow-y: auto; }
.summary li { color: #b45309; }
</style>
