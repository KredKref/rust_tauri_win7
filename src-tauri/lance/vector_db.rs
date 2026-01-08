//!@author denglibin
//!@date 2026/1/5 14:40
//!@desc

use std::sync::Arc;
use arrow_array::{
    Array, FixedSizeListArray, Float32Array, Int64Array, RecordBatch, RecordBatchIterator,
};
use arrow_schema::{DataType, Field, Schema};
use chrono::Duration;
use futures::TryStreamExt;
use lancedb::connection::Connection;
use lancedb::index::vector::IvfPqIndexBuilder;
use lancedb::index::Index;

use lancedb::query::{ExecutableQuery, QueryBase, Select};
use lancedb::{connect, DistanceType, Table};
use lancedb::table::{CompactionOptions, OptimizeAction, OptimizeOptions};
use log::info;

const FIELD_ID: &str = "id";
const FIELD_VECTOR: &str = "vector";
const FIELD_VECTOR_ITEM: &str = "item";

//向量维度
const VECTOR_DIM: usize = 512;

///连接db
pub async fn connect_db(db_path: &str) -> Result<Connection, Box<dyn std::error::Error>> {
    // if std::path::Path::new(db_path).exists() {
    //     std::fs::remove_dir_all(db_path).unwrap();
    // }
    let c = connect(db_path).execute().await?;
    Ok(c)
}
///创建一个向量表，只有id,和vector字段
/// @table_name 表名称
/// @dim 向量维度
pub async fn create_vec_table(
    db: &Connection,
    table_name: &str,
) -> Result<Table, Box<dyn std::error::Error>> {
    let table_names = db.table_names();
    let names = table_names.execute().await?;
    if names.contains(&table_name.to_string()) {
        return Err("表名已存在".into());
    }
    // 1. 定义表结构 (Schema)
    let schema = Arc::new(Schema::new(vec![
        Field::new(FIELD_ID, DataType::Int64, false),
        Field::new(
            FIELD_VECTOR,
            DataType::FixedSizeList(
                Arc::new(Field::new(FIELD_VECTOR_ITEM, DataType::Float32, false)),
                VECTOR_DIM as i32,
            ),
            false,
        ),
    ]));

    // 2. 执行建表
    let tbl = db.create_empty_table(table_name, schema).execute().await?;
    // create_vec_index(&tbl).await?;
    Ok(tbl)
}

//打开表
pub async fn open_table(
    db: &Connection,
    table_name: &str,
) -> Result<Table, Box<dyn std::error::Error>> {
    let tb = db.open_table(table_name).execute().await?;
    Ok(tb)
}

///向量字段建索引 使用ivfpq,要先插入部分数据才能建索引，有个训练过程
pub async fn create_vec_index(table: &Table) -> Result<(), Box<dyn std::error::Error>> {
    // By default, if the column "vector" appears to be a vector column,
    // then an IVF_PQ index with reasonable defaults is created.
    // table
    //     .create_index(&[FIELD_VECTOR], Index::Auto)
    //     .execute()
    //     .await?;

    // For advanced cases, it is also possible to specifically request an
    // IVF_PQ index and provide custom parameters.
    table
        .create_index(
            &[FIELD_VECTOR],
            Index::IvfPq(
                // Here we specify advanced indexing parameters.  In this case
                // we are creating an index that my have better recall than the
                // default but is also larger and slower.
                IvfPqIndexBuilder::default()
                    // This overrides the default distance type of l2
                    .distance_type(DistanceType::Cosine)
                    // With 1000 rows this have been ~31 by default
                    .num_partitions(50)
                    // With dimension 128 this would have been 8 by default 128维 8
                    .num_sub_vectors(64), //向量维度512, 压缩比 512/64 = 8 ,保持了极高的召回率（通常 >90%），适合大多数 RAG 应用。
            ),
        )
        .execute()
        .await?;
    // --8<-- [end:create_index]
    Ok(())
}

///向量搜索
pub async fn search_index(
    table: &Table,
    query_vector: &[f32; VECTOR_DIM],
) -> Result<RecordBatch, Box<dyn std::error::Error>> {
    // --8<-- [start:search1]
    // let query_vector = [1.0_f32; 128];
    // By default the index will find the 10 closest results using default
    // search parameters that give a reasonable tradeoff between accuracy
    // and search latency
    // let mut results = table
    //     .vector_search(&query_vector)?
    //     // Note: you should always set the distance_type to match the value used
    //     // to train the index
    //     .distance_type(DistanceType::Cosine)
    //     .execute()
    //     .await?;
    // while let Some(batch) = results.try_next().await? {
    //     println!("{:?}", batch);
    // }

    //自定搜索参数
    // We can also provide custom search parameters.  Here we perform a
    // slower but more accurate search
    let mut results = table
        .vector_search(query_vector)?
        // 手动指定列名
        .column(FIELD_VECTOR)
        .distance_type(DistanceType::Cosine) //距离类型必须与你创建索引时（create_index）指定
        // Override the default of 10 to get more rows
        .limit(15) //返回结果的数量
        // Override the default of 20 to search more partitions
        .nprobes(30) //同时搜索最近的 30 个簇
        // Override the default of None to apply a refine step
        .refine_factor(10) //先拿 150 (15*10)个候选，再用原始数据对比，精度会大幅提升
        .select(Select::Columns(vec![FIELD_ID.into(),"_distance".into()])) //指定查询字段

        .execute()
        .await?;

    if let Some(batch) = results.try_next().await? {
        return Ok(batch)
    }
    Err("无记录".into())
}

///删除表
pub async fn drop_table(
    table_name: &str,
    db: &Connection,
) -> Result<(), Box<dyn std::error::Error>> {
    let r = db.drop_table(table_name, &[]).await?;
    Ok(r)
}

///删除数据
pub async fn delete_data(predicate: &str, table: &Table) -> Result<(), Box<dyn std::error::Error>> {
    let _r = table.delete(predicate).await?;
    Ok(())
}

//插入数据
pub async fn insert_data(
    table: &Table,
    ids: &Vec<i64>,
    vectors: &Vec<Box<[f32; VECTOR_DIM]>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let ids_len = ids.len();
    let vec_len = vectors.len();
    if ids_len == 0 {
        return Ok(());
    }
    if ids_len != vec_len {
        return Err("id长度和向量长度不一致".into());
    }

    let id_array = Arc::new(Int64Array::from_iter_values(ids.iter().map(|&x| x)));

    // 1. 展平数据：将 Vec<[f32; N]> 转为 Vec<f32>
    // 使用 flat_map 或直接 collect，这对 CPU 缓存友好
    let mut flattened_vectors = Vec::with_capacity(vectors.len() * VECTOR_DIM);
    for boxed_array in vectors {
        flattened_vectors.extend_from_slice(&**boxed_array);
    }


    // 4. 手动构造 Field，确保与建表时的 "item" 字段名和可空性完全一致
    // 注意：这里的 "item" 必须与你建表时的 Field name 匹配
    let field = Arc::new(Field::new(FIELD_VECTOR_ITEM, DataType::Float32, true));

    // 3. 构造底层 values 数组
    let values_array = Float32Array::from(flattened_vectors);

    // 5. 使用 try_new
    let list_array = FixedSizeListArray::try_new(
        field,
        VECTOR_DIM as i32,
        Arc::new(values_array),
        None, // 这里不处理 null 向量，假设全都有值
    )?;

    // 建表时的 Schema 顺序是：1. id, 2. vector
    let schema = table.schema().await?; // 获取表的 Schema 以确保一致性

    let batch = RecordBatch::try_new(
        schema.clone(),
        vec![
            id_array as Arc<dyn Array>,             // 第一列：ID
            Arc::new(list_array) as Arc<dyn Array>, // 第二列：向量
        ],
    )?;

    // 1. 将 batch 放入迭代器（可以放入多个 batch 批量插入）
    let reader = RecordBatchIterator::new(vec![Ok(batch)].into_iter(), schema);

    // 2. 调用 table.add 并执行
    table.add(Box::new(reader)).execute().await?;

    info!("成功插入 {} 条数据", ids_len);
    Ok(())
}

///合并碎片文件
pub async fn optimize(table: &Table) -> Result<(), Box<dyn std::error::Error>> {

    //执行合并
    table.optimize(OptimizeAction::Compact {
        options: CompactionOptions::default(),
        remap_options: None,
    }).await?;

    //整理索引，把新数据分配到现有的 IVF 聚类中
    table.optimize(OptimizeAction::Index(OptimizeOptions::default())).await?;
    // 清理超过 xx 旧版本数据
    table.optimize(OptimizeAction::Prune {
        // older_than: Some(Duration::hours(24)), // 保留最近 24 小时
        older_than: Some(Duration::hours(4)),
        delete_unverified: Some(true),                // 如果确定没人在写，可以强制删除
        error_if_tagged_old_versions: None,
    }).await?;
    Ok(())
}
