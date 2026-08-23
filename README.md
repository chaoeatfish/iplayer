# iplayer

一个**极简风格**的本地视频播放器。基于 Rust + egui 原生 GUI，播放内核为 **libmpv2**（动态链接），GPU 渲染通过 OpenGL 实现。

## 技术栈

| 层级 | 选择 |
|------|------|
| 语言 | Rust |
| GUI 框架 | egui + eframe（原生 OpenGL 渲染） |
| 播放内核 | libmpv2（动态链接 `libmpv-2.dll`） |
| GPU 渲染 | glow（OpenGL） |
| 文件对话框 | rfd（原生系统对话框） |

## 环境要求

- Rust（stable）+ MSVC 工具链（Visual Studio Build Tools）
- `libmpv/` 目录下的 `libmpv-2.dll`（构建时自动复制到输出目录）

## 快速开始

```bash
# 编译运行（debug）
cargo run

# 编译 release
cargo build --release
```

## 项目结构

```text
05_iplayer/
├── Cargo.toml                 # 项目依赖（eframe / egui / libmpv2 / glow / rfd）
├── build.rs                   # 构建脚本：自动复制 libmpv-2.dll 到输出目录
├── libmpv/                    # libmpv 运行时库
│   ├── libmpv-2.dll           # 动态链接库（114MB）
│   └── include/mpv/           # C 头文件
├── src/
│   ├── main.rs                # 程序入口：eframe 窗口配置（960×560 无边框）
│   ├── app.rs                 # 主应用逻辑：UI 布局、快捷键、文件处理、状态管理
│   ├── shortcuts.rs           # 键盘快捷键处理
│   ├── player/
│   │   ├── mod.rs
│   │   ├── state.rs           # mpv 状态管理（播放/暂停/跳转/音量/EOF）
│   │   └── render.rs          # OpenGL 视频渲染（FBO + 纹理 + 着色器）
│   └── ui/
│       ├── mod.rs
│       ├── controls.rs        # 底部控制栏（进度条/播放/音量/文件名）
│       ├── video_widget.rs    # 视频渲染区域（egui PaintCallback）
│       └── file_dialog.rs     # 文件对话框 + 拖拽文件处理
├── tests/                     # 测试文档和脚本
│   ├── test-utils.ts          # 测试辅助工具
│   ├── test-runner.ts         # 测试运行器
│   └── README.md              # 测试说明
└── release/                   # 便携版输出目录
    ├── iplayer.exe
    └── mpv/                   # mpv 播放内核
```

## 功能列表

### 核心功能

- ✅ 打开文件（对话框 + 拖拽）
- ✅ 播放控制（播放/暂停/停止/重播）
- ✅ 进度条（实时更新 + 拖拽跳转）
- ✅ 音量控制（滑块 + 静音）
- ✅ 全屏切换
- ✅ 字幕加载（拖拽 + 同目录自动加载）
- ✅ EOF 状态处理（播放结束提示 + 重播）

### 键盘快捷键

| 按键 | 功能 |
|------|------|
| `Space` | 播放 / 暂停 |
| `←` / `→` | 快退 / 快进 5 秒 |
| `Shift + ←` / `Shift + →` | 快退 / 快进 30 秒 |
| `↑` / `↓` | 音量 +/- 5% |
| `M` | 静音切换 |
| `F` | 全屏切换 |
| `Esc` | 退出全屏 |
| `O` | 打开文件对话框 |

### UI 特性

- macOS 风格交通灯按钮（关闭/最小化/最大化）
- 深色/浅色主题切换
- 控件自动隐藏（播放时 3 秒无操作自动隐藏）
- 双击视频区域切换全屏
- 拖拽文件高亮反馈
- Toast 通知（错误/状态消息）
- 空状态快捷键提示

## 架构说明

### 渲染流程

```
egui UI 循环
    ↓
VideoWidget::show() → PaintCallback
    ↓
VideoRenderer::render_to_fbo() → mpv 渲染到 FBO
    ↓
draw_video_quad() → 将 FBO 纹理绘制到屏幕
```

### 状态管理

- `PlayerState`：封装 libmpv2 API，提供类型安全的播放控制接口
- `PlaybackInfo`：每帧从 mpv 读取状态，传递给 UI 渲染
- `ControlActions`：UI 控件产生的用户操作，反馈给状态层

### 进程管理

- libmpv2 直接链接（非子进程模式）
- 窗口关闭时自动清理 mpv 资源
- 应用退出时无残留进程

## 更新日志

### 2025-01-13：全面 BUG 修复

本次修复了 11 个 BUG，涵盖功能缺陷、用户体验和代码质量：

#### 严重修复（不符合验收标准）

| BUG | 修复内容 |
|-----|----------|
| BUG-01 | 添加 F 键全屏切换快捷键 |
| BUG-02 | 添加 Esc 键退出全屏快捷键 |
| BUG-03 | 添加双击视频区域切换全屏 |
| BUG-04 | 实现同目录同名字幕自动加载（.srt/.ass/.ssa/.vtt/.sub） |
| BUG-05 | EOF 播放结束状态处理（结束提示 + 重播按钮 + 空格重播） |

#### 中等修复（功能缺陷）

| BUG | 修复内容 |
|-----|----------|
| BUG-06 | 进度条拖拽优化：拖拽中显示预览位置，松手才发送 seek 命令 |
| BUG-07 | 文件对话框关闭后自动恢复窗口焦点 |
| BUG-08 | 方向键音量调节增加 0-100 范围限制 |

#### 低优先级修复（体验改进）

| BUG | 修复内容 |
|-----|----------|
| BUG-09 | 空状态显示完整快捷键提示列表 |
| BUG-10 | 多文件拖拽支持（队列处理，不再只播放最后一个） |
| BUG-11 | Toast 通知系统（3 秒自动消失，区分错误/成功样式） |

#### 修改的文件

| 文件 | 主要修改 |
|------|----------|
| `src/shortcuts.rs` | F/Esc 快捷键、音量 clamp |
| `src/app.rs` | 全屏、字幕、EOF、焦点、快捷键提示、多文件、Toast |
| `src/player/state.rs` | `is_eof()` + `replay()` 方法 |
| `src/ui/controls.rs` | EOF 重播按钮、进度条拖拽优化 |

#### 测试结果

```
15/15 测试通过 (100%)

PASS: T-ENV-01 App running (PID=17528, Mem=225.66MB)
PASS: T-MPV-01 libmpv loaded
PASS: T-WIN-01 Window visible=True
PASS: T-WIN-02 Size=960x560
PASS: T-FILE-01 Test video (203.45MB)
PASS: T-KEY-01~10 All keyboard shortcuts
```

### 2025-01-12：从 Tauri v2 迁移到 egui

- 重写整个前端为 Rust 原生 egui 实现
- 移除 Node.js/Vite/TypeScript 依赖
- 使用 libmpv2 直接链接替代 mpv 子进程 + Named Pipe IPC
- 实现 OpenGL 视频渲染（FBO + 纹理 + 着色器）
- 保留 macOS 风格 UI 设计语言
