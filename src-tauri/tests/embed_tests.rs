//!@author denglibin
//!@date 2026/1/5 9:35
//!@desc

pub mod tests{
    use rust_tauri_win7_lib::embed::EmbedModel;

    #[test]
    pub fn test_embed()->Result<(), Box<dyn std::error::Error>> {
        let mut model = EmbedModel::new()?;
        let text1 = "得益于免签政策红利的持续释放，“中国游”“中国购”在海外平台热度不减，来华品尝美食、饱览美景、跨境购物成为海外游客假期休闲的热门选择。据山东出入境边防检查总站统计，2026年元旦假期，山东各空海港口岸出入境人员5.5万余人次，较2025年元旦假期增长12.3%".to_string();
        let text2 = "日前，马斯克在社交媒体上透露，无人驾驶网约车Cybercab将于2026年4月开启正式量产，目前只是测试生产系统。此前，Cybercab已经现身美国奥斯汀的街道上，该城市为特斯拉Robotaxi共享出行的首座城市。".to_string();
        let vectors = model.embed_passages(&vec![text1, text2])?;

        println!("{},{}", vectors[0].len(), vectors[1].len());
        let vector = model.embed_query("2026年元旦假期，山东各空海港口岸出入境人员情况")?;
        println!("{}", vector.len());
        Ok(())

    }
}