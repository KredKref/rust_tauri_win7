mod test {
    use rust_tauri_win7_lib::component::rapid_ocr;
    use rust_common::tracing_log::init_log;
    use rust_common::date;
    use rust_tauri_win7_lib::component::rapid_ocr::RapidOcr;

    #[test]
    pub fn test_ocr() {
        rapid_ocr::ocr_demo();
    }

    #[test]
    pub fn test_ocr_engine() {

        let _guard = init_log("logs", "test.log");
        let rapid_ocr = RapidOcr::new().unwrap();
        let s = date::get_sys_timestamp_millis();
        let text = rapid_ocr.do_ocr(r"content.png").unwrap();
        let e = date::get_sys_timestamp_millis();
        println!("耗时:{}ms,", e-s);
        println!("{}", text);
    }
}
