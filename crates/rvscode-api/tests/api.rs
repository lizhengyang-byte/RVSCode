use rvscode_api::*;
use rvscode_text::{Position, Range};
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn disposable_members() {
    let count = Rc::new(RefCell::new(0));
    let c = count.clone();
    let d = Disposable::new(move || *c.borrow_mut() += 1);
    assert!(!d.is_disposed());
    assert!(d.dispose());
    assert!(d.is_disposed());
    assert!(!d.dispose(), "dispose 幂等");
    assert_eq!(*count.borrow(), 1);

    let log = Rc::new(RefCell::new(Vec::<&'static str>::new()));
    let (l1, l2) = (log.clone(), log.clone());
    let f1: Box<dyn FnMut()> = Box::new(move || l1.borrow_mut().push("a"));
    let f2: Box<dyn FnMut()> = Box::new(move || l2.borrow_mut().push("b"));
    let all = Disposable::from(vec![f1, f2]);
    all.dispose();
    all.dispose();
    assert_eq!(&*log.borrow(), &["a", "b"]);
}

#[test]
fn event_emitter_members() {
    let em = EventEmitter::<u32>::new();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let s1 = seen.clone();
    let sub1 = em.event().listen(move |v| s1.borrow_mut().push(("first", *v)));
    let s2 = seen.clone();
    let sub2 = em.event().listen(move |v| s2.borrow_mut().push(("second", *v)));
    assert_eq!(em.event().len(), 2);
    em.fire(7);
    assert_eq!(sub2.dispose(), true);
    em.fire(8);
    assert_eq!(sub1.dispose(), true);
    assert!(em.event().is_empty());
    em.fire(9);
    let got = seen.borrow().clone();
    assert_eq!(got, vec![("first", 7), ("second", 7), ("first", 8)]);
    sub1.dispose();
    let em2 = EventEmitter::<u8>::new();
    let s3 = seen.clone();
    em2.event().listen(move |v| s3.borrow_mut().push(("third", *v as u32)));
    em2.fire(1);
    em2.dispose();
    assert_eq!(em2.event().len(), 0);
    em2.fire(2);
    assert_eq!(seen.borrow().last(), Some(&("third", 1)));
}

#[test]
fn cancellation_members() {
    let cts = CancellationTokenSource::new();
    let tok: CancellationToken = cts.token();
    assert!(!tok.is_cancellation_requested());
    let hits = Rc::new(RefCell::new(Vec::new()));
    let h1 = hits.clone();
    let sub = tok.on_cancellation_requested(move |c| h1.borrow_mut().push(("l1", c)));
    let h2 = hits.clone();
    tok.on_cancellation_requested(move |c| h2.borrow_mut().push(("l2", c)));
    cts.cancel();
    cts.cancel();
    assert!(tok.is_cancellation_requested());
    assert_eq!(&*hits.borrow(), &[("l1", true), ("l2", true)]);
    sub.dispose();
    let h3 = hits.clone();
    let late = tok.on_cancellation_requested(move |c| h3.borrow_mut().push(("late", c)));
    assert_eq!(hits.borrow().last(), Some(&("late", true)));
    late.dispose();
    cts.dispose();
    assert_eq!(hits.borrow().len(), 3);
}

#[test]
fn theme_icon_members() {
    assert_eq!(ThemeIcon::file(), ThemeIcon { id: "file".into(), color: None });
    assert_eq!(ThemeIcon::folder().id, "folder");
    let t = ThemeIcon::new("zap", Some("terminal.ansiGreen".into()));
    assert_eq!(t.id, "zap");
    assert_eq!(t.color.as_deref(), Some("terminal.ansiGreen"));
}

#[test]
fn uri_members() {
    let u = Uri::parse("file:///home/a%20b/doc.rs?x=1#frag", false).unwrap();
    assert_eq!(u.scheme, "file");
    assert_eq!(u.authority, "");
    assert_eq!(u.path, "/home/a%20b/doc.rs");
    assert_eq!(u.query, "x=1");
    assert_eq!(u.fragment, "frag");
    assert_eq!(u.to_string_value(), "file:///home/a%20b/doc.rs?x=1#frag");
    assert!(Uri::parse("bad uri", true).is_err());
    assert!(Uri::parse("noscheme", false).is_err());
    let f = Uri::file("/tmp/x.txt");
    assert_eq!(f.to_string_value(), "file:///tmp/x.txt");
    assert_eq!(Uri::file("rel.txt").path, "/rel.txt");
    let j = Uri::join_path(&Uri::parse("https://example.com/a", false).unwrap(), &["b", "c/"]);
    assert_eq!(j.to_string_value(), "https://example.com/a/b/c/");
    let base = Uri::parse("file:///a/b.rs", false).unwrap();
    let w = base.with(UriChange { path: Some("/a/c.rs".into()), ..Default::default() });
    assert_eq!(w.path, "/a/c.rs");
    assert_eq!(w.scheme, "file");
    let w2 = base.with(UriChange { scheme: Some("untitled".into()), ..Default::default() });
    assert_eq!(w2.scheme, "untitled");
    assert_eq!(w2.path, "/a/b.rs");
    // round-trip
    let back = Uri::parse(&u.to_string_value(), true).unwrap();
    assert_eq!(back, u);
}

#[test]
fn location_members() {
    let u = Uri::file("/a/b.rs");
    let r = Range::new(Position::new(1, 2), Position::new(3, 4));
    let loc = Location::new(u.clone(), r.clone());
    assert_eq!(loc.uri, u);
    assert_eq!(loc.range, r);
    let p = Position::new(5, 6);
    let loc2 = Location::at_position(u.clone(), p);
    assert_eq!(loc2.range, Range::new(p, p));
    assert!(loc2.range.is_empty());
    let mut loc3 = loc.clone();
    loc3.uri = Uri::parse("https://x/y", false).unwrap();
    assert!(loc3.uri.to_string_value().starts_with("https://"));
}
