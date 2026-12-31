//! Conservative three/four-finger taps from unordered millimetre coordinates, without contact IDs.
//! Feed complete physical frames with monotonic millisecond timestamps. Only a real empty frame
//! may finish a tap; on silence, device removal or lost frames call `cancel()`, never synthesize lift.
//! Unobserved motion/replacement at the same position cannot be distinguished without contact IDs.

type Point = (f32, f32);

// Total time includes staggered landing AND lifting: filter glitches while allowing a normal tap.
const MIN_MS: u64 = 30;
const MAX_MS: u64 = 350;
// All fingers must join within this window from the FIRST finger, including a 3 -> 4 upgrade.
const GROUP_MS: u64 = 120;
// 3 mm allows small jitter, well below gesture.rs's 10 mm swipe threshold. Measure radial
// displacement from each finger's original landing, not from the preceding frame.
const MOVE_MM: f64 = 3.0;

#[derive(Default)]
pub(crate) struct TapTracker {
    candidate: Option<Candidate>,
    blocked: bool,
    last: Option<u64>,
}

struct Candidate {
    origins: [Point; 4],
    active: u8,
    peak: usize,
    start: u64,
    lifting: bool,
}

fn distance_sq(a: Point, b: Point) -> f64 {
    // f64 also keeps subtraction/squaring finite for any finite f32 input.
    let dx = f64::from(a.0) - f64::from(b.0);
    let dy = f64::from(a.1) - f64::from(b.1);
    dx * dx + dy * dy
}

impl TapTracker {
    /// Whether a candidate needs a timeout. Rejected/cancelled contacts need no timer, but remain
    /// suppressed until a real empty frame. A timeout must call `cancel()`, not `frame(&[], now)`.
    pub(crate) fn busy(&self) -> bool {
        self.candidate.is_some()
    }

    /// Discard without emitting; quarantine resumed contacts until an observed all-up frame.
    /// Also reset the clock epoch, so a reconnected stream may use a fresh monotonic time base.
    pub(crate) fn cancel(&mut self) {
        self.candidate = None;
        self.blocked = true;
        self.last = None;
    }

    fn reject(&mut self, down: bool) -> Option<usize> {
        self.candidate = None;
        self.blocked = down;
        None
    }

    /// Returns 3 or 4 once, at physical all-up, for the peak simultaneous count of a valid tap.
    /// Count may only rise during grouping and only fall once lifting starts. A same-count frame
    /// must preserve the same set of landing neighbourhoods, regardless of input slice order.
    pub(crate) fn frame(&mut self, pts: &[(f32, f32)], now: u64) -> Option<usize> {
        let backwards = self.last.is_some_and(|last| now < last);
        self.last = Some(now);
        if backwards || pts.len() > 4 || pts.iter().any(|&(x, y)| !x.is_finite() || !y.is_finite()) {
            return self.reject(!pts.is_empty());
        }
        if self.blocked {
            self.blocked = !pts.is_empty();
            return None;
        }
        if pts.is_empty() {
            let tap = self.candidate.take()?;
            let elapsed = now - tap.start;
            return ((MIN_MS..=MAX_MS).contains(&elapsed) && (3..=4).contains(&tap.peak)).then_some(tap.peak);
        }
        let tap = self.candidate.get_or_insert(Candidate {
            origins: [(0.0, 0.0); 4], active: 0, peak: 0, start: now, lifting: false,
        });
        if now - tap.start > MAX_MS || !tap.advance(pts, now) {
            return self.reject(true);
        }
        None
    }
}

impl Candidate {
    fn advance(&mut self, pts: &[Point], now: u64) -> bool {
        let old_active = self.active;
        let old_count = old_active.count_ones() as usize;
        let old_peak = self.peak;
        self.lifting |= pts.len() < old_count;
        let adding = pts.len() > old_count;
        if adding && (self.lifting || now - self.start > GROUP_MS) {
            return false;
        }
        let mut next = 0u8;
        for &p in pts {
            let matched = (0..old_peak).find(|&i| {
                old_active & (1 << i) != 0 && distance_sq(p, self.origins[i]) <= MOVE_MM * MOVE_MM
            });
            let slot = if let Some(i) = matched {
                i
            } else {
                if !adding || self.peak == 4 {
                    return false;
                }
                // Disjoint 3 mm tracking disks prevent ambiguous assignments / finger relabelling.
                // Close or duplicate landings are deliberately rejected rather than guessed.
                if self.origins[..self.peak].iter().any(|&q| distance_sq(p, q) <= 4.0 * MOVE_MM * MOVE_MM) {
                    return false;
                }
                let i = self.peak;
                self.origins[i] = p;
                self.peak += 1;
                i
            };
            let bit = 1 << slot;
            if next & bit != 0 {
                return false;
            }
            next |= bit;
        }
        // An increase must retain EVERY previous finger, not silently replace one with new fingers.
        if pts.len() >= old_count && next & old_active != old_active {
            return false;
        }
        self.active = next;
        true
    }
}

#[cfg(test)]
#[path = "tap_tests.rs"]
mod tests;
