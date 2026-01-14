//!@author denglibin
//!@date 2026/1/8 9:53
//!@desc

use crate::paddleocr::{det::Det, rec::Rec, TextBlock};
use std::time::SystemTime;
use log::info;
use rust_common::global::{GlobalResult, ToGlobalResult};

///示例
pub fn ocr_img_demo(img_path: &str) -> GlobalResult<Vec<TextBlock>> {

    // ort::init()
    //     .with_execution_providers([CUDAExecutionProvider::default().build().error_on_failure()])
    //     .commit()?;

    //常规环境使用mobile模型即可速度快, 要求精度高 使用serveer模型

    //文本检测模型
    let det = Det::from_file("./assets/ocr_model/ch_PP-OCRv4_det_mobile_infer.onnx").to_global_result()?;
    //文本识别模型
    let rec = Rec::from_file(
        "./assets/ocr_model/ch_PP-OCRv4_rec_mobile_infer.onnx",
        "./assets/ocr_model/ppocr_keys_v1.txt",
    ).to_global_result()?;

    let s = get_sys_timestamp_millis();

    let img: image::DynamicImage = image::open(img_path).to_global_result()?;
    // let img: image::DynamicImage = image::open("./test/zang.png")?;
    // let mut num =1;
    let mut blocks = Vec::new();
    for sub in det.find_text_img_rec(&img).to_global_result()? {
        let text_r = rec.predict_str(&sub.dynamic_image);

        let block = TextBlock {
            text: text_r.unwrap_or_default(),
            left: sub.rect.left(),
            top: sub.rect.top(),
            width: sub.rect.width(),
            height: sub.rect.height(),
        };
        blocks.push(block);

        //保存
        //sub.dynamic_image.save(format!("sub_imgs/{}.png", num)).unwrap();
        // num+=1;
    }

    let e = get_sys_timestamp_millis();
    info!("完-----------------------------耗时:{}ms \n", (e - s));
    Ok(blocks)
}

///获取时间戳 毫秒
pub fn get_sys_timestamp_millis() -> u128 {
    let now = SystemTime::now();
    now.duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_millis()
}
