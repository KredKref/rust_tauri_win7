// Prevents additional console window on Windows in release, DO NOT REMOVE!!

// 隐藏控制台配置
//#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::env;
use tracing_appender::non_blocking::WorkerGuard;

#[cfg(target_os = "windows")]
fn bypass_ort_check() {
    // 强制在当前进程内存中注入变量

    env::set_var("ORT_SKIP_VERSION_CHECK", "true");
}

fn init() -> Result<WorkerGuard, Box<dyn std::error::Error>> {
    bypass_ort_check();
    let guard = rust_common::tracing_log::init_log("logs", "app.log");

    Ok(guard)
}

fn main() {
    // 在初始化任何日志逻辑之前执行
    if std::env::var("RUST_BACKTRACE").is_err() {
        std::env::set_var("RUST_BACKTRACE", "1");
    }
    let r = init();
    if let Err(e) = r {
        eprintln!("error: {}", e);
        return;
    }
    let _guard = r.unwrap();

    rust_tauri_win7_lib::tauri_app::run()
}
