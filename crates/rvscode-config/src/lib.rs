//! rvscode-config：context key（when 子句）表达式引擎。
//!
//! 移植自基线 `src/vs/platform/contextkey/common/contextkey.ts` 与 `scanner.ts`
//! （commit ad79150）。覆盖：
//! - 词法 Scanner：关键字 true/false/in/not、比较符、正则字面量、单引号串、错误 token 及偏移；
//! - 语法 Parser（含正则错误恢复路径）：`!`、`&&`、`||`、括号、`==`、`!=`、`<`、`<=`、`>`、`>=`、
//!   `in`、`not in`、`=~`；
//! - 规范化：De Morgan 取反、AND 对 OR 的分配、去重排序、`A && !A`/`A || !A` 归约；
//! - 求值：真值判断、JS 宽松相等、parseFloat 数值比较、`in`/`not in`（数组与对象）。
//!
//! 未实现：`=~` 正则求值（纯 std 无正则引擎，求值返回 `EvalError::RegexUnsupported`）。
//! 错误信息为自建摘要，不保证与基线 localize 文案逐字一致；接受/拒绝判定与序列化结果与基线一致。

use std::collections::{HashMap, HashSet};
use std::fmt;

// ---------------------------------------------------------------------------
// 基础值
// ---------------------------------------------------------------------------

/// 等式右值：基线 `ContextKeyEqualsExpr` 中一律按字符串存储与序列化。
pub type EqValue = String;

/// 比较运算（< <= > >=）的右值：数值或非数值串（非数值串求值恒 false）。
#[derive(Debug, Clone, PartialEq)]
pub enum CmpValue {
    Num(f64),
    Str(String),
}

/// 上下文取值（对应基线 IContext.getValue 的返回类型）。
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Bool(bool),
    Num(f64),
    Str(String),
    List(Vec<Value>),
    Obj(HashSet<String>),
    Undefined,
}

impl Value {
    /// JS 真值判断（`!!v`）。
    pub fn truthy(&self) -> bool {
        match self {
            Value::Bool(b) => *b,
            Value::Num(n) => *n != 0.0 && !n.is_nan(),
            Value::Str(s) => !s.is_empty(),
            Value::List(l) => !l.is_empty(),
            Value::Obj(_) => true,
            Value::Undefined => false,
        }
    }

    /// JS 宽松相等 `v == str`（右值恒为字符串）。
    pub fn loose_eq_str(&self, rhs: &str) -> bool {
        match self {
            Value::Undefined => false,
            Value::Bool(b) => {
                let n = if *b { 1.0 } else { 0.0 };
                parse_js_number(rhs).map(|x| x == n).unwrap_or(false)
            }
            Value::Num(n) => parse_js_number(rhs).map(|x| x == *n).unwrap_or(false),
            Value::Str(s) => s == rhs,
            Value::List(_) | Value::Obj(_) => false,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Value::Num(n) => Some(*n),
            Value::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
            Value::Str(s) => parse_js_number(s),
            _ => None,
        }
    }
}

fn parse_js_number(s: &str) -> Option<f64> {
    let t = s.trim();
    if t.is_empty() {
        return Some(0.0);
    }
    t.parse::<f64>().ok()
}

/// JS parseFloat 语义（宽松：取前缀数字）。
fn parse_float(s: &str) -> Option<f64> {
    let t = s.trim_start();
    let bytes = t.as_bytes();
    let mut i = 0;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        i += 1;
    }
    let mut saw_digit = false;
    while i < t.len() && t.as_bytes()[i].is_ascii_digit() {
        i += 1;
        saw_digit = true;
    }
    if i < t.len() && t.as_bytes()[i] == b'.' {
        i += 1;
        while i < t.len() && t.as_bytes()[i].is_ascii_digit() {
            i += 1;
            saw_digit = true;
        }
    }
    if !saw_digit {
        return None;
    }
    let mut end = i;
    if end < t.len() && (t.as_bytes()[end] == b'e' || t.as_bytes()[end] == b'E') {
        let mut j = end + 1;
        if j < t.len() && (t.as_bytes()[j] == b'+' || t.as_bytes()[j] == b'-') {
            j += 1;
        }
        let d0 = j;
        while j < t.len() && t.as_bytes()[j].is_ascii_digit() {
            j += 1;
        }
        if j > d0 {
            end = j;
        }
    }
    t[..end].parse::<f64>().ok()
}

fn fmt_num(n: f64) -> String {
    if n.fract() == 0.0 && n.abs() < 1e15 {
        format!("{}", n as i64)
    } else {
        format!("{}", n)
    }
}

// ---------------------------------------------------------------------------
// 表达式
// ---------------------------------------------------------------------------

pub const T_FALSE: u8 = 0;
pub const T_TRUE: u8 = 1;
pub const T_DEFINED: u8 = 2;
pub const T_NOT: u8 = 3;
pub const T_EQUALS: u8 = 4;
pub const T_NOT_EQUALS: u8 = 5;
pub const T_AND: u8 = 6;
pub const T_REGEX: u8 = 7;
pub const T_NOT_REGEX: u8 = 8;
pub const T_OR: u8 = 9;
pub const T_IN: u8 = 10;
pub const T_NOT_IN: u8 = 11;
pub const T_GREATER: u8 = 12;
pub const T_GREATER_EQUALS: u8 = 13;
pub const T_SMALLER: u8 = 14;
pub const T_SMALLER_EQUALS: u8 = 15;

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    True,
    False,
    Defined(String),
    Not(String),
    Equals(String, EqValue),
    NotEquals(String, EqValue),
    Greater(String, CmpValue),
    GreaterEquals(String, CmpValue),
    Smaller(String, CmpValue),
    SmallerEquals(String, CmpValue),
    Regex(String, String, String),
    NotRegex(Box<Expr>),
    In(String, String),
    NotIn(String, String),
    And(Vec<Expr>),
    Or(Vec<Expr>),
}

impl Expr {
    pub fn kind(&self) -> u8 {
        match self {
            Expr::False => T_FALSE,
            Expr::True => T_TRUE,
            Expr::Defined(_) => T_DEFINED,
            Expr::Not(_) => T_NOT,
            Expr::Equals(_, _) => T_EQUALS,
            Expr::NotEquals(_, _) => T_NOT_EQUALS,
            Expr::And(_) => T_AND,
            Expr::Regex(_, _, _) => T_REGEX,
            Expr::NotRegex(_) => T_NOT_REGEX,
            Expr::Or(_) => T_OR,
            Expr::In(_, _) => T_IN,
            Expr::NotIn(_, _) => T_NOT_IN,
            Expr::Greater(_, _) => T_GREATER,
            Expr::GreaterEquals(_, _) => T_GREATER_EQUALS,
            Expr::Smaller(_, _) => T_SMALLER,
            Expr::SmallerEquals(_, _) => T_SMALLER_EQUALS,
        }
    }

    fn cmp_cmpval(a: &CmpValue, b: &CmpValue) -> std::cmp::Ordering {
        match (a, b) {
            (CmpValue::Num(x), CmpValue::Num(y)) => x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal),
            (CmpValue::Str(x), CmpValue::Str(y)) => x.cmp(y),
            (CmpValue::Num(_), CmpValue::Str(_)) => std::cmp::Ordering::Greater,
            (CmpValue::Str(_), CmpValue::Num(_)) => std::cmp::Ordering::Less,
        }
    }

    /// 与基线 `cmp(a, b)` 对应的排序：先类型序，And/Or 先比元素个数再逐项比，叶节点比 (key, 值)。
    pub fn cmp(&self, other: &Expr) -> std::cmp::Ordering {
        use std::cmp::Ordering;
        let (ta, tb) = (self.kind(), other.kind());
        if ta != tb {
            return ta.cmp(&tb);
        }
        match (self, other) {
            (Expr::True, Expr::True) | (Expr::False, Expr::False) => Ordering::Equal,
            (Expr::And(a), Expr::And(b)) | (Expr::Or(a), Expr::Or(b)) => {
                let n = a.len().cmp(&b.len());
                if n != Ordering::Equal {
                    return n;
                }
                for (x, y) in a.iter().zip(b.iter()) {
                    let r = x.cmp(y);
                    if r != Ordering::Equal {
                        return r;
                    }
                    if !x.eq_expr(y) {
                        // 排序等价但结构不等价（极少见）：按序列化串兜底
                        return x.serialize().cmp(&y.serialize());
                    }
                }
                Ordering::Equal
            }
            (Expr::Defined(a), Expr::Defined(b)) | (Expr::Not(a), Expr::Not(b)) => a.cmp(b),
            (Expr::Equals(ka, va), Expr::Equals(kb, vb)) | (Expr::NotEquals(ka, va), Expr::NotEquals(kb, vb)) => {
                ka.cmp(kb).then(va.cmp(vb))
            }
            (Expr::Greater(ka, va), Expr::Greater(kb, vb))
            | (Expr::GreaterEquals(ka, va), Expr::GreaterEquals(kb, vb))
            | (Expr::Smaller(ka, va), Expr::Smaller(kb, vb))
            | (Expr::SmallerEquals(ka, va), Expr::SmallerEquals(kb, vb)) => {
                ka.cmp(kb).then_with(|| Self::cmp_cmpval(va, vb))
            }
            (Expr::Regex(ka, sa, fa), Expr::Regex(kb, sb, fb)) => ka
                .cmp(kb)
                .then_with(|| sa.cmp(sb))
                .then_with(|| fa.cmp(fb)),
            (Expr::NotRegex(a), Expr::NotRegex(b)) => a.cmp(b),
            (Expr::In(ka, va), Expr::In(kb, vb)) | (Expr::NotIn(ka, va), Expr::NotIn(kb, vb)) => {
                ka.cmp(kb).then(va.cmp(vb))
            }
            _ => Ordering::Equal,
        }
    }

    /// 结构相等（与基线 `equals` 一致：类型相同且字段逐项相等）。
    pub fn eq_expr(&self, other: &Expr) -> bool {
        self.kind() == other.kind() && self == other
    }

    pub fn serialize(&self) -> String {
        match self {
            Expr::True => "true".into(),
            Expr::False => "false".into(),
            Expr::Defined(k) => k.clone(),
            Expr::Not(k) => format!("!{}", k),
            Expr::Equals(k, v) => format!("{} == '{}'", k, v),
            Expr::NotEquals(k, v) => format!("{} != '{}'", k, v),
            Expr::Greater(k, v) => format!("{} > {}", k, fmt_cmpval(v)),
            Expr::GreaterEquals(k, v) => format!("{} >= {}", k, fmt_cmpval(v)),
            Expr::Smaller(k, v) => format!("{} < {}", k, fmt_cmpval(v)),
            Expr::SmallerEquals(k, v) => format!("{} <= {}", k, fmt_cmpval(v)),
            Expr::Regex(k, src, flags) => format!("{} =~ /{}/{}", k, src, flags),
            Expr::NotRegex(inner) => format!("!({})", inner.serialize()),
            Expr::In(k, vk) => format!("{} in '{}'", k, vk),
            Expr::NotIn(k, vk) => format!("{} not in '{}'", k, vk),
            Expr::And(v) => v.iter().map(|e| e.serialize()).collect::<Vec<_>>().join(" && "),
            Expr::Or(v) => v.iter().map(|e| e.serialize()).collect::<Vec<_>>().join(" || "),
        }
    }

    /// 取反并规范化（对应基线各节点的 negate()）。
    pub fn negate(&self) -> Expr {
        match self {
            Expr::True => Expr::False,
            Expr::False => Expr::True,
            Expr::Defined(k) => Expr::Not(k.clone()),
            Expr::Not(k) => Expr::Defined(k.clone()),
            Expr::Equals(k, v) => Expr::NotEquals(k.clone(), v.clone()),
            Expr::NotEquals(k, v) => Expr::Equals(k.clone(), v.clone()),
            Expr::Greater(k, v) => Expr::SmallerEquals(k.clone(), v.clone()),
            Expr::GreaterEquals(k, v) => Expr::Smaller(k.clone(), v.clone()),
            Expr::Smaller(k, v) => Expr::GreaterEquals(k.clone(), v.clone()),
            Expr::SmallerEquals(k, v) => Expr::Greater(k.clone(), v.clone()),
            Expr::Regex(_, _, _) => Expr::NotRegex(Box::new(self.clone())),
            Expr::NotRegex(inner) => (**inner).clone(),
            Expr::In(k, vk) => Expr::NotIn(k.clone(), vk.clone()),
            Expr::NotIn(k, vk) => Expr::In(k.clone(), vk.clone()),
            Expr::And(v) => or_vec(v.iter().map(|e| e.negate()).collect()),
            Expr::Or(v) => and_vec(v.iter().map(|e| e.negate()).collect()),
        }
    }
}

fn fmt_cmpval(v: &CmpValue) -> String {
    match v {
        CmpValue::Num(n) => fmt_num(*n),
        CmpValue::Str(s) => s.clone(),
    }
}

// ---------------------------------------------------------------------------
// 规范化（移植 ContextKeyAndExpr / ContextKeyOrExpr 的 _normalizeArr）
// ---------------------------------------------------------------------------

/// 对应 `ContextKeyExpr.and(...)`（extraRedundantCheck = true）。
pub fn and_vec(items: Vec<Expr>) -> Expr {
    let mut expr: Vec<Expr> = Vec::new();
    let mut has_true = false;
    for e in items {
        match e {
            Expr::True => {
                has_true = true;
                continue;
            }
            Expr::False => return Expr::False,
            Expr::And(v) => expr.extend(v),
            other => expr.push(other),
        }
    }
    if expr.is_empty() {
        return if has_true { Expr::True } else { Expr::True };
    }
    if expr.len() == 1 {
        return expr.pop().unwrap();
    }
    expr.sort_by(|a, b| a.cmp(b));
    dedup(&mut expr);
    if expr.len() == 1 {
        return expr.pop().unwrap();
    }
    // 分配 OR：不支持括号，笛卡尔展开
    while expr.len() > 1 {
        let or_index = expr.iter().rposition(|e| matches!(e, Expr::Or(_)));
        let Some(or_index) = or_index else { break };
        let last = match expr.remove(or_index) {
            Expr::Or(v) => v,
            _ => unreachable!(),
        };
        let second = expr.pop().unwrap();
        let is_finished = expr.is_empty();
        let distributed: Vec<Expr> = last
            .into_iter()
            .map(|el| and_vec(vec![el, second.clone()]))
            .collect();
        let result = if is_finished {
            // 最后一轮：结果直接展开为 OR 元素的 AND 列表
            or_normalize(distributed, false)
        } else {
            or_normalize(distributed, true)
        };
        match result {
            Expr::False => return Expr::False,
            Expr::True => {}
            other => expr.push(other),
        }
        expr.sort_by(|a, b| a.cmp(b));
        dedup(&mut expr);
        if expr.len() == 1 {
            return expr.pop().unwrap();
        }
    }
    if expr.len() == 1 {
        return expr.pop().unwrap();
    }
    // 分配后若残留嵌套 AND，摊平
    if expr.iter().any(|e| matches!(e, Expr::And(_))) {
        let mut terms: Vec<Expr> = Vec::new();
        for e in expr.into_iter() {
            match e {
                Expr::And(v) => terms.extend(v),
                o => terms.push(o),
            }
        }
        terms.sort_by(|a, b| a.cmp(b));
        dedup(&mut terms);
        expr = terms;
    }
    // A && !A → false
    for i in 0..expr.len() {
        for j in (i + 1)..expr.len() {
            if expr[i].negate().eq_expr(&expr[j]) {
                return Expr::False;
            }
        }
    }
    if expr.len() == 1 {
        return expr.pop().unwrap();
    }
    Expr::And(expr)
}

fn or_normalize(items: Vec<Expr>, check_redundant: bool) -> Expr {
    let mut expr: Vec<Expr> = Vec::new();
    let mut has_false = false;
    for e in items {
        match e {
            Expr::False => {
                has_false = true;
                continue;
            }
            Expr::True => return Expr::True,
            Expr::Or(v) => expr.extend(v),
            other => expr.push(other),
        }
    }
    if expr.is_empty() {
        return if has_false { Expr::False } else { Expr::False };
    }
    if expr.len() == 1 {
        return expr.pop().unwrap();
    }
    expr.sort_by(|a, b| a.cmp(b));
    dedup(&mut expr);
    if expr.len() == 1 {
        return expr.pop().unwrap();
    }
    if check_redundant {
        for i in 0..expr.len() {
            for j in (i + 1)..expr.len() {
                if expr[i].negate().eq_expr(&expr[j]) {
                    return Expr::True;
                }
            }
        }
    }
    Expr::Or(expr)
}

/// 对应 `ContextKeyExpr.or(...)`（extraRedundantCheck = true）。
pub fn or_vec(items: Vec<Expr>) -> Expr {
    or_normalize(items, true)
}

fn dedup(expr: &mut Vec<Expr>) {
    let mut i = 1;
    while i < expr.len() {
        if expr[i - 1].eq_expr(&expr[i]) {
            expr.remove(i);
        } else {
            i += 1;
        }
    }
}

// ---------------------------------------------------------------------------
// 词法（移植 scanner.ts）
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    LParen(usize),
    RParen(usize),
    Neg(usize),
    Eq(usize, bool),
    NotEq(usize, bool),
    Lt(usize),
    LtEq(usize),
    Gt(usize),
    GtEq(usize),
    RegexOp(usize),
    RegexStr(usize, String),
    True(usize),
    False(usize),
    In(usize),
    Not(usize),
    And(usize),
    Or(usize),
    Str(usize, String),
    QuotedStr(usize, String),
    Error(usize, String),
    Eof(usize),
}

impl Token {
    pub fn offset(&self) -> usize {
        match self {
            Token::LParen(o) | Token::RParen(o) | Token::Neg(o) | Token::Eq(o, _) | Token::NotEq(o, _)
            | Token::Lt(o) | Token::LtEq(o) | Token::Gt(o) | Token::GtEq(o) | Token::RegexOp(o)
            | Token::RegexStr(o, _) | Token::True(o) | Token::False(o) | Token::In(o) | Token::Not(o)
            | Token::And(o) | Token::Or(o) | Token::Str(o, _) | Token::QuotedStr(o, _)
            | Token::Error(o, _) | Token::Eof(o) => *o,
        }
    }

    pub fn lexeme(&self) -> String {
        match self {
            Token::LParen(_) => "(".into(),
            Token::RParen(_) => ")".into(),
            Token::Neg(_) => "!".into(),
            Token::Eq(_, triple) => if *triple { "===".into() } else { "==".into() },
            Token::NotEq(_, triple) => if *triple { "!==".into() } else { "!=".into() },
            Token::Lt(_) => "<".into(),
            Token::LtEq(_) => "<=".into(),
            Token::Gt(_) => ">".into(),
            Token::GtEq(_) => ">=".into(),
            Token::RegexOp(_) => "=~".into(),
            Token::RegexStr(_, s) | Token::Str(_, s) | Token::QuotedStr(_, s) | Token::Error(_, s) => s.clone(),
            Token::True(_) => "true".into(),
            Token::False(_) => "false".into(),
            Token::In(_) => "in".into(),
            Token::Not(_) => "not".into(),
            Token::And(_) => "&&".into(),
            Token::Or(_) => "||".into(),
            Token::Eof(_) => "EOF".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LexError {
    pub offset: usize,
    pub lexeme: String,
    pub hint: Option<String>,
}

fn is_string_char(c: char) -> bool {
    if c.is_alphanumeric() {
        return true;
    }
    if c.is_alphabetic() {
        return true;
    }
    matches!(
        c,
        '_' | '<' | '>' | '-' | '.' | '/' | '\\' | ':' | '*' | '?' | '+' | '[' | ']' | '^' | ','
            | '#' | '@' | ';' | '"' | '%' | '$'
    )
}

fn is_ws(c: char) -> bool {
    matches!(c, ' ' | '\r' | '\t' | '\n' | '\u{00A0}')
}

struct Scanner {
    input: Vec<char>,
    current: usize,
    tokens: Vec<Token>,
    errors: Vec<LexError>,
}

impl Scanner {
    fn scan(src: &str) -> (Vec<Token>, Vec<LexError>) {
        let mut s = Scanner { input: src.chars().collect(), current: 0, tokens: Vec::new(), errors: Vec::new() };
        while s.current < s.input.len() {
            let start = s.current;
            let ch = s.input[s.current];
            s.current += 1;
            match ch {
                '(' => s.tokens.push(Token::LParen(start)),
                ')' => s.tokens.push(Token::RParen(start)),
                '!' => {
                    if s.peek_is('=') {
                        s.current += 1;
                        let triple = s.peek_is('=');
                        if triple {
                            s.current += 1;
                        }
                        s.tokens.push(Token::NotEq(start, triple));
                    } else {
                        s.tokens.push(Token::Neg(start));
                    }
                }
                '\'' => s.quoted_string(start),
                '/' => s.regex(start),
                '=' => {
                    if s.peek_is('=') {
                        s.current += 1;
                        let triple = s.peek_is('=');
                        if triple {
                            s.current += 1;
                        }
                        s.tokens.push(Token::Eq(start, triple));
                    } else if s.peek_is('~') {
                        s.current += 1;
                        s.tokens.push(Token::RegexOp(start));
                    } else {
                        s.error(start, "Did you mean == or =~?");
                    }
                }
                '<' => {
                    if s.peek_is('=') {
                        s.current += 1;
                        s.tokens.push(Token::LtEq(start));
                    } else {
                        s.tokens.push(Token::Lt(start));
                    }
                }
                '>' => {
                    if s.peek_is('=') {
                        s.current += 1;
                        s.tokens.push(Token::GtEq(start));
                    } else {
                        s.tokens.push(Token::Gt(start));
                    }
                }
                '&' => {
                    if s.peek_is('&') {
                        s.current += 1;
                        s.tokens.push(Token::And(start));
                    } else {
                        s.error(start, "Did you mean &&?");
                    }
                }
                '|' => {
                    if s.peek_is('|') {
                        s.current += 1;
                        s.tokens.push(Token::Or(start));
                    } else {
                        s.error(start, "Did you mean ||?");
                    }
                }
                c if is_ws(c) => {}
                _ => {
                    s.current = start;
                    s.string_token(start);
                }
            }
        }
        s.tokens.push(Token::Eof(s.input.len()));
        (s.tokens, s.errors)
    }

    fn peek_is(&self, c: char) -> bool {
        self.current < self.input.len() && self.input[self.current] == c
    }

    fn lexeme_of(&self, start: usize, end: usize) -> String {
        self.input[start..end.min(self.input.len())].iter().collect()
    }

    fn error(&mut self, start: usize, hint: &str) {
        let lexeme = self.lexeme_of(start, self.current);
        self.errors.push(LexError { offset: start, lexeme: lexeme.clone(), hint: Some(hint.to_string()) });
        self.tokens.push(Token::Error(start, lexeme));
    }

    fn string_token(&mut self, start: usize) {
        let mut i = start;
        while i < self.input.len() && is_string_char(self.input[i]) {
            i += 1;
        }
        if i == start {
            // 不可识别字符：按单字符错误处理
            self.current = start + 1;
            self.error(start, "Unexpected character");
            return;
        }
        self.current = i;
        let lex = self.lexeme_of(start, i);
        let tok = match lex.as_str() {
            "true" => Token::True(start),
            "false" => Token::False(start),
            "in" => Token::In(start),
            "not" => Token::Not(start),
            _ => Token::Str(start, lex),
        };
        self.tokens.push(tok);
    }

    fn quoted_string(&mut self, start: usize) {
        while self.current < self.input.len() && self.input[self.current] != '\'' {
            self.current += 1;
        }
        if self.current >= self.input.len() {
            self.error(start, "Did you forget to open or close the quote?");
            return;
        }
        let inner = self.lexeme_of(start + 1, self.current);
        self.current += 1; // 关引号
        self.tokens.push(Token::QuotedStr(start + 1, inner));
    }

    fn regex(&mut self, start: usize) {
        let mut p = self.current;
        let mut in_escape = false;
        let mut in_class = false;
        loop {
            if p >= self.input.len() {
                self.current = p;
                self.error(start, "Did you forget to escape the '/' (slash) character? Put two backslashes before it to escape, e.g., '\\\\/'.");
                return;
            }
            let ch = self.input[p];
            if in_escape {
                in_escape = false;
            } else if ch == '/' && !in_class {
                p += 1;
                break;
            } else if ch == '[' {
                in_class = true;
            } else if ch == '\\' {
                in_escape = true;
            } else if ch == ']' {
                in_class = false;
            }
            p += 1;
        }
        while p < self.input.len() && matches!(self.input[p], 'i' | 'g' | 's' | 'm' | 'y' | 'u') {
            p += 1;
        }
        self.current = p;
        let lex = self.lexeme_of(start, p);
        self.tokens.push(Token::RegexStr(start, lex));
    }
}

/// 供基线 scanner 向量测试使用的词法摘要（对应基线 `tokenTypeToStr` 口径）。
#[derive(Debug, Clone, PartialEq)]
pub struct ScannedToken {
    pub kind: String,
    pub offset: usize,
    pub lexeme: String,
}

/// 对输入做词法扫描并返回与基线 Scanner.scan() 同型的摘要（含 ErrorToken 与 EOF）。
pub fn scan_summary(src: &str) -> Vec<ScannedToken> {
    let (tokens, _) = Scanner::scan(src);
    tokens
        .into_iter()
        .map(|t| {
            let kind = match &t {
                Token::LParen(_) => "(",
                Token::RParen(_) => ")",
                Token::Neg(_) => "!",
                Token::Eq(_, triple) => if *triple { "===" } else { "==" },
                Token::NotEq(_, triple) => if *triple { "!==" } else { "!=" },
                Token::Lt(_) => "<",
                Token::LtEq(_) => "<=",
                Token::Gt(_) => ">",
                Token::GtEq(_) => ">=",
                Token::RegexOp(_) => "=~",
                Token::RegexStr(_, _) => "RegexStr",
                Token::True(_) => "true",
                Token::False(_) => "false",
                Token::In(_) => "in",
                Token::Not(_) => "not",
                Token::And(_) => "&&",
                Token::Or(_) => "||",
                Token::Str(_, _) => "Str",
                Token::QuotedStr(_, _) => "QuotedStr",
                Token::Error(_, _) => "ErrorToken",
                Token::Eof(_) => "EOF",
            };
            let lexeme = match &t {
                Token::RegexStr(_, s) | Token::Str(_, s) | Token::QuotedStr(_, s) | Token::Error(_, s) => s.clone(),
                _ => String::new(),
            };
            ScannedToken { kind: kind.to_string(), offset: t.offset(), lexeme }
        })
        .collect()
}

// ---------------------------------------------------------------------------
// 语法（移植 contextkey.ts Parser，默认 regexParsingWithErrorRecovery = true）
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct ParseError {
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}
impl std::error::Error for ParseError {}

pub fn parse(src: &str) -> Result<Expr, ParseError> {
    if src.is_empty() {
        return Err(ParseError { message: "Empty context key expression".into() });
    }
    let (tokens, _lex_errors) = Scanner::scan(src);
    let mut p = Parser { tokens, cur: 0 };
    let e = p.expr()?;
    if !p.is_at_end() {
        let t = p.peek();
        return Err(ParseError {
            message: format!("Unexpected token '{}' at offset {}", t.lexeme(), t.offset()),
        });
    }
    Ok(e)
}

struct Parser {
    tokens: Vec<Token>,
    cur: usize,
}

impl Parser {
    fn peek(&self) -> &Token {
        &self.tokens[self.cur.min(self.tokens.len() - 1)]
    }
    fn prev(&self) -> &Token {
        &self.tokens[self.cur - 1]
    }
    fn is_at_end(&self) -> bool {
        matches!(self.peek(), Token::Eof(_))
    }
    fn advance(&mut self) -> Token {
        if !self.is_at_end() {
            self.cur += 1;
        }
        self.tokens[self.cur - 1].clone()
    }
    fn check(&self, pred: impl Fn(&Token) -> bool) -> bool {
        pred(self.peek()) && !self.is_at_end()
    }
    fn match_one(&mut self, pred: impl Fn(&Token) -> bool) -> bool {
        if self.check(&pred) {
            self.advance();
            true
        } else {
            false
        }
    }
    fn err<T>(&self, msg: &str) -> Result<T, ParseError> {
        let t = self.peek();
        Err(ParseError { message: format!("{}; unexpected '{}' at offset {}", msg, t.lexeme(), t.offset()) })
    }

    fn expr(&mut self) -> Result<Expr, ParseError> {
        self.or()
    }

    fn or(&mut self) -> Result<Expr, ParseError> {
        let mut items = vec![self.and()?];
        while self.match_one(|t| matches!(t, Token::Or(_))) {
            items.push(self.and()?);
        }
        if items.len() == 1 {
            Ok(items.pop().unwrap())
        } else {
            Ok(or_vec(items))
        }
    }

    fn and(&mut self) -> Result<Expr, ParseError> {
        let mut items = vec![self.term()?];
        while self.match_one(|t| matches!(t, Token::And(_))) {
            items.push(self.term()?);
        }
        if items.len() == 1 {
            Ok(items.pop().unwrap())
        } else {
            Ok(and_vec(items))
        }
    }

    fn term(&mut self) -> Result<Expr, ParseError> {
        if self.match_one(|t| matches!(t, Token::Neg(_))) {
            return match self.peek().clone() {
                Token::True(_) => {
                    self.advance();
                    Ok(Expr::False)
                }
                Token::False(_) => {
                    self.advance();
                    Ok(Expr::True)
                }
                Token::LParen(_) => {
                    self.advance();
                    let e = self.expr()?;
                    if !self.match_one(|t| matches!(t, Token::RParen(_))) {
                        return self.err("Expected closing parenthesis ')'");
                    }
                    Ok(e.negate())
                }
                Token::Str(_, k) => {
                    self.advance();
                    Ok(Expr::Not(k))
                }
                _ => self.err("Expected KEY | true | false | '(' expression ')'"),
            };
        }
        self.primary()
    }

    fn primary(&mut self) -> Result<Expr, ParseError> {
        match self.peek().clone() {
            Token::True(_) => {
                self.advance();
                Ok(Expr::True)
            }
            Token::False(_) => {
                self.advance();
                Ok(Expr::False)
            }
            Token::LParen(_) => {
                self.advance();
                let e = self.expr()?;
                if !self.match_one(|t| matches!(t, Token::RParen(_))) {
                    return self.err("Expected closing parenthesis ')'");
                }
                Ok(e)
            }
            Token::Str(_, key) => {
                self.advance();
                // =~
                if self.match_one(|t| matches!(t, Token::RegexOp(_))) {
                    return self.parse_regex_after_op(&key);
                }
                // not in
                if self.match_one(|t| matches!(t, Token::Not(_))) {
                    if !self.match_one(|t| matches!(t, Token::In(_))) {
                        return self.err("Expected 'in' after 'not'");
                    }
                    let right = self.value();
                    return Ok(Expr::NotIn(key, right));
                }
                match self.peek().clone() {
                    Token::Eq(_, _) => {
                        self.advance();
                        let right = self.value();
                        let quoted = matches!(self.prev(), Token::QuotedStr(_, _));
                        if !quoted {
                            match right.as_str() {
                                "true" => return Ok(Expr::Defined(key)),
                                "false" => return Ok(Expr::Not(key)),
                                _ => {}
                            }
                        }
                        Ok(Expr::Equals(key, right))
                    }
                    Token::NotEq(_, _) => {
                        self.advance();
                        let right = self.value();
                        let quoted = matches!(self.prev(), Token::QuotedStr(_, _));
                        if !quoted {
                            match right.as_str() {
                                "true" => return Ok(Expr::Not(key)),
                                "false" => return Ok(Expr::Defined(key)),
                                _ => {}
                            }
                        }
                        Ok(Expr::NotEquals(key, right))
                    }
                    Token::Lt(_) => {
                        self.advance();
                        Ok(Expr::Smaller(key, self.cmp_value()))
                    }
                    Token::LtEq(_) => {
                        self.advance();
                        Ok(Expr::SmallerEquals(key, self.cmp_value()))
                    }
                    Token::Gt(_) => {
                        self.advance();
                        Ok(Expr::Greater(key, self.cmp_value()))
                    }
                    Token::GtEq(_) => {
                        self.advance();
                        Ok(Expr::GreaterEquals(key, self.cmp_value()))
                    }
                    Token::In(_) => {
                        self.advance();
                        let right = self.value();
                        Ok(Expr::In(key, right))
                    }
                    _ => Ok(Expr::Defined(key)),
                }
            }
            Token::Eof(_) => self.err("Unexpected end of expression"),
            _ => self.err("Expected true | false | KEY | expression"),
        }
    }

    /// 基线 `_value()`：返回字符串；非值 token 不消费并返回空串。
    fn value(&mut self) -> String {
        match self.peek().clone() {
            Token::Str(_, s) | Token::QuotedStr(_, s) => {
                self.advance();
                s
            }
            Token::True(_) => {
                self.advance();
                "true".into()
            }
            Token::False(_) => {
                self.advance();
                "false".into()
            }
            Token::In(_) => {
                self.advance();
                "in".into()
            }
            _ => String::new(),
        }
    }

    /// 基线 `withFloatOrStr` + `_value()`。
    fn cmp_value(&mut self) -> CmpValue {
        let v = self.value();
        match parse_float(&v) {
            Some(n) => CmpValue::Num(n),
            None => CmpValue::Str(v),
        }
    }

    /// `=~` 之后的正则解析（恢复模式，与基线默认配置一致）。
    fn parse_regex_after_op(&mut self, key: &str) -> Result<Expr, ParseError> {
        match self.peek().clone() {
            Token::RegexStr(_, lex) | Token::Error(_, lex) => {
                self.advance();
                let mut recon = vec![lex.clone()];
                let mut balance: i32 = lex.matches('(').count() as i32 - lex.matches(')').count() as i32;
                loop {
                    if self.is_at_end()
                        || matches!(self.peek(), Token::And(_) | Token::Or(_))
                    {
                        break;
                    }
                    let mut next_balance = balance;
                    match self.peek() {
                        Token::LParen(_) => next_balance += 1,
                        Token::RParen(_) => next_balance -= 1,
                        Token::RegexStr(_, s) | Token::QuotedStr(_, s) | Token::Str(_, s) => {
                            next_balance += s.matches('(').count() as i32 - s.matches(')').count() as i32;
                        }
                        _ => {}
                    }
                    if next_balance < 0 {
                        break;
                    }
                    balance = next_balance;
                    let t = self.advance();
                    recon.push(t.lexeme());
                }
                let lexeme: String = recon.concat();
                self.build_regex(key, &lexeme)
            }
            Token::QuotedStr(_, value) => {
                self.advance();
                let start = value.find('/');
                let end = value.rfind('/');
                match (start, end) {
                    (Some(s), Some(e)) if s != e => {
                        let source = value[s + 1..e].to_string();
                        let flags = if value[e + 1..].starts_with('i') { "i".to_string() } else { String::new() };
                        Ok(Expr::Regex(key.to_string(), escape_source(&source), flags))
                    }
                    _ => self.err("Expected REGEX"),
                }
            }
            _ => self.err("Expected REGEX"),
        }
    }

    fn build_regex(&self, key: &str, lexeme: &str) -> Result<Expr, ParseError> {
        let Some(closing) = lexeme.rfind('/') else {
            return Err(ParseError { message: "invalid regex".into() });
        };
        if closing == 0 {
            return Err(ParseError { message: "invalid regex".into() });
        }
        let source = &lexeme[1..closing];
        let raw_flags = if closing + 1 >= lexeme.len() { "" } else { &lexeme[closing + 1..] };
        let flags: String = raw_flags.chars().filter(|c| !matches!(c, 'g' | 'y')).collect();
        Ok(Expr::Regex(key.to_string(), escape_source(source), flags))
    }
}

/// 模拟 JS `RegExp.source`：未转义的 `/` 输出为 `\/`，已有转义序列原样保留。
fn escape_source(src: &str) -> String {
    let mut out = String::with_capacity(src.len() + 4);
    let mut chars = src.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            out.push('\\');
            if let Some(n) = chars.next() {
                out.push(n);
            }
        } else if c == '/' {
            out.push_str("\\/");
        } else {
            out.push(c);
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 求值
// ---------------------------------------------------------------------------

pub type Context = HashMap<String, Value>;

#[derive(Debug, Clone, PartialEq)]
pub enum EvalError {
    RegexUnsupported,
}

impl fmt::Display for EvalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EvalError::RegexUnsupported => write!(f, "regex evaluation not implemented (no regex engine in std)"),
        }
    }
}

pub fn eval(e: &Expr, ctx: &Context) -> Result<bool, EvalError> {
    match e {
        Expr::True => Ok(true),
        Expr::False => Ok(false),
        Expr::Defined(k) => Ok(ctx.get(k).map(|v| v.truthy()).unwrap_or(false)),
        Expr::Not(k) => Ok(!ctx.get(k).map(|v| v.truthy()).unwrap_or(false)),
        Expr::Equals(k, v) => Ok(ctx.get(k).map(|x| x.loose_eq_str(v)).unwrap_or(false)),
        Expr::NotEquals(k, v) => Ok(!ctx.get(k).map(|x| x.loose_eq_str(v)).unwrap_or(false)),
        Expr::Greater(k, v) => Ok(cmp_eval(ctx, k, v, |a, b| a > b)),
        Expr::GreaterEquals(k, v) => Ok(cmp_eval(ctx, k, v, |a, b| a >= b)),
        Expr::Smaller(k, v) => Ok(cmp_eval(ctx, k, v, |a, b| a < b)),
        Expr::SmallerEquals(k, v) => Ok(cmp_eval(ctx, k, v, |a, b| a <= b)),
        Expr::Regex(_, _, _) | Expr::NotRegex(_) => Err(EvalError::RegexUnsupported),
        Expr::In(k, vk) => Ok(eval_in(ctx, k, vk)),
        Expr::NotIn(k, vk) => Ok(!eval_in(ctx, k, vk)),
        Expr::And(v) => {
            for x in v {
                if !eval(x, ctx)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        Expr::Or(v) => {
            for x in v {
                if eval(x, ctx)? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
    }
}

fn cmp_eval(ctx: &Context, key: &str, rhs: &CmpValue, f: impl Fn(f64, f64) -> bool) -> bool {
    let CmpValue::Num(r) = rhs else { return false };
    let Some(l) = ctx.get(key).and_then(|v| v.as_f64()) else { return false };
    f(l, *r)
}

fn eval_in(ctx: &Context, key: &str, value_key: &str) -> bool {
    let item = ctx.get(key);
    match ctx.get(value_key) {
        Some(Value::List(list)) => match item {
            Some(it) => list.iter().any(|x| loose_eq_value(x, it)),
            None => list.iter().any(|x| matches!(x, Value::Undefined)),
        },
        Some(Value::Obj(set)) => match item {
            Some(Value::Str(s)) => set.contains(s),
            _ => false,
        },
        _ => false,
    }
}

fn loose_eq_value(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Num(x), Value::Num(y)) => x == y,
        (Value::Str(x), Value::Str(y)) => x == y,
        (Value::Num(x), Value::Str(y)) => parse_js_number(y).map(|n| n == *x).unwrap_or(false),
        (Value::Str(x), Value::Num(y)) => parse_js_number(x).map(|n| n == *y).unwrap_or(false),
        (Value::Bool(x), Value::Num(y)) | (Value::Num(y), Value::Bool(x)) => (if *x { 1.0 } else { 0.0 }) == *y,
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// 测试
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn b64decode(s: &str) -> String {
        let mut out = Vec::new();
        let mut buf = 0u32;
        let mut bits = 0u32;
        for c in s.bytes() {
            if c == b'=' || c == b'\n' || c == b'\r' {
                continue;
            }
            let v = match c {
                b'A'..=b'Z' => c - b'A',
                b'a'..=b'z' => c - b'a' + 26,
                b'0'..=b'9' => c - b'0' + 52,
                b'+' => 62,
                b'/' => 63,
                _ => continue,
            } as u32;
            buf = (buf << 6) | v;
            bits += 6;
            if bits >= 8 {
                bits -= 8;
                out.push(((buf >> bits) & 0xff) as u8);
            }
        }
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn baseline_parser_vectors() {
        let raw = include_str!("../testdata/baseline_parser_vectors.tsv");
        let mut ok = 0;
        let mut err = 0;
        let mut failures = Vec::new();
        for line in raw.lines().skip(1) {
            if line.trim().is_empty() {
                continue;
            }
            let cols: Vec<&str> = line.split('\t').collect();
            let kind = cols[0];
            let input = b64decode(cols[1]);
            let expected = b64decode(cols[2]);
            match kind {
                "ok" => {
                    ok += 1;
                    match parse(&input) {
                        Ok(e) => {
                            let got = e.serialize();
                            if got != expected && !expected.starts_with("Lexing") && !expected.starts_with("Parsing") {
                                failures.push(format!("input {:?}\n  expected {:?}\n  got      {:?}", input, expected, got));
                            } else if got != expected {
                                failures.push(format!("input {:?}\n  expected {:?}\n  got      {:?}", input, expected, got));
                            }
                        }
                        Err(e) => failures.push(format!("input {:?} parse failed: {}", input, e)),
                    }
                }
                _ => {
                    err += 1;
                    if parse(&input).is_ok() {
                        failures.push(format!("input {:?} expected error, got {:?}", input, parse(&input).ok().map(|e| e.serialize())));
                    }
                }
            }
        }
        assert!(failures.is_empty(), "baseline parser vectors failed ({}/{}):\n{}", failures.len(), ok + err, failures.join("\n"));
        assert_eq!((ok, err), (24, 9), "vector count");
    }

    fn ctx(pairs: &[(&str, Value)]) -> Context {
        pairs.iter().map(|(k, v)| (k.to_string(), v.clone())).collect()
    }

    fn ev(expr: &str, c: &Context) -> bool {
        eval(&parse(expr).expect(expr), c).expect(expr)
    }

    #[test]
    fn eval_batch_from_baseline() {
        let c = ctx(&[
            ("a", Value::Bool(true)),
            ("b", Value::Bool(false)),
            ("c", Value::Str("5".into())),
            ("d", Value::Str("d".into())),
        ]);
        // 基线 testBatch：每个值验证 expr、==true、!=true、==false、!=false、==5、!=5、!expr
        fn batch(expr: &str, truthy: bool, equals5: bool, c: &Context) {
            assert_eq!(ev(expr, c), truthy, "{}", expr);
            assert_eq!(ev(&format!("{} == true", expr), c), truthy);
            assert_eq!(ev(&format!("{} != true", expr), c), !truthy);
            assert_eq!(ev(&format!("{} == false", expr), c), !truthy);
            assert_eq!(ev(&format!("{} != false", expr), c), truthy);
            assert_eq!(ev(&format!("{} == 5", expr), c), equals5);
            assert_eq!(ev(&format!("{} != 5", expr), c), !equals5);
            assert_eq!(ev(&format!("!{}", expr), c), !truthy);
        }
        batch("a", true, false, &c);
        batch("b", false, false, &c);
        batch("c", true, true, &c);
        batch("d", true, false, &c);
        batch("z", false, false, &c);
        assert!(ev("true", &c));
        assert!(!ev("false", &c));
        assert!(ev("a && !b", &c));
        assert!(!ev("a && b", &c));
        assert!(ev("a && !b && c == 5", &c));
        assert!(ev("b && a || a", &c));
        assert!(!ev("b || b", &c));
    }

    #[test]
    fn numeric_comparisons_from_baseline() {
        assert!(!ev("a > 1", &ctx(&[])));
        assert!(!ev("a > 1", &ctx(&[("a", Value::Num(1.0))])));
        assert!(ev("a > 1", &ctx(&[("a", Value::Num(2.0))])));
        assert!(ev("a > 1", &ctx(&[("a", Value::Str("2".into()))])));
        assert!(!ev("a > 1", &ctx(&[("a", Value::Str("a".into()))])));
        assert!(!ev("a > 10", &ctx(&[("a", Value::Num(2.0))])));
        assert!(ev("a > 10", &ctx(&[("a", Value::Str("11".into()))])));
        assert!(!ev("a > 1.1", &ctx(&[("a", Value::Str("1.1".into()))])));
        assert!(ev("a > 1.1", &ctx(&[("a", Value::Str("2".into()))])));
        assert!(!ev("a > b", &ctx(&[("a", Value::Str("c".into()))])));
        assert!(!ev("a > b", &ctx(&[("a", Value::Num(1000.0))])));
        assert!(!ev("a >= 2", &ctx(&[("a", Value::Str("1".into()))])));
        assert!(ev("a >= 2", &ctx(&[("a", Value::Str("2".into()))])));
        assert!(ev("a < 2", &ctx(&[("a", Value::Str("1".into()))])));
        assert!(!ev("a <= 2", &ctx(&[("a", Value::Str("3".into()))])));
    }

    #[test]
    fn in_operators_from_baseline() {
        let list = Value::List(vec![Value::Num(3.0), Value::Num(2.0), Value::Num(1.0)]);
        let c = ctx(&[("a", Value::Num(3.0)), ("b", list.clone())]);
        assert!(ev("a in b", &c));
        assert!(!ev("a not in b", &c));
        let no = ctx(&[("a", Value::Num(3.0))]);
        assert!(!ev("a in b", &no));
        assert!(ev("a not in b", &no));
        let obj = ctx(&[("a", Value::Str("x".into())), ("b", Value::Obj(["x".into()].into_iter().collect()))]);
        assert!(ev("a in b", &obj));
        assert!(!ev("a not in b", &obj));
        let proto = ctx(&[("a", Value::Str("prototype".into())), ("b", Value::Obj(HashSet::new()))]);
        assert!(!ev("a in b", &proto));
        assert_eq!(parse("a in b").unwrap().serialize(), "a in 'b'");
    }

    #[test]
    fn negation_from_baseline() {
        fn neg(expr: &str) -> String {
            parse(expr).unwrap().negate().serialize()
        }
        assert_eq!(neg("true"), "false");
        assert_eq!(neg("false"), "true");
        assert_eq!(neg("a"), "!a");
        assert_eq!(neg("a > 1"), "a <= 1");
        assert_eq!(neg("a >= 1"), "a < 1");
        assert_eq!(neg("a && b || c"), "!a && !c || !b && !c");
    }

    #[test]
    fn strict_deserialize_rejects_bad_regex_and_syntax() {
        assert!(parse("a &&").is_err());
        assert!(parse("(a").is_err());
        assert!(parse("a =~ x").is_err());
        assert!(parse("a & b").is_err());
        assert!(parse("").is_err());
    }

    #[test]
    fn regex_eval_reports_unsupported() {
        let e = parse("name =~ /h.*/").unwrap();
        let c = ctx(&[("name", Value::Str("hello".into()))]);
        assert_eq!(eval(&e, &c), Err(EvalError::RegexUnsupported));
    }
    #[test]
    fn baseline_scanner_vectors() {
        let raw = include_str!("../testdata/baseline_scanner_vectors.tsv");
        let mut total = 0;
        let mut failures = Vec::new();
        for line in raw.lines().skip(1) {
            if line.trim().is_empty() {
                continue;
            }
            let cols: Vec<&str> = line.split('\t').collect();
            let input = b64decode(cols[0]);
            let expected = b64decode(cols[1]);
            total += 1;
            let got: Vec<String> = scan_summary(&input)
                .into_iter()
                .map(|t| format!("{}\u{1f}{}\u{1f}{}", t.kind, t.offset, t.lexeme))
                .collect();
            let got_str = got.join("\u{1e}");
            if got_str != expected {
                let fmt = |s: &str| s.replace('\u{1e}', " | ").replace('\u{1f}', "@");
                failures.push(format!("input {:?}\n  expected {}\n  got      {}", input, fmt(&expected), fmt(&got_str)));
            }
        }
        assert!(failures.is_empty(), "scanner vectors failed ({}/{}):\n{}", failures.len(), total, failures.join("\n"));
        assert_eq!(total, 34, "scanner vector count");
    }

}
