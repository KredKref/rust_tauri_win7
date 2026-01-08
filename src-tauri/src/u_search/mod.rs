//!@author denglibin
//!@date 2026/1/8 11:19
//!@desc usearch 向量库

use usearch::{Index, IndexOptions, MetricKind, ScalarKind};

pub fn demo() {
    // 1. 配置索引参数
    let mut options = IndexOptions::default();
    options.dimensions = 4;             // 向量维度
    options.metric = MetricKind::Cos;    // 度量标准：余弦相似度
    options.quantization = ScalarKind::F16; // 量化 512维度 百万级 F16 内存1G 根据实际情况调整 量化位数越低，精度下降，内存占用下降

    // 2. 创建并预留空间
    let mut index = Index::new(&options).expect("无法创建索引");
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

    // 5. 打印结果
    for (key, distance) in results.keys.iter().zip(results.distances.iter()) {
        println!("找到结果 -> Key: {}, 距离 (Distance): {}", key, distance);
    }
}