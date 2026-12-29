//! 上下文键存储与 when 子句求值桥接（对应 FR-3/COV-5 起步）。

use rvscode_config::{eval, parse, Context, EvalError, ParseError, Value};
use std::collections::HashMap;

#[derive(Debug, Clone, Default)]
pub struct ContextStore {
    values: HashMap<String, Value>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum WhenError {
    Parse(ParseError),
    Eval(EvalError),
}

impl std::fmt::Display for WhenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WhenError::Parse(e) => write!(f, "parse error: {}", e),
            WhenError::Eval(e) => write!(f, "eval error: {}", e),
        }
    }
}
impl std::error::Error for WhenError {}

impl ContextStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, key: &str, value: Value) {
        self.values.insert(key.to_string(), value);
    }
    pub fn set_bool(&mut self, key: &str, v: bool) {
        self.set(key, Value::Bool(v));
    }
    pub fn set_str(&mut self, key: &str, v: &str) {
        self.set(key, Value::Str(v.to_string()));
    }
    pub fn set_num(&mut self, key: &str, v: f64) {
        self.set(key, Value::Num(v));
    }
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.values.get(key)
    }
    pub fn remove(&mut self, key: &str) {
        self.values.remove(key);
    }
    pub fn keys(&self) -> Vec<String> {
        let mut k: Vec<String> = self.values.keys().cloned().collect();
        k.sort();
        k
    }
    pub fn as_context(&self) -> Context {
        self.values.clone()
    }

    /// 按 when 子句求值（空串视为 true，对齐 vscode：空 when 恒真）。
    pub fn evaluate(&self, when: &str) -> Result<bool, WhenError> {
        let w = when.trim();
        if w.is_empty() {
            return Ok(true);
        }
        let expr = parse(w).map_err(WhenError::Parse)?;
        eval(&expr, &self.values).map_err(WhenError::Eval)
    }

    /// 供 CLI 使用的字面量赋值：true/false → 布尔；数字 → 数值；其余为字符串。
    pub fn assign_literal(&mut self, key: &str, raw: &str) {
        let t = raw.trim();
        let v = if t.eq_ignore_ascii_case("true") {
            Value::Bool(true)
        } else if t.eq_ignore_ascii_case("false") {
            Value::Bool(false)
        } else if t.eq_ignore_ascii_case("undefined") {
            Value::Undefined
        } else if let Ok(n) = t.parse::<f64>() {
            Value::Num(n)
        } else if t.starts_with('[') && t.ends_with(']') {
            let inner = &t[1..t.len() - 1];
            let list: Vec<Value> = inner
                .split(',')
                .map(|s| s.trim().trim_matches('\'').trim_matches('"'))
                .filter(|s| !s.is_empty())
                .map(|s| match s.parse::<f64>() {
                    Ok(n) => Value::Num(n),
                    Err(_) => Value::Str(s.to_string()),
                })
                .collect();
            Value::List(list)
        } else {
            Value::Str(t.trim_matches('\'').trim_matches('"').to_string())
        };
        self.set(key, v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluate_common_when_clauses() {
        let mut c = ContextStore::new();
        c.set_bool("editorTextFocus", true);
        c.set_str("editorLanguageId", "rust");
        c.set_str("resourceExtname", ".rs");
        c.set_bool("editorHasSelection", false);
        assert!(c.evaluate("editorTextFocus").unwrap());
        assert!(c.evaluate("editorTextFocus && editorLanguageId == rust").unwrap());
        assert!(c.evaluate("resourceExtname == .rs && !editorHasSelection").unwrap());
        assert!(!c.evaluate("editorLanguageId == python").unwrap());
        assert!(c.evaluate("").unwrap());
        assert!(matches!(c.evaluate("a =~ /x/"), Err(WhenError::Eval(_))));
        assert!(matches!(c.evaluate("a &&"), Err(WhenError::Parse(_))));
    }

    #[test]
    fn literal_assignment() {
        let mut c = ContextStore::new();
        c.assign_literal("a", "true");
        c.assign_literal("n", "42");
        c.assign_literal("s", "hello");
        c.assign_literal("list", "[1,2,3]");
        c.assign_literal("x", "undefined");
        assert_eq!(c.get("a"), Some(&Value::Bool(true)));
        assert_eq!(c.get("n"), Some(&Value::Num(42.0)));
        assert_eq!(c.get("s"), Some(&Value::Str("hello".into())));
        assert!(c.evaluate("n > 40 && a").unwrap());
        assert!(!c.evaluate("x").unwrap());
        assert_eq!(c.keys().len(), 5);
    }
}
