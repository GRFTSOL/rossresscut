# Project Goals

## 1. Project Vision

Build a native desktop media tool based on **Rust + egui + FFmpeg** that delivers the core
experience of **LosslessCut** while staying native, lightweight, fast, low on resources,
predictable, and simple in architecture.

The project focuses on **fast processing of existing media files**, not on becoming a full
non-linear video editor.

---

# 2. Core Goals

## 1. Open Media

The user can open common media files and see the file, container, duration, streams, chapters,
resolution, frame rate, and bitrate.

## 2. Media Preview

The user can play, pause, seek, step by frame or second, jump to a time, and see the current
position and duration. The preview follows timeline scrubbing and keeps audio and video in sync.
Hardware decoding is the default, and the preview must stay smooth.

The wheel steps by a configurable amount; holding the modifier key steps 10 seconds.

## 3. Timeline

The user can view the timeline, move the playhead, set in/out points, and create, edit, delete,
sort, or enable/disable Segments. Segments are colour-coded and shown with in/out markers and a
precise playhead.

Segment order is a user-observable, user-modifiable output order. Segments may overlap; they are
not automatically rejected, trimmed, or merged.

## 4. Lossless Cutting

By default an export does **no re-encoding** and uses FFmpeg stream copy. If lossless processing
is impossible because of the media format or the editing requirements, the user must be told
explicitly.

## 5. Multi-Segment Export

A single Segment, several Segments, their order, and their enabled state are all supported.
Multi-segment export interprets enabled Segments in the current Timeline order.

---

# 3. Phase Two Goals

The remaining enhancements were completed in Phases 6–7: waveform, scene detection, chapter
editing, subtitles, batch processing, metadata title, project saving, shortcut improvements,
volume-based auto splitting, chapters in exports, smart cut (ADR 0013 / 0014), and the libmpv
preview and A/V sync optimisation (ADR 0010). See `docs/history/completed-phases.md`.

---

# 4. Explicit Non-Goals

## 1. A Complete NLE

No effects, transitions, colour grading, multi-layer tracks, keyframe animation, compositing, or
motion graphics.

## 2. Implementing Codecs Ourselves

Decoding, encoding, muxing, and demuxing are left to FFmpeg.

## 3. Web UI Runtime

Trading off resource usage and startup speed, this project does not bring in a browser engine or
a Web UI runtime (Electron / Tauri / WebView / a Node.js runtime / a TypeScript or JavaScript UI).

## 4. Thumbnails

There is no timeline thumbnail strip. The timeline expresses content with the waveform and Segment
colours; the preview carries the video picture.

---

# 5. Product Principles

Prefer: fast, simple, predictable, low resource usage, keyboard-friendly, clear error messages,
and explicit lossless operations.

Avoid: overly complex settings, processing media secretly in the background, deleting files,
overwriting the source file, re-encoding the whole exported video, and building architecture in
advance for future features.

## Behavior Reference

LosslessCut is a reference implementation for product behavior, media semantics, and FFmpeg
workflows, not an architecture or code template for this project.

An ordinary lossless cut is limited by keyframes: the actual cut point may fall back to an earlier
keyframe. The UI must state this truthfully and must not describe an approximate cut point as an
exact one.

Smart cut is off by default; when enabled it re-encodes only the head and tail between keyframes,
and the user must be told explicitly which parts are not lossless.

## UI Layout Direction

The desktop UI borrows **LosslessCut**'s information zoning and operating efficiency, not its code,
assets, or visual styling; every implementation uses Rust + egui. The high-level zones are the menu
bar and media title at the top, the video preview in the centre, the timeline and timecode at the
bottom, and playback info, stream info, the Segment list, and export chapters in the side panel.
Concrete widget and desktop integration constraints are in `docs/ui-guidelines.md`.

---

# 6. First-Version Success Criteria

The user can open a video, read its media info, play, seek, set start and end positions, create
Segments, repeat, export, and get a correct output file. The whole flow should feel like a tool
dedicated to fast media processing.
