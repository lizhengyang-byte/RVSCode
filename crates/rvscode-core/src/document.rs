//! 文档模型：TextBuffer + 选区/多光标 + 版本与脏标记 + 常用编辑命令（FR-1 起步扩展）。

use rvscode_text::{Position, Range, Selection, TextBuffer};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocumentError {
    NoActiveDocument,
    InvalidPosition(String),
}

impl std::fmt::Display for DocumentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DocumentError::NoActiveDocument => write!(f, "no active document"),
            DocumentError::InvalidPosition(s) => write!(f, "invalid position: {}", s),
        }
    }
}
impl std::error::Error for DocumentError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Eol {
    Lf,
    CrLf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveDir {
    Left,
    Right,
    Up,
    Down,
    WordLeft,
    WordRight,
    LineStart,
    LineEnd,
    DocStart,
    DocEnd,
}

/// 单个文档。所有列/行位置按 UTF-16 code unit（vscode.Position 口径）。
#[derive(Debug, Clone)]
pub struct Document {
    pub path: Option<String>,
    pub language_id: String,
    pub eol: Eol,
    buffer: TextBuffer,
    version: i64,
    dirty: bool,
    selections: Vec<Selection>,
    pub tab_size: u32,
    pub insert_spaces: bool,
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

impl Document {
    pub fn new(language_id: &str) -> Self {
        Self::from_text(None, language_id, "")
    }

    pub fn from_text(path: Option<String>, language_id: &str, text: &str) -> Self {
        let eol = if text.contains("\r\n") { Eol::CrLf } else { Eol::Lf };
        Document {
            path,
            language_id: language_id.to_string(),
            eol,
            buffer: TextBuffer::new(text),
            version: 1,
            dirty: false,
            selections: vec![Selection::new(Position::default(), Position::default())],
            tab_size: 4,
            insert_spaces: true,
        }
    }

    /// 应用缩进配置（制表符宽度、是否用空格）。
    pub fn apply_tab_settings(&mut self, tab_size: u32, insert_spaces: bool) {
        self.tab_size = tab_size.max(1);
        self.insert_spaces = insert_spaces;
    }

    pub fn text(&self) -> String {
        self.buffer.text()
    }

    pub fn line_count(&self) -> usize {
        self.buffer.line_count()
    }

    pub fn line(&self, line: u32) -> Option<&str> {
        self.buffer.line(line)
    }

    pub fn version(&self) -> i64 {
        self.version
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn mark_saved(&mut self) {
        self.dirty = false;
        self.version += 1;
    }

    pub fn selections(&self) -> &[Selection] {
        &self.selections
    }

    pub fn primary_selection(&self) -> Selection {
        self.selections[0]
    }

    pub fn set_selection(&mut self, anchor: Position, active: Position) {
        self.selections = vec![Selection::new(anchor, active)];
    }

    pub fn set_selections(&mut self, sels: Vec<Selection>) {
        if sels.is_empty() {
            self.selections = vec![Selection::new(Position::default(), Position::default())];
        } else {
            self.selections = sels;
        }
    }

    pub fn select_all(&mut self) {
        let end = self.end_position();
        self.set_selection(Position::default(), end);
    }

    pub fn end_position(&self) -> Position {
        self.buffer.position_at(self.buffer.total_u16())
    }

    pub fn has_selection(&self) -> bool {
        self.selections.iter().any(|s| !s.is_empty())
    }

    pub fn selected_text(&self) -> String {
        let s = self.primary_selection();
        self.buffer.slice(&Range::new(s.start(), s.end()))
    }

    fn clamp(&self, p: Position) -> Position {
        let total = self.buffer.total_u16();
        let mut off = self.buffer.offset_at(p);
        if off > total {
            off = total;
        }
        self.buffer.position_at(off)
    }

    /// 规范化任意区间（越界钳制、保证 start<=end）。
    pub fn normalize_range(&self, r: Range) -> Range {
        Range::new(self.clamp(r.start), self.clamp(r.end))
    }

    /// 在给定区间写入文本（单光标路径）；返回插入后的结束位置。
    pub fn apply_edit(&mut self, range: Range, text: &str) -> Position {
        let r = self.normalize_range(range);
        let out = self.buffer.apply_edit(r, text);
        self.version += 1;
        self.dirty = true;
        self.selections = vec![Selection::new(out.end, out.end)];
        out.end
    }

    /// 在当前所有选区/光标处插入文本（多光标，自后向前应用）。
    pub fn insert_text(&mut self, text: &str) -> Position {
        let mut sels: Vec<Selection> = self.selections.clone();
        sels.sort_by_key(|s| (s.start(), s.end()));
        sels.dedup_by_key(|s| (s.start(), s.end()));
        let mut ends: Vec<Position> = Vec::new();
        for s in sels.iter().rev() {
            let out = self.buffer.apply_edit(Range::new(s.start(), s.end()), text);
            ends.push(out.end);
        }
        ends.reverse();
        self.version += 1;
        self.dirty = true;
        let mut new_sels: Vec<Selection> = ends.iter().map(|p| Selection::new(*p, *p)).collect();
        if new_sels.is_empty() {
            new_sels.push(Selection::new(Position::default(), Position::default()));
        }
        // 多光标插入后合并重合光标
        new_sels.sort_by_key(|s| s.active);
        new_sels.dedup_by_key(|s| s.active);
        self.selections = new_sels;
        self.selections[0].active
    }

    fn char_after(&self, p: Position) -> Position {
        let off = self.buffer.offset_at(p);
        let line = self.buffer.line(p.line).unwrap_or("").to_string();
        let line = line.as_str();
        let mut seen: u32 = 0;
        for c in line.chars() {
            if seen >= p.character {
                return Position { line: p.line, character: p.character + c.len_utf16() as u32 };
            }
            seen += c.len_utf16() as u32;
        }
        if (p.line as usize) + 1 < self.buffer.line_count() {
            Position { line: p.line + 1, character: 0 }
        } else {
            self.buffer.position_at(off)
        }
    }

    fn char_before(&self, p: Position) -> Position {
        if p.character > 0 {
            let line = self.buffer.line(p.line).unwrap_or("");
            let mut seen: u32 = 0;
            let mut prev = Position { line: p.line, character: 0 };
            for c in line.chars() {
                if seen >= p.character {
                    break;
                }
                prev = Position { line: p.line, character: seen };
                seen += c.len_utf16() as u32;
            }
            return prev;
        }
        if p.line > 0 {
            let prev_line = p.line - 1;
            let len = self.buffer.line(prev_line).map(|l| l.encode_utf16().count() as u32).unwrap_or(0);
            Position { line: prev_line, character: len }
        } else {
            p
        }
    }

    /// 删除左字符（有选区时删选区）。返回是否发生删除。
    pub fn delete_left(&mut self) -> bool {
        if self.has_selection() {
            let sels = self.selections.clone();
            let mut any = false;
            for s in sels.iter().rev() {
                if !s.is_empty() {
                    let r = Range::new(s.start(), s.end());
                    self.buffer.apply_edit(r, "");
                    any = true;
                }
            }
            if any {
                let p = self.selections[0].active;
                let q = Position { line: p.line, character: p.character.min(self.line_len(p.line)) };
                self.selections = vec![Selection::new(q, q)];
                self.version += 1;
                self.dirty = true;
            }
            return any;
        }
        let p = self.primary_selection().active;
        if p == Position::default() && self.buffer.total_u16() == 0 {
            return false;
        }
        if p.line == 0 && p.character == 0 {
            return false;
        }
        let prev = self.char_before(p);
        let r = Range::new(prev, p);
        self.buffer.apply_edit(r, "");
        self.version += 1;
        self.dirty = true;
        self.selections = vec![Selection::new(prev, prev)];
        true
    }

    pub fn delete_right(&mut self) -> bool {
        let p = self.primary_selection().active;
        let next = self.char_after(p);
        if next == p {
            return false;
        }
        let r = Range::new(p, next);
        self.buffer.apply_edit(r, "");
        self.version += 1;
        self.dirty = true;
        self.selections = vec![Selection::new(p, p)];
        true
    }

    fn line_len(&self, line: u32) -> u32 {
        self.buffer.line(line).map(|l| l.encode_utf16().count() as u32).unwrap_or(0)
    }

    /// 光标移动（vscode 语义：不扩展选区时清除选区；到边界不循环）。
    pub fn move_cursor(&mut self, dir: MoveDir, extend: bool) {
        let s = self.primary_selection();
        let cur = s.active;
        let mut target = cur;
        match dir {
            MoveDir::Left => {
                if !extend && !s.is_empty() {
                    target = s.start();
                } else {
                    target = self.char_before(cur);
                }
            }
            MoveDir::Right => {
                if !extend && !s.is_empty() {
                    target = s.end();
                } else {
                    target = self.char_after(cur);
                }
            }
            MoveDir::Up => {
                if cur.line > 0 {
                    target = Position { line: cur.line - 1, character: cur.character.min(self.line_len(cur.line - 1)) };
                }
            }
            MoveDir::Down => {
                if (cur.line as usize) + 1 < self.buffer.line_count() {
                    target = Position { line: cur.line + 1, character: cur.character.min(self.line_len(cur.line + 1)) };
                }
            }
            MoveDir::LineStart => target = Position { line: cur.line, character: 0 },
            MoveDir::LineEnd => target = Position { line: cur.line, character: self.line_len(cur.line) },
            MoveDir::DocStart => target = Position::default(),
            MoveDir::DocEnd => target = self.end_position(),
            MoveDir::WordLeft => target = self.word_boundary(cur, false),
            MoveDir::WordRight => target = self.word_boundary(cur, true),
        }
        if extend {
            self.selections = vec![Selection::new(s.anchor, target)];
        } else {
            self.selections = vec![Selection::new(target, target)];
        }
    }

    fn char_index_at(line: &str, col_u16: u32) -> usize {
        let mut u16 = 0u32;
        for (i, c) in line.chars().enumerate() {
            if u16 >= col_u16 {
                return i;
            }
            u16 += c.len_utf16() as u32;
        }
        line.chars().count()
    }

    fn u16_len_of(chars: &[char]) -> u32 {
        chars.iter().map(|c| c.len_utf16() as u32).sum()
    }

    fn word_boundary(&self, p: Position, forward: bool) -> Position {
        let line = self.buffer.line(p.line).unwrap_or("").to_string();
        let chars: Vec<char> = line.chars().collect();
        let mut idx = Self::char_index_at(&line, p.character);
        if forward {
            while idx < chars.len() && !is_word_char(chars[idx]) {
                idx += 1;
            }
            while idx < chars.len() && is_word_char(chars[idx]) {
                idx += 1;
            }
        } else {
            while idx > 0 && !is_word_char(chars[idx - 1]) {
                idx -= 1;
            }
            while idx > 0 && is_word_char(chars[idx - 1]) {
                idx -= 1;
            }
        }
        Position { line: p.line, character: Self::u16_len_of(&chars[..idx]) }
    }

    pub fn undo(&mut self) -> bool {
        if self.buffer.undo() {
            self.version += 1;
            self.dirty = true;
            let end = self.end_position();
            self.selections = vec![Selection::new(end, end)];
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        if self.buffer.redo() {
            self.version += 1;
            self.dirty = true;
            let end = self.end_position();
            self.selections = vec![Selection::new(end, end)];
            true
        } else {
            false
        }
    }

    /// 单行内查找所有匹配（不区分/区分大小写由参数控制），返回升序区间。
    pub fn find_all(&self, needle: &str, case_sensitive: bool) -> Vec<Range> {
        let mut out = Vec::new();
        if needle.is_empty() {
            return out;
        }
        let needle_cmp = if case_sensitive { needle.to_string() } else { needle.to_lowercase() };
        let n_u16: u32 = needle.encode_utf16().count() as u32;
        for line_idx in 0..self.buffer.line_count() {
            let line = self.buffer.line(line_idx as u32).unwrap_or("").to_string();
            let hay = if case_sensitive { line.clone() } else { line.to_lowercase() };
            // 按字符边界扫描，避免字节索引与 UTF-16 混用（needle 含多字节时逐字符匹配）
            let hay_chars: Vec<char> = hay.chars().collect();
            let needle_chars: Vec<char> = needle_cmp.chars().collect();
            if needle_chars.is_empty() || hay_chars.len() < needle_chars.len() {
                continue;
            }
            let mut i = 0;
            while i + needle_chars.len() <= hay_chars.len() {
                if hay_chars[i..i + needle_chars.len()] == needle_chars[..] {
                    let start_col: u32 = hay_chars[..i].iter().map(|c| c.len_utf16() as u32).sum();
                    out.push(Range::new(
                        Position { line: line_idx as u32, character: start_col },
                        Position { line: line_idx as u32, character: start_col + n_u16 },
                    ));
                    i += needle_chars.len();
                } else {
                    i += 1;
                }
            }
        }
        out
    }

    /// 单行替换全部匹配，返回替换次数。
    pub fn replace_all(&mut self, needle: &str, replacement: &str, case_sensitive: bool) -> usize {
        let matches = self.find_all(needle, case_sensitive);
        let n = matches.len();
        for r in matches.into_iter().rev() {
            let out = self.buffer.apply_edit(r, replacement);
            let _ = out;
        }
        if n > 0 {
            self.version += 1;
            self.dirty = true;
            let end = self.end_position();
            self.selections = vec![Selection::new(end, end)];
        }
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edit_insert_undo_redo_and_versions() {
        let mut d = Document::from_text(Some("a.txt".into()), "plaintext", "hello\nworld");
        assert!(!d.is_dirty());
        assert_eq!(d.version(), 1);
        d.move_cursor(MoveDir::LineEnd, false);
        let pos = d.insert_text("!");
        assert_eq!(pos, Position { line: 0, character: 6 });
        assert_eq!(d.text(), "hello!\nworld");
        assert!(d.is_dirty());
        assert_eq!(d.version(), 2);
        assert!(d.undo());
        assert_eq!(d.text(), "hello\nworld");
        assert!(d.redo());
        assert_eq!(d.text(), "hello!\nworld");
        d.mark_saved();
        assert!(!d.is_dirty());
    }

    #[test]
    fn cursor_moves_and_selection() {
        let mut d = Document::from_text(None, "plaintext", "abc def\nsecond");
        d.set_selection(Position { line: 0, character: 0 }, Position { line: 0, character: 0 });
        d.move_cursor(MoveDir::WordRight, false);
        assert_eq!(d.primary_selection().active, Position { line: 0, character: 3 });
        d.move_cursor(MoveDir::WordRight, false);
        assert_eq!(d.primary_selection().active, Position { line: 0, character: 7 });
        d.move_cursor(MoveDir::WordLeft, true);
        assert_eq!(d.selected_text(), "def");
        d.move_cursor(MoveDir::Down, false);
        assert_eq!(d.primary_selection().active, Position { line: 1, character: 4 });
        d.move_cursor(MoveDir::LineEnd, false);
        assert_eq!(d.primary_selection().active, Position { line: 1, character: 6 });
        d.select_all();
        assert_eq!(d.selected_text(), "abc def\nsecond");
    }

    #[test]
    fn multi_cursor_insert() {
        let mut d = Document::from_text(None, "plaintext", "a\nb\nc");
        d.set_selections(vec![
            Selection::new(Position { line: 0, character: 0 }, Position { line: 0, character: 0 }),
            Selection::new(Position { line: 2, character: 0 }, Position { line: 2, character: 0 }),
        ]);
        d.insert_text("X");
        assert_eq!(d.text(), "Xa\nb\nXc");
        assert_eq!(d.selections().len(), 2);
    }

    #[test]
    fn delete_left_right_handles_line_joins_and_emoji() {
        let mut d = Document::from_text(None, "plaintext", "a😀b\ncd");
        d.set_selection(Position { line: 0, character: 4 }, Position { line: 0, character: 4 });
        assert!(d.delete_left());
        assert_eq!(d.text(), "a😀\ncd");
        assert!(d.delete_left());
        assert_eq!(d.text(), "a\ncd");
        let mut d = Document::from_text(None, "plaintext", "abc\ndef");
        d.set_selection(Position { line: 0, character: 3 }, Position { line: 0, character: 3 });
        assert!(d.delete_right());
        assert_eq!(d.text(), "abcdef");
    }

    #[test]
    fn find_and_replace() {
        let mut d = Document::from_text(None, "plaintext", "foo bar foo\nFOO");
        let m = d.find_all("foo", false);
        assert_eq!(m.len(), 3);
        assert_eq!(m[0], Range::from_coords(0, 0, 0, 3));
        assert_eq!(m[2], Range::from_coords(1, 0, 1, 3));
        let n = d.replace_all("foo", "baz", true);
        assert_eq!(n, 2);
        assert_eq!(d.text(), "baz bar baz\nFOO");
    }
}
