# Windows 打包说明

本项目基于 Tauri v2，**无法从 macOS / Linux 交叉编译出 Windows 安装包**（官方限制），必须在 Windows 环境中执行构建。本文档说明本地打包的完整步骤，以及可选的 CI 自动打包方案。

## 一、环境准备

### 1.1 依赖清单

| 依赖 | 版本要求 | 说明 |
|---|---|---|
| Rust | stable（MSVC 工具链） | 通过 [rustup](https://rustup.rs/) 安装，默认安装 `stable-x86_64-pc-windows-msvc` |
| Visual Studio Build Tools | 2019+ | 安装时勾选「**使用 C++ 的桌面开发**」工作负载；`webp` crate 需要 C 编译器 |
| Node.js | ≥ 20 | 前端构建 |
| pnpm | ≥ 9 | `npm install -g pnpm` |
| WebView2 运行时 | — | Windows 11 已预装；Windows 10 需从[微软官网](https://developer.microsoft.com/en-us/microsoft-edge/webview2/)安装 Evergreen Bootstrapper |

### 1.2 验证环境

在 PowerShell 中执行：

```powershell
rustc --version     # rustc 1.8x.x 或更高
node --version      # v20 或更高
pnpm --version      # 9 或更高
```

确认 `cl.exe` 可用（安装 Build Tools 后，从「x64 Native Tools Command Prompt」启动，或确认 `link.exe` 在 PATH）。

## 二、构建步骤

```powershell
# 1. 拉取代码
git clone https://gitee.com/knowledgecurse/image-work.git
cd image-work

# 2. 安装前端依赖
pnpm install

# 3. 执行打包（首次构建约 5-10 分钟，编译全部 Rust 依赖）
pnpm tauri build
```

构建成功后，产物位于 `src-tauri\target\release\bundle\`：

| 产物 | 路径 | 用途 |
|---|---|---|
| NSIS 安装程序 | `nsis\Image Worker_0.1.0_x64-setup.exe` | **推荐**分发给普通用户，双击安装 |
| MSI 安装包 | `msi\Image Worker_0.1.0_x64_zh-CN.msi` | 企业环境 / 组策略部署 |
| 绿色免安装版 | `nsis\Image Worker_0.1.0_x64-setup.nsis.zip`（需配置开启） | 便携使用 |

另外 `src-tauri\target\release\image-worker.exe` 是裸可执行文件（不含安装器，缺快捷方式/卸载项），一般不直接分发。

## 三、常见问题

### 3.1 `link.exe not found` / `failed to run custom build command for webp-sys`

未安装 Visual Studio Build Tools 或未勾选 C++ 工作负载。重新运行 Build Tools 安装器，勾选「使用 C++ 的桌面开发」后重试。

### 3.2 `can't find crate for std` 或工具链报错

检查工具链是否为 MSVC 版本：

```powershell
rustup default stable-x86_64-pc-windows-msvc
```

### 3.3 启动时白屏 / 报错缺少 WebView2

目标机器未安装 WebView2 运行时，从微软官网安装 Evergreen Bootstrapper 即可。

### 3.4 构建极慢或反复下载依赖

可配置国内镜像：

```powershell
# Cargo 镜像（src-tauri 下创建 .cargo/config.toml）
[source.crates-io]
replace-with = 'mirror'
[source.mirror]
registry = "sparse+https://mirrors.tuna.tsinghua.edu.cn/crates.io-index/"

# npm 镜像
pnpm config set registry https://registry.npmmirror.com
```

### 3.5 pnpm 报 `ERR_PNPM_IGNORED_BUILDS`（esbuild）

项目 `pnpm-workspace.yaml` 已配置 `allowBuilds: esbuild: true`，正常不会出现；如出现，执行 `pnpm approve-builds` 选择允许 esbuild。

## 四、版本与品牌信息

打包的版本号、应用名、图标由 `src-tauri/tauri.conf.json` 控制：

- `productName`: `Image Worker`
- `version`: `0.1.0`（发新版时同步修改此处与 `package.json`）
- `bundle.icon`: 默认 Tauri 图标，正式分发前建议替换为自有图标（`src-tauri/icons/`，可用 `pnpm tauri icon <png路径>` 一键生成全套尺寸）

## 五、可选：CI 自动打包

如需每次发版自动产出安装包，可将仓库同步到 GitHub 并使用官方 [tauri-action](https://github.com/tauri-apps/tauri-action)：

```yaml
# .github/workflows/release.yml（示例）
name: Release
on:
  push:
    tags: ['v*']
jobs:
  build:
    strategy:
      matrix:
        platform: [windows-latest, macos-latest]
    runs-on: ${{ matrix.platform }}
    steps:
      - uses: actions/checkout@v4
      - uses: pnpm/action-setup@v4
      - uses: actions/setup-node@v4
        with:
          node-version: 22
          cache: pnpm
      - uses: dtolnay/rust-toolchain@stable
      - uses: tauri-apps/tauri-action@v0
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
        with:
          tagName: v__VERSION__
          releaseName: 'Image Worker v__VERSION__'
```

推送形如 `v0.1.1` 的 tag 即触发构建，产物自动挂到 GitHub Release。
