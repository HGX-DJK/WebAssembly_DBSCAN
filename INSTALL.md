# 如何安装 WebAssembly 开发环境

本项目使用 Rust 编写核心逻辑，并通过 `wasm-pack` 编译为 WebAssembly (WASM) 供前端调用。以下是完整的环境搭建与编译步骤。

## 1. 准备工作

在开始之前，请确保您的系统中已安装以下基础工具：

- **Git**: 用于克隆或管理代码。
- **浏览器**: 推荐使用 Chrome, Edge 或 Firefox (需支持 WebAssembly)。

---

## 2. 安装 Rust 编译环境

Rust 是开发 WASM 的首选语言。

### 第一步：安装 Rustup
访问 [rustup.rs](https://rustup.rs/) 并按照说明安装。
- **Windows**: 下载并运行 `rustup-init.exe`。
- **macOS/Linux**: 在终端运行：
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```

### 第二步：检查安装
打开终端或 PowerShell，输入：
```bash
rustc --version
cargo --version
```

---

## 3. 安装 Wasm-Pack

`wasm-pack` 是本项目的核心构建工具，它负责将 Rust 代码打包成前端可直接使用的 `.wasm` 和 `.js` 文件。

- **快速安装 (Windows/PowerShell)**:
  ```powershell
  cargo install wasm-pack
  ```
- **手动下载**: 访问 [wasm-pack 官网](https://rustwasm.github.io/wasm-pack/installer/) 下载二进制安装包。

---

## 4. 编译本项目

进入项目目录并执行构建指令：

1. 打开终端，进入 `wasm-file-upload` 文件夹。
2. 运行构建命令：
   ```bash
   wasm-pack build --target web
   ```

**说明**：
- `--target web` 参数会生成一个原生的 JavaScript 模块，允许您直接在 HTML 中通过 `<script type="module">` 引入。
- 编译完成后，会在 `wasm-file-upload/` 下生成一个 `pkg/` 文件夹。

---

## 常见问题处理

1. **编译错误：找不到 Linker**
   - 确保安装了 Visual Studio 的 C++ 生成工具 (Windows) 或 Xcode (macOS)。
2. **浏览器报错：MIME type 错误**
   - 确保使用的是本地 Web 服务器而不是直接双击 HTML 文件。
3. **Rust 版本过低**
   - 运行 `rustup update` 更新到最新版本。
