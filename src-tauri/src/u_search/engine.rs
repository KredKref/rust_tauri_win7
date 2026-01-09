//!@author denglibin
//!@date 2026/1/8 15:39
//!@desc

use anyhow::anyhow;
use log::{error, info};
use rayon::prelude::*;
use rayon::ThreadPool;
use rust_common::any_result::AnyResult;
use rust_common::any_result::ToAnyResult;

use std::fs;
use std::sync::OnceLock;
use usearch::{Index, IndexOptions, MetricKind, ScalarKind};

///示例
pub fn simple_demo() {
    // 1. 配置索引参数
    let mut options = IndexOptions::default();
    options.dimensions = 4; // 向量维度
    options.metric = MetricKind::Cos; // 度量标准：余弦相似度
    options.quantization = ScalarKind::F16; // 量化 512维度 百万级 F16 内存1G 根据实际情况调整 量化位数越低，精度下降，内存占用下降

    // 2. 创建并预留空间
    let index = Index::new(&options).expect("无法创建索引");
    index.reserve(100).expect("无法预留空间");

    // 3. 添加向量 (Key 必须是 u64)
    let vector1: Vec<f32> = vec![1.0, 0.0, 0.0, 0.0];
    let vector2: Vec<f32> = vec![0.0, 1.0, 0.0, 0.0];

    index.add(1, &vector1).expect("添加 vector1 失败");
    index.add(2, &vector2).expect("添加 vector2 失败");

    // 保存到文件
    index.save("usearch/index.usearch").unwrap();

    // 从文件加载 将整个文件再次加载进 RAM。速度快，但费内存 可以追加数据
    // index.load("index.usearch").unwrap();

    // 以只读内存映射方式打开 (适合超大索引)推荐用法。使用内存映射（mmap）。它不会立即占用 1GB 内存，
    // 而是由操作系统按需加载。这对于“百万级数据”非常友好，启动瞬间完成。
    // index.view("index.usearch").unwrap();

    // 4. 执行搜索
    let query: Vec<f32> = vec![0.9, 0.1, 0.0, 0.0];
    let results = index.search(&query, 5).expect("搜索失败");

    // 5. 打印结果 距离越近 越相似
    for (key, distance) in results.keys.iter().zip(results.distances.iter()) {
        println!("找到结果 -> Key: {}, 距离 (Distance): {}", key, distance);
    }
}

// 向量数据
pub struct VectorItem {
    pub key: u64,       //key
    pub data: Vec<f32>, //数据
}

pub struct USearchEngine {
    index_path: String,
    index: Index,
    // OnceLock 是线程安全的，初始为空，只有第一次调用 get_or_init 时才创建
    pool: OnceLock<ThreadPool>,
}
impl USearchEngine {
    /// 创建或加载索引
    /// @index_path 文件存储路径
    /// @dim 向量维度 创建时是多少，后续使用不能变
    pub fn load_or_create_index(index_path: &str, dim: usize) -> AnyResult<Self> {
        // 1. 统一配置参数 (必须与保存时的参数完全一致)
        let mut options = IndexOptions::default();
        //向量维度
        options.dimensions = dim;
        // 手动指定
        //在构建索引时，每个新加入的向量会与最接近的 $N$ 个向量建立物理连接（边）。
        //连接越多，图的连通性越好，越不容易陷入“局部最优”，准确率更高
        //建议：百万级数据通常设为 16。如果是极高维（如 1024 维以上），可以考虑设为 32。
        options.connectivity = 16; // 百万级数据用 16 足够

        //在调用 .add() 插入向量时，算法为了找到最合适的 connectivity 个连接点，内部执行的一次局部搜索的深度
        //值越大，插入越慢 ，建立的连接就越精准，整个图的结构越科学，后续搜索效果越好
        options.expansion_add = 128; // 默认 128 挺好，追求速度改 64

        //搜索时的搜索宽度 执行 .search() 时，算法在每一层图结构中维持的待观察候选节点的列表大小
        //值越大，搜索越慢 越有可能找到真正的最近邻 高精度要求：用 128 或 256
        options.expansion_search = 64; // 默认 64，追求精度改 128 或 256

        //余弦相似度
        options.metric = MetricKind::Cos;
        // 量化 512维度 百万级 F16 内存1G 根据实际情况调整 量化位数越低，精度下降，内存占用下降
        options.quantization = ScalarKind::F16;

        // 2. 在内存中初始化索引对象
        let index = Index::new(&options).to_any_result()?;

        // 3. 检查文件是否存在
        let path = std::path::Path::new(index_path);
        if path.exists() {
            // 如果存在，从磁盘加载数据到内存
            // 注意：load 会将整个文件读入 RAM，以便后续可以进行 .add() 操作
            index.load(index_path).to_any_result()?;
            info!("成功加载现有索引，当前包含 {} 条向量", index.size());
        } else {
            // 1. 获取父级路径 (path/to/my/deep/folder)
            if let Some(parent) = path.parent() {
                // 2. 递归创建所有父文件夹
                fs::create_dir_all(parent).to_any_result()?;
            }
            // 如果不存在，预留一个初始空间并保存一个空索引文件
            //预留内存空间 （插入数据时，可以根据数据量大小调整）
            //512 维 F16 向量的内存
            //10 万条约 100MB   50 万条：约 500MB   100 万条：约1GB    500万条：约 5GB
            index.reserve(10_000).to_any_result()?;
            index.save(index_path).to_any_result()?;
            info!("未发现现有索引，已创建新索引文件");
        }
        Ok(USearchEngine {
            index,
            index_path: index_path.into(),
            // 仅仅是创建一个空的“锁”，没有任何性能开销
            pool: OnceLock::new(),
        })
    }
    /// 内部私有方法：获取线程池，如果不存在则初始化
    fn get_or_init_pool(&self, threads: usize) -> AnyResult<&ThreadPool> {
        // 1. 快速路径：如果已经初始化，直接返回引用
        if let Some(pool) = self.pool.get() {
            return Ok(pool);
        }

        // 2. 慢速路径：还没初始化，尝试创建线程池
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .to_any_result()?; // 错误被包装并抛出

        // 3. 尝试放入 OnceLock。
        // set 可能会失败（如果在上面计算期间，另一个线程抢先 set 了），
        // 但这没关系，set 失败会把刚创建的 pool 返回，我们直接丢弃即可（由 Rust 自动 Drop 释放资源）
        let _ = self.pool.set(pool);

        // 此时池一定存在，安全取出引用
        let p = self.pool.get();
        if let Some(p) = p.as_ref() {
            Ok(p)
        } else {
            Err(anyhow!("{}", "线程池创建失败"))
        }
    }

    ///插入数据
    pub fn insert_vector(&self, vectors: &Vec<VectorItem>) -> AnyResult<()> {
        let start = rust_common::date::get_chrono_timestamp_millis();
        if vectors.is_empty() {
            return Ok(());
        }
        let len = vectors.len();

        // 1. 关键优化：根据当前已有量 + 本次新增量，提前预留内存
        let new_capacity = self.index.size() + vectors.len();
        self.index.reserve(new_capacity).to_any_result()?;

        // 2. 循环添加
        // for item in vectors {
        //     self.index.add(item.key, &(item.data)).to_global_result()?;
        // }

        //获取逻辑核心数（通常是并行计算的最佳线程数）
        let threads = num_cpus::get() / 2;
        // 获取物理核心数（不含超线程）
        // let physical_cpus = num_cpus::get_physical();

        //这一步是性能核心，为每个线程准备好工位
        self.index
            .reserve_capacity_and_threads(self.index.size() + vectors.len(), threads)
            .unwrap();
        let pool = self.get_or_init_pool(threads).to_any_result()?;
        //并行插入 阻塞式
        pool.install(|| {
            // 这里的 into_par_iter 会自动发现它运行在 pool 这个环境中
            // 它只会启动 8 个线程来处理 items
            vectors.par_iter().for_each(|vector| {
                // index.add 是线程安全的，直接调用
                if let Err(e) = self.index.add(vector.key, &vector.data) {
                    error!("添加失败: {}", e);
                }
            });
        });

        // 3. 持久化到磁盘
        // 注意：save 是覆盖式写入，会将内存中全量数据写入磁盘
        self.index.save(self.index_path.as_str()).to_any_result()?;
        let end = rust_common::date::get_chrono_timestamp_millis();
        info!(
            "成功插入 {} 条数据并保存,耗时:{}/ms，当前索引总量: {}",
            len,
            end - start,
            self.index.size()
        );
        Ok(())
    }

    /// 向量检索
    /// @query_vector: 查询向量
    /// @index: 索引实例
    /// @count: 召回数量 (K值)
    /// @threshold: 相似距离 阈值 越小相似度越高 一般取0.5
    pub fn search(
        &self,
        query_vector: &Vec<f32>,
        count: usize,
        threshold: f32,
    ) -> AnyResult<Vec<(u64, f32)>> {
        // 1. 核心优化：确保输入向量维度匹配，避免底层 Panic 或错误结果
        if query_vector.len() != self.index.dimensions() {
            let e = anyhow!(
                "{}",
                format!(
                    "维度不匹配: 期望 {}, 实际 {}",
                    self.index.dimensions(),
                    query_vector.len()
                )
            );
            return Err(e);
        }
        let results = self.index.search(query_vector, count).to_any_result()?;
        //返回key和距离
        let r = results
            .keys
            .into_iter()
            .zip(results.distances.into_iter())
            .filter(|(_, dist)| *dist <= threshold) //  只保留距离小的（也就是相似度高的）
            .collect::<Vec<(u64, f32)>>();
        Ok(r)
    }
}
