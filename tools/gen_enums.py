#!/usr/bin/env python3
"""从冻结的 vscode.d.ts 抽取全部 enum，生成 Rust 枚举模块（含判别值、as_i32/from_i32/ALL）。
用法: python3 tools/gen_enums.py <vscode.d.ts> crates/rvscode-api/src/enums.rs
"""
import re, sys

src, out = sys.argv[1], sys.argv[2]
lines = open(src, encoding='utf-8').read().split('\n')
enums = []
i = 0
while i < len(lines):
    m = re.match(r'^\t(?:export )?enum (\w+) \{', lines[i])
    if m:
        name = m.group(1)
        body = []
        j = i + 1
        while j < len(lines) and not lines[j].startswith('\t}'):
            t = lines[j].strip()
            if t and not t.startswith(('*', '/*', '//')):
                body.append(t)
            j += 1
        variants = []
        for t in body:
            v = re.match(r'^([A-Za-z_]\w*)\s*=\s*(-?\d+),?$', t)
            if not v:
                raise SystemExit(f'unparsed enum member in {name}: {t!r}')
            variants.append((v.group(1), int(v.group(2))))
        vals = [v for _, v in variants]
        if len(set(vals)) != len(vals):
            raise SystemExit(f'duplicate discriminant in {name}')
        enums.append((name, variants))
        i = j
    i += 1

rs = []
rs.append('//! 由 tools/gen_enums.py 从 vscode.d.ts 自动生成，勿手改。')
rs.append(f'//! 覆盖 vscode.d.ts 全部 {len(enums)} 个 enum、{sum(len(v) for _, v in enums)} 个成员。')
rs.append('')
rs.append('/// 声明一个 vscode.d.ts 枚举：[`as_i32`] 取判别值，[`from_i32`] 反向查表，[`ALL`] 列出全部成员。')
rs.append('macro_rules! vscode_enum {')
rs.append('    ($(#[$meta:meta])* $name:ident { $($var:ident = $val:expr),* $(,)? }) => {')
rs.append('        $(#[$meta])*')
rs.append('        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]')
rs.append('        #[repr(i32)]')
rs.append('        pub enum $name { $($var = $val),* }')
rs.append('        impl $name {')
rs.append('            /// 全部成员，按声明顺序。')
rs.append('            pub const ALL: &\'static [$name] = &[$($name::$var),*];')
rs.append('            /// 判别值（与 vscode.d.ts 数值一致）。')
rs.append('            pub fn as_i32(self) -> i32 { self as i32 }')
rs.append('            /// (成员名, 判别值) 列表，按声明顺序。')
rs.append('            pub const MEMBERS: &\'static [(&\'static str, i32)] = &[$( (stringify!($var), $val) ),*];')
rs.append('            /// 由判别值还原成员；未知值返回 None。')
rs.append("            pub fn from_i32(v: i32) -> Option<$name> { match v { $($val => Some($name::$var),)* _ => None } }")
rs.append('        }')
rs.append('        impl std::fmt::Display for $name {')
rs.append('            fn fmt(&self, f: &mut std::fmt::Formatter<\'_>) -> std::fmt::Result { write!(f, "{}({})", stringify!($name), self.as_i32()) }')
rs.append('        }')
rs.append('    };')
rs.append('}')
rs.append('')
for name, variants in enums:
    body = ', '.join(f'{v} = {n}' for v, n in variants)
    rs.append(f'vscode_enum!({name} {{ {body} }});')
rs.append('')
rs.append(f'/// vscode.d.ts 中 enum 的总数（{len(enums)}）。')
rs.append(f'pub const ENUM_COUNT: usize = {len(enums)};')
rs.append(f'/// vscode.d.ts 中 enum 成员的总数（{sum(len(v) for _, v in enums)}）。')
rs.append(f'pub const ENUM_MEMBER_COUNT: usize = {sum(len(v) for _, v in enums)};')
rs.append('')
rs.append('/// 按名字查找枚举并返回全部成员的判别值；未知名返回 None。')
rs.append('pub fn enum_values(name: &str) -> Option<Vec<i32>> {')
rs.append('    let vals: &[(&str, fn() -> Vec<i32>)] = &[')
for name, variants in enums:
    rs.append(f'        ("{name}", || {name}::ALL.iter().map(|e| e.as_i32()).collect()),')
rs.append('    ];')
rs.append('    vals.iter().find(|(n, _)| *n == name).map(|(_, f)| f())')
rs.append('}')
rs.append('')
rs.append('/// 按名字查找枚举并返回 (成员名, 判别值) 列表；未知名返回 None。')
rs.append("pub fn enum_members(name: &str) -> Option<Vec<(&'static str, i32)>> {")
rs.append("    let vals: &[(&str, fn() -> Vec<(&'static str, i32)>)] = &[")
for name, variants in enums:
    rs.append(f'        ("{name}", || {name}::MEMBERS.to_vec()),')
rs.append('    ];')
rs.append('    vals.iter().find(|(n, _)| *n == name).map(|(_, f)| f())')
rs.append('}')
rs.append('')
rs.append('/// 全体枚举名，按 vscode.d.ts 声明顺序。')
rs.append('pub fn enum_names() -> Vec<&\'static str> {')
rs.append('    vec![' + ', '.join(f'"{n}"' for n, _ in enums) + ']')
rs.append('}')
open(out, 'w', encoding='utf-8').write('\n'.join(rs) + '\n')
print(f'enums={len(enums)} variants={sum(len(v) for _, v in enums)} -> {out}')
