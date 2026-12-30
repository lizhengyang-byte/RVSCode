//! CLI 集成测试：真实拉起 rvscode 二进制，覆盖 when 求值、脚本编辑/撤销/保存、键位分派、配置层叠。

use std::io::Write;
use std::process::{Command, Stdio};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_rvscode")
}

fn run_stdin(script: &str) -> (i32, String, String) {
    let mut child = Command::new(bin())
        .arg("run")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn rvscode");
    child.stdin.as_mut().unwrap().write_all(script.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("rvscode-cli-test-{}-{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn when_subcommand_true_false_and_error() {
    let out = Command::new(bin())
        .args(["when", "editorTextFocus && editorLanguageId == rust", "editorTextFocus=true", "editorLanguageId=rust"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "true");

    let out = Command::new(bin())
        .args(["when", "a > 3 && !b", "a=5", "b=false"])
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "true");

    let out = Command::new(bin()).args(["when", "a =~ /x/"]).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("regex"));

    let out = Command::new(bin()).args(["when", "a &&"]).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
}

#[test]
fn script_open_edit_undo_redo_save_roundtrip() {
    let dir = temp_dir("edit");
    let path = dir.join("doc.rs");
    std::fs::write(&path, "alpha\nbeta\n").unwrap();
    let p = path.to_string_lossy().to_string();
    let script = format!(
        "open {p}\ninfo\ncursor 0 5\ntype 1\ninfo\nundo\ninfo\nredo\nshow\nsave\nundo\nshow\ndelete 0 0 0 5\ntype omega\nsave\n"
    );
    let (code, stdout, stderr) = run_stdin(&script);
    assert_eq!(code, 0, "stderr: {}", stderr);
    assert!(stdout.contains("language=rust"));
    assert!(stdout.contains("dirty=true"));
    assert!(stdout.contains("undone"));
    assert!(stdout.contains("redone"));
    assert!(stdout.contains("saved "));
    let disk = std::fs::read_to_string(&path).unwrap();
    assert_eq!(disk, "omega\nbeta\n");
    // 校验中途状态：undo 之后文本回到 alpha\nbeta\n
    assert!(stdout.contains("alpha\nbeta\n"));
    assert!(stdout.contains("alpha1\nbeta\n"));
    // find/replace 与中文
    let script2 = format!("open {p}\ntype 中文\ninfo\nfind beta\nreplace beta BETA\nshow\n");
    let (code, stdout, stderr) = run_stdin(&script2);
    assert_eq!(code, 0, "stderr: {}", stderr);
    assert!(stdout.contains("cursor=0:2"), "stdout: {}", stdout);
    assert!(stdout.contains("中文omega\nBETA"), "stdout: {}", stdout);
    // 第二次 open 时读到上一次保存结果
    assert!(stdout.contains("language=rust"));
    let out = Command::new(bin()).args(["run"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    drop(out);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn script_keymap_chord_override_and_config_layers() {
    let dir = temp_dir("keys");
    let path = dir.join("k.md");
    std::fs::write(&path, "hey").unwrap();
    let p = path.to_string_lossy().to_string();
    let script = format!(
        "open {p}\ninfo\nkey Ctrl+A\ninfo\ntype X\nkeybinding ctrl+a undo - 20\nkey ctrl+a\ninfo\nkey ctrl+k\nkey ctrl+s\nconfig set user editor.tabSize 2\nconfig get editor.tabSize\nconfig set workspace editor.tabSize 8\nconfig get editor.tabSize\nconfig set folder editor.tabSize 6\nconfig get editor.tabSize\n"
    );
    let (code, stdout, stderr) = run_stdin(&script);
    assert_eq!(code, 0, "stderr: {}", stderr);
    assert!(stdout.contains("command=editor.action.selectAll"));
    assert!(stdout.contains("selected_text=\"hey\""));
    assert!(stdout.contains("command=undo"), "stdout: {}", stdout);
    assert!(stdout.contains("selected_text=\"\""), "stdout: {}", stdout);
    assert!(stdout.contains("chord=ctrl+k"), "stdout: {}", stdout);
    // ctrl+s 双弦第二段 = file.save，已有路径可保存
    assert!(stdout.contains("command=workbench.action.files.save"), "stdout: {}", stdout);
    assert!(stdout.contains("Num(2.0)"), "stdout: {}", stdout);
    assert!(stdout.contains("Num(8.0)"), "stdout: {}", stdout);
    assert!(stdout.contains("Num(6.0)"), "stdout: {}", stdout);
    // undo 恢复原文本 hey，双弦触发保存后磁盘内容为 hey
    let disk = std::fs::read_to_string(&path).unwrap();
    assert_eq!(disk, "hey");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn script_error_stops_nonzero() {
    let (code, _out, err) = run_stdin("new\nopen /definitely/not/exist/../no-such-dir-xyz/x.txt\necho unreachable\n");
    // open 读不存在文件会新建空文档（设计行为）；这里改用未知命令验证报错路径
    let _ = code;
    let (code, out, err2) = run_stdin("new\necho before\nbadcmd\n");
    assert_eq!(code, 1);
    assert!(err2.contains("未知脚本命令"));
    assert!(out.contains("before"));
    let (code, _o, err3) = run_stdin("new\nsave\n");
    assert_eq!(code, 1);
    assert!(err3.contains("no file path"));
    let _ = err;
}

#[test]
fn api_enum_subcommand() {
    let out = Command::new(bin()).args(["api", "enums"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    let txt = String::from_utf8_lossy(&out.stdout);
    let lines: Vec<&str> = txt.lines().collect();
    assert_eq!(lines.len(), 65);
    assert!(lines[0].starts_with("TextEditorSelectionChangeKind\t3"));
    assert!(lines.iter().any(|l| l.starts_with("EndOfLine\t2")));

    let out = Command::new(bin()).args(["api", "enum", "EndOfLine"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&out.stdout), "LF\t1\nCRLF\t2\n");

    let out = Command::new(bin()).args(["api", "enum", "Nope"]).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
}
