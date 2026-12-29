use std::fs;

use crate::config::{data_dir, state_file_path};
use crate::state::PersistedData;

pub fn load_data() -> PersistedData {
    let path = state_file_path();
    if let Ok(content) = fs::read_to_string(&path) {
        if let Ok(parsed) = serde_json::from_str::<PersistedData>(&content) {
            return parsed;
        }
    }
    PersistedData::default()
}

pub fn save_data(data: &PersistedData) {
    let dir = data_dir();
    if let Err(err) = fs::create_dir_all(&dir) {
        eprintln!("[Open Browser] Failed to create data dir {}: {err}", dir.display());
        return;
    }
    let path = state_file_path();
    match serde_json::to_string_pretty(data) {
        Ok(json) => {
            if let Err(err) = fs::write(&path, json) {
                eprintln!("[Open Browser] Failed to save state to {}: {err}", path.display());
            }
        }
        Err(err) => {
            eprintln!("[Open Browser] Failed to serialize state: {err}");
        }
    }
}
