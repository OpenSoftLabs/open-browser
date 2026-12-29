use chrono::Utc;
use serde::{Deserialize, Serialize};

use crate::config::{DEFAULT_SEARCH_TEMPLATE, HOME_URL};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SecurityState {
    Secure,
    Insecure,
    Internal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabSnapshot {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub favicon: Option<String>,
    pub loading: bool,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub security: SecurityState,
    pub zoom: f64,
    pub is_internal: bool,
    pub pinned: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub folder: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub visited_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DownloadStatus {
    InProgress,
    Completed,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadItem {
    pub id: u64,
    pub filename: String,
    pub url: String,
    pub path: String,
    pub status: DownloadStatus,
    pub started_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickSite {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub icon_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchEngine {
    pub id: String,
    pub name: String,
    pub template: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub search_engine_id: String,
    pub home_page: String,
    pub restore_tabs: bool,
    pub show_bookmarks_bar: bool,
    pub show_status_bar: bool,
    pub show_sidebar: bool,
    pub default_zoom: f64,
    pub city: String,
    pub block_trackers: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            search_engine_id: "google".to_string(),
            home_page: HOME_URL.to_string(),
            restore_tabs: false,
            show_bookmarks_bar: false,
            show_status_bar: true,
            show_sidebar: true,
            default_zoom: 1.0,
            city: "Cairo, Egypt".to_string(),
            block_trackers: true,
        }
    }
}

pub fn available_search_engines() -> Vec<SearchEngine> {
    vec![
        SearchEngine {
            id: "google".to_string(),
            name: "Google".to_string(),
            template: DEFAULT_SEARCH_TEMPLATE.to_string(),
        },
        SearchEngine {
            id: "duckduckgo".to_string(),
            name: "DuckDuckGo".to_string(),
            template: "https://duckduckgo.com/?q={query}".to_string(),
        },
        SearchEngine {
            id: "bing".to_string(),
            name: "Bing".to_string(),
            template: "https://www.bing.com/search?q={query}".to_string(),
        },
        SearchEngine {
            id: "brave".to_string(),
            name: "Brave Search".to_string(),
            template: "https://search.brave.com/search?q={query}".to_string(),
        },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedData {
    pub next_id: u64,
    pub bookmarks: Vec<Bookmark>,
    pub history: Vec<HistoryEntry>,
    pub downloads: Vec<DownloadItem>,
    pub quick_sites: Vec<QuickSite>,
    pub settings: Settings,
}

impl Default for PersistedData {
    fn default() -> Self {
        let now = Utc::now().timestamp();
        Self {
            next_id: 20,
            bookmarks: vec![
                Bookmark {
                    id: 1,
                    title: "GitHub".to_string(),
                    url: "https://github.com".to_string(),
                    folder: "Work".to_string(),
                    created_at: now,
                },
                Bookmark {
                    id: 2,
                    title: "Wikipedia".to_string(),
                    url: "https://www.wikipedia.org".to_string(),
                    folder: "Reference".to_string(),
                    created_at: now,
                },
                Bookmark {
                    id: 3,
                    title: "YouTube".to_string(),
                    url: "https://www.youtube.com".to_string(),
                    folder: "Media".to_string(),
                    created_at: now,
                },
            ],
            history: Vec::new(),
            downloads: Vec::new(),
            quick_sites: vec![
                QuickSite {
                    id: 10,
                    title: "YouTube".to_string(),
                    url: "https://www.youtube.com".to_string(),
                    icon_key: "youtube".to_string(),
                },
                QuickSite {
                    id: 11,
                    title: "Google".to_string(),
                    url: "https://www.google.com".to_string(),
                    icon_key: "google".to_string(),
                },
                QuickSite {
                    id: 12,
                    title: "GitHub".to_string(),
                    url: "https://github.com".to_string(),
                    icon_key: "github".to_string(),
                },
                QuickSite {
                    id: 13,
                    title: "Open Soft".to_string(),
                    url: "https://github.com".to_string(),
                    icon_key: "opensoft".to_string(),
                },
                QuickSite {
                    id: 14,
                    title: "Wikipedia".to_string(),
                    url: "https://www.wikipedia.org".to_string(),
                    icon_key: "wikipedia".to_string(),
                },
            ],
            settings: Settings::default(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct TabMeta {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub favicon: Option<String>,
    pub loading: bool,
    pub back_stack: Vec<String>,
    pub forward_stack: Vec<String>,
    pub zoom: f64,
    pub pinned: bool,
    pub has_webview: bool,
}

impl TabMeta {
    pub fn new(id: u64, url: String, title: String, default_zoom: f64) -> Self {
        Self {
            id,
            title,
            url,
            favicon: None,
            loading: false,
            back_stack: Vec::new(),
            forward_stack: Vec::new(),
            zoom: default_zoom,
            pinned: false,
            has_webview: false,
        }
    }

    pub fn to_snapshot(&self) -> TabSnapshot {
        let is_internal = crate::navigation::is_internal_url(&self.url);
        TabSnapshot {
            id: self.id,
            title: self.title.clone(),
            url: self.url.clone(),
            favicon: self.favicon.clone(),
            loading: self.loading,
            can_go_back: !self.back_stack.is_empty(),
            can_go_forward: !self.forward_stack.is_empty(),
            security: crate::navigation::classify_security(&self.url),
            zoom: self.zoom,
            is_internal,
            pinned: self.pinned,
        }
    }
}

pub struct BrowserState {
    pub tabs: Vec<TabMeta>,
    pub active_tab_id: u64,
    pub data: PersistedData,
    pub is_maximized: bool,
    pub is_fullscreen: bool,
    pub active_panel: Option<String>,
    pub status_message: String,
    next_tab_id: u64,
}

impl BrowserState {
    pub fn new(data: PersistedData) -> Self {
        let default_zoom = data.settings.default_zoom;
        let first_tab = TabMeta::new(1, HOME_URL.to_string(), "Open Browser".to_string(), default_zoom);
        Self {
            tabs: vec![first_tab],
            active_tab_id: 1,
            data,
            is_maximized: false,
            is_fullscreen: false,
            active_panel: None,
            status_message: String::new(),
            next_tab_id: 2,
        }
    }

    pub fn alloc_id(&mut self) -> u64 {
        let id = self.data.next_id;
        self.data.next_id += 1;
        id
    }

    pub fn alloc_tab_id(&mut self) -> u64 {
        let id = self.next_tab_id;
        self.next_tab_id += 1;
        id
    }

    pub fn active_tab(&self) -> Option<&TabMeta> {
        self.tabs.iter().find(|t| t.id == self.active_tab_id)
    }

    pub fn active_tab_mut(&mut self) -> Option<&mut TabMeta> {
        self.tabs.iter_mut().find(|t| t.id == self.active_tab_id)
    }

    pub fn tab_mut(&mut self, tab_id: u64) -> Option<&mut TabMeta> {
        self.tabs.iter_mut().find(|t| t.id == tab_id)
    }

    pub fn search_template(&self) -> String {
        let id = &self.data.settings.search_engine_id;
        available_search_engines()
            .into_iter()
            .find(|e| &e.id == id)
            .map(|e| e.template)
            .unwrap_or_else(|| DEFAULT_SEARCH_TEMPLATE.to_string())
    }

    pub fn is_bookmarked(&self, url: &str) -> bool {
        self.data.bookmarks.iter().any(|b| b.url.eq_ignore_ascii_case(url))
    }

    pub fn record_history(&mut self, url: &str, title: &str) {
        if crate::navigation::is_internal_url(url) || url.is_empty() || url == "about:blank" {
            return;
        }
        // Avoid duplicating consecutive identical entries
        if let Some(last) = self.data.history.first_mut() {
            if last.url == url {
                if !title.is_empty() && title != url {
                    last.title = title.to_string();
                }
                last.visited_at = Utc::now().timestamp();
                return;
            }
        }
        let id = self.alloc_id();
        self.data.history.insert(
            0,
            HistoryEntry {
                id,
                title: if title.is_empty() {
                    crate::navigation::display_title_for_url(url)
                } else {
                    title.to_string()
                },
                url: url.to_string(),
                visited_at: Utc::now().timestamp(),
            },
        );
        if self.data.history.len() > 500 {
            self.data.history.truncate(500);
        }
    }

    pub fn add_download(&mut self, filename: String, url: String, path: String) -> u64 {
        let id = self.alloc_id();
        self.data.downloads.insert(
            0,
            DownloadItem {
                id,
                filename,
                url,
                path,
                status: DownloadStatus::InProgress,
                started_at: Utc::now().timestamp(),
            },
        );
        if self.data.downloads.len() > 200 {
            self.data.downloads.truncate(200);
        }
        id
    }

    pub fn finish_download(&mut self, url: &str, success: bool, path: Option<String>) {
        if let Some(item) = self
            .data
            .downloads
            .iter_mut()
            .find(|d| d.url == url && matches!(d.status, DownloadStatus::InProgress))
        {
            item.status = if success {
                DownloadStatus::Completed
            } else {
                DownloadStatus::Failed
            };
            if let Some(p) = path {
                item.path = p;
            }
        }
    }

    pub fn build_sync_payload(&self) -> crate::ipc::StatePayload {
        let active_is_bookmarked = self
            .active_tab()
            .map(|t| self.is_bookmarked(&t.url))
            .unwrap_or(false);
        crate::ipc::StatePayload {
            tabs: self.tabs.iter().map(|t| t.to_snapshot()).collect(),
            active_tab_id: self.active_tab_id,
            active_is_bookmarked,
            bookmarks: self.data.bookmarks.clone(),
            history: self.data.history.clone(),
            downloads: self.data.downloads.clone(),
            quick_sites: self.data.quick_sites.clone(),
            settings: self.data.settings.clone(),
            search_engines: available_search_engines(),
            is_maximized: self.is_maximized,
            is_fullscreen: self.is_fullscreen,
            active_panel: self.active_panel.clone(),
            status_message: self.status_message.clone(),
            app_version: crate::config::APP_VERSION.to_string(),
        }
    }
}
