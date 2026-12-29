use std::path::PathBuf;

pub const APP_NAME: &str = "Open Browser";
pub const COMPANY_NAME: &str = "Open Soft";
pub const TAGLINE: &str = "Browse Beyond Limits";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

pub const HOME_URL: &str = "open://home";
pub const BOOKMARKS_URL: &str = "open://bookmarks";
pub const HISTORY_URL: &str = "open://history";
pub const DOWNLOADS_URL: &str = "open://downloads";
pub const EXTENSIONS_URL: &str = "open://extensions";
pub const SETTINGS_URL: &str = "open://settings";

pub const DEFAULT_WIDTH: f64 = 1280.0;
pub const DEFAULT_HEIGHT: f64 = 780.0;
pub const MIN_WIDTH: f64 = 780.0;
pub const MIN_HEIGHT: f64 = 520.0;

pub const DEFAULT_SEARCH_TEMPLATE: &str = "https://www.google.com/search?q={query}";

pub fn data_dir() -> PathBuf {
    let base = dirs::data_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("OpenSoft").join("OpenBrowser")
}

pub fn webview_data_dir() -> PathBuf {
    data_dir().join("webview_profile")
}

pub fn state_file_path() -> PathBuf {
    data_dir().join("browser_data.json")
}

pub fn downloads_dir() -> PathBuf {
    dirs::download_dir().unwrap_or_else(|| data_dir().join("downloads"))
}
