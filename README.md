# RVSCode

以 Rust 重写 VS Code（Code-OSS）的开源项目。目标：界面、编辑器内核、工作台用 Rust 实现；扩展宿主保留 Node.js 兼容运行时以承接扩展生态。

**当前状态：M1 起步（本机可运行内核 + CLI），距 1.0 仍远。** 已有 8 个 crate（含 eframe/egui 桌面 GUI `rvscode-gui`）、81 项测试全通过（`cargo test --release --workspace`）；when 子句引擎通过基线测试向量 parser 33/33、scanner 34/34；API 覆盖 113/758（14.91%，其中 enum 65/65、class 47/123、interface 1/306）。逐项验收结论见 [`docs/RVSCode-执行报告与验收结论-2026-12-29.md`](docs/RVSCode-执行报告与验收结论-2026-12-29.md)（验收仍为**不通过**）。

## 目录

| 路径 | 内容 |
|---|---|
| `docs/` | 总体实施方案、验收方案、执行报告与验收结论、各轮记录 |
| `crates/rvscode-text` | 文本模型：UTF-16 位置映射、区间编辑、undo/redo、fuzz 10 万次；vscode API 兼容 `Position`/`Range`/`Selection` 全成员 |
| `crates/rvscode-config` | when 子句引擎：Scanner + Parser + 规范化（De Morgan、AND 分配、归约）+ 求值（真值、宽松相等、数值比较、`in`/`not in`）；基线向量测试 |
| `crates/rvscode-core` | 内核装配：文档模型（多光标/选区/查找替换）、配置服务、上下文键、命令注册表、键位解析、Editor |
| `crates/rvscode-api` | vscode.d.ts 兼容层：全部 65 个 enum（236 成员）、38 个数据类（Color/NotebookRange/FoldingRange/TabInput*/TestTag/TextEdit/Hover/MarkdownString/Diagnostic/SymbolInformation/DocumentSymbol/CallHierarchyItem 等）、`Disposable`、`EventEmitter`、`CancellationToken`/`CancellationTokenSource`、`ThemeIcon`、`Uri`、`Location` 全成员 |
| `crates/rvscode-regex` | 极简正则引擎（纯 std）：字面量、`.`、字符类、转义、分组/或、量词（贪婪回溯）、锚点、词边界，标志 `i`/`m` |
| `crates/rvscode-wasm` | wasm32 导出层（C ABI）：`rvscode_when`、`rvscode_regex_test`、`rvscode_text_stats`，供网页版内嵌 |
| `crates/rvscode-gui` | 桌面 GUI（eframe/egui 0.29）：菜单栏、活动栏、资源管理器、多标签编辑、查找替换、命令面板、when 求值、状态栏、CJK 字体回退 |
| `web/` | 网页版源码（`index.html`/`style.css`/`app.js`）与单文件打包脚本 `build_web.py` |
| `crates/rvscode-cli` | 命令行 `rvscode`：`when` 求值、脚本化编辑、`commands`/`keymap`、`api enums`/`api enum <Name>` |
| `tools/` | M0 清单抽取、覆盖率统计、基线测试向量抽取、枚举代码生成 `gen_enums.py` |
| `reports/m0/` | 基线摘要、贡献点底册、覆盖率报告；`inventory_api.csv`、`inventory_commands.csv` 由 `tools/m0_extract_inventories.py` 就地生成（未随仓库分发） |
| `reports/evidence/` | 测试原始输出、向量回归、CLI/Windows/Web/GUI 实测证据 |
| `impl/` | API 实现台账与判定口径（见 `impl/README.md`） |

基线：Code-OSS `main`，commit `ad79150669ec7bdb26575cddb46783b9c3595d87`（2026-12-29 冻结）。基线源码不随仓库分发。

## 构建与测试

```bash
cargo test --release --workspace      # 81 项：text 9、config 8、core 17、api 37、regex 5、cli 集成 5
cargo build --release                 # 产出 target/release/rvscode
```

核心 crate 无第三方依赖；GUI crate 依赖 crates.io 的 eframe/egui/regex。

## 运行 CLI

```bash
target/release/rvscode when 'editorTextFocus && editorLanguageId == rust' editorTextFocus=true editorLanguageId=rust
target/release/rvscode commands
target/release/rvscode keymap
target/release/rvscode api enums
target/release/rvscode api enum EndOfLine
```

脚本命令全集见 `rvscode --help`。

## 三端产物（0.1.0）

| 端 | 构建 | 运行 |
|---|---|---|
| Linux x64 | `cargo build --release --bin rvscode` | `target/release/rvscode --help` |
| 桌面 GUI | `cargo build --release -p rvscode-gui`（Linux 需 X11/Wayland + OpenGL） | `./target/release/rvscode-gui [file]` |
| Windows x64 | `rustup target add x86_64-pc-windows-gnu`；`cargo build --release --target x86_64-pc-windows-gnu --bin rvscode -p rvscode-gui`，配 `-C linker=rust-lld`、`-C link-self-contained=yes` 及 mingw 运行库 `-L` | `rvscode.exe --help`（CLI）、`rvscode-gui.exe [file]`（GUI，均已在 Windows 实机验证） |
| 网页版 | `rustup target add wasm32-unknown-unknown && cargo build --release --target wasm32-unknown-unknown -p rvscode-wasm && python3 web/build_web.py` | 浏览器打开 `web/rvscode-web.html`（单文件离线） |

详见 `docs/RVSCode-第六轮记录-三端产物-2026-12-30.md`、`docs/RVSCode-第七轮记录-桌面GUI-2026-12-30.md`、`docs/RVSCode-第八轮记录-WindowsGUI实机验证-2026-12-30.md`、`docs/RVSCode-第九轮记录-枚举与值类API-2026-12-30.md`、`docs/RVSCode-第十轮记录-数据类API-2026-12-30.md`、`docs/RVSCode-第十一轮记录-符号层次类API-2026-12-30.md`。

## 已知边界（截至 2026-12-30）

- `=~` 正则仅解析/序列化/规范化；正则引擎已独立实现，但与 `rvscode-config` 的求值尚未接线。
- 已有 Windows CLI+GUI exe / Linux CLI+GUI / 单文件网页版；仍无扩展宿主/Node 运行时、LSP/DAP/内嵌终端/SCM、远程开发、签名安装包、Beta 外测。API 覆盖率 14.91%（enum 100%），验收结论仍为不通过。

## 许可证

MIT，见 `LICENSE`。Code-OSS 基线为 MIT 许可，微软商标、Marketplace 服务与专有扩展不在复刻范围内。
