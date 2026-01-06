// Prevents additional console window on Windows in release, DO NOT REMOVE!!

//#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::env;

#[cfg(target_os = "windows")]
fn bypass_ort_check() {
    // 强制在当前进程内存中注入变量
    env::set_var("ORT_SKIP_VERSION_CHECK", "true");
}

fn init() -> Result<(), Box<dyn std::error::Error>> {
    bypass_ort_check();
    let _ = rust_common::log_util::init_log("log4rs.yaml")?;
    Ok(())
}

fn main() {
    if let Err(e) = init() {
        eprintln!("error: {}", e);
        return;
    }
    rust_tauri_win7_lib::tauri_app::run()
}
