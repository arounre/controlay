# Lessons

- **Don't carry state into a stateless parser.** If every other field is read fresh from the packet each frame, a new field (like the touchpad click flag) should be too. A receiver-side latch that mirrors the packet level adds state and reset paths without changing behavior. Match the surrounding design first; deviate only with a concrete reason.
- **Verify before reporting, not after.** Check whether the toolchain can actually be installed before declaring a task "blocked". Here, VS Build Tools + Windows SDK were installable on first try; running `cargo test` immediately caught a parameter-rename compile error that hand review had missed.
- **When `rustfmt --check` passes but lines look too long**, check whether rustfmt is leaving an unfixable nested shape; don't churn formatting for lines it accepts.
- **Plan docs and code drift silently.** When a task note contradicts the plan, re-read the plan's rationale before implementing; keep both in sync in the same change.
