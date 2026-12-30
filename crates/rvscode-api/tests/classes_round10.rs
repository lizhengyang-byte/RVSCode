use rvscode_api::*;
use rvscode_text::{Position, Range};

fn r(a: u32, b: u32, c: u32, d: u32) -> Range {
    Range::new(Position::new(a, b), Position::new(c, d))
}
fn u() -> Uri {
    Uri::parse("file:///a/b.rs", true).unwrap()
}

#[test]
fn text_edit_all_members() {
    let t = TextEdit::replace(r(0, 0, 0, 3), "abc");
    assert_eq!(t.range, r(0, 0, 0, 3));
    assert_eq!(t.new_text, "abc");
    assert_eq!(t.new_eol, None);
    let t2 = TextEdit::insert(Position::new(1, 2), "x");
    assert_eq!(t2.range, r(1, 2, 1, 2));
    assert_eq!(t2.new_text, "x");
    let t3 = TextEdit::delete(r(2, 0, 2, 4));
    assert_eq!(t3.new_text, "");
    let t4 = t3.clone().set_end_of_line(EndOfLine::CRLF);
    assert_eq!(t4.new_eol, Some(EndOfLine::CRLF));
    assert_eq!(TextEdit::new(r(0, 0, 0, 1), "z"), TextEdit::replace(r(0, 0, 0, 1), "z"));
}

#[test]
fn markdown_string_all_members() {
    let mut m = MarkdownString::new("a");
    assert_eq!(m.value, "a");
    assert_eq!(m.is_trusted, None);
    m = m.append_text("b");
    assert_eq!(m.value, "ab");
    m = m.append_markdown("**c**");
    assert_eq!(m.value, "ab\n\n**c**");
    m = m.append_codeblock("fn f(){}", Some("rust"));
    assert_eq!(m.value, "ab\n\n**c**\n\n```rust\nfn f(){}\n```");
    let m2 = MarkdownString::new_with_theme_icons("$(x)", true);
    assert_eq!(m2.support_theme_icons, Some(true));
    let mut m3 = MarkdownString::new("x");
    m3.is_trusted = Some(true);
    m3.support_html = Some(false);
    m3.base_uri = Some(u());
    assert_eq!(m3.is_trusted, Some(true));
    assert_eq!(m3.support_html, Some(false));
    assert_eq!(m3.base_uri.as_ref().unwrap().to_string_value(), "file:///a/b.rs");
    assert_eq!(MarkdownString::new("q").append_codeblock("c", None).value, "q\n\n```\nc\n```");
}

#[test]
fn hover_all_members() {
    let h = Hover::new(MarkdownString::new("hi"), Some(r(0, 0, 0, 2)));
    assert_eq!(h.contents.len(), 1);
    assert_eq!(h.contents[0].value, "hi");
    assert_eq!(h.range, Some(r(0, 0, 0, 2)));
    let h2 = Hover::with_contents(vec![MarkdownString::new("a"), MarkdownString::new("b")], None);
    assert_eq!(h2.contents.len(), 2);
    assert_eq!(h2.range, None);
}

#[test]
fn diagnostic_related_information_all_members() {
    let loc = Location::new(u(), r(1, 1, 1, 2));
    let d = DiagnosticRelatedInformation::new(loc.clone(), "see");
    assert_eq!(d.location, loc);
    assert_eq!(d.message, "see");
}

#[test]
fn diagnostic_all_members() {
    let mut d = Diagnostic::new(r(0, 0, 0, 1), "bad", None);
    assert_eq!(d.range, r(0, 0, 0, 1));
    assert_eq!(d.message, "bad");
    assert_eq!(d.severity, DiagnosticSeverity::Error);
    assert_eq!(d.source, None);
    assert_eq!(d.code, None);
    assert_eq!(d.related_information, None);
    assert_eq!(d.tags, None);
    let d2 = Diagnostic::new(r(0, 0, 0, 1), "w", Some(DiagnosticSeverity::Warning));
    assert_eq!(d2.severity, DiagnosticSeverity::Warning);
    d.severity = DiagnosticSeverity::Information;
    d.source = Some("lsp".into());
    d.code = Some(DiagnosticCode::String("E01".into()));
    assert_eq!(d.source.as_deref(), Some("lsp"));
    assert_eq!(d.code, Some(DiagnosticCode::String("E01".into())));
    d.code = Some(DiagnosticCode::Number(42));
    assert_eq!(d.code, Some(DiagnosticCode::Number(42)));
    d.code = Some(DiagnosticCode::Link { value: "R1".into(), target: u() });
    assert!(matches!(d.code, Some(DiagnosticCode::Link { .. })));
    d.related_information = Some(vec![DiagnosticRelatedInformation::new(Location::new(u(), r(0, 0, 0, 0)), "x")]);
    assert_eq!(d.related_information.as_ref().unwrap().len(), 1);
    d.tags = Some(vec![DiagnosticTag::Unnecessary]);
    assert_eq!(d.tags.as_ref().unwrap()[0], DiagnosticTag::Unnecessary);
}

#[test]
fn document_link_all_members() {
    let mut l = DocumentLink::new(r(0, 0, 0, 5), Some(u()));
    assert_eq!(l.range, r(0, 0, 0, 5));
    assert_eq!(l.target.as_ref().unwrap().scheme, "file");
    l.tooltip = Some("tip".into());
    assert_eq!(l.tooltip.as_deref(), Some("tip"));
    let l2 = DocumentLink::new(r(0, 0, 0, 1), None);
    assert_eq!(l2.target, None);
    assert_eq!(l2.tooltip, None);
}

#[test]
fn color_presentation_all_members() {
    let mut c = ColorPresentation::new("rgb(1,2,3)");
    assert_eq!(c.label, "rgb(1,2,3)");
    assert_eq!(c.text_edit, None);
    assert_eq!(c.additional_text_edits, None);
    let e = TextEdit::replace(r(0, 0, 0, 3), "#000");
    c.text_edit = Some(e.clone());
    c.additional_text_edits = Some(vec![e]);
    assert_eq!(c.text_edit, Some(TextEdit::replace(r(0, 0, 0, 3), "#000")));
    assert_eq!(c.additional_text_edits.as_ref().unwrap().len(), 1);
}

#[test]
fn evaluatable_expression_all_members() {
    let e = EvaluatableExpression::new(r(0, 0, 0, 3), Some("a+b"));
    assert_eq!(e.range, r(0, 0, 0, 3));
    assert_eq!(e.expression.as_deref(), Some("a+b"));
    let e2 = EvaluatableExpression::new(r(0, 0, 0, 1), None::<String>);
    assert_eq!(e2.expression, None);
}

#[test]
fn inline_value_classes_all_members() {
    let t = InlineValueText::new(r(1, 0, 1, 3), "42");
    assert_eq!(t.range, r(1, 0, 1, 3));
    assert_eq!(t.text, "42");
    let v = InlineValueVariableLookup::new(r(1, 0, 1, 3), Some("x"), Some(false));
    assert_eq!(v.range, r(1, 0, 1, 3));
    assert_eq!(v.variable_name.as_deref(), Some("x"));
    assert!(!v.case_sensitive_lookup);
    let v2 = InlineValueVariableLookup::new(r(1, 0, 1, 3), None::<String>, None);
    assert_eq!(v2.variable_name, None);
    assert!(v2.case_sensitive_lookup);
    let e = InlineValueEvaluatableExpression::new(r(2, 0, 2, 1), Some("y*2"));
    assert_eq!(e.range, r(2, 0, 2, 1));
    assert_eq!(e.expression.as_deref(), Some("y*2"));
    let e2 = InlineValueEvaluatableExpression::new(r(2, 0, 2, 1), None::<String>);
    assert_eq!(e2.expression, None);
}
