//!@author denglibin
//!@date 2026/2/26 9:25
//!@desc

use std::fs::File;
use log::{error, info};
use rfd::FileDialog;
use rust_common::any_result::{AnyResult, ToAnyResult};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use memmap2::Mmap;
use rayon::prelude::*;

pub fn analysis_json_data<F>(mut call: F) -> AnyResult<()>
where
    F: FnMut(i32),
{
    let file = select_file();
    if let Some(f) = file {
        let path = f.to_str().unwrap().to_string();
        read_json(path, call);

       /* let r = process_large_json(&path);
        if let Ok(size) = r {
            call(size as i32);
        }*/

    }

    Ok(())
}

fn select_file() -> Option<PathBuf> {
    // 1. 创建并配置对话框
    let file = FileDialog::new()
        .set_title("select a json file") // 设置窗口标题
        .add_filter("json file", &["json"])
        .set_directory("/") // 设置默认打开的目录
        .pick_file(); // 启动对话框（这是同步阻塞调用）

    file
    // 2. 处理返回结果
    // match file {
    //     Some(path) => println!("你选择的文件路径是: {:?}", path),
    //     None => println!("用户取消了选择"),
    // }
}


#[derive(Debug, Serialize, Deserialize)]
struct Article {
    dataregion: Option<Dataregion>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Dataregion {
    name_: Option<String>,
    note: Option<String>,
}

fn read_json<F>(path: String, mut f: F) -> i32
where
    F: FnMut(i32),
{
    let mut count_line = 0;
    let mut data_count = 0;
    let mut article = String::new();
    let start = rust_common::date::get_chrono_timestamp_millis();

    rust_common::file_util::read_by_line(&path, |line| {
        article.push_str(&line);
        count_line += 1;
        if line.starts_with("}") {
            let a = serde_json::from_str::<Article>(&article);
            if let Err(e) = a {
                error!("article:{}, \nerror:{}", article, e);
                return false;
            }
            data_count += 1;
            if data_count % 100 == 0 {
                f(data_count);

            }

            article.clear();
        }
        true
    })
    .unwrap();
    let end = rust_common::date::get_chrono_timestamp_millis();
    log::info!("analysis completed, take time: {} s, count:{}", (end-start)/1000, data_count);

    f(data_count);

    data_count
}

///读取大文件
fn process_large_json(path: &str) -> AnyResult<usize> {

    let start = rust_common::date::get_chrono_timestamp_millis();
    let file = File::open(path).to_any_result()?;
    // 1. 将文件映射到内存 (不占用物理内存，由 OS 调度)
    let mmap = unsafe { Mmap::map(&file).to_any_result()? };
    let bytes = &mmap[..];
    let len = bytes.len();
    info!("process_large_json:{}, len:{}", path, len);
    // 2. 设定切分大小，比如 64MB 一个任务
    let chunk_size = 64 * 1024 * 1024;

    // 1. 生成初始切分点
    let mut chunks = Vec::new();
    let mut pos = 0;
    while pos < len {
        let start = pos;
        let mut end = (pos + chunk_size).min(len);
        // 2. 核心优化：对齐边界
        // 寻找当前块结束后的第一个 "\n}"
        if end < len {
            while end < len {
                // 匹配 \n}
                if bytes[end-1] == b'\n' && bytes[end] == b'}' {
                    end += 1; // 包含这个 }
                    break;
                }
                end += 1;
            }
        }
        info!("chunk, start:{}, end:{}", start, end);

        chunks.push(&bytes[start..end]);
        pos = end; // 下一个块从这里开始

    }
    info!("chunk size: {}", chunks.len());

    // 4. 并行处理每一个 Chunk
    let total_data_count: usize = // 3. 并行解析每一个已经对齐的 Chunk
        chunks.into_par_iter().map(|chunk| {
            let mut count = 0;
            // 使用 serde_json 的流式解析器，它比 from_str 更快，且能处理连续 JSON
            let stream = serde_json::Deserializer::from_slice(chunk).into_iter::<Article>();

            for result in stream {
                match result {
                    Ok(_) => count += 1,
                    Err(e) => {
                        // 这里可以记录解析失败的行
                        log::error!("解析错误: {}", e);
                    }
                }
            }
            count
        }).sum();

    let end = rust_common::date::get_chrono_timestamp_millis();
    log::info!("analysis completed, take time: {} s, count:{}", (end-start)/1000, total_data_count);

    Ok(total_data_count) //5669072
}
