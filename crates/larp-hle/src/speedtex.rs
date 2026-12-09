//! perso: textures that keep rising while the camera moves fast, the
//! settings' `texture_speed_drop` row. Build 1.0.2.1 only (the hooks
//! table's `mip_counts`).
//!
//! The title's texture streaming follows the camera's speed
//! (`tex_stream_motion_state_update_q`). At or over a threshold, while its
//! motion state lets it (byte +0x1D), `tex_stream_band_motion_demote_q`
//! lowers the bands that were rising: textures stop moving to finer levels
//! and the ones on their way up go back down, so HD arrives only once the
//! camera slows. With the row off, the threshold (+0x30,
//! `g_tex_stream_speed_threshold_q`) is held far above any speed the game
//! reaches, so nothing is lowered for speed; the title's own value is put
//! back when the row is on again. The streaming budget (the caps lowered
//! under memory pressure) is not touched.
//!
//! A thread checks the threshold four times a second. The log says the
//! title's threshold, and every five minutes how much of the time the
//! camera was at or over it and how often the title wrote its value back
//! over the held one (if that is most of the time, holding it does not
//! work and a detour would be needed).

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// In the motion state: the speed (f32), the byte that lets rising bands
/// be lowered, and the speed they are lowered from (f32).
const SPEED: usize = 0x10;
const LETS: usize = 0x1D;
const THRESHOLD: usize = 0x30;

/// The threshold held with the row off: far above any speed in the game.
const HELD: f32 = 1.0e6;

const TICK: Duration = Duration::from_millis(250);
const REPORT: Duration = Duration::from_secs(300);

/// The row off: rising textures are not lowered at speed.
static OFF: AtomicBool = AtomicBool::new(false);
/// The thread follows the threshold.
static HOOKED: AtomicBool = AtomicBool::new(false);

/// The row: `off` keeps rising textures rising at speed.
pub fn set(off: bool) {
    OFF.store(off, Ordering::Release);
}

/// Whether the row is off.
pub fn is_off() -> bool {
    OFF.load(Ordering::Acquire)
}

/// A note for the menu when the row cannot work in this run; empty when it does.
pub fn status() -> String {
    if HOOKED.load(Ordering::Acquire) {
        String::new()
    } else {
        larp_core::i18n::text("status.speedtex_inactive").to_owned()
    }
}

/// Follows the title's streaming speed threshold, if the image is a build
/// the hooks table has the motion state of (`blake3_hex`, mapped at `base`).
pub fn install(blake3_hex: &str, base: usize) {
    let Some(m) = larp_game::hooks::hooks(blake3_hex).and_then(|h| h.mip_counts) else {
        tracing::warn!("textures at speed: not for this build, the texture_speed_drop option does nothing");
        return;
    };
    let at = base + m.motion;
    match std::thread::Builder::new().name("larp-speed-textures".into()).spawn(move || watch(at)) {
        Ok(_) => {
            HOOKED.store(true, Ordering::Release);
            tracing::info!("textures at speed: the title's streaming threshold is followed (F10: textures lowered at speed)");
        }
        Err(e) => tracing::warn!(error = %e, "textures at speed: no thread, the texture_speed_drop option does nothing"),
    }
}

/// What the thread keeps from one check to the next.
#[derive(Default)]
struct Watch {
    /// The title's own threshold, as last seen.
    title: Option<f32>,
    /// The held value is in place (the row off).
    holding: bool,
    /// Since the last report: checks, checks at or over the title's
    /// threshold, the fastest speed, and the times the title wrote its
    /// value back over the held one.
    checks: u32,
    over: u32,
    fastest: f32,
    written_back: u32,
}

impl Watch {
    /// One check: `now` the threshold read, `off` the row. Returns the value
    /// to write, if any.
    fn step(&mut self, now: f32, speed: f32, lets: u8, off: bool) -> Option<f32> {
        let held = now.to_bits() == HELD.to_bits();
        // A zero is the static before the title sets it, not a threshold.
        if !held && now.is_finite() && now > 0.0 {
            if self.title.map(f32::to_bits) != Some(now.to_bits()) {
                tracing::info!(threshold = now, "textures at speed: the title lowers rising textures from this speed");
            }
            if self.holding {
                self.written_back += 1;
            }
            self.title = Some(now);
        }
        if let Some(t) = self.title {
            self.checks += 1;
            if speed.is_finite() {
                self.fastest = self.fastest.max(speed);
                self.over += u32::from(lets == 1 && speed >= t);
            }
        }
        if off {
            if held || self.title.is_none() {
                return None;
            }
            if !self.holding {
                tracing::info!(held = HELD, "textures at speed: rising textures are no longer lowered at speed (texture_speed_drop = off)");
            }
            self.holding = true;
            return Some(HELD);
        }
        if !self.holding {
            return None;
        }
        self.holding = false;
        tracing::info!("textures at speed: the title's threshold is back (texture_speed_drop = on)");
        if held { self.title } else { None }
    }

    /// The summary since the last one, then counts from zero.
    fn report(&mut self, minutes: f64) {
        if let (Some(t), true) = (self.title, self.checks > 0) {
            tracing::info!(
                "textures at speed: in the last {minutes:.0} min, at or over the title's threshold ({t:.1}) {:.0}% of the time, fastest {:.1}; rising textures {}; the title wrote its threshold back {} times",
                100.0 * f64::from(self.over) / f64::from(self.checks),
                self.fastest,
                if is_off() { "kept rising" } else { "lowered at speed, as the title does" },
                self.written_back,
            );
        }
        self.checks = 0;
        self.over = 0;
        self.fastest = 0.0;
        self.written_back = 0;
    }
}

fn watch(at: usize) {
    let threshold = (at + THRESHOLD) as *mut f32;
    let mut w = Watch::default();
    let mut since = Instant::now();
    loop {
        std::thread::sleep(TICK);
        // SAFETY: the title's motion state, a static of its image, mapped for the whole run.
        let (now, speed, lets) = unsafe {
            (
                threshold.read_volatile(),
                ((at + SPEED) as *const f32).read_volatile(),
                ((at + LETS) as *const u8).read_volatile(),
            )
        };
        if let Some(v) = w.step(now, speed, lets, is_off()) {
            // SAFETY: the same; an aligned f32 the title's streaming tick reads.
            unsafe { threshold.write_volatile(v) };
        }
        if since.elapsed() >= REPORT {
            w.report(since.elapsed().as_secs_f64() / 60.0);
            since = Instant::now();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holds_only_once_the_titles_threshold_is_known_and_puts_it_back() {
        let mut w = Watch::default();
        // Row off, but nothing seen yet that is the title's: a NaN or the
        // zero of the static before the title sets it is not taken.
        assert_eq!(w.step(f32::NAN, 0.0, 0, true), None);
        assert_eq!(w.step(0.0, 0.0, 0, true), None);
        // The title's value seen: held.
        assert_eq!(w.step(20.0, 5.0, 1, true), Some(HELD));
        // Already held: nothing to write.
        assert_eq!(w.step(HELD, 30.0, 1, true), None);
        // The title wrote its value back: held again, and counted.
        assert_eq!(w.step(20.0, 30.0, 1, true), Some(HELD));
        assert_eq!(w.written_back, 1);
        // Row on: the title's value goes back.
        assert_eq!(w.step(HELD, 0.0, 1, false), Some(20.0));
        assert!(!w.holding);
        // Row on and the title's value in place: nothing to do.
        assert_eq!(w.step(20.0, 0.0, 1, false), None);
    }

    #[test]
    fn counts_time_at_speed_against_the_titles_threshold() {
        let mut w = Watch::default();
        w.step(20.0, 10.0, 1, false);
        w.step(20.0, 25.0, 1, false);
        w.step(20.0, 25.0, 0, false);
        assert_eq!((w.checks, w.over), (3, 1));
        assert_eq!(w.fastest, 25.0);
        w.report(5.0);
        assert_eq!((w.checks, w.over, w.written_back), (0, 0, 0));
    }

    #[test]
    fn the_held_value_is_never_taken_for_the_titles() {
        let mut w = Watch::default();
        assert_eq!(w.step(HELD, 0.0, 0, true), None);
        assert_eq!(w.title, None);
    }
}
