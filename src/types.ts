export type ResizeMode =
  | { kind: 'percent'; value: number }
  | { kind: 'maxSide'; px: number }
  | { kind: 'exact'; w: number; h: number; keepRatio: boolean }
  | { kind: 'none' };

export type OutputFormat = 'keep' | 'jpeg' | 'webp' | 'png';

export type OutputTarget =
  | { kind: 'dir'; path: string }
  | { kind: 'subDir' };

export interface ProcessArgs {
  files: string[];
  resize: ResizeMode;
  format: OutputFormat;
  quality: number;
  targetSizeKb: number | null;
  output: OutputTarget;
}

export interface FailedItem {
  path: string;
  error: string;
}

export interface ProcessSummary {
  succeeded: number;
  failed: FailedItem[];
}

export interface ProgressPayload {
  done: number;
  total: number;
  filename: string;
}

export interface FileItem {
  path: string;
  name: string;
  sizeBytes: number;
  width?: number;
  height?: number;
}

/** 支持的图片扩展名（与 Rust 对话框过滤器一致） */
export const IMAGE_EXTENSIONS = ['jpg', 'jpeg', 'png', 'webp', 'gif', 'bmp'];

export function isImagePath(path: string): boolean {
  const ext = path.split('.').pop()?.toLowerCase() ?? '';
  return IMAGE_EXTENSIONS.includes(ext);
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / 1024 / 1024).toFixed(2)} MB`;
}
