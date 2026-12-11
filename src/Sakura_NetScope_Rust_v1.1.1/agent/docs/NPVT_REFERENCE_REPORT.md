# NPVT Reference Technical Report

Reference: `references/npvt-terminal-converter/`
Remote: `https://github.com/TheLouisMahdi/npvt-terminal-converter.git`
Reviewed commit: `7c2c37460eef62aa3ead5c8b5025eb577d816be4`
Reviewed snapshot: 2026-10-28 (updated 2026-11-12 for the v0.9.0 port)
License: MIT, Copyright (c) 2026 Mahdi Gh

## Repository structure

The reference is a standalone local-first HTML application. `Index.html` contains the desktop UI and embedded parser/conversion runtime; `mobile.html` is generated from the same engine. `tools/` contains NPVO/NPVS runtime helpers and inspection tools. `docs/` contains format/security/compatibility documentation. `tests/` contains Node regression tests and format fixtures. The HTML application itself is not embedded in NetScope.

## Verified input families

- `NPVT1` and `NPVTSUB1` legacy containers: `MARKER\n` followed by comma-separated encrypted chunks (`nonce[16] || ciphertext`, CTR mode under the embedded white-box cipher). Chunk 1 carries the version (`"1"`), chunk 2 the profile array, chunk 3 the lock config. Tokens may also be embedded in arbitrary text.
- `NPVO1` open JSON-style exports: content marker `NPVO1\n`; `npvs1:` encoded fields are decoded locally; a `.npvs` suffix is not sufficient to classify a file as encrypted.
- NPVS Gen-1 versions 0/1: authenticated import requires an existing creator passphrase or compatible authorized legacy AppKey.
- NPVS Gen-2 version 5: authenticated import requires an existing creator passphrase or authorized compatible AppKey/keyring material. Recipient-private-key mode is inspection-only in the reference.
- Plain share links, Base64 subscriptions, supported Xray/V2Ray/sing-box JSON, restricted Mihomo/Clash YAML/JSON, WireGuard/AmneziaWG INI, TrustTunnel deep links, and selected native formats.

## Verified protocol coverage

The reference contains implemented, test-covered handling for VLESS, VMess, Trojan, Shadowsocks, SOCKS, Hysteria2, TUIC, AnyTLS, TrustTunnel, selected WireGuard/AmneziaWG and selected Mihomo native types. Coverage is format- and option-specific. Advanced or unmappable transport/TLS/REALITY fields block shortened URI export instead of being discarded.

## Porting status after v0.9.0 (this integration)

Ported to Rust in `netscope-core` with regression tests:

| Reference capability | Rust module | Status |
| --- | --- | --- |
| White-box cipher (coreTransform/CTR, fixed tables) | `services/npvt_cipher.rs` + `services/npvt_tables.rs` | Ported; keystream vectors generated from the reference JS |
| NPVT1/NPVTSUB1 container decrypt (marker, chunks, hex/base64 tokens) | `services/npvt.rs` | Ported |
| Embedded `NPVT1 …` token extraction | `services/npvt.rs` | Ported (boundary rule preserved) |
| NPVO1 strict open import (`npvs1:` tree decode, field allow-list, all-or-nothing links) | `services/npvt.rs` | Ported |
| NPVS Gen-1/Gen-2 envelope inspection (locked reporting) | `services/npvt.rs` | Ported (inspection only, by design) |
| Xray/V2Ray/sing-box profile flattening (`outbounds`, `vnext`, `servers`, `v2rayJson`, `v2rayProfile`, flat objects) | `services/npv_profile.rs` | Ported |
| Profile → link builders (VLESS/VMess/Trojan/SS/SOCKS, strict AnyTLS, strict Hysteria2 subset) | `services/npv_profile.rs` | Ported (Trojan gRPC also emits `serviceName`, per master prompt §6 field preservation) |
| Boundary-aware raw link extraction (incl. `hysteria2+realm`) | `services/configs.rs` | Ported |
| Base64 subscription decoding | `services/configs.rs` | Ported |
| Restricted Mihomo/Clash YAML subset + basic node→link adapter | `services/mihomo.rs` | Ported |
| Deduplication with source attribution | `services/configs.rs` | Ported |

Deliberately NOT ported in this phase (reported as unsupported where they
appear, never guessed): NPVS Gen-1/Gen-2 authenticated decryption (requires
user-supplied authorized credentials — future work with a secure credential
UI), TUIC/TrustTunnel/WireGuard/AmneziaWG JSON→link mappings, Mihomo
native-only node types (snell, mieru, shadowquic, …), sing-box ECH/Realm
Hysteria2 variants, and the reverse direction (links → NPVT1 builder).

## Security boundaries

Encrypted NPVS content remains locked without the required authorized credentials. NetScope does not crack passwords, invent keys, bypass authentication, log supplied secrets, or upload local content. AEAD authentication is not treated as proof of creator identity. Unsupported or incomplete mappings are reported and originals are preserved.

## License attribution

The cipher tables in `services/npvt_tables.rs` and the conversion semantics
ported into `services/npvt.rs`, `services/npv_profile.rs`,
`services/mihomo.rs` and `services/configs.rs` derive from the MIT-licensed
reference (Copyright (c) 2026 Mahdi Gh). The MIT license text is preserved in
`references/npvt-terminal-converter/LICENSE`; the generated table file keeps
the copyright notice. No GPL/AGPL code (e.g. Pantegonos) was consulted or
copied.
