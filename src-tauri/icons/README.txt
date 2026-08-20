本目录存放应用图标（tauri.conf.json 的 bundle.icon 引用）。

打包前请先生成图标（需要一张 1024x1024 的源图）：
  npm run tauri icon ./path/to/icon.png

该命令会生成 32x32.png / 128x128.png / 128x128@2x.png / icon.ico 等文件。
开发模式（npm run tauri dev）不依赖图标文件。
