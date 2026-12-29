//! `Uri`：方案/权限/路径/查询/片段五段式，纯 std 实现，供无网络文件模型使用。

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Uri {
    pub scheme: String,
    pub authority: String,
    pub path: String,
    pub query: String,
    pub fragment: String,
}

impl Uri {
    pub fn new(scheme: &str, authority: &str, path: &str, query: &str, fragment: &str) -> Self {
        Uri { scheme: scheme.into(), authority: authority.into(), path: path.into(), query: query.into(), fragment: fragment.into() }
    }

    /// `Uri.parse`：解析 `scheme://authority/path?query#fragment`；无 `scheme:` 前缀返回 Err；`strict` 为 true 时拒绝控制字符与空格。
    pub fn parse(value: &str, strict: bool) -> Result<Uri, String> {
        if strict && value.chars().any(|c| c.is_control() || c == ' ') {
            return Err(format!("invalid uri: {:?}", value));
        }
        let (head, fragment) = match value.split_once('#') {
            Some((a, b)) => (a, b),
            None => (value, ""),
        };
        let (head, query) = match head.split_once('?') {
            Some((a, b)) => (a, b),
            None => (head, ""),
        };
        let (scheme, rest) = head.split_once(':').ok_or_else(|| format!("missing scheme: {}", value))?;
        if scheme.is_empty() || !scheme.chars().all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '-' || c == '.') {
            return Err(format!("invalid scheme: {}", scheme));
        }
        let (authority, path) = if let Some(r) = rest.strip_prefix("//") {
            match r.split_once('/') {
                Some((a, p)) => (a.to_string(), format!("/{}", p)),
                None => (r.to_string(), String::new()),
            }
        } else {
            (String::new(), rest.to_string())
        };
        Ok(Uri { scheme: scheme.to_string(), authority, path, query: query.to_string(), fragment: fragment.to_string() })
    }

    pub fn file(path: &str) -> Uri {
        let p = if path.starts_with('/') { path.to_string() } else { format!("/{}", path) };
        Uri::new("file", "", &p, "", "")
    }

    pub fn join_path(base: &Uri, segments: &[&str]) -> Uri {
        let mut u = base.clone();
        for s in segments {
            if !u.path.ends_with('/') {
                u.path.push('/');
            }
            u.path.push_str(s.trim_start_matches('/'));
        }
        u
    }

    pub fn with(&self, changes: UriChange) -> Uri {
        Uri {
            scheme: changes.scheme.unwrap_or_else(|| self.scheme.clone()),
            authority: changes.authority.unwrap_or_else(|| self.authority.clone()),
            path: changes.path.unwrap_or_else(|| self.path.clone()),
            query: changes.query.unwrap_or_else(|| self.query.clone()),
            fragment: changes.fragment.unwrap_or_else(|| self.fragment.clone()),
        }
    }

    pub fn to_string_value(&self) -> String {
        let mut s = format!("{}:", self.scheme);
        if !self.authority.is_empty() || (self.path.starts_with('/') && self.scheme == "file") {
            s.push_str("//");
            s.push_str(&self.authority);
        }
        s.push_str(&self.path);
        if !self.query.is_empty() {
            s.push('?');
            s.push_str(&self.query);
        }
        if !self.fragment.is_empty() {
            s.push('#');
            s.push_str(&self.fragment);
        }
        s
    }
}

#[derive(Default)]
pub struct UriChange {
    pub scheme: Option<String>,
    pub authority: Option<String>,
    pub path: Option<String>,
    pub query: Option<String>,
    pub fragment: Option<String>,
}

impl fmt::Display for Uri {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_string_value())
    }
}
