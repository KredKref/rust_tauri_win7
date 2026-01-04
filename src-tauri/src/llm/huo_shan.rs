//!火山字节 llm接口

use crate::llm::ChatParam;
use std::collections::HashMap;
use std::error::Error;
use rust_common::http::HttpClient;

const URL: &str = "http://ark.cn-beijing.volces.com/api/v3/chat/completions";
// const MODEL_NAME: &str = "ep-20250210123104-96wmh"; //#字节火山大语言模型名称-推理点 "ep-20250210122811-4znzv": deepseek v3(过期) ;   "ep-20250210123104-96wmh":deepseek r1 ;  ep-20250328150230-rth8n:DeepseekV3
const MODEL_NAME: &str = "ep-20250328150230-rth8n"; //#字节火山大语言模型名称-推理点 "ep-20250210122811-4znzv": deepseek v3(过期) ;   "ep-20250210123104-96wmh":deepseek r1 ;  ep-20250328150230-rth8n:DeepseekV3
const API_KEY: &str = "46342b41-4ac7-4f5e-be70-f4b0795ddeb9"; // #字节火山 apikey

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
