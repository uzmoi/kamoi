use serde::Deserialize;
use tauri::Url;

#[derive(Debug, Deserialize)]
struct PackInfo {
    name: String,
    versions: Vec<PackVersionEntry>,
}

#[derive(Debug, Deserialize)]
struct PackVersionEntry {
    version: String,
    source: Url,
    hash: String,
}
