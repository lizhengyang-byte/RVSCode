//! 由 tools/gen_enums.py 从 vscode.d.ts 自动生成，勿手改。
//! 覆盖 vscode.d.ts 全部 65 个 enum、236 个成员。

/// 声明一个 vscode.d.ts 枚举：[`as_i32`] 取判别值，[`from_i32`] 反向查表，[`ALL`] 列出全部成员。
macro_rules! vscode_enum {
    ($(#[$meta:meta])* $name:ident { $($var:ident = $val:expr),* $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[repr(i32)]
        pub enum $name { $($var = $val),* }
        impl $name {
            /// 全部成员，按声明顺序。
            pub const ALL: &'static [$name] = &[$($name::$var),*];
            /// 判别值（与 vscode.d.ts 数值一致）。
            pub fn as_i32(self) -> i32 { self as i32 }
            /// (成员名, 判别值) 列表，按声明顺序。
            pub const MEMBERS: &'static [(&'static str, i32)] = &[$( (stringify!($var), $val) ),*];
            /// 由判别值还原成员；未知值返回 None。
            pub fn from_i32(v: i32) -> Option<$name> { match v { $($val => Some($name::$var),)* _ => None } }
        }
        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{}({})", stringify!($name), self.as_i32()) }
        }
    };
}

vscode_enum!(TextEditorSelectionChangeKind { Keyboard = 1, Mouse = 2, Command = 3 });
vscode_enum!(TextEditorCursorStyle { Line = 1, Block = 2, Underline = 3, LineThin = 4, BlockOutline = 5, UnderlineThin = 6 });
vscode_enum!(TextEditorLineNumbersStyle { Off = 0, On = 1, Relative = 2, Interval = 3 });
vscode_enum!(TextEditorRevealType { Default = 0, InCenter = 1, InCenterIfOutsideViewport = 2, AtTop = 3 });
vscode_enum!(OverviewRulerLane { Left = 1, Center = 2, Right = 4, Full = 7 });
vscode_enum!(DecorationRangeBehavior { OpenOpen = 0, ClosedClosed = 1, OpenClosed = 2, ClosedOpen = 3 });
vscode_enum!(EndOfLine { LF = 1, CRLF = 2 });
vscode_enum!(QuickPickItemKind { Separator = -1, Default = 0 });
vscode_enum!(InputBoxValidationSeverity { Info = 1, Warning = 2, Error = 3 });
vscode_enum!(CodeActionTriggerKind { Invoke = 1, Automatic = 2 });
vscode_enum!(DocumentHighlightKind { Text = 0, Read = 1, Write = 2 });
vscode_enum!(SymbolKind { File = 0, Module = 1, Namespace = 2, Package = 3, Class = 4, Method = 5, Property = 6, Field = 7, Constructor = 8, Enum = 9, Interface = 10, Function = 11, Variable = 12, Constant = 13, String = 14, Number = 15, Boolean = 16, Array = 17, Object = 18, Key = 19, Null = 20, EnumMember = 21, Struct = 22, Event = 23, Operator = 24, TypeParameter = 25 });
vscode_enum!(SymbolTag { Deprecated = 1 });
vscode_enum!(SignatureHelpTriggerKind { Invoke = 1, TriggerCharacter = 2, ContentChange = 3 });
vscode_enum!(CompletionItemKind { Text = 0, Method = 1, Function = 2, Constructor = 3, Field = 4, Variable = 5, Class = 6, Interface = 7, Module = 8, Property = 9, Unit = 10, Value = 11, Enum = 12, Keyword = 13, Snippet = 14, Color = 15, File = 16, Reference = 17, Folder = 18, EnumMember = 19, Constant = 20, Struct = 21, Event = 22, Operator = 23, TypeParameter = 24, User = 25, Issue = 26 });
vscode_enum!(CompletionItemTag { Deprecated = 1 });
vscode_enum!(CompletionTriggerKind { Invoke = 0, TriggerCharacter = 1, TriggerForIncompleteCompletions = 2 });
vscode_enum!(InlineCompletionTriggerKind { Invoke = 0, Automatic = 1 });
vscode_enum!(InlayHintKind { Type = 1, Parameter = 2 });
vscode_enum!(FoldingRangeKind { Comment = 1, Imports = 2, Region = 3 });
vscode_enum!(DocumentPasteTriggerKind { Automatic = 0, PasteAs = 1 });
vscode_enum!(IndentAction { None = 0, Indent = 1, IndentOutdent = 2, Outdent = 3 });
vscode_enum!(SyntaxTokenType { Other = 0, Comment = 1, String = 2, RegEx = 3 });
vscode_enum!(ConfigurationTarget { Global = 1, Workspace = 2, WorkspaceFolder = 3 });
vscode_enum!(DiagnosticSeverity { Error = 0, Warning = 1, Information = 2, Hint = 3 });
vscode_enum!(DiagnosticTag { Unnecessary = 1, Deprecated = 2 });
vscode_enum!(LanguageStatusSeverity { Information = 0, Warning = 1, Error = 2 });
vscode_enum!(ViewColumn { Active = -1, Beside = -2, One = 1, Two = 2, Three = 3, Four = 4, Five = 5, Six = 6, Seven = 7, Eight = 8, Nine = 9 });
vscode_enum!(StatusBarAlignment { Left = 1, Right = 2 });
vscode_enum!(TerminalLocation { Panel = 1, Editor = 2 });
vscode_enum!(TerminalShellExecutionCommandLineConfidence { Low = 0, Medium = 1, High = 2 });
vscode_enum!(ExtensionKind { UI = 1, Workspace = 2 });
vscode_enum!(ExtensionMode { Production = 1, Development = 2, Test = 3 });
vscode_enum!(ColorThemeKind { Light = 1, Dark = 2, HighContrast = 3, HighContrastLight = 4 });
vscode_enum!(TaskRevealKind { Always = 1, Silent = 2, Never = 3 });
vscode_enum!(TaskPanelKind { Shared = 1, Dedicated = 2, New = 3 });
vscode_enum!(ShellQuoting { Escape = 1, Strong = 2, Weak = 3 });
vscode_enum!(TaskScope { Global = 1, Workspace = 2 });
vscode_enum!(FileType { Unknown = 0, File = 1, Directory = 2, SymbolicLink = 64 });
vscode_enum!(FilePermission { Readonly = 1 });
vscode_enum!(FileChangeType { Changed = 1, Created = 2, Deleted = 3 });
vscode_enum!(UIKind { Desktop = 1, Web = 2 });
vscode_enum!(LogLevel { Off = 0, Trace = 1, Debug = 2, Info = 3, Warning = 4, Error = 5 });
vscode_enum!(TreeItemCollapsibleState { None = 0, Collapsed = 1, Expanded = 2 });
vscode_enum!(TreeItemCheckboxState { Unchecked = 0, Checked = 1 });
vscode_enum!(TerminalExitReason { Unknown = 0, Shutdown = 1, Process = 2, User = 3, Extension = 4 });
vscode_enum!(EnvironmentVariableMutatorType { Replace = 1, Append = 2, Prepend = 3 });
vscode_enum!(ProgressLocation { SourceControl = 1, Window = 10, Notification = 15 });
vscode_enum!(QuickInputButtonLocation { Title = 1, Inline = 2, Input = 3 });
vscode_enum!(TextDocumentChangeReason { Undo = 1, Redo = 2 });
vscode_enum!(TextDocumentSaveReason { Manual = 1, AfterDelay = 2, FocusOut = 3 });
vscode_enum!(TimelineTriggerKind { Invoke = 1, Automatic = 2 });
vscode_enum!(NotebookEditorRevealType { Default = 0, InCenter = 1, InCenterIfOutsideViewport = 2, AtTop = 3 });
vscode_enum!(NotebookCellKind { Markup = 1, Code = 2 });
vscode_enum!(NotebookControllerAffinity { Default = 1, Preferred = 2 });
vscode_enum!(NotebookCellStatusBarAlignment { Left = 1, Right = 2 });
vscode_enum!(DebugConsoleMode { Separate = 0, MergeWithParent = 1 });
vscode_enum!(DebugConfigurationProviderTriggerKind { Initial = 1, Dynamic = 2 });
vscode_enum!(CommentThreadCollapsibleState { Collapsed = 0, Expanded = 1 });
vscode_enum!(CommentMode { Editing = 0, Preview = 1 });
vscode_enum!(CommentThreadState { Unresolved = 0, Resolved = 1 });
vscode_enum!(TestRunProfileKind { Run = 1, Debug = 2, Coverage = 3 });
vscode_enum!(ChatResultFeedbackKind { Unhelpful = 0, Helpful = 1 });
vscode_enum!(LanguageModelChatMessageRole { User = 1, Assistant = 2 });
vscode_enum!(LanguageModelChatToolMode { Auto = 1, Required = 2 });

/// vscode.d.ts 中 enum 的总数（65）。
pub const ENUM_COUNT: usize = 65;
/// vscode.d.ts 中 enum 成员的总数（236）。
pub const ENUM_MEMBER_COUNT: usize = 236;

/// 按名字查找枚举并返回全部成员的判别值；未知名返回 None。
pub fn enum_values(name: &str) -> Option<Vec<i32>> {
    let vals: &[(&str, fn() -> Vec<i32>)] = &[
        ("TextEditorSelectionChangeKind", || TextEditorSelectionChangeKind::ALL.iter().map(|e| e.as_i32()).collect()),
        ("TextEditorCursorStyle", || TextEditorCursorStyle::ALL.iter().map(|e| e.as_i32()).collect()),
        ("TextEditorLineNumbersStyle", || TextEditorLineNumbersStyle::ALL.iter().map(|e| e.as_i32()).collect()),
        ("TextEditorRevealType", || TextEditorRevealType::ALL.iter().map(|e| e.as_i32()).collect()),
        ("OverviewRulerLane", || OverviewRulerLane::ALL.iter().map(|e| e.as_i32()).collect()),
        ("DecorationRangeBehavior", || DecorationRangeBehavior::ALL.iter().map(|e| e.as_i32()).collect()),
        ("EndOfLine", || EndOfLine::ALL.iter().map(|e| e.as_i32()).collect()),
        ("QuickPickItemKind", || QuickPickItemKind::ALL.iter().map(|e| e.as_i32()).collect()),
        ("InputBoxValidationSeverity", || InputBoxValidationSeverity::ALL.iter().map(|e| e.as_i32()).collect()),
        ("CodeActionTriggerKind", || CodeActionTriggerKind::ALL.iter().map(|e| e.as_i32()).collect()),
        ("DocumentHighlightKind", || DocumentHighlightKind::ALL.iter().map(|e| e.as_i32()).collect()),
        ("SymbolKind", || SymbolKind::ALL.iter().map(|e| e.as_i32()).collect()),
        ("SymbolTag", || SymbolTag::ALL.iter().map(|e| e.as_i32()).collect()),
        ("SignatureHelpTriggerKind", || SignatureHelpTriggerKind::ALL.iter().map(|e| e.as_i32()).collect()),
        ("CompletionItemKind", || CompletionItemKind::ALL.iter().map(|e| e.as_i32()).collect()),
        ("CompletionItemTag", || CompletionItemTag::ALL.iter().map(|e| e.as_i32()).collect()),
        ("CompletionTriggerKind", || CompletionTriggerKind::ALL.iter().map(|e| e.as_i32()).collect()),
        ("InlineCompletionTriggerKind", || InlineCompletionTriggerKind::ALL.iter().map(|e| e.as_i32()).collect()),
        ("InlayHintKind", || InlayHintKind::ALL.iter().map(|e| e.as_i32()).collect()),
        ("FoldingRangeKind", || FoldingRangeKind::ALL.iter().map(|e| e.as_i32()).collect()),
        ("DocumentPasteTriggerKind", || DocumentPasteTriggerKind::ALL.iter().map(|e| e.as_i32()).collect()),
        ("IndentAction", || IndentAction::ALL.iter().map(|e| e.as_i32()).collect()),
        ("SyntaxTokenType", || SyntaxTokenType::ALL.iter().map(|e| e.as_i32()).collect()),
        ("ConfigurationTarget", || ConfigurationTarget::ALL.iter().map(|e| e.as_i32()).collect()),
        ("DiagnosticSeverity", || DiagnosticSeverity::ALL.iter().map(|e| e.as_i32()).collect()),
        ("DiagnosticTag", || DiagnosticTag::ALL.iter().map(|e| e.as_i32()).collect()),
        ("LanguageStatusSeverity", || LanguageStatusSeverity::ALL.iter().map(|e| e.as_i32()).collect()),
        ("ViewColumn", || ViewColumn::ALL.iter().map(|e| e.as_i32()).collect()),
        ("StatusBarAlignment", || StatusBarAlignment::ALL.iter().map(|e| e.as_i32()).collect()),
        ("TerminalLocation", || TerminalLocation::ALL.iter().map(|e| e.as_i32()).collect()),
        ("TerminalShellExecutionCommandLineConfidence", || TerminalShellExecutionCommandLineConfidence::ALL.iter().map(|e| e.as_i32()).collect()),
        ("ExtensionKind", || ExtensionKind::ALL.iter().map(|e| e.as_i32()).collect()),
        ("ExtensionMode", || ExtensionMode::ALL.iter().map(|e| e.as_i32()).collect()),
        ("ColorThemeKind", || ColorThemeKind::ALL.iter().map(|e| e.as_i32()).collect()),
        ("TaskRevealKind", || TaskRevealKind::ALL.iter().map(|e| e.as_i32()).collect()),
        ("TaskPanelKind", || TaskPanelKind::ALL.iter().map(|e| e.as_i32()).collect()),
        ("ShellQuoting", || ShellQuoting::ALL.iter().map(|e| e.as_i32()).collect()),
        ("TaskScope", || TaskScope::ALL.iter().map(|e| e.as_i32()).collect()),
        ("FileType", || FileType::ALL.iter().map(|e| e.as_i32()).collect()),
        ("FilePermission", || FilePermission::ALL.iter().map(|e| e.as_i32()).collect()),
        ("FileChangeType", || FileChangeType::ALL.iter().map(|e| e.as_i32()).collect()),
        ("UIKind", || UIKind::ALL.iter().map(|e| e.as_i32()).collect()),
        ("LogLevel", || LogLevel::ALL.iter().map(|e| e.as_i32()).collect()),
        ("TreeItemCollapsibleState", || TreeItemCollapsibleState::ALL.iter().map(|e| e.as_i32()).collect()),
        ("TreeItemCheckboxState", || TreeItemCheckboxState::ALL.iter().map(|e| e.as_i32()).collect()),
        ("TerminalExitReason", || TerminalExitReason::ALL.iter().map(|e| e.as_i32()).collect()),
        ("EnvironmentVariableMutatorType", || EnvironmentVariableMutatorType::ALL.iter().map(|e| e.as_i32()).collect()),
        ("ProgressLocation", || ProgressLocation::ALL.iter().map(|e| e.as_i32()).collect()),
        ("QuickInputButtonLocation", || QuickInputButtonLocation::ALL.iter().map(|e| e.as_i32()).collect()),
        ("TextDocumentChangeReason", || TextDocumentChangeReason::ALL.iter().map(|e| e.as_i32()).collect()),
        ("TextDocumentSaveReason", || TextDocumentSaveReason::ALL.iter().map(|e| e.as_i32()).collect()),
        ("TimelineTriggerKind", || TimelineTriggerKind::ALL.iter().map(|e| e.as_i32()).collect()),
        ("NotebookEditorRevealType", || NotebookEditorRevealType::ALL.iter().map(|e| e.as_i32()).collect()),
        ("NotebookCellKind", || NotebookCellKind::ALL.iter().map(|e| e.as_i32()).collect()),
        ("NotebookControllerAffinity", || NotebookControllerAffinity::ALL.iter().map(|e| e.as_i32()).collect()),
        ("NotebookCellStatusBarAlignment", || NotebookCellStatusBarAlignment::ALL.iter().map(|e| e.as_i32()).collect()),
        ("DebugConsoleMode", || DebugConsoleMode::ALL.iter().map(|e| e.as_i32()).collect()),
        ("DebugConfigurationProviderTriggerKind", || DebugConfigurationProviderTriggerKind::ALL.iter().map(|e| e.as_i32()).collect()),
        ("CommentThreadCollapsibleState", || CommentThreadCollapsibleState::ALL.iter().map(|e| e.as_i32()).collect()),
        ("CommentMode", || CommentMode::ALL.iter().map(|e| e.as_i32()).collect()),
        ("CommentThreadState", || CommentThreadState::ALL.iter().map(|e| e.as_i32()).collect()),
        ("TestRunProfileKind", || TestRunProfileKind::ALL.iter().map(|e| e.as_i32()).collect()),
        ("ChatResultFeedbackKind", || ChatResultFeedbackKind::ALL.iter().map(|e| e.as_i32()).collect()),
        ("LanguageModelChatMessageRole", || LanguageModelChatMessageRole::ALL.iter().map(|e| e.as_i32()).collect()),
        ("LanguageModelChatToolMode", || LanguageModelChatToolMode::ALL.iter().map(|e| e.as_i32()).collect()),
    ];
    vals.iter().find(|(n, _)| *n == name).map(|(_, f)| f())
}

/// 按名字查找枚举并返回 (成员名, 判别值) 列表；未知名返回 None。
pub fn enum_members(name: &str) -> Option<Vec<(&'static str, i32)>> {
    let vals: &[(&str, fn() -> Vec<(&'static str, i32)>)] = &[
        ("TextEditorSelectionChangeKind", || TextEditorSelectionChangeKind::MEMBERS.to_vec()),
        ("TextEditorCursorStyle", || TextEditorCursorStyle::MEMBERS.to_vec()),
        ("TextEditorLineNumbersStyle", || TextEditorLineNumbersStyle::MEMBERS.to_vec()),
        ("TextEditorRevealType", || TextEditorRevealType::MEMBERS.to_vec()),
        ("OverviewRulerLane", || OverviewRulerLane::MEMBERS.to_vec()),
        ("DecorationRangeBehavior", || DecorationRangeBehavior::MEMBERS.to_vec()),
        ("EndOfLine", || EndOfLine::MEMBERS.to_vec()),
        ("QuickPickItemKind", || QuickPickItemKind::MEMBERS.to_vec()),
        ("InputBoxValidationSeverity", || InputBoxValidationSeverity::MEMBERS.to_vec()),
        ("CodeActionTriggerKind", || CodeActionTriggerKind::MEMBERS.to_vec()),
        ("DocumentHighlightKind", || DocumentHighlightKind::MEMBERS.to_vec()),
        ("SymbolKind", || SymbolKind::MEMBERS.to_vec()),
        ("SymbolTag", || SymbolTag::MEMBERS.to_vec()),
        ("SignatureHelpTriggerKind", || SignatureHelpTriggerKind::MEMBERS.to_vec()),
        ("CompletionItemKind", || CompletionItemKind::MEMBERS.to_vec()),
        ("CompletionItemTag", || CompletionItemTag::MEMBERS.to_vec()),
        ("CompletionTriggerKind", || CompletionTriggerKind::MEMBERS.to_vec()),
        ("InlineCompletionTriggerKind", || InlineCompletionTriggerKind::MEMBERS.to_vec()),
        ("InlayHintKind", || InlayHintKind::MEMBERS.to_vec()),
        ("FoldingRangeKind", || FoldingRangeKind::MEMBERS.to_vec()),
        ("DocumentPasteTriggerKind", || DocumentPasteTriggerKind::MEMBERS.to_vec()),
        ("IndentAction", || IndentAction::MEMBERS.to_vec()),
        ("SyntaxTokenType", || SyntaxTokenType::MEMBERS.to_vec()),
        ("ConfigurationTarget", || ConfigurationTarget::MEMBERS.to_vec()),
        ("DiagnosticSeverity", || DiagnosticSeverity::MEMBERS.to_vec()),
        ("DiagnosticTag", || DiagnosticTag::MEMBERS.to_vec()),
        ("LanguageStatusSeverity", || LanguageStatusSeverity::MEMBERS.to_vec()),
        ("ViewColumn", || ViewColumn::MEMBERS.to_vec()),
        ("StatusBarAlignment", || StatusBarAlignment::MEMBERS.to_vec()),
        ("TerminalLocation", || TerminalLocation::MEMBERS.to_vec()),
        ("TerminalShellExecutionCommandLineConfidence", || TerminalShellExecutionCommandLineConfidence::MEMBERS.to_vec()),
        ("ExtensionKind", || ExtensionKind::MEMBERS.to_vec()),
        ("ExtensionMode", || ExtensionMode::MEMBERS.to_vec()),
        ("ColorThemeKind", || ColorThemeKind::MEMBERS.to_vec()),
        ("TaskRevealKind", || TaskRevealKind::MEMBERS.to_vec()),
        ("TaskPanelKind", || TaskPanelKind::MEMBERS.to_vec()),
        ("ShellQuoting", || ShellQuoting::MEMBERS.to_vec()),
        ("TaskScope", || TaskScope::MEMBERS.to_vec()),
        ("FileType", || FileType::MEMBERS.to_vec()),
        ("FilePermission", || FilePermission::MEMBERS.to_vec()),
        ("FileChangeType", || FileChangeType::MEMBERS.to_vec()),
        ("UIKind", || UIKind::MEMBERS.to_vec()),
        ("LogLevel", || LogLevel::MEMBERS.to_vec()),
        ("TreeItemCollapsibleState", || TreeItemCollapsibleState::MEMBERS.to_vec()),
        ("TreeItemCheckboxState", || TreeItemCheckboxState::MEMBERS.to_vec()),
        ("TerminalExitReason", || TerminalExitReason::MEMBERS.to_vec()),
        ("EnvironmentVariableMutatorType", || EnvironmentVariableMutatorType::MEMBERS.to_vec()),
        ("ProgressLocation", || ProgressLocation::MEMBERS.to_vec()),
        ("QuickInputButtonLocation", || QuickInputButtonLocation::MEMBERS.to_vec()),
        ("TextDocumentChangeReason", || TextDocumentChangeReason::MEMBERS.to_vec()),
        ("TextDocumentSaveReason", || TextDocumentSaveReason::MEMBERS.to_vec()),
        ("TimelineTriggerKind", || TimelineTriggerKind::MEMBERS.to_vec()),
        ("NotebookEditorRevealType", || NotebookEditorRevealType::MEMBERS.to_vec()),
        ("NotebookCellKind", || NotebookCellKind::MEMBERS.to_vec()),
        ("NotebookControllerAffinity", || NotebookControllerAffinity::MEMBERS.to_vec()),
        ("NotebookCellStatusBarAlignment", || NotebookCellStatusBarAlignment::MEMBERS.to_vec()),
        ("DebugConsoleMode", || DebugConsoleMode::MEMBERS.to_vec()),
        ("DebugConfigurationProviderTriggerKind", || DebugConfigurationProviderTriggerKind::MEMBERS.to_vec()),
        ("CommentThreadCollapsibleState", || CommentThreadCollapsibleState::MEMBERS.to_vec()),
        ("CommentMode", || CommentMode::MEMBERS.to_vec()),
        ("CommentThreadState", || CommentThreadState::MEMBERS.to_vec()),
        ("TestRunProfileKind", || TestRunProfileKind::MEMBERS.to_vec()),
        ("ChatResultFeedbackKind", || ChatResultFeedbackKind::MEMBERS.to_vec()),
        ("LanguageModelChatMessageRole", || LanguageModelChatMessageRole::MEMBERS.to_vec()),
        ("LanguageModelChatToolMode", || LanguageModelChatToolMode::MEMBERS.to_vec()),
    ];
    vals.iter().find(|(n, _)| *n == name).map(|(_, f)| f())
}

/// 全体枚举名，按 vscode.d.ts 声明顺序。
pub fn enum_names() -> Vec<&'static str> {
    vec!["TextEditorSelectionChangeKind", "TextEditorCursorStyle", "TextEditorLineNumbersStyle", "TextEditorRevealType", "OverviewRulerLane", "DecorationRangeBehavior", "EndOfLine", "QuickPickItemKind", "InputBoxValidationSeverity", "CodeActionTriggerKind", "DocumentHighlightKind", "SymbolKind", "SymbolTag", "SignatureHelpTriggerKind", "CompletionItemKind", "CompletionItemTag", "CompletionTriggerKind", "InlineCompletionTriggerKind", "InlayHintKind", "FoldingRangeKind", "DocumentPasteTriggerKind", "IndentAction", "SyntaxTokenType", "ConfigurationTarget", "DiagnosticSeverity", "DiagnosticTag", "LanguageStatusSeverity", "ViewColumn", "StatusBarAlignment", "TerminalLocation", "TerminalShellExecutionCommandLineConfidence", "ExtensionKind", "ExtensionMode", "ColorThemeKind", "TaskRevealKind", "TaskPanelKind", "ShellQuoting", "TaskScope", "FileType", "FilePermission", "FileChangeType", "UIKind", "LogLevel", "TreeItemCollapsibleState", "TreeItemCheckboxState", "TerminalExitReason", "EnvironmentVariableMutatorType", "ProgressLocation", "QuickInputButtonLocation", "TextDocumentChangeReason", "TextDocumentSaveReason", "TimelineTriggerKind", "NotebookEditorRevealType", "NotebookCellKind", "NotebookControllerAffinity", "NotebookCellStatusBarAlignment", "DebugConsoleMode", "DebugConfigurationProviderTriggerKind", "CommentThreadCollapsibleState", "CommentMode", "CommentThreadState", "TestRunProfileKind", "ChatResultFeedbackKind", "LanguageModelChatMessageRole", "LanguageModelChatToolMode"]
}
