use serde::{Deserialize, Serialize};

use crate::state::{
    Bookmark, DownloadItem, HistoryEntry, QuickSite, SearchEngine, Settings, TabSnapshot,
};

#[derive(Debug, Clone, Deserialize)]
pub struct ViewportRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub visible: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum IpcCommand {
    Ready,
    // Tabs
    NewTab { url: Option<String> },
    SwitchTab { tab_id: u64 },
    CloseTab { tab_id: u64 },
    DuplicateTab { tab_id: u64 },
    TogglePinTab { tab_id: u64 },
    // Navigation
    Navigate { input: String, tab_id: Option<u64> },
    GoBack,
    GoForward,
    Reload,
    GoHome,
    // Layout sync (prevents WebView2 airspace overlap)
    SetViewport { rect: ViewportRect },
    // Sidebar / panels
    SetPanel { panel: Option<String> },
    // Bookmarks
    ToggleBookmark,
    AddBookmark { title: String, url: String, folder: Option<String> },
    DeleteBookmark { id: u64 },
    // History
    ClearHistory,
    DeleteHistory { id: u64 },
    // Quick sites
    AddQuickSite { title: String, url: String },
    DeleteQuickSite { id: u64 },
    // Downloads
    OpenDownload { path: String },
    OpenDownloadsFolder,
    ClearDownloads,
    // Settings
    UpdateSettings { settings: Settings },
    // Zoom
    ZoomIn,
    ZoomOut,
    ZoomReset,
    // Window controls (native Windows behavior)
    WindowMinimize,
    WindowToggleMaximize,
    WindowClose,
    WindowStartDrag,
    ToggleFullscreen,
    // DevTools
    OpenDevTools,
}

#[derive(Debug, Clone, Serialize)]
pub struct StatePayload {
    pub tabs: Vec<TabSnapshot>,
    pub active_tab_id: u64,
    pub active_is_bookmarked: bool,
    pub bookmarks: Vec<Bookmark>,
    pub history: Vec<HistoryEntry>,
    pub downloads: Vec<DownloadItem>,
    pub quick_sites: Vec<QuickSite>,
    pub settings: Settings,
    pub search_engines: Vec<SearchEngine>,
    pub is_maximized: bool,
    pub is_fullscreen: bool,
    pub active_panel: Option<String>,
    pub status_message: String,
    pub app_version: String,
}
