//! 值对象类（vscode.d.ts class 数据成员 + 构造函数 + 少量方法），逐成员对齐并测试。
//! 字段命名按 Rust 惯例 snake_case，语义与只读性对照 vscode.d.ts。

use crate::enums::{DocumentHighlightKind, FoldingRangeKind};
use crate::uri::Uri;
use rvscode_text::Range;

/// `ThemeColor`：主题色标识。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ThemeColor {
    pub id: String,
}

impl ThemeColor {
    pub fn new(id: impl Into<String>) -> Self {
        ThemeColor { id: id.into() }
    }
}

/// `CancellationError`：取消时抛出的错误类型。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CancellationError;

impl CancellationError {
    pub fn new() -> Self {
        CancellationError
    }
}

impl Default for CancellationError {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for CancellationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Canceled")
    }
}

impl std::error::Error for CancellationError {}

/// `DocumentHighlight`：文档内高亮（range + 可选 kind）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentHighlight {
    pub range: Range,
    pub kind: Option<DocumentHighlightKind>,
}

impl DocumentHighlight {
    pub fn new(range: Range, kind: Option<DocumentHighlightKind>) -> Self {
        DocumentHighlight { range, kind }
    }
}

/// `Color`：RGBA，各分量 0.0..=1.0。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub red: f64,
    pub green: f64,
    pub blue: f64,
    pub alpha: f64,
}

impl Color {
    pub fn new(red: f64, green: f64, blue: f64, alpha: f64) -> Self {
        Color { red, green, blue, alpha }
    }
}

/// `ColorInformation`：区间 + 颜色。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorInformation {
    pub range: Range,
    pub color: Color,
}

impl ColorInformation {
    pub fn new(range: Range, color: Color) -> Self {
        ColorInformation { range, color }
    }
}

/// `FoldingRange`：折叠区间（起止行 + 可选类别）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoldingRange {
    pub start: u32,
    pub end: u32,
    pub kind: Option<FoldingRangeKind>,
}

impl FoldingRange {
    pub fn new(start: u32, end: u32, kind: Option<FoldingRangeKind>) -> Self {
        FoldingRange { start, end, kind }
    }
}

/// `NotebookRange` 的 `with` 变更参数：字段为 None 表示保持原值。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NotebookRangeChange {
    pub start: Option<u32>,
    pub end: Option<u32>,
}

/// `NotebookRange`：不可变区间，`start`/`end` 只读，`isEmpty` 为派生属性。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotebookRange {
    pub start: u32,
    pub end: u32,
}

impl NotebookRange {
    pub fn new(start: u32, end: u32) -> Self {
        NotebookRange { start, end }
    }

    /// `isEmpty`：空区间（start == end）。
    pub fn is_empty(&self) -> bool {
        self.start == self.end
    }

    /// `with`：返回替换了指定端点的新区间。
    pub fn with(&self, change: NotebookRangeChange) -> NotebookRange {
        NotebookRange { start: change.start.unwrap_or(self.start), end: change.end.unwrap_or(self.end) }
    }
}

/// `DebugAdapterServer`：调试适配器 TCP 服务器地址。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DebugAdapterServer {
    pub port: u16,
    pub host: Option<String>,
}

impl DebugAdapterServer {
    pub fn new(port: u16, host: Option<impl Into<String>>) -> Self {
        DebugAdapterServer { port, host: host.map(|h| h.into()) }
    }
}

/// `DebugAdapterNamedPipeServer`：命名管道地址。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DebugAdapterNamedPipeServer {
    pub path: String,
}

impl DebugAdapterNamedPipeServer {
    pub fn new(path: impl Into<String>) -> Self {
        DebugAdapterNamedPipeServer { path: path.into() }
    }
}

/// `TestTag`：测试标签。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TestTag {
    pub id: String,
}

impl TestTag {
    pub fn new(id: impl Into<String>) -> Self {
        TestTag { id: id.into() }
    }
}

/// `TestCoverageCount`：覆盖计数 covered/total。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TestCoverageCount {
    pub covered: u32,
    pub total: u32,
}

impl TestCoverageCount {
    pub fn new(covered: u32, total: u32) -> Self {
        TestCoverageCount { covered, total }
    }
}

/// `TabInputText`：文本标签页输入。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabInputText {
    pub uri: Uri,
}

impl TabInputText {
    pub fn new(uri: Uri) -> Self {
        TabInputText { uri }
    }
}

/// `TabInputTextDiff`：文本 diff 标签页输入。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabInputTextDiff {
    pub original: Uri,
    pub modified: Uri,
}

impl TabInputTextDiff {
    pub fn new(original: Uri, modified: Uri) -> Self {
        TabInputTextDiff { original, modified }
    }
}

/// `TabInputCustom`：自定义编辑器标签页输入。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabInputCustom {
    pub uri: Uri,
    pub view_type: String,
}

impl TabInputCustom {
    pub fn new(uri: Uri, view_type: impl Into<String>) -> Self {
        TabInputCustom { uri, view_type: view_type.into() }
    }
}

/// `TabInputWebview`：webview 标签页输入。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabInputWebview {
    pub view_type: String,
}

impl TabInputWebview {
    pub fn new(view_type: impl Into<String>) -> Self {
        TabInputWebview { view_type: view_type.into() }
    }
}

/// `TabInputNotebook`：笔记本标签页输入。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabInputNotebook {
    pub uri: Uri,
    pub notebook_type: String,
}

impl TabInputNotebook {
    pub fn new(uri: Uri, notebook_type: impl Into<String>) -> Self {
        TabInputNotebook { uri, notebook_type: notebook_type.into() }
    }
}

/// `TabInputNotebookDiff`：笔记本 diff 标签页输入。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabInputNotebookDiff {
    pub original: Uri,
    pub modified: Uri,
    pub notebook_type: String,
}

impl TabInputNotebookDiff {
    pub fn new(original: Uri, modified: Uri, notebook_type: impl Into<String>) -> Self {
        TabInputNotebookDiff { original, modified, notebook_type: notebook_type.into() }
    }
}

/// `TabInputTerminal`：终端标签页输入（无成员）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabInputTerminal;

impl TabInputTerminal {
    pub fn new() -> Self {
        TabInputTerminal
    }
}

impl Default for TabInputTerminal {
    fn default() -> Self {
        Self::new()
    }
}

/// `TelemetryTrustedValue<T>`：标记为可信的遥测值包装。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TelemetryTrustedValue<T> {
    pub value: T,
}

impl<T> TelemetryTrustedValue<T> {
    pub fn new(value: T) -> Self {
        TelemetryTrustedValue { value }
    }
}
