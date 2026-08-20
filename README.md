# iplayer

一个**极简风格**的本地视频播放器。基于 Tauri v2 + Rust + TypeScript，播放内核为 **mpv**（子进程模式），通过 **Windows Named Pipe** 通信。

## 技术栈

| 层级 | 选择 |
|------|------|
| 应用框架 | Tauri v2 |
| 后端语言 | Rust |
| 前端 | TypeScript + HTML/CSS（无框架） |
| 播放内核 | mpv（子进程模式） |
| IPC 通道 | Windows Named Pipe（`\\.\pipe\mpv-pipe`） |
| UI 通信 | Tauri invoke + 事件系统 |

## 环境要求

- Node.js ≥ 18
- Rust（stable） + MSVC 工具链（Visual Studio Build Tools）
- [mpv](https://mpv.io/installation/) 已安装并加入 `PATH`（或设置环境变量 `IPLAYER_MPV_PATH` 指向 `mpv.exe`）

> 打包（Phase 4）时会把 `mpv.exe` 打进资源目录，应用启动自动探测/解压。

## 快速开始

```bash
# 1. 安装前端依赖
npm install

# 2. 生成应用图标（打包需要；使用 assets/app-icon.png 源图）
npm run tauri icon ./assets/app-icon.png

# 3. 开发运行
npm run tauri dev
```

## 常用命令

| 命令 | 说明 |
|------|------|
| `npm run dev` | 仅启动 Vite 前端 |
| `npm run tauri dev` | 启动完整桌面应用（开发） |
| `npm run build` | 构建前端产物 |
| `npm run tauri build -- --no-bundle` | 仅编译 release 可执行文件（免安装版） |
| `npm run tauri build` | 打包 Windows 安装包（NSIS，Phase 4 待完成） |

## 免安装便携版

无需安装、双击即可运行的便携版，输出到 `release/` 目录：

```bash
# 1. 编译 release 可执行文件
npm run tauri build -- --no-bundle

# 2. 组装 release/ 目录（脚本在仓库 scripts/make-release.ps1）
./scripts/make-release.ps1
```

组装后的目录结构：

```text
release/
├── iplayer.exe          # 主程序（双击运行）
├── mpv\                 # 播放内核（便携构建，随程序分发）
│   ├── mpv.exe
│   ├── d3dcompiler_43.dll
│   └── fonts.conf
└── 使用说明.txt
```

> 便携版通过 `bundled_mpv_exe()` 探测主程序同目录下的 `mpv\mpv.exe` 或 `mpv.exe`，无需在目标机器安装 mpv 或配置环境变量。整个 `release/` 文件夹可拷贝到任意 Windows x64 机器运行。

## 项目结构

### 目录总览

```text
05_iplayer/
├── index.html                     # 应用外壳：无边框标题栏 / 主区域（空状态·正在播放）/ 底部控制栏
├── package.json                   # 前端依赖与脚本（vite / @tauri-apps/cli / typescript）
├── package-lock.json              # npm 锁文件
├── tsconfig.json                  # TypeScript 严格模式配置（noUnusedLocals / strict）
├── vite.config.ts                 # Vite 配置：端口 1421（strictPort）、构建目标 es2021
├── .gitignore
├── README.md                      # 本文档
├── agents.md                      # 项目规格文档（勿修改）
├── assets/
│   └── app-icon.png               # 应用图标源图（1024×1024，`tauri icon` 用）
├── src/                           # ── 前端（TypeScript + HTML/CSS，无框架）──
│   ├── main.ts                    # 前端入口：初始化、控件绑定、快捷键、拖拽、状态同步
│   └── styles.css                 # 极简深色主题（CSS 变量、控件渐显渐隐动画）
├── dist/                          # 前端构建产物（`npm run build` 生成，git 忽略）
└── src-tauri/                     # ── Rust 后端（Tauri v2）──
    ├── Cargo.toml                 # 依赖清单（tauri 2 / serde_json / rfd / windows-sys 0.59）
    ├── Cargo.lock                 # Rust 依赖锁文件
    ├── build.rs                   # tauri-build 构建脚本
    ├── tauri.conf.json            # 应用配置（窗口 960×560 无边框、devUrl、bundle 打包）
    ├── capabilities/
    │   └── default.json           # 主窗口前端权限声明（core:default + 窗口控制权限）
    ├── icons/                     # 全套应用图标（`tauri icon` 生成，含 icon.ico）
    ├── target/                    # Rust 编译产物（git 忽略）
    └── src/
        ├── main.rs                # 程序入口（release 下隐藏控制台窗口）
        ├── lib.rs                 # Tauri 装配 + AppState 全局状态 + 关闭窗口清理 mpv
        ├── commands.rs            # 18 个 invoke 命令 + 属性观察注册 + IPC 读取线程
        ├── mpv.rs                 # mpv 子进程管理（启动 / 停止 / 重启 / 路径探测）
        └── ipc.rs                 # Win32 Named Pipe 客户端（读写锁分离设计）
```

### 前端模块（`src/`）

| 文件 | 职责 |
|------|------|
| `main.ts` | 应用逻辑入口；无框架原生 DOM 操作 |
| `styles.css` | 极简深色主题；CSS 变量统一配色、hover 渐显动画、滑块 thumb 显隐 |

`main.ts` 内部结构（自上而下）：

| 段落 | 说明 |
|------|------|
| `MpvState` 接口 | 前端维护的播放状态（time-pos / duration / pause / volume / mute / eof / path） |
| DOM 引用 | 通过 `$()` 统一获取控制栏元素 |
| 工具函数 | `formatTime()` 时间格式化、`fileName()` 取文件名 |
| 渲染 `render()` | 依据状态刷新按钮图标、进度条、时间、音量、文件信息 |
| 播放控制 | `togglePause / stopPlayback / seekBy / seekTo / setVolume / toggleMute / toggleFullscreen` |
| 文件处理 | `openFileDialog`（对话框 + 自动 loadfile）、`handleDroppedPath`（按扩展名分流视频/字幕） |
| 事件绑定 | 按钮/滑块事件、键盘快捷键（空格/方向键/F/Esc/M/O） |
| 拖拽 | `webview.onDragDropEvent`：拖入视频 → 播放；拖入 srt/ass → 加载字幕 |
| 状态同步 | `listen("mpv:property-change")` 实时更新 UI |
| 初始化 `init()` | 先 `invoke("start")` 拉起 mpv，再 `invoke("get_initial_state")` 回填状态 |

### Rust 后端模块（`src-tauri/src/`）

#### `lib.rs` — 装配与全局状态

```rust
pub struct AppState {
    pub mpv: mpv::MpvProcess,                 // mpv 子进程管理
    pub pipe: Mutex<Option<Arc<ipc::Pipe>>>,  // Named Pipe 客户端（Arc 供多线程共享）
    pub pending: Mutex<HashMap<i32, mpsc::Sender<Value>>>, // 命令 request_id -> 响应通道
    pub next_request_id: AtomicI32,           // 递增命令 id
}
```

- `run()`：`Builder::manage` 注入状态，`invoke_handler` 注册全部命令
- `setup`：监听主窗口 `CloseRequested` → 停止 mpv 子进程并关闭管道（验收标准 8：无残留进程）

#### `mpv.rs` — mpv 进程管理

- `MPV_ARGS` 常量：严格遵循 `agents.md` 第四节的 11 个启动参数（`--idle=yes`、`--input-ipc-server=\\.\pipe\mpv-pipe`、`--hwdec=auto`、`--no-input-default-bindings` 等）
- `MpvProcess::start() / stop() / restart() / is_running()`（`is_running` 会清理已退出的句柄）
- `resolve_mpv_exe()`：`IPLAYER_MPV_PATH` 环境变量 → PATH 中的 `mpv` →（Phase 4 预留资源目录探测）

#### `ipc.rs` — Named Pipe 客户端（Win32 API）

- `Pipe::connect()`：`WaitNamedPipeW` 等待管道出现 + `CreateFileW` 打开（带超时重试）
- `write_all()`：阻塞写（持有 `write_handle` 锁）
- `read_line()`：逐字节读到 `\n`，返回一行 JSON（持有 `read_handle` 锁）
- **读写锁分离**：读取线程长期阻塞在 `ReadFile`，命令线程走独立写锁，二者互不卡死
- 管道断开识别：`ERROR_BROKEN_PIPE / ERROR_NO_DATA / ERROR_PIPE_NOT_CONNECTED`

#### `commands.rs` — 命令层

**Invoke 命令清单（18 个）**

| 命令 | 说明 |
|------|------|
| `start` | 启动 mpv + 连接管道 + 注册属性观察 + 启动读取线程（幂等） |
| `stop` / `restart` | 停止 / 重启 mpv |
| `open_file_dialog` | rfd 原生文件对话框（返回路径） |
| `open_file(path)` | `loadfile` 播放 |
| `open_subtitle(path)` | `sub-add` 加载字幕 |
| `toggle_pause` / `play` / `pause` / `stop_playback` | 播放控制 |
| `seek(seconds)` / `seek_by(delta)` | 绝对 / 相对跳转 |
| `set_volume(volume)` / `toggle_mute` | 音量控制 |
| `toggle_fullscreen` / `exit_fullscreen` | 主窗口全屏切换 |
| `get_initial_state` | 一次性拉取全部监听属性 |
| `get_property(name)` | 通用属性查询 |

**事件推送（Rust → 前端）**

| 事件 | 载荷 | 说明 |
|------|------|------|
| `mpv:property-change` | `{ name, data }` | 监听属性变化实时推送 |
| `mpv:event` | `{ event }` | 生命周期事件（start-file / file-loaded / eof / idle / shutdown） |
| `mpv:fullscreen` | `bool` | 全屏状态同步 |

### IPC 协议（`agents.md` 第五节落地）

| 类型 | 格式 |
|------|------|
| 命令（Rust → mpv） | `{"command": ["set_property","pause",true], "request_id": 1}\n` |
| 响应（mpv → Rust） | `{"request_id": 1, "error": "success", "data": ...}\n` |
| 事件（mpv 主动推送） | `{"event": "property-change", "name": "time-pos", "data": 12.34}\n` |

**观察属性**：`time-pos / duration / pause / volume / mute / eof-reached / path / track-list`

```mermaid
flowchart LR
    subgraph FE[前端 WebView]
        UI[控件 / 快捷键 / 拖拽] --> invoke[invoke 命令]
        listen[listen 事件]
    end
    subgraph RS[Rust]
        cmd[commands.rs 命令层] --> pipe[ipc.rs Named Pipe]
        pipe --> reader[读取线程]
        reader --> emit[emit 事件]
    end
    subgraph MPV[mpv 子进程]
        mpvapi[IPC Server]
        prop[属性 / 事件]
    end
    invoke <--> cmd
    pipe <--> mpvapi
    mpvapi --> prop
    reader --> emit
    emit --> listen
    listen --> UI
```

### 状态同步数据流

1. 前端 `init()` → `invoke("start")`：Rust 启动 mpv、连接 `\\.\pipe\mpv-pipe`、`observe_property` 注册 8 个属性、spawn 读取线程
2. mpv 属性变化 → 推送 `property-change` → Rust 读取线程解析 → `app.emit("mpv:property-change")` → 前端 `listen` 更新 UI
3. 用户操作（进度条/音量/按钮）→ `invoke` 命令 → Rust 写入管道 → mpv 执行


## 实现状态（对照计划）

- [x] **Phase 1 骨架**：Tauri v2 初始化、mpv 进程管理、Named Pipe IPC、前端最简控制
- [x] **Phase 2 功能**：完整控件、文件打开（对话框 + 拖拽）、字幕加载、键盘快捷键、状态双向同步
- [ ] **Phase 3 视觉打磨**：控件动画、主题、响应式布局（标题栏已先行实现）
- [ ] **Phase 4 打包发布**：`tauri build` + 打包 mpv.exe + 首次启动探测

## 架构说明

- **视频渲染**：mpv 以独立窗口渲染（`--vo=gpu`），前端窗口作为控制面板，通过 IPC 全双工控制。
  > 预留了 `--wid` 嵌入扩展点，后续若需把画面嵌入 Tauri 窗口可平滑切换。
- **状态同步**：Rust 端注册 `observe_property` 监听 `time-pos / duration / pause / volume / mute / eof-reached / path / track-list`，属性变化通过 Tauri 事件 `mpv:property-change` 推送前端。
- **无残留进程**：mpv 被放入 Windows **Job Object（`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`）**。应用正常退出（窗口关闭回调 `stop()`）或**被强杀**（Ctrl+C / 崩溃）时，Job 句柄被系统回收，mpv 随之终止，保证验收标准 8（无残留进程）。
- **mpv 启动参数**严格遵循 `agents.md`（`--idle=yes`、`--input-ipc-server=\\.\pipe\mpv-pipe`、`--hwdec=auto`、`--no-input-default-bindings` 等）。

## 验收对照

1. ~~双击安装包~~（Phase 4）安装并生成快捷方式
2. 启动显示主界面，无白屏无报错
3. “打开文件”对话框选择视频并播放
4. 拖拽视频文件到窗口播放
5. 进度条实时更新，可拖拽跳转
6. 空格播放/暂停，方向键快进快退
7. 全屏切换正常，Esc 退出全屏
8. 关闭窗口时 mpv 子进程随之退出（无残留进程）
