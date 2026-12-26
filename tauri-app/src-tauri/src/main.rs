#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::fs;
use std::sync::Once;

static READY_ONCE: Once = Once::new();

#[tauri::command]
fn signal_ready() {
    READY_ONCE.call_once(|| {
        if let Ok(path) = std::env::var("BENCH_READY_FILE") {
            let _ = fs::write(path, b"ready\n");
        }
    });
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![signal_ready])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
