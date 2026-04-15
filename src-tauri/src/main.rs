#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod desk_icons;
mod read_link;
mod tray_manage;
use tauri::{generate_handler, Emitter, Manager};

/// 注册桌面快捷键：Alt+L 切换桌面图标，Alt+Q 切换窗口显示
fn register_desktop_shortcuts(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    use tauri_plugin_global_shortcut::{
        Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState,
    };

    // Alt+L: 切换桌面图标显示/隐藏
    let alt_l: Shortcut = Shortcut::new(Some(Modifiers::ALT), Code::KeyL);
    // Alt+Q: 切换窗口显示/隐藏
    let alt_q: Shortcut = Shortcut::new(Some(Modifiers::ALT), Code::KeyQ);

    // 注册全局快捷键插件 + 处理事件
    app.handle().plugin(
        tauri_plugin_global_shortcut::Builder::new()
            .with_handler(move |_app, shortcut, event| match event.state() {
                ShortcutState::Pressed => {
                    if shortcut == &alt_l {
                        desk_icons::toggle_desktop_icons(_app.clone());
                    }
                    if shortcut == &alt_q {
                        if let Some(window) = _app.get_webview_window("main") {
                            let is_visible = window.is_visible().unwrap_or(false);
                            let is_focused = window.is_focused().unwrap_or(false);
                            let is_top = window.is_always_on_top().unwrap_or(false);

                            if is_top {
                                // 隐藏 或 失焦 → 显示
                                if !is_visible {
                                    let _ = window.show();
                                    let _ = window.set_focus();
                                } else {
                                    // 正常聚焦 → 隐藏
                                    let _ = window.hide();
                                    _app.emit("win-hide", true).ok();
                                }
                            } else {
                                // 隐藏 或 失焦 → 显示
                                if !is_visible || !is_focused {
                                    let _ = window.show();
                                    let _ = window.set_focus();
                                } else {
                                    // 正常聚焦 → 隐藏
                                    let _ = window.hide();
                                    _app.emit("win-hide", true).ok();
                                }
                            }
                        }
                    }
                }
                ShortcutState::Released => {}
            })
            .build(),
    )?;
    // 注册快捷键生效
    app.global_shortcut().register(alt_l)?;
    app.global_shortcut().register(alt_q)?;

    Ok(())
}

#[tauri::command]
async fn open_exe(path: &str) -> Result<(), String> {
    open::that(path).map_err(|e| format!("打开失败：{}", e))?;

    Ok(())
}

// 限制窗口在屏幕内
fn constrain_window(window: &tauri::WebviewWindow) {
    let Ok(win_size) = window.outer_size() else {
        return;
    };
    let Ok(mut pos) = window.outer_position() else {
        return;
    };
    let Ok(Some(monitor)) = window.current_monitor() else {
        return;
    };

    let mon_pos = monitor.position();
    let mon_size = monitor.size();

    let win_w = win_size.width as i32;
    let win_h = win_size.height as i32;

    pos.x = pos
        .x
        .max(mon_pos.x)
        .min(mon_pos.x + mon_size.width as i32 - win_w);
    pos.y = pos
        .y
        .max(mon_pos.y)
        .min(mon_pos.y + mon_size.height as i32 - win_h);

    let _ = window.set_position(pos);
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .invoke_handler(generate_handler![
            desk_icons::toggle_desktop_icons,
            desk_icons::is_desktop_icons_visible,
            read_link::get_file_info,
            open_exe,
        ])
        .setup(|app| {
            // 记录启动时间，用于判断窗口失焦是否为启动时的短暂失焦
            #[cfg(desktop)]
            register_desktop_shortcuts(app)?;
            let _tray = tray_manage::create_tray(app.handle());
            let window = app.get_webview_window("main").unwrap();
            let win_clone = window.clone();

            window.on_window_event(move |event| {
                if let tauri::WindowEvent::Focused(true) = event {
                    constrain_window(&win_clone);
                }
            });

            #[cfg(debug_assertions)]
            {
                // 调试模式下打开开发者工具
                let window = app.get_webview_window("main").unwrap();
                window.open_devtools();
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
