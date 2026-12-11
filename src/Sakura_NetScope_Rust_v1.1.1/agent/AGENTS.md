# AGENTS.md — rules for every AI assistant working on Sakura NetScope

READ THIS FILE FIRST, then `agent/docs/SESSION_STATE.md`. The canonical
source tree is `/home/z/my-project/work` (the ONE tree — never fork a
copy). These rules exist because releases shipped with missing changelogs,
wrong versions and lost fixes. They are not optional. This file lives in
the project's `agent/` folder (Blueprint §23.11): every agent-facing
document lives there — the rules (this file), the architecture map
(`agent/ARCHITECTURE.md`), the platform record
(`agent/PLATFORM_SUPPORT.md`), the session ledger
(`agent/docs/SESSION_STATE.md`) and the family pack (the ONE active
Blueprint `agent/SAKURA_FAMILY_BLUEPRINT_4.7.0.md`, `agent/DOCUMENT_MAP.md`,
`agent/theming_system.md`, `agent/shortcut.md`, the appearance records and
`agent/docs/AGENT_PACK_CHANGELOG.md`). The project root keeps only the
human-facing files (`README.md`, `CHANGELOG.md`) and the build pair
(`build.sh` + `build.md`); the root `AGENTS.md` is a short pointer here.
When the Agent Pack revises, the pack's shared documents are synced into
`agent/` verbatim in the same delivery (the pack's changelog records the
revision).

## 1. The changelog is part of the release — SHORT, BILINGUAL

**Every version bump MUST land its CHANGELOG.md section in the same
commit.** A release without its changelog section is a broken release —
the update popup's "what's new" list is CUT FROM THIS FILE at build time
(`crates/netscope-core/src/services/release_notes.rs` embeds it into the
binary), so a missing section means the popup shows the old notes or the
static fallback. This exact failure happened three releases in a row
before v0.9.74; the field report that started it:

> «بهتره هر بار که اپدیت میکنی اپ رو اون پیام اپدیت که مینویسه change
> log رو بنویسی الان سه نسخه اس این اپدیت نمیشه»

The v0.9.77 report added BILINGUAL («ترجمه ی فارسی و انگلیسی برای چنج
لاگ و چیزایی که جدید اضافه شدن نشون بده»), and the v0.9.79 report
re-taught the LENGTH («چنج لاگ هارو هم باید کوتاه و ساده توضیح بده
مثلا باگ صدا برطرف شد یا مثلا قابلیت جدید اضافه شد مثلا تم قرمز وحشی
اپدیت شد یا اضافه شد»): a changelog line is ONE short sentence a user
reads at a glance. The v0.9.77/78 essay sections are history — never
again.

### The bilingual section format (v0.9.79+, MANDATORY)

Append at the TOP of `CHANGELOG.md` (newest first):

```markdown
## <version> (<Persian title> | <English title>)

- fa: <one short Persian line>
- en: <the same line in English>
```

Rules:

- The heading's parenthesised title is `<Persian title> | <English
  title>` — Persian LEFT of the pipe, English RIGHT. Nothing else rides
  the heading (no subtitle dash).
- ONE bullet pair per change: a `- fa:` line and its `- en:` twin, same
  content, same order. Each bullet is ONE short line: «باگ صدا برطرف
  شد»، «قابلیت جدید اضافه شد»، «تم قرمز وحشی اضافه شد».
- NO field-report paragraphs, NO `###` subsections, NO bold-lead essays,
  NO contract-battery sentences in the changelog. Those live in
  `docs/SESSION_STATE.md` and the contract tests, not the release file.
- The section must exist BEFORE `cargo test` runs green — the contract
  battery asserts the top section of the BUNDLED changelog names the
  workspace version, in both languages.
- The popup cuts the FIRST 4 bullets of a section per language — put the
  important changes first.
- GitHub release bodies (when publishing to the family release repository
  `cherryCTL/SakuraSmollApps`, §23.12) use the same `- fa:` / `- en:`
  bullet markers so the update popup can filter them by interface
  language, and the release tag SHOULD be product-scoped
  (`netscope-v0.9.82`) so tags never collide across the family's products
  sharing that repository; the release MUST carry at least one
  `SakuraNetScope-<version>-…AppImage` asset (a release without one of
  ours is invisible to every product's update check).

## 2. The version bump checklist (every release, no exceptions)

1. `Cargo.toml` (workspace) — bump `version`.
2. Every crate that pins the version in `Cargo.lock` — run
   `cargo update -p <crate>` or edit + `cargo check` so the lockfiles
   agree. (Also `crates/*/Cargo.toml` if a crate's own version pin
   exists.)
3. The version-pinning contract tests (search `gui_contracts.rs` for the
   previous version string, e.g. `version = "0.9.76"` — update EVERY pin).
4. `CHANGELOG.md` — the new bilingual section (rule 1).
5. `agent/docs/SESSION_STATE.md` — one ledger line, and the version in
   the header line.
6. `scripts/repack_v0.9.XX.py` — copy the previous repack script and
   point it at the new version, then deliver the zip into
   `/home/z/my-project/download/`.
7. If the release also changes the build script's behaviour, `build.md`
   updates in the same delivery (the pair rule, §10.4.1).

## 3. Before you deliver

- Run `cargo test -p sakura-netscope-core --test gui_contracts` — each
  version's battery holds its fixes so a later session cannot silently
  drop them (SESSION_STATE rule 3).
- Run the full core test suite and the in-file batteries of every file
  you touched.
- Never leave `TODO` / placeholder text in deliverable files.
- One zip per version number, from the canonical tree (SESSION_STATE
  rule 4).

## 4. Where things live (the 30-second map)

- `crates/netscope-core` — shared logic, i18n (`src/i18n.rs` — one
  `Texts` struct of `&'static str`, EN + FA consts, 4 touchpoints to add
  a message: struct field, EN value, FA value, optional compose helper),
  settings model (`src/model/settings.rs` — `#[serde(default)]`, new
  fields need no schema bump), services (`src/services/` — including
  `sound.rs`, the freedesktop sound-theme engine).
- `crates/netscope-gui` — Dioxus Desktop (WebView). App shell
  `src/app/mod.rs` (signals + handlers + the JS shims), pages
  `src/ui/pages.rs`, shared components `src/ui/components.rs`, stylesheet
  `assets/main.css` (embedded at build time).
- `crates/netscope-tui` — the terminal frontend (Ratatui, English copy
  from the shared bilingual catalogue, layout-independent keyboard
  dispatch in `src/keyboard.rs`, its own screens incl. the lifecycle
  pages Setup/Install/Uninstall/Update).
- `build.sh` + `build.md` — the release build (AppImage) and its complete
  documentation; the script reads the version from Cargo.toml and GATES on
  the changelog section existing (v0.9.77+).
- `agent/docs/SESSION_STATE.md` — the session ledger: read it first,
  append to it last.
- The identity seams, all derived from the AppID (§23.10, single-sourced
  in `crates/netscope-core/src/lib.rs`: `APP_ID`/`APP_SLUG`/`APP_DIR_KEY`,
  pinned by the coherence test): `sakura-netscope` (desktop entry, icon,
  window class, `~/.local/bin` command, artifact names) and
  `sakura_netscope` (the `SakuraSuit` config/data/cache key). Renaming the
  product means changing the constants AND the workspace crate/binary
  names together.
- The release source (§23.12): `RELEASES_LIST_URL` in
  `crates/netscope-core/src/services/release_check.rs` — the family's
  shared release repository `cherryCTL/SakuraSmollApps`, BY DEFAULT. A
  different repository is an owner-granted exception (the requesting user
  asks, the owner assigns); NO assistant ever re-points it on its own
  initiative. The check walks the repository's release LIST and takes only
  releases carrying one of OUR assets — a sibling product's release is
  skipped, never installed, never an error.

## 5. Language — and the NO-EXTRA-COPY rule

User-visible copy goes through `i18n.rs` in BOTH languages — Persian and
English — before it ships. Hardcoded UI strings are bugs. The changelog
itself is bilingual per rule 1.

The v0.9.79 rule («از نوشتن متن های اضافه ی توضیحی خوداری کنه … چیزایی
که حالت توضیح دارن رو بهتره نزاری») binds every AI assistant:

- NO explanatory copy in the UI. No intro paragraphs, no "what this page
does" lines, no per-control descriptions, no hint notes. The control IS
its own explanation — a label, a value, a button. If a sentence merely
restates what the controls under it already do, delete it.
- Buttons are ONE WORD: «برگشت» (not «برگشت به تنظیمات»), «پیش‌فرض»
  (not «برگرداندن صداها به پیش‌فرض»).
- Changelog lines are one short sentence each (rule 1).
- Code comments, the session ledger and the contract tests are NOT user
copy — they stay as detailed as engineering needs. The rule covers what
  the USER reads.
