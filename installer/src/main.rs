#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod engine;

use std::borrow::Cow;
use std::path::PathBuf;
use std::thread;

use serde::{Deserialize, Serialize};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Icon, WindowBuilder};
use wry::http::{header::CONTENT_TYPE, Response};
use wry::WebViewBuilder;

use crate::engine::{
    default_install_dir, launch_browser, run_install, run_uninstall, InstallOptions, ProgressEvent,
    APP_NAME, APP_VERSION,
};

const UI_HTML: &str = include_str!("../ui/index.html");
const UI_CSS: &str = include_str!("../ui/styles.css");
const UI_JS: &str = include_str!("../ui/app.js");
const LOGO_PNG: &[u8] = include_bytes!("../../assets/logo.png");
const LOGO_ICON_PNG: &[u8] = include_bytes!("../../assets/logo-icon.png");

#[derive(Debug)]
enum UserEvent {
    Ipc(String),
    Progress(ProgressEvent),
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum SetupCmd {
    Ready,
    StartInstall { options: InstallOptions },
    StartUninstall,
    Launch { exe_path: String },
    Minimize,
    Close,
    StartDrag,
}

#[derive(Debug, Serialize)]
struct InitPayload {
    mode: String,
    version: String,
    default_dir: String,
    payload_size_mb: String,
}

fn load_icon() -> Option<Icon> {
    let img = image::load_from_memory(LOGO_ICON_PNG).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    Icon::from_rgba(img.into_raw(), w, h).ok()
}

#[cfg(windows)]
fn apply_dark_frame(window: &tao::window::Window) {
    use tao::platform::windows::WindowExtWindows;
    use windows_sys::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE,
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
    };
    let hwnd = window.hwnd() as isize;
    if hwnd == 0 {
        return;
    }
    unsafe {
        let dark: i32 = 1;
        let _ = DwmSetWindowAttribute(
            hwnd as _,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            &dark as *const _ as *const _,
            std::mem::size_of::<i32>() as u32,
        );
        let round: i32 = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            hwnd as _,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            &round as *const _ as *const _,
            std::mem::size_of::<i32>() as u32,
        );
        let border: u32 = 0x00342B26;
        let _ = DwmSetWindowAttribute(
            hwnd as _,
            DWMWA_BORDER_COLOR as u32,
            &border as *const _ as *const _,
            std::mem::size_of::<u32>() as u32,
        );
    }
}

fn serve_asset(uri: &str) -> Response<Cow<'static, [u8]>> {
    let path = uri
        .trim_start_matches("http://setup.localhost")
        .trim_start_matches("setup://localhost")
        .trim_start_matches("setup://")
        .split('?')
        .next()
        .unwrap_or("/");

    let (body, mime): (&'static [u8], &'static str) = match path {
        "" | "/" | "/index.html" => (UI_HTML.as_bytes(), "text/html; charset=utf-8"),
        "/styles.css" => (UI_CSS.as_bytes(), "text/css; charset=utf-8"),
        "/app.js" => (UI_JS.as_bytes(), "application/javascript; charset=utf-8"),
        "/logo.png" => (LOGO_PNG, "image/png"),
        "/logo-icon.png" => (LOGO_ICON_PNG, "image/png"),
        _ => (b"Not Found", "text/plain; charset=utf-8"),
    };

    Response::builder()
        .status(200)
        .header(CONTENT_TYPE, mime)
        .body(Cow::Borrowed(body))
        .unwrap()
}

fn main() {
    let is_uninstall = std::env::args().any(|a| a.eq_ignore_ascii_case("--uninstall"));
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let title = if is_uninstall {
        format!("Uninstall {APP_NAME}")
    } else {
        format!("{APP_NAME} Setup")
    };

    let window = WindowBuilder::new()
        .with_title(&title)
        .with_inner_size(LogicalSize::new(660.0, 450.0))
        .with_resizable(false)
        .with_decorations(false)
        .with_window_icon(load_icon())
        .build(&event_loop)
        .expect("Failed to create installer window");

    #[cfg(windows)]
    apply_dark_frame(&window);

    let ipc_proxy = proxy.clone();
    let webview = WebViewBuilder::new()
        .with_background_color((11, 13, 16, 255))
        .with_custom_protocol("setup".into(), |_id, req| serve_asset(&req.uri().to_string()))
        .with_url("setup://localhost/index.html")
        .with_ipc_handler(move |req| {
            let _ = ipc_proxy.send_event(UserEvent::Ipc(req.body().to_string()));
        })
        .build(&window)
        .expect("Failed to initialize installer WebView2");

    let default_dir = default_install_dir();
    let uninstall_dir: PathBuf = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| default_dir.clone());

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent { event, .. } => {
                if let WindowEvent::CloseRequested = event {
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::UserEvent(ue) => match ue {
                UserEvent::Ipc(raw) => {
                    let Ok(cmd) = serde_json::from_str::<SetupCmd>(&raw) else {
                        return;
                    };
                    match cmd {
                        SetupCmd::Ready => {
                            let payload = InitPayload {
                                mode: if is_uninstall { "uninstall" } else { "install" }.to_string(),
                                version: APP_VERSION.to_string(),
                                default_dir: default_dir.to_string_lossy().to_string(),
                                payload_size_mb: format!(
                                    "{:.1}",
                                    engine::APP_EXE_BYTES.len() as f64 / (1024.0 * 1024.0)
                                ),
                            };
                            if let Ok(json) = serde_json::to_string(&payload) {
                                let _ = webview.evaluate_script(&format!(
                                    "window.__SETUP_INIT__ && window.__SETUP_INIT__({json});"
                                ));
                            }
                        }
                        SetupCmd::StartInstall { options } => {
                            let p = proxy.clone();
                            thread::spawn(move || {
                                run_install(&options, |ev| {
                                    let _ = p.send_event(UserEvent::Progress(ev));
                                });
                            });
                        }
                        SetupCmd::StartUninstall => {
                            let p = proxy.clone();
                            let target = uninstall_dir.clone();
                            thread::spawn(move || {
                                run_uninstall(&target, |ev| {
                                    let _ = p.send_event(UserEvent::Progress(ev));
                                });
                            });
                        }
                        SetupCmd::Launch { exe_path } => {
                            launch_browser(&exe_path);
                            *control_flow = ControlFlow::Exit;
                        }
                        SetupCmd::Minimize => window.set_minimized(true),
                        SetupCmd::Close => *control_flow = ControlFlow::Exit,
                        SetupCmd::StartDrag => {
                            let _ = window.drag_window();
                        }
                    }
                }
                UserEvent::Progress(ev) => {
                    if let Ok(json) = serde_json::to_string(&ev) {
                        let _ = webview.evaluate_script(&format!(
                            "window.__SETUP_PROGRESS__ && window.__SETUP_PROGRESS__({json});"
                        ));
                    }
                }
            },
            _ => {}
        }
    });
}
