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
