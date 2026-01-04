//!@author denglibin
//!@date 2025/7/16 14:20
//!@desc

use crate::llm::ChatParam;
use std::collections::HashMap;
use std::error::Error;
use rust_common::http::HttpClient;

// const URL: &str = "http://192.168.6.238:11434/api/chat";
const URL: &str = "http://localhost:8080/v1/chat/completions";
const MODEL_NAME: &str = "qwen3:0.6b-fp16";


pub async fn chat_stream<F>(client: &HttpClient, mut param: ChatParam,  func: F) -> Result<(), Box<dyn Error>>
where
    F: FnMut(&str) -> bool,
{
    param.model = MODEL_NAME.to_string();

    let  header_map = HashMap::new();
    client
        .post_json_sse(URL, &header_map, &param, func)
        .await?;
    Ok(())
}