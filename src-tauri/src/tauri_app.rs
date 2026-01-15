//!@Author: DengLibin
//!@Date: Create in 2025-05-22 14:32:35
//!@Description: tauri启动

use crate::file_scanner::file_text_extractor::{self, FileText};
use crate::llm::{gui_ji, huo_shan, ollama, ChatParam, Message};
use rust_common::http::HttpClient;
use serde::{Deserialize, Serialize};

use crate::component::rapid_ocr;
use crate::component::rapid_ocr::RapidOcr;
use crate::paddleocr::paddle_ocr;
use crate::{embed, u_search};
use rust_common::any_result::{AnyResult, ToAnyResult};
use std::sync::Arc;
use std::time::Duration;
use tauri::{Emitter, Manager, WebviewWindow};
use tokio::sync::mpsc;
use tokio::task;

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
        110 => {
            let model_r = embed::EmbedModel::new();
            match model_r {
                Ok(mut model) => {
                    let vec_r = model.embed_passages(&vec![greet_msg.content]);
                    match vec_r {
                        Ok(vec) => {
                            let json_string = serde_json::to_string(&vec);
                            let s = if let Ok(res) = json_string {
                                res
                            } else {
                                json_string.unwrap_err().to_string()
                            };
                            s
                        }
                        Err(e) => e.to_string(),
                    }
                }
                Err(e) => e.to_string(),
            }
        }
        //建库
        111 => {
            let r = u_search::demo::engine_demo(&greet_msg.content);
            if let Err(e) = r {
                return e.to_string();
            }
            "success".to_string()
        }
        112 => {
            let _ = u_search::demo::query_demo();
            "success".to_string()
        }
        //rapidocr测试
        120 => {
            let path = greet_msg.content.clone();
            let r = task::spawn_blocking(move||{
                rapid_ocr_demo(path)
            }).await;
            match r {
                Ok(result)=>{
                    result.unwrap_or_else(|e|e.to_string())
                }
                Err(e)=>{
                    e.to_string()
                }
            }
        }
        //ocr测试2
        121 => {
            let path = greet_msg.content.clone();
            let r = task::spawn_blocking(move||{
                paddle_ocr::ocr_img_demo(&path)
            }).await;
            match r {
                Ok(res) => {
                    match res {
                        Ok(vecs)=>{
                            serde_json::to_string_pretty(&vecs).unwrap_or("转json失败".into())
                        },
                        Err(e) => e.to_string(),
                    }
                },
                Err(e) => e.to_string(),
            }
        }

        _ => "".into(),
    }
}

fn rapid_ocr_demo(img_path: String) -> AnyResult<String> {
    let rapid_ocr = RapidOcr::new().to_any_result()?;
    rapid_ocr.do_ocr(img_path.as_str()).to_any_result()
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
        1 | 1001 | 1002 | 1003 => {
            //问答
            handle_chat_msg(msg, app);
            Ok(())
        }
        2 | 3 => {
            handle_greet_text_msg(msg, app);
            Ok(())
        }

        121 => {
            // if msg.content.ends_with(".pdf") {
            //     let extractor = Extractor::new().set_extract_string_max_length(500_000);
            //     let file_path = msg.content;
            //     let (content, _metadata) = extractor.extract_file_to_string(&file_path)?;
            //     let return_msg = GreetMsg {
            //         code: msg.code,
            //         content: content,
            //     };
            //     let r = app.emit(BACKEND_MSG_EVENT, return_msg);
            //     if let Err(e) = r {
            //         log::error!("发送消息异常:{}", e);
            //     }
            //     return Ok(());
            // }

            let (text_sender, mut text_receiver) = mpsc::channel::<FileText>(1); // 创建通道，设置缓冲区大小
            let text_sender_arc = Arc::new(text_sender);
            let code = msg.code;
            file_text_extractor::spawn_extract_text(msg.content, text_sender_arc).await;
            while let Some(file_text) = text_receiver.recv().await {
                log::info!(
                    "收到文件内容: {}, success: {}, content_length:{}",
                    file_text.file_path,
                    file_text.success,
                    file_text.text.len()
                );
                let return_msg = GreetMsg {
                    code: code,
                    content: file_text.text,
                };
                let r = app.emit(BACKEND_MSG_EVENT, return_msg);
                if let Err(e) = r {
                    log::error!("发送消息异常:{}", e);
                }
            }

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

///问答
fn handle_chat_msg(msg: GreetMsg, app: tauri::AppHandle) {
    let app_state = app.state::<AppState>();
    let http_client = app_state.http_client.clone();
    let param = ChatParam {
        model: "".to_string(),
        stream: true,
        messages: vec![Message {
            role: "user".to_string(),
            content: msg.content,
        }],
        temperature: 0.5,
        max_tokens: 1024,
        top_p: 0.9,
        think: false,
        frequency_penalty: 0.5,
        enable_thinking: false,
    };

    tauri::async_runtime::spawn(async move {
        let res_handler = |res: &str| {
            let msg = GreetMsg {
                code: 1,
                content: res.to_string(),
            };
            let r = app.emit(BACKEND_MSG_EVENT, msg);
            if let Err(e) = r {
                log::error!("发送消息异常:{}", e);
                return false;
            }
            true
        };
        // 1001: 问答消息 ollama
        // 1, 1002: 问答消息 gui_ji
        // 1003: 问答消息 火山
        let r = match msg.code {
            1 | 1002 => gui_ji::chat_stream(&http_client, param, res_handler).await,
            1001 => {
                log::info!("ollama模型");
                ollama::chat_stream(&http_client, param, res_handler).await
            }
            1003 => huo_shan::chat_stream(&http_client, param, res_handler).await,
            _ => Err(format!("消息码错误{}", msg.code).into()),
        };

        if let Err(e) = r {
            log::error!("访问接口异常:{}", e);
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
