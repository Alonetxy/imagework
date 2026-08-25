# Image Worker 设计文档

批量图片调整尺寸与压缩工具，基于 Tauri + Vue 3 + Rust。

## 概述

桌面端工具：批量选择图片 → 配置尺寸规则与压缩参数 → 输出到新位置。原图始终不被修改。

- **目标平台**：macOS 为主
- **前端**：Vue 3 + TypeScript + Vite
- **后端**：Tauri（Rust），图片处理全部在 Rust 层完成
- **Rust 依赖**：`image`（编解码/缩放）、`webp`（高质量 WebP 编码）、`rfd`（原生文件/文件夹选择对话框）、`serde`

## 技术方案决策

**方案 A（已选）：Rust 后端处理。** 用 `image` crate 做解码/缩放/编码，前端只负责 UI。性能最好、编码质量最高；按目标文件大小压缩可通过二分搜索质量值实现。

被否决的替代方案：

- 方案 B：前端 Canvas 处理。实现简单但性能与编码质量受 WebView 限制。
- 方案 C：混合（静图走 Rust、动图 GIF 走 Canvas 保动画）。功能最全但双管线复杂度高，工具阶段不值得。

**已知限制**（需在 UI 中明示）：

- GIF 输出为静帧（第一帧），`image` crate 的 GIF 编码不支持多帧
- 不支持 HEIC

## 总体架构

```
┌─────────────────────────────────────────────┐
│  前端 (Vue 3 + TS + Vite)                    │
│  ├─ 文件选择区（多选 + 拖拽）                    │
│  ├─ 文件列表（缩略图、尺寸、大小、单条删除）        │
│  ├─ 参数面板（尺寸规则 / 格式 / 质量）             │
│  └─ 导出进度条 + 结果汇总                        │
└──────────────┬──────────────────────────────┘
               │ Tauri Commands (invoke)
┌──────────────▼──────────────────────────────┐
│  Rust 后端 (src-tauri)                       │
│  ├─ commands.rs  — pick_images / pick_output │
│  │                 _dir / process_images     │
│  ├─ pipeline.rs  — 读取→缩放→编码→写盘          │
│  └─ 依赖: image / webp / rfd / serde          │
└─────────────────────────────────────────────┘
```

关键约束：

- 所有图片处理在 Rust 层**逐张串行**完成，每完成一张通过 Tauri event（`progress`）向前端推送进度
- 前端不传输图片二进制数据，只传文件路径；缩略图用 `convertFileSrc` 直接加载本地文件
- 原图只读，输出写到新位置

## UI 与操作流程

单页面布局，从上到下三个区域。

### ① 文件区

- 「添加图片」按钮（调起系统多选对话框）+ 支持拖拽图片到列表区
- 列表项：缩略图、文件名、原始尺寸（宽×高）、原始大小、删除按钮；支持「清空全部」
- 去重：同一路径重复添加会被忽略

### ② 参数面板

**尺寸规则**（单选切换，四种模式）：

| 模式 | 参数 | 说明 |
|---|---|---|
| 百分比缩放 | 百分比数值 | 1–100 缩小，也可 >100 放大 |
| 限制最长边 | 像素值 | 等比缩小，不放大 |
| 指定宽×高 | 宽、高 + 「保持比例」勾选 | 保持时按 contain 方式等比适配（完整放入指定宽×高内，以缩放比更小的维度为准）；不保持则强制拉伸到精确宽×高 |
| 原尺寸 | 无 | 不改尺寸，仅压缩 |

**输出格式**：保持原格式 / JPEG / WebP / PNG（单选）。

**质量滑块**：1–100，仅对 JPEG / WebP 生效，PNG 时禁用。

**目标文件大小模式**（可选勾选）：勾选后隐藏质量滑块，输入目标 KB 数。仅对最终输出为 JPEG / WebP 的情况生效（通过二分搜索质量值逼近目标大小）；当「保持原格式且原图为 PNG」时该选项禁用并提示。

### ③ 导出区

- 「导出」按钮 → 弹选择：输出到指定文件夹，或每张图原目录下的 `resized/` 子文件夹
- 导出时显示进度条（第 x/N 张）
- 单张失败不中断，结束后汇总：成功数、失败数及失败原因
- 文件名防覆盖：输出文件名 = `原名` + 选定扩展名；目标已存在时追加 `_1`、`_2`…

## 命令接口与数据流

### Tauri Commands

```rust
// 打开系统多选对话框，返回选中文件的绝对路径列表
#[command] fn pick_images() -> Result<Vec<String>, String>

// 打开文件夹选择对话框，返回选中的目录路径
#[command] fn pick_output_dir() -> Result<Option<String>, String>

// 批量处理。逐张处理，每张完成后 emit "progress" 事件
#[command] fn process_images(app: AppHandle, args: ProcessArgs)
    -> Result<ProcessSummary, String>

struct ProcessArgs {
    files: Vec<String>,          // 输入图片路径
    resize: ResizeMode,          // Percent{value} | MaxSide{px}
                                 // | Exact{w, h, keep_ratio} | None
    format: OutputFormat,        // Keep | Jpeg | Webp | Png
    quality: u8,                 // 1-100
    target_size_kb: Option<u32>, // 目标文件大小模式，设置时忽略 quality
    output: OutputTarget,        // Dir{path} | SubDir("resized")
}

struct ProcessSummary {
    succeeded: u32,
    failed: Vec<FailedItem>,     // { path, error }
}
```

**事件**：`"progress"` → `{ done: u32, total: u32, filename: String }`

### 数据流

前端收集路径与参数 → `process_images` → Rust 逐张「读取 → 按模式计算新尺寸 → resize → 按格式/质量编码 → 防覆盖命名写盘」→ 每张完成 emit 进度 → 返回汇总。

### 处理细节

- **缩放算法**：Lanczos3（质量最好，批量场景速度可接受）
- **目标文件大小**：对 JPEG / WebP 在 quality 1–100 间二分搜索（内存编码试算，不落盘），≤8 次迭代找到 ≤ 目标的最大质量；仍超目标时以最低质量结果输出并在汇总里标注
- **Keep 格式**：按原图格式判定输出格式；GIF / BMP 等源选 Keep 时保持原格式重编码
- **透明通道**：转 JPEG 时透明区域填充白色背景，避免黑底

## 错误处理

- 单张失败（格式不支持、解码失败、写盘失败、目标文件大小模式遇到 PNG）**不中断批量**，记入 `failed` 列表，结束后在结果区展示文件名 + 原因
- 输出目录不可写 / 用户取消选择目录 → 整体报错提示，不开始处理
- 前端导出期间禁用「导出」按钮与参数修改，防止中途变更
- 非图片文件：`pick_images` 对话框按扩展名过滤；拖拽进入的非图片文件前端直接忽略并轻提示

## 测试

- **Rust 侧单元测试**（针对 `pipeline` 核心纯逻辑）：
  - 四种尺寸模式的新尺寸计算（含保持比例适配、不放大策略）
  - 防覆盖命名逻辑
  - 目标大小二分搜索（用内存缓冲验证输出 ≤ 目标）
- **前端侧**：不引入自动化测试框架；参数校验逻辑收敛在少量纯函数中保持可测，手动验证为主

## 项目脚手架

- `pnpm create tauri-app`（Vue + TypeScript 模板）
- Rust 依赖：`image`、`webp`、`rfd`、`serde`
