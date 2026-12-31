use super::*;

const P: [Point; 5] = [(20.0, 20.0), (40.0, 23.0), (60.0, 20.0), (80.0, 23.0), (100.0, 20.0)];

fn permutations(pts: &[Point]) -> Vec<Vec<Point>> {
    if pts.is_empty() { return vec![vec![]]; }
    let mut out = vec![];
    for i in 0..pts.len() {
        let mut rest = pts.to_vec();
        let p = rest.remove(i);
        for mut tail in permutations(&rest) {
            tail.insert(0, p);
            out.push(tail);
        }
    }
    out
}

#[test]
fn emits_only_at_all_up_once_and_can_repeat() {
    let mut t = TapTracker::default();
    assert!(!t.busy());
    for (i, n) in [3, 4, 3].into_iter().enumerate() {
        let start = 1000 * i as u64;
        assert_eq!(t.frame(&P[..n], start), None);
        assert!(t.busy());
        assert_eq!(t.frame(&P[..n], start + 40), None);
        assert_eq!(t.frame(&[], start + 80), Some(n));
        assert_eq!(t.frame(&[], start + 81), None);
        assert!(!t.busy());
    }
}

#[test]
fn every_slice_permutation_and_release_subset_is_order_independent() {
    for n in [3, 4] {
        for order in permutations(&P[..n]) {
            for mask in 1..(1 << n) {
                let mut t = TapTracker::default();
                assert_eq!(t.frame(&P[..n], 0), None);
                assert_eq!(t.frame(&order, 20), None);
                let subset: Vec<_> = order.iter().enumerate().filter(|(i, _)| mask & (1 << i) != 0).map(|(_, &p)| p).collect();
                assert_eq!(t.frame(&subset, 40), None);
                assert_eq!(t.frame(&[], 60), Some(n));
            }
        }
    }
}

#[test]
fn staggered_landing_upgrade_and_lifting_keep_the_peak() {
    let mut t = TapTracker::default();
    for (pts, now) in [(&P[1..2], 0), (&P[..2], 20), (&P[..3], 45), (&P[..4], 100), (&P[1..4], 130), (&P[2..3], 170)] {
        assert_eq!(t.frame(pts, now), None);
    }
    assert_eq!(t.frame(&[], 200), Some(4));
}

#[test]
fn duration_boundaries_include_zero_timestamp() {
    for (end, want) in [(0, None), (29, None), (30, Some(3)), (350, Some(3)), (351, None)] {
        let mut t = TapTracker::default();
        t.frame(&P[..3], 0);
        assert_eq!(t.frame(&[], end), want);
    }
}

#[test]
fn grouping_window_applies_to_both_third_and_fourth_fingers() {
    for initial in [2, 3] {
        for delay in [120, 121] {
            let mut t = TapTracker::default();
            t.frame(&P[..initial], 0);
            assert_eq!(t.frame(&P[..initial + 1], delay), None);
            assert_eq!(t.frame(&[], 180), (delay == 120).then_some(initial + 1));
        }
    }
}

#[test]
fn total_duration_starts_at_first_finger_not_full_group() {
    let mut t = TapTracker::default();
    t.frame(&P[..1], 0);
    t.frame(&P[..3], 120);
    assert_eq!(t.frame(&[], 351), None);
}

#[test]
fn long_hold_is_latched_until_all_up() {
    let mut t = TapTracker::default();
    for (pts, now) in [(&P[..3], 0), (&P[..3], 351), (&P[..2], 360), (&P[..3], 370), (&P[..3], 400), (&[], 450)] {
        assert_eq!(t.frame(pts, now), None);
    }
    assert!(!t.busy());
    t.frame(&P[..3], 500);
    assert_eq!(t.frame(&[], 550), Some(3));
}

#[test]
fn one_two_and_five_finger_sequences_never_tap() {
    for n in [1, 2, 5] {
        let mut t = TapTracker::default();
        assert_eq!(t.frame(&P[..n], 0), None);
        assert_eq!(t.frame(&P[..n.min(3)], 40), None);
        assert_eq!(t.frame(&[], 80), None);
    }
    let mut t = TapTracker::default();
    t.frame(&P[..3], 0);
    t.frame(&P, 10);
    t.frame(&P[..4], 20);
    assert_eq!(t.frame(&[], 60), None);
}

#[test]
fn small_jitter_is_radial_and_measured_from_each_landing() {
    let mut t = TapTracker::default();
    t.frame(&P[..3], 0);
    let moved: Vec<_> = P[..3].iter().map(|&(x, y)| (x + 1.8, y - 2.4)).collect();
    t.frame(&moved, 50);
    assert_eq!(t.frame(&[], 80), Some(3));
    let moved: Vec<_> = P[..3].iter().map(|&(x, y)| (x + 2.2, y + 2.2)).collect();
    t.frame(&P[..3], 100);
    t.frame(&moved, 150);
    assert_eq!(t.frame(&[], 180), None);
}

#[test]
fn single_and_whole_hand_swipes_cannot_return_to_become_taps() {
    for whole in [false, true] {
        let mut t = TapTracker::default();
        t.frame(&P[..3], 0);
        let mut moved = P[..3].to_vec();
        for p in moved.iter_mut().take(if whole { 3 } else { 1 }) { p.0 += 3.1; }
        t.frame(&moved, 30);
        t.frame(&P[..3], 60);
        assert_eq!(t.frame(&[], 90), None);
    }
}

#[test]
fn incremental_drift_and_movement_before_grouping_are_rejected() {
    for initial in [1, 3] {
        let mut t = TapTracker::default();
        t.frame(&P[..initial], 0);
        for dx in 1..=4 {
            let moved: Vec<_> = P[..initial].iter().map(|&(x, y)| (x + dx as f32, y)).collect();
            t.frame(&moved, dx * 10);
        }
        t.frame(&P[..3], 60);
        assert_eq!(t.frame(&[], 90), None);
    }
}

#[test]
fn release_phase_motion_and_relanding_are_rejected() {
    for after in [vec![P[0], P[1], P[2]], vec![P[0], P[1], P[3]], vec![(24.0, 20.0), P[1]], vec![P[0], P[3]]] {
        let mut t = TapTracker::default();
        t.frame(&P[..3], 0);
        t.frame(&P[..2], 30);
        t.frame(&after, 40);
        assert_eq!(t.frame(&[], 80), None);
    }
}

#[test]
fn count_increase_may_not_replace_existing_fingers() {
    let mut t = TapTracker::default();
    t.frame(&P[..1], 0);
    t.frame(&P[1..4], 30);
    assert_eq!(t.frame(&[], 80), None);
}

#[test]
fn close_duplicate_and_reassigned_contacts_are_conservatively_rejected() {
    for close in [P[0], (26.0, 20.0)] {
        let mut t = TapTracker::default();
        t.frame(&[P[0], close, P[2]], 0);
        assert_eq!(t.frame(&[], 80), None);
    }
    for next in [vec![P[0], P[0], P[2]], vec![P[1], P[2], P[3]], vec![P[0], P[1], (65.0, 20.0)]] {
        let mut t = TapTracker::default();
        t.frame(&P[..3], 0);
        t.frame(&next, 30);
        assert_eq!(t.frame(&[], 80), None);
    }
}

#[test]
fn nonfinite_coordinates_poison_the_entire_contact_sequence() {
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        for axis in [0, 1] {
            for phase in [0, 1, 2] {
                let mut t = TapTracker::default();
                if phase > 0 { t.frame(&P[..3], 0); }
                let mut pts = P[..if phase == 2 { 2 } else { 3 }].to_vec();
                if axis == 0 { pts[0].0 = bad; } else { pts[0].1 = bad; }
                t.frame(&pts, 20);
                t.frame(&P[..3], 40);
                assert_eq!(t.frame(&[], 80), None);
            }
        }
    }
}

#[test]
fn backwards_time_including_all_up_is_rejected_without_underflow() {
    for rollback_on_lift in [false, true] {
        let mut t = TapTracker::default();
        t.frame(&P[..3], 100);
        assert_eq!(t.frame(if rollback_on_lift { &[] } else { &P[..3] }, 99), None);
        assert_eq!(t.frame(&[], 160), None);
        t.frame(&P[..3], 200);
        assert_eq!(t.frame(&[], 250), Some(3));
    }
    let mut t = TapTracker::default();
    t.frame(&[], 100);
    t.frame(&P[..3], 99);
    assert_eq!(t.frame(&[], 150), None);
}

#[test]
fn equal_timestamps_and_large_clock_values_are_safe() {
    let mut t = TapTracker::default();
    t.frame(&P[..1], u64::MAX - 100);
    t.frame(&P[..3], u64::MAX - 100);
    assert_eq!(t.frame(&[], u64::MAX), Some(3));
    t.frame(&P[..3], 0); // clock wrap is a rollback, not a new tap
    assert_eq!(t.frame(&[], 100), None);
}

#[test]
fn cancellation_never_synthesizes_lift_or_accepts_a_resumed_contact() {
    for n in [0, 1, 3, 4] {
        let mut t = TapTracker::default();
        t.frame(&P[..n], 100);
        t.cancel();
        assert!(!t.busy());
        assert_eq!(t.frame(&P[..3], 0), None);
        assert_eq!(t.frame(&[], 80), None);
        t.frame(&P[..3], 100);
        assert_eq!(t.frame(&[], 180), Some(3));
    }
}

#[test]
fn finite_extreme_coordinates_do_not_overflow_distance_arithmetic() {
    let mut t = TapTracker::default();
    let pts = [(f32::MAX, f32::MAX), (-f32::MAX, 0.0), (0.0, -f32::MAX)];
    t.frame(&pts, 0);
    t.frame(&[pts[1], pts[2], pts[0]], 20);
    assert_eq!(t.frame(&[], 80), Some(3));
}

#[test]
fn exact_movement_boundary_is_inclusive_and_never_follows_a_moving_anchor() {
    for (dx, want) in [(3.0, Some(3)), (3.001, None)] {
        let mut t = TapTracker::default();
        t.frame(&P[..3], 0);
        let moved = [(P[0].0 + dx, P[0].1), P[1], P[2]];
        t.frame(&moved, 40);
        assert_eq!(t.frame(&[], 80), want);
    }
}

#[test]
fn upgrade_matches_existing_fingers_in_every_input_order() {
    for order in permutations(&P[..4]) {
        let mut t = TapTracker::default();
        t.frame(&P[1..3], 0);
        t.frame(&order, 100);
        assert_eq!(t.frame(&[], 200), Some(4));
    }
}
