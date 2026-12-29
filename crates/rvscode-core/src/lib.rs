//! rvscode-core：编辑器内核装配（M1 起步）。
//!
//! 模块：
//! - `document`：文档模型（TextBuffer + 选区/多光标 + 版本/脏标记 + 移动/删除/查找替换）；
//! - `config`：配置服务（默认/用户/工作区/文件夹/语言覆盖）；
//! - `context`：上下文键与 when 求值；
//! - `commands`：命令注册表、键位解析（when/优先级/双弦）；
//! - `editor`：编辑器装配（文档集合、命令执行、键位分派、上下文刷新、读写）。

pub mod commands;
pub mod config;
pub mod context;
pub mod document;
pub mod editor;

pub use commands::{canonical_key, CommandDef, CommandRegistry, KeyResolution, Keybinding, KeybindingResolver};
pub use config::{ConfigScope, ConfigService, ConfigValue};
pub use context::{ContextStore, WhenError};
pub use document::{Document, DocumentError, Eol, MoveDir};
pub use editor::{language_for_path, CommandOutput, Editor, EditorError};
