# MVP1: DS4 Touchpad Click/Hold — Windows receiver

Branch: `feature/add-touchpad-support` (fast-forwarded to `master` @ `d026cce`)

## Done

- [x] Define wire constants in `src/protocol.rs`: `PKT_STATE_BASE_LEN`, `PKT_STATE_TOUCH_LEN`, `PKT_TOUCH_FLAGS_OFFSET`, `TOUCH_FLAG_CLICK`
- [x] Add `parse_touch_click` (gated on the real 15-byte length, reserved bits ignored)
- [x] Add `apply_touch_click` for the DS4 `special` bit
- [x] Add `#[cfg(test)]` tests: old 14-byte packet, clear/held flag, reserved bits, trailing bytes, short datagrams, padded buffer, bit set, released state, PS preserved, base parsing unchanged
- [x] Replace the `len >= 12` guard with `len >= PKT_STATE_BASE_LEN`
- [x] Slice `&packet[..len]` once; parsers now receive `&state[2..]`
- [x] Read the flag per packet with no receiver-side state, like every other button
- [x] Keep the debouncer on the button word only; touchpad click bypasses it
- [x] Document DS4-only, foreground-only behavior in `README.md`
- [x] Update `docs/touchpad-mapping-plan.md`: status, §4.4/§5.2/§5.3 keep the stateless design, Windows checklist
- [x] Install the local build toolchain: VS Build Tools 2022 (MSVC 14.44.35207) at `D:\VS\BuildTools`; Windows SDK 10.0.26100.0 (installer default `C:\Program Files (x86)\Windows Kits\10`); crates cached in `D:\Rust\.cargo`; build via `vcvars64.bat` from `D:\VS\BuildTools\VC\Auxiliary\Build`
- [x] `cargo test`: 20 passed, 0 failed (9 existing debounce + 11 new protocol tests)
- [x] `cargo build`: succeeds
- [x] `cargo fmt --check` and `git diff --check`: pass

## Remaining

- [ ] Manual DS4-mode check with synthetic packets and a real touchpad (needs ViGEmBus and a DS4).
- [ ] Commit/push/PR only when the user asks.

## Review

Self-review done, nothing committed or pushed yet.

- Length fix: 13-byte `PKT_STATE` packets are now dropped instead of silently parsing zeroed axes from the padded buffer.
- 14-byte packets keep the old behavior exactly (flag absent → not held).
- 15+ byte packets read bit 0 of offset 14; reserved bits and trailing bytes are ignored, so a 16–64 byte datagram cannot panic.
- The click is parsed from each packet and applied only to that packet's DS4 report; no latch, no reset paths, matching how the X360 button word is handled.
- X360 profiles parse but ignore the flag; the debouncer only sees the button word.
- A compile error from renaming `apply_touch_click`'s parameter (`held` → `click`) was caught by the first local `cargo test` and fixed; all tests pass after the fix.
