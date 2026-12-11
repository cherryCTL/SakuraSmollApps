# Blueprint 4.2.0 / Configs Audit

Audit date: 2026-11-12 (v0.9.0 re-audit)
Authoritative inputs reviewed: `SAKURA_FAMILY_BLUEPRINT_4.2.0.md`, the Configs master prompt, the current NetScope source and the cloned NPVT reference (commit `7c2c374`).

## Master-prompt acceptance criteria status

1. Configs available in the existing NetScope GUI — **done** (existing page registration, navigation, search).
2. Reference repository cloned and inspected — **done** (`references/npvt-terminal-converter`, report in docs).
3. Real conversion logic ported to Rust — **done** (cipher tables + verified pipeline; see the porting table in `docs/NPVT_REFERENCE_REPORT.md`).
4. Formats detected by content, not extension — **done** (`npvt::detect_container_format`).
5. NPVT1 extraction for verified compatible inputs — **done** (end-to-end tests incl. multi-profile containers).
6. NPVTSUB1 extraction for verified compatible inputs — **done** (same chunk pipeline; test coverage).
7. Open NPVO1 distinguished from encrypted NPVS — **done** (`.npvs` content classification + strict import tests).
8. Locked/unsupported NPVS preserved — **done** (locked inspection, preservation tests).
9. Connection-critical fields preserved in generated links — **done** (REALITY pbk/sid/spx, WS path/Host, gRPC serviceName (incl. Trojan), TLS sni/fp/alpn, flow, insecure; field-preservation tests).
10–12. Downloads/Telegram/localized XDG discovery — **done** (existing, retained).
13–15. Recursive scanning at every depth, arbitrary names, multiple roots — **done** (existing, retained; progress + cancellation added).
16. Native folder picker — **done** (rfd 0.17 xdg-portal, same pin dioxus-desktop ships).
17. Converted `.npvt` moved to system Trash — **done** (isolated-root fixture tests incl. collisions and `.trashinfo` metadata).
18. Failed/partial/empty/unsupported/locked files preserved — **done** (tests).
19. Fourteen default remote sources registered once — **done** (existing, retained).
20–21. Source add/edit/remove/enable/disable persist — **done** (new VPN settings + core API).
22. Text, Base64, JSON and supported YAML subscriptions parse — **done** (mock-HTTP test suite).
23. Unsupported content not presented as links — **done** (CIDR-only test, fail-closed converters).
24. Deduplication — **done** (with multi-source attribution).
25. Source attribution preserved — **done**.
26–27. Individual and bulk copy — **done**.
28. Search and filtering — **done** (text + protocol + origin + source).
29. Accurate per-source statuses — **done** (ok/partial/empty/error/unsupported/not-checked/disabled, persisted).
30. Settings persist after restart — **done** (atomic `configs.toml` save path).
31. GUI stays responsive — **done** (blocking work on `spawn_blocking`, progress polling, cooperative cancel for scan and fetch).
32. Persian RTL — **done** (EN/FA strings for all new UI; LTR islands for technical strings).
33. Light/Dark themes — **done** (all new CSS uses canonical theme tokens only).
34. Existing NetScope functionality intact — **verified** (all 51 contract tests pass; no unrelated code touched).
35. Future TUI can reuse the Core — **done** (no Dioxus dependency in any conversion module).

## Remaining scope (documented, not blocking this phase)

- NPVS Gen-1/Gen-2 authenticated decryption with user-supplied credentials (future phase; requires a secure credential UI and a separately verified AEAD port).
- TUIC / TrustTunnel / WireGuard / AmneziaWG JSON→link adapters and Mihomo native-only types (reported unsupported, never guessed).
- TUI Configs page is now present as a shared-Core scanner projection; remote-source management remains GUI-owned.
- Remote fetching is sequential (bounded, cancellable); parallel fetching can be added when a slow-source timeout policy is defined.

## Verification conclusion

`cargo build --workspace` links all four crates; `cargo test -p sakura-netscope-core` passes 181 lib + 8 mock-HTTP + 51 contract tests with zero failures and no new warnings; the launcher reports `Sakura NetScope 0.9.0`. The items listed above are the only ones still open, and they are deliberate, documented scope decisions rather than unfinished work.
