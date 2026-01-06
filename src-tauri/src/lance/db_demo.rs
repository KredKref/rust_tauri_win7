//!@author denglibin
//!@date 2026/1/6 14:20
//!@desc

use arrow_array::{Int64Array, RecordBatch};
use crate::component::comp_pdfium;
use crate::embed;
use crate::lance::vector_db;
use crate::util::text_utils;
use lancedb::Table;
use log::info;
use rust_common::global::{to_global_result, GlobalError, GlobalResult, ToGlobalResult};
use snowflaker::generator::{Generator, SnowflakeGenerator};

///示例
pub async fn demo(pdf_file_path: &str) -> GlobalResult<()>{
    let c = vector_db::connect_db("lance_db").await.to_global_result()?;
    let table = {
        let table_r = vector_db::create_vec_table(&c, "my_vector").await.to_global_result();
        if let Err(e) = table_r {
            if e.to_string().eq("表名已存在") {
                let table = vector_db::open_table(&c, "my_vector").await.to_global_result()?;
                table
            } else {
                return Err(GlobalError {
                    msg: e.to_string(),
                });
            }
        } else {
            to_global_result(table_r)?
        }
    };
    insert_data(pdf_file_path, &table).await?;

    Ok(())
}
//插入数据
pub async fn insert_data(pdf_file_path: &str, table: &Table)-> GlobalResult<()> {
    // let file_path = r"D:\yiscn\测试文件\招投\5招标文件-设计院知识系统(OCR).pdf";
    // let file_path = r"D:\yiscn\川报\四川志书pdf\PDF-四川省志第二轮\四川省志-报业志（1986-2005).pdf";
    let texts = to_global_result( comp_pdfium::get_page_text(pdf_file_path))?;
    let text = texts.into_iter().map(|i| i.text).collect::<String>();
    info!("文本长度:{}", text.len());
    let sub_texts = text_utils::split_content(&text, 256);
    info!("拆段长度：{}", sub_texts.len());
    //id
    let mut ids: Vec<i64> = vec![];
    let snowflaker = to_global_result(SnowflakeGenerator::builtin())?;
    for _ in 0..sub_texts.len() {
        ids.push(to_global_result(snowflaker.next_id())? as i64);
    }
    //转向量
    let mut embed_model = to_global_result(embed::EmbedModel::new())?;
    let vectors = to_global_result(embed_model.embed_passages(&sub_texts))?;
    let vectors = vectors
        .into_iter()
        .map(|vec| {
            let boxed_array: Box<[f32; 512]> = vec.into_boxed_slice().try_into().unwrap();
            boxed_array
        })
        .collect::<Vec<Box<[f32; 512]>>>();

    to_global_result(vector_db::insert_data(&table, &ids, &vectors)
        .await)?;
    log::info!("插入完成{}", ids.len());

    to_global_result(vector_db::create_vec_index(&table).await)?;
    log::info!("索引创建完成{}", ids.len());

    //测试检索
    let mut embed_model = to_global_result(embed::EmbedModel::new())?;
    let vectors = to_global_result(embed_model.embed_query("四川报业成立于哪一年"))?;
    let v =  vectors.as_array::<512>().unwrap();
    let r = to_global_result(vector_db::search_index(&table, v).await)?;
    process_batch(&r);
    info!("检索完成");
    Ok(())
}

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