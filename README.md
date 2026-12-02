# TIO

TIO 是基于 Tauri 2 和 SvelteKit 的桌面工具箱。目前提供内置的字符串统计工具，以及可按需下载安装的随机口令生成和 Base64 编码转换工具。所有文本统计、口令生成与 Base64 转换均在本机完成。

## macOS 安装

从 [GitHub Releases](https://github.com/kyranhsiao/tio/releases) 下载 `.dmg`，打开后将 `TIO.app` 拖入「应用程序」。测试版采用临时签名，未经过 Apple 公证。

首次安装「随机口令生成」或「Base64 编码转换」等扩展工具时，TIO 会按 `tool-packages/manifest.json` 中配置的独立工具包源（默认依次尝试 `kyranhsiao/tio-tools` 的 GitHub Pages 与 Raw URL，路径格式为 `tools/<id>/<version>/<asset>`，也支持为单个工具配置 `url` 覆盖）直接通过 HTTPS 下载，校验体积上限、WASM 魔数和 SHA-256 摘要后，原子写入应用数据目录的 `tools/<id>/` 子目录，安装后即可离线使用。

## 本地开发

需要 Node.js 22.12 或更新的 22.x 版本，或 Node.js 24 及以上版本。桌面运行还需要 Rust 和对应平台的 Tauri 构建依赖。

```sh
npm ci
npm run tauri dev
```

仅预览网页时，运行 `npm run dev` 后打开 `http://127.0.0.1:1420`。工具包安装需要桌面应用。

## 检查与构建

```sh
npm run check
npm run build
cargo check --locked --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml tool_installer
```

在 macOS 上构建通用测试安装包：

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
APPLE_SIGNING_IDENTITY=- npm run tauri -- build --target universal-apple-darwin --bundles app,dmg
```

安装包位于 `src-tauri/target/universal-apple-darwin/release/bundle/dmg/`。`.dmg` 发布与 `.wasm` 工具包已完全解耦：工具包按 `tools/<id>/<version>/<asset>` 结构独立托管在 `kyranhsiao/tio-tools` 仓库（GitHub Pages / Raw URL），无需随每个 `.dmg` Release 重复上传。

## 本地测试工具下载

在项目目录的第一个终端启动本地工具包服务（需要 Python 3）：

```sh
npm run tool:serve
```

在第二个终端启动桌面应用，并指定使用本地测试源：

```sh
TIO_TOOL_SOURCE=local npm run tauri dev
```

打开「随机口令生成」或「Base64 编码转换」，点击「下载并安装」。安装完成后，在第一个终端按 `Ctrl+C` 停止工具包服务，再重启桌面应用。已安装的工具仍可离线使用。在首页卡片上点击「卸载工具」后，可重新测试安装流程。开发模式重启时仍会启动本地界面服务。

仓库包含可直接用于本地下载测试的 WASM 工具包（位于 `tool-packages/tools/<id>/<version>/<asset>`）以及清单文件 `tool-packages/manifest.json`。Debug 模式下启用 `TIO_TOOL_SOURCE=local` 时，TIO 从 `http://127.0.0.1:4174/tools/<id>/<version>/<asset>` 下载工具包，校验通过后写入应用数据目录的 `tools/<id>/` 子目录。

修改工具源码后，在重新启动 TIO 前重新编译工具包并更新 `tool-packages/manifest.json` 中的 SHA-256 摘要：

```sh
rustup target add wasm32-unknown-unknown
npm run tool:build
```
