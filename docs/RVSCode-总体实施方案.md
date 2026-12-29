# RVSCode 总体实施方案

**项目代号**：RVSCode（Rust Rewrite of Visual Studio Code）
**文档版本**：v1.0（2026-12-29）
**对标基线**：Code-OSS `main` 分支冻结快照，建议取 2026-12 最新稳定版对应的 commit，下文以 `BASELINE` 代称
**编制**：RVSCode 总体组
**密级**：内部

---

## 一、任务与边界

### 1.1 任务定义

以 Code-OSS 开源仓库为唯一对照源，用 Rust 重写编辑器内核与工作台，完整复原其功能面与扩展生态；外部行为、文件格式、API 契约以 VSCode 为黄金基准，逐项对标，不降级、不删项。

### 1.2 基线事实（决定打法，先列清）

| 项 | 数据 | 来源 |
|---|---|---|
| 仓库规模 | 约 140 万行代码，5,700+ 源文件，97% TypeScript | OpenHub、ReadOSS |
| 提交强度 | 12 个月 12,932 次提交，321 名贡献者 | OpenHub（2025-09 统计） |
| 生态规模 | Marketplace 扩展 > 100,000 个（语言 36,000 / 代码段 19,000 / 格式化 13,000 / 检查 13,000 / 调试 9,400） | Microsoft 2025-05 官方博客 |
| 扩展机制 | 扩展运行在独立扩展宿主（Node.js 子进程，或 WebWorker），经 RPC 与工作台通信，协议定义于 `extHost.protocol.ts`（`MainThread*Shape` ↔ `ExtHost*Shape` 成对接口） | 官方扩展宿主文档、源码剖析 |
| 技术底座 | Electron（Chromium + Node.js）、Monaco 编辑器、xterm.js、ripgrep、TextMate 语法引擎 | Code-OSS 源码 |

**结论**：这是一次"百万行级、双语言栈、强生态耦合"的整体搬迁，不是新写一个编辑器。任何"一行不改、纯 Rust 重写"的说法都不成立，必须按 1.3 的工程定义执行。

### 1.3 工程定义：什么叫"Rust 重写 1:1 全量复刻"

拆成四层，逐层锁定口径：

1. **界面与工作台（Rust 全量）**：窗口、布局、编辑器渲染、面板、侧栏、状态栏、命令系统、设置、键位、主题，全部 Rust 自绘，不嵌 Chromium 做 UI。
2. **编辑器内核与子系统（Rust 全量）**：文本模型、语法、搜索、文件系统、LSP 客户端、DAP 客户端、终端、SCM、任务、远程服务端，全部 Rust。
3. **扩展宿主（Rust 进程 + Node.js 兼容运行时）**：扩展是 JS/TS，依赖 npm 生态、Node API、原生 `.node` 模块，**不能改写成 Rust**。做法：宿主进程由 Rust 拉起，内部跑 JS 运行时（先期子进程 Node，后期评估内嵌 V8/libnode），`vscode` 模块由 TypeScript 兼容层实现，经 RPC 调 Rust 工作台。这是保证 10 万扩展可运行的唯一现实路径。**此层不叫"用 Rust 重写"，叫"用 Rust 重构宿主、保留 JS 执行面"。**
4. **Webview 渲染（嵌入系统浏览器引擎）**：扩展的 Webview、Notebook 输出、Markdown 预览依赖 HTML/CSS。Rust 侧只做容器与消息桥，渲染交给系统 WebView2 / WKWebView / WebKitGTK，或捆绑 CEF。

**口径**：第 1、2 层 100% Rust；第 3、4 层为"Rust 主导 + 必要外部运行时"，写进验收基线。

### 1.4 不可复刻清单（开源边界之外，须另行签认）

| 项 | 性质 | 处置 |
|---|---|---|
| Marketplace 服务端、扩展签名与审核 | 微软闭源服务 | 接入 Open VSX（Apache-2.0），或自建市场；保留 `.vsix` 本地安装通道 |
| Remote-SSH / Containers / WSL 扩展 | 微软专有许可 | 自研等价远程架构（见 4.7） |
| Pylance、C/C++、C#、Copilot、Live Share | 专有扩展 | 验收改用开源等价：basedpyright/pyright、clangd、rust-analyzer、OmniSharp 替代、Continue/自研 AI 接口 |
| 设置同步、遥测、账号服务 | 闭源云服务 | 自建或砍掉；本地设置文件格式保持兼容 |
| Visual Studio Code 商标、名称、图标、官网 | 商标 | 不复用，产品名 RVSCode，独立标识 |

**纪律**：开源仓库内（Code-OSS，MIT）代码可逐文件对照、可复用其资产（`vscode.d.ts`、语法文件、主题、图标、语言包除外需查许可），仓库外一律不碰。

---

## 二、总路线

### 2.1 五阶段、四道闸门

| 阶段 | 周期 | 目标 | 闸门 |
|---|---|---|---|
| M0 基建与基线冻结 | 月 0–3 | 基线快照、API/命令/贡献点三张全量清单自动抽取、CI、差分测试台 | G0 |
| M1 编辑器内核 + 最小工作台 | 月 3–9 | 单窗口可日常编码；性能不劣于 VSCode | G1 |
| M2 工作台完整 + 扩展宿主 + 核心 API | 月 9–18 | Top 50 扩展 80% 可激活可用 | G2 |
| M3 高级子系统 + 扩展 API 主体 | 月 18–30 | 终端、调试、SCM、LSP 全量、Webview、Notebook、远程；Top 500 扩展 85% 可用 | G3 |
| M4 全量对齐 + 打包发布 | 月 30–40 | stable API 100%、内置命令 ≥ 98%、三端正式包、Beta 外测 | G4（1.0） |

### 2.2 资源估算

- 工期：40 个月。
- 人力：核心研发 60–80 人（Rust 45、TS 兼容层 10、平台/打包 5、测试与自动化 15、文档与本地化 5），峰值 100 人。
- 总投入：约 250–350 人年（含测试、文档、本地化）。参照 OpenHub COCOMO 模型估算 VSCode 本体 418 人年，Rust 重写按 0.6–0.8 系数折算并计入兼容层增量。
- 年度预算与人力曲线在立项书另报，本文不展开。

### 2.3 三条铁律

1. **清单驱动**：所有功能以 M0 自动生成的清单为准，逐项销号，不靠口头"做完了"。
2. **差分验收**：每个功能点与 VSCode 同机同输入双跑比对，差异即缺陷。
3. **兼容优先于重构**：对外行为（文件格式、快捷键、命令 ID、API 签名）一律照抄；内部实现允许推翻重写。

---

## 三、系统架构

### 3.1 进程模型（对齐 VSCode，逐一对应）

```
┌─────────────────────────────────────────────────────────┐
│ 主进程 rvscode-main（Rust）                               │
│  窗口生命周期、菜单、单实例锁、更新、深链、崩溃恢复         │
├─────────────────────────────────────────────────────────┤
│ 渲染进程 rvscode-workbench（Rust，GPU 自绘）              │
│  工作台布局 / 编辑器视图 / 面板 / 命令 / 上下文键 / 主题    │
├──────────────┬──────────────┬──────────────┬────────────┤
│ 扩展宿主      │ PTY 宿主      │ 文件监视      │ 共享进程    │
│ Node.js 子进程│ rvscode-pty  │ notify 线程池 │ 搜索/SCM/   │
│ (RPC 到工作台)│ (Rust)       │ (Rust)       │ 扩展管理    │
└──────────────┴──────────────┴──────────────┴────────────┘
```

- 扩展宿主崩溃不影响工作台，自动重启并恢复（与 VSCode 一致）。
- 工作台与扩展宿主间 RPC 协议**语义 1:1 对应** `extHost.protocol.ts`，两侧皆自建，**不要求与 VSCode 二进制互通**；但消息名、参数模型、调用时序必须一致，便于对照源码排错。
- 传输：本机用 Unix 域套接字/命名管道（消息帧用 MessagePack 或自研 codec），远程用 WebSocket。

### 3.2 模块划分（Cargo workspace）

| crate | 职责 | 对应 VSCode 模块 | 估算规模（行） |
|---|---|---|---|
| `rvscode-main` | 进程入口、窗口、菜单、单实例、更新 | `src/main.ts`、platform | 4 万 |
| `rvscode-workbench` | 布局、部件、命令、上下文键、菜单、键位解析 | `src/vs/workbench/browser` | 20 万 |
| `rvscode-editor` | 文本模型（rope）、视图模型、多光标、选区、折叠、装饰、Diff 编辑器、查找替换 | `src/vs/editor` | 25 万 |
| `rvscode-render` | GPU 渲染、文字排版（parley/swash）、输入法、滚动、小地图 | Monaco 视图层 | 6 万 |
| `rvscode-syntax` | TextMate 语法引擎（Oniguruma 兼容正则）、语义高亮、代码折叠 | `vscode-textmate` | 4 万 |
| `rvscode-fs` | 文件服务、文件监视、工作区、搜索（grep-searcher）、编码探测 | `src/vs/platform/files`、search | 5 万 |
| `rvscode-config` | settings.json、schema 校验、多作用域、when 子句求值、键位解析 | configuration、contextkey | 5 万 |
| `rvscode-ext-host` | 扩展宿主管理、RPC、贡献点注册表、扩展扫描/启用/禁用 | `extensions`、`extensionHost` | 8 万 |
| `rvscode-extension-shim`（TS） | `vscode` 模块 API 面实现（基于官方 `vscode.d.ts`） | `extHost*.ts` | 10 万 |
| `rvscode-lsp` | LSP 客户端、诊断、补全、跳转、重命名、格式化 | languageFeatures | 5 万 |
| `rvscode-dap` | 调试客户端、断点、变量、调用栈、REPL、launch.json | debug | 5 万 |
| `rvscode-terminal` | PTY、终端模拟（alacritty_terminal/wezterm-term）、shell 集成、渲染 | terminal | 5 万 |
| `rvscode-scm` | Git 集成、差异、冲突解决、提交 | scm、git | 4 万 |
| `rvscode-webview` | Webview 容器、消息桥、CSP、系统 WebView 绑定 | webview | 2 万 |
| `rvscode-notebook` | Notebook 文档模型、渲染、Kernel 桥、输出 | notebook | 4 万 |
| `rvscode-remote` | 远程服务端（headless）、隧道、文件/终端/扩展远程转发 | remote | 5 万 |
| `rvscode-task` | 任务运行、problem matcher | tasks | 2 万 |
| `rvscode-platform` | 各平台适配（Win/macOS/Linux）、打包、签名、更新 | platform | 4 万 |

合计约 118 万行，与基线 140 万行（含测试与资产）同量级。

### 3.3 关键技术选型

| 子系统 | 选型 | 理由 |
|---|---|---|
| UI 基座 | **fork GPUI（Apache-2.0）**，叠加自研像素级样式映射层 | Zed 已验证 GPUI 支撑代码编辑器达 120fps；避开自研 GPU 基础设施的 2–3 年投入 |
| 文字排版 | parley + swash（GPUI 同栈） | 字形缓存、复杂脚本、彩字 |
| 文本模型 | ropey（rope）或 piece table，UTF-16 偏移索引 | LSP 与 VSCode API 均为 UTF-16 偏移，模型原生按 UTF-16 计 |
| 正则 | `onig` crate（绑定 Oniguruma） | TextMate 语法用 Oniguruma 方言；`fancy-regex` 不兼容，禁用 |
| 文件搜索 | grep-searcher / grep-regex（ripgrep 库） | 与 VSCode 同内核，结果与性能可控 |
| 文件监视 | notify | 跨平台原生事件 |
| 终端 | alacritty_terminal 或 wezterm-term | 成熟 VTE 解析，自绘渲染 |
| 扩展宿主 | 子进程 **Node.js 22 LTS 捆绑**；M4 评估内嵌 libnode | 兼容 npm、原生模块、`child_process`；先求通，再求简 |
| Webview | 系统 WebView2 / WKWebView / WebKitGTK，Linux 缺省则捆 CEF | 与 VSCode 同源（Chromium），HTML 行为偏差最小 |
| 异步运行时 | tokio | 生态成熟 |
| 序列化 | serde / rmp-serde | RPC 消息 |
| 崩溃上报 | 自研或 Sentry 相容接口 | 不接微软遥测 |

### 3.4 核心数据流（以"编辑→诊断→补全"为例）

```
键盘事件 → rvscode-workbench 命令分发（when 子句求值）
  → rvscode-editor 文本模型变更（UTF-16 偏移，增量）
  → ① 本地：语法重解析（增量 TextMate）+ 视图重绘
  → ② 广播：didChangeTextDocument → rvscode-lsp → 语言服务器
  ← publishDiagnostics → 工作台问题面板 / 装饰渲染
  ← textDocument/completion → 补全列表部件
```

### 3.5 扩展宿主兼容设计（决定生态成败，单列）

1. **API 面**：以官方 `vscode.d.ts`（MIT）为唯一契约，自动生成 TS 接口校验；`rvscode-extension-shim` 逐命名空间实现：`commands / window / workspace / languages / debug / tasks / scm / notebooks / tests / chat(不承诺) / env / extensions / comments / authentication / l10n / telemetry(空实现)`。
2. **贡献点**：`package.json` 的 `contributes` 全部 60+ 键必须解析并生效：commands、menus、keybindings、configuration、configurationDefaults、languages、grammars、snippets、themes、iconThemes、productIconThemes、views、viewsContainers、viewsWelcome、debuggers、breakpoints、taskDefinitions、problemPatterns、problemMatchers、customEditors、notebooks、notebookRenderer、jsonValidation、walkthroughs、welcome、typescriptServerPlugins（降级告警）、localizations、icons 等。
3. **内部命令兼容层**：扩展大量直接 `executeCommand('workbench.action.*')`、`setContext`。M0 从源码抽取全部内置命令 ID 清单，建立映射与实现台账，目标覆盖率 ≥ 98%，豁免项逐条签认。
4. **when 子句引擎**：完整实现 VSCode 语法（`==`、`!=`、`=~`、`&&`、`||`、`!`、括号、`in`、`view ==`、`resourceExtname` 等上下文键），单测用 VSCode 源码 `contextkey` 测试集对齐。
5. **Webview**：`acquireVsCodeApi()` 注入、`postMessage` 双向、`asWebviewUri`、CSP nonce、状态持久化 `setState/getState`，逐项对齐。
6. **原生模块**：捆绑 Node 同版本 ABI，保证 `node-gyp` 产物可载；Windows 需 MSVC 运行时随包。
7. **未实现 API 的行为约定**：统一返回 `NotImplemented` 并记入"扩展 API 缺口台账"，禁止静默返回空值（静默失败是兼容性最隐蔽的坑）。

### 3.6 工程与质量体系

- 代码仓库：单仓多 crate + `extensions-shim/` + `test/` + `tools/`。
- CI：每个 PR 跑 cargo test、clippy（deny warnings）、API 契约校验、when 子句测试集、RPC 回放测试；夜间跑扩展兼容矩阵与差分截图。
- 测试分层：单测（模块内）→ 集成（RPC 回放）→ 端到端（脚本驱动 UI）→ 差分（对 VSCode）→ 压力/模糊（文本模型 fuzz、RPC 畸形消息 fuzz）。
- 基准：`bench/` 固化 hyperfine 脚本，每夜与基线机跑对照，劣化 > 10% 阻断合并。
- 代码冻结：M1 起每两周一个可运行版本；每阶段末打 tag 供 G 闸门验收。

---

## 四、分阶段实施计划

### M0 基建与基线冻结（月 0–3）

- 拉取 Code-OSS 基线快照，打 commit 标签，建立只读镜像（禁止跟上游漂移）。
- 自动抽取三张全量清单并入库：
  - **API 清单**：`vscode.d.ts` 全部导出符号（命名空间/类/接口/枚举/事件/方法），逐项编号；
  - **命令清单**：源码中全部命令 ID 与参数签名；
  - **贡献点清单**：`package.json` schema 全部字段。
- 搭差分测试台：同机双开 VSCode 与 RVSCode，脚本注入相同输入，截图/日志对照。
- 搭 CI、代码规范、崩溃上报、日志框架（对齐 VSCode 日志目录结构 `logs/`）。
- 产出：G0 验收包（清单三张、测试台、CI 绿灯）。

### M1 编辑器内核 + 最小工作台（月 3–9）

范围：单窗口、单工作区、文件树、标签页、编辑器组、文本编辑全功能（多光标、列选、撤销重做、查找替换、折叠、括号匹配、自动缩进、Tab/空格、编码与行尾）、命令面板、快速打开、主题（颜色/图标）、状态栏、基础设置、键位绑定。

不做：扩展宿主、终端、调试、SCM、远程。

闸门指标：冷启动 ≤ VSCode×1.0；10MB 文件打开 ≤ 300ms；输入到绘制 P95 ≤ 16ms；桌面日常编码连续 8 小时无崩溃无数据丢失。

### M2 工作台完整 + 扩展宿主 + 核心 API（月 9–18）

范围：
- 工作台：多窗口、多根工作区、面板（输出/问题/终端占位/调试占位）、侧栏视图系统、拖放布局、菜单栏与上下文菜单、通知、设置 UI、键位编辑器、主题市场入口（Open VSX）。
- 扩展系统：`.vsix` 安装、扩展扫描与激活/停用、贡献点解析、RPC 通道、`vscode` 模块核心 API：`commands / window / workspace / languages(注册类) / env / extensions / events / EventEmitter / Uri / Range / Position / Selection / TextDocument / TextEditor / StatusBarItem / OutputChannel / DiagnosticCollection / CompletionItem / TreeView / WebviewPanel(基础) / FileSystemProvider`。
- 扩展宿主进程管理与崩溃恢复。
- 语言基础：TextMate 高亮、语义 token、诊断展示、LSP 客户端（补全/跳转/悬停/引用/符号/重命名/格式化/代码动作）。

闸门指标：Top 50 扩展（按安装量）激活成功率 ≥ 80%，核心命令可用；安装/卸载/禁用全流程无残留。

### M3 高级子系统 + 扩展 API 主体（月 18–30）

范围：
- 终端（多实例、分屏、profile、shell 集成、链接、搜索、Unicode）。
- 调试（DAP 全流程、launch.json、条件断点、监视、调用栈、REPL、内联值）。
- SCM/Git（差异、暂存、提交、分支、三路合并编辑器、blame、timeline 基础）。
- 任务系统 + problem matcher。
- Webview 完整（系统 WebView 绑定、`acquireVsCodeApi`、CSP、消息桥）。
- 自定义编辑器 API、Notebook（文档模型、Kernel、输出渲染）。
- 远程架构：`rvscode-server` headless、SSH 隧道、远端文件/终端/扩展宿主转发、WSL/容器支持（容器依赖 Docker，按平台）。
- 扩展 API 主体补齐：`debug / tasks / scm / notebooks / comments / authentication / tests / l10n / FileSystemProvider(虚拟) / TreeView 拖放 / Timeline`。
- 本地化框架：中/英全量，语言包加载机制对齐 VSCode `l10n`。

闸门指标：Top 500 扩展兼容通过率 ≥ 85%；启动、内存、终端吞吐达验收门槛。

### M4 全量对齐、硬化、发布（月 30–40）

- stable API 实现率 100%；缺口台账清零（proposed API 另行评估，按 Top 扩展实际使用补齐）。
- 内置命令覆盖率 ≥ 98%，豁免清单签认。
- 三平台正式安装包：Windows x64/arm64（MSI/EXE）、macOS arm64/x64（dmg，公证）、Linux x64/arm64（deb/rpm/tar）；自动更新通道自建。
- 可访问性（屏幕阅读器、高对比主题、键盘全可达）。
- 性能硬化：长时压测 72 小时、内存泄漏清零、大仓库（10 万文件）打开与搜索达标。
- 外部 Beta 测试 ≥ 500 人、≥ 2 周，缺陷收敛。
- 产出：G4 验收包，签发 1.0。

### 4.7 远程架构（自研，替代微软专有扩展）

```
本地工作台 ──(WebSocket over SSH 隧道)──> rvscode-server（远端 Rust 二进制）
                                             ├─ 远端文件服务 / 监视 / 搜索
                                             ├─ 远端终端 PTY
                                             ├─ 远端扩展宿主（workspace 类扩展）
                                             └─ 语言服务器 / 调试适配器进程
```

- 扩展按 `extensionKind`（`ui` / `workspace`）自动投放本地或远端，逻辑对照 VSCode `determineExtensionHostKinds()`。
- 远端不装 Node 时随包下发；协议自带版本协商，两端版本不一致拒绝连接并提示升级。

---

## 五、风险与对策

| # | 风险 | 等级 | 对策 |
|---|---|---|---|
| 1 | 扩展兼容面不可穷尽，长尾扩展永远补不完 | 高 | 以 API 覆盖率 + 分层扩展矩阵为口径；建立缺口台账与自动回归；对 Top 100 扩展逐个人工跟进 |
| 2 | Webview 在 Linux 上行为偏差（WebKitGTK vs Chromium） | 中 | 缺省捆 CEF；或明确标注 Linux Webview 兼容级别 |
| 3 | 原生 `.node` 模块 ABI 问题 | 中 | 固定 Node LTS 版本；提供预编译矩阵；失败降级并告警 |
| 4 | UI 像素级复原与 GPUI 布局模型差异 | 中 | 自建样式映射层；先做组件对照清单，逐组件验收 |
| 5 | 上游持续演进（月均千次提交）导致基线漂移 | 高 | 基线冻结；每季度做一次"上游差异评估"决定是否追版；追版成本计入计划 |
| 6 | 微软专有服务/扩展不可用 | 高 | 第 1.4 节清单，签认替代方案；验收口径剔除 |
| 7 | 法律与商标风险 | 中 | 不复用商标、图标、产品名；第三方资产逐个核许可；法务前置评审 |
| 8 | 人力与周期超支 | 高 | 阶段闸门硬约束；每阶段末重估；允许顺延一个阶段但不允许跳闸门 |
| 9 | 性能目标与兼容目标冲突（兼容层开销） | 中 | RPC 批量合并、惰性激活、差分基准守门 |
| 10 | 终端/输入法/多屏 DPI 等平台细节 | 中 | 平台适配专项小组，三平台真机矩阵常驻 |

---

## 六、治理与交付

- **组织**：总体组（架构、基线、闸门）、内核组、工作台组、扩展兼容组、语言与调试组、平台组、测试组、文档与本地化组。
- **节奏**：双周迭代，月度汇报，阶段闸门评审（研发/测试/用户代表三方签认）。
- **交付物**：源代码仓库、三平台安装包、SDK（`@rvscode/vscode-api` 类型包）、扩展迁移指南、管理员部署文档、测试报告、验收报告。
- **配置管理**：基线快照、三张清单、缺口台账、缺陷库、基准数据全部入库版本化。

---

## 七、需用户拍板的六件事

1. 基线版本锁定哪一版（建议 2026-12 稳定版）。
2. 扩展市场走 Open VSX 还是自建（涉及分发合规与成本）。
3. 专有扩展替代方案（Pylance→basedpyright、C/C++→clangd、Remote→自研）是否认可。
4. 首期平台优先级（建议 Windows 先行，macOS 次之，Linux 第三）。
5. 团队规模与工期是否按 60–80 人 / 40 个月执行，还是压缩范围先出可用版（砍 Notebook、远程、调试，保编辑器+扩展宿主）。
6. Webview 渲染 Linux 端是否接受捆绑 CEF（体积 +150MB 左右）。

---

*附：验收口径与逐项判据见《RVSCode 验收方案 v1.0》。*