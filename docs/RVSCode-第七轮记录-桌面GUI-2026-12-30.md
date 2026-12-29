# RVSCode 第七轮记录：桌面 GUI 工作台（2026-12-30）

新增 `crates/rvscode-gui`（eframe/egui 0.29，glow 渲染，x11+wayland），产出原生桌面窗口程序 `rvscode-gui`（Linux x64，13.0MB）。

实现功能（对齐 VSCode 工作台起步形态）：
- 菜单栏 File / Edit / View / Help（New/Open Path/Save/Save As/Exit；Find/Replace；Command Palette/when Evaluator/Toggle Sidebar/Toggle Theme；About）
- 活动栏（Explorer/Find/when/Theme 四个入口）与可折叠资源管理器（真实目录树，过滤 target/.git/node_modules，深度 3）
- 多标签页（脏标记 `*`、关闭按钮）
- 编辑器：行号 + 等宽代码编辑区（`TextEdit::code_editor`），Ctrl+S 保存、Ctrl+F 查找、Ctrl+P / Ctrl+Shift+P 命令面板
- 底部面板：查找/替换（`regex` crate：正则/忽略大小写/全部替换并计数）；when 表达式求值（`rvscode-config` 真值/比较/`in` 语义）
- 状态栏：活动文件、语言识别、Ln/Col、UTF-16 单元数、状态消息
- 系统 CJK 字体回退（Noto Sans CJK / 微软雅黑 / 文泉驿 / PingFang），中文正常渲染
- 深浅主题即时切换

实测（Xvfb 1400×900，LIBGL_ALWAYS_SOFTWARE=1）：
- 启动加载 `crates/rvscode-gui/src/main.rs`，窗口标题 `RVSCode GUI 0.1.0`，文件树/标签/行号/编辑器/面板/状态栏全部渲染，中文注释正常显示，无崩溃。
- 截图：`reports/evidence/gui-screenshot.png`。

Windows GUI 交叉编译：本次未产出（winit 依赖链在 windows-gnu 目标触发 rustc 调用 `x86_64-w64-mingw32-dlltool`，本机无该 Linux 版工具；Windows CLI exe 已实机验证）。

**差距（如实）**：GUI 为 egui 实现的基础工作台，无扩展宿主/Node 运行时、无 LSP/DAP/内嵌终端/SCM、无语法高亮与主题插件、无 UI 像素差分；不是 VSCode 1:1 全量复刻。验收结论按方案仍为**不通过**。
