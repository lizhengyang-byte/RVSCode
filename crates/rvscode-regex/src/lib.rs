//! 极简正则引擎（纯 std，供 when 子句 `=~` / `!~` 求值）。
//!
//! 覆盖 JS 正则常用子集：字面量、`.`、转义（`\d \D \w \W \s \S \n \t \r` 及任意字符转义）、
//! 字符类 `[...]`/`[^...]`（含范围与 `\d\w\s`）、分组 `(...)`/`(?:...)`、或 `|`、
//! 量词 `* + ? {m} {m,} {m,n}`（贪婪，回溯实现）、锚点 `^ $`、词边界 `\b \B`。
//! 标志：`i` 忽略大小写，`m` 多行（`^ $` 按行），其余标志（`g`/`s`/`u` 等）忽略。
//! 未支持：反向引用、环视、命名捕获、Unicode 属性类。

#[derive(Debug, Clone)]
enum Node {
    Empty,
    Char(char),
    Any,
    Class { ranges: Vec<(char, char)>, neg: bool },
    Seq(Vec<Node>),
    Alt(Vec<Node>),
    Repeat { node: Box<Node>, min: usize, max: Option<usize> },
    Start,
    End,
    WordBoundary(bool),
}

struct Parser {
    c: Vec<char>,
    i: usize,
}

impl Parser {
    fn peek(&self) -> Option<char> {
        self.c.get(self.i).copied()
    }
    fn next(&mut self) -> Option<char> {
        let x = self.peek();
        if x.is_some() {
            self.i += 1;
        }
        x
    }
    fn parse_alt(&mut self) -> Node {
        let mut alts = vec![self.parse_seq()];
        while self.peek() == Some('|') {
            self.i += 1;
            alts.push(self.parse_seq());
        }
        if alts.len() == 1 {
            alts.pop().unwrap()
        } else {
            Node::Alt(alts)
        }
    }
    fn parse_seq(&mut self) -> Node {
        let mut items = Vec::new();
        while let Some(ch) = self.peek() {
            if ch == ')' || ch == '|' {
                break;
            }
            items.push(self.parse_quant());
        }
        if items.is_empty() {
            Node::Empty
        } else if items.len() == 1 {
            items.pop().unwrap()
        } else {
            Node::Seq(items)
        }
    }
    fn parse_quant(&mut self) -> Node {
        let atom = self.parse_atom();
        match self.peek() {
            Some('*') => {
                self.i += 1;
                self.lazy_skip();
                Node::Repeat { node: Box::new(atom), min: 0, max: None }
            }
            Some('+') => {
                self.i += 1;
                self.lazy_skip();
                Node::Repeat { node: Box::new(atom), min: 1, max: None }
            }
            Some('?') => {
                self.i += 1;
                self.lazy_skip();
                Node::Repeat { node: Box::new(atom), min: 0, max: Some(1) }
            }
            Some('{') => {
                if let Some((min, max, ni)) = self.try_brace(self.i) {
                    self.i = ni;
                    self.lazy_skip();
                    Node::Repeat { node: Box::new(atom), min, max }
                } else {
                    atom
                }
            }
            _ => atom,
        }
    }
    fn lazy_skip(&mut self) {
        if self.peek() == Some('?') {
            self.i += 1;
        }
    }
    fn try_brace(&self, start: usize) -> Option<(usize, Option<usize>, usize)> {
        let mut j = start + 1;
        let d1 = self.c.get(j)?.is_ascii_digit();
        if !d1 {
            return None;
        }
        let mut min = 0usize;
        while let Some(ch) = self.c.get(j) {
            if ch.is_ascii_digit() {
                min = min * 10 + (*ch as usize - '0' as usize);
                j += 1;
            } else {
                break;
            }
        }
        match self.c.get(j) {
            Some('}') => Some((min, Some(min), j + 1)),
            Some(',') => {
                j += 1;
                if self.c.get(j) == Some(&'}') {
                    return Some((min, None, j + 1));
                }
                let mut max = 0usize;
                let mut any = false;
                while let Some(ch) = self.c.get(j) {
                    if ch.is_ascii_digit() {
                        max = max * 10 + (*ch as usize - '0' as usize);
                        j += 1;
                        any = true;
                    } else {
                        break;
                    }
                }
                if any && self.c.get(j) == Some(&'}') {
                    Some((min, Some(max), j + 1))
                } else {
                    None
                }
            }
            _ => None,
        }
    }
    fn parse_atom(&mut self) -> Node {
        match self.next() {
            None => Node::Empty,
            Some('^') => Node::Start,
            Some('$') => Node::End,
            Some('.') => Node::Any,
            Some('(') => {
                if self.peek() == Some('?') {
                    // (?:...) 非捕获组；其余 (?...) 简化跳过问号前缀
                    self.i += 1;
                    if self.peek() == Some(':') {
                        self.i += 1;
                    }
                }
                let inner = self.parse_alt();
                if self.peek() == Some(')') {
                    self.i += 1;
                }
                inner
            }
            Some('[') => self.parse_class(),
            Some('\\') => self.parse_escape(),
            Some(ch) => Node::Char(ch),
        }
    }
    fn parse_escape(&mut self) -> Node {
        match self.next() {
            None => Node::Char('\\'),
            Some('d') => Node::Class { ranges: vec![('0', '9')], neg: false },
            Some('D') => Node::Class { ranges: vec![('0', '9')], neg: true },
            Some('w') => Node::Class { ranges: vec![('a', 'z'), ('A', 'Z'), ('0', '9'), ('_', '_')], neg: false },
            Some('W') => Node::Class { ranges: vec![('a', 'z'), ('A', 'Z'), ('0', '9'), ('_', '_')], neg: true },
            Some('s') => Node::Class { ranges: vec![(' ', ' '), ('\t', '\t'), ('\n', '\n'), ('\r', '\r'), ('\u{0b}', '\u{0b}'), ('\u{0c}', '\u{0c}')], neg: false },
            Some('S') => Node::Class { ranges: vec![(' ', ' '), ('\t', '\t'), ('\n', '\n'), ('\r', '\r'), ('\u{0b}', '\u{0b}'), ('\u{0c}', '\u{0c}')], neg: true },
            Some('n') => Node::Char('\n'),
            Some('t') => Node::Char('\t'),
            Some('r') => Node::Char('\r'),
            Some('b') => Node::WordBoundary(true),
            Some('B') => Node::WordBoundary(false),
            Some(ch) => Node::Char(ch),
        }
    }
    fn parse_class(&mut self) -> Node {
        let mut neg = false;
        if self.peek() == Some('^') {
            neg = true;
            self.i += 1;
        }
        let mut ranges: Vec<(char, char)> = Vec::new();
        let mut first = true;
        while let Some(ch) = self.next() {
            if ch == ']' && !first {
                return Node::Class { ranges, neg };
            }
            first = false;
            let lo = if ch == '\\' {
                match self.next() {
                    Some('d') => {
                        ranges.push(('0', '9'));
                        continue;
                    }
                    Some('w') => {
                        ranges.extend([('a', 'z'), ('A', 'Z'), ('0', '9'), ('_', '_')]);
                        continue;
                    }
                    Some('s') => {
                        ranges.extend([(' ', ' '), ('\t', '\t'), ('\n', '\n'), ('\r', '\r')]);
                        continue;
                    }
                    Some('n') => '\n',
                    Some('t') => '\t',
                    Some('r') => '\r',
                    Some(x) => x,
                    None => break,
                }
            } else {
                ch
            };
            if self.peek() == Some('-') && self.c.get(self.i + 1).copied() != Some(']') && self.i + 1 < self.c.len() {
                self.i += 1;
                let hi = match self.next() {
                    Some('\\') => match self.next() {
                        Some('n') => '\n',
                        Some('t') => '\t',
                        Some(x) => x,
                        None => '-',
                    },
                    Some(x) => x,
                    None => '-',
                };
                ranges.push((lo, hi));
            } else {
                ranges.push((lo, lo));
            }
        }
        Node::Class { ranges, neg }
    }
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn eq_char(a: char, b: char, ci: bool) -> bool {
    if ci {
        a.to_lowercase().eq(b.to_lowercase())
    } else {
        a == b
    }
}

fn class_match(ranges: &[(char, char)], neg: bool, c: char, ci: bool) -> bool {
    let mut hit = false;
    for (lo, hi) in ranges {
        if ci {
            let lc = c.to_ascii_lowercase();
            let llo = lo.to_ascii_lowercase();
            let lhi = hi.to_ascii_lowercase();
            if (c >= *lo && c <= *hi) || (lc >= llo && lc <= lhi) {
                hit = true;
                break;
            }
        } else if c >= *lo && c <= *hi {
            hit = true;
            break;
        }
    }
    hit != neg
}

struct Ctx<'a> {
    s: &'a [char],
    ci: bool,
    multiline: bool,
}

/// 对 `node` 从 `pos` 起匹配，返回所有可能的结束位置（用于回溯）。
fn m(ctx: &Ctx, node: &Node, pos: usize) -> Vec<usize> {
    match node {
        Node::Empty => vec![pos],
        Node::Char(ch) => match ctx.s.get(pos) {
            Some(c) if eq_char(*c, *ch, ctx.ci) => vec![pos + 1],
            _ => vec![],
        },
        Node::Any => match ctx.s.get(pos) {
            Some(c) if *c != '\n' && *c != '\r' => vec![pos + 1],
            _ => vec![],
        },
        Node::Class { ranges, neg } => match ctx.s.get(pos) {
            Some(c) if class_match(ranges, *neg, *c, ctx.ci) => vec![pos + 1],
            _ => vec![],
        },
        Node::Start => {
            let ok = pos == 0 || (ctx.multiline && ctx.s.get(pos - 1).map(|c| *c == '\n').unwrap_or(false));
            if ok {
                vec![pos]
            } else {
                vec![]
            }
        }
        Node::End => {
            let ok = pos == ctx.s.len() || (ctx.multiline && ctx.s.get(pos).map(|c| *c == '\n').unwrap_or(false));
            if ok {
                vec![pos]
            } else {
                vec![]
            }
        }
        Node::WordBoundary(want) => {
            let before = pos > 0 && is_word(ctx.s[pos - 1]);
            let after = pos < ctx.s.len() && is_word(ctx.s[pos]);
            if (before != after) == *want {
                vec![pos]
            } else {
                vec![]
            }
        }
        Node::Seq(items) => {
            let mut cur = vec![pos];
            for it in items {
                let mut next = Vec::new();
                for p in cur {
                    for q in m(ctx, it, p) {
                        if !next.contains(&q) {
                            next.push(q);
                        }
                    }
                }
                cur = next;
                if cur.is_empty() {
                    break;
                }
            }
            cur
        }
        Node::Alt(alts) => {
            let mut out = Vec::new();
            for a in alts {
                for q in m(ctx, a, pos) {
                    if !out.contains(&q) {
                        out.push(q);
                    }
                }
            }
            out
        }
        Node::Repeat { node, min, max } => {
            // 逐层展开可达位置：layer[k] = 恰好匹配 k 次后的位置集合（含空匹配保护）
            let mut out = Vec::new();
            let mut frontier = vec![pos];
            let mut count = 0usize;
            loop {
                if count >= *min {
                    for p in &frontier {
                        if !out.contains(p) {
                            out.push(*p);
                        }
                    }
                }
                if let Some(mx) = max {
                    if count >= *mx {
                        break;
                    }
                }
                let mut next = Vec::new();
                for p in &frontier {
                    for q in m(ctx, node, *p) {
                        // 零宽重复只允许推进一次，避免死循环
                        if q != *p || count < *min {
                            if !next.contains(&q) {
                                next.push(q);
                            }
                        }
                    }
                }
                if next.is_empty() {
                    break;
                }
                frontier = next;
                count += 1;
                if count > ctx.s.len() + 1 {
                    break;
                }
            }
            out
        }
    }
}

/// JS 语义 `new RegExp(pattern, flags).test(text)`：非锚定搜索。
pub fn test(pattern: &str, flags: &str, text: &str) -> bool {
    let mut p = Parser { c: pattern.chars().collect(), i: 0 };
    let ast = p.parse_alt();
    let ci = flags.contains('i');
    let multiline = flags.contains('m');
    let s: Vec<char> = text.chars().collect();
    let ctx = Ctx { s: &s, ci, multiline };
    for start in 0..=s.len() {
        if !m(&ctx, &ast, start).is_empty() {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::test;

    #[test]
    fn js_common_patterns() {
        assert!(test("d.*", "", "d"));
        assert!(test("d.*", "", "true") == false);
        assert!(!test("d.*", "", "5"));
        assert!(test("d.*", "", "undefined")); // String(undefined)
        assert!(test("D", "i", "d"));
        assert!(test("\\*\\*3*", "", "**3abc"));
        assert!(test("^\\*", "", "**3abc"));
        assert!(test("[a-c]+$", "", "**3abc"));
        assert!(!test("^[a-c]+$", "", "**3abc"));
        assert!(test("(foo|abc)$", "", "**3abc"));
        assert!(!test("e.*", "", "d"));
    }

    #[test]
    fn escapes_classes_quantifiers() {
        assert!(test("\\d+\\.\\d+", "", "v1.25"));
        assert!(test("\\w+", "", "__x"));
        assert!(test("\\s", "", "a b"));
        assert!(!test("\\s", "", "ab"));
        assert!(test("[^a-z]", "", "A"));
        assert!(!test("[^a-z]", "", "m"));
        assert!(test("[,;-]", "", ";"));
        assert!(test("a{2}", "", "caab"));
        assert!(!test("^a{2}$", "", "a"));
        assert!(test("a{2,}", "", "aaa"));
        assert!(test("a{1,2}b", "", "ab"));
        assert!(test("colou?r", "", "color"));
        assert!(test("colou?r", "", "colour"));
        assert!(test("a+?b", "", "aab")); // 懒惰量词按贪婪实现，匹配性不受影响
    }

    #[test]
    fn anchors_groups_boundaries_flags() {
        assert!(test("^abc$", "", "abc"));
        assert!(!test("^abc$", "", "xabc"));
        assert!(test("^line2$", "m", "line1\nline2"));
        assert!(!test("^line2$", "", "line1\nline2"));
        assert!(test("\\babc\\b", "", "x abc y"));
        assert!(!test("\\babc\\b", "", "3abc"));
        assert!(test("\\Babc", "", "3abc"));
        assert!(test("(?:ab)+", "", "abab"));
        assert!(test("^(a|b)$", "", "b"));
        assert!(test("^a|b$", "", "zab"));
        assert!(!test("^(a|b)$", "", "zab"));
    }

    #[test]
    fn dot_newline_and_unicode() {
        assert!(!test("1.line2", "", "line1\nline2"));
        assert!(test("line1\\nline2", "", "line1\nline2"));
        assert!(test("^$", "", ""));
        assert!(test("中文", "", "abc中文def"));
        assert!(test("^.$", "", "好"));
        assert!(test("x*", "", "abc"));
    }

    #[test]
    fn backtracking_repeat() {
        assert!(test("a*ab", "", "aaab"));
        assert!(test("(ab|a)+c", "", "aabac"));
        assert!(!test("^(ab|a)+c$", "", "aabax"));
        assert!(test(".*b", "", "abab"));
        assert!(test("a.*b.*c", "", "xxaxxbxxc"));
        assert!(!test("a.*b.*c", "", "xxaxxbxx"));
        assert!(test("^(a?)+b$", "", "aaab"));
    }
}
