# API 实现台账（COV-1）

`api_status.csv` 逐项登记 `reports/m0/inventory_api.csv`（基线 `vscode.d.ts` 758 个导出符号）的实现状态。
状态取值：`implemented`（有实现无测试）/`tested`（实现且成员级单测通过）/`not_implemented`（缺省）。

## 当前已登记（3/758，覆盖率 0.40%）

| vscode.d.ts 符号 | Rust 实现位置 | 成员覆盖 | 测试 |
|---|---|---|---|
| `class Position` | `crates/rvscode-text/src/lib.rs` `struct Position` | 字段 `line`/`character` + `new`、`is_before`、`is_before_or_equal`、`is_after`、`is_after_or_equal`、`is_equal`、`compare_to`、`translate`、`with` | `api_position_members` |
| `class Range` | 同文件 `struct Range` | 字段 `start`/`end` + `new`（乱序自动交换）、`from_coords`、`is_empty`、`is_single_line`、`contains`、`is_equal`、`intersection`、`union`、`with` | `api_range_members` |
| `class Selection` | 同文件 `struct Selection` | `anchor`/`active` + `new`、`from_coords`、`start`、`end`、`is_empty`、`is_single_line`、`is_reversed`、`contains`、`is_equal`、`intersection`、`union`、`with`，`From<Selection> for Range` | `api_selection_members` |

## 判定口径与差异说明

- 计入 `tested` 的必要条件：`vscode.d.ts` 中该符号的全部公开成员（属性、构造函数、方法）在 Rust 侧有同名语义对应，且每个成员至少有 1 条断言。
- 差异：Rust 无类与重载，构造函数以 `new`/`from_coords` 命名，方法为 snake_case，属性为公开字段（无只读约束）；`contains` 的重载以 `Contained::Position`/`Contained::Range` 表达；坐标类型为 `u32`，而 vscode 构造函数的“负值钳 0”在无负入参路径下等价。
- 其余 755 个符号未实现，缺省视为 `not_implemented`，不计入覆盖率。
