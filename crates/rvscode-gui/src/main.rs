#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! RVSCode GUI 0.1.0 — 基于 eframe/egui 的桌面工作台（Rust 原生窗口）。
//! 功能：菜单栏、活动栏、资源管理器、多标签编辑、查找/替换（regex crate）、
//! 命令面板、when 表达式求值（rvscode-config）、状态栏（Ln/Col/UTF-16）、深浅主题。

use eframe::egui;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn lang_for(path: &str) -> &'static str {
    let ext = path.rsplit('.').next().unwrap_or("");
    match ext.to_ascii_lowercase().as_str() {
        "rs" => "Rust",
        "ts" | "tsx" => "TypeScript",
        "js" | "jsx" => "JavaScript",
        "json" => "JSON",
        "md" => "Markdown",
        "html" => "HTML",
        "css" => "CSS",
        "py" => "Python",
        "c" | "h" | "cpp" => "C/C++",
        "toml" => "TOML",
        "yml" | "yaml" => "YAML",
        "sh" => "Shell",
        _ => "Plain Text",
    }
}

struct Doc {
    path: PathBuf,
    text: String,
    dirty: bool,
}

struct Entry {
    path: PathBuf,
    name: String,
    depth: usize,
    is_dir: bool,
}

#[derive(PartialEq)]
enum Panel {
    None,
    Find,
    When,
}

struct App {
    root: PathBuf,
    entries: Vec<Entry>,
    collapsed: std::collections::HashSet<PathBuf>,
    docs: Vec<Doc>,
    active: Option<usize>,
    sidebar: bool,
    dark: bool,
    panel: Panel,
    find_q: String,
    find_r: String,
    find_re: bool,
    find_i: bool,
    find_msg: String,
    when_expr: String,
    when_bind: String,
    when_msg: String,
    palette_open: bool,
    palette_q: String,
    open_path: String,
    open_dialog: bool,
    status: String,
    cursor_line: usize,
    cursor_col: usize,
    utf16_len: usize,
}

impl App {
    fn new(root: PathBuf) -> Self {
        let mut a = Self {
            root: root.clone(),
            entries: Vec::new(),
            collapsed: std::collections::HashSet::new(),
            docs: Vec::new(),
            active: None,
            sidebar: true,
            dark: true,
            panel: Panel::None,
            find_q: String::new(),
            find_r: String::new(),
            find_re: false,
            find_i: true,
            find_msg: String::new(),
            when_expr: "editorTextFocus && editorLanguageId == rust".into(),
            when_bind: "editorTextFocus=true\neditorLanguageId=rust".into(),
            when_msg: String::new(),
            palette_open: false,
            palette_q: String::new(),
            open_path: String::new(),
            open_dialog: false,
            status: "Ready".into(),
            cursor_line: 1,
            cursor_col: 1,
            utf16_len: 0,
        };
        a.refresh_tree();
        if let Some(p) = std::env::args().nth(1) {
            let p = PathBuf::from(p);
            if p.is_file() {
                a.open_doc(&p);
            }
        }
        a
    }

    fn refresh_tree(&mut self) {
        self.entries.clear();
        if let Ok(cwd) = std::env::current_dir() {
            if !self.root.exists() {
                self.root = cwd;
            }
        }
        self.walk(&self.root.clone(), 0);
    }

    fn walk(&mut self, dir: &Path, depth: usize) {
        let mut kids: Vec<PathBuf> = match std::fs::read_dir(dir) {
            Ok(rd) => rd.filter_map(|e| e.ok().map(|e| e.path())).collect(),
            Err(_) => return,
        };
        kids.sort_by_key(|p| (!p.is_dir(), p.file_name().map(|s| s.to_owned())));
        for p in kids {
            let name = p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            if name == "target" || name == ".git" || name == "node_modules" {
                continue;
            }
            let is_dir = p.is_dir();
            let show_children = is_dir && !self.collapsed.contains(&p);
            self.entries.push(Entry { path: p.clone(), name, depth, is_dir });
            if show_children && depth < 3 {
                self.walk(&p, depth + 1);
            }
        }
    }

    fn open_doc(&mut self, path: &Path) {
        if let Some(i) = self.docs.iter().position(|d| d.path == path) {
            self.active = Some(i);
            return;
        }
        match std::fs::read_to_string(path) {
            Ok(text) => {
                self.docs.push(Doc { path: path.to_path_buf(), text, dirty: false });
                self.active = Some(self.docs.len() - 1);
                self.status = format!("Opened {}", path.display());
            }
            Err(e) => self.status = format!("Open failed: {e}"),
        }
    }

    fn save(&mut self, save_as: bool) {
        let Some(i) = self.active else { return; };
        let mut path = self.docs[i].path.clone();
        if save_as || path.as_os_str().is_empty() {
            if self.open_path.trim().is_empty() {
                self.status = "Save As: enter target path in the Open dialog".into();
                self.open_dialog = true;
                return;
            }
            path = PathBuf::from(self.open_path.trim());
            self.docs[i].path = path.clone();
        }
        match std::fs::write(&path, self.docs[i].text.as_bytes()) {
            Ok(_) => {
                self.docs[i].dirty = false;
                self.status = format!("Saved {}", path.display());
            }
            Err(e) => self.status = format!("Save failed: {e}"),
        }
    }

    fn new_doc(&mut self) {
        let n = self.docs.len() + 1;
        self.docs.push(Doc { path: PathBuf::from(format!("untitled-{n}.txt")), text: String::new(), dirty: true });
        self.active = Some(self.docs.len() - 1);
        self.panel = Panel::None;
    }

    fn compile_find(&self) -> Result<regex::Regex, String> {
        let pat = if self.find_re { self.find_q.clone() } else { regex::escape(&self.find_q) };
        regex::RegexBuilder::new(&pat).case_insensitive(self.find_i).multi_line(true).build().map_err(|e| e.to_string())
    }

    fn find_next(&mut self) {
        let Some(i) = self.active else { return; };
        if self.find_q.is_empty() { return; }
        match self.compile_find() {
            Ok(re) => {
                let text = &self.docs[i].text;
                if let Some(m) = re.find(text) {
                    self.find_msg = format!("Match at byte {} len {}", m.start(), m.len());
                    self.cursor_line = text[..m.start()].matches('\n').count() + 1;
                    self.cursor_col = m.start() - text[..m.start()].rfind('\n').map(|x| x + 1).unwrap_or(0) + 1;
                } else {
                    self.find_msg = "No match".into();
                }
            }
            Err(e) => self.find_msg = format!("Regex error: {e}"),
        }
    }

    fn replace_all(&mut self) {
        let Some(i) = self.active else { return; };
        match self.compile_find() {
            Ok(re) => {
                let before = self.docs[i].text.clone();
                let n = re.find_iter(&before).count();
                let out = re.replace_all(&before, self.find_r.as_str()).into_owned();
                if n > 0 {
                    self.docs[i].text = out;
                    self.docs[i].dirty = true;
                }
                self.find_msg = format!("Replaced {n} occurrence(s)");
            }
            Err(e) => self.find_msg = format!("Regex error: {e}"),
        }
    }

    fn eval_when(&mut self) {
        let parsed = match rvscode_config::parse(&self.when_expr) {
            Ok(e) => e,
            Err(e) => {
                self.when_msg = format!("parse error: {e}");
                return;
            }
        };
        let mut ctx = rvscode_config::Context::default();
        for line in self.when_bind.lines() {
            if let Some((k, v)) = line.split_once('=') {
                let v = v.trim();
                let val = if v == "true" {
                    rvscode_config::Value::Bool(true)
                } else if v == "false" {
                    rvscode_config::Value::Bool(false)
                } else if let Ok(n) = v.parse::<f64>() {
                    rvscode_config::Value::Num(n)
                } else {
                    rvscode_config::Value::Str(v.trim_matches('"').to_string())
                };
                ctx.insert(k.trim().to_string(), val);
            }
        }
        self.when_msg = match rvscode_config::eval(&parsed, &ctx) {
            Ok(true) => "true".into(),
            Ok(false) => "false".into(),
            Err(e) => format!("eval error: {e}"),
        };
    }

    fn update_stats(&mut self, cursor_char: usize) {
        let Some(i) = self.active else {
            self.cursor_line = 1;
            self.cursor_col = 1;
            self.utf16_len = 0;
            return;
        };
        let t = &self.docs[i].text;
        let byte = t.char_indices().nth(cursor_char).map(|(b, _)| b).unwrap_or(t.len());
        let before = &t[..byte];
        self.cursor_line = before.matches('\n').count() + 1;
        self.cursor_col = before.rsplit('\n').next().map(|s| s.chars().count()).unwrap_or(0) + 1;
        self.utf16_len = t.chars().map(|c| c.len_utf16()).sum();
    }

    fn commands(&self) -> Vec<(String, String)> {
        vec![
            ("File: New File".into(), "file.new".into()),
            ("File: Open Path...".into(), "file.open".into()),
            ("File: Save".into(), "file.save".into()),
            ("File: Save As...".into(), "file.saveAs".into()),
            ("Edit: Find / Replace".into(), "edit.find".into()),
            ("View: when Expression Evaluator".into(), "view.when".into()),
            ("View: Toggle Sidebar".into(), "view.sidebar".into()),
            ("View: Toggle Light/Dark Theme".into(), "view.theme".into()),
            ("View: Close Active Tab".into(), "tab.close".into()),
            ("Help: About RVSCode GUI".into(), "help.about".into()),
        ]
    }

    fn run_command(&mut self, id: &str) {
        match id {
            "file.new" => self.new_doc(),
            "file.open" => self.open_dialog = true,
            "file.save" => self.save(false),
            "file.saveAs" => self.save(true),
            "edit.find" => self.panel = Panel::Find,
            "view.when" => self.panel = Panel::When,
            "view.sidebar" => self.sidebar = !self.sidebar,
            "view.theme" => self.dark = !self.dark,
            "tab.close" => {
                if let Some(i) = self.active.take() {
                    self.docs.remove(i);
                }
                self.active = if self.docs.is_empty() { None } else { Some(self.docs.len() - 1) };
            }
            "help.about" => self.status = "RVSCode GUI 0.1.0 — Rust (eframe/egui) desktop workbench".into(),
            _ => {}
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.dark { ctx.set_visuals(egui::Visuals::dark()); } else { ctx.set_visuals(egui::Visuals::light()); }

        // 键盘快捷键
        let (ctrl_s, ctrl_f, ctrl_p_shift, ctrl_p) = ctx.input(|i| {
            (
                i.modifiers.command && i.key_pressed(egui::Key::S),
                i.modifiers.command && i.key_pressed(egui::Key::F),
                i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::P),
                i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::P),
            )
        });
        if ctrl_s { self.save(false); }
        if ctrl_f { self.panel = Panel::Find; }
        if ctrl_p_shift || ctrl_p { self.palette_open = true; self.palette_q.clear(); }

        egui::TopBottomPanel::top("menubar").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("New File").clicked() { self.new_doc(); ui.close_menu(); }
                    if ui.button("Open Path...").clicked() { self.open_dialog = true; ui.close_menu(); }
                    if ui.button("Save (Ctrl+S)").clicked() { self.save(false); ui.close_menu(); }
                    if ui.button("Save As...").clicked() { self.save(true); ui.close_menu(); }
                    if ui.button("Exit").clicked() { ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
                });
                ui.menu_button("Edit", |ui| {
                    if ui.button("Find / Replace (Ctrl+F)").clicked() { self.panel = Panel::Find; ui.close_menu(); }
                });
                ui.menu_button("View", |ui| {
                    if ui.button("Command Palette (Ctrl+Shift+P)").clicked() { self.palette_open = true; ui.close_menu(); }
                    if ui.button("when Evaluator").clicked() { self.panel = Panel::When; ui.close_menu(); }
                    if ui.button("Toggle Sidebar").clicked() { self.sidebar = !self.sidebar; ui.close_menu(); }
                    if ui.button("Toggle Theme").clicked() { self.dark = !self.dark; ui.close_menu(); }
                });
                ui.menu_button("Help", |ui| {
                    if ui.button("About").clicked() { self.status = "RVSCode GUI 0.1.0 — eframe/egui".into(); ui.close_menu(); }
                });
            });
        });

        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                let name = self.active.map(|i| self.docs[i].path.display().to_string()).unwrap_or_else(|| "No file".into());
                ui.label(format!("  {name}"));
                ui.separator();
                ui.label(lang_for(&name));
                ui.separator();
                ui.label(format!("Ln {}, Col {}", self.cursor_line, self.cursor_col));
                ui.separator();
                ui.label(format!("UTF-16 {}", self.utf16_len));
                ui.separator();
                ui.label(&self.status);
            });
        });

        egui::SidePanel::left("activity").exact_width(36.0).show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(4.0);
                if ui.button("F").on_hover_text("Explorer").clicked() { self.sidebar = !self.sidebar; }
                if ui.button("Q").on_hover_text("Find").clicked() { self.panel = Panel::Find; }
                if ui.button("W").on_hover_text("when Evaluator").clicked() { self.panel = Panel::When; }
                if ui.button("T").on_hover_text("Toggle Theme").clicked() { self.dark = !self.dark; }
            });
        });

        if self.sidebar {
            egui::SidePanel::left("explorer").resizable(true).default_width(230.0).show(ctx, |ui| {
                ui.heading("Explorer");
                ui.label(self.root.display().to_string());
                ui.separator();
                egui::ScrollArea::vertical().show(ui, |ui| {
                    let entries: Vec<(PathBuf, String, usize, bool)> = self.entries.iter().map(|e| (e.path.clone(), e.name.clone(), e.depth, e.is_dir)).collect();
                    for (path, name, depth, is_dir) in entries {
                        ui.horizontal(|ui| {
                            ui.add_space(depth as f32 * 10.0);
                            let label = if is_dir {
                                let open = !self.collapsed.contains(&path);
                                format!("{} {}/", if open { "v" } else { ">" }, name)
                            } else {
                                format!("  {name}")
                            };
                            let resp = ui.selectable_label(!is_dir && self.active.map(|i| self.docs[i].path == path).unwrap_or(false), label);
                            if resp.clicked() {
                                if is_dir {
                                    if self.collapsed.contains(&path) { self.collapsed.remove(&path); } else { self.collapsed.insert(path.clone()); }
                                    self.refresh_tree();
                                } else {
                                    self.open_doc(&path);
                                }
                            }
                        });
                    }
                });
            });
        }

        egui::TopBottomPanel::bottom("panel").resizable(true).default_height(140.0).show(ctx, |ui| {
            match self.panel {
                Panel::None => {
                    ui.horizontal(|ui| { ui.label("Panel: press Ctrl+P / Ctrl+Shift+P for palette, Ctrl+F for find, or View > when Evaluator."); });
                }
                Panel::Find => {
                    ui.horizontal(|ui| {
                        ui.label("Find");
                        ui.text_edit_singleline(&mut self.find_q);
                        ui.checkbox(&mut self.find_re, "Regex");
                        ui.checkbox(&mut self.find_i, "Ignore case");
                        if ui.button("Find Next").clicked() { self.find_next(); }
                    });
                    ui.horizontal(|ui| {
                        ui.label("Replace");
                        ui.text_edit_singleline(&mut self.find_r);
                        if ui.button("Replace All").clicked() { self.replace_all(); }
                        ui.label(&self.find_msg);
                    });
                }
                Panel::When => {
                    ui.horizontal(|ui| {
                        ui.label("when");
                        ui.text_edit_singleline(&mut self.when_expr);
                        if ui.button("Evaluate").clicked() { self.eval_when(); }
                        ui.label(&self.when_msg);
                    });
                    ui.label("Bindings (key=value per line):");
                    ui.add(egui::TextEdit::multiline(&mut self.when_bind).desired_rows(3).desired_width(f32::INFINITY));
                }
            }
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            // 标签栏
            let mut close_idx: Option<usize> = None;
            egui::ScrollArea::horizontal().id_source("tabs").show(ui, |ui| {
                ui.horizontal(|ui| {
                    let count = self.docs.len();
                    for i in 0..count {
                        let name = self.docs[i].path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "untitled".into());
                        let title = if self.docs[i].dirty { format!("{name} *") } else { name };
                        if ui.selectable_label(self.active == Some(i), title).clicked() { self.active = Some(i); }
                        if ui.button("x").clicked() { close_idx = Some(i); }
                    }
                });
            });
            if let Some(i) = close_idx {
                self.docs.remove(i);
                self.active = if self.docs.is_empty() { None } else { Some(self.docs.len().min(i + 1) - 1) };
            }
            ui.separator();

            if let Some(i) = self.active {
                let line_count = self.docs[i].text.lines().count().max(1);
                let width = ui.available_width();
                egui::ScrollArea::both().show(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        let mut nums = String::new();
                        for n in 1..=line_count { nums.push_str(&format!("{n:>4}\n")); }
                        ui.add(egui::Label::new(egui::RichText::new(nums).monospace().color(egui::Color32::GRAY)));
                        let out = egui::TextEdit::multiline(&mut self.docs[i].text)
                            .code_editor()
                            .desired_width(width - 70.0)
                            .desired_rows(line_count.max(20))
                            .show(ui);
                        if out.response.changed() { self.docs[i].dirty = true; }
                        if out.response.has_focus() {
                            if let Some(range) = out.cursor_range {
                                self.update_stats(range.primary.ccursor.index);
                            }
                        }
                    });
                });
            } else {
                ui.centered_and_justified(|ui| {
                    ui.label("RVSCode GUI — open a file from Explorer or File > Open Path (Ctrl+Shift+P for commands)");
                });
            }
        });

        // 命令面板浮层
        if self.palette_open {
            egui::Window::new("Command Palette").collapsible(false).resizable(false).anchor(egui::Align2::CENTER_TOP, [0.0, 60.0]).show(ctx, |ui| {
                let inp = ui.add(egui::TextEdit::singleline(&mut self.palette_q).hint_text("Type a command..."));
                inp.request_focus();
                let q = self.palette_q.to_lowercase();
                let cmds = self.commands();
                let mut pick: Option<String> = None;
                egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                    for (label, id) in cmds {
                        if q.is_empty() || label.to_lowercase().contains(&q) {
                            if ui.button(label).clicked() { pick = Some(id); }
                        }
                    }
                });
                if let Some(id) = pick { self.palette_open = false; self.run_command(&id); }
                if ui.input(|i| i.key_pressed(egui::Key::Escape)) { self.palette_open = false; }
            });
        }

        // 打开/另存路径输入窗
        if self.open_dialog {
            egui::Window::new("Open / Save Path").collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                ui.label("File path (absolute or relative):");
                let inp = ui.add(egui::TextEdit::singleline(&mut self.open_path).desired_width(420.0));
                inp.request_focus();
                ui.horizontal(|ui| {
                    if ui.button("Open").clicked() {
                        let p = PathBuf::from(self.open_path.trim());
                        self.open_doc(&p);
                        self.open_dialog = false;
                    }
                    if ui.button("Save Current To").clicked() {
                        self.save(true);
                        self.open_dialog = false;
                    }
                    if ui.button("Cancel").clicked() { self.open_dialog = false; }
                });
            });
        }
    }
}


/// 加载系统 CJK 字体作为回退（Linux Noto/文泉驿，Windows 微软雅黑），无字体时保持默认。
fn setup_fonts(ctx: &egui::Context) {
    let candidates = [
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Medium.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
        "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf",
        "C:\\Windows\\Fonts\\msyh.ttc",
        "C:\\Windows\\Fonts\\simhei.ttf",
        "/System/Library/Fonts/PingFang.ttc",
    ];
    let bytes = candidates.iter().find_map(|p| std::fs::read(p).ok());
    if let Some(bytes) = bytes {
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert("cjk".to_owned(), egui::FontData::from_owned(bytes));
        for fam in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            fonts.families.entry(fam).or_default().push("cjk".to_owned());
        }
        ctx.set_fonts(fonts);
    }
}

fn main() -> eframe::Result<()> {
    let root = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1280.0, 800.0]).with_title("RVSCode GUI 0.1.0"),
        ..Default::default()
    };
    eframe::run_native("RVSCode GUI 0.1.0", options, Box::new(move |cc| { setup_fonts(&cc.egui_ctx); Ok(Box::new(App::new(root.clone()))) }))
}

#[allow(dead_code)]
fn _unused(_: BTreeMap<String, String>) {}
