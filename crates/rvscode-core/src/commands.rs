//! 命令注册表与键位解析（FR-2/FR-10 起步）。
//!
//! 命令：id、标题、前置 when 条件；执行时先求值前置条件（对齐 vscode precondition 语义）。
//! 键位：支持 when 条件、优先级（数值大者胜，同优先级后注册者胜）、双弦（`ctrl+k ctrl+s`）。

use crate::context::ContextStore;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandDef {
    pub id: String,
    pub title: String,
    pub precondition: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryError {
    DuplicateCommand(String),
    UnknownCommand(String),
}

impl std::fmt::Display for RegistryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RegistryError::DuplicateCommand(id) => write!(f, "command already registered: {}", id),
            RegistryError::UnknownCommand(id) => write!(f, "unknown command: {}", id),
        }
    }
}
impl std::error::Error for RegistryError {}

#[derive(Debug, Clone, Default)]
pub struct CommandRegistry {
    commands: BTreeMap<String, CommandDef>,
}

impl CommandRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, def: CommandDef) -> Result<(), RegistryError> {
        if self.commands.contains_key(&def.id) {
            return Err(RegistryError::DuplicateCommand(def.id));
        }
        self.commands.insert(def.id.clone(), def);
        Ok(())
    }

    pub fn get(&self, id: &str) -> Option<&CommandDef> {
        self.commands.get(id)
    }

    pub fn contains(&self, id: &str) -> bool {
        self.commands.contains_key(id)
    }

    pub fn len(&self) -> usize {
        self.commands.len()
    }

    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }

    /// 列出全部命令（按 id 升序）。
    pub fn all(&self) -> Vec<&CommandDef> {
        self.commands.values().collect()
    }
}

// ---------------------------------------------------------------------------
// 键位
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keybinding {
    /// 规范化后的键串；双弦用单个空格分隔。
    pub key: String,
    pub command: String,
    pub when: Option<String>,
    pub priority: i32,
}

impl Keybinding {
    pub fn new(key: &str, command: &str, when: Option<&str>, priority: i32) -> Self {
        Keybinding {
            key: canonical_key(key),
            command: command.to_string(),
            when: when.map(|s| s.to_string()),
            priority,
        }
    }
}

/// 规范化按键：修饰键按 ctrl+alt+shift+meta 排序，主键小写；别名 ctrl/control、cmd/meta/win、opt/option。
pub fn canonical_key(input: &str) -> String {
    input
        .split_whitespace()
        .map(|chord| {
            let mut mods: Vec<&str> = Vec::new();
            let mut main = String::new();
            for part in chord.split('+') {
                let p = part.trim().to_lowercase();
                if p.is_empty() {
                    continue;
                }
                match p.as_str() {
                    "ctrl" | "control" => mods.push("ctrl"),
                    "alt" | "option" | "opt" => mods.push("alt"),
                    "shift" => mods.push("shift"),
                    "meta" | "cmd" | "command" | "win" | "super" => mods.push("meta"),
                    _ => main = p,
                }
            }
            mods.sort_by_key(|m| match *m {
                "ctrl" => 0,
                "alt" => 1,
                "shift" => 2,
                _ => 3,
            });
            mods.dedup();
            let mut out = mods.join("+");
            if !out.is_empty() && !main.is_empty() {
                out.push('+');
            }
            out.push_str(&main);
            out
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyResolution {
    /// 无匹配。
    None,
    /// 双弦第一段已命中，等待第二段。
    Chord { prefix: String },
    /// 命中命令。
    Command { command: String },
}

#[derive(Debug, Clone, Default)]
pub struct KeybindingResolver {
    rules: Vec<Keybinding>,
    pending: Option<String>,
}

impl KeybindingResolver {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, kb: Keybinding) {
        self.rules.push(kb);
    }

    pub fn rules(&self) -> &[Keybinding] {
        &self.rules
    }

    pub fn pending_chord(&self) -> Option<&str> {
        self.pending.as_deref()
    }

    pub fn reset_pending(&mut self) {
        self.pending = None;
    }

    /// 解析一次按键。规则筛选：key 精确匹配（考虑挂起弦）、when 求值真（求值出错视为真，对齐 vscode 容错）。
    pub fn resolve(&mut self, key: &str, ctx: &ContextStore) -> KeyResolution {
        let k = canonical_key(key);
        let combined = match &self.pending {
            Some(p) => format!("{} {}", p, k),
            None => k.clone(),
        };
        // 1. 精确命中：按 priority 降序、注册序降序取第一条激活规则
        let mut best: Option<(i32, usize, &Keybinding)> = None;
        for (idx, r) in self.rules.iter().enumerate() {
            if r.key != combined {
                continue;
            }
            let active = match &r.when {
                None => true,
                Some(w) => ctx.evaluate(w).unwrap_or(false),
            };
            if !active {
                continue;
            }
            match best {
                None => best = Some((r.priority, idx, r)),
                Some((bp, bi, _)) if (r.priority, idx) > (bp, bi) => best = Some((r.priority, idx, r)),
                _ => {}
            }
        }
        if let Some((_, _, r)) = best {
            self.pending = None;
            return KeyResolution::Command { command: r.command.clone() };
        }
        // 2. 无精确命中：若为双弦前缀（且当前无挂起），挂起等待
        if self.pending.is_none() {
            let is_prefix = self.rules.iter().any(|r| r.key.starts_with(&format!("{} ", combined)));
            if is_prefix {
                self.pending = Some(combined.clone());
                return KeyResolution::Chord { prefix: combined };
            }
        }
        self.pending = None;
        KeyResolution::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_registry_basics() {
        let mut reg = CommandRegistry::new();
        let def = CommandDef { id: "a.b".into(), title: "B".into(), precondition: None };
        assert!(reg.register(def.clone()).is_ok());
        assert_eq!(reg.register(def), Err(RegistryError::DuplicateCommand("a.b".into())));
        assert!(reg.contains("a.b"));
        assert_eq!(reg.all().len(), 1);
        assert!(reg.get("nope").is_none());
    }

    #[test]
    fn canonical_key_normalization() {
        assert_eq!(canonical_key("Shift+Ctrl+P"), "ctrl+shift+p");
        assert_eq!(canonical_key("cmd+alt+left"), "alt+meta+left");
        assert_eq!(canonical_key("Control+K Control+S"), "ctrl+k ctrl+s");
        assert_eq!(canonical_key("option+shift+ctrl+x"), "ctrl+alt+shift+x");
    }

    #[test]
    fn resolver_when_priority_and_overrides() {
        let mut r = KeybindingResolver::new();
        r.add(Keybinding::new("ctrl+k", "a.one", None, 0));
        r.add(Keybinding::new("ctrl+k", "b.two", Some("editorLanguageId == rust"), 10));
        r.add(Keybinding::new("ctrl+j", "c.default", None, 0));
        r.add(Keybinding::new("ctrl+j", "c.user", None, 5));
        r.add(Keybinding::new("ctrl+x ctrl+s", "chord.cmd", None, 0));
        let mut ctx = ContextStore::new();
        ctx.set_str("editorLanguageId", "rust");
        assert_eq!(r.resolve("ctrl+k", &ctx), KeyResolution::Command { command: "b.two".into() });
        assert_eq!(r.resolve("ctrl+j", &ctx), KeyResolution::Command { command: "c.user".into() });
        ctx.set_str("editorLanguageId", "python");
        assert_eq!(r.resolve("ctrl+k", &ctx), KeyResolution::Command { command: "a.one".into() });
        // 双弦：第一段挂起，第二段命中
        assert_eq!(r.resolve("Ctrl+X", &ctx), KeyResolution::Chord { prefix: "ctrl+x".into() });
        assert_eq!(r.pending_chord(), Some("ctrl+x"));
        assert_eq!(r.resolve("ctrl+s", &ctx), KeyResolution::Command { command: "chord.cmd".into() });
        assert!(r.pending_chord().is_none());
        // 未命中：清挂起
        assert_eq!(r.resolve("ctrl+shift+z", &ctx), KeyResolution::None);
    }
}
