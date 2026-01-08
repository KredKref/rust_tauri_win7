npm install
cargo install tauri-cli



### win7

pdfium-render 要 pdfium库 pdfium.dll(so)
下载地址:https://github.com/bblanchon/pdfium-binaries/releases/tag/chromium/6555
使用107版本

webview离线包下载: https://github.com/westinyang/WebView2RuntimeArchive/releases?page=3
使用107版本兼容win7

解压后放到src-tauri目录，
tauri.conf配置中指定webview2目录


onnx运行环境下载地址 https://github.com/microsoft/onnxruntime

win7版本 onnxruntime 1.20
https://github.com/yycmagic/onnxruntime-for-win7

win7需要安装sp1更新包和vc库，更新包在百度网盘 win7-update-sp1.zip




### bundle示例
tauri 2.xx
```json
  "bundle": {
    "active": true,
    "targets": "all",
	"windows": {
		"webviewInstallMode": {
          "type": "fixedRuntime",
          "path": "Microsoft.WebView2.FixedVersionRuntime.107.0.1418.62.x86"
        }
    },

    "bundle": {
    "active": true,
    "targets": "all",
	"windows": {
        "webviewInstallMode": {
          "type": "offlineInstaller",
          "silent": true
        }
    },
```


# 使用nightly版本可以自建标准库
#rustup toolchain install nightly-i686-pc-windows-msvc

# 用64位编译器（32位容易内存移除）
rustup toolchain install nightly-x86_64-pc-windows-msvc
rustup toolchain install nightly-i686-pc-windows-msvc

# 切换
#rustup default nightly-i686-pc-windows-msvc

rustup default nightly-x86_64-pc-windows-msvc

rustup default nightly-i686-pc-windows-msvc
# 添加源码
rustup component add rust-src

### 运行：




cargo tauri dev -- --target x86_64-win7-windows-msvc -Zbuild-std

### 打包：

```sh
cargo tauri build --bundles nsis  -- --target x86_64-win7-windows-msvc -Zbuild-std
cargo tauri build --bundles nsis  -- --target i686-win7-windows-msvc -Zbuild-std


注意:  -- --target i686-win7-windows-msvc -Zbuild-std 是内部rust的编译参数，编译后的文件在i686-win7-windows-msvc、
而 --bundles nsis 是tauri的参数，tauri不支持 i686-win7-windows-msvc -Zbuild-std， 所以打包后的bundle中的安装文件是那个的release的
```


方案2：
使用了ort（onnx 运行环境）
win7打包时设置环境变量：
```aiignore
1. 设置 ONNX Runtime 库文件的位置 (指向包含 .lib 文件的文件夹)
$env:ORT_LIB_LOCATION = "D:\你的路径\onnxruntime-win-x64-1.15.0\lib"

2. 禁止下载
$env:ORT_STRATEGY = "prevent_download"

3. 强制动态链接
$env:ORT_PREFER_DYNAMIC_LINK = "true"
```
只编译不打包, 打包可以使用 nsis对 i686-win7-windows-msvc/release的文件单独打包
或者直接拷贝出来作为绿色版运行
```sh

cargo tauri build --no-bundle -- --target i686-win7-windows-msvc -Zbuild-std
cargo tauri build --no-bundle -- --target x86_64-win7-windows-msvc -Zbuild-std

```