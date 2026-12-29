#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod ipc;
mod navigation;
mod state;
mod storage;
mod win_native;

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Command;

use chrono::Utc;
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::window::{Fullscreen, Window, WindowBuilder};
use wry::http::{header::CONTENT_TYPE, Response};
use wry::{PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder};

use crate::config::{
    downloads_dir, webview_data_dir, APP_NAME, DEFAULT_HEIGHT, DEFAULT_WIDTH, HOME_URL, MIN_HEIGHT,
    MIN_WIDTH,
};
use crate::ipc::{IpcCommand, ViewportRect};
use crate::navigation::{
    display_title_for_url, favicon_url_for, internal_panel_name, is_internal_url, resolve_input,
};
use crate::state::{Bookmark, BrowserState, QuickSite, TabMeta};

// Embedded UI and official Open Browser logo assets
const UI_HTML: &str = include_str!("../ui/index.html");
const UI_CSS: &str = include_str!("../ui/styles.css");
const UI_JS: &str = include_str!("../ui/app.js");
const LOGO_PNG: &[u8] = include_bytes!("../assets/logo.png");
const LOGO_ICON_PNG: &[u8] = include_bytes!("../assets/logo-icon.png");

#[derive(Debug)]
enum UserEvent {
    Ipc(String),
    TabNavigating { tab_id: u64, url: String },
    TabLoaded { tab_id: u64, url: String },
    TabTitleChanged { tab_id: u64, title: String },
    OpenInNewTab { url: String },
    DownloadStarted { url: String, path: String },
    DownloadCompleted { url: String, path: Option<String>, success: bool },
}

fn push_state(chrome: &WebView, state: &BrowserState) {
    let payload = state.build_sync_payload();
    if let Ok(json) = serde_json::to_string(&payload) {
        let script = format!("window.__OPEN_BROWSER_STATE__ && window.__OPEN_BROWSER_STATE__({json});");
        let _ = chrome.evaluate_script(&script);
    }
}

fn apply_layout(
    window: &Window,
    chrome: &WebView,
    tab_webviews: &HashMap<u64, WebView>,
    state: &BrowserState,
    viewport: &ViewportRect,
) {
    let size = window.inner_size();
    let scale = window.scale_factor();
    let logical_w = (size.width as f64 / scale).max(1.0);
    let logical_h = (size.height as f64 / scale).max(1.0);

    let _ = chrome.set_bounds(Rect {
        position: LogicalPosition::new(0.0, 0.0).into(),
        size: LogicalSize::new(logical_w, logical_h).into(),
    });

    let active_is_internal = state
        .active_tab()
        .map(|t| is_internal_url(&t.url))
        .unwrap_or(true);
    let show_content =
        viewport.visible && !active_is_internal && state.active_panel.is_none() && viewport.width > 10.0 && viewport.height > 10.0;

    let content_rect = Rect {
        position: LogicalPosition::new(viewport.x.max(0.0), viewport.y.max(0.0)).into(),
        size: LogicalSize::new(viewport.width.max(1.0), viewport.height.max(1.0)).into(),
    };

    for (tab_id, wv) in tab_webviews {
        if *tab_id == state.active_tab_id && show_content {
            let _ = wv.set_bounds(content_rect);
            let _ = wv.set_visible(true);
        } else {
            let _ = wv.set_visible(false);
        }
    }
}

fn create_tab_webview(
    window: &Window,
    web_context: &mut WebContext,
    proxy: EventLoopProxy<UserEvent>,
    tab_id: u64,
    initial_url: &str,
    zoom: f64,
    viewport: &ViewportRect,
) -> Option<WebView> {
    let p_nav = proxy.clone();
    let p_load = proxy.clone();
    let p_title = proxy.clone();
    let p_new_win = proxy.clone();
    let p_dl_start = proxy.clone();
    let p_dl_done = proxy.clone();

    let rect = Rect {
        position: LogicalPosition::new(viewport.x.max(0.0), viewport.y.max(0.0)).into(),
        size: LogicalSize::new(viewport.width.max(200.0), viewport.height.max(200.0)).into(),
    };

    let builder = WebViewBuilder::with_web_context(web_context)
        .with_bounds(rect)
        .with_url(initial_url)
        .with_visible(false)
        .with_devtools(true)
        .with_clipboard(true)
        .with_user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 OpenBrowser/1.0")
        .with_navigation_handler(move |url| {
            let _ = p_nav.send_event(UserEvent::TabNavigating {
                tab_id,
                url: url.clone(),
            });
            true
        })
        .with_on_page_load_handler(move |event, url| match event {
            PageLoadEvent::Started => {
                let _ = p_load.send_event(UserEvent::TabNavigating { tab_id, url });
            }
            PageLoadEvent::Finished => {
                let _ = p_load.send_event(UserEvent::TabLoaded { tab_id, url });
            }
        })
        .with_document_title_changed_handler(move |title| {
            let _ = p_title.send_event(UserEvent::TabTitleChanged { tab_id, title });
        })
        .with_new_window_req_handler(move |url| {
            let _ = p_new_win.send_event(UserEvent::OpenInNewTab { url });
            false
        })
        .with_download_started_handler(move |url, dest| {
            let fname = dest
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("download")
                .to_string();
            let dir = downloads_dir();
            let _ = std::fs::create_dir_all(&dir);
            let target = unique_download_path(&dir, &fname);
            *dest = target.clone();
            let _ = p_dl_start.send_event(UserEvent::DownloadStarted {
                url,
                path: target.to_string_lossy().to_string(),
            });
            true
        })
        .with_download_completed_handler(move |url, path, success| {
            let _ = p_dl_done.send_event(UserEvent::DownloadCompleted {
                url,
                path: path.map(|p| p.to_string_lossy().to_string()),
                success,
            });
        });

    match builder.build_as_child(window) {
        Ok(wv) => {
            if (zoom - 1.0).abs() > 0.01 {
                let _ = wv.zoom(zoom);
            }
            Some(wv)
        }
        Err(err) => {
            eprintln!("[Open Browser] Failed to create child WebView2 for tab {tab_id}: {err}");
            None
        }
    }
}

fn unique_download_path(dir: &PathBuf, filename: &str) -> PathBuf {
    let candidate = dir.join(filename);
    if !candidate.exists() {
        return candidate;
    }
    let stem = candidate
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("download");
    let ext = candidate
        .extension()
        .and_then(|s| s.to_str())
        .map(|e| format!(".{e}"))
        .unwrap_or_default();
    for i in 1..1000 {
        let next = dir.join(format!("{stem} ({i}){ext}"));
        if !next.exists() {
            return next;
        }
    }
    candidate
}

fn navigate_tab(
    window: &Window,
    web_context: &mut WebContext,
    proxy: &EventLoopProxy<UserEvent>,
    tab_webviews: &mut HashMap<u64, WebView>,
    state: &mut BrowserState,
    viewport: &ViewportRect,
    tab_id: u64,
    raw_input: &str,
    record_back: bool,
) {
    let template = state.search_template();
    let target = resolve_input(raw_input, &template);

    let zoom = state
        .tabs
        .iter()
        .find(|t| t.id == tab_id)
        .map(|t| t.zoom)
        .unwrap_or(state.data.settings.default_zoom);

    if let Some(tab) = state.tab_mut(tab_id) {
        if record_back && !tab.url.is_empty() && tab.url != target {
            tab.back_stack.push(tab.url.clone());
            tab.forward_stack.clear();
        }
        tab.url = target.clone();
        tab.title = display_title_for_url(&target);
        tab.favicon = favicon_url_for(&target);
        tab.loading = !is_internal_url(&target);
    }

    if is_internal_url(&target) {
        state.active_panel = internal_panel_name(&target)
            .filter(|p| *p != "home")
            .map(|s| s.to_string());
    } else {
        state.active_panel = None;
        if let Some(wv) = tab_webviews.get(&tab_id) {
            let _ = wv.load_url(&target);
        } else if let Some(wv) = create_tab_webview(
            window,
            web_context,
            proxy.clone(),
            tab_id,
            &target,
            zoom,
            viewport,
        ) {
            tab_webviews.insert(tab_id, wv);
            if let Some(tab) = state.tab_mut(tab_id) {
                tab.has_webview = true;
            }
        }
    }
}

fn spawn_new_tab(
    window: &Window,
    web_context: &mut WebContext,
    proxy: &EventLoopProxy<UserEvent>,
    tab_webviews: &mut HashMap<u64, WebView>,
    state: &mut BrowserState,
    viewport: &ViewportRect,
    url: Option<String>,
) {
    let tab_id = state.alloc_tab_id();
    let target = url
        .map(|u| resolve_input(&u, &state.search_template()))
        .unwrap_or_else(|| HOME_URL.to_string());
    let title = display_title_for_url(&target);
    let mut tab = TabMeta::new(tab_id, target.clone(), title, state.data.settings.default_zoom);
    tab.favicon = favicon_url_for(&target);
    state.tabs.push(tab);
    state.active_tab_id = tab_id;
    state.active_panel = None;

    if !is_internal_url(&target) {
        if let Some(wv) = create_tab_webview(
            window,
            web_context,
            proxy.clone(),
            tab_id,
            &target,
            state.data.settings.default_zoom,
            viewport,
        ) {
            tab_webviews.insert(tab_id, wv);
            if let Some(t) = state.tab_mut(tab_id) {
                t.has_webview = true;
                t.loading = true;
            }
        }
    }
}

fn serve_protocol(uri: &str) -> Response<std::borrow::Cow<'static, [u8]>> {
    let path = uri
        .trim_start_matches("http://openbrowser.localhost")
        .trim_start_matches("openbrowser://localhost")
        .trim_start_matches("openbrowser://")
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
        .status(if path == "" || path == "/" || path == "/index.html" || path == "/styles.css" || path == "/app.js" || path == "/logo.png" || path == "/logo-icon.png" {
            200
        } else {
            404
        })
        .header(CONTENT_TYPE, mime)
        .body(std::borrow::Cow::Borrowed(body))
        .unwrap()
}

fn main() {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let icon = win_native::load_window_icon();
    let window = WindowBuilder::new()
        .with_title(APP_NAME)
        .with_inner_size(LogicalSize::new(DEFAULT_WIDTH, DEFAULT_HEIGHT))
        .with_min_inner_size(LogicalSize::new(MIN_WIDTH, MIN_HEIGHT))
        .with_decorations(false)
        .with_resizable(true)
        .with_window_icon(icon)
        .build(&event_loop)
        .expect("Failed to create Open Browser window");

    win_native::apply_window_style(&window);

    let profile_dir = webview_data_dir();
    let _ = std::fs::create_dir_all(&profile_dir);
    let mut web_context = WebContext::new(Some(profile_dir));

    let ipc_proxy = proxy.clone();
    let shell_size = window.inner_size();
    let scale = window.scale_factor();
    let init_w = (shell_size.width as f64 / scale).max(DEFAULT_WIDTH);
    let init_h = (shell_size.height as f64 / scale).max(DEFAULT_HEIGHT);

    let chrome_webview = WebViewBuilder::with_web_context(&mut web_context)
        .with_bounds(Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: LogicalSize::new(init_w, init_h).into(),
        })
        .with_background_color((13, 15, 18, 255))
        .with_devtools(true)
        .with_custom_protocol("openbrowser".into(), |_id, req| {
            serve_protocol(&req.uri().to_string())
        })
        .with_url("openbrowser://localhost/index.html")
        .with_ipc_handler(move |req| {
            let _ = ipc_proxy.send_event(UserEvent::Ipc(req.body().to_string()));
        })
        .build_as_child(&window)
        .expect("Failed to initialize WebView2 shell");

    let persisted = storage::load_data();
    let mut state = BrowserState::new(persisted);
    let mut tab_webviews: HashMap<u64, WebView> = HashMap::new();
    let mut viewport = ViewportRect {
        x: 78.0,
        y: 86.0,
        width: (init_w - 78.0).max(100.0),
        height: (init_h - 86.0 - 28.0).max(100.0),
        visible: false,
    };

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => {
                    storage::save_data(&state.data);
                    *control_flow = ControlFlow::Exit;
                }
                WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                    let is_max = window.is_maximized();
                    if state.is_maximized != is_max {
                        state.is_maximized = is_max;
                        push_state(&chrome_webview, &state);
                    }
                    apply_layout(&window, &chrome_webview, &tab_webviews, &state, &viewport);
                }
                _ => {}
            },
            Event::UserEvent(user_event) => match user_event {
                UserEvent::Ipc(raw) => {
                    let Ok(cmd) = serde_json::from_str::<IpcCommand>(&raw) else {
                        return;
                    };
                    let mut should_save = false;
                    let mut should_push = true;

                    match cmd {
                        IpcCommand::Ready => {
                            state.is_maximized = window.is_maximized();
                        }
                        IpcCommand::NewTab { url } => {
                            spawn_new_tab(
                                &window,
                                &mut web_context,
                                &proxy,
                                &mut tab_webviews,
                                &mut state,
                                &viewport,
                                url,
                            );
                        }
                        IpcCommand::SwitchTab { tab_id } => {
                            if state.tabs.iter().any(|t| t.id == tab_id) {
                                state.active_tab_id = tab_id;
                                state.active_panel = None;
                            }
                        }
                        IpcCommand::CloseTab { tab_id } => {
                            if state.tabs.len() == 1 {
                                // Closing last tab resets it to Home rather than killing window unexpectedly
                                let home = state.data.settings.home_page.clone();
                                tab_webviews.remove(&tab_id);
                                if let Some(t) = state.tab_mut(tab_id) {
                                    t.url = home;
                                    t.title = "Open Browser".to_string();
                                    t.favicon = None;
                                    t.loading = false;
                                    t.has_webview = false;
                                    t.back_stack.clear();
                                    t.forward_stack.clear();
                                }
                            } else if let Some(idx) = state.tabs.iter().position(|t| t.id == tab_id) {
                                state.tabs.remove(idx);
                                tab_webviews.remove(&tab_id);
                                if state.active_tab_id == tab_id {
                                    let next_idx = idx.min(state.tabs.len() - 1);
                                    state.active_tab_id = state.tabs[next_idx].id;
                                }
                            }
                        }
                        IpcCommand::DuplicateTab { tab_id } => {
                            if let Some(url) = state.tabs.iter().find(|t| t.id == tab_id).map(|t| t.url.clone()) {
                                spawn_new_tab(
                                    &window,
                                    &mut web_context,
                                    &proxy,
                                    &mut tab_webviews,
                                    &mut state,
                                    &viewport,
                                    Some(url),
                                );
                            }
                        }
                        IpcCommand::TogglePinTab { tab_id } => {
                            if let Some(t) = state.tab_mut(tab_id) {
                                t.pinned = !t.pinned;
                            }
                        }
                        IpcCommand::Navigate { input, tab_id } => {
                            let target_tab = tab_id.unwrap_or(state.active_tab_id);
                            navigate_tab(
                                &window,
                                &mut web_context,
                                &proxy,
                                &mut tab_webviews,
                                &mut state,
                                &viewport,
                                target_tab,
                                &input,
                                true,
                            );
                        }
                        IpcCommand::GoBack => {
                            let active_id = state.active_tab_id;
                            let prev = state.tab_mut(active_id).and_then(|t| {
                                let p = t.back_stack.pop()?;
                                t.forward_stack.push(t.url.clone());
                                Some(p)
                            });
                            if let Some(prev_url) = prev {
                                navigate_tab(
                                    &window,
                                    &mut web_context,
                                    &proxy,
                                    &mut tab_webviews,
                                    &mut state,
                                    &viewport,
                                    active_id,
                                    &prev_url,
                                    false,
                                );
                            }
                        }
                        IpcCommand::GoForward => {
                            let active_id = state.active_tab_id;
                            let next = state.tab_mut(active_id).and_then(|t| {
                                let n = t.forward_stack.pop()?;
                                t.back_stack.push(t.url.clone());
                                Some(n)
                            });
                            if let Some(next_url) = next {
                                navigate_tab(
                                    &window,
                                    &mut web_context,
                                    &proxy,
                                    &mut tab_webviews,
                                    &mut state,
                                    &viewport,
                                    active_id,
                                    &next_url,
                                    false,
                                );
                            }
                        }
                        IpcCommand::Reload => {
                            let active_id = state.active_tab_id;
                            if let Some(wv) = tab_webviews.get(&active_id) {
                                let _ = wv.evaluate_script("location.reload();");
                                if let Some(t) = state.tab_mut(active_id) {
                                    t.loading = true;
                                }
                            }
                        }
                        IpcCommand::GoHome => {
                            let active_id = state.active_tab_id;
                            let home = state.data.settings.home_page.clone();
                            state.active_panel = None;
                            navigate_tab(
                                &window,
                                &mut web_context,
                                &proxy,
                                &mut tab_webviews,
                                &mut state,
                                &viewport,
                                active_id,
                                &home,
                                true,
                            );
                        }
                        IpcCommand::SetViewport { rect } => {
                            viewport = rect;
                            should_push = false;
                        }
                        IpcCommand::SetPanel { panel } => {
                            state.active_panel = panel.filter(|p| p != "home");
                        }
                        IpcCommand::ToggleBookmark => {
                            if let Some(active) = state.active_tab().cloned() {
                                if !is_internal_url(&active.url) {
                                    if let Some(idx) = state
                                        .data
                                        .bookmarks
                                        .iter()
                                        .position(|b| b.url.eq_ignore_ascii_case(&active.url))
                                    {
                                        state.data.bookmarks.remove(idx);
                                        state.status_message = "Bookmark removed".to_string();
                                    } else {
                                        let id = state.alloc_id();
                                        state.data.bookmarks.insert(
                                            0,
                                            Bookmark {
                                                id,
                                                title: active.title,
                                                url: active.url,
                                                folder: "General".to_string(),
                                                created_at: Utc::now().timestamp(),
                                            },
                                        );
                                        state.status_message = "Added to Bookmarks".to_string();
                                    }
                                    should_save = true;
                                }
                            }
                        }
                        IpcCommand::AddBookmark { title, url, folder } => {
                            let resolved = resolve_input(&url, &state.search_template());
                            if !is_internal_url(&resolved) {
                                let id = state.alloc_id();
                                state.data.bookmarks.insert(
                                    0,
                                    Bookmark {
                                        id,
                                        title: if title.trim().is_empty() {
                                            display_title_for_url(&resolved)
                                        } else {
                                            title.trim().to_string()
                                        },
                                        url: resolved,
                                        folder: folder.unwrap_or_else(|| "General".to_string()),
                                        created_at: Utc::now().timestamp(),
                                    },
                                );
                                should_save = true;
                            }
                        }
                        IpcCommand::DeleteBookmark { id } => {
                            state.data.bookmarks.retain(|b| b.id != id);
                            should_save = true;
                        }
                        IpcCommand::ClearHistory => {
                            state.data.history.clear();
                            should_save = true;
                        }
                        IpcCommand::DeleteHistory { id } => {
                            state.data.history.retain(|h| h.id != id);
                            should_save = true;
                        }
                        IpcCommand::AddQuickSite { title, url } => {
                            let resolved = resolve_input(&url, &state.search_template());
                            let id = state.alloc_id();
                            state.data.quick_sites.push(QuickSite {
                                id,
                                title: if title.trim().is_empty() {
                                    display_title_for_url(&resolved)
                                } else {
                                    title.trim().to_string()
                                },
                                url: resolved,
                                icon_key: "globe".to_string(),
                            });
                            should_save = true;
                        }
                        IpcCommand::DeleteQuickSite { id } => {
                            state.data.quick_sites.retain(|q| q.id != id);
                            should_save = true;
                        }
                        IpcCommand::OpenDownload { path } => {
                            #[cfg(windows)]
                            let _ = Command::new("explorer").arg(&path).spawn();
                            should_push = false;
                        }
                        IpcCommand::OpenDownloadsFolder => {
                            let dir = downloads_dir();
                            let _ = std::fs::create_dir_all(&dir);
                            #[cfg(windows)]
                            let _ = Command::new("explorer").arg(&dir).spawn();
                            should_push = false;
                        }
                        IpcCommand::ClearDownloads => {
                            state.data.downloads.clear();
                            should_save = true;
                        }
                        IpcCommand::UpdateSettings { settings } => {
                            state.data.settings = settings;
                            should_save = true;
                        }
                        IpcCommand::ZoomIn => {
                            let active_id = state.active_tab_id;
                            if let Some(tab) = state.tab_mut(active_id) {
                                tab.zoom = (tab.zoom + 0.1).min(2.5);
                                let z = tab.zoom;
                                if let Some(wv) = tab_webviews.get(&active_id) {
                                    let _ = wv.zoom(z);
                                }
                            }
                        }
                        IpcCommand::ZoomOut => {
                            let active_id = state.active_tab_id;
                            if let Some(tab) = state.tab_mut(active_id) {
                                tab.zoom = (tab.zoom - 0.1).max(0.5);
                                let z = tab.zoom;
                                if let Some(wv) = tab_webviews.get(&active_id) {
                                    let _ = wv.zoom(z);
                                }
                            }
                        }
                        IpcCommand::ZoomReset => {
                            let active_id = state.active_tab_id;
                            if let Some(tab) = state.tab_mut(active_id) {
                                tab.zoom = 1.0;
                                if let Some(wv) = tab_webviews.get(&active_id) {
                                    let _ = wv.zoom(1.0);
                                }
                            }
                        }
                        IpcCommand::WindowMinimize => {
                            window.set_minimized(true);
                            should_push = false;
                        }
                        IpcCommand::WindowToggleMaximize => {
                            let next = !window.is_maximized();
                            window.set_maximized(next);
                            state.is_maximized = next;
                        }
                        IpcCommand::WindowClose => {
                            storage::save_data(&state.data);
                            *control_flow = ControlFlow::Exit;
                            return;
                        }
                        IpcCommand::WindowStartDrag => {
                            let _ = window.drag_window();
                            should_push = false;
                        }
                        IpcCommand::ToggleFullscreen => {
                            state.is_fullscreen = !state.is_fullscreen;
                            if state.is_fullscreen {
                                window.set_fullscreen(Some(Fullscreen::Borderless(None)));
                            } else {
                                window.set_fullscreen(None);
                            }
                        }
                        IpcCommand::OpenDevTools => {
                            let active_id = state.active_tab_id;
                            if let Some(wv) = tab_webviews.get(&active_id) {
                                wv.open_devtools();
                            } else {
                                chrome_webview.open_devtools();
                            }
                            should_push = false;
                        }
                    }

                    if should_save {
                        storage::save_data(&state.data);
                    }
                    apply_layout(&window, &chrome_webview, &tab_webviews, &state, &viewport);
                    if should_push {
                        push_state(&chrome_webview, &state);
                    }
                }
                UserEvent::TabNavigating { tab_id, url } => {
                    if let Some(tab) = state.tab_mut(tab_id) {
                        if !url.is_empty() && url != tab.url && !is_internal_url(&url) {
                            if !is_internal_url(&tab.url) && !tab.url.is_empty() && tab.back_stack.last() != Some(&tab.url) {
                                tab.back_stack.push(tab.url.clone());
                            }
                            tab.url = url.clone();
                            tab.favicon = favicon_url_for(&url);
                        }
                        tab.loading = true;
                    }
                    push_state(&chrome_webview, &state);
                }
                UserEvent::TabLoaded { tab_id, url } => {
                    let mut history_pair: Option<(String, String)> = None;
                    if let Some(tab) = state.tab_mut(tab_id) {
                        if !url.is_empty() && !is_internal_url(&url) {
                            tab.url = url.clone();
                            tab.favicon = favicon_url_for(&url);
                            if tab.title.is_empty() {
                                tab.title = display_title_for_url(&url);
                            }
                            history_pair = Some((url, tab.title.clone()));
                        }
                        tab.loading = false;
                    }
                    if let Some((u, t)) = history_pair {
                        state.record_history(&u, &t);
                        storage::save_data(&state.data);
                    }
                    push_state(&chrome_webview, &state);
                }
                UserEvent::TabTitleChanged { tab_id, title } => {
                    if let Some(tab) = state.tab_mut(tab_id) {
                        if !title.trim().is_empty() {
                            tab.title = title.clone();
                            let url = tab.url.clone();
                            if let Some(h) = state.data.history.iter_mut().find(|h| h.url == url) {
                                h.title = title;
                            }
                        }
                    }
                    push_state(&chrome_webview, &state);
                }
                UserEvent::OpenInNewTab { url } => {
                    spawn_new_tab(
                        &window,
                        &mut web_context,
                        &proxy,
                        &mut tab_webviews,
                        &mut state,
                        &viewport,
                        Some(url),
                    );
                    apply_layout(&window, &chrome_webview, &tab_webviews, &state, &viewport);
                    push_state(&chrome_webview, &state);
                }
                UserEvent::DownloadStarted { url, path } => {
                    let filename = std::path::Path::new(&path)
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("download")
                        .to_string();
                    state.add_download(filename.clone(), url, path);
                    state.status_message = format!("Downloading {filename}...");
                    storage::save_data(&state.data);
                    push_state(&chrome_webview, &state);
                }
                UserEvent::DownloadCompleted { url, path, success } => {
                    state.finish_download(&url, success, path);
                    state.status_message = if success {
                        "Download complete".to_string()
                    } else {
                        "Download failed".to_string()
                    };
                    storage::save_data(&state.data);
                    push_state(&chrome_webview, &state);
                }
            },
            _ => {}
        }
    });
}
