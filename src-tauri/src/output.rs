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
