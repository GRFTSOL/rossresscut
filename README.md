# rossresscut

**English** · [简体中文](README_ZH.md)

A native, lightweight lossless media cutter for Windows and Linux, written in Rust with
[egui](https://github.com/emilk/egui). Open a file, preview it in-process, mark segments on the
timeline, and export them without re-encoding.

> **This is a vibe-coding project.** Nearly all of the code was written by AI coding agents from
> short human instructions; the human side is requirements, design choices, and acceptance.
> It is a personal project for learning and everyday use, so **issues, discussions, the wiki and
> pull requests are disabled**. There is no support commitment and no roadmap.
> You are welcome to fork it under the GPL.

<img width="1679" height="979" alt="Screenshot" src="https://github.com/user-attachments/assets/707ed9fc-7080-4c6e-b33c-b089e414e409" />

## Features

- **Preview**: in-process libmpv with hardware decoding, a waveform and a keyframe index; frame,
  second and segment navigation.
- **Cutting**: in/out points, split, delete, reorder, merge, invert, multi-select, copy/paste and
  undo/redo. Segments can be disabled without deleting them.
- **Export**: stream copy by default, multi-segment concat, opt-in smart cut, generated chapters
  (each can be dropped without dropping its segment), subtitle trimming, stream selection, a batch
  queue, and a copyable log of every FFmpeg command.
- **Analysis**: scene detection and silence-based auto cut; container chapters become segments
  when a file is opened.
- **Desktop**: native file dialogs, drag & drop, rebindable shortcuts, project files (`*.rrc`),
  a portable Windows zip and a pacman package.

## How "lossless" works

A normal export copies the compressed packets with `-c copy`, so audio and video are never touched
and export speed is limited by disk I/O.

The trade-off is that a stream copy can only start on a keyframe. If a segment starts between
keyframes, the output begins at the previous keyframe and the UI says so. Smart cut avoids this by
re-encoding only the head and tail, and it is explicitly labelled as re-encoding.

## Install

Prebuilt artifacts are attached to each
[release](https://github.com/GRFTSOL/rossresscut/releases):

| Platform | Artifact | Notes |
| --- | --- | --- |
| Windows 10/11 x64 | `rossresscut-<version>-windows-x64.zip` | Unzip and run `rossresscut.exe`. `libmpv-2.dll`, `ffmpeg.exe` and `ffprobe.exe` are bundled. |
| Arch Linux x86_64 | `rossresscut-<version>-1-x86_64.pkg.tar.zst` | `sudo pacman -U <file>`. Runtime deps: `mpv`, `ffmpeg`. |

## Build from source

Linux:

```bash
sudo pacman -S --needed rust ffmpeg mpv
cargo build --release
./target/release/rossresscut
```

Windows (native MSVC toolchain):

```powershell
# mpv.lib is not shipped with the official Windows build; generate it with
# scripts/mpv-import-lib.sh, then point the build at it.
$env:MPV_LIBRARY_DIR = "C:/data/mpv-msvc"
cargo build --release
```

`libmpv-2.dll` must sit next to the executable at runtime. Full toolchain notes, packaging scripts
and the test setup are in [`docs/development.md`](docs/development.md).

Run the local gate (fmt, clippy, tests, build):

```bash
./scripts/check.sh
```

## Configuration

`config.toml` is written to `%APPDATA%\rossresscut\` on Windows and
`$XDG_CONFIG_HOME/rossresscut/` (usually `~/.config/rossresscut/`) elsewhere.

```toml
[general]
language = "en"              # or "zh_hans"
theme = "dark"               # or "light"

[preview]
seek_step_micros = 6666667   # wheel step
backend = "auto-safe"        # libmpv hwdec value

[export]
chapters = false
smart_cut = false
```

Default shortcuts and the full settings layout are in
[`docs/ui-guidelines.md`](docs/ui-guidelines.md).

## Logs

A release build has no console. Logs are written per UTC date to
`rossresscut-<YYYY-MM-DD>.log` under `%LOCALAPPDATA%\rossresscut\` on Windows or
`$XDG_STATE_HOME/rossresscut/` (`~/.local/state` otherwise); runs on the same day append to the
same file. Panic reports go to `crash.log` in the same directory.

The current run's log, the log and crash log paths, and copyable recent-error / diagnostic
summaries are available under **Tools > Logs and diagnostics**.

## Limitations

- A stream-copy segment starts at the previous keyframe unless smart cut is enabled.
- With B-frames, an end point between keyframes can leave a short freeze on the last frame.
  Smart cut removes it by re-encoding the tail.
- Frame stepping in the external FFmpeg fallback uses the nominal frame duration, which is
  approximate for variable-frame-rate sources.
- There is no installer yet: Windows ships a portable zip, Linux a pacman package.

## License

**GPL-3.0-or-later** — see [`LICENSE`](LICENSE).

`libmpv` is GPL-2.0-or-later and the Rust dependencies are MIT / Apache-2.0; both are compatible
with GPLv3. The full list, including the bundled font, is in [`ATTRIBUTION.md`](ATTRIBUTION.md).

## Documentation

| Topic | Document |
| --- | --- |
| Architecture and data flow | [`docs/architecture.md`](docs/architecture.md) |
| Media model and integer time | [`docs/media-model.md`](docs/media-model.md) |
| UI conventions, settings and shortcuts | [`docs/ui-guidelines.md`](docs/ui-guidelines.md) |
| FFmpeg / export rules | [`docs/media-rules.md`](docs/media-rules.md) |
| Coding standards and tests | [`docs/coding-standards.md`](docs/coding-standards.md) |
| Build, commands, permissions | [`docs/development.md`](docs/development.md) |
| Release process | [`RELEASING.md`](RELEASING.md) |
| Changelog | [`CHANGELOG.md`](CHANGELOG.md) |
| Product goals | [`GOALS.md`](GOALS.md) |
| Development plan and backlog | [`PLANS.md`](PLANS.md) |
| Initial development plan (archive) | [`docs/history/initial-dev-plan.md`](docs/history/initial-dev-plan.md) |
| Hard constraints for agents | [`AGENTS.md`](AGENTS.md) |
| Architecture decisions | [`docs/decisions/`](docs/decisions/) |

## Status

All planned phases are complete. Development continues as small feature work and bug fixes.
