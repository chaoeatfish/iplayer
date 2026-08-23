# iplayer 测试套件

本目录包含 iplayer 视频播放器的自动化测试工具。

## 文件说明

- `test-utils.ts` - 测试辅助工具类，提供断言、等待、mpv 操作等方法
- `test-runner.ts` - 测试运行器，包含所有测试用例
- `test-config.json` - 测试配置文件

## 测试覆盖范围

### 测试套件

1. **环境准备测试** - mpv 启动、管道连接、初始状态
2. **文件操作测试** - 打开文件（MP4/MKV/AVI）、文件加载状态
3. **播放控制测试** - 播放/暂停切换、停止播放
4. **进度跳转测试** - 绝对跳转、相对跳转、边界跳转
5. **音量控制测试** - 音量设置、静音切换、音量范围
6. **全屏测试** - 进入/退出全屏
7. **字幕测试** - SRT/ASS 字幕加载
8. **状态同步测试** - mpv 与 UI 状态同步
9. **进程清理测试** - mpv 停止、重启
10. **UI 交互测试** - 按钮点击、滑块操作、键盘快捷键

## 使用方法

### 1. 准备测试环境

创建测试视频和字幕文件目录：

```bash
mkdir D:\test-videos
```

准备测试文件：
- `test.mp4` - MP4 格式测试视频
- `test.mkv` - MKV 格式测试视频
- `test.avi` - AVI 格式测试视频
- `test.srt` - SRT 格式字幕文件
- `test.ass` - ASS 格式字幕文件

### 2. 配置测试参数

编辑 `test-config.json` 文件，修改测试文件路径：

```json
{
  "testVideos": {
    "mp4": "你的MP4文件路径",
    "mkv": "你的MKV文件路径",
    "avi": "你的AVI文件路径"
  },
  "testSubtitles": {
    "srt": "你的SRT字幕路径",
    "ass": "你的ASS字幕路径"
  }
}
```

### 3. 运行测试

#### 在应用中运行

1. 启动 iplayer 应用
2. 打开开发者工具（F12）
3. 在控制台中运行：

```javascript
// 运行所有测试
await runAllTests();

// 运行指定测试套件
await runSpecificSuite('environment');
await runSpecificSuite('playback');
await runSpecificSuite('volume');
```

#### 通过 Tauri API 运行

在前端代码中导入并运行：

```typescript
import { runAllTests, runSpecificSuite } from './tests/test-runner';

// 运行所有测试
const report = await runAllTests();

// 运行指定套件
const report = await runSpecificSuite('seek');
```

### 4. 查看测试报告

测试完成后，控制台会输出格式化的测试报告，包含：
- 测试套件名称
- 每个测试用例的状态（通过/失败/跳过）
- 执行时间
- 错误信息（如果有）
- 汇总统计

## 测试用例 ID 规则

- `T-ENV-*` - 环境测试
- `T-FILE-*` - 文件操作测试
- `T-PLAY-*` - 播放控制测试
- `T-SEEK-*` - 进度跳转测试
- `T-VOL-*` - 音量控制测试
- `T-FS-*` - 全屏测试
- `T-SUB-*` - 字幕测试
- `T-SYNC-*` - 状态同步测试
- `T-CLEANUP-*` - 进程清理测试
- `T-UI-*` - UI 交互测试

## 优先级说明

- **P0** - 核心功能，必须通过
- **P1** - 重要功能，应该通过
- **P2** - 次要功能，可以跳过

## 扩展测试

### 添加新测试用例

在 `test-runner.ts` 中添加新的测试函数：

```typescript
async function runNewTests(config: TestConfig): Promise<void> {
  testRunner.startSuite('新测试套件');

  await testRunner.runTest('T-NEW-01', '新测试用例', async () => {
    // 测试逻辑
    testUtils.assert(condition, '断言消息');
  });

  testRunner.endSuite();
}
```

然后在 `runAllTests` 函数中调用：

```typescript
await runNewTests(config);
```

### 自定义断言

在 `test-utils.ts` 中添加新的断言方法：

```typescript
assertCustom(value: any, message: string): void {
  // 自定义断言逻辑
  if (!condition) {
    throw new Error(`断言失败: ${message}`);
  }
}
```

## 故障排除

### 常见问题

1. **mpv 启动失败**
   - 检查 mpv 是否在 PATH 中
   - 检查 `IPLAYER_MPV_PATH` 环境变量

2. **测试文件不存在**
   - 修改 `test-config.json` 中的文件路径
   - 确保测试文件存在且可访问

3. **测试超时**
   - 增加 `test-config.json` 中的 `timeout` 值
   - 检查系统性能

4. **UI 测试失败**
   - 确保应用窗口可见
   - 检查元素 ID 是否正确

### 调试模式

在 `test-config.json` 中设置：

```json
{
  "logLevel": "debug"
}
```

## 注意事项

1. 测试会实际启动 mpv 进程，确保系统资源充足
2. 测试过程中不要操作应用窗口
3. 某些测试需要视觉验证（如全屏、字幕显示）
4. 建议在干净的环境中运行测试

## 持续集成

可以将测试集成到 CI/CD 流程中：

```yaml
# GitHub Actions 示例
- name: Run Tests
  run: |
    npm run build
    npm run test
```

## 联系方式

如有问题或建议，请提交 Issue 或联系开发团队。
