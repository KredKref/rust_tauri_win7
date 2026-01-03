// Prevents additional console window on Windows in release, DO NOT REMOVE!!


//#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use std::env;
use std::path::PathBuf;
fn main() {
    rust_tauri_win7_lib::run()
}
