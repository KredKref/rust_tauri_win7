//! @Author: DengLibin
//! @Date: Create in 2024-10-09 17:23:51
//! @Description:

use rust_common::file_util;
use rust_common::log_util::init_log;
use rust_tauri_win7_lib::component::comp_pdfium;

#[test]
pub fn test_demo() {
    init_log("log4rs.yaml").unwrap();
    let file_path = r"D:\yiscn\测试文件\招投\5招标文件-设计院知识系统(OCR).pdf";
    comp_pdfium::demo(file_path).unwrap();
}
#[test]
pub fn test_get_text() {
    init_log("log4rs.yaml").unwrap();
    let file_path = r"D:\yiscn\测试文件\招投\5招标文件-设计院知识系统(OCR).pdf";
    let texts = comp_pdfium::get_page_text(file_path).unwrap();
    for page_text in texts {
        println!("{:?}", page_text);
    }
}
