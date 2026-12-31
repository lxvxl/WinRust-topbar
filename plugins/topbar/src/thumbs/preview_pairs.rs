//! Keep every preview window associated with the taskbar button that owns it.

pub(super) fn pair_windows<T>(wins: Vec<T>, per: Vec<i32>, btn: i32) -> Vec<(T, i32)> {
    // Combined buttons have no per-window map: every window belongs to btn.
    // Complete that map before zip, which would otherwise silently drop windows.
    wins.into_iter().zip(per.into_iter().chain(std::iter::repeat(btn))).collect()
}

#[cfg(test)]
mod tests {
    use super::pair_windows;

    #[test]
    fn grouped_windows_without_per_window_buttons_keep_both_previews() {
        assert_eq!(pair_windows(vec![101, 202], vec![], 7), vec![(101, 7), (202, 7)]);
    }

    #[test]
    fn split_buttons_stay_with_their_windows_after_filtering_and_reordering() {
        let mut pairs = pair_windows(vec![303, 101, 202], vec![8, 6, 7], 99);
        pairs.retain(|&(window, _)| window != 101);
        pairs.sort_by_key(|&(window, _)| window);
        assert_eq!(pairs, vec![(202, 7), (303, 8)]);
    }

    #[test]
    fn missing_button_mapping_does_not_discard_a_live_window() {
        assert_eq!(pair_windows(vec![101, 202], vec![6], 7), vec![(101, 6), (202, 7)]);
    }

    #[test]
    fn extra_button_mappings_cannot_create_phantom_windows() {
        assert_eq!(pair_windows(vec![101], vec![6, 7], 99), vec![(101, 6)]);
        assert!(pair_windows::<i32>(vec![], vec![6], 99).is_empty());
        assert!(pair_windows::<i32>(vec![], vec![], 99).is_empty());
    }
}
