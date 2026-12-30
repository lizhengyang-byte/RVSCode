use rvscode_api::*;
use rvscode_text::{Position, Range};

fn r(a: u32, b: u32, c: u32, d: u32) -> Range {
    Range::new(Position::new(a, b), Position::new(c, d))
}
fn u() -> Uri {
    Uri::parse("file:///x.rs", true).unwrap()
}

#[test]
fn symbol_information_all_members() {
    let loc = Location::new(u(), r(0, 0, 0, 4));
    let mut s = SymbolInformation::new("foo", SymbolKind::Function, "mod", loc.clone());
    assert_eq!(s.name, "foo");
    assert_eq!(s.kind, SymbolKind::Function);
    assert_eq!(s.container_name, "mod");
    assert_eq!(s.location, loc);
    assert_eq!(s.tags, None);
    s.tags = Some(vec![SymbolTag::Deprecated]);
    assert_eq!(s.tags.as_ref().unwrap()[0], SymbolTag::Deprecated);
    let s2 = SymbolInformation::from_range("bar", SymbolKind::Class, r(1, 0, 1, 3), Some(u()), Some("c"));
    assert_eq!(s2.location.range, r(1, 0, 1, 3));
    assert_eq!(s2.location.uri, u());
    assert_eq!(s2.container_name, "c");
    let s3 = SymbolInformation::from_range("baz", SymbolKind::Variable, r(0, 0, 0, 1), None, None);
    assert_eq!(s3.container_name, "");
}

#[test]
fn document_symbol_all_members() {
    let mut d = DocumentSymbol::new("A", "struct A", SymbolKind::Struct, r(0, 0, 5, 1), r(0, 10, 0, 11));
    assert_eq!(d.name, "A");
    assert_eq!(d.detail, "struct A");
    assert_eq!(d.kind, SymbolKind::Struct);
    assert_eq!(d.tags, None);
    assert_eq!(d.range, r(0, 0, 5, 1));
    assert_eq!(d.selection_range, r(0, 10, 0, 11));
    assert!(d.children.is_empty());
    d.tags = Some(vec![SymbolTag::Deprecated]);
    let child = DocumentSymbol::new("f", "", SymbolKind::Method, r(1, 4, 1, 9), r(1, 4, 1, 5));
    d.children.push(child.clone());
    assert_eq!(d.children, vec![child]);
}

#[test]
fn selection_range_all_members() {
    let parent = SelectionRange::new(r(0, 0, 9, 1), None);
    let child = SelectionRange::new(r(1, 0, 1, 4), Some(parent.clone()));
    assert_eq!(child.range, r(1, 0, 1, 4));
    assert_eq!(child.parent.as_deref(), Some(&parent));
    assert!(parent.parent.is_none());
}

#[test]
fn linked_editing_ranges_all_members() {
    let l = LinkedEditingRanges::new(vec![r(0, 0, 0, 1), r(2, 0, 2, 1)], Some("[A-Za-z]+"));
    assert_eq!(l.ranges.len(), 2);
    assert_eq!(l.word_pattern.as_deref(), Some("[A-Za-z]+"));
    let l2 = LinkedEditingRanges::new(vec![], None);
    assert_eq!(l2.word_pattern, None);
}

#[test]
fn call_hierarchy_all_members() {
    let mut item = CallHierarchyItem::new(SymbolKind::Function, "f", Some("d"), u(), r(0, 0, 3, 1), r(0, 5, 0, 6));
    assert_eq!(item.name, "f");
    assert_eq!(item.kind, SymbolKind::Function);
    assert_eq!(item.tags, None);
    assert_eq!(item.detail.as_deref(), Some("d"));
    assert_eq!(item.uri, u());
    assert_eq!(item.range, r(0, 0, 3, 1));
    assert_eq!(item.selection_range, r(0, 5, 0, 6));
    item.tags = Some(vec![SymbolTag::Deprecated]);
    let item2 = CallHierarchyItem::new(SymbolKind::Method, "g", None, u(), r(1, 0, 1, 1), r(1, 0, 1, 1));
    assert_eq!(item2.detail, None);
    let inc = CallHierarchyIncomingCall::new(item.clone(), vec![r(0, 5, 0, 6)]);
    assert_eq!(inc.from, item);
    assert_eq!(inc.from_ranges, vec![r(0, 5, 0, 6)]);
    let out = CallHierarchyOutgoingCall::new(item2.clone(), vec![r(1, 0, 1, 1)]);
    assert_eq!(out.to, item2);
    assert_eq!(out.from_ranges.len(), 1);
}

#[test]
fn type_hierarchy_item_all_members() {
    let mut t = TypeHierarchyItem::new(SymbolKind::Class, "T", Some("d"), u(), r(0, 0, 4, 1), r(0, 6, 0, 7));
    assert_eq!(t.name, "T");
    assert_eq!(t.kind, SymbolKind::Class);
    assert_eq!(t.tags, None);
    assert_eq!(t.detail.as_deref(), Some("d"));
    assert_eq!(t.uri, u());
    assert_eq!(t.range, r(0, 0, 4, 1));
    assert_eq!(t.selection_range, r(0, 6, 0, 7));
    t.tags = Some(vec![SymbolTag::Deprecated]);
    let t2 = TypeHierarchyItem::new(SymbolKind::Interface, "I", None, u(), r(0, 0, 0, 1), r(0, 0, 0, 1));
    assert_eq!(t2.detail, None);
}
