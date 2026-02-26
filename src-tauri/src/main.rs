// Prevents additional console window on Windows in release, DO NOT REMOVE!!

// 隐藏控制台配置
//#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]


use tracing_appender::non_blocking::WorkerGuard;



fn init() -> Result<WorkerGuard, Box<dyn std::error::Error>> {
    let guard = rust_common::tracing_log::init_log("logs", "app.log");

    Ok(guard)
}

fn main() {
    let r = init();
    if let Err(e) = r {
        eprintln!("error: {}", e);
        return;
    }
    let _guard = r.unwrap();

    rust_tauri_win7_lib::tauri_app::run()
}
