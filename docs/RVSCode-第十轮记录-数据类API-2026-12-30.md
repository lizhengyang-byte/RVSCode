# RVSCode 第十轮记录：11 个数据类全成员实现（2026-12-30）

## 一、实现范围（`crates/rvscode-api/src/data_classes.rs`）
`TextEdit`、`MarkdownString`、`Hover`、`DiagnosticRelatedInformation`、`Diagnostic`、`DocumentLink`、`ColorPresentation`、`EvaluatableExpression`、`InlineValueText`、`InlineValueVariableLookup`、`InlineValueEvaluatableExpression`。

- `TextEdit`：`new/replace/insert/delete/set_end_of_line`，字段 `range`、`new_text`、`new_eol`。
- `MarkdownString`：`new/new_with_theme_icons/append_text/append_markdown/append_codeblock`，字段 `value`、`is_trusted`、`support_theme_icons`、`support_html`、`base_uri`。
- `Hover`：`new/with_contents`，`contents: Vec<MarkdownString>`、`range`。
- `Diagnostic`：`new`（缺省 severity=Error）+ `range/message/severity/source/code/related_information/tags`；`DiagnosticCode` 枚举承载 `string | number | {value,target}` 三态。
- 其余 7 类逐字段构造与断言。
- 差异：Rust 无联合类型与重载，`MarkdownString` 构造分 `new`/`new_with_theme_icons`，`Hover` 的 `MarkedString` 统一为 `MarkdownString`，`isTrusted` 对象形态简化为 `Option<bool>`。

## 二、测试
- 新增 `crates/rvscode-api/tests/classes_round10.rs`：9 项，覆盖 11 个类全部公开成员。
- 工作区 `cargo test --release --workspace`：**75 项全通过**（api 31、cli 5、config 8、core 17、regex 5、text 9）。

## 三、覆盖率（COV-1）
- 94/758（12.40%）→ **105/758（13.85%）**；class 28/123 → **39/123（31.7%）**；enum 65/65；interface 1/306；const/function/namespace 仍为 0。

## 四、如实差距
- 未实现：class 余 84、interface 余 305、const 93、function 156、namespace 15，共 653 符号。
- 扩展宿主/Node 运行时、LSP/DAP、内嵌终端、SCM、远程开发、签名安装包、Beta 均无；验收结论仍为**不通过**。
