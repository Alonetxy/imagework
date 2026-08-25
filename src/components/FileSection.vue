<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { convertFileSrc } from '@tauri-apps/api/core';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { useFileList } from '../composables/useFileList';
import { formatBytes, isImagePath } from '../types';

const { files, count, addPaths, remove, clear } = useFileList();
const notice = ref('');
let unlisten: (() => void) | null = null;

async function pickFiles() {
  const picked = await invoke<string[]>('pick_images');
  if (picked.length) await addPaths(picked);
}

function showNotice(msg: string) {
  notice.value = msg;
  setTimeout(() => (notice.value = ''), 2500);
}

onMounted(async () => {
  unlisten = await getCurrentWebview().on<{ paths: string[] }>(
    'tauri://drag-drop',
    async (event) => {
      const dropped = event.payload.paths.filter(isImagePath);
      const skipped = event.payload.paths.length - dropped.length;
      if (dropped.length) await addPaths(dropped);
      if (skipped > 0) showNotice(`已忽略 ${skipped} 个非图片文件`);
    },
  );
});

onUnmounted(() => unlisten?.());
</script>

<template>
  <section class="file-section">
    <div class="toolbar">
      <button class="primary" @click="pickFiles">添加图片</button>
      <button v-if="count > 0" @click="clear">清空全部</button>
      <span class="count" v-if="count > 0">共 {{ count }} 张</span>
      <span class="notice" v-if="notice">{{ notice }}</span>
    </div>

    <div v-if="count === 0" class="drop-hint">
      点击「添加图片」或将图片拖拽到窗口任意位置
    </div>

    <ul v-else class="file-list">
      <li v-for="f in files" :key="f.path" class="file-item">
        <img class="thumb" :src="convertFileSrc(f.path)" :alt="f.name" />
        <div class="meta">
          <div class="name" :title="f.path">{{ f.name }}</div>
          <div class="info">
            {{ f.width && f.height ? `${f.width}×${f.height}` : '—' }}
            · {{ formatBytes(f.sizeBytes) }}
          </div>
        </div>
        <button class="remove" @click="remove(f.path)">✕</button>
      </li>
    </ul>
  </section>
</template>

<style scoped>
.file-section { display: flex; flex-direction: column; gap: 12px; }
.toolbar { display: flex; align-items: center; gap: 10px; }
.count { color: #888; font-size: 13px; }
.notice { color: #b45309; font-size: 13px; }
.drop-hint {
  border: 2px dashed #ccc; border-radius: 10px; padding: 36px;
  text-align: center; color: #999;
}
.file-list {
  list-style: none; margin: 0; padding: 0;
  max-height: 260px; overflow-y: auto;
  display: flex; flex-direction: column; gap: 6px;
}
.file-item {
  display: flex; align-items: center; gap: 10px;
  padding: 6px 10px; border-radius: 8px; background: #f5f5f5;
}
.thumb { width: 44px; height: 44px; object-fit: cover; border-radius: 6px; }
.meta { flex: 1; min-width: 0; }
.name { font-size: 13px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.info { font-size: 12px; color: #777; }
.remove { border: none; background: none; cursor: pointer; color: #999; font-size: 14px; }
.remove:hover { color: #d33; }
button.primary {
  background: #2563eb; color: #fff; border: none; border-radius: 8px;
  padding: 8px 16px; cursor: pointer;
}
button.primary:hover { background: #1d4ed8; }
</style>
