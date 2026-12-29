//! rvscode-config：when 子句解析/求值起步件（对应 COV-5 部分）
//!
//! 覆盖能力：`!`、`&&`、`||`、括号、`==`、`!=`、`<`、`<=`、`>`、`>=`、`=~` 语法的
//! 解析、规范化序列化（与基线 ContextKeyExpr 排序规则一致：操作数按序列化长度升序、
//! 同长按字典序）、布尔/数值/字符串求值。正则 `=~` 仅保留字面量，求值返回 Err（未实现）。
//! 未移植：De Morgan 归一化、`in` 运算、正则求值。对应验收项 COV-5 为部分实现。

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Key(String),
    Eq(String, Value),
    Neq(String, Value),
    Lt(String, i64),
    Le(String, i64),
    Gt(String, i64),
    Ge(String, i64),
    Regex(String, String, String), // key, pattern, flags
    Not(Box<Expr>),
    And(Vec<Expr>),
    Or(Vec<Expr>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Bool(bool),
    Str(String),
}

impl Expr {
    /// 排序规则对齐基线 ContextKeyExprType 枚举序（Defined=2, Not=3, Equals=4,
    /// NotEquals=5, And=6, Regex=7, Or=9, Greater=12, GreaterEquals=13, Smaller=14, SmallerEquals=15），
    /// 同类型按序列化串字典序。
    fn type_rank(&self) -> u8 {
        match self {
            Expr::Key(_) => 2,
            Expr::Not(_) => 3,
            Expr::Eq(_, _) => 4,
            Expr::Neq(_, _) => 5,
            Expr::And(_) => 6,
            Expr::Regex(_, _, _) => 7,
            Expr::Or(_) => 9,
            Expr::Gt(_, _) => 12,
            Expr::Ge(_, _) => 13,
            Expr::Lt(_, _) => 14,
            Expr::Le(_, _) => 15,
        }
    }

    fn cmp_key(&self) -> (u8, String) {
        (self.type_rank(), self.serialize())
    }

    pub fn and(mut items: Vec<Expr>) -> Expr {
        let mut flat = Vec::new();
        for it in items.drain(..) {
            match it {
                Expr::And(v) => flat.extend(v),
                other => flat.push(other),
            }
        }
        flat.sort_by_key(|e| e.cmp_key());
        flat.dedup();
        Expr::And(flat)
    }

    pub fn or(mut items: Vec<Expr>) -> Expr {
        let mut flat = Vec::new();
        for it in items.drain(..) {
            match it {
                Expr::Or(v) => flat.extend(v),
                other => flat.push(other),
            }
        }
        flat.sort_by_key(|e| e.cmp_key());
        flat.dedup();
        Expr::Or(flat)
    }

    pub fn serialize(&self) -> String {
        match self {
            Expr::Key(k) => k.clone(),
            Expr::Eq(k, v) => format!("{} == {}", k, fmt_val(v)),
            Expr::Neq(k, v) => format!("{} != {}", k, fmt_val(v)),
            Expr::Lt(k, n) => format!("{} < {}", k, n),
            Expr::Le(k, n) => format!("{} <= {}", k, n),
            Expr::Gt(k, n) => format!("{} > {}", k, n),
            Expr::Ge(k, n) => format!("{} >= {}", k, n),
            Expr::Regex(k, p, f) => format!("{} =~ /{}/{}", k, p, f),
            Expr::Not(inner) => format!("!{}", wrap(inner)),
            Expr::And(v) => v.iter().map(|e| wrap_and_operand(e)).collect::<Vec<_>>().join(" && "),
            Expr::Or(v) => v.iter().map(|e| wrap_or_operand(e)).collect::<Vec<_>>().join(" || "),
        }
    }
}

fn fmt_val(v: &Value) -> String {
    match v {
        Value::Bool(true) => "true".into(),
        Value::Bool(false) => "false".into(),
        Value::Str(s) => format!("'{}'", s),
    }
}

fn is_atomic(e: &Expr) -> bool {
    !matches!(e, Expr::And(_) | Expr::Or(_) | Expr::Not(_))
}

fn wrap(e: &Expr) -> String {
    if is_atomic(e) { e.serialize() } else { format!("({})", e.serialize()) }
}

fn wrap_and_operand(e: &Expr) -> String {
    match e {
        Expr::Or(_) => format!("({})", e.serialize()),
        _ => e.serialize(),
    }
}

fn wrap_or_operand(e: &Expr) -> String {
    e.serialize()
}

// ---------------- 词法 ----------------
#[derive(Debug, Clone, PartialEq)]
enum Tok {
    LParen, RParen, And, Or, Not,
    Eq, Neq, Lt, Le, Gt, Ge, Regex(String, String),
    Ident(String), Str(String), Num(i64),
}

fn is_key_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '.' || c == ':' || c == '-'
}

fn lex(src: &str) -> Result<Vec<Tok>, String> {
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0;
    let mut out = Vec::new();
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() { i += 1; continue; }
        match c {
            '(' => { out.push(Tok::LParen); i += 1; }
            ')' => { out.push(Tok::RParen); i += 1; }
            '&' if i + 1 < chars.len() && chars[i + 1] == '&' => { out.push(Tok::And); i += 2; }
            '|' if i + 1 < chars.len() && chars[i + 1] == '|' => { out.push(Tok::Or); i += 2; }
            '!' if i + 1 < chars.len() && chars[i + 1] == '=' => { out.push(Tok::Neq); i += 2; }
            '!' => { out.push(Tok::Not); i += 1; }
            '=' if i + 1 < chars.len() && chars[i + 1] == '=' => { out.push(Tok::Eq); i += 2; }
            '=' if i + 1 < chars.len() && chars[i + 1] == '~' => {
                i += 2;
                while i < chars.len() && chars[i].is_whitespace() { i += 1; }
                if i >= chars.len() || chars[i] != '/' { return Err("expected / after =~".into()); }
                i += 1;
                let start = i;
                let mut pat = String::new();
                while i < chars.len() && chars[i] != '/' { pat.push(chars[i]); i += 1; }
                if i >= chars.len() { return Err("unterminated regex".into()); }
                let _ = start;
                i += 1;
                let mut flags = String::new();
                while i < chars.len() && chars[i].is_ascii_alphabetic() { flags.push(chars[i]); i += 1; }
                out.push(Tok::Regex(pat, flags));
            }
            '<' if i + 1 < chars.len() && chars[i + 1] == '=' => { out.push(Tok::Le); i += 2; }
            '<' => { out.push(Tok::Lt); i += 1; }
            '>' if i + 1 < chars.len() && chars[i + 1] == '=' => { out.push(Tok::Ge); i += 2; }
            '>' => { out.push(Tok::Gt); i += 1; }
            '\'' => {
                i += 1;
                let mut s = String::new();
                while i < chars.len() && chars[i] != '\'' { s.push(chars[i]); i += 1; }
                if i >= chars.len() { return Err("unterminated string".into()); }
                i += 1;
                out.push(Tok::Str(s));
            }
            _ => {
                if c.is_ascii_digit() || (c == '-' && i + 1 < chars.len() && chars[i + 1].is_ascii_digit()) {
                    let mut s = String::new();
                    if c == '-' { s.push('-'); i += 1; }
                    while i < chars.len() && chars[i].is_ascii_digit() { s.push(chars[i]); i += 1; }
                    let n: i64 = s.parse().map_err(|_| "bad number".to_string())?;
                    out.push(Tok::Num(n));
                } else if is_key_char(c) {
                    let mut s = String::new();
                    while i < chars.len() {
                        if is_key_char(chars[i]) { s.push(chars[i]); i += 1; }
                        else if chars[i] == '<' {
                            // 键后缀 <C-r>、<K-loo+1> 原样收入键名
                            while i < chars.len() { let ch = chars[i]; s.push(ch); i += 1; if ch == '>' { break; } }
                        } else { break; }
                    }
                    out.push(Tok::Ident(s));
                } else {
                    return Err(format!("unexpected char '{}'", c));
                }
            }
        }
    }
    Ok(out)
}

// ---------------- 语法 ----------------
struct Parser { toks: Vec<Tok>, pos: usize }

impl Parser {
    fn peek(&self) -> Option<&Tok> { self.toks.get(self.pos) }
    fn next(&mut self) -> Option<Tok> { let t = self.toks.get(self.pos).cloned(); if t.is_some() { self.pos += 1; } t }

    fn parse_or(&mut self) -> Result<Expr, String> {
        let mut items = vec![self.parse_and()?];
        while matches!(self.peek(), Some(Tok::Or)) { self.next(); items.push(self.parse_and()?); }
        Ok(if items.len() == 1 { items.pop().unwrap() } else { Expr::or(items) })
    }

    fn parse_and(&mut self) -> Result<Expr, String> {
        let mut items = vec![self.parse_not()?];
        while matches!(self.peek(), Some(Tok::And)) { self.next(); items.push(self.parse_not()?); }
        Ok(if items.len() == 1 { items.pop().unwrap() } else { Expr::and(items) })
    }

    fn parse_not(&mut self) -> Result<Expr, String> {
        if matches!(self.peek(), Some(Tok::Not)) {
            self.next();
            let inner = self.parse_not()?;
            return Ok(Expr::Not(Box::new(inner)));
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Expr, String> {
        match self.next() {
            Some(Tok::LParen) => {
                let e = self.parse_or()?;
                match self.next() {
                    Some(Tok::RParen) => Ok(e),
                    _ => Err("expected )".into()),
                }
            }
            Some(Tok::Ident(key)) => {
                if !matches!(self.peek(), Some(Tok::Eq) | Some(Tok::Neq) | Some(Tok::Lt) | Some(Tok::Le) | Some(Tok::Gt) | Some(Tok::Ge) | Some(Tok::Regex(_, _))) {
                    return Ok(Expr::Key(key));
                }
                let op = self.next().unwrap();
                match op {
                    Tok::Eq => Ok(Expr::Eq(key, self.parse_value()?)),
                    Tok::Neq => Ok(Expr::Neq(key, self.parse_value()?)),
                    Tok::Regex(p, f) => Ok(Expr::Regex(key, p, f)),
                    Tok::Lt => Ok(Expr::Lt(key, self.parse_num()?)),
                    Tok::Le => Ok(Expr::Le(key, self.parse_num()?)),
                    Tok::Gt => Ok(Expr::Gt(key, self.parse_num()?)),
                    Tok::Ge => Ok(Expr::Ge(key, self.parse_num()?)),
                    _ => unreachable!(),
                }
            }
            other => Err(format!("unexpected token {:?}", other)),
        }
    }

    fn parse_value(&mut self) -> Result<Value, String> {
        match self.next() {
            Some(Tok::Str(s)) => Ok(Value::Str(s)),
            Some(Tok::Ident(s)) if s == "true" => Ok(Value::Bool(true)),
            Some(Tok::Ident(s)) if s == "false" => Ok(Value::Bool(false)),
            // 裸字当字符串，序列化加引号（与基线一致）
            Some(Tok::Ident(s)) => Ok(Value::Str(s)),
            Some(Tok::Num(n)) => Ok(Value::Str(n.to_string())),
            other => Err(format!("bad value {:?}", other)),
        }
    }

    fn parse_num(&mut self) -> Result<i64, String> {
        match self.next() {
            Some(Tok::Num(n)) => Ok(n),
            other => Err(format!("expected number, got {:?}", other)),
        }
    }
}

pub fn parse(src: &str) -> Result<Expr, String> {
    let toks = lex(src)?;
    let mut p = Parser { toks, pos: 0 };
    let e = p.parse_or()?;
    if p.pos != p.toks.len() {
        return Err("trailing tokens".into());
    }
    Ok(e)
}

// ---------------- 求值 ----------------
pub type Context = std::collections::HashMap<String, Val>;

#[derive(Debug, Clone, PartialEq)]
pub enum Val {
    Bool(bool),
    Str(String),
    Num(i64),
    Undefined,
}

pub fn eval(e: &Expr, ctx: &Context) -> Result<bool, String> {
    match e {
        Expr::Key(k) => Ok(match ctx.get(k) {
            Some(Val::Bool(b)) => *b,
            Some(Val::Undefined) | None => false,
            Some(_) => true,
        }),
        Expr::Eq(k, v) => Ok(val_eq(ctx.get(k), v)),
        Expr::Neq(k, v) => Ok(!val_eq(ctx.get(k), v)),
        Expr::Lt(k, n) => Ok(num(ctx.get(k)).map(|x| x < *n).unwrap_or(false)),
        Expr::Le(k, n) => Ok(num(ctx.get(k)).map(|x| x <= *n).unwrap_or(false)),
        Expr::Gt(k, n) => Ok(num(ctx.get(k)).map(|x| x > *n).unwrap_or(false)),
        Expr::Ge(k, n) => Ok(num(ctx.get(k)).map(|x| x >= *n).unwrap_or(false)),
        Expr::Regex(_, _, _) => Err("regex evaluation not implemented".into()),
        Expr::Not(inner) => Ok(!eval(inner, ctx)?),
        Expr::And(v) => {
            for x in v { if !eval(x, ctx)? { return Ok(false); } }
            Ok(true)
        }
        Expr::Or(v) => {
            for x in v { if eval(x, ctx)? { return Ok(true); } }
            Ok(false)
        }
    }
}

fn num(v: Option<&Val>) -> Option<i64> {
    match v {
        Some(Val::Num(n)) => Some(*n),
        Some(Val::Str(s)) => s.parse().ok(),
        _ => None,
    }
}

fn val_eq(actual: Option<&Val>, expect: &Value) -> bool {
    match (actual, expect) {
        (None, Value::Bool(false)) => true,
        (Some(Val::Bool(a)), Value::Bool(b)) => a == b,
        (Some(Val::Str(a)), Value::Str(b)) => a == b,
        (Some(Val::Num(a)), Value::Str(b)) => a.to_string() == *b,
        (Some(Val::Str(a)), Value::Bool(b)) => a == &b.to_string(),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 移植自基线 src/vs/platform/contextkey/test/common/parser.test.ts（未移植正则/De Morgan 类 5 例）
    #[track_caller]
    fn roundtrip(input: &str, expect: &str) {
        let e = parse(input).unwrap_or_else(|err| panic!("parse `{}` failed: {}", input, err));
        assert_eq!(e.serialize(), expect, "input: {}", input);
    }

    #[test]
    fn ported_parser_cases() {
        roundtrip(" foo", "foo");
        roundtrip("!foo", "!foo");
        roundtrip("foo.bar==enabled", "foo.bar == 'enabled'");
        roundtrip("foo.bar == 'enabled'", "foo.bar == 'enabled'");
        roundtrip("foo.bar:zed==completed", "foo.bar:zed == 'completed'");
        roundtrip("a && b || c", "c || a && b");
        roundtrip("fooBar && baz.jar && fee.bee<K-loo+1>", "baz.jar && fee.bee<K-loo+1> && fooBar");
        roundtrip("foo.barBaz<C-r> < 2", "foo.barBaz<C-r> < 2");
        roundtrip("foo.bar >= -1", "foo.bar >= -1");
        roundtrip("foo.bar <= -1", "foo.bar <= -1");
        roundtrip("view == vsc-packages-activitybar-folders && vsc-packages-folders-loaded", "vsc-packages-folders-loaded && view == 'vsc-packages-activitybar-folders'");
        roundtrip("!cmake:hideBuildCommand && cmake:enableFullFeatureSet", "cmake:enableFullFeatureSet && !cmake:hideBuildCommand");
    }

    #[test]
    fn eval_basic() {
        let mut ctx = Context::new();
        ctx.insert("a".into(), Val::Bool(true));
        ctx.insert("b".into(), Val::Bool(false));
        ctx.insert("n".into(), Val::Num(5));
        ctx.insert("name".into(), Val::Str("hello".into()));
        assert!(eval(&parse("a && !b").unwrap(), &ctx).unwrap());
        assert!(!eval(&parse("b").unwrap(), &ctx).unwrap());
        assert!(!eval(&parse("missing").unwrap(), &ctx).unwrap());
        assert!(eval(&parse("missing == false").unwrap(), &ctx).unwrap());
        assert!(eval(&parse("n > 3 && n <= 5").unwrap(), &ctx).unwrap());
        assert!(eval(&parse("name == 'hello'").unwrap(), &ctx).unwrap());
        assert!(eval(&parse("n == '5'").unwrap(), &ctx).unwrap());
        assert!(matches!(eval(&parse("name =~ /h.*/").unwrap(), &ctx), Err(_)));
    }

    #[test]
    fn reject_bad_syntax() {
        assert!(parse("a &&").is_err());
        assert!(parse("(a").is_err());
        assert!(parse("a =~ x").is_err());
        assert!(parse("a & b").is_err());
    }
}
