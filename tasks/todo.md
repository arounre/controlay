# MVP1 Plan: DS4 Touchpad Click/Hold

- [x] Rewrite the plan so it covers MVP1 only (no absolute touch phase)
- [x] Separate Windows and Android responsibilities in the document
- [x] Record the Windows implementation details for this branch
- [x] Record the Android client contract as spec-only
- [ ] Implement the Windows receiver changes (length guard, slicing, flag mapping)
- [ ] Add receiver unit tests and run `cargo test`
- [ ] Update README with DS4-only, foreground-only support

## Review

- The document is MVP1-only: click/hold through one optional trailing flag byte.
- Windows scope is isolated in its own section and matches the requested behavior: guard `12 -> 14`, real-length slicing, `Ds4Report` with `Ds4SpecialButton::TOUCHPAD`, and the same per-packet state path as every other button (no receiver-side latch, no edge handling).
- Android scope is marked spec-only, with a separate branch/repo owner.
- Heartbeat (1 Hz) is an Android responsibility; the receiver relies on its existing 3-second timeout as the release backstop.
- Screen-off support is explicitly excluded, and every interruption path maps to a release in the cross-component matrix.
