# RVSCode 第八轮记录：Windows GUI 实机验证与分发包更新（2026-12-30）

## 一、Windows GUI exe 产出
- 交叉编译目标 `x86_64-pc-windows-gnu`，链接器 `rust-lld` + `link-self-contained=yes`，补 mingw 运行库目录与 `x86_64-w64-mingw32-dlltool`（binutils 2.38 解包）。
- 源码首行加 `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`，产物为 GUI 子系统，不弹控制台窗口。
- 产物：`rvscode-gui.exe` 14,749,696 字节，PE32+ GUI 子系统，仅导入 Windows 系统 DLL（OPENGL32/GDI32/user32/ole32/dwmapi/imm32/uxtheme/shlwapi/ADVAPI32 及 ucrt api-set）。

## 二、Windows 实机验证（LISHANGRU，Windows）
- 下载 exe 长度 14,749,696 一致；`Start-Process rvscode-gui.exe script.txt`，6 秒后进程存活（exited=False，工作集 152MB）。
- `EnumWindows` 枚举到可见窗口：类主窗 `hwnd=10227470`，`rect=192,192,1810,1239`，标题 `RVSCode GUI 0.1.0`。
- `PrintWindow(PW_RENDERFULLCONTENT)` 抓取窗口 1618×1047，画面确认：标题栏、菜单 File/Edit/View/Help、活动栏、Explorer 目录树、`script.txt` 标签、行号 1–9 编辑区、状态栏（Ln 1, Col 1, UTF-16 0, Plain Text）。
- 截图：`reports/evidence/gui-win-screenshot.png`；原始记录：`reports/evidence/windows-gui-test.txt`（截图文件未入库二进制，见分发包）。

## 三、分发包
- `dist/win64/` 增补 `rvscode-gui.exe` 与更新后的 `使用说明.txt`；`RVSCode-0.1.0-win64.zip` 重打（5,917,315 字节，含 CLI+GUI）。
- `dist/SHA256SUMS.txt` 重算（win zip、linux tar、web html、win64 CLI+GUI、linux CLI+GUI）。
- Linux tar 已含 `rvscode-gui`；网页版 `rvscode-web-0.1.0.html` 不变。

## 四、如实差距
- 三端产物（Windows exe / Linux / 网页版）均已产出并实机跑通 GUI 或 CLI。
- 距 1:1 全量复刻仍远：API 覆盖 10/758（1.32%），无扩展宿主/Node 运行时、LSP/DAP、内嵌终端、SCM、远程开发、签名安装包、Beta 外测。验收结论仍为**不通过**。
