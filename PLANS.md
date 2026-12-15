# Development Plan

This is the working plan for work after Phase 8. The original Phase 0–8 plan is archived in
[`docs/history/initial-dev-plan.md`](docs/history/initial-dev-plan.md); per-phase verification
records are in [`docs/history/completed-phases.md`](docs/history/completed-phases.md).

## Scope and constraints

- Personal self-use / learning project; issues, discussions, the wiki and pull requests stay
  closed. There is no support commitment.
- Release scope stays the Windows 10/11 x64 portable / lite zips and the Arch Linux pacman
  package. Installers and additional distribution channels are out of scope.
- Work continues as small feature changes and bug fixes without Phase numbering. Real tradeoffs
  still require an ADR.
- Follow the hard constraints in `AGENTS.md`; behavior changes update `CHANGELOG.md`.

## Priority list

| Priority | Status | Item | Goal / boundary |
| --- | --- | --- | --- |
| P0 | Completed | Export logging and diagnostic window | Record export start, validation errors, failures and cancellations with output path, stage, exit status and FFmpeg stderr. Keep an in-memory log tail for a UI window with copy-error, copy-diagnostics, and log / crash path display. Export failures must be visible in the log. |
| P0 | Completed | Output overwrite protection and cleanup | Never overwrite an existing output silently. Show the conflict and require an explicit choice. On cancel or failure remove only an incomplete output created by this job; never touch pre-existing files or the source file. |
| P1 | Pending | Export preflight summary | Before export show enabled segment count, requested total duration, non-keyframe start rollback against the keyframe index, whether smart cut will re-encode, overlapping repeated duration, and output conflict status. |
| P1 | Pending | Centralized dependency diagnostics | Check FFmpeg / FFprobe availability and versions plus libmpv preview status asynchronously; report log and crash paths; when a tool is missing, explain where it is looked up (`PATH` or next to the executable). |
| P1 | Pending | Project source relocation | Make rebind the primary action when a project source is missing, keep segments and chapters, and validate basic file metadata before accepting a replacement. |
| P2 | Pending | Overlap and order visibility | Mark overlapping segments and repeated duration in the export summary or segment list without changing the Timeline EDL semantics. |
| P2 | Pending | Automatic cut preview | Before applying scene or silence cuts, preview candidate segments on the timeline and offer replace or append. Existing checkpoint undo remains. |
| P2 | Pending | Test and documentation sync | Document runtime-generated H.265 / VFR / B-frame fixtures, keep fixture docs aligned with tests, and consider a routine Windows smoke job. |

## Backlog

### Subtitles (deferred)

Current status: only the first text subtitle track is extracted to SRT, cropped and remuxed;
graphic subtitles stay stream copy. Deferred items:

- Selecting and exporting multiple subtitle tracks; visibility of embedded subtitle streams.
- Policy for PGS / DVD / DVB graphic subtitles and font / container compatibility.
- Subtitle offset, character encoding, default and language stream metadata.
- Centralizing subtitle export settings in the UI.
- Verifying subtitle timing across multi-segment exports.

### Batch (evaluate removal)

Batch export is rarely used in day-to-day work. Batch compatibility checks, retries and preflight
are not planned. If removal is confirmed, handle it as a separate change covering
`src/application/batch.rs`, the batch UI and menu, the multi-file drop dialog's batch action,
`tests/batch_export.rs`, and related documentation. Multi-file merge stays independent.

### Automatic cuts

Scene detection and silence-based auto cut replace the whole Timeline and rely on undo for
recovery. Candidate preview before applying is tracked under P2; new thresholds or a confidence
model are added only if actual use requires them.

## Explicitly not planned

- Expanding release channels, installers or community support.
- Batch preflight, compatibility tables or per-item retries while batch is under removal review.
- Subtitle system work before it is scheduled from the backlog.
- A browser / Web UI runtime or a full non-linear editor (see `GOALS.md`).
- Timeline thumbnails (see `GOALS.md`).

## Workflow

- Handle the smallest next step; do not implement a whole feature set at once.
- After completing a change: update the tests, affected docs and ADRs, `CHANGELOG.md`, and this
  plan when priorities or status change.
- Follow the Definition of done in `docs/development.md`; features, refactors, formatting and
  dependency upgrades stay in separate changes.
