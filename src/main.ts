/**
 * iplayer 前端逻辑
 *
 * 职责：
 *  - 初始化：启动 mpv + Named Pipe，注册属性观察，拉取初始状态
 *  - 播放控制：播放 / 暂停 / 停止 / 进度跳转 / 音量 / 静音 / 全屏
 *  - 文件：打开对话框 + 拖拽（视频 / 字幕）
 *  - 键盘快捷键：空格 / 方向键 / F / Esc / M
 *  - 状态同步：监听 mpv:property-change 实时刷新 UI
 */
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { getCurrentWindow } from "@tauri-apps/api/window";

/* ===================== 状态 ===================== */

interface MpvState {
  timePos: number;
  duration: number;
  pause: boolean;
  volume: number;
  mute: boolean;
  eofReached: boolean;
  path: string | null;
}

const state: MpvState = {
  timePos: 0,
  duration: 0,
  pause: true,
  volume: 80,
  mute: false,
  eofReached: false,
  path: null,
};

/** 用户正在拖拽进度条时，屏蔽 mpv 推送的 time-pos 更新 */
let isSeeking = false;

/* ===================== DOM 引用 ===================== */

const $ = <T extends HTMLElement>(sel: string): T => {
  const el = document.querySelector<T>(sel);
  if (!el) throw new Error(`元素未找到: ${sel}`);
  return el;
};

const els = {
  emptyState: $("#empty-state"),
  nowPlaying: $("#now-playing"),
  npTitle: $("#np-title"),
  npSub: $("#np-sub"),
  btnPlay: $("#btn-play"),
  btnStop: $("#btn-stop"),
  btnOpen: $("#btn-open"),
  btnMute: $("#btn-mute"),
  btnFullscreen: $("#btn-fullscreen"),
  btnMinimize: $("#btn-minimize"),
  btnMaximize: $("#btn-maximize"),
  btnClose: $("#btn-close"),
  btnPrev: $("#btn-prev"),
  btnNext: $("#btn-next"),
  progress: $("#progress") as HTMLInputElement,
  volume: $("#volume") as HTMLInputElement,
  timeCurrent: $("#time-current"),
  timeTotal: $("#time-total"),
};

const win = getCurrentWindow();
const webview = getCurrentWebview();

/* ===================== 工具函数 ===================== */

function formatTime(sec: number): string {
  if (!Number.isFinite(sec) || sec < 0) return "00:00";
  const s = Math.floor(sec);
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const r = s % 60;
  const mm = h > 0 ? String(m).padStart(2, "0") : String(m);
  const ss = String(r).padStart(2, "0");
  return h > 0 ? `${h}:${mm}:${ss}` : `${mm}:${ss}`;
}

function fileName(path: string | null): string {
  if (!path) return "未播放";
  const parts = path.split(/[\\/]/);
  return parts[parts.length - 1] || path;
}

function setPlayIcon() {
  els.btnPlay.textContent = state.pause ? "▶" : "❚❚";
  els.btnPlay.title = state.pause ? "播放（空格）" : "暂停（空格）";
}

function setMuteIcon() {
  els.btnMute.textContent = state.mute || state.volume === 0 ? "🔇" : state.volume < 50 ? "🔉" : "🔊";
}

function setFullscreenIcon(fs: boolean) {
  els.btnFullscreen.textContent = fs ? "🗗" : "⛶";
}

/* ===================== 渲染 ===================== */

function render() {
  // 播放/暂停按钮
  setPlayIcon();

  // 进度条
  if (!isSeeking) {
    const pct = state.duration > 0 ? (state.timePos / state.duration) * 1000 : 0;
    els.progress.value = String(Math.max(0, Math.min(1000, pct)));
  }
  els.timeCurrent.textContent = formatTime(state.timePos);
  els.timeTotal.textContent = formatTime(state.duration);

  // 音量
  els.volume.value = String(state.volume);
  setMuteIcon();

  // 文件信息
  const hasFile = !!state.path;
  els.emptyState.classList.toggle("visible", !hasFile);
  els.emptyState.classList.toggle("hidden", hasFile);
  els.nowPlaying.classList.toggle("hidden", !hasFile);
  els.nowPlaying.classList.toggle("visible", hasFile);
  if (hasFile) {
    els.npTitle.textContent = fileName(state.path);
    els.npSub.textContent = state.pause ? "已暂停" : state.eofReached ? "播放结束" : "播放中";
  }
}

/* ===================== 播放控制 ===================== */

async function togglePause() {
  try {
    await invoke("toggle_pause");
  } catch (e) {
    notifyError(e);
  }
}

async function stopPlayback() {
  try {
    await invoke("stop_playback");
  } catch (e) {
    notifyError(e);
  }
}

async function seekBy(delta: number) {
  try {
    await invoke("seek_by", { delta });
  } catch (e) {
    notifyError(e);
  }
}

async function seekTo(seconds: number) {
  try {
    await invoke("seek", { seconds });
  } catch (e) {
    notifyError(e);
  }
}

async function setVolume(volume: number) {
  try {
    await invoke("set_volume", { volume });
  } catch (e) {
    notifyError(e);
  }
}

async function toggleMute() {
  try {
    await invoke("toggle_mute");
  } catch (e) {
    notifyError(e);
  }
}

async function toggleFullscreen() {
  try {
    await invoke("toggle_fullscreen");
  } catch (e) {
    notifyError(e);
  }
}

async function openFileDialog() {
  try {
    const path = await invoke<string | null>("open_file_dialog");
    if (path) {
      await invoke("open_file", { path });
    }
  } catch (e) {
    notifyError(e);
  }
}

/** 根据扩展名决定：视频走 loadfile，字幕走 sub-add */
async function handleDroppedPath(path: string) {
  const ext = path.split(".").pop()?.toLowerCase() ?? "";
  const subtitleExts = ["srt", "ass", "ssa", "vtt", "sub"];
  try {
    if (subtitleExts.includes(ext)) {
      await invoke("open_subtitle", { path });
    } else {
      await invoke("open_file", { path });
    }
  } catch (e) {
    notifyError(e);
  }
}

function notifyError(e: unknown) {
  const msg = typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
  console.error("[iplayer]", msg);
  els.npSub.textContent = `错误：${msg}`;
}

/* ===================== 事件绑定 ===================== */

function bindEvents() {
  // —— 播放控制 ——
  els.btnPlay.addEventListener("click", () => void togglePause());
  els.btnStop.addEventListener("click", () => void stopPlayback());
  els.btnPrev.addEventListener("click", () => void seekBy(-5));
  els.btnNext.addEventListener("click", () => void seekBy(5));

  // —— 文件 ——
  els.btnOpen.addEventListener("click", () => void openFileDialog());

  // —— 音量 ——
  els.volume.addEventListener("input", () => {
    const v = Number(els.volume.value);
    els.btnMute.textContent = v === 0 ? "🔇" : v < 50 ? "🔉" : "🔊";
  });
  els.volume.addEventListener("change", () => {
    void setVolume(Number(els.volume.value));
  });
  els.btnMute.addEventListener("click", () => void toggleMute());

  // —— 全屏 ——
  els.btnFullscreen.addEventListener("click", () => void toggleFullscreen());

  // —— 进度条：拖拽时抑制回跳，松手后跳转 ——
  els.progress.addEventListener("input", () => {
    isSeeking = true;
    const ratio = Number(els.progress.value) / 1000;
    els.timeCurrent.textContent = formatTime(ratio * state.duration);
  });
  els.progress.addEventListener("change", () => {
    const ratio = Number(els.progress.value) / 1000;
    void seekTo(ratio * state.duration);
    isSeeking = false;
  });
  els.progress.addEventListener("pointerup", () => {
    isSeeking = false;
  });

  // —— 标题栏 ——
  els.btnMinimize.addEventListener("click", () => void win.minimize());
  els.btnMaximize.addEventListener("click", () => void win.toggleMaximize());
  els.btnClose.addEventListener("click", () => void win.close());

  // —— 键盘快捷键 ——
  window.addEventListener("keydown", (e) => {
    if (e.target instanceof HTMLInputElement) return; // 不劫持滑块上的按键
    switch (e.key) {
      case " ":
        e.preventDefault();
        void togglePause();
        break;
      case "ArrowLeft":
        e.preventDefault();
        void seekBy(-5);
        break;
      case "ArrowRight":
        e.preventDefault();
        void seekBy(5);
        break;
      case "ArrowUp":
        e.preventDefault();
        void setVolume(Math.min(100, state.volume + 5));
        break;
      case "ArrowDown":
        e.preventDefault();
        void setVolume(Math.max(0, state.volume - 5));
        break;
      case "m":
      case "M":
        void toggleMute();
        break;
      case "f":
      case "F":
        void toggleFullscreen();
        break;
      case "Escape": {
        void invoke("exit_fullscreen").catch(() => undefined);
        break;
      }
      case "o":
      case "O":
        void openFileDialog();
        break;
    }
  });
}

/* ===================== 状态同步 ===================== */

function subscribeToMpvEvents() {
  void listen<{ name: string; data: unknown }>("mpv:property-change", (event) => {
    const { name, data } = event.payload;
    switch (name) {
      case "time-pos":
        if (typeof data === "number") state.timePos = data;
        break;
      case "duration":
        if (typeof data === "number") state.duration = data;
        break;
      case "pause":
        if (typeof data === "boolean") state.pause = data;
        break;
      case "volume":
        if (typeof data === "number") state.volume = data;
        break;
      case "mute":
        if (typeof data === "boolean") state.mute = data;
        break;
      case "eof-reached":
        if (typeof data === "boolean") state.eofReached = data;
        break;
      case "path":
        if (typeof data === "string") state.path = data;
        else if (data === null) state.path = null;
        break;
      default:
        break;
    }
    render();
  });

  // 全屏状态同步
  void listen<boolean>("mpv:fullscreen", (event) => {
    setFullscreenIcon(event.payload);
  });
}

/* ===================== 初始化 ===================== */

async function init() {
  bindEvents();
  subscribeToMpvEvents();

  // 拖拽文件到窗口（视频 / 字幕）
  webview.onDragDropEvent((event) => {
    if (event.payload.type === "over") {
      els.emptyState.classList.add("drag-hover");
      return;
    }
    if (event.payload.type === "drop") {
      els.emptyState.classList.remove("drag-hover");
      const paths = event.payload.paths;
      if (paths.length > 0) void handleDroppedPath(paths[0]);
      return;
    }
    if (event.payload.type === "leave") {
      els.emptyState.classList.remove("drag-hover");
    }
  });

  try {
    // 启动 mpv + 连接 Named Pipe + 注册属性观察
    await invoke("start");

    // 拉取初始状态
    const initial = await invoke<Record<string, unknown>>("get_initial_state");
    if (typeof initial["time-pos"] === "number") state.timePos = initial["time-pos"] as number;
    if (typeof initial["duration"] === "number") state.duration = initial["duration"] as number;
    if (typeof initial["pause"] === "boolean") state.pause = initial["pause"] as boolean;
    if (typeof initial["volume"] === "number") state.volume = initial["volume"] as number;
    if (typeof initial["mute"] === "boolean") state.mute = initial["mute"] as boolean;
    if (typeof initial["eof-reached"] === "boolean") state.eofReached = initial["eof-reached"] as boolean;
    if (typeof initial["path"] === "string") state.path = initial["path"] as string;
    render();
  } catch (e) {
    notifyError(e);
  }
}

void init();
