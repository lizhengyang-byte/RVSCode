# RVSCode

以 Rust 重写 VS Code（Code-OSS）的开源项目。目标：界面、编辑器内核、工作台用 Rust 实现；扩展宿主保留 Node.js 兼容运行时以承接扩展生态。

**当前状态：M0 阶段，未达 1.0。** 已交付基线冻结、三张底册（API / 命令 / 贡献点）、两个可编译测试的 Rust 起步 crate。逐项验收结论见 [`docs/RVSCode-执行报告与验收结论-2026-12-29.md`](docs/RVSCode-执行报告与验收结论-2026-12-29.md)。

## 目录

| 路径 | 内容 |
|---|---|
| `docs/` | 总体实施方案、验收方案、执行报告与验收结论 |
| `crates/rvscode-text` | 文本模型：UTF-16 位置映射、区间编辑、undo/redo，fuzz 10 万次 |
| `crates/rvscode-config` | when 子句解析 / 规范化序列化 / 求值（部分） |
| `tools/` | M0 清单抽取脚本、API 覆盖率统计器 |
| `reports/m0/` | 基线摘要、覆盖率报告、贡献点清单（API 与命令清单由工具就地生成） |
| `reports/evidence/` | 测试原始输出 |
| `impl/` | API 实现台账（当前为空，覆盖率 0%） |

基线：Code-OSS `main`，commit `ad79150669ec7bdb26575cddb46783b9c3595d87`（2026-12-29 冻结）。基线源码不随仓库分发。

## 构建与测试

```bash
cargo test --release
```

预期：`rvscode-text` 6 项通过（含 fuzz 10 万次），`rvscode-config` 3 项通过，0 失败。Rust 2021，无第三方依赖。

## 再生 M0 底册

```bash
git clone --filter=blob:none --no-checkout --depth 1 https://github.com/microsoft/vscode.git vscode-src
cd vscode-src && git sparse-checkout init --cone && git sparse-checkout set src/vs src/vscode-dts && git read-tree -mu HEAD && cd ..
python3 tools/m0_extract_inventories.py vscode-src reports/m0
python3 tools/api_coverage.py reports/m0/inventory_api.csv impl/api_status.csv reports/m0/cov_report.md
```

## 许可证

MIT，见 `LICENSE`。Code-OSS 基线为 MIT 许可；微软商标、Marketplace 服务与专有扩展不在复刻范围内。
