use rvscode_api::*;

#[test]
fn enum_catalog_complete() {
    assert_eq!(ENUM_COUNT, 65);
    assert_eq!(ENUM_MEMBER_COUNT, 236);
    let names = enum_names();
    assert_eq!(names.len(), 65);
    assert_eq!(names[0], "TextEditorSelectionChangeKind");
    assert!(names.contains(&"SymbolKind"));
    assert!(names.contains(&"LanguageModelChatMessageRole"));
    let mut total = 0;
    for n in &names {
        let v = enum_values(n).expect("known enum");
        assert!(!v.is_empty(), "{n} has no members");
        total += v.len();
    }
    assert_eq!(total, 236);
    assert!(enum_values("NoSuchEnum").is_none());
}

#[test]
fn enum_discriminants_match_dts() {
    assert_eq!(TextEditorSelectionChangeKind::Keyboard.as_i32(), 1);
    assert_eq!(TextEditorSelectionChangeKind::Command.as_i32(), 3);
    assert_eq!(TextEditorCursorStyle::UnderlineThin.as_i32(), 6);
    assert_eq!(EndOfLine::LF.as_i32(), 1);
    assert_eq!(EndOfLine::CRLF.as_i32(), 2);
    assert_eq!(QuickPickItemKind::Separator.as_i32(), -1);
    assert_eq!(QuickPickItemKind::Default.as_i32(), 0);
    assert_eq!(OverviewRulerLane::Full.as_i32(), 7);
    assert_eq!(SymbolKind::File.as_i32(), 0);
    assert_eq!(SymbolKind::Function.as_i32(), 11);
    assert_eq!(SymbolKind::TypeParameter.as_i32(), 25);
    assert_eq!(FileType::Unknown.as_i32(), 0);
    assert_eq!(FileType::File.as_i32(), 1);
    assert_eq!(ViewColumn::Active.as_i32(), -1);
    assert_eq!(ViewColumn::Beside.as_i32(), -2);
    assert_eq!(DiagnosticSeverity::Error.as_i32(), 0);
    assert_eq!(DiagnosticSeverity::Hint.as_i32(), 3);
    assert_eq!(ConfigurationTarget::Global.as_i32(), 1);
    assert_eq!(ConfigurationTarget::WorkspaceFolder.as_i32(), 3);
    assert_eq!(LanguageModelChatMessageRole::User.as_i32(), 1);
    assert_eq!(LanguageModelChatToolMode::Auto.as_i32(), 1);
}

#[test]
fn enum_roundtrip_all() {
    // 每个枚举的每个成员：ALL 顺序、as_i32、from_i32 往返、Display 文本。
    macro_rules! check {
        ($($e:ty),* $(,)?) => {$(
            let mut seen = Vec::new();
            for m in <$e>::ALL {
                let v = m.as_i32();
                assert!(!seen.contains(&v), "duplicate value {v} in {}", stringify!($e));
                seen.push(v);
                assert_eq!(<$e>::from_i32(v), Some(*m));
                assert!(m.to_string().contains(&v.to_string()));
            }
            assert!(<$e>::from_i32(99_999).is_none());
        )*};
    }
    check!(
        TextEditorSelectionChangeKind, TextEditorCursorStyle, TextEditorLineNumbersStyle,
        TextEditorRevealType, OverviewRulerLane, DecorationRangeBehavior, EndOfLine,
        QuickPickItemKind, InputBoxValidationSeverity, CodeActionTriggerKind, DocumentHighlightKind,
        SymbolKind, SymbolTag, SignatureHelpTriggerKind, CompletionItemKind, CompletionItemTag,
        CompletionTriggerKind, InlineCompletionTriggerKind, InlayHintKind, FoldingRangeKind,
        DocumentPasteTriggerKind, IndentAction, SyntaxTokenType, ConfigurationTarget,
        DiagnosticSeverity, DiagnosticTag, LanguageStatusSeverity, ViewColumn, StatusBarAlignment,
        TerminalLocation, TerminalShellExecutionCommandLineConfidence, ExtensionKind, ExtensionMode,
        ColorThemeKind, TaskRevealKind, TaskPanelKind, ShellQuoting, TaskScope, FileType,
        FilePermission, FileChangeType, UIKind, LogLevel, TreeItemCollapsibleState,
        TreeItemCheckboxState, TerminalExitReason, EnvironmentVariableMutatorType, ProgressLocation,
        QuickInputButtonLocation, TextDocumentChangeReason, TextDocumentSaveReason, TimelineTriggerKind,
        NotebookEditorRevealType, NotebookCellKind, NotebookControllerAffinity,
        NotebookCellStatusBarAlignment, DebugConsoleMode, DebugConfigurationProviderTriggerKind,
        CommentThreadCollapsibleState, CommentMode, CommentThreadState, TestRunProfileKind,
        ChatResultFeedbackKind, LanguageModelChatMessageRole, LanguageModelChatToolMode,
    );
    assert_eq!(enum_values("EndOfLine"), Some(vec![1, 2]));
    assert_eq!(enum_values("QuickPickItemKind"), Some(vec![-1, 0]));
}
