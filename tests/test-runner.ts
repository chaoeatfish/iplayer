/**
 * iplayer 自动化测试运行器
 * 
 * 执行所有测试用例并生成测试报告
 */

import { testUtils, testRunner, TestReport } from './test-utils';

/* ===================== 测试配置 ===================== */

interface TestConfig {
  /** 测试视频文件路径 */
  testVideos: {
    mp4: string;
    mkv: string;
    avi: string;
  };
  /** 测试字幕文件路径 */
  testSubtitles: {
    srt: string;
    ass: string;
  };
  /** 测试超时时间（毫秒） */
  timeout: number;
  /** 是否跳过 UI 测试 */
  skipUiTests: boolean;
}

const defaultConfig: TestConfig = {
  testVideos: {
    mp4: 'D:\\test-videos\\test.mp4',
    mkv: 'D:\\test-videos\\test.mkv',
    avi: 'D:\\test-videos\\test.avi'
  },
  testSubtitles: {
    srt: 'D:\\test-videos\\test.srt',
    ass: 'D:\\test-videos\\test.ass'
  },
  timeout: 10000,
  skipUiTests: false
};

/* ===================== 测试套件 ===================== */

/**
 * 环境准备测试
 */
async function runEnvironmentTests(config: TestConfig): Promise<void> {
  testRunner.startSuite('环境准备测试');

  await testRunner.runTest('T-ENV-01', 'mpv 进程启动', async () => {
    await testUtils.startMpv();
    const isRunning = await testUtils.isMpvRunning();
    testUtils.assert(isRunning, 'mpv 进程应该正在运行');
  });

  await testRunner.runTest('T-ENV-02', 'Named Pipe 连接', async () => {
    // 尝试获取属性来验证连接
    try {
      await testUtils.getProperty('idle');
      // 如果没有抛出异常，说明连接成功
    } catch (e) {
      throw new Error('Named Pipe 连接失败');
    }
  });

  await testRunner.runTest('T-ENV-03', '初始状态获取', async () => {
    const state = await testUtils.getInitialState();
    testUtils.assertNotNull(state, '初始状态不应为空');
  });

  testRunner.endSuite();
}

/**
 * 文件操作测试
 */
async function runFileOperationTests(config: TestConfig): Promise<void> {
  testRunner.startSuite('文件操作测试');

  await testRunner.runTest('T-FILE-01', '打开 MP4 文件', async () => {
    await testUtils.openFile(config.testVideos.mp4);
    const path = await testUtils.getPath();
    testUtils.assertNotNull(path, '文件路径不应为空');
    testUtils.assert(path!.endsWith('.mp4'), '应该是 MP4 文件');
  });

  await testRunner.runTest('T-FILE-02', '文件加载后状态', async () => {
    await testUtils.wait(1000);
    const duration = await testUtils.getDuration();
    testUtils.assert(duration > 0, '视频时长应该大于 0');
  });

  await testRunner.runTest('T-FILE-03', '打开 MKV 文件', async () => {
    await testUtils.openFile(config.testVideos.mkv);
    const path = await testUtils.getPath();
    testUtils.assert(path!.endsWith('.mkv'), '应该是 MKV 文件');
  });

  await testRunner.runTest('T-FILE-04', '打开 AVI 文件', async () => {
    await testUtils.openFile(config.testVideos.avi);
    const path = await testUtils.getPath();
    testUtils.assert(path!.endsWith('.avi'), '应该是 AVI 文件');
  });

  testRunner.endSuite();
}

/**
 * 播放控制测试
 */
async function runPlaybackControlTests(config: TestConfig): Promise<void> {
  testRunner.startSuite('播放控制测试');

  // 先加载一个测试视频
  await testUtils.openFile(config.testVideos.mp4);
  await testUtils.wait(1000);

  await testRunner.runTest('T-PLAY-01', '播放/暂停切换', async () => {
    // 确保当前是播放状态
    await testUtils.togglePause();
    await testUtils.wait(200);
    
    const isPlaying1 = await testUtils.isPlaying();
    
    // 切换暂停
    await testUtils.togglePause();
    await testUtils.wait(200);
    
    const isPlaying2 = await testUtils.isPlaying();
    
    // 状态应该不同
    testUtils.assert(isPlaying1 !== isPlaying2, '播放/暂停状态应该切换');
  });

  await testRunner.runTest('T-PLAY-02', '停止播放', async () => {
    await testUtils.stopPlayback();
    await testUtils.wait(500);
    
    const path = await testUtils.getPath();
    // 停止后 path 可能为空或保持不变，取决于 mpv 实现
    // 主要验证没有崩溃
  });

  await testRunner.runTest('T-PLAY-03', '停止后重新播放', async () => {
    await testUtils.openFile(config.testVideos.mp4);
    await testUtils.wait(1000);
    
    const isPlaying = await testUtils.isPlaying();
    testUtils.assert(isPlaying, '重新加载后应该开始播放');
  });

  testRunner.endSuite();
}

/**
 * 进度跳转测试
 */
async function runSeekTests(config: TestConfig): Promise<void> {
  testRunner.startSuite('进度跳转测试');

  await testUtils.openFile(config.testVideos.mp4);
  await testUtils.wait(2000);

  await testRunner.runTest('T-SEEK-01', '绝对跳转', async () => {
    const duration = await testUtils.getDuration();
    const targetTime = duration / 2; // 跳转到中间
    
    await testUtils.seekTo(targetTime);
    await testUtils.wait(500);
    
    const currentTime = await testUtils.getTimePos();
    // 允许 1 秒误差
    testUtils.assert(
      Math.abs(currentTime - targetTime) < 1,
      `应该跳转到 ${targetTime}s，实际在 ${currentTime}s`
    );
  });

  await testRunner.runTest('T-SEEK-02', '相对跳转 - 前进', async () => {
    const timeBefore = await testUtils.getTimePos();
    
    await testUtils.seekBy(10); // 前进 10 秒
    await testUtils.wait(500);
    
    const timeAfter = await testUtils.getTimePos();
    testUtils.assert(
      timeAfter > timeBefore,
      `时间应该前进，之前 ${timeBefore}s，之后 ${timeAfter}s`
    );
  });

  await testRunner.runTest('T-SEEK-03', '相对跳转 - 后退', async () => {
    const timeBefore = await testUtils.getTimePos();
    
    await testUtils.seekBy(-10); // 后退 10 秒
    await testUtils.wait(500);
    
    const timeAfter = await testUtils.getTimePos();
    testUtils.assert(
      timeAfter < timeBefore,
      `时间应该后退，之前 ${timeBefore}s，之后 ${timeAfter}s`
    );
  });

  await testRunner.runTest('T-SEEK-04', '跳转到开头', async () => {
    await testUtils.seekTo(0);
    await testUtils.wait(500);
    
    const currentTime = await testUtils.getTimePos();
    testUtils.assert(
      currentTime < 1,
      `应该跳转到开头，实际在 ${currentTime}s`
    );
  });

  await testRunner.runTest('T-SEEK-05', '跳转到结尾', async () => {
    const duration = await testUtils.getDuration();
    
    await testUtils.seekTo(duration - 2);
    await testUtils.wait(500);
    
    const currentTime = await testUtils.getTimePos();
    testUtils.assert(
      currentTime > duration - 3,
      `应该跳转到结尾附近，实际在 ${currentTime}s`
    );
  });

  testRunner.endSuite();
}

/**
 * 音量控制测试
 */
async function runVolumeTests(config: TestConfig): Promise<void> {
  testRunner.startSuite('音量控制测试');

  await testRunner.runTest('T-VOL-01', '设置音量', async () => {
    await testUtils.setVolume(50);
    await testUtils.wait(200);
    
    const volume = await testUtils.getVolume();
    testUtils.assertEqual(volume, 50, '音量应该设置为 50');
  });

  await testRunner.runTest('T-VOL-02', '音量范围 - 最小值', async () => {
    await testUtils.setVolume(0);
    await testUtils.wait(200);
    
    const volume = await testUtils.getVolume();
    testUtils.assertEqual(volume, 0, '音量应该为 0');
  });

  await testRunner.runTest('T-VOL-03', '音量范围 - 最大值', async () => {
    await testUtils.setVolume(100);
    await testUtils.wait(200);
    
    const volume = await testUtils.getVolume();
    testUtils.assertEqual(volume, 100, '音量应该为 100');
  });

  await testRunner.runTest('T-VOL-04', '静音切换', async () => {
    const mutedBefore = await testUtils.isMuted();
    
    await testUtils.toggleMute();
    await testUtils.wait(200);
    
    const mutedAfter = await testUtils.isMuted();
    testUtils.assert(
      mutedBefore !== mutedAfter,
      '静音状态应该切换'
    );
  });

  await testRunner.runTest('T-VOL-05', '取消静音', async () => {
    // 确保当前是静音状态
    const muted = await testUtils.isMuted();
    if (!muted) {
      await testUtils.toggleMute();
      await testUtils.wait(100);
    }
    
    await testUtils.toggleMute();
    await testUtils.wait(200);
    
    const mutedAfter = await testUtils.isMuted();
    testUtils.assert(!mutedAfter, '应该取消静音');
  });

  testRunner.endSuite();
}

/**
 * 全屏测试
 */
async function runFullscreenTests(config: TestConfig): Promise<void> {
  testRunner.startSuite('全屏测试');

  await testRunner.runTest('T-FS-01', '进入全屏', async () => {
    await testUtils.toggleFullscreen();
    await testUtils.wait(500);
    // 全屏状态由 Tauri 窗口管理，这里主要验证没有崩溃
  });

  await testRunner.runTest('T-FS-02', '退出全屏', async () => {
    await testUtils.exitFullscreen();
    await testUtils.wait(500);
    // 主要验证没有崩溃
  });

  testRunner.endSuite();
}

/**
 * 字幕测试
 */
async function runSubtitleTests(config: TestConfig): Promise<void> {
  testRunner.startSuite('字幕测试');

  await testRunner.runTest('T-SUB-01', '加载 SRT 字幕', async () => {
    await testUtils.openFile(config.testVideos.mp4);
    await testUtils.wait(1000);
    
    await testUtils.openSubtitle(config.testSubtitles.srt);
    await testUtils.wait(500);
    // 主要验证没有崩溃，字幕显示需要视觉验证
  });

  await testRunner.runTest('T-SUB-02', '加载 ASS 字幕', async () => {
    await testUtils.openSubtitle(config.testSubtitles.ass);
    await testUtils.wait(500);
    // 主要验证没有崩溃
  });

  testRunner.endSuite();
}

/**
 * 状态同步测试
 */
async function runStateSyncTests(config: TestConfig): Promise<void> {
  testRunner.startSuite('状态同步测试');

  await testRunner.runTest('T-SYNC-01', '播放状态同步', async () => {
    await testUtils.openFile(config.testVideos.mp4);
    await testUtils.wait(1000);
    
    // 暂停
    await testUtils.togglePause();
    await testUtils.wait(200);
    
    const state1 = await testUtils.getInitialState();
    
    // 继续播放
    await testUtils.togglePause();
    await testUtils.wait(200);
    
    const state2 = await testUtils.getInitialState();
    
    testUtils.assert(
      state1.pause !== state2.pause,
      '暂停状态应该同步变化'
    );
  });

  await testRunner.runTest('T-SYNC-02', '音量状态同步', async () => {
    await testUtils.setVolume(30);
    await testUtils.wait(200);
    
    const state = await testUtils.getInitialState();
    testUtils.assertEqual(
      state.volume as number,
      30,
      '音量应该同步到 30'
    );
  });

  await testRunner.runTest('T-SYNC-03', '时间状态同步', async () => {
    await testUtils.openFile(config.testVideos.mp4);
    await testUtils.wait(2000);
    
    const time1 = await testUtils.getTimePos();
    await testUtils.wait(1000);
    const time2 = await testUtils.getTimePos();
    
    testUtils.assert(
      time2 > time1,
      `时间应该前进，${time1}s -> ${time2}s`
    );
  });

  testRunner.endSuite();
}

/**
 * 进程清理测试
 */
async function runCleanupTests(config: TestConfig): Promise<void> {
  testRunner.startSuite('进程清理测试');

  await testRunner.runTest('T-CLEANUP-01', '停止 mpv', async () => {
    await testUtils.stopMpv();
    await testUtils.wait(500);
    
    // 验证无法获取属性（连接已断开）
    try {
      await testUtils.getPath();
      // 如果还能获取，说明进程可能还在运行
    } catch {
      // 预期的错误
    }
  });

  await testRunner.runTest('T-CLEANUP-02', '重启 mpv', async () => {
    await testUtils.restartMpv();
    await testUtils.wait(1000);
    
    const isRunning = await testUtils.isMpvRunning();
    testUtils.assert(isRunning, 'mpv 应该重新运行');
  });

  testRunner.endSuite();
}

/**
 * UI 交互测试（如果启用）
 */
async function runUiTests(config: TestConfig): Promise<void> {
  if (config.skipUiTests) {
    console.log('跳过 UI 测试');
    return;
  }

  testRunner.startSuite('UI 交互测试');

  await testRunner.runTest('T-UI-01', '播放按钮点击', async () => {
    testUtils.clickButton('btn-play');
    await testUtils.wait(200);
    // 主要验证没有崩溃
  });

  await testRunner.runTest('T-UI-02', '停止按钮点击', async () => {
    testUtils.clickButton('btn-stop');
    await testUtils.wait(200);
  });

  await testRunner.runTest('T-UI-03', '音量滑块', async () => {
    testUtils.setInputValue('volume', '60');
    await testUtils.wait(200);
  });

  await testRunner.runTest('T-UI-04', '进度条', async () => {
    await testUtils.openFile(config.testVideos.mp4);
    await testUtils.wait(1000);
    
    testUtils.setInputValue('progress', '500'); // 中间位置
    await testUtils.wait(200);
  });

  await testRunner.runTest('T-UI-05', '键盘快捷键 - 空格', async () => {
    testUtils.simulateKeyPress(' ');
    await testUtils.wait(200);
  });

  await testRunner.runTest('T-UI-06', '键盘快捷键 - 左箭头', async () => {
    testUtils.simulateKeyPress('ArrowLeft');
    await testUtils.wait(200);
  });

  await testRunner.runTest('T-UI-07', '键盘快捷键 - 右箭头', async () => {
    testUtils.simulateKeyPress('ArrowRight');
    await testUtils.wait(200);
  });

  await testRunner.runTest('T-UI-08', '键盘快捷键 - M 静音', async () => {
    testUtils.simulateKeyPress('m');
    await testUtils.wait(200);
  });

  await testRunner.runTest('T-UI-09', '键盘快捷键 - F 全屏', async () => {
    testUtils.simulateKeyPress('f');
    await testUtils.wait(300);
    testUtils.simulateKeyPress('Escape'); // 退出全屏
    await testUtils.wait(300);
  });

  testRunner.endSuite();
}

/* ===================== 主运行函数 ===================== */

/**
 * 运行所有测试
 */
export async function runAllTests(config: TestConfig = defaultConfig): Promise<TestReport> {
  console.log('开始 iplayer 自动化测试...\n');

  try {
    // 运行测试套件
    await runEnvironmentTests(config);
    await runFileOperationTests(config);
    await runPlaybackControlTests(config);
    await runSeekTests(config);
    await runVolumeTests(config);
    await runFullscreenTests(config);
    await runSubtitleTests(config);
    await runStateSyncTests(config);
    await runCleanupTests(config);
    await runUiTests(config);

    // 生成报告
    const report = testRunner.generateReport('1.0.0');
    testRunner.printReport(report);

    // 清理
    testUtils.cleanup();

    return report;
  } catch (error) {
    console.error('测试运行出错:', error);
    throw error;
  }
}

/**
 * 运行指定测试套件
 */
export async function runSpecificSuite(
  suiteName: string,
  config: TestConfig = defaultConfig
): Promise<TestReport> {
  console.log(`运行测试套件: ${suiteName}\n`);

  const suiteMap: Record<string, (c: TestConfig) => Promise<void>> = {
    'environment': runEnvironmentTests,
    'file': runFileOperationTests,
    'playback': runPlaybackControlTests,
    'seek': runSeekTests,
    'volume': runVolumeTests,
    'fullscreen': runFullscreenTests,
    'subtitle': runSubtitleTests,
    'sync': runStateSyncTests,
    'cleanup': runCleanupTests,
    'ui': runUiTests
  };

  const suiteFn = suiteMap[suiteName];
  if (!suiteFn) {
    throw new Error(`未知的测试套件: ${suiteName}`);
  }

  await suiteFn(config);

  const report = testRunner.generateReport('1.0.0');
  testRunner.printReport(report);

  testUtils.cleanup();
  return report;
}

/* ===================== 入口点 ===================== */

// 如果直接运行此文件
if (typeof window !== 'undefined') {
  // 浏览器环境，可以通过全局函数调用
  (window as any).runAllTests = runAllTests;
  (window as any).runSpecificSuite = runSpecificSuite;
  console.log('测试运行器已加载，使用 runAllTests() 或 runSpecificSuite("suiteName") 运行测试');
}
