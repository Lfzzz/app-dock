use tauri::{AppHandle, Emitter};
use windows::core::PCSTR;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::*;

/// 获取桌面图标所在的 SysListView32 窗口句柄
/// 支持 Windows 10/11 的 Progman 和 WorkerW 两种窗口结构
fn get_desktop_icon_handle() -> HWND {
    unsafe {
        let mut hwnd = HWND::default();

        // 先找 Progman
        let progman = FindWindowExA(
            None,
            None,
            PCSTR(b"Progman\0".as_ptr()),
            PCSTR(b"Program Manager\0".as_ptr()),
        )
        .unwrap_or_default();

        if !progman.is_invalid() {
            let def_view = FindWindowExA(
                Some(progman),
                None,
                PCSTR(b"SHELLDLL_DefView\0".as_ptr()),
                PCSTR::null(),
            )
            .unwrap_or_default();

            if !def_view.is_invalid() {
                hwnd = FindWindowExA(
                    Some(def_view),
                    None,
                    PCSTR(b"SysListView32\0".as_ptr()),
                    PCSTR(b"FolderView\0".as_ptr()),
                )
                .unwrap_or_default();
            }
        }

        // Win10/11 用 WorkerW
        if hwnd.is_invalid() {
            let mut workerw = HWND::default();
            loop {
                workerw = FindWindowExA(
                    None,
                    Some(workerw),
                    PCSTR(b"WorkerW\0".as_ptr()),
                    PCSTR::null(),
                )
                .unwrap_or_default();

                if workerw.is_invalid() {
                    break;
                }

                let def_view = FindWindowExA(
                    Some(workerw),
                    None,
                    PCSTR(b"SHELLDLL_DefView\0".as_ptr()),
                    PCSTR::null(),
                )
                .unwrap_or_default();

                if !def_view.is_invalid() {
                    hwnd = FindWindowExA(
                        Some(def_view),
                        None,
                        PCSTR(b"SysListView32\0".as_ptr()),
                        PCSTR(b"FolderView\0".as_ptr()),
                    )
                    .unwrap_or_default();

                    if !hwnd.is_invalid() {
                        break;
                    }
                }
            }
        }

        hwnd
    }
}

/// 切换桌面图标显示/隐藏
#[tauri::command]
pub fn toggle_desktop_icons(app: AppHandle) {
    unsafe {
        let hwnd = get_desktop_icon_handle();
        if !hwnd.is_invalid() {
            let visible = IsWindowVisible(hwnd).as_bool();
            let _ = ShowWindow(hwnd, if visible { SW_HIDE } else { SW_SHOW });
            app.emit("icon-state-changed", !visible).ok();
        }
    }
}

/// 读取状态：直接读缓存！
#[tauri::command]
pub fn is_desktop_icons_visible() -> bool {
    unsafe {
        let hwnd = get_desktop_icon_handle();
        let visible = IsWindowVisible(hwnd).as_bool();
        return visible;
    }
}
