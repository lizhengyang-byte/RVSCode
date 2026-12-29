//! 编辑器内核装配（M1 起步）：文档集合 + 命令注册/执行 + 上下文键 + 配置 + 键位分派。

use crate::commands::{CommandDef, CommandRegistry, KeyResolution, Keybinding, KeybindingResolver, RegistryError};
use crate::config::{ConfigScope, ConfigService, ConfigValue};
use crate::context::ContextStore;
use crate::document::{Document, DocumentError, MoveDir};
use rvscode_text::{Position, Range};

#[derive(Debug, Clone, PartialEq)]
pub enum EditorError {
    Registry(RegistryError),
    Document(DocumentError),
    PreconditionFailed { id: String, when: String },
    CommandNotImplemented(String),
    NoFilePath,
    Io(String),
}

impl std::fmt::Display for EditorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EditorError::Registry(e) => write!(f, "{}", e),
            EditorError::Document(e) => write!(f, "{}", e),
            EditorError::PreconditionFailed { id, when } => {
                write!(f, "command '{}' precondition not met: {}", id, when)
            }
            EditorError::CommandNotImplemented(id) => write!(f, "command '{}' has no handler", id),
            EditorError::NoFilePath => write!(f, "document has no file path"),
            EditorError::Io(e) => write!(f, "io error: {}", e),
        }
    }
}
impl std::error::Error for EditorError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandOutput {
    pub message: String,
}

impl CommandOutput {
    fn ok(msg: &str) -> Self {
        CommandOutput { message: msg.to_string() }
    }
}

pub fn language_for_path(path: &str) -> String {
    let ext = path.rsplit('.').next().unwrap_or("").to_lowercase();
    match ext.as_str() {
        "rs" => "rust",
        "ts" | "tsx" => "typescript",
        "js" | "jsx" | "mjs" | "cjs" => "javascript",
        "json" => "json",
        "md" | "markdown" => "markdown",
        "toml" => "toml",
        "py" => "python",
        "yaml" | "yml" => "yaml",
        "html" | "htm" => "html",
        "css" => "css",
        "c" | "h" => "c",
        "cpp" | "hpp" | "cc" => "cpp",
        "go" => "go",
        "sh" | "bash" => "shellscript",
        "txt" => "plaintext",
        _ => "plaintext",
    }
    .to_string()
}

pub struct Editor {
    docs: Vec<Document>,
    active: Option<usize>,
    pub registry: CommandRegistry,
    pub context: ContextStore,
    pub config: ConfigService,
    pub keys: KeybindingResolver,
}

impl Default for Editor {
    fn default() -> Self {
        Self::new()
    }
}

impl Editor {
    pub fn new() -> Self {
        let mut registry = CommandRegistry::new();
        let builtin_commands: &[(&str, &str, Option<&str>)] = &[
            ("undo", "Undo", Some("editorTextFocus")),
            ("redo", "Redo", Some("editorTextFocus")),
            ("deleteLeft", "Delete Left", Some("editorTextFocus")),
            ("cursorLeft", "Cursor Left", Some("editorTextFocus")),
            ("cursorRight", "Cursor Right", Some("editorTextFocus")),
            ("cursorUp", "Cursor Up", Some("editorTextFocus")),
            ("cursorDown", "Cursor Down", Some("editorTextFocus")),
            ("cursorWordLeft", "Cursor Word Left", Some("editorTextFocus")),
            ("cursorWordRight", "Cursor Word Right", Some("editorTextFocus")),
            ("cursorLineStart", "Cursor Line Start", Some("editorTextFocus")),
            ("cursorLineEnd", "Cursor Line End", Some("editorTextFocus")),
            ("cursorTop", "Cursor Top", Some("editorTextFocus")),
            ("cursorBottom", "Cursor Bottom", Some("editorTextFocus")),
            ("editor.action.selectAll", "Select All", Some("editorTextFocus")),
            ("file.save", "Save", Some("editorTextFocus")),
            ("workbench.action.files.save", "Save (workbench)", Some("editorTextFocus")),
            ("workbench.action.closeActiveEditor", "Close Editor", None),
        ];
        for (id, title, when) in builtin_commands {
            registry
                .register(CommandDef { id: id.to_string(), title: title.to_string(), precondition: when.map(|s| s.to_string()) })
                .expect("builtin command id must be unique");
        }

        let mut keys = KeybindingResolver::new();
        let default_keys: &[(&str, &str, Option<&str>)] = &[
            ("ctrl+z", "undo", None),
            ("ctrl+y", "redo", None),
            ("ctrl+shift+z", "redo", None),
            ("backspace", "deleteLeft", None),
            ("left", "cursorLeft", None),
            ("right", "cursorRight", None),
            ("up", "cursorUp", None),
            ("down", "cursorDown", None),
            ("ctrl+left", "cursorWordLeft", None),
            ("ctrl+right", "cursorWordRight", None),
            ("home", "cursorLineStart", None),
            ("end", "cursorLineEnd", None),
            ("ctrl+home", "cursorTop", None),
            ("ctrl+end", "cursorBottom", None),
            ("ctrl+a", "editor.action.selectAll", None),
            ("ctrl+s", "file.save", None),
            ("ctrl+k ctrl+s", "workbench.action.files.save", None),
        ];
        for (key, cmd, when) in default_keys {
            keys.add(Keybinding::new(key, cmd, *when, 0));
        }

        let mut config = ConfigService::new();
        config.register_default("editor.tabSize", ConfigValue::Num(4.0));
        config.register_default("editor.insertSpaces", ConfigValue::Bool(true));
        config.register_default("editor.wordWrap", ConfigValue::Str("off".into()));
        config.register_default("editor.detectIndentation", ConfigValue::Bool(true));
        config.register_default("files.autoSave", ConfigValue::Str("off".into()));
        config.register_default("files.eol", ConfigValue::Str("\n".into()));

        let mut ed = Editor { docs: Vec::new(), active: None, registry, context: ContextStore::new(), config, keys };
        ed.refresh_context();
        ed
    }

    // ---------------- 文档管理 ----------------

    pub fn doc_count(&self) -> usize {
        self.docs.len()
    }

    pub fn active_index(&self) -> Option<usize> {
        self.active
    }

    pub fn active_doc(&self) -> Option<&Document> {
        self.active.and_then(|i| self.docs.get(i))
    }

    pub fn active_doc_mut(&mut self) -> Option<&mut Document> {
        match self.active {
            Some(i) => self.docs.get_mut(i),
            None => None,
        }
    }

    pub fn doc(&self, idx: usize) -> Option<&Document> {
        self.docs.get(idx)
    }

    pub fn new_document(&mut self, language_id: &str) -> usize {
        self.docs.push(Document::new(language_id));
        self.active = Some(self.docs.len() - 1);
        self.refresh_context();
        self.docs.len() - 1
    }

    /// 打开文件；文件不存在则新建空文档并绑定路径（保存时落盘）。
    pub fn open_document(&mut self, path: &str) -> Result<usize, EditorError> {
        let content = match std::fs::read_to_string(path) {
            Ok(c) => c,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(EditorError::Io(e.to_string())),
        };
        let lang = language_for_path(path);
        let mut doc = Document::from_text(Some(path.to_string()), &lang, &content);
        let tab = self.config.get_for("editor.tabSize", &lang).and_then(|v| v.as_f64()).unwrap_or(4.0) as u32;
        let spaces = self.config.get_for("editor.insertSpaces", &lang).and_then(|v| v.as_bool()).unwrap_or(true);
        doc.apply_tab_settings(tab, spaces);
        self.docs.push(doc);
        self.active = Some(self.docs.len() - 1);
        self.refresh_context();
        Ok(self.docs.len() - 1)
    }

    pub fn close_active(&mut self) -> Result<(), EditorError> {
        let Some(i) = self.active else {
            return Err(EditorError::Document(DocumentError::NoActiveDocument));
        };
        self.docs.remove(i);
        if self.docs.is_empty() {
            self.active = None;
        } else {
            self.active = Some(i.min(self.docs.len() - 1));
        }
        self.refresh_context();
        Ok(())
    }

    /// 保存当前文档（按 model.eol 输出 CRLF 或 LF）。
    pub fn save(&mut self) -> Result<String, EditorError> {
        let Some(doc) = self.active_doc_mut() else {
            return Err(EditorError::Document(DocumentError::NoActiveDocument));
        };
        let Some(path) = doc.path.clone() else {
            return Err(EditorError::NoFilePath);
        };
        let mut content = doc.text();
        if doc.eol == crate::document::Eol::CrLf {
            content = content.replace('\n', "\r\n");
        }
        std::fs::write(&path, content).map_err(|e| EditorError::Io(e.to_string()))?;
        doc.mark_saved();
        self.refresh_context();
        Ok(path)
    }

    pub fn save_as(&mut self, path: &str) -> Result<String, EditorError> {
        if let Some(doc) = self.active_doc_mut() {
            doc.path = Some(path.to_string());
            doc.language_id = language_for_path(path);
        } else {
            return Err(EditorError::Document(DocumentError::NoActiveDocument));
        }
        self.save()
    }

    // ---------------- 文本操作入口（供 CLI / 命令处理器） ----------------

    pub fn type_text(&mut self, text: &str) -> Result<Position, EditorError> {
        let Some(doc) = self.active_doc_mut() else {
            return Err(EditorError::Document(DocumentError::NoActiveDocument));
        };
        let pos = doc.insert_text(text);
        self.refresh_context();
        Ok(pos)
    }

    pub fn edit_range(&mut self, range: Range, text: &str) -> Result<Position, EditorError> {
        let Some(doc) = self.active_doc_mut() else {
            return Err(EditorError::Document(DocumentError::NoActiveDocument));
        };
        let end = doc.apply_edit(range, text);
        self.refresh_context();
        Ok(end)
    }

    pub fn move_cursor(&mut self, dir: MoveDir, extend: bool) -> Result<Position, EditorError> {
        let Some(doc) = self.active_doc_mut() else {
            return Err(EditorError::Document(DocumentError::NoActiveDocument));
        };
        doc.move_cursor(dir, extend);
        let pos = doc.primary_selection().active;
        self.refresh_context();
        Ok(pos)
    }

    pub fn set_selection(&mut self, anchor: Position, active: Position) -> Result<(), EditorError> {
        let Some(doc) = self.active_doc_mut() else {
            return Err(EditorError::Document(DocumentError::NoActiveDocument));
        };
        doc.set_selection(anchor, active);
        self.refresh_context();
        Ok(())
    }

    pub fn select_all(&mut self) -> Result<(), EditorError> {
        let Some(doc) = self.active_doc_mut() else {
            return Err(EditorError::Document(DocumentError::NoActiveDocument));
        };
        doc.select_all();
        self.refresh_context();
        Ok(())
    }

    pub fn find(&self, needle: &str, case_sensitive: bool) -> Result<Vec<Range>, EditorError> {
        let Some(doc) = self.active_doc() else {
            return Err(EditorError::Document(DocumentError::NoActiveDocument));
        };
        Ok(doc.find_all(needle, case_sensitive))
    }

    pub fn replace_all(&mut self, needle: &str, replacement: &str, case_sensitive: bool) -> Result<usize, EditorError> {
        let Some(doc) = self.active_doc_mut() else {
            return Err(EditorError::Document(DocumentError::NoActiveDocument));
        };
        let n = doc.replace_all(needle, replacement, case_sensitive);
        self.refresh_context();
        Ok(n)
    }

    // ---------------- 上下文 ----------------

    /// 刷新内置上下文键（保留外部 set 的自定义键）。
    pub fn refresh_context(&mut self) {
        let (lang, focus, has_sel, dirty, line_count, path) = match self.active_doc() {
            Some(d) => (
                d.language_id.clone(),
                true,
                d.has_selection(),
                d.is_dirty(),
                d.line_count() as f64,
                d.path.clone(),
            ),
            None => ("".to_string(), false, false, false, 0.0, None),
        };
        self.context.set_str("editorLanguageId", &lang);
        self.context.set_bool("editorTextFocus", focus);
        self.context.set_bool("editorHasSelection", has_sel);
        self.context.set_bool("editorIsDirty", dirty);
        self.context.set_num("editorLineCount", line_count);
        self.context.set_str("resourceScheme", if path.is_some() { "file" } else { "untitled" });
        if let Some(p) = &path {
            let ext = p.rsplit('.').next().map(|e| format!(".{}", e)).unwrap_or_default();
            self.context.set_str("resourceExtname", &ext);
            self.context.set_str("resourcePath", p);
        } else {
            self.context.remove("resourceExtname");
            self.context.remove("resourcePath");
        }
    }

    // ---------------- 命令执行 ----------------

    pub fn evaluate(&self, when: &str) -> Result<bool, crate::context::WhenError> {
        self.context.evaluate(when)
    }

    pub fn add_keybinding(&mut self, kb: Keybinding) {
        self.keys.add(kb);
    }

    pub fn set_config(&mut self, scope: ConfigScope, key: &str, value: ConfigValue) {
        self.config.set(scope, key, value);
        let lang = self.active_doc().map(|d| d.language_id.clone()).unwrap_or_default();
        let tab = self.config.get_for("editor.tabSize", &lang).and_then(|v| v.as_f64()).unwrap_or(4.0) as u32;
        let spaces = self.config.get_for("editor.insertSpaces", &lang).and_then(|v| v.as_bool()).unwrap_or(true);
        if let Some(doc) = self.active_doc_mut() {
            doc.apply_tab_settings(tab, spaces);
        }
    }

    pub fn execute(&mut self, id: &str) -> Result<CommandOutput, EditorError> {
        let Some(def) = self.registry.get(id).cloned() else {
            return Err(EditorError::Registry(RegistryError::UnknownCommand(id.to_string())));
        };
        if let Some(when) = &def.precondition {
            if !self.context.evaluate(when).unwrap_or(false) {
                return Err(EditorError::PreconditionFailed { id: id.to_string(), when: when.clone() });
            }
        }
        let Some(doc) = self.active_doc_mut() else {
            return Err(EditorError::Document(DocumentError::NoActiveDocument));
        };
        let out = match id {
            "undo" => {
                let ok = doc.undo();
                CommandOutput::ok(if ok { "undone" } else { "nothing to undo" })
            }
            "redo" => {
                let ok = doc.redo();
                CommandOutput::ok(if ok { "redone" } else { "nothing to redo" })
            }
            "deleteLeft" => {
                let ok = doc.delete_left();
                CommandOutput::ok(if ok { "deleted" } else { "nothing to delete" })
            }
            "cursorLeft" => {
                doc.move_cursor(MoveDir::Left, false);
                CommandOutput::ok("cursorLeft")
            }
            "cursorRight" => {
                doc.move_cursor(MoveDir::Right, false);
                CommandOutput::ok("cursorRight")
            }
            "cursorUp" => {
                doc.move_cursor(MoveDir::Up, false);
                CommandOutput::ok("cursorUp")
            }
            "cursorDown" => {
                doc.move_cursor(MoveDir::Down, false);
                CommandOutput::ok("cursorDown")
            }
            "cursorWordLeft" => {
                doc.move_cursor(MoveDir::WordLeft, false);
                CommandOutput::ok("cursorWordLeft")
            }
            "cursorWordRight" => {
                doc.move_cursor(MoveDir::WordRight, false);
                CommandOutput::ok("cursorWordRight")
            }
            "cursorLineStart" => {
                doc.move_cursor(MoveDir::LineStart, false);
                CommandOutput::ok("cursorLineStart")
            }
            "cursorLineEnd" => {
                doc.move_cursor(MoveDir::LineEnd, false);
                CommandOutput::ok("cursorLineEnd")
            }
            "cursorTop" => {
                doc.move_cursor(MoveDir::DocStart, false);
                CommandOutput::ok("cursorTop")
            }
            "cursorBottom" => {
                doc.move_cursor(MoveDir::DocEnd, false);
                CommandOutput::ok("cursorBottom")
            }
            "editor.action.selectAll" => {
                doc.select_all();
                CommandOutput::ok("selected all")
            }
            "file.save" | "workbench.action.files.save" => {
                return self.save().map(|p| CommandOutput::ok(&format!("saved {}", p)));
            }
            "workbench.action.closeActiveEditor" => {
                self.close_active()?;
                return Ok(CommandOutput::ok("closed"));
            }
            other => return Err(EditorError::CommandNotImplemented(other.to_string())),
        };
        self.refresh_context();
        Ok(out)
    }

    /// 分派一次按键：命中则执行对应命令。
    pub fn dispatch_key(&mut self, key: &str) -> Result<KeyResolution, EditorError> {
        let resolution = self.keys.resolve(key, &self.context);
        if let KeyResolution::Command { command } = &resolution {
            let cmd = command.clone();
            self.execute(&cmd)?;
        }
        Ok(resolution)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_mapping() {
        assert_eq!(language_for_path("/a/b/main.rs"), "rust");
        assert_eq!(language_for_path("README.md"), "markdown");
        assert_eq!(language_for_path("noext"), "plaintext");
        assert_eq!(language_for_path("x.TSX"), "typescript");
    }

    #[test]
    fn command_execution_and_precondition() {
        let mut ed = Editor::new();
        // 无文档时 editorTextFocus=false，前置条件不满足
        let err = ed.execute("undo").unwrap_err();
        assert!(matches!(err, EditorError::PreconditionFailed { .. }));
        ed.new_document("plaintext");
        ed.type_text("abc").unwrap();
        assert_eq!(ed.active_doc().unwrap().text(), "abc");
        let out = ed.execute("undo").unwrap();
        assert_eq!(out.message, "undone");
        assert_eq!(ed.active_doc().unwrap().text(), "");
        ed.execute("redo").unwrap();
        assert_eq!(ed.active_doc().unwrap().text(), "abc");
        assert!(matches!(ed.execute("no.such.command"), Err(EditorError::Registry(_))));
    }

    #[test]
    fn dispatch_key_routes_through_when_condition() {
        let mut ed = Editor::new();
        ed.new_document("plaintext");
        ed.type_text("hey").unwrap();
        let _ = ed.set_selection(Position::new(0, 0), Position::new(0, 0));
        // ctrl+a 由默认键位绑定到 selectAll
        let r = ed.dispatch_key("Ctrl+A").unwrap();
        assert_eq!(r, KeyResolution::Command { command: "editor.action.selectAll".into() });
        assert_eq!(ed.active_doc().unwrap().selected_text(), "hey");
        // 用户覆盖键位（高优先级）
        ed.add_keybinding(Keybinding::new("ctrl+a", "undo", None, 10));
        let r = ed.dispatch_key("ctrl+a").unwrap();
        assert_eq!(r, KeyResolution::Command { command: "undo".into() });
        assert_eq!(ed.active_doc().unwrap().text(), "");
        // 双弦 ctrl+k ctrl+s → workbench save（无路径场景下报 NoFilePath）
        assert!(matches!(ed.dispatch_key("ctrl+k").unwrap(), KeyResolution::Chord { .. }));
        assert!(matches!(ed.dispatch_key("ctrl+s"), Err(EditorError::NoFilePath)));
    }

    #[test]
    fn dirty_and_context_refresh_and_save_roundtrip() {
        let mut ed = Editor::new();
        let dir = std::env::temp_dir().join(format!("rvscode-core-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("sample.rs");
        std::fs::write(&path, "fn main() {}\r\n").unwrap();
        let p = path.to_string_lossy().to_string();
        ed.open_document(&p).unwrap();
        assert_eq!(ed.active_doc().unwrap().language_id, "rust");
        assert_eq!(ed.evaluate("editorLanguageId == rust && editorTextFocus && !editorIsDirty").unwrap(), true);
        ed.move_cursor(MoveDir::DocEnd, false).unwrap();
        ed.type_text("\n// c").unwrap();
        assert_eq!(ed.evaluate("editorIsDirty").unwrap(), true);
        ed.save().unwrap();
        assert_eq!(ed.evaluate("editorIsDirty").unwrap(), false);
        let saved = std::fs::read_to_string(&path).unwrap();
        assert!(saved.contains("\r\n// c"), "CRLF preserved: {:?}", saved);
        std::fs::remove_file(&path).ok();
        std::fs::remove_dir(&dir).ok();
    }
}
