/**
 * iplayer 测试辅助工具
 * 
 * 提供测试所需的工具函数和断言方法
 */

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

/* ===================== 类型定义 ===================== */

export interface TestResult {
  id: string;
  name: string;
  status: 'pass' | 'fail' | 'skip' | 'error';
  duration: number;
  error?: string;
  details?: Record<string, unknown>;
}

export interface TestSuite {
  name: string;
  tests: TestResult[];
  startTime: number;
  endTime?: number;
}

export interface TestReport {
  timestamp: string;
  version: string;
  suites: TestSuite[];
  summary: {
    total: number;
    passed: number;
    failed: number;
    skipped: number;
    errors: number;
  };
}

/* ===================== 测试工具类 ===================== */

export class TestUtils {
  private static instance: TestUtils;
  private eventListeners: Array<() => void> = [];

  static getInstance(): TestUtils {
    if (!TestUtils.instance) {
      TestUtils.instance = new TestUtils();
    }
    return TestUtils.instance;
  }

  /* ---------- 断言方法 ---------- */

  assert(condition: boolean, message: string): void {
    if (!condition) {
      throw new Error(`断言失败: ${message}`);
    }
  }

  assertEqual<T>(actual: T, expected: T, message: string): void {
    if (actual !== expected) {
      throw new Error(`${message}: 期望 ${expected}，实际 ${actual}`);
    }
  }

  assertNotNull<T>(value: T | null | undefined, message: string): asserts value is T {
    if (value === null || value === undefined) {
      throw new Error(`${message}: 值不应为空`);
    }
  }

  assertRange(value: number, min: number, max: number, message: string): void {
    if (value < min || value > max) {
      throw new Error(`${message}: ${value} 不在范围 [${min}, ${max}] 内`);
    }
  }

  /* ---------- 等待方法 ---------- */

  async wait(ms: number): Promise<void> {
    return new Promise(resolve => setTimeout(resolve, ms));
  }

  async waitFor(
    condition: () => Promise<boolean>,
    timeout: number = 5000,
    interval: number = 100
  ): Promise<boolean> {
    const start = Date.now();
    while (Date.now() - start < timeout) {
      if (await condition()) {
        return true;
      }
      await this.wait(interval);
    }
    return false;
  }

  async waitForEvent<T>(
    eventName: string,
    timeout: number = 5000
  ): Promise<T> {
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        reject(new Error(`等待事件 ${eventName} 超时`));
      }, timeout);

      const unlisten = listen<T>(eventName, (event) => {
        clearTimeout(timer);
        unlisten.then(fn => fn());
        resolve(event.payload);
      });

      this.eventListeners.push(() => {
        clearTimeout(timer);
        unlisten.then(fn => fn());
      });
    });
  }

  /* ---------- mpv 操作方法 ---------- */

  async startMpv(): Promise<void> {
    await invoke("start");
    await this.wait(500); // 等待 mpv 完全启动
  }

  async stopMpv(): Promise<void> {
    await invoke("stop");
    await this.wait(200);
  }

  async restartMpv(): Promise<void> {
    await invoke("restart");
    await this.wait(500);
  }

  async openFile(path: string): Promise<void> {
    await invoke("open_file", { path });
    await this.wait(1000); // 等待文件加载
  }

  async togglePause(): Promise<void> {
    await invoke("toggle_pause");
    await this.wait(100);
  }

  async stopPlayback(): Promise<void> {
    await invoke("stop_playback");
    await this.wait(200);
  }

  async seekTo(seconds: number): Promise<void> {
    await invoke("seek", { seconds });
    await this.wait(200);
  }

  async seekBy(delta: number): Promise<void> {
    await invoke("seek_by", { delta });
    await this.wait(200);
  }

  async setVolume(volume: number): Promise<void> {
    await invoke("set_volume", { volume });
    await this.wait(100);
  }

  async toggleMute(): Promise<void> {
    await invoke("toggle_mute");
    await this.wait(100);
  }

  async toggleFullscreen(): Promise<void> {
    await invoke("toggle_fullscreen");
    await this.wait(300);
  }

  async exitFullscreen(): Promise<void> {
    await invoke("exit_fullscreen");
    await this.wait(300);
  }

  async openSubtitle(path: string): Promise<void> {
    await invoke("open_subtitle", { path });
    await this.wait(500);
  }

  /* ---------- 状态查询方法 ---------- */

  async getInitialState(): Promise<Record<string, unknown>> {
    return await invoke("get_initial_state");
  }

  async getProperty(name: string): Promise<unknown> {
    return await invoke("get_property", { name });
  }

  async isPlaying(): Promise<boolean> {
    const pause = await this.getProperty("pause") as boolean;
    return !pause;
  }

  async getTimePos(): Promise<number> {
    return await this.getProperty("time-pos") as number;
  }

  async getDuration(): Promise<number> {
    return await this.getProperty("duration") as number;
  }

  async getVolume(): Promise<number> {
    return await this.getProperty("volume") as number;
  }

  async isMuted(): Promise<boolean> {
    return await this.getProperty("mute") as boolean;
  }

  async getPath(): Promise<string | null> {
    return await this.getProperty("path") as string | null;
  }

  /* ---------- 进程检查方法 ---------- */

  async isMpvRunning(): Promise<boolean> {
    try {
      const path = await this.getPath();
      return true; // 如果能获取属性，说明 mpv 在运行
    } catch {
      return false;
    }
  }

  /* ---------- UI 操作方法 ---------- */

  clickButton(id: string): void {
    const btn = document.getElementById(id) as HTMLButtonElement;
    if (btn) {
      btn.click();
    } else {
      throw new Error(`按钮 ${id} 不存在`);
    }
  }

  setInputValue(id: string, value: string): void {
    const input = document.getElementById(id) as HTMLInputElement;
    if (input) {
      input.value = value;
      input.dispatchEvent(new Event('input', { bubbles: true }));
      input.dispatchEvent(new Event('change', { bubbles: true }));
    } else {
      throw new Error(`输入元素 ${id} 不存在`);
    }
  }

  getElementText(id: string): string {
    const el = document.getElementById(id);
    if (!el) {
      throw new Error(`元素 ${id} 不存在`);
    }
    return el.textContent || '';
  }

  isElementVisible(id: string): boolean {
    const el = document.getElementById(id);
    if (!el) return false;
    return el.classList.contains('visible') && !el.classList.contains('hidden');
  }

  /* ---------- 键盘模拟方法 ---------- */

  simulateKeyPress(key: string): void {
    const event = new KeyboardEvent('keydown', {
      key,
      bubbles: true,
      cancelable: true
    });
    window.dispatchEvent(event);
  }

  /* ---------- 清理方法 ---------- */

  cleanup(): void {
    this.eventListeners.forEach(unlisten => unlisten());
    this.eventListeners = [];
  }
}

/* ===================== 测试运行器 ===================== */

export class TestRunner {
  private suites: TestSuite[] = [];
  private currentSuite: TestSuite | null = null;

  startSuite(name: string): void {
    this.currentSuite = {
      name,
      tests: [],
      startTime: Date.now()
    };
  }

  endSuite(): void {
    if (this.currentSuite) {
      this.currentSuite.endTime = Date.now();
      this.suites.push(this.currentSuite);
      this.currentSuite = null;
    }
  }

  async runTest(
    id: string,
    name: string,
    testFn: () => Promise<void>
  ): Promise<TestResult> {
    const start = Date.now();
    const result: TestResult = {
      id,
      name,
      status: 'pass',
      duration: 0
    };

    try {
      await testFn();
      result.status = 'pass';
    } catch (error) {
      result.status = 'fail';
      result.error = error instanceof Error ? error.message : String(error);
    }

    result.duration = Date.now() - start;

    if (this.currentSuite) {
      this.currentSuite.tests.push(result);
    }

    return result;
  }

  generateReport(version: string = '1.0.0'): TestReport {
    const allTests = this.suites.flatMap(s => s.tests);

    return {
      timestamp: new Date().toISOString(),
      version,
      suites: this.suites,
      summary: {
        total: allTests.length,
        passed: allTests.filter(t => t.status === 'pass').length,
        failed: allTests.filter(t => t.status === 'fail').length,
        skipped: allTests.filter(t => t.status === 'skip').length,
        errors: allTests.filter(t => t.status === 'error').length
      }
    };
  }

  printReport(report: TestReport): void {
    console.log('\n' + '='.repeat(60));
    console.log('iplayer 测试报告');
    console.log('='.repeat(60));
    console.log(`时间: ${report.timestamp}`);
    console.log(`版本: ${report.version}`);
    console.log('-'.repeat(60));

    for (const suite of report.suites) {
      console.log(`\n测试套件: ${suite.name}`);
      console.log('-'.repeat(40));

      for (const test of suite.tests) {
        const statusIcon = test.status === 'pass' ? '✓' : 
                          test.status === 'fail' ? '✗' : 
                          test.status === 'skip' ? '○' : '!';
        const statusColor = test.status === 'pass' ? '\x1b[32m' : 
                           test.status === 'fail' ? '\x1b[31m' : 
                           test.status === 'skip' ? '\x1b[33m' : '\x1b[35m';
        const resetColor = '\x1b[0m';

        console.log(`  ${statusColor}${statusIcon}${resetColor} ${test.id}: ${test.name} (${test.duration}ms)`);
        
        if (test.error) {
          console.log(`    错误: ${test.error}`);
        }
      }
    }

    console.log('\n' + '='.repeat(60));
    console.log('测试汇总:');
    console.log(`  总计: ${report.summary.total}`);
    console.log(`  通过: \x1b[32m${report.summary.passed}\x1b[0m`);
    console.log(`  失败: \x1b[31m${report.summary.failed}\x1b[0m`);
    console.log(`  跳过: \x1b[33m${report.summary.skipped}\x1b[0m`);
    console.log(`  错误: \x1b[35m${report.summary.errors}\x1b[0m`);
    console.log(`  通过率: ${((report.summary.passed / report.summary.total) * 100).toFixed(1)}%`);
    console.log('='.repeat(60) + '\n');
  }
}

/* ===================== 导出单例 ===================== */

export const testUtils = TestUtils.getInstance();
export const testRunner = new TestRunner();
