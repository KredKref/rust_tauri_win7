//!@author denglibin
//!@date 2025/7/8 10:13
//!@desc 硅基 流动

use crate::llm::ChatParam;
use std::collections::HashMap;
use std::error::Error;
use rust_common::http::HttpClient;

const URL: &str = "https://api.siliconflow.cn/v1/chat/completions";
const MODEL_NAME: &str = "Qwen/Qwen3-8B"; 
const API_KEY: &str = "sk-szshycnrpjkcxgyezwlallpsdguxtejsotlejhcpsdgtqqfv"; // # apikey

pub async fn chat_stream<F>(client: &HttpClient, mut param: ChatParam,  func: F) -> Result<(), Box<dyn Error>>
where
    F: FnMut(&str) -> bool,
{
    param.model = MODEL_NAME.to_string();

    let mut header_map = HashMap::new();
    header_map.insert("Authorization", format!("Bearer {}", API_KEY));
    client
        .post_json_sse(URL, &header_map, &param, func)
        .await?;
    Ok(())
}