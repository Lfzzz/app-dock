use base64::Engine;
use file_icon_provider::get_file_icon;
use image::{DynamicImage, RgbaImage};
use lnk::encoding::WINDOWS_1252;
use lnk::ShellLink;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Serialize, Deserialize)]
pub struct FileInfo {
    pub real_path: String,   // lnk解析后的真实路径
    pub icon_base64: String, // 图标Base64
}

#[tauri::command]
pub fn get_file_info(path: &str, size: u32) -> Result<FileInfo, String> {
    let real_path = match ShellLink::open(path, WINDOWS_1252) {
        Ok(lnk) => {
            let mut res = None;

            // 正确获取相对路径（lnk 自身的 string_data）
            if let Some(relative_path) = lnk.string_data().relative_path() {
                if !relative_path.is_empty() {
                    // 解析 ..\\..\\ 为绝对路径
                    if let Ok(absolute_path) = Path::new(path)
                        .parent()
                        .ok_or_else(|| "无法获取父目录".to_string())
                        .and_then(|parent| {
                            parent
                                .join(relative_path)
                                .canonicalize()
                                .map_err(|e| e.to_string())
                        })
                    {
                        res = Some(absolute_path.to_string_lossy().to_string());
                    }
                }
            }

            // 兜底：图标路径
            if res.is_none() {
                if let Some(icon_path) = lnk.string_data().icon_location() {
                    if !icon_path.is_empty() {
                        let clean = icon_path.split(',').next().unwrap_or_default().to_string();
                        res = Some(clean);
                    }
                }
            }

            res.unwrap_or_else(|| path.to_string())
        }
        Err(_) => path.to_string(),
    };

    let icon_base64 = get_exe_icon(path, size)?;

    Ok(FileInfo {
        real_path,
        icon_base64,
    })
}

pub fn get_exe_icon(exe_path: &str, size: u32) -> Result<String, String> {
    // 将请求的尺寸转换为 u16
    let icon_size = size as u16;

    // 获取可执行文件的图标
    let icon = get_file_icon(Path::new(exe_path), icon_size)
        .map_err(|e| format!("获取图标失败: {}", e))?;

    // 转换为 RGBA 格式
    let rgba = RgbaImage::from_raw(icon.width, icon.height, icon.pixels).ok_or("图标数据无效")?;
    let img = DynamicImage::ImageRgba8(rgba);

    // 编码为 PNG 格式
    let mut png_buf = Vec::new();
    img.write_to(
        &mut std::io::Cursor::new(&mut png_buf),
        image::ImageFormat::Png,
    )
    .map_err(|e| format!("PNG 编码失败: {}", e))?;

    // Base64 编码并返回 Data URL
    let base64 = base64::engine::general_purpose::STANDARD.encode(&png_buf);
    Ok(format!("data:image/png;base64,{}", base64))
}
