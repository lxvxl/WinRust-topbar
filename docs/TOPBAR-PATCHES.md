# Topbar patch design

## Precision touchpad taps

`plugins/topbar/src/touchpad/` adds a conservative three/four-contact tap recognizer
and reads the active Windows PrecisionTouchPad custom keyboard action at dispatch.
Raw Input remains registered even when there is no swipe direction to take over.
The fallback emits keyboard input only when the actual Explorer shell is absent.
It does not write the user's tap configuration.

Tap tracking supports staggered contact arrival/lift, unordered points and a
three-to-four-finger upgrade. Recognition requires a real all-up frame after
30–350 ms, contact grouping within 120 ms, initial separation over 6 mm, and
movement at most 3 mm per contact. Lost/incomplete reports, a swipe that returns,
long holds and cancelled gestures cannot manufacture a tap.

`ptp.rs` distinguishes explicit zero-contact lift reports from hybrid frame
continuations. Key injection preserves held modifiers, avoids conflicting physical
chords, and releases only keys pressed by the fallback. A bounded local runtime
log contains finger counts and outcomes, without typed text or raw contact data;
logs are never committed to this repository.

The custom keyboard action is enabled by `FingerTapEnabled = 0xffff` and
`CustomFingerTap = 7`. Its packed parameter has modifier flags in the low word
(Control 1, Shift 2, left Windows 4, right Windows 8, Alt 16) and a virtual key in
the high word. Unsupported actions/keys are rejected. Decoder tests use synthetic
examples, not an exported user configuration. The packing was checked against
Windows SettingsContent.dll; no system binaries or private machine reports are
redistributed.

## Grouped window thumbnails

`thumbs/preview_pairs.rs` fills missing per-window button mappings with the owning
group button before pairing. Previously, zipping windows with an empty mapping
removed every window, causing preview failure and a menu fallback. Grouped,
split, partial and empty mappings are covered by four regression tests. Existing
filtering, sorting, DWM drawing and activation paths are retained.

## Verification

The pre-publication build passed 1,486 tests across topbar and its integration
targets, with 22 intentionally ignored tests. Four added thumbnail regressions
include tests that fail against the original pairing behavior. The touchpad
recognizer, decoder and HID integration have isolated regression coverage.

The publication checkout is checked separately after packaging. Ignored live
hardware/system-setting tests are not enabled by the documented commands.
