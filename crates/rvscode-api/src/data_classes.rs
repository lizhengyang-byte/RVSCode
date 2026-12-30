//! 数据类（第十轮）：TextEdit/MarkdownString/Hover/Diagnostic 等 11 个 vscode.d.ts class。
//! 字段 snake_case，语义对照 vscode.d.ts。

use crate::uri::Uri;
use rvscode_text::{Position, Range};

/// `Diagnostic` 的 `code` 字段：字符串、数字或带目标 Uri 的链接。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiagnosticCode {
    String(String),
    Number(i64),
    Link { value: String, target: Uri },
}

/// `TextEdit`：对文档区间的文本替换。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextEdit {
    pub range: Range,
    pub new_text: String,
    pub new_eol: Option<crate::enums::EndOfLine>,
}

impl TextEdit {
    pub fn new(range: Range, new_text: impl Into<String>) -> Self {
        TextEdit { range, new_text: new_text.into(), new_eol: None }
    }
    pub fn replace(range: Range, new_text: impl Into<String>) -> Self {
        Self::new(range, new_text)
    }
    pub fn insert(position: Position, new_text: impl Into<String>) -> Self {
        Self::new(Range::new(position, position), new_text)
    }
    pub fn delete(range: Range) -> Self {
        Self::new(range, "")
    }
    pub fn set_end_of_line(mut self, eol: crate::enums::EndOfLine) -> Self {
        self.new_eol = Some(eol);
        self
    }
}

/// `MarkdownString`：可在悬停等位置渲染的 Markdown 文本。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkdownString {
    pub value: String,
    pub is_trusted: Option<bool>,
    pub support_theme_icons: Option<bool>,
    pub support_html: Option<bool>,
    pub base_uri: Option<Uri>,
}

impl MarkdownString {
    pub fn new(value: impl Into<String>) -> Self {
        MarkdownString {
            value: value.into(),
            is_trusted: None,
            support_theme_icons: None,
            support_html: None,
            base_uri: None,
        }
    }
    pub fn new_with_theme_icons(value: impl Into<String>, support_theme_icons: bool) -> Self {
        let mut m = Self::new(value);
        m.support_theme_icons = Some(support_theme_icons);
        m
    }
    pub fn append_text(mut self, value: &str) -> Self {
        self.value.push_str(value);
        self
    }
    pub fn append_markdown(mut self, value: &str) -> Self {
        if !self.value.is_empty() {
            self.value.push_str("\n\n");
        }
        self.value.push_str(value);
        self
    }
    pub fn append_codeblock(mut self, value: &str, language: Option<&str>) -> Self {
        if !self.value.is_empty() {
            self.value.push_str("\n\n");
        }
        self.value.push_str("```");
        if let Some(l) = language {
            self.value.push_str(l);
        }
        self.value.push('\n');
        self.value.push_str(value);
        self.value.push_str("\n```");
        self
    }
}

/// `Hover`：悬停提示内容与可选范围。
#[derive(Debug, Clone, PartialEq)]
pub struct Hover {
    pub contents: Vec<MarkdownString>,
    pub range: Option<Range>,
}

impl Hover {
    pub fn new(contents: MarkdownString, range: Option<Range>) -> Self {
        Hover { contents: vec![contents], range }
    }
    pub fn with_contents(contents: Vec<MarkdownString>, range: Option<Range>) -> Self {
        Hover { contents, range }
    }
}

/// `DiagnosticRelatedInformation`：诊断关联位置。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnosticRelatedInformation {
    pub location: crate::location::Location,
    pub message: String,
}

impl DiagnosticRelatedInformation {
    pub fn new(location: crate::location::Location, message: impl Into<String>) -> Self {
        DiagnosticRelatedInformation { location, message: message.into() }
    }
}

/// `Diagnostic`：一条诊断信息。
#[derive(Debug, Clone, PartialEq)]
pub struct Diagnostic {
    pub range: Range,
    pub message: String,
    pub severity: crate::enums::DiagnosticSeverity,
    pub source: Option<String>,
    pub code: Option<DiagnosticCode>,
    pub related_information: Option<Vec<DiagnosticRelatedInformation>>,
    pub tags: Option<Vec<crate::enums::DiagnosticTag>>,
}

impl Diagnostic {
    pub fn new(range: Range, message: impl Into<String>, severity: Option<crate::enums::DiagnosticSeverity>) -> Self {
        Diagnostic {
            range,
            message: message.into(),
            severity: severity.unwrap_or(crate::enums::DiagnosticSeverity::Error),
            source: None,
            code: None,
            related_information: None,
            tags: None,
        }
    }
}

/// `DocumentLink`：文档内可点击链接。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentLink {
    pub range: Range,
    pub target: Option<Uri>,
    pub tooltip: Option<String>,
}

impl DocumentLink {
    pub fn new(range: Range, target: Option<Uri>) -> Self {
        DocumentLink { range, target, tooltip: None }
    }
}

/// `ColorPresentation`：颜色选择器中的一项展示。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColorPresentation {
    pub label: String,
    pub text_edit: Option<TextEdit>,
    pub additional_text_edits: Option<Vec<TextEdit>>,
}

impl ColorPresentation {
    pub fn new(label: impl Into<String>) -> Self {
        ColorPresentation { label: label.into(), text_edit: None, additional_text_edits: None }
    }
}

/// `EvaluatableExpression`：可求值表达式。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvaluatableExpression {
    pub range: Range,
    pub expression: Option<String>,
}

impl EvaluatableExpression {
    pub fn new(range: Range, expression: Option<impl Into<String>>) -> Self {
        EvaluatableExpression { range, expression: expression.map(|e| e.into()) }
    }
}

/// `InlineValueText`：内联值文本。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineValueText {
    pub range: Range,
    pub text: String,
}

impl InlineValueText {
    pub fn new(range: Range, text: impl Into<String>) -> Self {
        InlineValueText { range, text: text.into() }
    }
}

/// `InlineValueVariableLookup`：按变量名内联求值。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineValueVariableLookup {
    pub range: Range,
    pub variable_name: Option<String>,
    pub case_sensitive_lookup: bool,
}

impl InlineValueVariableLookup {
    pub fn new(range: Range, variable_name: Option<impl Into<String>>, case_sensitive_lookup: Option<bool>) -> Self {
        InlineValueVariableLookup {
            range,
            variable_name: variable_name.map(|v| v.into()),
            case_sensitive_lookup: case_sensitive_lookup.unwrap_or(true),
        }
    }
}

/// `InlineValueEvaluatableExpression`：按表达式内联求值。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineValueEvaluatableExpression {
    pub range: Range,
    pub expression: Option<String>,
}

impl InlineValueEvaluatableExpression {
    pub fn new(range: Range, expression: Option<impl Into<String>>) -> Self {
        InlineValueEvaluatableExpression { range, expression: expression.map(|e| e.into()) }
    }
}
