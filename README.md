npm install
cargo install tauri-cli


cargo tauri build --bundles nsis


```sh
cargo tauri build --no-bundle 

```





linux下编译运行设置动态库目录(依赖libRapidOcrOnnx.so):
export LD_LIBRARY_PATH=.:$LD_LIBRARY_PATH
