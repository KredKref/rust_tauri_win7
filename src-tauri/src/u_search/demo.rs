//!@author denglibin
//!@date 2026/1/8 15:38
//!@desc


use std::io::Write;
use log::info;
use rust_common::global::{to_global_result, GlobalResult, ToGlobalResult};
use snowflaker::generator::{Generator, SnowflakeGenerator};
use crate::component::comp_pdfium;
use crate::embed;
use crate::u_search::engine::{USearchEngine, VectorItem};
use crate::util::text_utils;

const DIM: usize = 512;
pub fn engine_demo(file_path: &str) -> GlobalResult<()> {


    let engine = USearchEngine::load_or_create_index("usearch/my.index", DIM)?;

    let mut embed_model = to_global_result(embed::EmbedModel::new())?;

    // let file_path = r"D:\yiscn\测试文件\招投\5招标文件-设计院知识系统(OCR).pdf";
    // let file_path = r"D:\yiscn\川报\四川志书pdf\PDF-四川省志第二轮\四川省志-报业志（1986-2005).pdf";


    let texts = to_global_result(comp_pdfium::get_page_text(file_path))?;
    let text = texts.into_iter().map(|i| i.text).collect::<String>();
    info!("文本长度:{}", text.len());
    let texts = text_utils::split_content(&text, 256);
    info!("拆段长度：{}", texts.len());

    //分组
    let texts_group = rust_common::vec_util::group_vec(texts, 100);
    let group_size = texts_group.len();
    info!("分组数:{}", group_size);
    let mut group_index = 0;
    let snow_flaker = SnowflakeGenerator::builtin().to_global_result()?;


    let mut file = std::fs::File::create("sub_text").to_global_result()?;


    for sub_texts in texts_group {
        group_index += 1;
        let vectors = embed_insert_texts(&engine, &sub_texts, &mut embed_model, &snow_flaker)?;
        info!(
                "插入完成{}, {}/{}",
                sub_texts.len(),
                group_index,
                group_size
            );

        for i in 0..vectors.len() {
            let line = format!("{}\t{}\n", vectors[i].key, sub_texts[i].replace("\n", " ").replace("\r", ""));
            file.write_all(line.as_bytes()).to_global_result()?;
        }
    }
    let vector = embed_model
        .embed_query("四、比选申请文件递交截止时间：2023年10月31日10时30分(北京时间) 时前递交至四川中诚瑞招标代理有限责任公司(四川省成都市吉泰五路118 号天合凯旋广场3栋2001号，")
        .to_global_result()?;
    let results  = engine.search(&vector, 50, 0.5_f32 )?;
    for (key, distance) in results {
        info!("key:{}, distance:{}", key, distance);
    }
    Ok(())
}

pub fn query_demo()->GlobalResult<()> {

    let engine = USearchEngine::load_or_create_index("usearch/my.index", DIM)?;

    let mut embed_model = to_global_result(embed::EmbedModel::new())?;
    let vector = embed_model
        .embed_query("比选申请文件递交截止时间是多少（北京时间）？")
        .to_global_result()?;
    let results  = engine.search(&vector, 50, 0.5_f32 )?;
    for (key, distance) in results {
        info!("key:{}, distance:{}", key, distance);
    }
    Ok(())
}

fn embed_insert_texts(
    engine: &USearchEngine,
    texts: &Vec<String>,
    embed_model: &mut embed::EmbedModel,
    snow_flaker: &SnowflakeGenerator,
) -> GlobalResult<Vec<VectorItem>> {
    //转向量
    let vectors = embed_texts(texts, embed_model, &snow_flaker)?;

    engine.insert_vector(&vectors)?;
    Ok(vectors)

}

///文本转向量
fn embed_texts(
    texts: &Vec<String>,
    embed_model: &mut embed::EmbedModel,
    snow_flaker: &SnowflakeGenerator,
) -> GlobalResult<Vec<VectorItem>> {
    let vectors = to_global_result(embed_model.embed_passages(&texts))?;
    let vectors = vectors
        .into_iter()
        .map(|vec| VectorItem {
            key: snow_flaker.next_id().unwrap(),
            data: vec,
        })
        .collect::<Vec<VectorItem>>();
    Ok(vectors)
}

