//! 层次结构与符号类（第十一轮）：SymbolInformation/DocumentSymbol/SelectionRange 等 8 个 vscode.d.ts class。

use crate::enums::{SymbolKind, SymbolTag};
use crate::location::Location;
use crate::uri::Uri;
use rvscode_text::Range;

/// `SymbolInformation`：平坦符号信息。
#[derive(Debug, Clone, PartialEq)]
pub struct SymbolInformation {
    pub name: String,
    pub kind: SymbolKind,
    pub container_name: String,
    pub location: Location,
    pub tags: Option<Vec<SymbolTag>>,
}

impl SymbolInformation {
    pub fn new(name: impl Into<String>, kind: SymbolKind, container_name: impl Into<String>, location: Location) -> Self {
        SymbolInformation { name: name.into(), kind, container_name: container_name.into(), location, tags: None }
    }
    /// 重载 2：给定 range 与可选 uri/containerName（缺省容器名空串）。
    pub fn from_range(name: impl Into<String>, kind: SymbolKind, range: Range, uri: Option<Uri>, container_name: Option<&str>) -> Self {
        let uri = uri.unwrap_or_else(|| Uri::new("file", "", "", "", ""));
        SymbolInformation {
            name: name.into(),
            kind,
            container_name: container_name.unwrap_or("").to_string(),
            location: Location::new(uri, range),
            tags: None,
        }
    }
}

/// `DocumentSymbol`：层次化文档符号。
#[derive(Debug, Clone, PartialEq)]
pub struct DocumentSymbol {
    pub name: String,
    pub detail: String,
    pub kind: SymbolKind,
    pub tags: Option<Vec<SymbolTag>>,
    pub range: Range,
    pub selection_range: Range,
    pub children: Vec<DocumentSymbol>,
}

impl DocumentSymbol {
    pub fn new(name: impl Into<String>, detail: impl Into<String>, kind: SymbolKind, range: Range, selection_range: Range) -> Self {
        DocumentSymbol {
            name: name.into(),
            detail: detail.into(),
            kind,
            tags: None,
            range,
            selection_range,
            children: Vec::new(),
        }
    }
}

/// `SelectionRange`：选区范围链。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectionRange {
    pub range: Range,
    pub parent: Option<Box<SelectionRange>>,
}

impl SelectionRange {
    pub fn new(range: Range, parent: Option<SelectionRange>) -> Self {
        SelectionRange { range, parent: parent.map(Box::new) }
    }
}

/// `LinkedEditingRanges`：联动编辑范围。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkedEditingRanges {
    pub ranges: Vec<Range>,
    pub word_pattern: Option<String>,
}

impl LinkedEditingRanges {
    pub fn new(ranges: Vec<Range>, word_pattern: Option<&str>) -> Self {
        LinkedEditingRanges { ranges, word_pattern: word_pattern.map(|s| s.to_string()) }
    }
}

/// `CallHierarchyItem`：调用层次项。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallHierarchyItem {
    pub name: String,
    pub kind: SymbolKind,
    pub tags: Option<Vec<SymbolTag>>,
    pub detail: Option<String>,
    pub uri: Uri,
    pub range: Range,
    pub selection_range: Range,
}

impl CallHierarchyItem {
    pub fn new(kind: SymbolKind, name: impl Into<String>, detail: Option<&str>, uri: Uri, range: Range, selection_range: Range) -> Self {
        CallHierarchyItem {
            name: name.into(),
            kind,
            tags: None,
            detail: detail.map(|s| s.to_string()),
            uri,
            range,
            selection_range,
        }
    }
}

/// `CallHierarchyIncomingCall`：入调用。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallHierarchyIncomingCall {
    pub from: CallHierarchyItem,
    pub from_ranges: Vec<Range>,
}

impl CallHierarchyIncomingCall {
    pub fn new(item: CallHierarchyItem, from_ranges: Vec<Range>) -> Self {
        CallHierarchyIncomingCall { from: item, from_ranges }
    }
}

/// `CallHierarchyOutgoingCall`：出调用。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallHierarchyOutgoingCall {
    pub to: CallHierarchyItem,
    pub from_ranges: Vec<Range>,
}

impl CallHierarchyOutgoingCall {
    pub fn new(item: CallHierarchyItem, from_ranges: Vec<Range>) -> Self {
        CallHierarchyOutgoingCall { to: item, from_ranges }
    }
}

/// `TypeHierarchyItem`：类型层次项。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeHierarchyItem {
    pub name: String,
    pub kind: SymbolKind,
    pub tags: Option<Vec<SymbolTag>>,
    pub detail: Option<String>,
    pub uri: Uri,
    pub range: Range,
    pub selection_range: Range,
}

impl TypeHierarchyItem {
    pub fn new(kind: SymbolKind, name: impl Into<String>, detail: Option<&str>, uri: Uri, range: Range, selection_range: Range) -> Self {
        TypeHierarchyItem {
            name: name.into(),
            kind,
            tags: None,
            detail: detail.map(|s| s.to_string()),
            uri,
            range,
            selection_range,
        }
    }
}
