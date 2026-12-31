//! PTP custom tap DWORD decoding; verified against Windows SettingsContent.dll.
//! Encoding details and scope: docs/TOPBAR-PATCHES.md.

// PTP masks differ from RegisterHotKey's MOD_* and HOTKEYF_* flags.
const MODIFIERS: [(u32, u16); 5] = [
    (0x01, 0x11), // Control
    (0x02, 0x10), // Shift
    (0x04, 0x5b), // Left Windows
    (0x08, 0x5c), // Right Windows
    (0x10, 0x12), // Alt (VK_MENU)
];

/// Returns modifier VKs in Windows recorder display order, then the final VK.
/// Only the explicit custom keyboard tap action is supported.
pub(super) fn resolve(enabled: Option<u32>, custom: Option<u32>, params: Option<u32>) -> Option<Vec<u16>> {
    if enabled != Some(0xffff) || custom != Some(7) { return None; }
    let params = params?;
    let modifiers = params & 0xffff;
    let key = (params >> 16) as u16;
    if modifiers & !0x1f != 0 || !supported_key(key) { return None; }
    let mut keys = Vec::with_capacity(6);
    for (mask, vk) in MODIFIERS {
        if modifiers & mask != 0 { keys.push(vk); }
    }
    keys.push(key);
    Some(keys)
}

// Documented, unambiguous keyboard VKs. Reject mouse buttons, modifier-only
// recordings, reserved codes and contextual IME/process/packet keys.
fn supported_key(key: u16) -> bool {
    matches!(key,
        0x08 | 0x09 | 0x0c | 0x0d | 0x13 | 0x14 | 0x1b |
        0x20..=0x2f | 0x30..=0x39 | 0x41..=0x5a | 0x5d | 0x5f |
        0x60..=0x87 | 0x90 | 0x91 | 0xa6..=0xb7 |
        0xba..=0xc0 | 0xdb..=0xdf | 0xe2 | 0xf6..=0xf9 | 0xfb..=0xfe)
}

#[cfg(test)]
mod tests {
    use super::resolve;

    #[test]
    fn synthetic_ctrl_alt_f8_binding_decodes() {
        assert_eq!(resolve(Some(65535), Some(7), Some(0x0077_0011)), Some(vec![0x11, 0x12, 0x77]));
    }

    #[test]
    fn synthetic_ctrl_shift_f9_binding_decodes() {
        assert_eq!(resolve(Some(65535), Some(7), Some(0x0078_0003)), Some(vec![0x11, 0x10, 0x78]));
    }

    #[test]
    fn modifier_bits_are_ptp_flags() {
        for (params, expected) in [
            (0x0045_0001, vec![0x11, 0x45]),
            (0x0045_0002, vec![0x10, 0x45]),
            (0x0045_0004, vec![0x5b, 0x45]),
            (0x0045_0008, vec![0x5c, 0x45]),
            (0x0045_0010, vec![0x12, 0x45]),
            (0x0045_001f, vec![0x11, 0x10, 0x5b, 0x5c, 0x12, 0x45]),
        ] {
            assert_eq!(resolve(Some(65535), Some(7), Some(params)), Some(expected));
        }
    }

    #[test]
    fn supports_unmodified_and_common_keyboard_keys() {
        for key in [0x08, 0x0d, 0x20, 0x25, 0x30, 0x45, 0x60, 0x70, 0x87, 0xb3, 0xba, 0xe2] {
            assert_eq!(resolve(Some(65535), Some(7), Some(key << 16)), Some(vec![key as u16]));
        }
    }

    #[test]
    fn unknown_modifier_bits_are_rejected_without_truncation() {
        for bit in 5..16 {
            assert_eq!(resolve(Some(65535), Some(7), Some(0x0045_0001 | (1 << bit))), None);
        }
    }

    #[test]
    fn missing_fields_and_other_actions_are_rejected() {
        assert_eq!(resolve(None, Some(7), Some(0x0077_0011)), None);
        assert_eq!(resolve(Some(65535), None, Some(0x0077_0011)), None);
        assert_eq!(resolve(Some(65535), Some(7), None), None);
        for enabled in [0, 1, 2, 3, 4, 7, u32::MAX] {
            assert_eq!(resolve(Some(enabled), Some(7), Some(0x0077_0011)), None);
        }
        for custom in [0, 1, 2, 3, 4, 5, 6, 8, 65535, u32::MAX] {
            assert_eq!(resolve(Some(65535), Some(custom), Some(0x0077_0011)), None);
        }
    }

    #[test]
    fn invalid_mouse_modifier_and_contextual_keys_are_rejected() {
        for key in [0, 1, 6, 7, 0x0a, 0x10, 0x11, 0x12, 0x15, 0x40, 0x5b, 0x5c,
                    0x88, 0xa0, 0xa5, 0xb8, 0xc1, 0xe5, 0xe7, 0xff, 0x100, 0xffff] {
            assert_eq!(resolve(Some(65535), Some(7), Some((key << 16) | 1)), None);
        }
    }

    #[test]
    fn swapped_words_and_signed_sentinels_are_rejected() {
        for params in [0, 0x0011_0020, 0xffff_ffff, 0x0045_ffff] {
            assert_eq!(resolve(Some(65535), Some(7), Some(params)), None);
        }
    }
}
