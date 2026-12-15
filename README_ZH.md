# rossresscut

[English](README.md) · **简体中文**

用 Rust + [egui](https://github.com/emilk/egui) 写的原生轻量级无损媒体剪切工具，支持 Windows 与
Linux。打开媒体、进程内预览、在时间轴上划出片段，然后不重新编码地导出。

> **这是一个 vibe coding 项目。** 代码几乎全部由 AI coding agent 根据简短的人类指令生成，
> 人负责需求、取舍与验收。
> 它是自用与学习性质的个人项目，所以 **Issue、Discussions、Wiki 与 Pull Request 均已关闭**。
> 没有支持承诺，也没有路线图。愿意的话可以在 GPL 下自行 fork。

<img width="1679" height="979" alt="图片" src="https://github.com/user-attachments/assets/eee4e2b2-f37e-4201-8171-d8ec87a25ba8" />

## 功能

- **预览**：进程内 libmpv + 硬件解码，时间轴背景波形与关键帧索引；支持按帧、按秒、按片段导航。
- **剪切**：设置切点、分割、删除、排序、合并、反转、多选、复制粘贴与撤销重做；片段可以禁用而不是
  删除。
- **导出**：默认 stream copy、多片段拼接、可选的智能裁切、按片段生成章节（可逐章移除而不删除
  片段）、字幕裁剪、流选择、批处理队列，以及可复制的 FFmpeg 命令日志。
- **分析**：场景检测与基于音量的自动切分；打开媒体时可以把容器章节转成片段。
- **桌面集成**：原生文件对话框、拖放、可改键的快捷键、项目文件（`*.rrc`）、Windows 便携 zip
  与 pacman 包。

## “无损”是怎么做到的

普通导出用 `-c copy` 复制压缩后的数据包，音频和视频完全不解码，所以画质与源一致，导出速度只受
磁盘 I/O 限制。

代价是 stream copy 只能从关键帧开始。如果片段起点落在两个关键帧之间，输出会从上一个关键帧开始，
界面会提示。智能裁切通过只重新编码片段的头尾来避免这一点，并明确标注为重新编码。

## 安装

每个 [Release](https://github.com/GRFTSOL/rossresscut/releases) 都会附带构建产物：

| 平台 | 产物 | 说明 |
| --- | --- | --- |
| Windows 10/11 x64 | `rossresscut-<version>-windows-x64.zip` | 解压后直接运行 `rossresscut.exe`；已内置 `libmpv-2.dll`、`ffmpeg.exe`、`ffprobe.exe`。 |
| Arch Linux x86_64 | `rossresscut-<version>-1-x86_64.pkg.tar.zst` | `sudo pacman -U <文件>`；运行时依赖 `mpv`、`ffmpeg`。 |

## 从源码构建

Linux：

```bash
sudo pacman -S --needed rust ffmpeg mpv
cargo build --release
./target/release/rossresscut
```

Windows（原生 MSVC 工具链）：

```powershell
# 官方 Windows 版不提供 mpv.lib，先用 scripts/mpv-import-lib.sh 从 DLL 生成，
# 再让构建指向它所在目录。
$env:MPV_LIBRARY_DIR = "C:/data/mpv-msvc"
cargo build --release
```

运行期 `libmpv-2.dll` 必须和 exe 放在同一目录。工具链细节、打包脚本与测试环境见
[`docs/development_ZH.md`](docs/development_ZH.md)。

本地检查（fmt、clippy、测试、构建）：

```bash
./scripts/check.sh
```

## 配置

`config.toml` 位于 Windows 的 `%APPDATA%\rossresscut\`，其他平台位于
`$XDG_CONFIG_HOME/rossresscut/`（通常是 `~/.config/rossresscut/`）。

```toml
[general]
language = "en"              # 或 "zh_hans"
theme = "dark"               # 或 "light"

[preview]
seek_step_micros = 6666667   # 滚轮步长
backend = "auto-safe"        # libmpv 的 hwdec 值

[export]
chapters = false
smart_cut = false
```

默认快捷键与完整设置布局见 [`docs/ui-guidelines_ZH.md`](docs/ui-guidelines_ZH.md)。

## 日志

发布版没有控制台。日志按 UTC 日期写入 `rossresscut-<YYYY-MM-DD>.log`，位于 Windows 的
`%LOCALAPPDATA%\rossresscut\` 或其他平台的 `$XDG_STATE_HOME/rossresscut/`（通常
`~/.local/state`）；同一天多次运行会追加到同一文件。panic 记录写入同目录的 `crash.log`。

当前运行的日志、日志文件与崩溃日志位置、可复制的最近错误与诊断摘要位于
**工具 > 日志与诊断**。

## 已知限制

- 未开启智能裁切时，stream copy 的片段起点会落在前一个关键帧。
- 含 B 帧的素材上，落在关键帧之间的结束点可能留下短暂画面停留；智能裁切通过重新编码尾帧消除它。
- 外部 FFmpeg 回退路径的按帧步进使用标称帧时长，对可变帧率素材只是近似。
- 暂时没有安装器：Windows 提供便携 zip，Linux 提供 pacman 包。

## 许可证

**GPL-3.0-or-later**，见 [`LICENSE`](LICENSE)。

`libmpv` 是 GPL-2.0-or-later，Rust 依赖是 MIT / Apache-2.0，都与 GPLv3 兼容。完整清单（含内置
字体）见 [`ATTRIBUTION.md`](ATTRIBUTION_ZH.md)。

## 文档

| 内容 | 文档 |
| --- | --- |
| 架构与数据流 | [`docs/architecture_ZH.md`](docs/architecture_ZH.md) |
| 媒体模型与整数时间 | [`docs/media-model_ZH.md`](docs/media-model_ZH.md) |
| UI 约定、设置与快捷键 | [`docs/ui-guidelines_ZH.md`](docs/ui-guidelines_ZH.md) |
| FFmpeg / 导出规则 | [`docs/media-rules_ZH.md`](docs/media-rules_ZH.md) |
| 编码规范与测试 | [`docs/coding-standards_ZH.md`](docs/coding-standards_ZH.md) |
| 构建、命令、权限 | [`docs/development_ZH.md`](docs/development_ZH.md) |
| 发布流程 | [`RELEASING_ZH.md`](RELEASING_ZH.md) |
| 变更记录 | [`CHANGELOG_ZH.md`](CHANGELOG_ZH.md) |
| 产品目标 | [`GOALS_ZH.md`](GOALS_ZH.md) |
| 后续开发计划与待办 | [`PLANS_ZH.md`](PLANS_ZH.md) |
| 初始开发计划（归档） | [`docs/history/initial-dev-plan_ZH.md`](docs/history/initial-dev-plan_ZH.md) |
| Agent 硬约束 | [`AGENTS_ZH.md`](AGENTS_ZH.md) |
| 架构决策 | [`docs/decisions/`](docs/decisions/) |

## 状态

计划中的阶段已全部完成。后续只做功能完善与缺陷修复。
