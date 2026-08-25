use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ResizeMode {
    Percent { value: f64 },
    MaxSide { px: u32 },
    Exact {
        w: u32,
        h: u32,
        #[serde(rename = "keepRatio")]
        keep_ratio: bool,
    },
    None,
}

/// 按规则计算新尺寸；返回 None 表示不需要缩放。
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

    #[test]
    fn deserializes_frontend_camel_case_json() {
        // 前端发送的 JSON 字段名为 camelCase（keepRatio）
        let mode: ResizeMode = serde_json::from_str(
            r#"{"kind":"exact","w":200,"h":200,"keepRatio":true}"#,
        )
        .unwrap();
        assert!(matches!(
            mode,
            ResizeMode::Exact { w: 200, h: 200, keep_ratio: true }
        ));
    }
}
