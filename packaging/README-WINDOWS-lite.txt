Rossresscut @VERSION@ - Windows x86_64 便携包（精简版）
======================================================

构建：@DATE@（Windows 原生 MSVC 构建）。
许可证：GPL-3.0-or-later，见 LICENSE 与 ATTRIBUTION.md。

文件说明
--------

- rossresscut.exe   主程序
- LICENSE / ATTRIBUTION.md

本包不包含 libmpv-2.dll、ffmpeg.exe、ffprobe.exe。运行前需要自行提供：

- libmpv-2.dll：与 rossresscut.exe 放在同一目录，或位于 PATH。
- ffmpeg.exe / ffprobe.exe：位于 PATH，或与 rossresscut.exe 同目录。

运行
----

把上述文件准备好后，双击 rossresscut.exe，或在终端运行：

    rossresscut.exe <媒体文件>

配置文件：%APPDATA%\rossresscut\config.toml
项目文件扩展名：.rrc

日志与崩溃
----------

程序是 GUI 子系统，双击运行时没有控制台。日志按 UTC 日期写入：

    %LOCALAPPDATA%\rossresscut\rossresscut-YYYY-MM-DD.log

同一天多次运行会追加到同一文件。程序内「工具 -> 日志与诊断」可查看本次运行的日志、日志文件
与崩溃日志的位置，并可复制最近错误与诊断摘要。

- 启动阶段失败会弹一个原生错误对话框，不会静默退出。
- 未捕获的 panic 会追加到 %LOCALAPPDATA%\rossresscut\crash.log，包含版本号、
  时间与堆栈；反馈问题时请附上该文件。

故障排查
--------

1. 双击后没有任何反应、也没有任何报错？

   检查当天的 rossresscut-YYYY-MM-DD.log 与 crash.log。wgpu 的 D3D12 后端会从 PATH 里加载
   dxcompiler.dll；如果 PATH 里有旧版 Windows SDK 的 bin 目录，初始化会失败，
   日志表现为：

       DxcCreateInstance failed: 不支持此接口 (0x80004002)
       Failed to create surface for any enabled backend: {}

   处理：把该 SDK bin 目录从用户 PATH 移除。

2. 提示缺少 libmpv-2.dll？

   本包不含该 DLL，请自行准备 mpv 的 Windows 构建并放到 exe 同目录或 PATH。

3. 首次运行有 SmartScreen 提示（exe 未签名）：更多信息 -> 仍要运行。

已知限制
--------

- 多段导出的起点仍会回退到关键帧；智能裁切会重编码片段头尾。
- 图形字幕（PGS/DVD/DVB）不裁剪；只使用第一个文本字幕轨。
- 批处理暂不支持智能裁切。
- 预览硬件解码由 libmpv 的 hwdec=auto-safe 选择。

第三方组件
----------

- libmpv-2.dll：mpv，GPL-2.0-or-later（需自行提供）。
- ffmpeg / ffprobe：FFmpeg（需自行提供）。
- 本项目代码：GPL-3.0-or-later。
