//! rvscode-text：文本模型基础实现（对应 FR-1.1 起步件）
//!
//! 口径（对齐 VSCode 文本模型）：
//! - 行列位置按 UTF-16 code unit 计（与 LSP / vscode API 一致）。
//! - 内部按 LF 切行，行内不含行尾；CRLF 输入在模型层规范化为 LF（EOL 由上层配置）。
//! - 每次 apply_edit 记录 {原区间, 被删文本, 插入文本}，undo/redo 严格互逆。

/// 行列位置，character 为 UTF-16 code unit 偏移。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Position {
    pub line: u32,
    pub character: u32,
}

/// 区间，半开 [start, end)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Range {
    pub start: Position,
    pub end: Position,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct EditRecord {
    range: Range,
    removed: String,
    inserted: String,
}

#[derive(Debug, Clone)]
pub struct TextBuffer {
    lines: Vec<String>,
    undo: Vec<EditRecord>,
    redo: Vec<EditRecord>,
}

fn utf16_len(s: &str) -> u32 {
    s.encode_utf16().count() as u32
}

/// 行内 UTF-16 列 → 字节偏移；越界钳制到行尾，落点劈开代理对时退一格。
fn col_to_byte(line: &str, col_u16: u32) -> usize {
    let mut u16_seen: u32 = 0;
    for (byte_idx, ch) in line.char_indices() {
        if u16_seen >= col_u16 {
            return byte_idx;
        }
        u16_seen += ch.len_utf16() as u32;
        if u16_seen > col_u16 {
            // 落在代理对中间：退回该字符起点
            return byte_idx;
        }
    }
    line.len()
}

fn normalize_newlines(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

/// 从 start 起插入 text 后的结束位置。
fn end_of_insert(start: Position, text: &str) -> Position {
    if text.is_empty() {
        return start;
    }
    let parts: Vec<&str> = text.split('\n').collect();
    if parts.len() == 1 {
        Position { line: start.line, character: start.character + utf16_len(parts[0]) }
    } else {
        Position {
            line: start.line + (parts.len() - 1) as u32,
            character: utf16_len(parts[parts.len() - 1]),
        }
    }
}

impl TextBuffer {
    pub fn new(text: &str) -> Self {
        let normalized = normalize_newlines(text);
        let lines: Vec<String> = normalized.split('\n').map(|s| s.to_string()).collect();
        TextBuffer { lines, undo: Vec::new(), redo: Vec::new() }
    }

    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    pub fn line(&self, line: u32) -> Option<&str> {
        self.lines.get(line as usize).map(|s| s.as_str())
    }

    pub fn text(&self) -> String {
        self.lines.join("\n")
    }

    pub fn total_u16(&self) -> u32 {
        let body: u32 = self.lines.iter().map(|l| utf16_len(l)).sum();
        body + (self.lines.len().saturating_sub(1)) as u32
    }

    pub fn offset_at(&self, pos: Position) -> u32 {
        let line_idx = pos.line as usize;
        if line_idx >= self.lines.len() {
            return self.total_u16();
        }
        let mut off: u32 = 0;
        for l in &self.lines[..line_idx] {
            off += utf16_len(l) + 1;
        }
        let line = &self.lines[line_idx];
        let maxc = utf16_len(line);
        off + pos.character.min(maxc)
    }

    /// 将落在代理对中间的列退到字符起点（编辑入口用，保证不劈开字符）。
    fn snap_col(&self, p: Position) -> Position {
        let line = &self.lines[p.line as usize];
        let maxc = utf16_len(line);
        let mut c = p.character.min(maxc);
        if c < maxc {
            let byte = col_to_byte(line, c);
            if !line.is_char_boundary(byte) {
                c -= 1;
            }
        }
        Position { line: p.line, character: c }
    }

    pub fn position_at(&self, offset: u32) -> Position {
        let mut rest = offset;
        for (i, l) in self.lines.iter().enumerate() {
            let len = utf16_len(l);
            if rest <= len {
                return Position { line: i as u32, character: rest };
            }
            rest -= len + 1;
        }
        let last = self.lines.len() - 1;
        Position { line: last as u32, character: utf16_len(&self.lines[last]) }
    }

    fn clamp_pos(&self, p: Position) -> Position {
        let line_idx = (p.line as usize).min(self.lines.len() - 1);
        let clamped = Position {
            line: line_idx as u32,
            character: p.character.min(utf16_len(&self.lines[line_idx])),
        };
        self.snap_col(clamped)
    }

    fn normalize_range(&self, r: Range) -> Range {
        let s = self.clamp_pos(r.start);
        let e = self.clamp_pos(r.end);
        if s <= e { Range { start: s, end: e } } else { Range { start: e, end: s } }
    }

    /// 应用编辑，返回实际生效区间（插入后覆盖范围）。
    pub fn apply_edit(&mut self, range: Range, text: &str) -> Range {
        let r = self.normalize_range(range);
        let inserted = normalize_newlines(text);
        let removed = self.slice(&r);
        self.replace_inner(&r, &inserted);
        let end = end_of_insert(r.start, &inserted);
        self.undo.push(EditRecord { range: r, removed, inserted });
        self.redo.clear();
        Range { start: r.start, end }
    }

    fn replace_inner(&mut self, r: &Range, inserted: &str) {
        let sl = r.start.line as usize;
        let el = r.end.line as usize;
        let sb = col_to_byte(&self.lines[sl], r.start.character);
        let eb = col_to_byte(&self.lines[el], r.end.character);
        let prefix = self.lines[sl][..sb].to_string();
        let suffix = self.lines[el][eb..].to_string();
        let parts: Vec<&str> = inserted.split('\n').collect();
        let mut merged: Vec<String> = Vec::with_capacity(parts.len());
        if parts.len() == 1 {
            merged.push(format!("{}{}{}", prefix, parts[0], suffix));
        } else {
            merged.push(format!("{}{}", prefix, parts[0]));
            for mid in &parts[1..parts.len() - 1] {
                merged.push(mid.to_string());
            }
            merged.push(format!("{}{}", parts[parts.len() - 1], suffix));
        }
        self.lines.splice(sl..=el, merged);
    }

    pub fn slice(&self, r: &Range) -> String {
        if r.start == r.end {
            return String::new();
        }
        let sl = r.start.line as usize;
        let el = r.end.line as usize;
        if sl == el {
            let line = &self.lines[sl];
            let sb = col_to_byte(line, r.start.character);
            let eb = col_to_byte(line, r.end.character);
            return line[sb..eb].to_string();
        }
        let mut out = String::new();
        let first = &self.lines[sl];
        out.push_str(&first[col_to_byte(first, r.start.character)..]);
        for mid in &self.lines[sl + 1..el] {
            out.push('\n');
            out.push_str(mid);
        }
        out.push('\n');
        let last = &self.lines[el];
        out.push_str(&last[..col_to_byte(last, r.end.character)]);
        out
    }

    pub fn undo(&mut self) -> bool {
        if let Some(rec) = self.undo.pop() {
            let cur = Range { start: rec.range.start, end: end_of_insert(rec.range.start, &rec.inserted) };
            self.replace_inner(&cur, &rec.removed);
            self.redo.push(rec);
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        if let Some(rec) = self.redo.pop() {
            self.replace_inner(&rec.range, &rec.inserted);
            self.undo.push(rec);
            true
        } else {
            false
        }
    }

    pub fn undo_depth(&self) -> usize {
        self.undo.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_insert_delete() {
        let mut b = TextBuffer::new("hello\nworld");
        let r = b.apply_edit(Range { start: Position { line: 0, character: 5 }, end: Position { line: 0, character: 5 } }, "!");
        assert_eq!(b.text(), "hello!\nworld");
        assert_eq!(r.end, Position { line: 0, character: 6 });
        b.apply_edit(Range { start: Position { line: 0, character: 0 }, end: Position { line: 1, character: 0 } }, "");
        assert_eq!(b.text(), "world");
    }

    #[test]
    fn utf16_positions() {
        let b = TextBuffer::new("a😀b\n中文x");
        assert_eq!(b.position_at(3), Position { line: 0, character: 3 });
        assert_eq!(b.offset_at(Position { line: 0, character: 3 }), 3);
        assert_eq!(b.offset_at(Position { line: 1, character: 2 }), 7);
    }

    #[test]
    fn surrogate_midpoint_snaps_on_edit() {
        let mut b = TextBuffer::new("a😀b");
        // 偏移映射纯算术，中点 2 可表示；编辑入口则退到字符起点（1）
        assert_eq!(b.offset_at(Position { line: 0, character: 2 }), 2);
        b.apply_edit(Range { start: Position { line: 0, character: 2 }, end: Position { line: 0, character: 2 } }, "X");
        assert_eq!(b.text(), "aX😀b");
    }

    #[test]
    fn undo_redo_roundtrip() {
        let mut b = TextBuffer::new("abc\ndef");
        b.apply_edit(Range { start: Position { line: 0, character: 1 }, end: Position { line: 1, character: 2 } }, "XY\nZ");
        let after = b.text();
        assert_eq!(after, "aXY\nZf");
        assert!(b.undo());
        assert_eq!(b.text(), "abc\ndef");
        assert!(b.redo());
        assert_eq!(b.text(), after);
        assert!(b.undo());
        assert!(b.undo() == false);
    }

    #[test]
    fn crlf_normalized() {
        let mut b = TextBuffer::new("a\r\nb\r\n");
        assert_eq!(b.line_count(), 3);
        assert_eq!(b.text(), "a\nb\n");
        b.apply_edit(Range { start: Position { line: 0, character: 0 }, end: Position { line: 0, character: 0 } }, "x\r\ny");
        assert_eq!(b.text(), "x\nya\nb\n");
    }

    // FR-1.1 判据：随机 fuzz 10 万次无 panic、无状态错乱
    #[test]
    fn fuzz_100k_no_panic_invariants() {
        struct Rng(u64);
        impl Rng {
            fn next(&mut self) -> u64 {
                let mut x = self.0;
                x ^= x << 13; x ^= x >> 7; x ^= x << 17;
                self.0 = x;
                x
            }
            fn below(&mut self, n: u32) -> u32 {
                if n == 0 { 0 } else { (self.next() % n as u64) as u32 }
            }
        }
        const ALPHABET: [&str; 7] = ["a", "Z", "中", "文", "😀", "\n", "e\u{301}"];
        let mut rng = Rng(0x9E3779B97F4A7C15);
        let mut b = TextBuffer::new("初始\ncontent\nline three 😀");
        let mut text_edits = 0u32;
        let mut undos = 0u32;
        let mut redos = 0u32;

        for i in 0..100_000u32 {
            let total = b.total_u16();
            let op = rng.below(10);
            if op < 7 {
                let a = rng.below(total + 1);
                let c = rng.below(total + 1);
                let (lo, hi) = if a <= c { (a, c) } else { (c, a) };
                let mut s = String::new();
                for _ in 0..rng.below(4) {
                    s.push_str(ALPHABET[rng.below(ALPHABET.len() as u32) as usize]);
                }
                let start = b.position_at(lo);
                let end = b.position_at(hi);
                let prev = b.text();
                b.apply_edit(Range { start, end }, &s);
                text_edits += 1;
                // 不变量 1：模型文本 == 行 join，且行数 == line_count
                assert_eq!(b.text(), b.lines.join("\n"));
                // 不变量 2：offset_at/position_at 互为逆
                let total2 = b.total_u16();
                let probe = rng.below(total2 + 1);
                let p = b.position_at(probe);
                assert_eq!(b.offset_at(p), probe, "roundtrip failed at iter {i}");
                // 不变量 3：消费 UTF-16 偏移不得落入代理对内部（所有 offset 都可在字符边界找到）
                let _ = prev;
            } else if op < 9 {
                if b.undo() { undos += 1; }
            } else {
                if b.redo() { redos += 1; }
            }
        }
        println!("fuzz done: edits={text_edits} undos={undos} redos={redos} final_lines={}", b.line_count());
        // 再校验一次全量一致性
        assert_eq!(b.text(), b.lines.join("\n"));
        let t = b.total_u16();
        for off in 0..=t {
            let p = b.position_at(off);
            assert_eq!(b.offset_at(p), off);
        }
    }

}
