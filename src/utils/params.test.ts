import { describe, expect, it } from 'vitest';
import { validateParams } from './params';
import type { OutputFormat, ResizeMode } from '../types';

function base(mode: ResizeMode, format: OutputFormat = 'jpeg', targetSizeKb: number | null = null) {
  return { mode, format, quality: 80, targetSizeKb };
}

describe('validateParams', () => {
  it('接受合法的百分比', () => {
    expect(validateParams(base({ kind: 'percent', value: 50 }))).toBeNull();
    expect(validateParams(base({ kind: 'percent', value: 200 }))).toBeNull();
  });

  it('拒绝非法百分比', () => {
    expect(validateParams(base({ kind: 'percent', value: 0 }))).not.toBeNull();
    expect(validateParams(base({ kind: 'percent', value: -5 }))).not.toBeNull();
  });

  it('拒绝非法最长边与精确尺寸', () => {
    expect(validateParams(base({ kind: 'maxSide', px: 0 }))).not.toBeNull();
    expect(validateParams(base({ kind: 'exact', w: 0, h: 100, keepRatio: true }))).not.toBeNull();
  });

  it('拒绝质量越界', () => {
    const p = base({ kind: 'none' });
    expect(validateParams({ ...p, quality: 0 })).not.toBeNull();
    expect(validateParams({ ...p, quality: 101 })).not.toBeNull();
  });

  it('PNG 输出时拒绝目标文件大小模式', () => {
    expect(validateParams(base({ kind: 'none' }, 'png', 500))).not.toBeNull();
    expect(validateParams(base({ kind: 'none' }, 'jpeg', 500))).toBeNull();
  });

  it('拒绝非正目标大小', () => {
    expect(validateParams(base({ kind: 'none' }, 'jpeg', 0))).not.toBeNull();
  });
});
