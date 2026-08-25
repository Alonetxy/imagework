import type { OutputFormat, ResizeMode } from '../types';

export interface ParamsInput {
  mode: ResizeMode;
  format: OutputFormat;
  quality: number;
  targetSizeKb: number | null;
}

/** 校验参数，合法返回 null，非法返回错误信息 */
export function validateParams(p: ParamsInput): string | null {
  switch (p.mode.kind) {
    case 'percent':
      if (!(p.mode.value > 0)) return '百分比必须大于 0';
      break;
    case 'maxSide':
      if (!(p.mode.px >= 1)) return '最长边至少 1 像素';
      break;
    case 'exact':
      if (!(p.mode.w >= 1) || !(p.mode.h >= 1)) return '宽和高都必须至少 1 像素';
      break;
  }
  if (p.targetSizeKb === null) {
    if (!(p.quality >= 1 && p.quality <= 100)) return '质量必须在 1-100 之间';
  } else {
    if (!(p.targetSizeKb > 0)) return '目标大小必须大于 0 KB';
    if (p.format === 'png') return 'PNG 为无损格式，不支持目标文件大小模式';
  }
  return null;
}
