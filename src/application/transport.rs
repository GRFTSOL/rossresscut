//! Playback transport commands: play, pause, seek, scrub and stepping.

use crate::domain::media::{KeyframeIndex, MediaStream};
use crate::domain::time::{Duration, Timestamp};

use super::Application;
use super::playback::clamp_position;

impl Application {
    /// Starts or resumes playback.
    pub fn play(&mut self) {
        let Some(media) = self.media.as_ref() else {
            return;
        };
        self.playback.play(media);
    }

    /// Pauses playback at the current position.
    pub fn pause(&mut self) {
        let duration = self.duration();
        self.playback.pause(duration);
    }

    /// Toggles between play and pause.
    pub fn toggle_playback(&mut self) {
        if self.playback.playing {
            self.pause();
        } else {
            self.play();
        }
    }

    /// Seeks to `position`, clamped to the media bounds.
    pub fn seek(&mut self, position: Timestamp) {
        let Some(media) = self.media.as_ref() else {
            return;
        };
        let target = clamp_position(position, media.duration);
        self.playback.seek(target, media);
    }

    /// Requests a transient scrub preview at `position`.
    ///
    /// Scrub previews use a fast keyframe seek and may show a frame from before
    /// `position`. Use [`Self::seek`] for an accurate preview and playback
    /// position.
    pub fn scrub(&mut self, position: Timestamp) {
        let Some(media) = self.media.as_ref() else {
            return;
        };
        let target = clamp_position(position, media.duration);
        self.playback.scrub(target, media);
    }

    /// Pauses playback and moves by one second.
    ///
    /// The target is clamped to the media; the keyframe index is no longer used
    /// for interactive stepping. The position is captured before pausing so the
    /// elapsed time since the last frame is not added to the step.
    pub fn step_second(&mut self, forward: bool) {
        let base = self.playback.position;
        if self.playback.playing {
            self.pause();
        }
        self.playback.position = base;
        self.skip(if forward { 1_000_000 } else { -1_000_000 });
    }

    /// Pauses playback and moves to the previous or next keyframe.
    ///
    /// The keyframe index is built in the background. Until it is available,
    /// mpv snaps to the neighbouring keyframe directly; without mpv this is a
    /// no-op, so a keyframe button never moves to a position that is not a
    /// keyframe. Nothing happens when there is no keyframe in the requested
    /// direction.
    pub fn step_keyframe(&mut self, forward: bool) {
        let base = self.playback.position;
        let Some(duration) = self.media.as_ref().map(|media| media.duration) else {
            return;
        };
        let Some(index) = self.keyframes.as_ref() else {
            // The ffprobe index is still building. Ask mpv to snap to the
            // neighbouring keyframe instead of guessing with a one-second
            // step, so a keyframe button never lands on a non-keyframe.
            #[cfg(feature = "mpv-preview")]
            if self.playback.mpv_present() {
                if self.playback.playing {
                    self.pause();
                }
                self.playback.seek_keyframe_relative(forward);
                return;
            }
            log::debug!("keyframe index is not ready; ignoring the keyframe step");
            return;
        };

        let target = if forward {
            index.next(base)
        } else {
            index.previous(base)
        };
        let Some(target) = target else {
            return;
        };
        let margin = keyframe_seek_margin(index, target);

        if self.playback.playing {
            self.pause();
        }
        self.playback.position = base;
        let target = clamp_position(target, duration);
        let seek_position = Timestamp::from_micros(target.micros().saturating_add(margin));
        let Some(media) = self.media.as_ref() else {
            return;
        };
        self.playback.seek_keyframe(target, seek_position, media);
    }

    /// Seeks to the start of the media.
    pub fn seek_to_start(&mut self) {
        self.seek(Timestamp::ZERO);
    }

    /// Seeks to the end of the media.
    pub fn seek_to_end(&mut self) {
        if let Some(duration) = self.duration() {
            self.seek(Timestamp::from_micros(
                i64::try_from(duration.micros()).unwrap_or(i64::MAX),
            ));
        }
    }

    /// Seeks to the selected segment's start.
    pub fn seek_to_selected_segment_start(&mut self) {
        let Some(segment) = self
            .selected_segment
            .and_then(|id| self.timeline.get(id).copied())
        else {
            return;
        };
        self.seek(segment.start());
    }

    /// Seeks to the selected segment's end.
    pub fn seek_to_selected_segment_end(&mut self) {
        let Some(segment) = self
            .selected_segment
            .and_then(|id| self.timeline.get(id).copied())
        else {
            return;
        };
        self.seek(segment.end());
    }

    /// Pauses playback and moves by one source frame.
    ///
    /// The mpv backend uses mpv's native `frame-step` / `frame-back-step`, so
    /// the step follows decoded frame boundaries. The external FFmpeg fallback
    /// uses the nominal frame duration, which is approximate for VFR sources.
    pub fn step_frame(&mut self, forward: bool) {
        if self.playback.playing {
            self.pause();
        }
        #[cfg(feature = "mpv-preview")]
        if let Some(mpv) = self.playback.mpv.as_ref() {
            match mpv.frame_step(forward) {
                Ok(()) => return,
                Err(error) => {
                    log::warn!("mpv frame step failed: {error}; using a time-based step");
                }
            }
        }
        let micros = i64::try_from(self.frame_duration().micros()).unwrap_or(33_333);
        self.skip(if forward { micros } else { -micros });
    }

    fn frame_duration(&self) -> Duration {
        let rate = self.media.as_ref().and_then(|media| {
            media.streams.iter().find_map(|stream| match stream {
                MediaStream::Video(video) => video.frame_rate,
                _ => None,
            })
        });
        rate.and_then(|rate| {
            let numerator = u128::from(rate.numerator());
            let denominator = u128::from(rate.denominator());
            let micros = denominator.checked_mul(1_000_000)? / numerator;
            u64::try_from(micros).ok().map(Duration::from_micros)
        })
        .unwrap_or(Duration::from_micros(33_333))
    }

    /// Moves the playback position by `delta_micros` and clamps it to the media.
    pub fn skip(&mut self, delta_micros: i64) {
        let Some(media) = self.media.as_ref() else {
            return;
        };
        let Some(position) = self.playback.position.micros().checked_add(delta_micros) else {
            log::warn!("relative seek overflowed; ignoring it");
            return;
        };
        let target = clamp_position(Timestamp::from_micros(position), media.duration);
        self.playback.seek(target, media);
    }
}

/// How far past a keyframe's PTS a fast seek aims.
///
/// mpv's keyframe seek (`hr-seek=no`) rounds the target enough that a value at
/// the exact PTS can still land on the previous keyframe. Two milliseconds is
/// past that rounding while staying below one frame of any realistic rate.
const KEYFRAME_SEEK_MARGIN_MICROS: i64 = 2_000;

/// Returns the offset to add to `target` so the fast seek selects it.
///
/// The margin is capped at half the distance to the next keyframe, so an
/// intra-only source can never skip a keyframe.
fn keyframe_seek_margin(index: &KeyframeIndex, target: Timestamp) -> i64 {
    let gap = index
        .next(target)
        .map_or(KEYFRAME_SEEK_MARGIN_MICROS, |next| {
            (next.micros() - target.micros()).max(0) / 2
        });
    gap.clamp(1, KEYFRAME_SEEK_MARGIN_MICROS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyframe_seek_margin_uses_the_full_margin_for_normal_gaps() {
        let index = KeyframeIndex::new(vec![
            Timestamp::from_micros(53_753_700),
            Timestamp::from_micros(57_689_967),
        ]);

        assert_eq!(
            keyframe_seek_margin(&index, Timestamp::from_micros(53_753_700)),
            KEYFRAME_SEEK_MARGIN_MICROS
        );
        // The last keyframe has no next keyframe and still gets the margin.
        assert_eq!(
            keyframe_seek_margin(&index, Timestamp::from_micros(57_689_967)),
            KEYFRAME_SEEK_MARGIN_MICROS
        );
    }

    #[test]
    fn keyframe_seek_margin_never_reaches_the_next_keyframe() {
        let index = KeyframeIndex::new(vec![
            Timestamp::from_micros(1_000),
            Timestamp::from_micros(2_000),
        ]);

        // Half of the 1 ms gap is 500 us, below the 2 ms cap.
        assert_eq!(
            keyframe_seek_margin(&index, Timestamp::from_micros(1_000)),
            500
        );
    }
}
