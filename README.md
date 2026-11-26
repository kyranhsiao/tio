# TIO

TIO 是基于 Tauri 2 和 SvelteKit 的桌面工具箱。目前提供字符串统计和可下载安装的随机口令生成工具。文本统计与口令生成均在本机完成。

## macOS 安装

从 [GitHub Releases](https://github.com/kyranhsiao/tio/releases) 下载 `.dmg`，打开后将 `TIO.app` 拖入「应用程序」。私有测试版采用临时签名，未经过 Apple 公证。

首次安装「随机口令生成」时，TIO 使用本机 GitHub CLI 从同版本 Release 下载工具包，校验 SHA-256 后保存到应用数据目录。GitHub CLI 需已登录可访问此私有仓库的账号，安装后即可离线使用。

```sh
gh auth login --hostname github.com
```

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
```

在 macOS 上构建通用测试安装包：

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
APPLE_SIGNING_IDENTITY=- npm run tauri -- build --target universal-apple-darwin --bundles app,dmg
```

安装包位于 `src-tauri/target/universal-apple-darwin/release/bundle/dmg/`。发布时，把同一提交中的 `tool-packages/password-generator.wasm` 随 `.dmg` 一起上传。Release 标签使用 `v` 加应用版本号，例如 `v0.1.0`。

## 本地测试工具下载

在项目目录的第一个终端启动本地工具包服务（需要 Python 3）：

```sh
npm run tool:serve
```

在第二个终端启动桌面应用，并指定使用本地测试源：

```sh
TIO_TOOL_SOURCE=local npm run tauri dev
```

打开「随机口令生成」，点击「下载并安装」。安装完成后，在第一个终端按 `Ctrl+C` 停止工具包服务，再重启桌面应用。已安装的工具仍可生成口令。在首页卡片上点击「卸载」后，可重新测试安装流程。开发模式重启时仍会启动本地界面服务。

仓库包含可直接用于本地下载测试的 `tool-packages/password-generator.wasm` 和对应的 SHA-256 摘要。TIO 从 `127.0.0.1:4174` 下载工具包，校验通过后写入应用数据目录的 `tools` 子目录。

修改工具源码后，在重新启动 TIO 前生成新的工具包和校验摘要：

```sh
rustup target add wasm32-unknown-unknown
npm run tool:build
```
