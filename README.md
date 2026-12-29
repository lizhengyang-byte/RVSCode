# RVSCode

以 Rust 重写 VS Code（Code-OSS）的开源项目。目标：界面、编辑器内核、工作台用 Rust 实现；扩展宿主保留 Node.js 兼容运行时以承接扩展生态。

**当前状态：M1 起步（本机可运行内核 + CLI），距 1.0 仍远。** 已有 7 个 crate、49 项测试全通过（`cargo test --release --workspace`）；when 子句引擎通过基线测试向量 parser 33/33、scanner 34/34；API 覆盖 10/758（1.32%）。逐项验收结论见 [`docs/RVSCode-执行报告与验收结论-2026-12-29.md`](docs/RVSCode-执行报告与验收结论-2026-12-29.md)（验收仍为**不通过**）。

## 目录

| 路径 | 内容 |
|---|---|
| `docs/` | 总体实施方案、验收方案、执行报告与验收结论 |
| `crates/rvscode-text` | 文本模型：UTF-16 位置映射、区间编辑、undo/redo、fuzz 10 万次；vscode API 兼容 `Position`/`Range`/`Selection` 全成员 |
| `crates/rvscode-config` | when 子句引擎：Scanner + Parser + 规范化（De Morgan、AND 分配、归约）+ 求值（真值、宽松相等、数值比较、`in`/`not in`）；基线向量测试 |
| `crates/rvscode-core` | 内核装配：文档模型（多光标/选区/查找替换）、配置服务（默认/用户/工作区/文件夹/语言覆盖）、上下文键、命令注册表、键位解析（when/优先级/双弦）、Editor |
| `crates/rvscode-api` | vscode.d.ts 兼容层：`Disposable`、`EventEmitter`、`CancellationToken`/`CancellationTokenSource`、`ThemeIcon`、`Uri`、`Location` 全成员 |
| `crates/rvscode-regex` | 极简正则引擎（纯 std）：字面量、`.`、字符类、转义、分组/或、量词（贪婪回溯）、锚点、词边界，标志 `i`/`m`；尚未接入 `rvscode-config` 的 `=~` 求值 |
| `crates/rvscode-wasm` | wasm32 导出层（C ABI）：`rvscode_when`、`rvscode_regex_test`、`rvscode_text_stats`，供网页版内嵌 |
| `web/` | 网页版源码（`index.html`/`style.css`/`app.js`）与单文件打包脚本 `build_web.py` |
| `crates/rvscode-cli` | 命令行 `rvscode`：`when` 求值、脚本化编辑（打开/编辑/撤销/保存/查找替换/键位分派）、`commands`/`keymap` |
| `tools/` | M0 清单抽取、覆盖率统计、基线测试向量抽取（`port_baseline_tests.py`） |
| `reports/m0/` | 基线摘要、贡献点底册、覆盖率报告；`inventory_api.csv`、`inventory_commands.csv` 由 `tools/m0_extract_inventories.py` 就地生成（未随仓库分发） |
| `reports/evidence/` | 测试原始输出、向量回归与 CLI 冒烟证据 |
| `impl/` | API 实现台账与判定口径（见 `impl/README.md`） |

基线：Code-OSS `main`，commit `ad79150669ec7bdb26575cddb46783b9c3595d87`（2026-12-29 冻结）。基线源码不随仓库分发。

## 构建与测试

```bash
cargo test --release --workspace      # 49 项：text 9、config 8、core 17、api 6、regex 5、cli 集成 4
cargo build --release                 # 产出 target/release/rvscode
```

Rust 2021，无第三方依赖。

## 运行 CLI

```bash
# when 子句求值
target/release/rvscode when 'editorTextFocus && editorLanguageId == rust' editorTextFocus=true editorLanguageId=rust
# -> true

# 脚本化编辑（也可 rvscode run script.txt）
printf 'open notes.md\nmove lineEnd\ntype !\nundo\ntype ?\nfind foo\nreplace foo bar\nsave\n' | target/release/rvscode run

# 列出内置命令与默认键位
target/release/rvscode commands
target/release/rvscode keymap
```

脚本命令全集见 `rvscode --help`。

## 再生 M0 底册与基线向量

```bash
git clone --filter=blob:none --no-checkout --depth 1 https://github.com/microsoft/vscode.git vscode-src
cd vscode-src && git sparse-checkout init --cone && git sparse-checkout set src/vs src/vscode-dts && git read-tree -mu HEAD && cd ..
python3 tools/m0_extract_inventories.py vscode-src reports/m0
python3 tools/api_coverage.py reports/m0/inventory_api.csv impl/api_status.csv reports/m0/cov_report.md
python3 tools/port_baseline_tests.py vscode-src crates/rvscode-config/testdata/baseline_parser_vectors.tsv parser
python3 tools/port_baseline_tests.py vscode-src crates/rvscode-config/testdata/baseline_scanner_vectors.tsv scanner
```

## 三端产物（0.1.0）

| 端 | 构建 | 运行 |
|---|---|---|
| Linux x64 | `cargo build --release --bin rvscode` | `target/release/rvscode --help` |
| Windows x64 | `rustup target add x86_64-pc-windows-gnu`；`cargo build --release --target x86_64-pc-windows-gnu --bin rvscode`，配 `-C linker=rust-lld`、`-C link-self-contained=yes` 及 mingw 运行库 `-L`（libgcc.a/libgcc_eh.a/libmingwex.a/libmsvcrt.a/libsynchronization.a） | `rvscode.exe --help`（Windows 10/11 实机已验证） |
| 网页版 | `rustup target add wasm32-unknown-unknown && cargo build --release --target wasm32-unknown-unknown -p rvscode-wasm && python3 web/build_web.py` | 浏览器打开 `web/rvscode-web.html`（单文件离线） |

详见 `docs/RVSCode-第六轮记录-三端产物-2026-12-30.md`。

## 已知边界（截至 2026-12-30）

- `=~` 正则仅解析/序列化/规范化；正则引擎已独立实现（`crates/rvscode-regex`，5 项单测，覆盖 JS 常用子集，未支持反向引用/环视/Unicode 属性类），但与 `rvscode-config` 的求值尚未接线（`EvalError::RegexUnsupported` 仍返回）；`in`/`not in`、数值比较、`!`/De Morgan/AND 分配已实现。
- 已产出 Windows exe / Linux 二进制 / 单文件网页版；但仍无 VSCode 级 GUI 工作台、无扩展宿主、无 LSP/DAP/终端/SCM、无远程开发、无签名安装包、无 Beta 外测。API 覆盖率 1.32%，验收结论仍为不通过。

## 许可证

MIT，见 `LICENSE`。Code-OSS 基线为 MIT 许可，微软商标、Marketplace 服务与专有扩展不在复刻范围内。
