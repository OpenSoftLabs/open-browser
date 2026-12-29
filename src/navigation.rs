use url::Url;

use crate::config::{
    BOOKMARKS_URL, DOWNLOADS_URL, EXTENSIONS_URL, HISTORY_URL, HOME_URL, SETTINGS_URL,
};
use crate::state::SecurityState;

pub fn is_internal_url(url: &str) -> bool {
    url.starts_with("open://")
}

pub fn internal_panel_name(url: &str) -> Option<&'static str> {
    match url.trim_end_matches('/') {
        HOME_URL => Some("home"),
        BOOKMARKS_URL => Some("bookmarks"),
        HISTORY_URL => Some("history"),
        DOWNLOADS_URL => Some("downloads"),
        EXTENSIONS_URL => Some("extensions"),
        SETTINGS_URL => Some("settings"),
        _ => None,
    }
}

pub fn classify_security(url: &str) -> SecurityState {
    if is_internal_url(url) || url.is_empty() {
        SecurityState::Internal
    } else if url.starts_with("https://") {
        SecurityState::Secure
    } else {
        SecurityState::Insecure
    }
}

pub fn resolve_input(raw: &str, search_template: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return HOME_URL.to_string();
    }
    if is_internal_url(trimmed) {
        return trimmed.to_lowercase();
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") || trimmed.starts_with("file://") {
        return trimmed.to_string();
    }
    // Check if input looks like a domain / IP / localhost
    let has_whitespace = trimmed.chars().any(char::is_whitespace);
    if !has_whitespace {
        if trimmed.eq_ignore_ascii_case("localhost") || trimmed.starts_with("localhost:") {
            return format!("http://{trimmed}");
        }
        if let Ok(parsed) = Url::parse(&format!("https://{trimmed}")) {
            if let Some(host) = parsed.host_str() {
                if host.contains('.') || host.parse::<std::net::Ipv4Addr>().is_ok() {
                    return parsed.to_string();
                }
            }
        }
    }
    let encoded = percent_encode_query(trimmed);
    search_template.replace("{query}", &encoded)
}

pub fn display_title_for_url(url: &str) -> String {
    if let Some(panel) = internal_panel_name(url) {
        return match panel {
            "home" => "Open Browser".to_string(),
            "bookmarks" => "Bookmarks".to_string(),
            "history" => "History".to_string(),
            "downloads" => "Downloads".to_string(),
            "extensions" => "Extensions".to_string(),
            "settings" => "Settings".to_string(),
            _ => "Open Browser".to_string(),
        };
    }
    if let Ok(parsed) = Url::parse(url) {
        if let Some(host) = parsed.host_str() {
            return host.trim_start_matches("www.").to_string();
        }
    }
    if url.is_empty() {
        "Open Browser".to_string()
    } else {
        url.to_string()
    }
}

pub fn favicon_url_for(url: &str) -> Option<String> {
    if is_internal_url(url) {
        return None;
    }
    let parsed = Url::parse(url).ok()?;
    let host = parsed.host_str()?;
    Some(format!("https://www.google.com/s2/favicons?domain={host}&sz=32"))
}

fn percent_encode_query(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 16);
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push('+'),
            _ => {
                out.push('%');
                out.push_str(&format!("{b:02X}"));
            }
        }
    }
    out
}
