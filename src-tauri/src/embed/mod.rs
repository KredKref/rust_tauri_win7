//!@author denglibin
//!@date 2026/1/5 9:18
//!@desc 文本向量化 https://crates.io/crates/fastembed
//!
//!

use fastembed::{TextEmbedding, InitOptions, EmbeddingModel};


pub struct EmbedModel {
    inner: TextEmbedding,
}

impl EmbedModel {
    /// 初始化模型
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {

        let model = TextEmbedding::try_new(
            //使用bge-small-zh-v1.5 模型,  https://huggingface.co/Xenova/bge-small-zh-v1.5/resolve/main/onnx/model.onnx
            InitOptions::new(EmbeddingModel::BGESmallZHV15)
                .with_show_download_progress(true)
                .with_cache_dir("assets/embed_model".into()),
        )?;

        Ok(Self { inner: model })
    }

    /// 转换为单个向量 (用于查询)
    /// 自动添加 "query: " 前缀以优化检索效果
    pub fn embed_query(&mut self, text: &str) -> Result<Vec<f32>, Box<dyn std::error::Error>> {
        let text_with_prefix = format!("query: {}", text);
        // 调用内部 embed，batch size 为 1
        let result = self.inner.embed(vec![text_with_prefix], None)?;

        // 获取第一行数据并返回
        result.into_iter().next().ok_or("no embedding".into())
    }

    /// 批量转换为向量 (用于文档入库)
    /// 自动为每一行添加 "passage: " 前缀
    /// 向量维度： 512
    pub fn embed_passages(&mut self, texts: &Vec<String>) -> Result<Vec<Vec<f32>>, Box<dyn std::error::Error>> {
        let formatted_texts: Vec<String> = texts
            .into_iter()
            .map(|t| format!("passage: {}", t))
            .collect();

        let result = self.inner.embed(formatted_texts, None)?;
        Ok(result)
    }
}

