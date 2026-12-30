//! rvscode 命令行（M1 起步）：把 rvscode-core 装配成可本机运行的批处理编辑器与 when 求值器。
//!
//! 用法：
//!   rvscode when "<expr>" [key=value ...]
//!   rvscode run [script-file]        # 缺省读标准输入
//!   rvscode commands
//!   rvscode keymap
//!   rvscode api enums | enum <Name>
//!   rvscode --version | --help

use rvscode_core::{
    canonical_key, ConfigScope, ConfigValue, ContextStore, Editor, EditorError, KeyResolution, Keybinding, MoveDir,
};
use rvscode_text::{Position, Range};
use std::io::Read;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--help" || args[0] == "-h" {
        print_help();
        return;
    }
    let code = match args[0].as_str() {
        "--version" | "-V" => {
            println!("rvscode {}", VERSION);
            0
        }
        "when" => cmd_when(&args[1..]),
        "run" => cmd_run(&args[1..]),
        "commands" => cmd_commands(),
        "keymap" => cmd_keymap(),
        "api" => cmd_api(&args[1..]),
        other => {
            eprintln!("error: unknown subcommand '{}'", other);
            print_help();
            2
        }
    };
    std::process::exit(code);
}

fn print_help() {
    println!("rvscode {} — RVSCode 命令行（M1 起步）", VERSION);
    println!();
    println!("用法:");
    println!("  rvscode when \"<when 表达式>\" [key=value ...]   求值并输出 true/false");
    println!("  rvscode run [脚本文件]                          逐行执行脚本（缺省读 stdin）");
    println!("  rvscode commands                               列出内置命令");
    println!("  rvscode keymap                                 列出默认键位");
    println!("  rvscode api enums                              列出 vscode.d.ts 全部枚举");
    println!("  rvscode api enum <Name>                        列出指定枚举成员与判别值");
    println!("  rvscode --version");
    println!();
    println!("脚本命令（rvscode run）:");
    println!("  open <path> | new [lang] | close | save [path] | show | info");
    println!("  type <text> | insert <line> <col> <text> | delete <sl> <sc> <el> <ec>");
    println!("  cursor <line> <col> | select <al> <ac> <bl> <bc>");
    println!("  move <left|right|up|down|wordLeft|wordRight|lineStart|lineEnd|top|bottom> [--extend]");
    println!("  undo | redo | find <text> [--case] | replace <old> <new> [--case]");
    println!("  cmd <commandId> | key <keystroke> | keybinding <key> <command> [when] [priority]");
    println!("  config set <user|workspace|folder> <key> <value> | config get <key>");
    println!("  context set <key> <value> | context get <key> | when <expr>");
    println!("  echo <text> | quit");
}

fn cmd_when(args: &[String]) -> i32 {
    if args.is_empty() {
        eprintln!("error: when 需要表达式参数");
        return 2;
    }
    let mut ctx = ContextStore::new();
    for kv in &args[1..] {
        if let Some((k, v)) = kv.split_once('=') {
            ctx.assign_literal(k, v);
        } else {
            eprintln!("error: 上下文参数应为 key=value: {}", kv);
            return 2;
        }
    }
    match ctx.evaluate(&args[0]) {
        Ok(b) => {
            println!("{}", b);
            0
        }
        Err(e) => {
            eprintln!("error: {}", e);
            1
        }
    }
}

fn cmd_commands() -> i32 {
    let ed = Editor::new();
    for c in ed.registry.all() {
        match &c.precondition {
            Some(w) => println!("{}\t{}\twhen: {}", c.id, c.title, w),
            None => println!("{}\t{}", c.id, c.title),
        }
    }
    0
}

fn cmd_keymap() -> i32 {
    let ed = Editor::new();
    for k in ed.keys.rules() {
        match &k.when {
            Some(w) => println!("{}\t{}\twhen: {}\tpriority={}", k.key, k.command, w, k.priority),
            None => println!("{}\t{}\tpriority={}", k.key, k.command, k.priority),
        }
    }
    0
}

fn cmd_run(args: &[String]) -> i32 {
    let script = if args.is_empty() {
        let mut s = String::new();
        if let Err(e) = std::io::stdin().read_to_string(&mut s) {
            eprintln!("error: 读取标准输入失败: {}", e);
            return 1;
        }
        s
    } else if args[0] == "-" {
        let mut s = String::new();
        let _ = std::io::stdin().read_to_string(&mut s);
        s
    } else {
        match std::fs::read_to_string(&args[0]) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("error: 读取脚本失败 {}: {}", args[0], e);
                return 1;
            }
        }
    };
    let mut runner = Runner::new();
    runner.run(&script)
}

struct Runner {
    ed: Editor,
}

fn unescape(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

impl Runner {
    fn new() -> Self {
        Runner { ed: Editor::new() }
    }

    fn run(&mut self, script: &str) -> i32 {
        for (lineno, raw) in script.lines().enumerate() {
            let line = raw.trim_end();
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let (cmd, rest) = match trimmed.split_once(char::is_whitespace) {
                Some((c, r)) => (c, r.trim()),
                None => (trimmed, ""),
            };
            match self.exec(cmd, rest) {
                Ok(Flow::Continue) => {}
                Ok(Flow::Quit) => return 0,
                Err(e) => {
                    eprintln!("error: 第 {} 行 [{}]: {}", lineno + 1, trimmed, e);
                    return 1;
                }
            }
        }
        0
    }

    fn exec(&mut self, cmd: &str, rest: &str) -> Result<Flow, String> {
        let map_err = |e: EditorError| e.to_string();
        match cmd {
            "open" => {
                if rest.is_empty() {
                    return Err("open 需要路径".into());
                }
                let path = rest.trim_matches('"');
                let idx = self.ed.open_document(path).map_err(map_err)?;
                let doc = self.ed.doc(idx).unwrap();
                println!("opened {} (language={}, lines={})", path, doc.language_id, doc.line_count());
            }
            "new" => {
                let lang = if rest.is_empty() { "plaintext" } else { rest };
                self.ed.new_document(lang);
                println!("new document (language={})", lang);
            }
            "close" => {
                self.ed.close_active().map_err(map_err)?;
                println!("closed");
            }
            "save" => {
                let saved = if rest.is_empty() {
                    self.ed.save().map_err(map_err)?
                } else {
                    self.ed.save_as(rest.trim_matches('"')).map_err(map_err)?
                };
                println!("saved {}", saved);
            }
            "show" => match self.ed.active_doc() {
                Some(d) => {
                    print!("{}", d.text());
                    if !d.text().ends_with('\n') {
                        println!();
                    }
                }
                None => return Err("没有活动文档".into()),
            },
            "info" => {
                let Some(d) = self.ed.active_doc() else {
                    return Err("没有活动文档".into());
                };
                let s = d.primary_selection();
                println!("path={}", d.path.clone().unwrap_or_else(|| "<untitled>".into()));
                println!("language={}", d.language_id);
                println!("lines={}", d.line_count());
                println!("version={}", d.version());
                println!("dirty={}", d.is_dirty());
                println!("eol={:?}", d.eol);
                println!("cursor={}:{}", s.active.line, s.active.character);
                println!("selection={}:{}->{}:{}", s.anchor.line, s.anchor.character, s.active.line, s.active.character);
                println!("selected_text={:?}", d.selected_text());
            }
            "type" => {
                let text = unescape(rest);
                let p = self.ed.type_text(&text).map_err(map_err)?;
                println!("cursor={}:{}", p.line, p.character);
            }
            "insert" => {
                let (l, c, text) = parse_line_col_text(rest)?;
                let p = self
                    .ed
                    .edit_range(Range::new(Position::new(l, c), Position::new(l, c)), &text)
                    .map_err(map_err)?;
                println!("cursor={}:{}", p.line, p.character);
            }
            "delete" => {
                let parts: Vec<&str> = rest.split_whitespace().collect();
                if parts.len() != 4 {
                    return Err("delete 需要 4 个参数: sl sc el ec".into());
                }
                let n = |s: &str| s.parse::<u32>().map_err(|_| format!("非法数字: {}", s));
                let r = Range::new(
                    Position::new(n(parts[0])?, n(parts[1])?),
                    Position::new(n(parts[2])?, n(parts[3])?),
                );
                let p = self.ed.edit_range(r, "").map_err(map_err)?;
                println!("cursor={}:{}", p.line, p.character);
            }
            "cursor" => {
                let parts: Vec<&str> = rest.split_whitespace().collect();
                if parts.len() != 2 {
                    return Err("cursor 需要 line col".into());
                }
                let l = parts[0].parse().map_err(|_| "非法行号".to_string())?;
                let c = parts[1].parse().map_err(|_| "非法列号".to_string())?;
                let p = Position::new(l, c);
                self.ed.set_selection(p, p).map_err(map_err)?;
                println!("cursor={}:{}", l, c);
            }
            "select" => {
                let parts: Vec<&str> = rest.split_whitespace().collect();
                if parts.len() != 4 {
                    return Err("select 需要 al ac bl bc".into());
                }
                let n = |s: &str| s.parse::<u32>().map_err(|_| format!("非法数字: {}", s));
                let a = Position::new(n(parts[0])?, n(parts[1])?);
                let b = Position::new(n(parts[2])?, n(parts[3])?);
                self.ed.set_selection(a, b).map_err(map_err)?;
                println!("selection={}:{}->{}:{}", a.line, a.character, b.line, b.character);
            }
            "move" => {
                let mut extend = false;
                let mut dir_str = "";
                for part in rest.split_whitespace() {
                    if part == "--extend" {
                        extend = true;
                    } else {
                        dir_str = part;
                    }
                }
                let dir = match dir_str {
                    "left" => MoveDir::Left,
                    "right" => MoveDir::Right,
                    "up" => MoveDir::Up,
                    "down" => MoveDir::Down,
                    "wordLeft" => MoveDir::WordLeft,
                    "wordRight" => MoveDir::WordRight,
                    "lineStart" => MoveDir::LineStart,
                    "lineEnd" => MoveDir::LineEnd,
                    "top" => MoveDir::DocStart,
                    "bottom" => MoveDir::DocEnd,
                    other => return Err(format!("未知方向: {}", other)),
                };
                let p = self.ed.move_cursor(dir, extend).map_err(map_err)?;
                println!("cursor={}:{}", p.line, p.character);
            }
            "undo" => {
                let out = self.ed.execute("undo").map_err(map_err)?;
                println!("{}", out.message);
            }
            "redo" => {
                let out = self.ed.execute("redo").map_err(map_err)?;
                println!("{}", out.message);
            }
            "find" => {
                let (needle, cs) = split_flag(rest);
                let matches = self.ed.find(&unescape(needle), cs).map_err(map_err)?;
                println!("matches={}", matches.len());
                for m in matches {
                    println!("{}:{}->{}:{}", m.start.line, m.start.character, m.end.line, m.end.character);
                }
            }
            "replace" => {
                let (a, b, cs) = parse_replace(rest)?;
                let n = self.ed.replace_all(&unescape(&a), &unescape(&b), cs).map_err(map_err)?;
                println!("replaced={}", n);
            }
            "cmd" => {
                let out = self.ed.execute(rest).map_err(map_err)?;
                println!("{}", out.message);
            }
            "key" => {
                match self.ed.dispatch_key(rest).map_err(map_err)? {
                    KeyResolution::Command { command } => println!("command={}", command),
                    KeyResolution::Chord { prefix } => println!("chord={}", prefix),
                    KeyResolution::None => println!("none"),
                }
            }
            "keybinding" => {
                let parts: Vec<&str> = rest.splitn(4, ' ').collect();
                if parts.len() < 2 {
                    return Err("keybinding 需要 <key> <command> [when] [priority]".into());
                }
                let when = parts.get(2).map(|s| s.trim()).filter(|s| !s.is_empty() && *s != "-");
                let prio: i32 = parts.get(3).and_then(|s| s.trim().parse().ok()).unwrap_or(5);
                self.ed.add_keybinding(Keybinding::new(parts[0], parts[1], when, prio));
                println!("keybinding {} -> {} (when={:?}, priority={})", canonical_key(parts[0]), parts[1], when, prio);
            }
            "config" => {
                let sub: Vec<&str> = rest.split_whitespace().collect();
                match sub.first().copied() {
                    Some("set") => {
                        if sub.len() < 4 {
                            return Err("config set 需要 <user|workspace|folder> <key> <value>".into());
                        }
                        let scope = match sub[1] {
                            "user" => ConfigScope::User,
                            "workspace" => ConfigScope::Workspace,
                            "folder" => ConfigScope::Folder,
                            other => return Err(format!("未知作用域: {}（应为 user/workspace/folder）", other)),
                        };
                        let value = ConfigValue::parse_literal(&sub[3..].join(" "));
                        self.ed.set_config(scope, sub[2], value);
                        println!("set {} = {}", sub[2], sub[3..].join(" "));
                    }
                    Some("get") => {
                        if sub.len() < 2 {
                            return Err("config get 需要 <key>".into());
                        }
                        let lang = self.ed.active_doc().map(|d| d.language_id.clone()).unwrap_or_default();
                        match self.ed.config.get_for(sub[1], &lang) {
                            Some(v) => println!("{:?}", v),
                            None => println!("<unset>"),
                        }
                    }
                    _ => return Err("config 子命令: set | get".into()),
                }
            }
            "context" => {
                let sub: Vec<&str> = rest.splitn(3, ' ').collect();
                match sub.first().copied() {
                    Some("set") => {
                        if sub.len() < 3 {
                            return Err("context set 需要 <key> <value>".into());
                        }
                        self.ed.context.assign_literal(sub[1], sub[2]);
                        println!("set {} = {}", sub[1], sub[2]);
                    }
                    Some("get") => {
                        if sub.len() < 2 {
                            return Err("context get 需要 <key>".into());
                        }
                        match self.ed.context.get(sub[1]) {
                            Some(v) => println!("{:?}", v),
                            None => println!("<unset>"),
                        }
                    }
                    _ => return Err("context 子命令: set | get".into()),
                }
            }
            "when" => {
                let b = self.ed.evaluate(rest).map_err(|e| e.to_string())?;
                println!("{}", b);
            }
            "echo" => println!("{}", rest),
            "quit" => return Ok(Flow::Quit),
            other => return Err(format!("未知脚本命令: {}", other)),
        }
        Ok(Flow::Continue)
    }
}

enum Flow {
    Continue,
    Quit,
}

fn parse_line_col_text(rest: &str) -> Result<(u32, u32, String), String> {
    let mut it = rest.splitn(3, char::is_whitespace);
    let l = it.next().ok_or("缺少行号")?.parse::<u32>().map_err(|_| "非法行号")?;
    let c = it.next().ok_or("缺少列号")?.parse::<u32>().map_err(|_| "非法列号")?;
    let text = it.next().unwrap_or("").trim_start();
    Ok((l, c, unescape(text)))
}

fn split_flag(rest: &str) -> (&str, bool) {
    if let Some(s) = rest.strip_suffix("--case") {
        (s.trim(), true)
    } else {
        (rest.trim(), false)
    }
}

fn parse_replace(rest: &str) -> Result<(String, String, bool), String> {
    let (body, cs) = split_flag(rest);
    // old / new 均以第一个空白分隔；若以引号包裹则按引号切分
    if let Some(stripped) = body.strip_prefix('"') {
        if let Some(end) = stripped.find('"') {
            let old = stripped[..end].to_string();
            let new = stripped[end + 1..].trim().trim_matches('"').to_string();
            return Ok((old, new, cs));
        }
    }
    let mut it = body.splitn(2, char::is_whitespace);
    let old = it.next().ok_or("replace 需要 old new")?.to_string();
    let new = it.next().ok_or("replace 需要 old new")?.trim().to_string();
    Ok((old, new, cs))
}

/// `api` 子命令：查询 vscode.d.ts 枚举实现（rvscode-api）。
fn cmd_api(args: &[String]) -> i32 {
    match args.first().map(|s| s.as_str()) {
        Some("enums") => {
            for n in rvscode_api::enum_names() {
                println!("{}\t{}", n, rvscode_api::enum_members(n).map(|m| m.len()).unwrap_or(0));
            }
            0
        }
        Some("enum") => {
            let Some(name) = args.get(1) else {
                eprintln!("error: api enum <Name>");
                return 2;
            };
            match rvscode_api::enum_members(name) {
                Some(ms) => {
                    for (k, v) in ms {
                        println!("{}\t{}", k, v);
                    }
                    0
                }
                None => {
                    eprintln!("error: unknown enum '{}'", name);
                    1
                }
            }
        }
        _ => {
            eprintln!("error: api enums | api enum <Name>");
            2
        }
    }
}
