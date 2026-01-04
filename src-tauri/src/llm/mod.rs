use serde::Serialize;


#[derive(Debug, Serialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}
#[derive(Debug, Serialize)]
pub struct ChatParam {
    pub model: String,
    pub stream: bool,
    pub messages: Vec<Message>,
    pub temperature: f32,
    pub max_tokens: i32,
    pub top_p: f32,
    pub think: bool,
    pub frequency_penalty: f32,
    pub enable_thinking: bool,
}

pub mod huo_shan;
pub mod gui_ji;
pub mod ollama;
