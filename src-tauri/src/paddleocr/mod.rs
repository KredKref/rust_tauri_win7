//!@author denglibin
//!@date 2026/1/8 9:47
//!@desc
pub mod det;
pub mod error;

pub mod rec;
pub mod paddle_ocr;


#[derive(serde::Serialize, serde::Deserialize)]
pub struct TextBlock{
    pub text: String,
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
}