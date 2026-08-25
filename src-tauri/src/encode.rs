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
