//!@author denglibin
//!@date 2025/5/29 14:41
//!@desc 开放api

use rust_common::http::HttpClient;

//根据当前时间段返回相应的问候语和提示言语
const GREET_TEXT: &str = "https://api.kuleu.com/api/getGreetingMessage?type=text";

//随机人设文本
const RENSHE_TEXT: &str = "https://api.kuleu.com/api/suiji_renshe";

//根据当前时间段返回相应的问候语和提示言语
pub async fn greet_text(client: &HttpClient) -> Result<String, Box<dyn std::error::Error>> {
    let r = client.get(GREET_TEXT).await?;
    Ok(r)
}

//人设
pub async fn renshe_text(client: &HttpClient) -> Result<String, Box<dyn std::error::Error>> {
    let r = client.get(RENSHE_TEXT).await?;
    Ok(r)
}

