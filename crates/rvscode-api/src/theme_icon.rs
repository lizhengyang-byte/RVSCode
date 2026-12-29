//! `ThemeIcon`：id + 可选颜色串（ThemeColor 语义简化为 id 字符串）。

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeIcon {
    pub id: String,
    pub color: Option<String>,
}

impl ThemeIcon {
    pub fn new(id: impl Into<String>, color: Option<String>) -> Self {
        ThemeIcon { id: id.into(), color }
    }

    pub fn file() -> Self {
        ThemeIcon::new("file", None)
    }

    pub fn folder() -> Self {
        ThemeIcon::new("folder", None)
    }
}
