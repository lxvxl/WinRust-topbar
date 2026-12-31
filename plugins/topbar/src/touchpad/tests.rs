//! HID assembly through the new tap recognizer, without a live pad or system writes.
use super::tap::TapTracker;
use crate::ptp::Frames;

fn report(frames: &mut Frames, tap: &mut TapTracker, count: Option<u32>, fingers: &[(bool, (f32, f32))], now: u64) -> Vec<usize> {
    let mut out = vec![];
    frames.report(count, fingers.iter().copied(), |pts| out.extend(tap.frame(pts, now)));
    out
}

#[test]
fn parallel_three_and_four_finger_taps_end_on_zero_contact_reports() {
    for n in [3, 4] {
        let (mut frames, mut tap) = (Frames::default(), TapTracker::default());
        let fingers: Vec<_> = (0..n).map(|i| (true, (10.0 + i as f32 * 15.0, 20.0))).collect();
        assert!(report(&mut frames, &mut tap, Some(n as u32), &fingers, 0).is_empty());
        assert_eq!(report(&mut frames, &mut tap, Some(0), &[], 90), vec![n]);
        assert!(report(&mut frames, &mut tap, Some(0), &[], 95).is_empty());
    }
}

#[test]
fn hybrid_zero_count_continuations_do_not_finish_a_tap_early() {
    let (mut frames, mut tap) = (Frames::default(), TapTracker::default());
    for now in [0, 40] {
        assert!(report(&mut frames, &mut tap, Some(3), &[(true, (10.0, 20.0))], now).is_empty());
        assert!(report(&mut frames, &mut tap, Some(0), &[(true, (30.0, 20.0))], now).is_empty());
        assert!(report(&mut frames, &mut tap, Some(0), &[(true, (50.0, 20.0))], now).is_empty());
    }
    assert_eq!(report(&mut frames, &mut tap, Some(0), &[(false, (0.0, 0.0))], 90), vec![3]);
}

#[test]
fn missing_lift_is_cancelled_without_triggering_even_after_a_short_touch() {
    let (mut frames, mut tap) = (Frames::default(), TapTracker::default());
    let fingers = [(true, (10.0, 20.0)), (true, (30.0, 20.0)), (true, (50.0, 20.0))];
    assert!(report(&mut frames, &mut tap, Some(3), &fingers, 0).is_empty());
    tap.cancel();
    frames = Frames::default();
    assert!(report(&mut frames, &mut tap, Some(0), &[], 250).is_empty());
    assert!(report(&mut frames, &mut tap, Some(3), &fingers, 300).is_empty());
    assert_eq!(report(&mut frames, &mut tap, Some(0), &[], 380), vec![3]);
}

#[test]
fn swipe_that_returns_to_its_start_is_not_a_tap() {
    let (mut frames, mut tap) = (Frames::default(), TapTracker::default());
    for (now, offset) in [(0, 0.0), (40, 15.0), (80, 0.0)] {
        let fingers = [(true, (10.0 + offset, 20.0)), (true, (30.0 + offset, 20.0)), (true, (50.0 + offset, 20.0))];
        assert!(report(&mut frames, &mut tap, Some(3), &fingers, now).is_empty());
    }
    assert!(report(&mut frames, &mut tap, Some(0), &[], 100).is_empty());
}
