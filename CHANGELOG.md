# Changelog

Notable changes per release. Release notes with artifact checksums live on the
GitHub releases page.

## 0.5.1

### Added

- Settings has a new "Segments" tab; "Action after deleting a segment" selects whether the
  previous (default) or next neighbouring segment is selected.

### Changed

- UI adjustment for the segment list selection.

## 0.5.0

### Added

- Export logging and diagnostics: export start, validation rejection, completion, failure and
  cancellation are written to the log with the final output path, stage, exit status and FFmpeg
  stderr. The Tools menu has a "Logs and diagnostics" window showing the current run's log tail,
  the daily log file and crash log paths, with copy actions for the latest error and diagnostic
  summary.
- Daily log files named `rossresscut-YYYY-MM-DD.log`; runs on the same UTC day append to the same
  file.
- Export output protection: an existing output is rejected unless the user explicitly chooses
  "Overwrite and export". Exports are written to a temporary file next to the target and moved
  into place only after success; cancellation and failure remove only that incomplete temporary
  file and leave existing files and the source untouched.

## 0.4.6

### Added

- Dropping an `.rrc` project file (or passing it on the command line) opens the project
  instead of probing it as media.

### Fixed

- Smart cut no longer re-encodes keyframe-aligned segments: the seek landing probe reads the
  stream time base from FFmpeg's `framecrc` output instead of a 1 ms Matroska timestamp, and
  copied segments tolerate the presentation delay of B-frame reordering.
- Export errors number segments from 1 and refer to "exported segment", matching the segment
  list in the UI.

## 0.4.5

### Fixed

- Keyframe stepping no longer stalls when a keyframe's PTS is within about 1 ms of the fast seek
  target.
- Segment labels no longer wrap in the side panel: buttons fill the row, and the panel has a
  dynamic minimum width that follows the current font.
- The chapter remove / restore button keeps clear of the vertical scrollbar.
- Dragging a file into the window now focuses it, so shortcuts work immediately.

## 0.4.4

### Added

- Remove a chapter from the export without deleting its segment: the Chapters tab has a remove
  button per chapter and a restore button for hidden ones.

### Fixed

- Keyframe stepping now lands on the intended keyframe even with sub-millisecond timestamps, and
  no longer falls back to a one-second step while the keyframe index is still building.

## 0.4.3

### Added

- Keyframe stepping, bound to `Alt+←` / `Alt+→`, with buttons outside the
  second-step buttons.
- `Alt+E` opens the export panel; pressing it again runs the export.
- The analysed span of the timeline is tinted while the waveform is being
  extracted.
- About window: centred title with aligned version and licence rows.
- A per-session log at `%LOCALAPPDATA%\rossresscut\rossresscut.log` (or the XDG
  state directory), next to `crash.log`.
- `rossresscut-<version>-windows-x64-lite.zip`, a Windows package without the
  bundled libmpv / FFmpeg binaries.
- This changelog.

### Changed

- Previous / next second are now `Shift+←` / `Shift+→`; `Alt+←` / `Alt+→` moved
  to keyframe stepping.
- Keyframe buttons use fast-forward / rewind icons; second-step buttons use
  step-forward / backward icons.
- Documentation translated to English; Chinese originals kept as `*_ZH.md`.
- README rewritten with a screenshot; machine-specific setup moved to
  `docs/local-environment.md`.
- The Windows portable package is now built by GitHub Actions on `v*` tags,
  together with the lite package.

### Fixed

- Source chapters no longer mix into the chapters generated for a multi-segment
  export.
- Selecting a segment in the right-hand list no longer moves the playhead.
- Wheel seeking keeps working after an `Alt` shortcut on Windows (timeline,
  preview and volume popup).

## 0.4.2

- Windows title bar merged with the menu bar; menu layout and bottom row reworked.
- Batch queue and playback info toggles moved to the View menu; settings moved to
  Tools.
- Settings window became a separate OS window with General / Preview / Export /
  Shortcuts tabs; the preview tab selects the libmpv hwdec backend.
- Previous / next second became buttons; frame stepping kept on `,` / `.`.
- Volume button and popup reworked.
- The executed-ffmpeg-commands window lists every command of the session.
- Fixed the silence dialog staying in the "analysing" state after analysis ended.
- About window lists third-party licences.

## 0.4.1

- Wheel seek uses a fixed step (6.67 s by default) instead of keyframes;
  configurable in settings and stored as `[preview] seek_step_micros`.
- `Ctrl` + wheel seeks ±10 s.
- Settings window scrolls, with a width cap; shortcuts are laid out in two paired
  columns with click-to-record and `Backspace` to clear.
- Scene detection shows progress; cancelling kills FFmpeg.
- Multi-size `.ico` application icon embedded in the executable.
