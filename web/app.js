// RVSCode Web 0.1.0 — 单文件网页版编辑器前端逻辑。
// 后端能力（when 子句求值、正则测试、UTF-16 统计）由内嵌 wasm（rvscode-config / rvscode-regex）提供。
(function () {
  "use strict";
  const LS_KEY = "rvscode.web.v1";
  let wasm = null, mem = null, W = null;

  // ---------- wasm ----------
  async function initWasm() {
    const bin = Uint8Array.from(atob(window.RVSCode_WASM_B64), c => c.charCodeAt(0));
    const { instance } = await WebAssembly.instantiate(bin, {});
    W = instance.exports;
    mem = W.memory;
    return W.rvscode_version();
  }
  function callWasm(fn, ...strs) {
    const bufs = strs.map(s => {
      const b = new TextEncoder().encode(s);
      const p = W.rvscode_alloc(b.length);
      new Uint8Array(mem.buffer, p, b.length).set(b);
      return [p, b.length];
    });
    const r = W[fn](...bufs.flat());
    const p = W.rvscode_result_ptr(), l = W.rvscode_result_len();
    const out = new TextDecoder().decode(new Uint8Array(mem.buffer, p, l));
    for (const [p2, l2] of bufs) W.rvscode_free(p2, l2);
    return { r, out };
  }

  // ---------- 状态 ----------
  const state = {
    files: {},          // path -> content
    dirs: new Set(["src"]),
    tabs: [],           // [{path}]
    active: null,
    expanded: new Set(["."]),
    theme: "dark",
    left: true,
    panel: "none",      // none | find | when
    handleMap: {},      // path -> FileSystemFileHandle（本地目录模式）
    rootHandle: null,
    dirty: new Set(),
    language: {},
  };

  const $ = s => document.querySelector(s);
  const el = (tag, cls, text) => { const e = document.createElement(tag); if (cls) e.className = cls; if (text != null) e.textContent = text; return e; };

  function langFor(path) {
    const ext = (path.split(".").pop() || "").toLowerCase();
    return ({ rs: "rust", ts: "typescript", tsx: "typescriptreact", js: "javascript", jsx: "javascriptreact", json: "json", md: "markdown", html: "html", css: "css", py: "python", c: "c", cpp: "cpp", h: "c", toml: "toml", yml: "yaml", yaml: "yaml", sh: "shellscript", txt: "plaintext" })[ext] || "plaintext";
  }

  function saveLocal() {
    try {
      localStorage.setItem(LS_KEY, JSON.stringify({
        files: state.files, dirs: [...state.dirs], tabs: state.tabs.map(t => t.path),
        active: state.active, theme: state.theme, left: state.left,
      }));
    } catch (e) { /* 配额溢出时忽略 */ }
  }
  function loadLocal() {
    try {
      const d = JSON.parse(localStorage.getItem(LS_KEY) || "null");
      if (d && d.files) Object.assign(state, {
        files: d.files, dirs: new Set(d.dirs || []), tabs: (d.tabs || []).map(p => ({ path: p })),
        active: d.active, theme: d.theme || "dark", left: d.left !== false,
      });
    } catch (e) { /* 损坏则忽略 */ }
  }

  const seed = {
    "README.md": "# RVSCode Web 0.1.0\n\n网页版编辑器：文件树、多标签、查找替换（wasm 正则）、命令面板、when 表达式求值。\n\n- Ctrl+S 保存\n- Ctrl+P 快速打开\n- Ctrl+Shift+P 命令面板\n- Ctrl+F 查找 / Ctrl+H 替换\n",
    "src/main.rs": "fn main() {\n    let msg = \"hello RVSCode\";\n    println!(\"{}\", msg);\n}\n",
    "src/util.rs": "pub fn add(a: i64, b: i64) -> i64 {\n    a + b\n}\n",
  };

  // ---------- 渲染 ----------
  function renderTabs() {
    const bar = $("#tabs"); bar.innerHTML = "";
    state.tabs.forEach(t => {
      const tab = el("div", "tab" + (t.path === state.active ? " active" : "") + (state.dirty.has(t.path) ? " dirty" : ""));
      tab.append(el("span", "tab-name", t.path.split("/").pop()));
      const x = el("button", "tab-close", "×");
      x.title = "关闭";
      x.onclick = ev => { ev.stopPropagation(); closeTab(t.path); };
      tab.append(x);
      tab.onclick = () => activate(t.path);
      bar.append(tab);
    });
  }

  function renderExplorer() {
    const tree = $("#tree"); tree.innerHTML = "";
    const paths = Object.keys(state.files).sort();
    const children = parent => {
      const dirs = [...state.dirs].filter(d => (parent === "." ? !d.includes("/") : d.startsWith(parent + "/") && !d.slice(parent.length + 1).includes("/")));
      const files = paths.filter(f => { const p = f.includes("/") ? f.slice(0, f.lastIndexOf("/")) : "."; return p === parent; });
      return { dirs, files };
    };
    const walk = (parent, depth, container) => {
      const { dirs, files } = children(parent);
      dirs.forEach(d => {
        const row = el("div", "row dir");
        row.style.paddingLeft = (8 + depth * 12) + "px";
        const open = state.expanded.has(d);
        row.append(el("span", "chev", open ? "▾" : "▸"), el("span", "ico", "📁"), el("span", "name", d.split("/").pop()));
        row.onclick = () => { open ? state.expanded.delete(d) : state.expanded.add(d); renderExplorer(); };
        container.append(row);
        if (open) walk(d, depth + 1, container);
      });
      files.forEach(f => {
        const row = el("div", "row file" + (f === state.active ? " active" : ""));
        row.style.paddingLeft = (20 + depth * 12) + "px";
        row.append(el("span", "ico", "📄"), el("span", "name", f.split("/").pop()));
        row.onclick = () => activate(f);
        container.append(row);
      });
    };
    walk(".", 0, tree);
    $("#root-name").textContent = state.rootHandle ? state.rootHandle.name : "虚拟工作区";
  }

  function updateStatus() {
    const ta = $("#editor");
    const lines = ta.value.split("\n");
    const pos = ta.selectionStart;
    const before = ta.value.slice(0, pos);
    const ln = before.split("\n").length;
    const col = before.length - before.lastIndexOf("\n");
    let utf16 = "?", loc = "?";
    if (W) {
      const s = callWasm("rvscode_text_stats", ta.value);
      loc = s.out.split(",")[0];
      utf16 = s.out.split(",")[1];
    }
    $("#status-left").textContent = state.active || "无文件";
    $("#status-lang").textContent = state.active ? langFor(state.active) : "-";
    $("#status-pos").textContent = `行 ${ln}，列 ${col}（共 ${loc} 行）`;
    $("#status-enc").textContent = "UTF-8  UTF-16 单元 " + utf16;
    $("#status-eng").textContent = W ? "wasm 引擎就绪" : "wasm 未加载";
  }

  function render() {
    document.body.classList.toggle("light", state.theme === "light");
    $("#sidebar").style.display = state.left ? "" : "none";
    renderTabs(); renderExplorer();
    const ta = $("#editor");
    if (state.active != null) ta.value = state.files[state.active] ?? "";
    else ta.value = "";
    updateStatus();
  }

  // ---------- 文件操作 ----------
  function activate(path) {
    if (!(path in state.files)) state.files[path] = "";
    if (!state.tabs.some(t => t.path === path)) state.tabs.push({ path });
    state.active = path;
    $("#editor").readOnly = false;
    render(); saveLocal();
    $("#editor").focus();
  }
  function closeTab(path) {
    state.tabs = state.tabs.filter(t => t.path !== path);
    if (state.active === path) state.active = state.tabs.length ? state.tabs[state.tabs.length - 1].path : null;
    render(); saveLocal();
  }
  async function saveCurrent(asNew) {
    if (state.active == null) return;
    const content = $("#editor").value;
    state.files[state.active] = content;
    state.dirty.delete(state.active);
    const h = state.handleMap[state.active];
    if (h) {
      const w = await h.createWritable();
      await w.write(content); await w.close();
    }
    if (asNew || (!h && !state.rootHandle)) {
      if (asNew) {
        const name = prompt("另存为（路径）", state.active || "untitled.txt");
        if (!name) return;
        state.files[name] = content; state.active = name; state.dirty.delete(name);
        if (!state.tabs.some(t => t.path === name)) state.tabs.push({ path: name });
      } else {
        const blob = new Blob([content], { type: "text/plain" });
        const a = el("a"); a.href = URL.createObjectURL(blob); a.download = state.active.split("/").pop() || "file.txt"; a.click();
        setTimeout(() => URL.revokeObjectURL(a.href), 2000);
      }
    }
    render(); saveLocal();
    toast("已保存 " + state.active);
  }
  async function openFolder() {
    if (!window.showDirectoryPicker) { toast("当前浏览器不支持目录打开，使用虚拟工作区"); return; }
    try {
      const root = await window.showDirectoryPicker();
      state.rootHandle = root; state.files = {}; state.dirs = new Set(); state.handleMap = {}; state.tabs = []; state.active = null;
      async function walk(dir, prefix) {
        for await (const [name, h] of dir.entries()) {
          if (name === "node_modules" || name === ".git" || name === "target") continue;
          const path = prefix ? prefix + "/" + name : name;
          if (h.kind === "directory") { state.dirs.add(path); await walk(h, path); }
          else if (h.kind === "file" && h.size < 1048576) {
            const f = await h.getFile();
            state.files[path] = await f.text(); state.handleMap[path] = h;
          }
        }
      }
      await walk(root, "");
      state.expanded = new Set([...state.dirs].filter(d => !d.includes("/")));
      render(); saveLocal(); toast("已打开目录 " + root.name + "（" + Object.keys(state.files).length + " 个文件）");
    } catch (e) { toast("打开目录取消或失败：" + e.message); }
  }
  function newFile() {
    const name = prompt("新建文件（路径）", "untitled.txt");
    if (!name) return;
    const parts = name.split("/");
    for (let i = 1; i < parts.length; i++) state.dirs.add(parts.slice(0, i).join("/"));
    state.files[name] = ""; activate(name); saveLocal();
  }

  // ---------- 命令面板 / 快速打开 ----------
  const commands = [
    { id: "file.new", label: "文件: 新建文件", run: newFile },
    { id: "file.openFolder", label: "文件: 打开本地文件夹", run: openFolder },
    { id: "file.save", label: "文件: 保存", run: () => saveCurrent(false) },
    { id: "file.saveAs", label: "文件: 另存为", run: () => saveCurrent(true) },
    { id: "view.toggleTheme", label: "视图: 切换浅色/深色主题", run: () => { state.theme = state.theme === "dark" ? "light" : "dark"; render(); saveLocal(); } },
    { id: "view.toggleSidebar", label: "视图: 切换侧栏", run: () => { state.left = !state.left; render(); saveLocal(); } },
    { id: "edit.find", label: "编辑: 查找", run: () => showPanel("find") },
    { id: "edit.replace", label: "编辑: 替换", run: () => showPanel("find") },
    { id: "view.when", label: "视图: when 表达式求值", run: () => showPanel("when") },
    { id: "tab.close", label: "视图: 关闭当前标签", run: () => state.active && closeTab(state.active) },
    { id: "file.reset", label: "文件: 重置为示例工程", run: resetDemo },
  ];
  function resetDemo() {
    if (!confirm("清空当前虚拟工作区并恢复示例工程？")) return;
    state.files = { ...seed }; state.dirs = new Set(["src"]); state.tabs = []; state.active = null; state.dirty.clear(); state.handleMap = {}; state.rootHandle = null;
    render(); saveLocal();
  }
  let paletteMode = "commands", paletteItems = [], paletteSel = 0;
  function openPalette(mode) {
    paletteMode = mode || "commands";
    const ov = $("#palette-overlay"); ov.style.display = "flex";
    const inp = $("#palette-input");
    inp.value = paletteMode === "commands" ? ">" : "";
    inp.placeholder = paletteMode === "commands" ? "输入命令" : "输入文件名";
    inp.focus();
    filterPalette();
  }
  function closePalette() { $("#palette-overlay").style.display = "none"; }
  function filterPalette() {
    const q = $("#palette-input").value.replace(/^[>@#:]\s*/, "").toLowerCase();
    if (paletteMode === "commands") {
      paletteItems = commands.filter(c => c.label.toLowerCase().includes(q));
    } else {
      paletteItems = Object.keys(state.files).filter(f => f.toLowerCase().includes(q)).sort().map(p => ({ id: p, label: p, run: () => activate(p) }));
    }
    paletteSel = 0;
    const box = $("#palette-list"); box.innerHTML = "";
    paletteItems.slice(0, 50).forEach((c, i) => {
      const row = el("div", "palette-item" + (i === paletteSel ? " sel" : ""));
      row.append(el("span", "pi-label", c.label), el("span", "pi-id", c.id));
      row.onclick = () => { closePalette(); c.run(); };
      box.append(row);
    });
  }
  function paletteKey(e) {
    if (e.key === "ArrowDown") { paletteSel = Math.min(paletteSel + 1, paletteItems.length - 1); filterPaletteRender(); e.preventDefault(); }
    else if (e.key === "ArrowUp") { paletteSel = Math.max(paletteSel - 1, 0); filterPaletteRender(); e.preventDefault(); }
    else if (e.key === "Enter") { const c = paletteItems[paletteSel]; closePalette(); if (c) c.run(); e.preventDefault(); }
    else if (e.key === "Escape") closePalette();
  }
  function filterPaletteRender() {
    const rows = [...document.querySelectorAll("#palette-list .palette-item")];
    rows.forEach((r, i) => r.classList.toggle("sel", i === paletteSel));
    if (rows[paletteSel]) rows[paletteSel].scrollIntoView({ block: "nearest" });
  }

  // ---------- 查找替换 ----------
  let lastRegexError = "";
  function buildSearch() {
    const q = $("#find-q").value, useRe = $("#find-re").checked, ci = $("#find-i").checked, ml = $("#find-m").checked;
    const pat = useRe ? q : q.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
    const flags = (ci ? "i" : "") + (ml ? "m" : "") + "g";
    try { return new RegExp(pat, flags); } catch (e) { lastRegexError = e.message; return null; }
  }
  function doFind() {
    const q = $("#find-q").value; if (!q) return;
    const ta = $("#editor"), re = buildSearch();
    if (!re) { $("#find-info").textContent = "正则错误：" + lastRegexError; return; }
    re.lastIndex = ta.selectionEnd;
    let m = re.exec(ta.value);
    if (!m) { re.lastIndex = 0; m = re.exec(ta.value); }
    if (m) { ta.focus(); ta.setSelectionRange(m.index, m.index + m[0].length); $("#find-info").textContent = "匹配于偏移 " + m.index + "，长度 " + m[0].length; }
    else $("#find-info").textContent = "未找到";
  }
  function doReplace(all) {
    const ta = $("#editor"), re = buildSearch();
    if (!re) { $("#find-info").textContent = "正则错误：" + lastRegexError; return; }
    const rep = $("#find-r").value.replace(/\$(\d)/g, "$$$1");
    let n = 0; const out = ta.value.replace(re, (...a) => { n++; return rep.replace(/\$(\d)/g, (_, d) => a[+d] ?? ""); });
    if (n) { ta.value = out; state.files[state.active] = out; state.dirty.add(state.active); renderTabs(); }
    $("#find-info").textContent = "已替换 " + n + " 处";
  }

  function showPanel(which) {
    state.panel = which;
    $("#panel").style.display = "block";
    $("#panel-find").style.display = which === "find" ? "" : "none";
    $("#panel-when").style.display = which === "when" ? "" : "none";
    if (which === "find") $("#find-q").focus();
  }
  function hidePanel() { state.panel = "none"; $("#panel").style.display = "none"; $("#editor").focus(); }
  function evalWhenPanel() {
    const expr = $("#when-expr").value.trim();
    const bind = $("#when-bind").value;
    if (!W) { $("#when-out").textContent = "wasm 未加载"; return; }
    const r = callWasm("rvscode_when", expr, bind);
    $("#when-out").textContent = (r.r === 1 ? "true" : r.r === 0 ? "false" : "错误") + " — " + r.out;
    $("#when-out").className = r.r === 1 ? "ok" : r.r === 0 ? "warn" : "err";
  }

  // ---------- 编辑器交互 ----------
  function onEditorInput() {
    if (state.active == null) return;
    state.files[state.active] = $("#editor").value;
    if (!state.dirty.has(state.active)) { state.dirty.add(state.active); renderTabs(); }
    updateStatus(); saveLocal();
  }
  function onEditorKey(e) {
    const ta = e.target;
    if (e.ctrlKey && e.key.toLowerCase() === "s") { e.preventDefault(); saveCurrent(false); return; }
    if (e.ctrlKey && e.shiftKey && e.key.toLowerCase() === "p") { e.preventDefault(); openPalette("commands"); return; }
    if (e.ctrlKey && e.key.toLowerCase() === "p") { e.preventDefault(); openPalette("files"); return; }
    if (e.ctrlKey && e.key.toLowerCase() === "f") { e.preventDefault(); showPanel("find"); return; }
    if (e.ctrlKey && e.key.toLowerCase() === "h") { e.preventDefault(); showPanel("find"); return; }
    if (e.ctrlKey && e.key.toLowerCase() === "b") { e.preventDefault(); state.left = !state.left; render(); saveLocal(); return; }
    if (e.key === "Tab") {
      e.preventDefault();
      const s = ta.selectionStart, t = ta.selectionEnd;
      ta.setRangeText("    ", s, t, "end");
      onEditorInput(); return;
    }
    if (e.key === "Enter") {
      const s = ta.selectionStart, before = ta.value.slice(0, s);
      const line = before.slice(before.lastIndexOf("\n") + 1);
      const indent = (line.match(/^\s*/) || [""])[0];
      const extra = /[{(:]\s*$/.test(line) ? "    " : "";
      e.preventDefault();
      ta.setRangeText("\n" + indent + extra, s, ta.selectionEnd, "end");
      onEditorInput();
    }
  }
  let toastTimer = null;
  function toast(msg) {
    let t = $("#toast");
    t.textContent = msg; t.classList.add("show");
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => t.classList.remove("show"), 2200);
  }

  // ---------- 启动 ----------
  async function boot() {
    loadLocal();
    if (!Object.keys(state.files).length) {
      state.files = { ...seed }; state.dirs = new Set(["src"]); state.tabs = []; state.active = null;
    }
    state.expanded = new Set([...state.dirs].filter(d => !d.includes("/")));
    try { await initWasm(); } catch (e) { console.error("wasm 初始化失败", e); }
    render();
    if (!state.active && state.tabs.length) activate(state.tabs[0].path);

    $("#editor").addEventListener("input", onEditorInput);
    $("#editor").addEventListener("keydown", onEditorKey);
    $("#editor").addEventListener("click", updateStatus);
    $("#editor").addEventListener("keyup", updateStatus);
    $("#btn-save").onclick = () => saveCurrent(false);
    $("#btn-open").onclick = openFolder;
    $("#btn-new").onclick = newFile;
    $("#btn-palette").onclick = () => openPalette("commands");
    $("#btn-find").onclick = () => showPanel("find");
    $("#btn-when").onclick = () => showPanel("when");
    $("#btn-theme").onclick = () => { state.theme = state.theme === "dark" ? "light" : "dark"; render(); saveLocal(); };
    $("#btn-side").onclick = () => { state.left = !state.left; render(); saveLocal(); };
    $("#find-next").onclick = doFind;
    $("#find-replace").onclick = () => doReplace(false);
    $("#find-all").onclick = () => doReplace(true);
    $("#find-close").onclick = hidePanel;
    $("#panel-close").onclick = hidePanel;
    $("#when-run").onclick = evalWhenPanel;
    $("#find-q").addEventListener("keydown", e => { if (e.key === "Enter") { e.preventDefault(); doFind(); } if (e.key === "Escape") hidePanel(); });
    $("#palette-input").addEventListener("input", filterPalette);
    $("#palette-input").addEventListener("keydown", paletteKey);
    $("#palette-overlay").addEventListener("mousedown", e => { if (e.target.id === "palette-overlay") closePalette(); });
    window.addEventListener("beforeunload", saveLocal);
  }
  document.addEventListener("DOMContentLoaded", boot);
})();
