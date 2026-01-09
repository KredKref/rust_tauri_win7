//!@author denglibin
//!@date 2026/1/8 11:31
//!@desc

pub mod tests {
    use rust_common::any_result::AnyResult;
    use rust_tauri_win7_lib::u_search;

    #[test]
    pub fn test_demo() {
        u_search::engine::simple_demo();
    }
    #[test]
    pub fn test_engine() -> AnyResult<()> {
        let _guard = rust_common::tracing_log::init_log("logs", "test.log");
        let file_path = r"D:\yiscn\测试文件\招投\5招标文件-设计院知识系统(OCR).pdf";
        u_search::demo::engine_demo(file_path)
    }
    #[test]
    pub fn test_query() -> AnyResult<()> {
        let _guard = rust_common::tracing_log::init_log("logs", "test.log");

        u_search::demo::query_demo()
    }
}
