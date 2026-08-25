# Image Worker 实现计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 构建基于 Tauri + Vue 3 的桌面工具：批量选择图片，按四种尺寸规则缩放、按格式/质量/目标大小压缩，输出到新位置（原图不被修改）。

**Architecture:** 前端（Vue 3 + TS + Vite）只负责 UI 与参数收集，通过 Tauri command 传文件路径；所有图片处理在 Rust 层逐张串行完成（`image` + `webp` crate），每张完成后通过 Tauri event 推送进度。

**Tech Stack:** Tauri v2、Vue 3 + TypeScript + Vite、pnpm、Rust crate：`image`、`webp`、`rfd`、`serde`

**规格文档：** `docs/superpowers/specs/2026-08-25-image-worker-design.md`

**环境要求：** Node ≥ 20、pnpm ≥ 9、Rust ≥ 1.80（本机已确认：Node 22.22.3 / pnpm 11.9.0 / rustc 1.95.0）

---

## 文件结构

```
image-worker/
├── index.html                        # Vite 入口，修改标题
├── src/                              # 前端
│   ├── main.ts                       # 模板自带
│   ├── types.ts                      # 与 Rust 契约对应的类型（Create）
│   ├── utils/params.ts               # validateParams 纯函数（Create）
│   ├── utils/params.test.ts          # Vitest 测试（Create）
│   ├── composables/useFileList.ts    # 文件列表状态 + 去重（Create）
│   ├── components/FileSection.vue    # 添加/拖拽/列表（Create）
│   ├── components/ParamsPanel.vue    # 尺寸规则/格式/质量/目标大小（Create）
│   ├── components/ExportSection.vue  # 输出目标选择/进度/结果汇总（Create）
│   └── App.vue                       # 组装三区（Rewrite）
├── src-tauri/
│   ├── Cargo.toml                    # 添加 image/webp/rfd/serde 依赖（Modify）
│   ├── tauri.conf.json               # 窗口标题与尺寸（Modify）
│   └── src/
│       ├── lib.rs                    # 注册命令（Modify）
│       ├── main.rs                   # 模板自带
│       ├── resize.rs                 # 尺寸计算纯逻辑（Create）
│       ├── encode.rs                 # 编码 + 目标大小二分搜索（Create）
│       ├── output.rs                 # 防覆盖命名 + 单张处理管线（Create）
│       └── commands.rs               # Tauri commands（Create）
└── vitest.config.ts                  # Vitest 配置（Create）
```

---

## Task 1: 脚手架初始化

**Files:**
- Create: 整个 Tauri + Vue-TS 项目骨架（由脚手架生成）
- Modify: `index.html`（标题）、`src-tauri/tauri.conf.json`（窗口）

- [ ] **Step 1: 用 create-tauri-app 生成脚手架到临时目录**

```bash
cd /Users/taoxx/dfgxworks/image-worker
pnpm create tauri-app image-worker --template vue-ts --manager pnpm --yes
```

如果报参数解析错误，改用：

```bash
pnpm create tauri-app image-worker -- --template vue-ts --manager pnpm --yes
```

Expected: 生成 `image-worker/` 子目录，包含 `src/`、`src-tauri/`、`package.json`。

- [ ] **Step 2: 把脚手架内容移入工作区根目录**

```bash
cd /Users/taoxx/dfgxworks/image-worker
mv image-worker/.gitignore . 2>/dev/null || true
mv image-worker/* .
rmdir image-worker
```

Expected: `ls` 能看到 `src/`、`src-tauri/`、`package.json`、`.gitignore`，且无 `image-worker/` 目录残留。

- [ ] **Step 3: 安装前端依赖**

```bash
cd /Users/taoxx/dfgxworks/image-worker && pnpm install
```

Expected: 依赖安装成功，无 error。

- [ ] **Step 4: 验证 Rust 侧可编译（首次会下载编译依赖，耗时数分钟）**

```bash
cd /Users/taoxx/dfgxworks/image-worker/src-tauri && cargo check
```

Expected: `Finished` 无错误。

- [ ] **Step 5: 验证前端可构建**

```bash
cd /Users/taoxx/dfgxworks/image-worker && pnpm build
```

Expected: Vite 构建成功，产出 `dist/`。

- [ ] **Step 6: 修改窗口标题与尺寸**

`src-tauri/tauri.conf.json`：找到 `"productName"` 改为 `"Image Worker"`；在 `app.windows[0]` 中设置：

```json
{
  "label": "main",
  "title": "Image Worker - 批量图片缩放与压缩",
  "width": 960,
  "height": 720,
  "minWidth": 800,
  "minHeight": 600
}
```

- [ ] **Step 7: 修改页面标题**

`index.html` 中 `<title>` 改为 `Image Worker`。

- [ ] **Step 8: 初始化 git 并提交**

```bash
cd /Users/taoxx/dfgxworks/image-worker
git init
git add -A
git commit -m "chore: scaffold tauri v2 + vue-ts app"
```

Expected: commit 成功。

---

## Task 2: Rust 依赖

**Files:**
- Modify: `src-tauri/Cargo.toml`

- [ ] **Step 1: 添加依赖**

在 `src-tauri/Cargo.toml` 的 `[dependencies]` 段追加：

```toml
image = "0.25"
webp = "0.3"
rfd = "0.15"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

注意：`tauri` 本身已在依赖中，确认其 `features` 里包含默认内容即可，不需改动。

- [ ] **Step 2: 验证依赖可解析编译**

```bash
cd /Users/taoxx/dfgxworks/image-worker/src-tauri && cargo check
```

Expected: `Finished` 无错误（webp 的 C 库编译耗时约 1-2 分钟）。

- [ ] **Step 3: 提交**

```bash
cd /Users/taoxx/dfgxworks/image-worker
git add src-tauri/Cargo.toml src-tauri/Cargo.lock
git commit -m "build: add image/webp/rfd/serde dependencies"
```

---

## Task 3: 尺寸计算模块（resize.rs）

**Files:**
- Create: `src-tauri/src/resize.rs`
- Modify: `src-tauri/src/lib.rs`（声明模块）

- [ ] **Step 1: 写失败测试**

创建 `src-tauri/src/resize.rs`，先只写测试与类型占位（此时 `compute_target_size` 尚未实现，编译会失败）：

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ResizeMode {
    Percent { value: f64 },
    MaxSide { px: u32 },
    Exact { w: u32, h: u32, keep_ratio: bool },
    None,
}

/// 按规则计算新尺寸；返回 None 表示不需要缩放。
pub fn compute_target_size(orig_w: u32, orig_h: u32, mode: &ResizeMode) -> Option<(u32, u32)> {
    unimplemented!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_scales_both_dimensions() {
        assert_eq!(
            compute_target_size(1000, 500, &ResizeMode::Percent { value: 50.0 }),
            Some((500, 250))
        );
    }

    #[test]
    fn percent_can_upscale() {
        assert_eq!(
            compute_target_size(100, 100, &ResizeMode::Percent { value: 200.0 }),
            Some((200, 200))
        );
    }

    #[test]
    fn max_side_only_downscales() {
        assert_eq!(
            compute_target_size(4000, 2000, &ResizeMode::MaxSide { px: 1000 }),
            Some((1000, 500))
        );
        // 小于阈值时不缩放
        assert_eq!(compute_target_size(800, 600, &ResizeMode::MaxSide { px: 1000 }), None);
    }

    #[test]
    fn exact_stretch_ignores_ratio() {
        assert_eq!(
            compute_target_size(1000, 500, &ResizeMode::Exact { w: 200, h: 200, keep_ratio: false }),
            Some((200, 200))
        );
    }

    #[test]
    fn exact_keep_ratio_uses_contain() {
        // 1000x500 放入 200x200：比例 0.2，结果 200x100
        assert_eq!(
            compute_target_size(1000, 500, &ResizeMode::Exact { w: 200, h: 200, keep_ratio: true }),
            Some((200, 100))
        );
        // 竖图 500x1000 放入 200x200：结果 100x200
        assert_eq!(
            compute_target_size(500, 1000, &ResizeMode::Exact { w: 200, h: 200, keep_ratio: true }),
            Some((100, 200))
        );
    }

    #[test]
    fn none_mode_returns_none() {
        assert_eq!(compute_target_size(800, 600, &ResizeMode::None), None);
    }
}
```

- [ ] **Step 2: 运行测试确认失败**

```bash
cd /Users/taoxx/dfgxworks/image-worker/src-tauri && cargo test resize::
```

Expected: 测试失败（unimplemented panic）或编译错误。

- [ ] **Step 3: 实现最小代码使测试通过**

把 `compute_target_size` 的 `unimplemented!()` 替换为：

```rust
pub fn compute_target_size(orig_w: u32, orig_h: u32, mode: &ResizeMode) -> Option<(u32, u32)> {
    match mode {
        ResizeMode::Percent { value } => {
            let w = ((orig_w as f64 * value / 100.0).round() as u32).max(1);
            let h = ((orig_h as f64 * value / 100.0).round() as u32).max(1);
            Some((w, h))
        }
        ResizeMode::MaxSide { px } => {
            let longest = orig_w.max(orig_h);
            if longest <= *px {
                return None;
            }
            let scale = *px as f64 / longest as f64;
            Some((
                ((orig_w as f64 * scale).round() as u32).max(1),
                ((orig_h as f64 * scale).round() as u32).max(1),
            ))
        }
        ResizeMode::Exact { w, h, keep_ratio } => {
            if *keep_ratio {
                let scale = (*w as f64 / orig_w as f64).min(*h as f64 / orig_h as f64);
                Some((
                    ((orig_w as f64 * scale).round() as u32).max(1),
                    ((orig_h as f64 * scale).round() as u32).max(1),
                ))
            } else {
                Some((*w, *h))
            }
        }
        ResizeMode::None => None,
    }
}
```

- [ ] **Step 4: 在 lib.rs 声明模块并运行测试**

`src-tauri/src/lib.rs` 顶部（`#[cfg_attr(mobile, tauri_mobile_entry_point)]` 之前）添加：

```rust
mod resize;
```

```bash
cd /Users/taoxx/dfgxworks/image-worker/src-tauri && cargo test resize::
```

Expected: 6 个测试全部 PASS。

- [ ] **Step 5: 提交**

```bash
cd /Users/taoxx/dfgxworks/image-worker
git add src-tauri/src/resize.rs src-tauri/src/lib.rs
git commit -m "feat(rust): resize mode size computation with unit tests"
```

---

## Task 4: 编码模块（encode.rs）

**Files:**
- Create: `src-tauri/src/encode.rs`
- Modify: `src-tauri/src/lib.rs`

- [ ] **Step 1: 写失败测试**

创建 `src-tauri/src/encode.rs`：

```rust
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::PngEncoder;
use image::{DynamicImage, ImageEncoder};

/// 输出格式（不含 Keep；Keep 由调用方解析为具体格式）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncFormat {
    Jpeg,
    Webp,
    Png,
}

/// 透明底合成白底（转 JPEG 前调用，避免黑底）。
pub fn flatten_on_white(img: &DynamicImage) -> DynamicImage {
    let rgba = img.to_rgba8();
    let mut out = image::RgbImage::new(rgba.width(), rgba.height());
    for (x, y, p) in rgba.enumerate_pixels() {
        let a = p[3] as f32 / 255.0;
        let blend = |c: u8| (c as f32 * a + 255.0 * (1.0 - a)) as u8;
        out.put_pixel(x, y, image::Rgb([blend(p[0]), blend(p[1]), blend(p[2])]));
    }
    DynamicImage::ImageRgb8(out)
}

/// 按格式与质量编码到内存缓冲。quality 取值 1-100，PNG 忽略。
pub fn encode_with_quality(img: &DynamicImage, fmt: EncFormat, quality: u8) -> Vec<u8> {
    let mut buf = Vec::new();
    match fmt {
        EncFormat::Jpeg => {
            let rgb = img.to_rgb8();
            JpegEncoder::new_with_quality(&mut buf, quality)
                .write_image(
                    rgb.as_raw(),
                    rgb.width(),
                    rgb.height(),
                    image::ExtendedColorType::Rgb8,
                )
                .expect("jpeg encode");
        }
        EncFormat::Webp => {
            let rgba = img.to_rgba8();
            let enc = webp::Encoder::from_rgba(rgba.as_raw(), rgba.width(), rgba.height());
            buf.extend_from_slice(&enc.encode(quality as f32));
        }
        EncFormat::Png => {
            let rgba = img.to_rgba8();
            PngEncoder::new(&mut buf)
                .write_image(
                    rgba.as_raw(),
                    rgba.width(),
                    rgba.height(),
                    image::ExtendedColorType::Rgba8,
                )
                .expect("png encode");
        }
    }
    buf
}

/// 二分搜索质量值，逼近 ≤ target_bytes 的最大质量。
/// 返回编码缓冲与「是否达成目标」；未达成时返回质量 1 的结果。
/// 最多 8 次迭代。
pub fn encode_to_target_size(
    img: &DynamicImage,
    fmt: EncFormat,
    target_bytes: u64,
) -> (Vec<u8>, bool) {
    let (mut lo, mut hi) = (1u8, 100u8);
    let mut best: Option<Vec<u8>> = None;
    for _ in 0..8 {
        if lo > hi {
            break;
        }
        let mid = lo + (hi - lo) / 2;
        let buf = encode_with_quality(img, fmt, mid);
        if buf.len() as u64 <= target_bytes {
            best = Some(buf);
            lo = mid + 1;
        } else {
            hi = mid - 1;
        }
    }
    match best {
        Some(buf) => (buf, true),
        None => (encode_with_quality(img, fmt, 1), false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 生成带噪点的测试图（有噪点才有压缩空间）。
    fn test_image(w: u32, h: u32) -> DynamicImage {
        let mut img = image::RgbImage::new(w, h);
        for (x, y, p) in img.enumerate_pixels_mut() {
            *p = image::Rgb([
                ((x * 7) % 256) as u8,
                ((y * 13) % 256) as u8,
                (((x + y) * 3) % 256) as u8,
            ]);
        }
        DynamicImage::ImageRgb8(img)
    }

    #[test]
    fn jpeg_lower_quality_yields_smaller_file() {
        let img = test_image(320, 240);
        let hi = encode_with_quality(&img, EncFormat::Jpeg, 90);
        let lo = encode_with_quality(&img, EncFormat::Jpeg, 10);
        assert!(lo.len() < hi.len());
    }

    #[test]
    fn png_encodes_losslessly() {
        let img = test_image(64, 64);
        let buf = encode_with_quality(&img, EncFormat::Png, 80);
        // PNG 魔数
        assert_eq!(&buf[0..4], &[0x89, 0x50, 0x4E, 0x47]);
    }

    #[test]
    fn webp_magic_bytes() {
        let img = test_image(64, 64);
        let buf = encode_with_quality(&img, EncFormat::Webp, 75);
        assert_eq!(&buf[0..4], b"RIFF");
        assert_eq!(&buf[8..12], b"WEBP");
    }

    #[test]
    fn target_size_search_meets_budget() {
        let img = test_image(640, 480);
        // 先以质量 90 编码得到参考大小，取其一半作为目标
        let full = encode_with_quality(&img, EncFormat::Jpeg, 90);
        let target = (full.len() / 2) as u64;
        let (buf, achieved) = encode_to_target_size(&img, EncFormat::Jpeg, target);
        assert!(achieved, "二分搜索应能在合理目标下达成");
        assert!(buf.len() as u64 <= target);
    }

    #[test]
    fn flatten_on_white_makes_transparent_white() {
        let mut rgba = image::RgbaImage::new(2, 2);
        rgba.put_pixel(0, 0, image::Rgba([255, 0, 0, 0])); // 全透明红
        rgba.put_pixel(1, 0, image::Rgba([255, 0, 0, 255])); // 不透明红
        let flat = flatten_on_white(&DynamicImage::ImageRgba8(rgba));
        let rgb = flat.to_rgb8();
        assert_eq!(rgb.get_pixel(0, 0).0, [255, 255, 255]);
        assert_eq!(rgb.get_pixel(1, 0).0, [255, 0, 0]);
    }
}
```

- [ ] **Step 2: 运行测试确认通过前先声明模块**

`src-tauri/src/lib.rs` 添加：

```rust
mod encode;
```

```bash
cd /Users/taoxx/dfgxworks/image-worker/src-tauri && cargo test encode::
```

说明：本模块实现与测试同步写出（编码是对第三方库的薄封装，纯函数部分已在函数体内）。此步直接验证 5 个测试全部 PASS。如有失败，先修复再进入下一步。

- [ ] **Step 3: 提交**

```bash
cd /Users/taoxx/dfgxworks/image-worker
git add src-tauri/src/encode.rs src-tauri/src/lib.rs
git commit -m "feat(rust): image encoders and target-size binary search"
```

---

## Task 5: 输出管线模块（output.rs）

**Files:**
- Create: `src-tauri/src/output.rs`
- Modify: `src-tauri/src/lib.rs`

- [ ] **Step 1: 写防覆盖命名的失败测试**

创建 `src-tauri/src/output.rs`：

```rust
use crate::encode::{encode_to_target_size, encode_with_quality, flatten_on_white, EncFormat};
use crate::resize::{compute_target_size, ResizeMode};
use image::{DynamicImage, GenericImageView};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OutputFormat {
    Keep,
    Jpeg,
    Webp,
    Png,
}

/// 防覆盖命名：name.ext 已存在时依次尝试 name_1.ext、name_2.ext …
pub fn non_conflicting_path(dir: &Path, stem: &str, ext: &str) -> PathBuf {
    let mut candidate = dir.join(format!("{stem}.{ext}"));
    let mut i = 1;
    while candidate.exists() {
        candidate = dir.join(format!("{stem}_{i}.{ext}"));
        i += 1;
    }
    candidate
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn naming_appends_suffix_on_conflict() {
        let dir = std::env::temp_dir().join(format!(
            "image_worker_test_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let first = non_conflicting_path(&dir, "photo", "jpg");
        assert_eq!(first.file_name().unwrap(), "photo.jpg");
        std::fs::write(&first, b"x").unwrap();

        let second = non_conflicting_path(&dir, "photo", "jpg");
        assert_eq!(second.file_name().unwrap(), "photo_1.jpg");
        std::fs::write(&second, b"x").unwrap();

        let third = non_conflicting_path(&dir, "photo", "jpg");
        assert_eq!(third.file_name().unwrap(), "photo_2.jpg");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
```

- [ ] **Step 2: 声明模块并运行测试**

`src-tauri/src/lib.rs` 添加 `mod output;`，然后：

```bash
cd /Users/taoxx/dfgxworks/image-worker/src-tauri && cargo test output::
```

Expected: 测试通过（该函数一次性写出即通过；如未通过先修复）。

- [ ] **Step 3: 添加单张处理管线函数**

在 `output.rs` 的 `non_conflicting_path` 之后、`#[cfg(test)]` 之前追加：

```rust
/// 单张处理：读取 → 缩放 → 编码 → 写盘。返回写出的文件路径。
pub fn process_one(
    src: &Path,
    resize: &ResizeMode,
    format: &OutputFormat,
    quality: u8,
    target_size_kb: Option<u32>,
    target_dir: &Path,
) -> Result<PathBuf, String> {
    let img = DynamicImage::from(
        image::open(src).map_err(|e| format!("读取失败: {e}"))?,
    );

    // 解析输出格式
    let src_ext = src
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let final_fmt = match format {
        OutputFormat::Jpeg => EncFormat::Jpeg,
        OutputFormat::Webp => EncFormat::Webp,
        OutputFormat::Png => EncFormat::Png,
        OutputFormat::Keep => match src_ext.as_str() {
            "jpg" | "jpeg" => EncFormat::Jpeg,
            "webp" => EncFormat::Webp,
            _ => EncFormat::Png, // png/gif/bmp 等统一按 PNG 无损重编码
        },
    };

    if target_size_kb.is_some() && final_fmt == EncFormat::Png {
        return Err("目标文件大小模式仅支持 JPEG / WebP 输出".into());
    }

    // 缩放（Lanczos3）
    let resized = match compute_target_size(img.width(), img.height(), resize) {
        Some((w, h)) => img.resize_exact(w, h, image::imageops::FilterType::Lanczos3),
        None => img,
    };

    // 转 JPEG 前合成白底
    let to_encode = if final_fmt == EncFormat::Jpeg {
        flatten_on_white(&resized)
    } else {
        resized
    };

    // 编码
    let (buf, achieved) = match target_size_kb {
        Some(kb) => encode_to_target_size(&to_encode, final_fmt, kb as u64 * 1024),
        None => (encode_with_quality(&to_encode, final_fmt, quality), true),
    };
    let _ = achieved; // 未达成目标大小也已输出最低质量结果

    // 输出扩展名：Keep 模式下 GIF/BMP 等保留原扩展名
    let out_ext = match (&format, final_fmt) {
        (OutputFormat::Keep, _) => src_ext.clone(),
        (_, EncFormat::Jpeg) => "jpg".to_string(),
        (_, EncFormat::Webp) => "webp".to_string(),
        (_, EncFormat::Png) => "png".to_string(),
    };

    let stem = src
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| "无法解析文件名".to_string())?;

    std::fs::create_dir_all(target_dir).map_err(|e| format!("创建输出目录失败: {e}"))?;
    let out_path = non_conflicting_path(target_dir, stem, &out_ext);
    std::fs::write(&out_path, &buf).map_err(|e| format!("写入失败: {e}"))?;
    Ok(out_path)
}
```

- [ ] **Step 4: 验证编译**

```bash
cd /Users/taoxx/dfgxworks/image-worker/src-tauri && cargo check && cargo test
```

Expected: 编译通过，所有测试（含前两个模块）PASS。

- [ ] **Step 5: 提交**

```bash
cd /Users/taoxx/dfgxworks/image-worker
git add src-tauri/src/output.rs src-tauri/src/lib.rs
git commit -m "feat(rust): per-image processing pipeline with collision-safe naming"
```

---

## Task 6: Tauri 命令层（commands.rs）

**Files:**
- Create: `src-tauri/src/commands.rs`
- Modify: `src-tauri/src/lib.rs`

- [ ] **Step 1: 实现命令**

创建 `src-tauri/src/commands.rs`：

```rust
use crate::output::{process_one, OutputFormat};
use crate::resize::ResizeMode;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum OutputTarget {
    Dir { path: String },
    SubDir,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessArgs {
    pub files: Vec<String>,
    pub resize: ResizeMode,
    pub format: OutputFormat,
    pub quality: u8,
    pub target_size_kb: Option<u32>,
    pub output: OutputTarget,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FailedItem {
    pub path: String,
    pub error: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessSummary {
    pub succeeded: u32,
    pub failed: Vec<FailedItem>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Progress {
    done: u32,
    total: u32,
    filename: String,
}

#[tauri::command]
pub fn pick_images() -> Result<Vec<String>, String> {
    let files = rfd::FileDialog::new()
        .set_title("选择图片")
        .add_filter(
            "图片",
            &["jpg", "jpeg", "png", "webp", "gif", "bmp"],
        )
        .pick_files()
        .unwrap_or_default();
    Ok(files.iter().map(|p| p.to_string_lossy().to_string()).collect())
}

#[tauri::command]
pub fn pick_output_dir() -> Result<Option<String>, String> {
    Ok(rfd::FileDialog::new()
        .set_title("选择输出文件夹")
        .pick_folder()
        .map(|p| p.to_string_lossy().to_string()))
}

#[tauri::command]
pub fn process_images(app: AppHandle, args: ProcessArgs) -> Result<ProcessSummary, String> {
    if args.files.is_empty() {
        return Err("没有待处理的图片".into());
    }
    let total = args.files.len() as u32;
    let mut succeeded = 0u32;
    let mut failed = Vec::new();

    for (i, f) in args.files.iter().enumerate() {
        let src = PathBuf::from(f);
        let filename = src
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| f.clone());

        let result = match &args.output {
            OutputTarget::Dir { path } => process_one(
                &src,
                &args.resize,
                &args.format,
                args.quality,
                args.target_size_kb,
                &PathBuf::from(path),
            ),
            OutputTarget::SubDir => {
                let parent = src.parent().map(|p| p.join("resized"));
                match parent {
                    Some(dir) => process_one(
                        &src,
                        &args.resize,
                        &args.format,
                        args.quality,
                        args.target_size_kb,
                        &dir,
                    ),
                    None => Err("无法确定原图所在目录".into()),
                }
            }
        };

        match result {
            Ok(_) => succeeded += 1,
            Err(error) => failed.push(FailedItem { path: f.clone(), error }),
        }

        let _ = app.emit(
            "progress",
            Progress {
                done: (i + 1) as u32,
                total,
                filename,
            },
        );
    }

    Ok(ProcessSummary { succeeded, failed })
}
```

- [ ] **Step 2: 注册命令**

修改 `src-tauri/src/lib.rs`：顶部添加 `mod commands;`（与已有的 `mod resize; mod encode; mod output;` 并列）；将 `run` 函数中的 `.invoke_handler(tauri::generate_handler![...])` 改为：

```rust
.invoke_handler(tauri::generate_handler![
    commands::pick_images,
    commands::pick_output_dir,
    commands::process_images
])
```

（删除模板示例命令 `greet` 的注册与其定义。）

- [ ] **Step 3: 验证编译与测试**

```bash
cd /Users/taoxx/dfgxworks/image-worker/src-tauri && cargo check && cargo test
```

Expected: 编译通过，全部测试 PASS。

- [ ] **Step 4: 提交**

```bash
cd /Users/taoxx/dfgxworks/image-worker
git add src-tauri/src/commands.rs src-tauri/src/lib.rs
git commit -m "feat(rust): tauri commands for dialogs and batch processing"
```

---

## Task 7: 前端类型与参数校验

**Files:**
- Create: `src/types.ts`、`src/utils/params.ts`、`src/utils/params.test.ts`、`vitest.config.ts`
- Modify: `package.json`（vitest 依赖）

- [ ] **Step 1: 安装 vitest**

```bash
cd /Users/taoxx/dfgxworks/image-worker && pnpm add -D vitest
```

在 `package.json` 的 `scripts` 中添加：

```json
"test": "vitest run"
```

- [ ] **Step 2: 创建类型定义**

创建 `src/types.ts`：

```ts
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
```

- [ ] **Step 3: 写失败测试**

创建 `src/utils/params.test.ts`：

```ts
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
```

创建 `vitest.config.ts`：

```ts
import { defineConfig } from 'vitest/config';

export default defineConfig({
  test: { environment: 'node' },
});
```

- [ ] **Step 4: 运行测试确认失败**

```bash
cd /Users/taoxx/dfgxworks/image-worker && pnpm test
```

Expected: FAIL（`validateParams` 模块不存在）。

- [ ] **Step 5: 实现 validateParams 使测试通过**

创建 `src/utils/params.ts`：

```ts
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
```

- [ ] **Step 6: 运行测试确认通过**

```bash
cd /Users/taoxx/dfgxworks/image-worker && pnpm test
```

Expected: 6 个测试全部 PASS。

- [ ] **Step 7: 提交**

```bash
cd /Users/taoxx/dfgxworks/image-worker
git add package.json pnpm-lock.yaml vitest.config.ts src/types.ts src/utils
git commit -m "feat(web): shared types and params validation with tests"
```

---

## Task 8: 文件列表状态（useFileList）

**Files:**
- Create: `src/composables/useFileList.ts`

- [ ] **Step 1: 实现 composable**

创建 `src/composables/useFileList.ts`：

```ts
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
```

- [ ] **Step 2: 验证类型检查**

```bash
cd /Users/taoxx/dfgxworks/image-worker && pnpm build
```

Expected: 构建成功（vue-tsc 类型检查通过）。

- [ ] **Step 3: 提交**

```bash
cd /Users/taoxx/dfgxworks/image-worker
git add src/composables
git commit -m "feat(web): shared file list composable with dedupe"
```

---

## Task 9: 文件区组件（FileSection）

**Files:**
- Create: `src/components/FileSection.vue`

- [ ] **Step 1: 实现组件**

创建 `src/components/FileSection.vue`：

```vue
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
```

- [ ] **Step 2: 验证构建**

```bash
cd /Users/taoxx/dfgxworks/image-worker && pnpm build
```

Expected: 构建成功。

- [ ] **Step 3: 提交**

```bash
cd /Users/taoxx/dfgxworks/image-worker
git add src/components/FileSection.vue
git commit -m "feat(web): file section with picker, drag-drop and list"
```

---

## Task 10: 参数面板组件（ParamsPanel）

**Files:**
- Create: `src/components/ParamsPanel.vue`

- [ ] **Step 1: 实现组件**

创建 `src/components/ParamsPanel.vue`。参数状态通过 `defineModel` 风格的 props/emit 由父组件持有（父组件在 Task 12 组装）：

```vue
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
```

- [ ] **Step 2: 验证构建**

```bash
cd /Users/taoxx/dfgxworks/image-worker && pnpm build
```

Expected: 构建成功。

- [ ] **Step 3: 提交**

```bash
cd /Users/taoxx/dfgxworks/image-worker
git add src/components/ParamsPanel.vue
git commit -m "feat(web): params panel with resize modes, format, quality, target size"
```

---

## Task 11: 导出区组件（ExportSection）

**Files:**
- Create: `src/components/ExportSection.vue`

- [ ] **Step 1: 实现组件**

创建 `src/components/ExportSection.vue`。导出编排逻辑在父组件（Task 12），本组件负责：输出目标选择、导出按钮、进度与结果展示。

```vue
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
      <div class="bar">
        <div
          class="bar-fill"
          :style="{ width: progress ? `${(progress.done / progress.total) * 100}%` : '0%' }"
        ></div>
      </div>
      <p v-if="progress">
        处理中 {{ progress.done }}/{{ progress.total }}：{{ progress.filename }}
      </p>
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
.progress p { font-size: 13px; color: #555; }
.summary { font-size: 13px; }
.summary.hasError p { color: #b45309; }
.summary ul { margin: 6px 0 0; padding-left: 20px; max-height: 120px; overflow-y: auto; }
.summary li { color: #b45309; }
</style>
```

- [ ] **Step 2: 验证构建**

```bash
cd /Users/taoxx/dfgxworks/image-worker && pnpm build
```

Expected: 构建成功。

- [ ] **Step 3: 提交**

```bash
cd /Users/taoxx/dfgxworks/image-worker
git add src/components/ExportSection.vue
git commit -m "feat(web): export section with progress bar and result summary"
```

---

## Task 12: 组装 App 与清理模板

**Files:**
- Modify: `src/App.vue`（重写）、`src/style.css`（清理）、`index.html`（已改）

- [ ] **Step 1: 重写 App.vue**

将 `src/App.vue` 完整替换为：

```vue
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
```

- [ ] **Step 2: 清理模板样式**

将 `src/style.css` 完整替换为最小全局样式：

```css
:root {
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
  color: #1f2937;
}

body {
  margin: 0;
  background: #fafafa;
}
```

- [ ] **Step 3: 验证构建与测试**

```bash
cd /Users/taoxx/dfgxworks/image-worker && pnpm build && pnpm test
```

Expected: 构建成功，全部测试 PASS。

- [ ] **Step 4: 提交**

```bash
cd /Users/taoxx/dfgxworks/image-worker
git add src/App.vue src/style.css
git commit -m "feat(web): assemble app with export orchestration"
```

---

## Task 13: 端到端手动验证

**Files:** 无代码改动，仅验证。

- [ ] **Step 1: 启动开发模式**

```bash
cd /Users/taoxx/dfgxworks/image-worker && pnpm tauri dev
```

Expected: 桌面窗口打开，标题「Image Worker - 批量图片缩放与压缩」，首次编译约 2-5 分钟。

- [ ] **Step 2: 准备测试素材**

在 `~/Desktop` 放 2 张测试图（任意 JPG 与一张带透明通道的 PNG）。

- [ ] **Step 3: 按以下清单逐项验证**

| # | 操作 | 预期 |
|---|---|---|
| 1 | 点击「添加图片」选择 2 张图 | 列表显示缩略图、尺寸、大小 |
| 2 | 再次选择同一张图 | 不重复添加 |
| 3 | 拖入一个 .txt 文件 | 被忽略并显示提示 |
| 4 | 百分比 50 → 导出到指定文件夹 | 输出图宽高各为原来一半 |
| 5 | 限制最长边 100 → 对大图导出 | 最长边 ≤100，比例不变 |
| 6 | 指定 200×200 保持比例 → 对 1000×500 图导出 | 输出 200×100 |
| 7 | 转 JPEG → 对透明 PNG 导出 | 透明区域为白底，无黑底 |
| 8 | 转 WebP、质量 50 → 导出 | 输出 .webp 文件，可正常打开 |
| 9 | 勾选目标大小 100KB → 对大图导出 | 输出文件 ≤100KB |
| 10 | 格式选 PNG + 勾选目标大小 | 面板/校验提示不支持 |
| 11 | 同名重复导出两次 | 第二次生成 `_1` 后缀文件 |
| 12 | 「导出到原目录下 resized/」 | 原图旁生成 `resized/` 子目录，原图未改动 |
| 13 | 导出期间 | 按钮禁用，进度条更新 |

- [ ] **Step 4: 全部通过后提交最终状态（如有修复）**

```bash
cd /Users/taoxx/dfgxworks/image-worker
git add -A && git status
# 有改动才提交：
git commit -m "fix: manual e2e verification fixes" || true
```

---

## 自审记录

- **规格覆盖**：四种尺寸模式（Task 3）、格式转换 + 保持原格式（Task 5 `OutputFormat::Keep`）、质量滑块（Task 10）、目标文件大小二分搜索（Task 4）、双输出目标（Task 6 `OutputTarget`）、防覆盖命名（Task 5）、进度事件（Task 6）、失败不中断 + 汇总（Task 6/11）、拖拽 + 去重 + 非图片过滤（Task 8/9）、GIF 静帧/HEIC 限制提示（Task 10 面板脚注）、白底合成（Task 4 `flatten_on_white`）、Lanczos3（Task 5）、Rust 单测 + 前端纯函数测试（Task 3-5、7）——全覆盖。
- **占位符扫描**：无 TBD/TODO，所有代码步骤均含完整代码。
- **类型一致性**：`ResizeMode` / `OutputFormat` / `ProcessArgs` / `ProcessSummary` / `ProgressPayload` 在 Rust（Task 3/5/6）与 TS（Task 7）中字段名一致（serde camelCase ↔ TS camelCase）；`validateParams`（Task 7）与 App.vue 调用（Task 12）签名一致；组件 `defineModel` 属性与 App.vue 的 `v-model:target-size-kb` 对应。
