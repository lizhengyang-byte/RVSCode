//! 配置服务（FR-10/配置模型起步）：默认值 + 用户/工作区/文件夹三层覆盖 + 语言级覆盖。
//!
//! 键为点分扁平键（如 `editor.tabSize`），值为 JSON 风格枚举；对象值以键前缀扁平存储或
//! 直接存 `ConfigValue::Object`。生效优先级：语言覆盖（当前语言）> Folder > Workspace > User > Default。

use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ConfigScope {
    User,
    Workspace,
    Folder,
}

impl ConfigScope {
    fn index(self) -> usize {
        match self {
            ConfigScope::User => 0,
            ConfigScope::Workspace => 1,
            ConfigScope::Folder => 2,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ConfigValue {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    List(Vec<ConfigValue>),
    Object(BTreeMap<String, ConfigValue>),
}

impl ConfigValue {
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            ConfigValue::Bool(b) => Some(*b),
            _ => None,
        }
    }
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            ConfigValue::Num(n) => Some(*n),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            ConfigValue::Str(s) => Some(s),
            _ => None,
        }
    }
    /// 从命令行/脚本字面量解析：true/false/null/数字/带引号或不带引号的字符串。
    pub fn parse_literal(s: &str) -> ConfigValue {
        let t = s.trim();
        if t.eq_ignore_ascii_case("true") {
            return ConfigValue::Bool(true);
        }
        if t.eq_ignore_ascii_case("false") {
            return ConfigValue::Bool(false);
        }
        if t.eq_ignore_ascii_case("null") {
            return ConfigValue::Null;
        }
        if let Ok(n) = t.parse::<f64>() {
            if !t.is_empty() && t.chars().next().map(|c| c.is_ascii_digit() || c == '-' || c == '+').unwrap_or(false) {
                return ConfigValue::Num(n);
            }
        }
        if t.len() >= 2 && ((t.starts_with('"') && t.ends_with('"')) || (t.starts_with('\'') && t.ends_with('\''))) {
            return ConfigValue::Str(t[1..t.len() - 1].to_string());
        }
        ConfigValue::Str(t.to_string())
    }
}

#[derive(Debug, Clone, Default)]
pub struct ConfigService {
    defaults: BTreeMap<String, ConfigValue>,
    layers: [BTreeMap<String, ConfigValue>; 3],
    language_layers: [BTreeMap<String, BTreeMap<String, ConfigValue>>; 3],
    revision: u64,
    changed: Vec<String>,
}

impl ConfigService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// 自上次调用以来被写入过的键（升序去重）。
    pub fn drain_changed(&mut self) -> Vec<String> {
        let mut v = std::mem::take(&mut self.changed);
        v.sort();
        v.dedup();
        v
    }

    fn record(&mut self, key: &str) {
        self.revision += 1;
        self.changed.push(key.to_string());
    }

    pub fn register_default(&mut self, key: &str, value: ConfigValue) {
        self.defaults.insert(key.to_string(), value);
        self.record(key);
    }

    pub fn has_default(&self, key: &str) -> bool {
        self.defaults.contains_key(key)
    }

    pub fn set(&mut self, scope: ConfigScope, key: &str, value: ConfigValue) {
        self.layers[scope.index()].insert(key.to_string(), value);
        self.record(key);
    }

    pub fn remove(&mut self, scope: ConfigScope, key: &str) {
        self.layers[scope.index()].remove(key);
        self.record(key);
    }

    pub fn set_language_override(&mut self, scope: ConfigScope, language_id: &str, key: &str, value: ConfigValue) {
        self.language_layers[scope.index()]
            .entry(language_id.to_string())
            .or_default()
            .insert(key.to_string(), value);
        self.record(key);
    }

    /// 当前语言下的生效值：语言覆盖（Folder→Workspace→User）> 通用层（Folder→Workspace→User）> 默认。
    pub fn get_for(&self, key: &str, language_id: &str) -> Option<&ConfigValue> {
        for idx in (0..3).rev() {
            if let Some(lang_map) = self.language_layers[idx].get(language_id) {
                if let Some(v) = lang_map.get(key) {
                    return Some(v);
                }
            }
        }
        for idx in (0..3).rev() {
            if let Some(v) = self.layers[idx].get(key) {
                return Some(v);
            }
        }
        self.defaults.get(key)
    }

    pub fn get(&self, key: &str) -> Option<&ConfigValue> {
        self.get_for(key, "")
    }

    /// 某语言下全量生效配置（默认 + 各层覆盖）。
    pub fn effective_for(&self, language_id: &str) -> BTreeMap<String, ConfigValue> {
        let mut out = self.defaults.clone();
        for idx in 0..3 {
            for (k, v) in &self.layers[idx] {
                out.insert(k.clone(), v.clone());
            }
            if let Some(lang_map) = self.language_layers[idx].get(language_id) {
                for (k, v) in lang_map {
                    out.insert(k.clone(), v.clone());
                }
            }
        }
        out
    }

    /// 某键在所有层中的取值明细：[默认, User, Workspace, Folder, lang(User/Workspace/Folder)]。
    pub fn inspect(&self, key: &str, language_id: &str) -> Vec<(String, Option<ConfigValue>)> {
        let mut out = vec![("default".to_string(), self.defaults.get(key).cloned())];
        for (idx, name) in [(0usize, "user"), (1, "workspace"), (2, "folder")] {
            out.push((name.to_string(), self.layers[idx].get(key).cloned()));
            let lang_val = self.language_layers[idx].get(language_id).and_then(|m| m.get(key)).cloned();
            out.push((format!("[{}] {}", language_id, name), lang_val));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn precedence_default_user_workspace_folder_and_language() {
        let mut c = ConfigService::new();
        c.register_default("editor.tabSize", ConfigValue::Num(4.0));
        c.register_default("editor.wordWrap", ConfigValue::Str("off".into()));
        assert_eq!(c.get("editor.tabSize"), Some(&ConfigValue::Num(4.0)));
        c.set(ConfigScope::User, "editor.tabSize", ConfigValue::Num(2.0));
        assert_eq!(c.get_for("editor.tabSize", "rust"), Some(&ConfigValue::Num(2.0)));
        c.set(ConfigScope::Workspace, "editor.tabSize", ConfigValue::Num(8.0));
        assert_eq!(c.get_for("editor.tabSize", "rust"), Some(&ConfigValue::Num(8.0)));
        c.set_language_override(ConfigScope::User, "rust", "editor.tabSize", ConfigValue::Num(4.0));
        // 语言覆盖优先于非语言层
        assert_eq!(c.get_for("editor.tabSize", "rust"), Some(&ConfigValue::Num(4.0)));
        assert_eq!(c.get_for("editor.tabSize", "python"), Some(&ConfigValue::Num(8.0)));
        // 语言覆盖内部 Folder 压 User
        c.set_language_override(ConfigScope::Folder, "rust", "editor.tabSize", ConfigValue::Num(2.0));
        assert_eq!(c.get_for("editor.tabSize", "rust"), Some(&ConfigValue::Num(2.0)));
        c.remove(ConfigScope::Folder, "editor.nonexistent");
        let eff = c.effective_for("rust");
        assert_eq!(eff.get("editor.tabSize"), Some(&ConfigValue::Num(2.0)));
        assert_eq!(eff.get("editor.wordWrap"), Some(&ConfigValue::Str("off".into())));
    }

    #[test]
    fn changed_keys_and_inspect() {
        let mut c = ConfigService::new();
        c.register_default("a.b", ConfigValue::Bool(true));
        c.set(ConfigScope::User, "a.b", ConfigValue::Bool(false));
        let changed = c.drain_changed();
        assert_eq!(changed, vec!["a.b".to_string()]);
        assert!(c.drain_changed().is_empty());
        let ins = c.inspect("a.b", "rust");
        assert_eq!(ins[0], ("default".to_string(), Some(ConfigValue::Bool(true))));
        assert_eq!(ins[1], ("user".to_string(), Some(ConfigValue::Bool(false))));
        assert_eq!(ins[2], ("[rust] user".to_string(), None));
        assert_eq!(ins[5], ("folder".to_string(), None));
        assert!(ins.iter().any(|(name, _)| name == "[rust] folder"));
    }

    #[test]
    fn literal_parsing() {
        assert_eq!(ConfigValue::parse_literal("true"), ConfigValue::Bool(true));
        assert_eq!(ConfigValue::parse_literal("2"), ConfigValue::Num(2.0));
        assert_eq!(ConfigValue::parse_literal("-1.5"), ConfigValue::Num(-1.5));
        assert_eq!(ConfigValue::parse_literal("\"hi\""), ConfigValue::Str("hi".into()));
        assert_eq!(ConfigValue::parse_literal("hi"), ConfigValue::Str("hi".into()));
        assert_eq!(ConfigValue::parse_literal("null"), ConfigValue::Null);
    }
}
