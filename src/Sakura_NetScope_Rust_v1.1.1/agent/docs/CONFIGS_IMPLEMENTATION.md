# Configs Integration — Implementation Notes (v0.9.0)

## Delivered

Configs is integrated as a first-class shared page in the Sakura NetScope GUI, backed by a renderer-neutral Core service that now performs real NPVT/NPV conversion instead of plain text extraction.

### Conversion engine (shared Core, Dioxus-independent)

- `services/npvt_cipher.rs` + `services/npvt_tables.rs` — the legacy NPVT1 container cipher (white-box T-table transform in CTR mode), ported from the verified reference with JS-generated keystream regression vectors.
- `services/npvt.rs` — content-based detection (NPVT1/NPVTSUB1/NPVO1/NPVS Gen-1/Gen-2/unsupported, JSON, text, binary), container chunk decryption, strict NPVO1 open import (`npvs1:` field decoding, field allow-list, all-or-nothing link export) and structural NPVS inspection for locked reporting.
- `services/npv_profile.rs` — NPV/V2Ray/Xray/sing-box profile flattening and the verified profile → share-link builders for VLESS/VMess/Trojan/Shadowsocks/SOCKS plus strict AnyTLS and Hysteria2 subsets. Unmappable fields fail closed with a reason (never lossy links).
- `services/mihomo.rs` — the reference's restricted Mihomo/Clash YAML subset and the basic node → link adapter (VLESS/VMess/Trojan/SS with TCP or simple WS).
- `services/configs.rs` — the unified content pipeline (raw links → Base64 → JSON → YAML → embedded NPVT tokens), boundary-aware link extraction, deduplication with per-link source attribution, recursive scanning with progress and cancellation, isolated-or-default Trash roots, bounded HTTP(S) fetching with per-source status persistence, and the preferences/source-management API.

### GUI

- Configs page (v0.9.3): one island whose heading is led by the live state indicator (Ready / Scanning / Fetching — it replaced the old "Output" title), with the action cluster opposite it: Copy all (first from the left, styled like its neighbours), NPV (local rescan), Remote (fetch enabled remote sources), Cancel (while busy), Info (statistics dialog) and Clear (empties output + file results). Live scan progress (current directory and counters), a large LTR multiline output area, per-file results with status pills, kept/deleted chips and a per-row Delete button (moves that original to the app trash).
- Settings → VPN → Local Directories: native folder picker (rfd, xdg-portal), remove, restore defaults, availability badges.
- Settings → VPN → Remote Sources: add/edit (dialog), remove, enable/disable, refresh one, refresh all enabled, live status (ok/partial/empty/error/unsupported/not-checked/disabled), last-checked time, valid/invalid counts, error text — persisted after every fetch.
- EN/FA strings for everything above; RTL-safe CSS using the canonical theme tokens; technical strings (links, paths, URLs) stay LTR.

### Persistence

`configs.toml` keeps schema versioning, de-duplicated local roots, validated HTTP(S) remote sources with live status fields, and the 14-source default catalogue initialised exactly once. All management actions persist immediately through the atomic save path.

## Verification

- `cargo build --workspace`: passes (all four crates link).
- `cargo test -p sakura-netscope-core`: 181 lib tests + 8 remote-source tests against a local mock HTTP server + 51 contract tests, all passing.
- `cargo check --workspace --all-targets`: clean, no new warnings.
- `cargo run -p sakura-netscope-launcher -- --version`: prints `Sakura NetScope 0.9.0`.
- The GUI binary initializes GTK and reaches window creation in a virtual display; full WebKit rendering requires the owner's desktop environment (sandbox limitation, unchanged from the previous audit).

## Known limitations (honest scope)

- Encrypted NPVS Gen-1/Gen-2 containers stay locked; authenticated decryption with user-supplied credentials is future work (needs a secure credential UI and a separately verified Rust AEAD port).
- TUIC/TrustTunnel/WireGuard/AmneziaWG JSON→link mappings and Mihomo native-only node types are reported as unsupported rather than converted.
- The reverse direction (building NPVT1 from links) is not part of the Configs scan/fetch scope.
- TUI now exposes Configs through a Ratatui screen backed by the same Core scanner; remote-source management remains GUI-owned.
