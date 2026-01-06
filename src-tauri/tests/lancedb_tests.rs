//!@author denglibin
//!@date 2026/1/5 15:15
//!@desc

pub mod tests {
    use arrow_array::{Int64Array, RecordBatch, StringArray};
    use log::info;
    use rust_common::log_util::init_log;
    use snowflaker::generator::{Generator, SnowflakeGenerator};
    use rust_tauri_win7_lib::lance::vector_db;
    use tokio::runtime::Runtime;
    use rust_tauri_win7_lib::component::comp_pdfium;
    use rust_tauri_win7_lib::embed;
    use rust_tauri_win7_lib::util::text_utils;

    fn create_run_time() -> Runtime {
        //多线程
        let rt: Runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(8) // 8个工作线程
            .enable_io() // 可在runtime中使用异步IO
            .enable_time() // 可在runtime中使用异步计时器(timer)
            .build() // 创建runtime
            .unwrap();
        rt
    }
    #[test]
    pub fn test_lance_create_table(){
        let rt = create_run_time();
        rt.block_on(async {
            let c= vector_db::connect_db("data/lance_db").await.unwrap();
            let table = vector_db::create_vec_table(&c, "my_vector").await.unwrap();
            let fields = &table.schema().await.unwrap().fields;
            println!("{:?}",fields);
        });
    }
    #[test]
    pub fn test_lance_insert_data(){
        init_log("log4rs.yaml").unwrap();
        let rt = create_run_time();

        // let file_path = r"D:\yiscn\测试文件\招投\5招标文件-设计院知识系统(OCR).pdf";
        let file_path = r"D:\yiscn\川报\四川志书pdf\PDF-四川省志第二轮\四川省志-报业志（1986-2005).pdf";
        let texts = comp_pdfium::get_page_text(file_path).unwrap();
        let text = texts.into_iter().map(|i|i.text).collect::<String>();
        info!("文本长度:{}", text.len());
        let sub_texts = text_utils::split_content(&text, 256);
        info!("拆段长度：{}", sub_texts.len());
        //id
        let mut ids:  Vec<i64> = vec![];
        let snowflaker = SnowflakeGenerator::builtin().unwrap();
        for _ in 0..sub_texts.len(){
            ids.push(snowflaker.next_id().unwrap() as i64);
        }
        //转向量
        let mut embed_model = embed::EmbedModel::new().unwrap();
        let vectors = embed_model.embed_passages(&sub_texts).unwrap();
        let vectors = vectors.into_iter().map(|vec| {
            let boxed_array: Box<[f32; 512]> = vec.into_boxed_slice()
                .try_into()
                .unwrap();
            boxed_array
        }).collect::<Vec<Box<[f32; 512]>>>();


        rt.block_on(async move {
            let c= vector_db::connect_db("data/lance_db").await.unwrap();
            let table = vector_db::open_table(&c, "my_vector").await.unwrap();
            vector_db::insert_data(&table, &ids, &vectors).await.unwrap();
            log::info!("插入完成{}", ids.len());
        });
    }
    #[test]
    pub fn test_lance_optimize(){
        init_log("log4rs.yaml").unwrap();
        let rt = create_run_time();
        rt.block_on(async move {
            let c= vector_db::connect_db("data/lance_db").await.unwrap();
            let table = vector_db::open_table(&c, "my_vector").await.unwrap();
            vector_db::optimize(&table).await.unwrap();
            log::info!("optimize完成");
        });
    }
    #[test]
    pub fn test_create_index(){
        init_log("log4rs.yaml").unwrap();
        let rt = create_run_time();
        rt.block_on(async move {
            let c= vector_db::connect_db("data/lance_db").await.unwrap();
            let table = vector_db::open_table(&c, "my_vector").await.unwrap();
            vector_db::create_vec_index(&table).await.unwrap();
            log::info!("索引创建完成");
        });
    }
    #[test]
    pub fn test_search_index(){
        init_log("log4rs.yaml").unwrap();
        let rt = create_run_time();
        //转向量
        let mut embed_model = embed::EmbedModel::new().unwrap();
        let vectors = embed_model.embed_query("四川报业成立于哪一年").unwrap();
        rt.block_on(async move {
            let c= vector_db::connect_db("data/lance_db").await.unwrap();
            let table = vector_db::open_table(&c, "my_vector").await.unwrap();
            let v =  vectors.as_array::<512>().unwrap();
            let r = vector_db::search_index(&table, v).await.unwrap();
            process_batch(&r);

        });
    }

    // 假设 batch 是从 results 中拿到的 RecordBatch
    fn process_batch(batch: &RecordBatch) {
        // 1. 获取 ID 列 (Int64)
        let id_array = batch
            .column_by_name("id")
            .expect("找不到 id 列")
            .as_any()
            .downcast_ref::<Int64Array>()
            .expect("无法转型为 Int64Array");

        // 2. 获取 Text 列 (String)
        // let text_array = batch
        //     .column_by_name("text")
        //     .expect("找不到 text 列")
        //     .as_any()
        //     .downcast_ref::<StringArray>()
        //     .expect("无法转型为 StringArray");

        // 3. 遍历行数据
        for i in 0..batch.num_rows() {
            let id = id_array.value(i);
            info!("行号: {}, ID: {}", i, id);
        }
    }
}