use rvscode_api::*;
use rvscode_text::{Position, Range};

fn r(a: u32, b: u32, c: u32, d: u32) -> Range {
    Range::new(Position::new(a, b), Position::new(c, d))
}

#[test]
fn theme_color_members() {
    let c = ThemeColor::new("editor.foreground");
    assert_eq!(c.id, "editor.foreground");
    assert_eq!(c.clone(), c);
    let owned = String::from("terminal.ansiRed");
    assert_eq!(ThemeColor::new(owned).id, "terminal.ansiRed");
}

#[test]
fn cancellation_error_members() {
    let e = CancellationError::new();
    assert_eq!(e, CancellationError);
    assert_eq!(e.to_string(), "Canceled");
    let boxed: Box<dyn std::error::Error> = Box::new(CancellationError::new());
    assert_eq!(boxed.to_string(), "Canceled");
    assert_eq!(CancellationError::default(), e);
}

#[test]
fn document_highlight_members() {
    let range = r(1, 0, 1, 5);
    let h = DocumentHighlight::new(range, Some(DocumentHighlightKind::Write));
    assert_eq!(h.range, range);
    assert_eq!(h.kind, Some(DocumentHighlightKind::Write));
    let h2 = DocumentHighlight::new(range, None);
    assert_eq!(h2.kind, None);
    assert_ne!(h, h2);
}

#[test]
fn color_members() {
    let c = Color::new(1.0, 0.5, 0.25, 0.75);
    assert_eq!(c.red, 1.0);
    assert_eq!(c.green, 0.5);
    assert_eq!(c.blue, 0.25);
    assert_eq!(c.alpha, 0.75);
    let copy = c;
    assert_eq!(copy, c);
}

#[test]
fn color_information_members() {
    let range = r(0, 0, 0, 7);
    let color = Color::new(0.0, 0.0, 0.0, 1.0);
    let ci = ColorInformation::new(range, color);
    assert_eq!(ci.range, range);
    assert_eq!(ci.color, color);
}

#[test]
fn folding_range_members() {
    let f = FoldingRange::new(3, 9, Some(FoldingRangeKind::Imports));
    assert_eq!(f.start, 3);
    assert_eq!(f.end, 9);
    assert_eq!(f.kind, Some(FoldingRangeKind::Imports));
    let plain = FoldingRange::new(0, 1, None);
    assert_eq!(plain.kind, None);
}

#[test]
fn notebook_range_members() {
    let nr = NotebookRange::new(2, 5);
    assert_eq!(nr.start, 2);
    assert_eq!(nr.end, 5);
    assert!(!nr.is_empty());
    assert!(NotebookRange::new(4, 4).is_empty());

    let only_start = nr.with(NotebookRangeChange { start: Some(0), end: None });
    assert_eq!((only_start.start, only_start.end), (0, 5));
    let only_end = nr.with(NotebookRangeChange { start: None, end: Some(8) });
    assert_eq!((only_end.start, only_end.end), (2, 8));
    let both = nr.with(NotebookRangeChange { start: Some(1), end: Some(1) });
    assert!((both.start, both.end) == (1, 1) && both.is_empty());
    assert_eq!(nr.with(NotebookRangeChange::default()), nr);
}

#[test]
fn debug_adapter_server_members() {
    let s = DebugAdapterServer::new(4711, Some("127.0.0.1"));
    assert_eq!(s.port, 4711);
    assert_eq!(s.host.as_deref(), Some("127.0.0.1"));
    let local = DebugAdapterServer::new(5678, None::<String>);
    assert_eq!(local.port, 5678);
    assert_eq!(local.host, None);
}

#[test]
fn debug_adapter_named_pipe_server_members() {
    let p = DebugAdapterNamedPipeServer::new("\\\\.\\pipe\\rvscode-dap");
    assert_eq!(p.path, "\\\\.\\pipe\\rvscode-dap");
}

#[test]
fn test_tag_members() {
    let t = TestTag::new("unit");
    assert_eq!(t.id, "unit");
    assert_eq!(t, TestTag::new(String::from("unit")));
}

#[test]
fn test_coverage_count_members() {
    let mut c = TestCoverageCount::new(7, 10);
    assert_eq!((c.covered, c.total), (7, 10));
    c.covered += 1;
    c.total += 2;
    assert_eq!((c.covered, c.total), (8, 12));
}

#[test]
fn tab_input_members() {
    let a = Uri::parse("file:///a.rs", true).unwrap();
    let b = Uri::parse("file:///b.rs", true).unwrap();

    let t = TabInputText::new(a.clone());
    assert_eq!(t.uri, a);

    let d = TabInputTextDiff::new(a.clone(), b.clone());
    assert_eq!(d.original, a);
    assert_eq!(d.modified, b);

    let c = TabInputCustom::new(a.clone(), "rvscode.jsonPreview");
    assert_eq!(c.uri, a);
    assert_eq!(c.view_type, "rvscode.jsonPreview");

    let w = TabInputWebview::new("rvscode.markdown.preview");
    assert_eq!(w.view_type, "rvscode.markdown.preview");

    let n = TabInputNotebook::new(a.clone(), "jupyter-notebook");
    assert_eq!(n.uri, a);
    assert_eq!(n.notebook_type, "jupyter-notebook");

    let nd = TabInputNotebookDiff::new(a.clone(), b.clone(), "jupyter-notebook");
    assert_eq!((nd.original.clone(), nd.modified.clone()), (a.clone(), b.clone()));
    assert_eq!(nd.notebook_type, "jupyter-notebook");

    assert_eq!(TabInputTerminal::new(), TabInputTerminal);
    assert_eq!(TabInputTerminal::default(), TabInputTerminal);
}

#[test]
fn telemetry_trusted_value_members() {
    let s = TelemetryTrustedValue::new(String::from("secret"));
    assert_eq!(s.value, "secret");
    let n = TelemetryTrustedValue::new(42u32);
    assert_eq!(n.value, 42);
}
