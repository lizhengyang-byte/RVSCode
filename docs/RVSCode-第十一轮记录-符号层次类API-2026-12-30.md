# RVSCode 第十一轮记录：8 个符号层次类全成员实现（2026-12-30）

## 一、实现范围（`crates/rvscode-api/src/hierarchy.rs`）
`SymbolInformation`、`DocumentSymbol`、`SelectionRange`、`LinkedEditingRanges`、`CallHierarchyItem`、`CallHierarchyIncomingCall`、`CallHierarchyOutgoingCall`、`TypeHierarchyItem`。

- `SymbolInformation`：`new` 与 `from_range` 两个构造重载；字段 `name/kind/container_name/location/tags`。
- `DocumentSymbol`：`name/detail/kind/tags/range/selection_range/children`（children 为 Vec，可嵌套）。
- `SelectionRange`：`range` + `parent: Option<Box<SelectionRange>>`。
- `LinkedEditingRanges`：`ranges: Vec<Range>`、`word_pattern: Option<String>`（dts 为 RegExp，Rust 侧存正则源串）。
- `CallHierarchyItem`/`TypeHierarchyItem`：`name/kind/tags/detail/uri/range/selection_range`；`CallHierarchyIncomingCall.from` 与 `CallHierarchyOutgoingCall.to` 语义字段。
- 差异：联合/重载以多构造函数表达；RegExp 以源串表达。

## 二、测试
- 新增 `crates/rvscode-api/tests/classes_round11.rs`：6 项，覆盖 8 个类全部公开成员。
- 工作区 `cargo test --release --workspace`：**81 项全通过**（api 37、cli 5、config 8、core 17、regex 5、text 9）。

## 三、覆盖率（COV-1）
- 105/758（13.85%）→ **113/758（14.91%）**；class 39/123 → **47/123（38.2%）**；enum 65/65；interface 1/306；const/function/namespace 仍为 0。

## 四、如实差距
- 未实现：class 余 76、interface 余 305、const 93、function 156、namespace 15，共 645 符号。
- 扩展宿主/Node 运行时、LSP/DAP、内嵌终端、SCM、远程开发、签名安装包、Beta 均无；验收结论仍为**不通过**。
