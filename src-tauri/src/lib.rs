// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use serde::Serialize;
use std::path::PathBuf;
use walkdir::WalkDir;
use lofty::{Probe, TaggedFileExt, AudioFile, Accessor};
use base64::{Engine as _, engine::general_purpose};
use std::fs;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[derive(Debug, Serialize, Clone)]
pub struct Track {
    path: PathBuf,
    file_type: String,
    title: String,
    artist: Vec<String>,
    album: String,
    duration_secs: u64,
    picture: Option<String>,
}

// Helper function to create a Base64 data URL
fn create_data_url(mime_type: &str, data: &[u8]) -> String {
    let base64_data = general_purpose::STANDARD.encode(data);
    format!("data:{};base64,{}", mime_type, base64_data)
}

fn parse_artists(artist_str: &str) -> Vec<String> {
    let delimiters = [",", ";", "&", "feat.", "ft."];
    let mut current_str = artist_str.to_string();

    for &delimiter in delimiters.iter() {
        let parts: Vec<String> = current_str
            .split(delimiter)
            .map(|s| s.trim().to_string())
            .collect();
        current_str = parts.join("|"); // Use a temporary unique delimiter
    }

    let mut artists: Vec<String> = current_str
        .split('|')
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect();

    if artists.is_empty() && !artist_str.trim().is_empty() {
        artists.push(artist_str.trim().to_string());
    }

    if artists.is_empty() {
        vec!["Unknown Artist".to_string()]
    } else {
        artists
    }
}

#[tauri::command]
fn get_tracks() -> Vec<Track> {
    let mut tracks = Vec::new();
    let music_dir = "H:\\10 - MUSIC";

    if !PathBuf::from(music_dir).exists() {
        return tracks;
    }

    for entry in WalkDir::new(music_dir).into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.is_file() {
            let extension = path.extension().and_then(|s| s.to_str()).unwrap_or_default().to_lowercase();
            if extension == "mp3" || extension == "flac" || extension == "wav" {
                if let Ok(tagged_file) = Probe::open(path).and_then(|probe| probe.read()) {
                    let properties = tagged_file.properties();
                    let duration = properties.duration().as_secs();

                    let mut title = String::from("Unknown Title");
                    let mut artist: Vec<String> = vec!["Unknown Artist".to_string()];
                    let mut album = String::from("Unknown Album");
                    let mut picture: Option<String> = None;

                    if let Some(primary_tag) = tagged_file.primary_tag() {
                        title = primary_tag.title().as_deref().unwrap_or("Unknown Title").to_string();
                        artist = parse_artists(primary_tag.artist().as_deref().unwrap_or("Unknown Artist"));
                        album = primary_tag.album().as_deref().unwrap_or("Unknown Album").to_string();
                        
                        // Try to get embedded picture
                        if let Some(p) = primary_tag.pictures().get(0) {
                            let mime_type = p.mime_type().map_or("application/octet-stream".to_string(), |m| m.to_string());
                            let data = p.data();
                            picture = Some(create_data_url(&mime_type, data));
                        }
                    }

                    // If no embedded picture, try to find one in the folder
                    if picture.is_none() {
                        if let Some(parent_dir) = path.parent() {
                            const COVER_NAMES: [&str; 3] = ["cover.jpg", "folder.jpg", "front.jpg"];
                            for name in COVER_NAMES.iter() {
                                let cover_path = parent_dir.join(name);
                                if cover_path.exists() {
                                    if let Ok(data) = fs::read(cover_path) {
                                        picture = Some(create_data_url("image/jpeg", &data));
                                        break; // Found a cover, no need to check for others
                                    }
                                }
                            }
                        }
                    }
                    
                    tracks.push(Track {
                        path: path.to_path_buf(),
                        file_type: extension.to_uppercase(),
                        title,
                        artist,
                        album,
                        duration_secs: duration,
                        picture,
                    });
                }
            }
        }
    }
    tracks
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, get_tracks])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}