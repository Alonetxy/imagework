import { ref, computed } from 'vue';
import { convertFileSrc } from '@tauri-apps/api/core';
import { isImagePath, type FileItem } from '../types';

const files = ref<FileItem[]>([]);

/** 全局单例文件列表（单页应用，跨组件共享） */
export function useFileList() {
  async function addPaths(paths: string[]) {
    for (const path of paths) {
      if (!isImagePath(path)) continue;
      if (files.value.some((f) => f.path === path)) continue;
      const item: FileItem = {
        path,
        name: path.split('/').pop() ?? path,
        sizeBytes: 0,
      };
      try {
        const resp = await fetch(convertFileSrc(path));
        const blob = await resp.blob();
        item.sizeBytes = blob.size;
        const bmp = await createImageBitmap(blob);
        item.width = bmp.width;
        item.height = bmp.height;
        bmp.close();
      } catch {
        // 元数据读取失败不阻止入列
      }
      files.value.push(item);
    }
  }

  function remove(path: string) {
    files.value = files.value.filter((f) => f.path !== path);
  }

  function clear() {
    files.value = [];
  }

  return {
    files,
    count: computed(() => files.value.length),
    addPaths,
    remove,
    clear,
  };
}
