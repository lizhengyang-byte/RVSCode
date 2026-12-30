# API 实现台账（COV-1）

`api_status.csv` 逐项登记 `reports/m0/inventory_api.csv`（基线 `vscode.d.ts` 758 个导出符号）的实现状态。
状态取值：`implemented`（有实现无测试）/`tested`（实现且成员级单测通过）/`not_implemented`（缺省）。

## 当前已登记（113/758，覆盖率 14.91%）

| vscode.d.ts 符号 | Rust 实现位置 | 成员覆盖 | 测试 |
|---|---|---|---|
| `class Position` | `crates/rvscode-text/src/lib.rs` `struct Position` | 字段 `line`/`character` + `new`、`is_before`、`is_before_or_equal`、`is_after`、`is_after_or_equal`、`is_equal`、`compare_to`、`translate`、`with` | `api_position_members` |
| `class Range` | 同文件 `struct Range` | 字段 `start`/`end` + `new`（乱序自动交换）、`from_coords`、`is_empty`、`is_single_line`、`contains`、`is_equal`、`intersection`、`union`、`with` | `api_range_members` |
| `class Selection` | 同文件 `struct Selection` | `anchor`/`active` + `new`、`from_coords`、`start`、`end`、`is_empty`、`is_single_line`、`is_reversed`、`contains`、`is_equal`、`intersection`、`union`、`with`，`From<Selection> for Range` | `api_selection_members` |

## 判定口径与差异说明

- 计入 `tested` 的必要条件：`vscode.d.ts` 中该符号的全部公开成员（属性、构造函数、方法）在 Rust 侧有同名语义对应，且每个成员至少有 1 条断言。
- 差异：Rust 无类与重载，构造函数以 `new`/`from_coords` 命名，方法为 snake_case，属性为公开字段（无只读约束）；`contains` 的重载以 `Contained::Position`/`Contained::Range` 表达；坐标类型为 `u32`，而 vscode 构造函数的“负值钳 0”在无负入参路径下等价。
- 新增（2026-12-29 第四轮，`crates/rvscode-api`）：`class Disposable`（`new/from/dispose/is_disposed`，dispose 幂等）、`class EventEmitter`（`new/event/fire/dispose`）、`class CancellationTokenSource`（`new/token/cancel/dispose`）、`interface CancellationToken`（`is_cancellation_requested/on_cancellation_requested`，已取消时立即回调一次）、`class ThemeIcon`（`new/file/folder`，`color` 以字符串表示 ThemeColor id）、`class Uri`（`parse/file/join_path/with/to_string_value`，`strict` 拒绝控制字符与空格）、`class Location`（`new/at_position`，`uri`+`range`）。测试见 `crates/rvscode-api/tests/api.rs`。
- 第九轮（2026-12-30）：`crates/rvscode-api/src/enums.rs`（由 `tools/gen_enums.py` 生成）覆盖全部 65 个 enum / 236 个成员；`crates/rvscode-api/src/values.rs` 覆盖 19 个值类（ThemeColor、CancellationError、DocumentHighlight、Color、ColorInformation、FoldingRange、NotebookRange、DebugAdapterServer、DebugAdapterNamedPipeServer、TestTag、TestCoverageCount、7 个 TabInput*、TelemetryTrustedValue）。测试见 `tests/enums.rs`、`tests/values.rs`。
- 第十轮（2026-12-30）：`crates/rvscode-api/src/data_classes.rs` 新增 11 个数据类全成员——`TextEdit`（replace/insert/delete/setEndOfLine + newEol）、`MarkdownString`（appendText/appendMarkdown/appendCodeblock + 可选字段）、`Hover`、`DiagnosticRelatedInformation`、`Diagnostic`（含 `code` 字符串/数字/链接三态）、`DocumentLink`、`ColorPresentation`、`EvaluatableExpression`、`InlineValueText`、`InlineValueVariableLookup`、`InlineValueEvaluatableExpression`；测试 `crates/rvscode-api/tests/classes_round10.rs`（9 项）。
- 第十一轮（2026-12-30）：`crates/rvscode-api/src/hierarchy.rs` 新增 8 个符号层次类全成员——`SymbolInformation`（含两种构造重载）、`DocumentSymbol`（含 children）、`SelectionRange`、`LinkedEditingRanges`、`CallHierarchyItem`、`CallHierarchyIncomingCall`、`CallHierarchyOutgoingCall`、`TypeHierarchyItem`；测试 `crates/rvscode-api/tests/classes_round11.rs`（6 项）。
- 其余 645 个符号未实现，缺省视为 `not_implemented`，不计入覆盖率。
