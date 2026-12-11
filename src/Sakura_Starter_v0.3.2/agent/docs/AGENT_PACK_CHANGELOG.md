# AGENT PACK CHANGELOG

The versioned history of the Sakura Agent Pack (the documentation standard
folder). This file records every pack revision: new files, removed files,
rule changes, structure changes, contradiction fixes and compatibility
changes. It is SEPARATE from any product's app changelog and from the
Blueprint's own version history (§20 of the Blueprint) — three distinct
identities.

Versioning: `AGENT_PACK_VERSION` follows the Sakura Versioning Policy
(`MAJOR.MINOR.PATCH`; `x` owner-declared official, `y` features/rules,
`z` fixes). The pack version is independent of the Blueprint version and
of every product's app version.

## 1.5.0 (2026-12-11)

The "reconciliation" revision — the pack now documents the OWNER'S REAL
LINE. Two sandboxes had diverged: the pack's 1.4.0 was cut against a
0.9.81-era tree carrying its own "0.9.82" (the three laws), while the
owner's actual product line had continued 0.9.82 (Colors & Prefixes) →
0.9.108 → **1.0.0 stable** elsewhere. The 1.1.0 release reconciled the
canonical tree onto the owner's 1.0.0 zip and re-ported the laws onto
it; this pack revision re-syncs every shared document to that reality.

**Blueprint**

- `SAKURA_FAMILY_BLUEPRINT_4.7.0.md` unchanged in content (the §23.12
  re-cut, the AppID law §23.10, the agent-folder law §23.11 and the
  English-TUI language policy with the Sakura Starter exception all
  stand as cut in 1.4.0); it now rides with the 1.1.0 product line it
  always described.

**NetScope instance documents (updated to the 1.0.0-lineage reality)**

- `ARCHITECTURE.md` — rebuilt on the owner-line map: the new Core
  services (`npvs_unlock`, `procmeta`, `usage`, `sound`,
  `release_notes`, the §23.12 `release_check` list walk, the `updater`
  backup gate), the TUI's `keyboard.rs` layout-independent dispatch and
  the lifecycle screens (setup/install/uninstall/update, presets,
  configs), the GUI's update center + the weather/materials/cat-colony
  backdrop, the Windows one-file exe (macOS retired), the parity-matrix
  rows for every capability above, and the two identity laws section.
- `DOCUMENT_MAP.md` — version bump to 1.5.0 only (the map, the reading
  order and the conflict precedence are family-level and unchanged).
- `docs/SESSION_STATE.md` — the owner line's full ledger (v0.9.34 →
  1.0.0, every version's story) is now THE ledger; the v1.1.0
  reconciliation entry sits on top with the two-sandbox 0.9.82-collision
  lesson.
- `PLATFORM_SUPPORT.md` — the owner line's record (including the
  shipped Windows one-file exe and the retired macOS build) with the
  agent-folder paths.

**Shared family documents — unchanged**

- `theming_system.md`, `shortcut.md`, `gui/gui_appearance.md`,
  `tui/tui_appearance.md` are STARTER-referenced family standards (the
  Starter is the reference implementation, per `DOCUMENT_MAP.md` §1) and
  ride unchanged from 1.4.0; the Starter tree itself is already
  law-complete at 0.3.1.

**Starter instance documents**

- unchanged in this revision (the Starter tree was already law-complete
  at 0.3.1; its `agent/` carries the same shared documents).

## 1.4.0 (2026-12-11)

The "family release repository" revision — the owner's field report
changed the release-source law itself («به صورت دیفالت اپ های ساکورا باید
این ادرس گیتهاب رو برای اپدیت چک کنن تمام اپ های ساکورا که من قراره
بسازم توی این ریپوی گیتهابه ولی میتونه کاربر درخواست بده یه ریپوی دیگه
در نظر گرفته بشه»).

**Blueprint**

- `SAKURA_FAMILY_BLUEPRINT_4.6.0.md` → `SAKURA_FAMILY_BLUEPRINT_4.7.0.md`.
  Headline change: **§23.12 is re-cut** — the release-source DEFAULT is the
  family's ONE shared release repository, `cherryCTL/SakuraSmollApps`
  (`https://github.com/cherryCTL/SakuraSmollApps`), where every product
  the owner builds is released; a different repository is an owner-granted
  exception assigned when the requesting user asks for their own (the
  single seam: the Core's release-source constant + the README
  identity-seam row — never an agent's own initiative). Because the
  default repository is SHARED, the check protocol changed with it: the
  check asks the repository's release LIST (newest first, one bounded
  page; drafts and prereleases never candidates) and walks it — a release
  belongs to the product only when an asset carries its AppID (§23.10),
  sibling releases are skipped without error, the newest of ours decides,
  the asset picker stays ours-only, every release MUST carry at least one
  own-AppID AppImage asset, product-scoped tags (`netscope-v0.9.82`) are
  recommended and both tag forms parse, `NoReleases` stays the honest
  empty answer and `None` the off switch. This replaces 4.6.0's
  one-product-one-repository rule (`<owner>/Sakura<Product>` at
  `releases/latest`).

**New / changed files**

- `DOCUMENT_MAP.md` — version bump to 1.4.0; the reading order and the
  responsibility matrix name the active Blueprint 4.7.0 and record the
  re-cut §23.12 (the family release repository default).
- `theming_system.md`, `shortcut.md` — pack-version banner bumps to 1.4.0
  (no rule content changed).
- `ARCHITECTURE.md` (the Starter's filled instance) — blueprint reference
  corrected to 4.7.0; the contract-battery description's release-source
  line re-cut to the family-repository law.
- `PLATFORM_SUPPORT.md` (the Starter's filled instance) — the
  update-center row re-cut: the remote check runs against the family
  release repository, the release-list walk skips sibling products'
  releases, the picker takes only this product's assets.

**Products aligned with this revision** (recorded in each product's own
ledger, not pack law): the Sakura Starter 0.3.1 and Sakura NetScope 0.9.82
both point their release-source constant at the family repository's
release-list endpoint, walk the list ours-only, and pin the law with their
contract batteries; NetScope additionally completes the §23.11 agent-folder
cleanup (one blueprint, the `agent/` folder, the root pointer) and the
§23.10 AppID single-sourcing.

**Not changed**

- `shortcut.md`'s binding tables, `theming_system.md`'s catalogue and
  resolver, the appearance records — no theme value, binding or formula
  moved. The pack's templates keep their structure.

## 1.3.0 (2026-12-11)

The "Starter 0.3.0" revision — the owner's field report asked for the one
missing capability («تنها چیزی که مونده اضافه نکردی و جا مونده سیستم
اپدیت اپ و پاپ اپ اپدیت اپ و چک کردن گیتهاب») and the folder cleanup
(«دوپلیکیت هایی که دیگه نیاز نیست توی پوشه ی agent رو پاک کن مثلا الان
چند نسخه از blueprint هست»).

**Blueprint**

- `SAKURA_FAMILY_BLUEPRINT_4.5.0.md` → `SAKURA_FAMILY_BLUEPRINT_4.6.0.md`.
  Headline additions: (1) **§23.12 the release source law** — every Sakura
  product checks and releases in ITS OWN GitHub repository
  (`<owner>/Sakura<Product>`, the `releases/latest` endpoint), because that
  endpoint answers for a whole repository; the update download takes only
  the product's own assets (the file name carries the AppID — a sibling
  product's AppImage is never a candidate); a repository without releases
  answers `NoReleases` honestly, and `None` remains the explicit off
  switch; (2) **§23.11 gains the one-blueprint rule** — the pack carries
  EXACTLY ONE Blueprint file: a revision replaces its predecessor in place
  and historical revisions never ride along (§20's version table is the
  only history).

**Files removed**

- `SAKURA_FAMILY_BLUEPRINT_4.3.0.md`, `SAKURA_FAMILY_BLUEPRINT_4.4.0.md`
  (and the 4.5.0 file, replaced by 4.6.0) — the duplicate blueprints the
  owner named. Their content is preserved by the Blueprint's §20 version
  table; the folder now carries exactly one blueprint, the active 4.6.0.

**New / changed files**

- `DOCUMENT_MAP.md` — version bump to 1.3.0; the reading order names the
  ONE active blueprint file; the responsibility matrix records §23.12; §6
  (active vs historical) rewritten around the one-blueprint rule.
- `theming_system.md`, `shortcut.md` — pack-version banner bumps to 1.3.0
  (no rule content changed).
- `ARCHITECTURE.md` (the Starter's filled instance) — blueprint reference
  corrected to 4.6.0 (was 4.4.0, stale), the contract-battery description
  updated to the release-source law and the current counts.

**Starter implementation carried by this revision** (recorded in the
Starter's own ledger, not pack law): the Sakura Starter 0.3.0 sets
`RELEASES_LATEST_URL` to its own repository
(`cherryCTL/SakuraStarter`), so the About manual check, the scheduled
startup check and the update popup really ask GitHub; the asset picker and
the one-repository law are pinned by `family_contracts`.

**Not changed**

- `shortcut.md`'s binding tables, `theming_system.md`'s catalogue and
  resolver, the appearance records — no theme value, binding or formula
  moved. The pack's templates (`AGENTS.md`,
  `PLATFORM_SUPPORT.md`, `docs/SESSION_STATE.md`) keep their structure.

## 1.2.0 (2026-12-11)

The "Starter 0.2.0" revision — the owner's field reports drove three new
family laws (all recorded in the new Blueprint 4.5.0) and the pack's
documents now teach them.

**Blueprint**

- `SAKURA_FAMILY_BLUEPRINT_4.4.0.md` → `SAKURA_FAMILY_BLUEPRINT_4.5.0.md`
  (4.4.0 retained as a historical file). Headline additions, all in §23:
  (1) **§23.9 the Showcase protocol** — the Starter's first tab in both
  frontends is a live one-sample-per-element reference; a product READS
  it, DELETES it and puts its own home in the first tab (the showcase
  never ships in a product); (2) **§23.10 the AppID law** — every
  system-facing identity slot (desktop entry, icon, window class,
  binaries, PATH command, config/data/cache folder key) derives from the
  product name's second word through single-sourced Core constants
  pinned by a coherence contract test, so side-by-side Sakura installs
  can never collide; dead launchers self-heal on the next AppImage run;
  (3) **§23.11 the agent-folder law** — every agent-facing document
  lives in the project's `agent/` folder; the root keeps only
  README/CHANGELOG and the build pair, with at most a pointer AGENTS.md.
  §23.4's baseline list gains the Showcase.

**New / changed files**

- `DOCUMENT_MAP.md` — the reading order now names `agent/docs/SESSION_STATE.md`
  (the §23.11 layout), the active Blueprint is 4.5.0, and the
  responsibility table records the three new laws.
- `AGENTS.md` — the layout rule and the session-start reading order now
  point at `agent/docs/SESSION_STATE.md`; the base-project protocol
  references the Showcase protocol (read → delete → replace) and the
  AppID coherence test.
- `theming_system.md`, `shortcut.md` — pack-version banner bumps to
  1.2.0 (no rule content changed).
- The appearance records' status lines note the Starter 0.2.0 additions
  (the Sound island rows and the Showcase screens) without touching the
  recorded theme/shortcut values.

**Not changed**

- `shortcut.md`'s binding tables, `theming_system.md`'s catalogue and
  resolver, the appearance records' extracted values — no theme value,
  binding or formula moved. The Starter 0.2.0 additions (the Sound
  system, the Showcase tab) are implementation, recorded in the
  Starter's own tree and ledger, not pack law.

## 1.1.0 (2026-12-06)

The "Starter shipped" revision — the Sakura Starter was built (extracted
from the reference product line) and the pack's shortcut and appearance
records now carry the verified real implementation.

**New / changed files**

- `shortcut.md` — filled with the **Reference Implementation mappings**:
  every binding of the shared action registry (action IDs, physical keys,
  modifiers, scopes, GUI/TUI projections, the editable-focus and
  auto-repeat rules, the full-build F1 gate, the TUI's `q` alias), all
  verified against the real registry source. The reference product's
  product-specific bindings are listed as reference-only (not in the
  Starter). The pack version reference bumped; the family-law promotion
  still awaits the owner's standard.
- `tui/tui_appearance.md` — the reserved **Hamburger Navigation System**
  section is now written from the real implementation: the tabs island
  (generated from the Core page registry, the chord family row, the active
  page's braces, the abbreviation ladder, the fixed 3-row budget), the
  per-screen foot island (the pair ladder), the sandwich contract, resize
  behaviour, the source locations and the reuse rules. The record was
  re-cut onto the Starter's screen set (eight screens + the update page),
  its test/example references updated to the Starter's batteries, and the
  milestone table gained the Starter 0.1.0 row.
- `gui/gui_appearance.md` — the record now states it describes the
  implementation the Sakura Starter ships; source paths and the
  contract-battery references updated to the Starter tree.
- `theming_system.md` — §8 updated: the reference program is confirmed,
  its concrete values are extracted into the appearance records, and the
  Starter ships that implementation as the family's working baseline;
  promotion of concrete values to family law still follows the Blueprint's
  revision discipline. No theme value, slug or formula changed.
- `DOCUMENT_MAP.md` — version bump; the shortcut.md and appearance-record
  status lines updated.

**Not changed**

- `AGENTS.md` (its Starter protocol already read correctly for the
  shipped Starter), the Blueprint (stays 4.4.0 — no family standard
  moved; the Starter's existence and rules are already §23), the
  templates (`ARCHITECTURE.md`, `PLATFORM_SUPPORT.md`,
  `docs/SESSION_STATE.md`).

## 1.0.0 (2026-12-06)

First formally versioned release of the restructured Agent Pack — the
"Starter-ready" edition. Content derives from the shipped reference
product line (engineering evidence) and Blueprint 4.3.0, restructured per
the owner's documentation-refactoring direction and its Sakura Starter
supplement.

**New files**

- `theming_system.md` — the one family theme authority: the 24-theme
  catalogue (exact values, xterm-256 and hex), the eight semantic roles,
  the resolver formulas (60/40 accent, palette-tinted surfaces, 4.5:1
  six-surface contrast resolution, derived borders/buttons, neutral
  window chrome), Dark/Light/System behaviour, and the GUI/TUI
  consumption contracts. The colour tables were MOVED here from the two
  appearance records (they previously existed in both).
- `shortcut.md` — the future family shortcut reference; intentionally
  defines NO bindings until the owner approves the standard; records the
  interim rules (no invented bindings, no taste-based rebinding, reuse the
  Starter's action registry).
- `DOCUMENT_MAP.md` — the reading-order system, the responsibility
  matrix, the Agent Pack ↔ Sakura Starter relationship, conflict
  precedence, the build.sh/build.md pairing, and the active-vs-historical
  marker (Blueprint 4.4.0 active).
- `docs/AGENT_PACK_CHANGELOG.md` — this file.
- `gui/gui_appearance.md`, `tui/tui_appearance.md` — the renderer
  appearance records (created in the previous restructure; in this
  version their duplicated catalogues/resolver tables were replaced by
  references to `theming_system.md`, and the TUI record gained the
  reserved Hamburger Navigation section).

**Blueprint**

- `SAKURA_FAMILY_BLUEPRINT_4.3.0.md` → `SAKURA_FAMILY_BLUEPRINT_4.4.0.md`
  (4.3.0 retained as a historical file). Headline changes: the build
  script becomes the sanctioned Rust-only exception (`build.sh` + the
  `build.md` pairing, platform equivalents only after an approved port);
  the settings scope contract (`shared` / `gui_only` / `tui_only`); the
  TUI default-language policy (English; additional languages only by
  owner approval, with the Starter's bilingual catalogue as the approved
  exception); the Sakura Starter becomes the official development base
  (the 7-step on-boarding protocol, common-capability ownership, the
  frontend-preservation rules); references to the new central documents;
  version history entry 4.4.0.

**Rules changed**

- AGENTS.md re-cut: mandatory reading order; the supplied-base-project
  (Sakura Starter) protocol; the common-vs-product-specific decision
  procedure; the pre-change review duty; No-Extra-Copy softened to the
  99 % rule with its allowed exceptions; build-system rules (examine the
  Starter's build first, keep `build.md` in sync); TUI language rules
  aligned with Blueprint 4.4.0.
- ARCHITECTURE.md / PLATFORM_SUPPORT.md templates aligned (theme
  ownership, settings scopes, build-script platform policy).

**Contradictions fixed in this revision**

- Blueprint §10.4 (4.3.0) banned Bash for build/release orchestration
  while AGENTS.md §4 and the real reference project shipped a Bash
  `build.sh` — resolved by the sanctioned build-script exception.
- Blueprint §24.2 required TUI to render "every shared setting, including
  GUI-window settings" while §22.9 (v0.9.6) removed GUI-window-only
  editors from TUI — resolved by the settings scope contract.
- The theme catalogue existed in three places (Core code plus both
  appearance records) — now defined once in `theming_system.md`.
- The 4.3.0 TUI section mandated Persian wording/RTL for every TUI while
  the shipped reference TUI had been English-only since v0.9.83 —
  resolved by the default-language policy plus the Starter exception.

**Compatibility**

- The pack expects each project tree to carry `build.sh` + `build.md`,
  `AGENTS.md` (filled in), `ARCHITECTURE.md`, `PLATFORM_SUPPORT.md` and
  `docs/SESSION_STATE.md`. Projects created from the Starter inherit
  these from the Starter.
