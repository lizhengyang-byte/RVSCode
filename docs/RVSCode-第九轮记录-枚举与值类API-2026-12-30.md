# RVSCode 第九轮记录：vscode.d.ts 枚举全量 + 19 个值类实现（2026-12-30）

## 一、枚举 65/65（236 个成员）
- 新增 `tools/gen_enums.py`：从冻结的 vscode.d.ts 抽取全部 65 个 enum、236 个成员，生成 `crates/rvscode-api/src/enums.rs`（宏生成：`as_i32`、`from_i32`、`ALL`、`MEMBERS`、`Display`）。
- 生成期强校验：成员全部为整数判别值、无解析失败、无同枚举重复值、生成集合与 `inventory_api.csv` 的 65 个 enum 完全一致。
- 单测 `crates/rvscode-api/tests/enums.rs`（3 项）：目录 65/236 完整、20 余个代表值对照 dts、全部 65 枚举逐成员 `ALL/as_i32/from_i32/Display` 往返。
- 覆盖率：enum 类由 0/65 → **65/65（100%）**。

## 二、值类 19 个（逐成员实现并测试）
`ThemeColor`、`CancellationError`、`DocumentHighlight`、`Color`、`ColorInformation`、`FoldingRange`、`NotebookRange`（含 `isEmpty`/`with`）、`DebugAdapterServer`、`DebugAdapterNamedPipeServer`、`TestTag`、`TestCoverageCount`、`TabInputText`、`TabInputTextDiff`、`TabInputCustom`、`TabInputWebview`、`TabInputNotebook`、`TabInputNotebookDiff`、`TabInputTerminal`、`TelemetryTrustedValue<T>`。
- 实现见 `crates/rvscode-api/src/values.rs`，测试 `crates/rvscode-api/tests/values.rs`（13 项，逐字段/构造/方法断言）。

## 三、CLI 挂接
- `rvscode api enums` 列出 65 个枚举及成员数；`rvscode api enum <Name>` 输出“成员名<TAB>判别值”，未知名 exit=1。
- 集成测试 `crates/rvscode-cli/tests/cli.rs::api_enum_subcommand`。
- CLI 挂接源码（`rvscode-cli/Cargo.toml`、`src/main.rs`、`tests/cli.rs`）已推送 GitHub（commit `3db788f`），与本机逐字一致。
- Windows 实机：`rvscode.exe`（1,746,432 字节）`--version`、`api enums`（65 行）、`api enum EndOfLine`、未知名 exit=1 均通过；证据 `reports/evidence/windows-api-subcommand-test.txt`。
- 构建注记：winlibs GCC 16.2.0 运行库链接的 exe 启动即 0xC00000FD（栈溢出）；必须用 winlibs **14.2.0** 运行库链接。

## 四、覆盖率（COV-1）
- 已实现并测试：10/758（1.32%）→ **94/758（12.40%）**。
- 分项：enum 65/65；class 28/123；interface 1/306；const 0/93；function 0/156；namespace 0/15。
- 工作区测试：65 → **66 项全通过**（api 22、cli 5、config 8、core 17、regex 5、text 9）。

## 五、如实差距
- interface/function/namespace/const 四类主体（570 个符号）及 class 余下 95 个尚未实现；扩展宿主/Node 运行时、LSP/DAP、终端、SCM、远程开发均无。
- 验收结论仍为**不通过**。
