//! Explorer-free fallback for Windows' custom three/four-finger keyboard taps.
//! Reads the user's existing binding at activation; never rewrites touchpad settings.

use super::*;
use std::io::Write;

const KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad";
const INPUT_TAG: usize = 0x5752_5450;

fn configured(fingers: usize) -> Option<Vec<u16>> {
    let prefix = match fingers { 3 => "Three", 4 => "Four", _ => return None };
    binding::resolve(
        i18n::reg::get_dword(KEY, &format!("{prefix}FingerTapEnabled")),
        i18n::reg::get_dword(KEY, &format!("Custom{prefix}FingerTap")),
        i18n::reg::get_dword(KEY, &format!("Custom{prefix}FingerTapKeyParams")),
    )
}

/// A small bounded diagnostic: gesture count and outcome only, no raw input or typed text.
fn note(fingers: usize, outcome: &str) {
    let path = appdata_file("topbar-touchpad-taps.log");
    let tick = unsafe { GetTickCount64() };
    let _ = winrust_common::user_fs::run(|| {
        let truncate = std::fs::metadata(&path).is_ok_and(|m| m.len() >= 64 * 1024);
        let mut file = std::fs::OpenOptions::new().create(true).write(true).append(!truncate).truncate(truncate).open(path)?;
        writeln!(file, "{tick} fingers={fingers} {outcome}")
    });
}

/// Startup evidence comes from the installed process in the real user session.
pub(super) fn listener(error: Option<u32>) {
    if let Some(code) = error {
        note(0, &format!("listener failed: error={code}"));
        return;
    }
    note(0, "listener ready");
    for fingers in [3, 4] {
        note(fingers, if configured(fingers).is_some() { "binding supported" } else { "binding disabled or unsupported" });
    }
}

/// Windows owns native taps while its actual Explorer shell is ready. Merely having
/// an explorer.exe or our own Shell_TrayWnd is insufficient evidence of that.
pub(super) unsafe fn act(fingers: usize) {
    if i18n::settings::explorer_ready() {
        return;
    }
    let Some(vks) = configured(fingers) else {
        note(fingers, "ignored: no supported custom keyboard binding");
        return;
    };
    let Some((&key, modifiers)) = vks.split_last() else { return };
    // Do not add a gesture to a physical chord, nor release a key held by the user.
    if GetAsyncKeyState(key as i32) < 0 || [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN].iter()
        .any(|&vk| GetAsyncKeyState(vk as i32) < 0 && !modifiers.contains(&vk))
    {
        note(fingers, "ignored: conflicting held key");
        return;
    }
    let mut pressed: Vec<u16> = modifiers.iter().copied().filter(|&vk| GetAsyncKeyState(vk as i32) >= 0).collect();
    pressed.push(key);
    let event = |vk: u16, up: bool| {
        let flags = if matches!(vk, VK_LWIN | VK_RWIN) { KEYEVENTF_EXTENDEDKEY } else { 0 };
        key_input(vk, flags | if up { KEYEVENTF_KEYUP } else { 0 }, INPUT_TAG)
    };
    let seq: Vec<_> = pressed.iter().map(|&vk| event(vk, false)).chain(pressed.iter().rev().map(|&vk| event(vk, true))).collect();
    let sent = SendInput(seq.len() as u32, seq.as_ptr(), size_of::<INPUT>() as i32);
    if sent != seq.len() as u32 {
        // A partial injection must not strand any modifier pressed by this gesture.
        let release: Vec<_> = pressed.iter().rev().map(|&vk| event(vk, true)).collect();
        if sent != 0 {
            SendInput(release.len() as u32, release.as_ptr(), size_of::<INPUT>() as i32);
        }
        note(fingers, "failed: incomplete SendInput");
    } else {
        note(fingers, "sent");
    }
}
