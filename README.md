# WASM 文件处理与聚类分析规范

## 项目概览
- **项目名称**: wasm-file-upload
- **类型**: Rust WebAssembly 工具库
- **核心功能**: 一个由 Rust 编译的 WASM 模块，接收前端上传的文件数据，执行高性能处理（计算哈希、文件大小、地理空间聚类分析等）并返回结果。
- **目标用户**: 学习 WASM 文件处理及高性能计算的开发者。

## 技术栈
- **后端**: Rust + wasm-bindgen + wasm-pack
- **前端**: 原生 HTML/JS
- **构建工具**: wasm-pack
- **核心依赖**: `kiddo` (KD-Tree), `csv`, `serde`

## 项目结构
```
wasm-file-upload/src/
├── lib.rs      # 入口文件，定义 WASM 导出接口
├── cluster.rs  # 地理空间聚类逻辑 (DBSCAN + KD-Tree)
├── error.rs    # 错误处理 (ErrorCode, WasmError, create_error)
├── file.rs     # 文件基础处理 (FileResult, FileProcessor)
└── hash.rs     # 哈希计算 (HashCalculator)
```

## 功能规范

### 核心特性
1. **基于 WASM 的文件上传处理**
   - JavaScript 将文件字节流传递给 WASM 模块
   - WASM 模块在内存中处理文件数据
   - 将处理结果（JSON 格式）返回给 JavaScript

2. **高性能地理空间聚类 (DBSCAN)**
   - 解析 CSV 格式的经纬度数据
   - 使用 KD-Tree 加速空间邻居搜索
   - **支持 `minClusterSize` 过滤**：自动剔除成员数量不足的聚类
   - 自动处理城市级尺度的经纬度投影补偿

3. **文件基础信息提取**
   - 计算文件大小
   - 计算文件的 SHA-256 哈希值
   - 提取并解码 UTF-8 文本内容

### 关键 WASM API

#### 文件处理接口
```rust
#[wasm_bindgen]
pub fn process_file(data: &[u8]) -> Result<String, JsValue>
// 返回 JSON: {"size": number, "hash": "sha256 hex string", ...}
```

#### 地理聚类接口
```rust
#[wasm_bindgen]
pub fn cluster_csv(
    csv_data: &[u8],
    lng_field: &str,
    lat_field: &str,
    min_cluster_size: usize,
    min_samples: Option<usize>,
    epsilon: Option<f64>,
) -> Result<String, JsValue>
// 返回 JSON: {"labels": [...], "num_clusters": number, "num_noise": number, "cluster_sizes": {...}}
```

## 运行流程
1. 用户在 HTML 页面选择 CSV 或其他文件。
2. JavaScript 将文件转换为 `Uint8Array` 并传递给 WASM 模块。
3. WASM 模块根据指令执行哈希计算或 DBSCAN 聚类。
4. 聚类结果（包含每个点的标签和统计信息）实时返回并解析。
5. 前端根据聚类标签进行地图可视化或数据分析。

## 验收标准
- [x] Rust 代码成功编译为 WASM
- [x] WASM 模块能正确接收 JS 传递的字节流
- [x] SHA-256 哈希计算准确
- [x] **聚类算法支持最小成员数 (minClusterSize) 过滤**
- [x] **聚类 ID 在过滤后保持连续分配**
- [x] 各种异常情况（空文件、字段缺失等）有完善错误提示
