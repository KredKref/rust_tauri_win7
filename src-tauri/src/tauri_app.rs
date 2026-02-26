//!@Author: DengLibin
//!@Date: Create in 2025-05-22 14:32:35
//!@Description: tauri启动


use rust_common::http::HttpClient;
use serde::{Deserialize, Serialize};


use rust_common::any_result::{ToAnyResult};
use std::sync::Arc;
use std::time::Duration;
use log::error;
use tauri::{Emitter, Manager, WebviewWindow};

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetWindowLongW, SendMessageW, SetParent, SetWindowLongW, SetWindowPos, GWL_STYLE, SWP_FRAMECHANGED, SWP_NOZORDER, SWP_SHOWWINDOW, WINDOW_STYLE, WM_NCACTIVATE, WS_BORDER, WS_CAPTION, WS_CHILD, WS_CLIPCHILDREN, WS_POPUP, WS_THICKFRAME};
use crate::component::data_analysis::analysis_json_data;

const BACKEND_MSG_EVENT: &str = "BACKEND_MSG";

// Learn more about Tauri commands at https://v1.tauri.app/v1/guides/features/command
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
async fn greet_content(greet_msg: GreetMsg) -> String {
    let code = greet_msg.code;
    match code {
        100 => {
            //解析markdown转html
            rust_common::markdown_parse::md_to_html(&greet_msg.content)
        }
        101 => {
            let r = rust_common::base64::decode_to_string(&greet_msg.content);
            if let Ok(res) = r {
                res
            } else {
                r.err().unwrap().to_string()
            }
        }
        102 => rust_common::base64::encode_str(&greet_msg.content),
        103 => rust_common::url_code::url_decode(&greet_msg.content),
        104 => rust_common::url_code::url_encode(&greet_msg.content),
        //时间戳转日期
        105 => {
            rust_common::date::timstamp2datetime((&greet_msg.content).parse::<i64>().unwrap_or(0))
        }
        //日期转时间戳
        106 => ((rust_common::date::timestr2date(&greet_msg.content).unwrap_or(0_i64)) / 1000)
            .to_string(),


        _ => "".into(),
    }
}

// 嵌入word
#[tauri::command]
async fn embed_word(window: tauri::Window) -> Result<(), String> {
    // 1. 获取 Tauri 窗口的句柄
    let main_hwnd = HWND(window.hwnd().map_err(|_| "无法获取主窗口句柄")?.0 as _);

    unsafe {
        // 2. 查找 Word 窗口 (类名 OPUSAPP)
        // 注意：运行此函数前请确保 Word 已经打开
        let word_hwnd_r = FindWindowW(windows::core::w!("OPUSAPP"), None);
        if  word_hwnd_r.is_err() {
            error!("{}",word_hwnd_r.unwrap_err());
            return Err("未找到运行中的 Word 窗口，请先打开 Word".into());
        }
        let word_hwnd = word_hwnd_r.unwrap();

        // 1. 获取当前样式并包装成 WINDOW_STYLE 类型
        let current_raw = GetWindowLongW(word_hwnd, GWL_STYLE) as u32;
        let current_style = WINDOW_STYLE(current_raw);
        // 3. 修改样式：去除标题栏、边框、调整为子窗口模式
        // GWL_STYLE 决定了窗口的外观
        // 2. 使用位运算进行组合
        // 这里的 ! 是对 WINDOW_STYLE 类型的取反
        let new_style = (current_style & !WS_CAPTION & !WS_THICKFRAME & !WS_BORDER & !WS_POPUP) | WS_CHILD;
        // 3. 转回 i32 传给系统
        SetWindowLongW(word_hwnd, GWL_STYLE, new_style.0 as i32);

        // 获取 Tauri 窗口样式并添加 WS_CLIPCHILDREN
        let main_style = GetWindowLongW(main_hwnd, GWL_STYLE) as u32;
        SetWindowLongW(main_hwnd, GWL_STYLE, (main_style | WS_CLIPCHILDREN.0) as i32);

        // 4. 关键：改变父容器
        SetParent(word_hwnd, Some(main_hwnd)).unwrap();

        // 5. 初始布局：占据左侧 50%
        let size = window.inner_size().unwrap();
        SetWindowPos(
            word_hwnd,
            Some(HWND(0 as _)),
            0,
            0,
            (size.width / 2) as i32,
            size.height as i32,
            SWP_NOZORDER | SWP_SHOWWINDOW | SWP_FRAMECHANGED,
        ).map_err(|e| e.to_string()).unwrap();

        // 在 SetWindowPos 之后调用
        SetFocus(Some(word_hwnd)).unwrap();
        SendMessageW(word_hwnd, WM_NCACTIVATE, Some(WPARAM(1)), Some(LPARAM(-1)));
    }
    Ok(())
}


//js端调用: let res = await invoke("greet_msg", { jsonMsg: msg });
#[tauri::command]
async fn greet_msg(json_msg: GreetMsg, app: tauri::AppHandle) -> String {
    tauri::async_runtime::spawn(async move {
        // log::info!("消息: {:?}", json_msg);
        // app.emit_all(BACKEND_MSG_EVENT, json!(json_msg)).unwrap();
        let r = handle_msg(json_msg, app).await;
        if let Err(e) = r {
            log::error!("消息处理异常:{}", e);
        }
    });

    "success".into()
}

fn start_timer(window: WebviewWindow) {
    tauri::async_runtime::spawn(async move {
        loop {
            let time = rust_common::date::get_chrono_local_now_time_str();
            let msg = GreetMsg {
                code: 104,
                content: time,
            };
            let r = window.emit(BACKEND_MSG_EVENT, msg);
            if let Err(e) = r {
                log::error!("发送消息异常:{}", e);
            }
            // 每隔  秒发送一次
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    });
}

///消息处理
async fn handle_msg(
    msg: GreetMsg,
    app: tauri::AppHandle,
) -> Result<(), Box<dyn std::error::Error>> {
    match msg.code {
        2 | 3 => {
            handle_greet_text_msg(msg, app);
            Ok(())
        }
        107=>{
            data_analysis(msg, app);
            Ok(())
        }

        _ => Ok(()),
    }
}
///生成问候语
fn handle_greet_text_msg(msg: GreetMsg, app: tauri::AppHandle) {
    tauri::async_runtime::spawn(async move {
        let msg = GreetMsg {
            code: msg.code,
            content: "ok".to_string(),
        };
        let r = app.emit(BACKEND_MSG_EVENT, msg);
        if let Err(e) = r {
            log::error!("发送消息异常:{}", e);
        }
    });
}

//数据分析
fn data_analysis(msg: GreetMsg, app: tauri::AppHandle){

    let _r = analysis_json_data(|s|{
        let msg = GreetMsg {
            code: msg.code,
            content: s.to_string()
        };
        let r = app.emit(BACKEND_MSG_EVENT, msg);
        if let Err(e) = r {
            log::error!("发送消息异常:{}", e);
        }
    });
}


#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GreetMsg {
    //1.问答消息
    // 1001: 问答消息 ollama
    // 1002: 问答消息 gui_ji
    // 1003: 问答消息 火山
    // 2,3: 问候消息
    // 100: markdown转html
    // 101:base64解码
    // 102：base64编码
    // 103:url解码 104:url编码
    // 104:定时时间
    code: i32,
    content: String,
}

///全局状态
pub struct AppState {
    http_client: Arc<HttpClient>,
}

///@Author: DengLibin
///@Date: Create in 2025-05-22 14:33:41
///@Description: 运行
pub fn run() {
    tauri::Builder::default()
        //管理全局状态
        .manage(AppState {
            http_client: Arc::new(HttpClient::new()),
        })
        .setup(|app| {
            let window = app.get_webview_window("main").unwrap();
            #[cfg(debug_assertions)] // only include this code on debug builds
            {
                //打开前端调试工具

                window.open_devtools();
                // window.close_devtools();
            }
            start_timer(window.clone());


            Ok(())
        })
        .invoke_handler(tauri::generate_handler![greet, greet_msg, greet_content])
        .run(tauri::generate_context!())
        .expect("error while running tauri application")
}
