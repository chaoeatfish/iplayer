# 一、项目介绍
一个***极简风格*** 的本地视频播放器，name:**iplayer**。
# 二、技术栈
|层级|选择|决策理由|
|------|-----|----|
|应用框架|Tauri v2|比 Electron 体积小 10 倍以上；v2 已稳定，Windows WebView2 成熟|
|后端语言|Rust|auri 原生；系统级操作（Win32 API、进程管理、IPC）天然支持|
|前端|TypeScript + HTML/CSS|无需框架，避免过度工程；CSS 完全控制视觉|
|播放内核|mpv（子进程模式）|解码能力等同 VLC；IPC 协议简洁；不引入 C FFI 编译复杂度|
|IPC通道|Windows Named Pipe|mpv 原生支持 `--input-ipc-server`；Windows 上等价于 Unix Socket|
UI 通信|Tauri invoke + 事件系统|前端调用 Rust 命令；Rust 通过事件向前端推送状态
# 三、核心功能定义
|功能|说明|
|-----|-----|
打开文件|文件选择对话框 + 拖拽放文件到窗口|
格式支持|	mpv 内建支持的所有格式（MP4/MKV/AVI/WebM/MOV/FLV 等）
播放控制|	播放 / 暂停 / 停止
进度跳转	|可点击/拖拽的进度条，显示当前时间 / 总时长
音量控制|	滑块 + 静音切换
全屏	|双击或按钮切换
键盘快捷键	|空格=播放暂停，←→=快进快退 5s，↑↓=音量，F=全屏，Esc=退出全屏
硬件加速	|`--hwdec=auto` 默认开启
字幕|自动加载同目录同名 .srt/.ass；拖入字幕文件加载
# 四、mpv 启动参数（必须严格遵循）
mpv.exe  
1.  -- idle=yes   # 无文件时保持进程
2.  -- input-ipc-server=\\.\pipe\mpv-pipe   # Windows Named Pipe
3.   --no-terminal                       # 无控制台输出
4.    --really-quiet                      # 抑制所有日志
5.  --keep-open=yes                     # 播放结束不退出
6.   --osd-level=0                       # 禁用 OSD（UI 由前端处理）
7.    --hwdec=auto       # 硬件解码
8. --vo=gpu# GPU 渲染
9. --cursor-autohide=always# 视频区域内自动隐藏鼠标
10. --no-input-default-bindings# 禁用 mpv 默认快捷键（由前端接管）
11.  --title="Video" # 视频窗口标题
# 五、IPC 协议要点

1. 命令格式（Rust → mpv）
2. 响应格式（mpv → Rust）
3. 事件监听（mpv 主动推送）
4. 必须监听的属性   

|属性名|用途|
|-------|--------|
|`time-pos`|	当前播放位置（秒）|
|`duration`|	视频总时长（秒）|
|`pause`|	暂停状态|
|`volume`|	音量|
|`mute`|	静音状态|
|`eof-reached`	|是否播放结束|
|`path`|	当前文件路径|
|`track-list`	|音频/视频/字幕轨列表|

# 六、实现阶段
**Phase 1：骨架跑通（优先）**  
1.初始化 Tauri v2 项目  
2.Rust 端实现 mpv 进程管理（启动 / 关闭 / 重启）  
3.Rust 端实现 Named Pipe IPC 连接 + 命令收发  
4.前端最简 UI：一个播放按钮 + 一个进度条  
5.验证点：能通过前端 UI 控制 mpv 播放一个本地 MP4  
**Phase 2：功能完善**  
6.完整控件实现（音量、全屏、时间显示）  
7.文件打开（对话框 + 拖拽）  
8.字幕自动加载  
9.键盘快捷键  
10.播放状态双向同步（mpv 状态变化 → 前端实时更新）  
**Phase 3：视觉打磨**  
11.自定义无边框标题栏  
12.控件动画（渐显渐隐、hover 反馈）  
13.深色/浅色主题  
14.响应式控件布局  
**Phase 4：打包发布**  
15.tauri build 生成 Windows 安装包  
16.mpv.exe 打包进应用资源目录  
17.首次启动自动检测/解压 mpv  

# 七、验收标准  
应用启动后，满足以下全部条件视为交付完成：  
1.双击安装包完成安装，桌面生成快捷方式  
2.启动后显示主界面，无白屏无报错  
3.能通过"打开文件"对话框选择视频并播放  
4.能拖拽视频文件到窗口播放  
5.进度条实时更新，可拖拽跳转  
6.空格键切换播放/暂停，方向键快进快退  
7.全屏切换正常，Esc 退出全屏  
8.关闭窗口时 mpv 子进程随之退出（无残留进程）  

    
                                 
  
 
 

 
 
              
           
                     