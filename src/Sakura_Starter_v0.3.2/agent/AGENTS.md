# AGENTS.md — rules for every AI assistant working on Sakura Starter

READ THIS FILE FIRST, then `agent/docs/SESSION_STATE.md`. The canonical source
tree is THE ONE TREE recorded at the top of `agent/docs/SESSION_STATE.md`
(never fork a copy of it, never extract an uploaded zip into a fresh
directory and "fix forward").

These rules exist because releases shipped with missing changelogs,
wrong versions and lost fixes. They are not optional. Copy this file
into every new project and fill in the `<project>` placeholders in §7.

## 0. The mandatory reading order — every session, before any edit

Read `agent/DOCUMENT_MAP.md` for the full map; the order in short:

1. this file (`AGENTS.md`);
2. the project's `agent/docs/SESSION_STATE.md` — the ledger of what happened
   and what the tests pin;
3. the ONE active blueprint file, `agent/SAKURA_FAMILY_BLUEPRINT_4.7.0.md`
   (the map names the active version — the folder carries NO historical
   blueprint copies; §20 of the Blueprint is the only version history);
4. `agent/theming_system.md` — the one theme authority;
5. `agent/shortcut.md` — the shortcut authority (bindings pending the
   owner's standard);
6. `agent/gui/gui_appearance.md` and `agent/tui/tui_appearance.md` — the
   renderer records;
7. `ARCHITECTURE.md` and `PLATFORM_SUPPORT.md`;
8. the project's `build.md` — and `build.sh` itself whenever the build
   is created or changed;
9. the project's code, tests and contract batteries — always the final
   evidence of what exists.

All family-standard files are read at session start; the sections that
own the area you touch are re-read before the change (the per-change
table lives in `agent/DOCUMENT_MAP.md` §2).

## 1. Working from a supplied base project — the Sakura Starter protocol

When a base project or Starter Project is supplied (the Sakura Starter
is the official one — the practical implementation of the family's
shared capabilities), the following is MANDATORY before any edit:

1. Examine its COMPLETE structure — every crate, module, asset, script
   and document.
2. Identify ALL existing capabilities — everything it already ships
   (GUI system, TUI system, About, Appearance, Sound, Find, Update,
   Install, Uninstall, settings, i18n, shortcuts, tests, build system).
3. Review the existing code, components, services, settings and
   behaviours — each owner's public API and its tests.
4. READ the first tab's SHOWCASE (Blueprint §23.9) — the live
   one-sample-per-element reference in BOTH frontends — then, when the
   product's own home page is ready, DELETE it from both frontends and
   put the product's home in the first tab. The showcase is a reading
   reference; it never ships in a product.
5. Rename the identity through the APPID law (Blueprint §23.10): the
   product name's second word derives every system identity slot
   (desktop entry, icon, window class, binaries, PATH command,
   config/data/cache folder key). The Core's AppID coherence contract
   test fails until every slot agrees — that test is the safety net,
   not an obstacle.
6. Develop ON the existing structure — new work extends it, never grows
   beside it.
7. Do NOT reimplement a capability the base already provides in
   finished form.
8. Do NOT rewrite or replace working code without a concrete,
   documented reason.
9. Add ONLY the new product-specific capabilities the product needs.

Example: building a music player from the Starter means its GUI system,
TUI system, About, Appearance, Find, Update, Install, Uninstall and the
rest of the shared infrastructure are preserved as-is; only the playback
system and its product-specific capabilities are added.

**Common vs product-specific — the decision procedure.** Before adding
any Component, Service, Dialog, Settings page or shared capability:

- READY IN THE BASE? → use it, or extend it narrowly inside its
  existing architecture and public API. Never re-create, wrap or fork it.
- NOT IN THE BASE? → first decide whether the capability is genuinely
  family-wide or product-specific (Blueprint §0.E.3). Family-wide:
  implement once in the correct Foundation/Core owner, with both
  frontend projections and tests. Product-specific: implement in the
  product's own Core modules only.
- A product-specific capability MUST NOT break the base's shared
  capabilities — the contract batteries of everything you touched stay
  green.

**Frontends.** The Starter carries both frontends as two equivalent
interfaces. Preserve the existing GUI structure and the existing TUI
structure; develop shared capabilities in BOTH; never write two
independent logics for one capability; never rebuild the existing
Navigation, Find, About, Update or Settings behaviours — extend them.

**Build and shortcuts.** Examine the base's build system
(`build.sh` + its `build.md`) first and extend it only as needed.
Follow the base's existing action registry for shortcuts: reuse its
bindings for existing actions; register new actions in the same shared
registry system — never a hand-written second table, never an invented
binding (see `agent/shortcut.md`).

## 2. Before you change anything — the pre-change review

- Inventory what exists BEFORE designing: features, settings, data
  formats, shortcuts, pages, install paths and their tests.
- Find the owning module/service of everything you touch; extend the
  canonical implementation instead of creating a duplicate.
- Run the baseline build/tests where feasible and record the state
  (`working` / `failing-before-change` / `incomplete` / `unverified`);
  never attribute pre-existing failures to your change.
- A gap between a family standard and the supplied base is REPORTED and
  fixed once in the correct owner — not silently forked around.

## 3. Rust-only — and the one build-script exception

Rust is the only authored application language (Blueprint §10.4): logic,
frontends, networking, storage, platform adapters, workers, tests,
installer and uninstaller logic. Python, JavaScript, TypeScript,
PowerShell, batch, C and C++ are prohibited for product behaviour. CSS
is allowed only as declarative styling for the toolkit, never logic.

The single exception is the release build script: on Linux the project
root carries `build.sh`, which MAY be Bash. It may do build, packaging
and release-preparation work ONLY — no product behaviour, no runtime
logic — and it must build the COMPLETE product (every shipped binary,
assets and metadata), never a partial or demo output. It is documented
line-by-line by `build.md` beside it, and the two change together in the
same delivery. Windows/macOS equivalents become allowed only after the
owner approves that platform's port. No other non-Rust helper
scripts may be created; build logic too complex for the script is
implemented in Rust and merely invoked by it.

## 4. The changelog is part of the release — SHORT, BILINGUAL

**Every version bump MUST land its CHANGELOG.md section in the same
commit.** A release without its changelog section is a broken release —
the update popup's "what's new" list is CUT FROM THIS FILE at build time
(the release-notes service embeds it into the binary), so a missing
section means the popup shows the old notes or a static fallback.

### The bilingual section format (MANDATORY)

Append at the TOP of `CHANGELOG.md` (newest first):

```markdown
## <version> (<Persian title> | <English title>)

- fa: <one short Persian line>
- en: <the same line in English>
```

Rules:

- The heading's parenthesised title is `<Persian title> | <English
  title>` — Persian LEFT of the pipe, English RIGHT. Nothing else rides
  the heading.
- ONE bullet pair per change: a `- fa:` line and its `- en:` twin, same
  content, same order. Each bullet is ONE short line a user reads at a
  glance: «باگ صدا برطرف شد»، «قابلیت جدید اضافه شد»، «تم قرمز وحشی
  اضافه شد».
- NO field-report paragraphs, NO `###` subsections, NO bold-lead essays
  in the changelog. Those live in `agent/docs/SESSION_STATE.md`, not the
  release file.
- The section must exist BEFORE `cargo test` runs green — the contract
  battery asserts the top section of the BUNDLED changelog names the
  workspace version, in both languages.
- The popup cuts the FIRST 4 bullets of a section per language — put the
  important changes first.
- GitHub release bodies (when publishing) use the same `- fa:` / `- en:`
  bullet markers so the update popup can filter them by interface
  language.

## 5. The version bump checklist (every release, no exceptions)

The version policy is the family Blueprint's §1 — the **Sakura
Versioning Policy**, `x.y.z` where:

- **`x`** is the official-release digit and ONLY the owner may move it;
- **`y`** is the feature digit — it moves when a capability is added or
  the product's behaviour/look changes (alpha while `y` is a single
  digit 0–9, beta from 10);
- **`z`** is the bugfix digit — it moves the most; after every validated
  bug fix `z` MUST change (on the owner's request, after the test round);
- `y+1` resets `z` to `0`; `x+1` resets `y` (and `z`); each digit may
  climb to `999` (`0.23.43` is a normal version).

It is not SemVer — do not apply SemVer precedence or compatibility
semantics to it. The project's app version, the Blueprint version, the
Starter version and the Agent Pack version (`AGENT_PACK_VERSION`) are
separate identities; never conflate them.

The checklist:

1. `Cargo.toml` (workspace) — bump `version`.
2. The lockfile — keep the workspace member versions in sync
   (`cargo update -w`, or edit the `sakura-starter-*` entries) so builds
   and tests agree.
3. The version-pinning contract tests — search the test files for the
   previous version string and update EVERY pin.
4. `CHANGELOG.md` — the new bilingual section (rule 4).
5. `agent/docs/SESSION_STATE.md` — one ledger line, and the version in the
   header line.
6. `scripts/repack_vXXXX.py` — copy the previous repack script, point it
   at the new version, and deliver the zip into the download folder.

Never bump `x` yourself. When you believe the product deserves its
official release, say so and let the owner decide.

## 6. Before you deliver

- Run the project's contract batteries
  (`cargo test -p sakura-starter-core --test family_contracts
  --test multi_frontend_contracts` and
  `cargo test -p sakura-starter-tui --test tui_render
  --test interaction_flow`) — each version's battery holds its fixes so
  a later session cannot silently drop them.
- Run the full test suite of every crate you touched (the GUI crate
  needs the system GTK/WebKitGTK dev stack; without it, run
  `cargo test --workspace --exclude sakura-starter-gui`).
- Never leave `TODO` / placeholder text in deliverable files.
- One zip per version number, cut from the ONE canonical tree.
- When the delivery extended a supplied base project, REPORT: which
  existing capabilities and APIs were reused, which were added, and
  confirm nothing ready was rebuilt, wrapped or duplicated (Blueprint
  §24.5).

## 7. Where things live (this project's map)

- `crates/starter-core` — the shared Core: `model/` (the Settings
  schema + validation), `persistence/` (the SakuraSuit paths and the
  atomic settings store), `theme/` (the 24-theme catalogue, the
  resolver and the material system), `i18n.rs` (the 243-field
  bilingual EN/FA catalogue), `pages.rs` (the `AppPage` registry + the
  30-second page parking clock), `shortcuts.rs` (the shared action
  registry + `sidebar_pages()`), `search.rs` (the Find index),
  `cli.rs` (the non-interactive command vocabulary + `BuildVariant`),
  `services/` (cleaner, handoff, libprobe, release_check,
  release_notes, requirements, updater) and `platform/` (the Linux
  adapters: desktop entry + install, terminal launch, clipboard, fonts,
  rtld). NO frontend dependencies, ever — the Core never learns which
  renderer is talking to it.
- `crates/starter-gui` — the GUI frontend (Dioxus Desktop `=0.7.10`):
  `src/app/mod.rs` (the shell), `src/app/requirements.rs` (the
  first-run Requirements bootstrap), `src/ui/` (shell, pages,
  components, petals, the Find overlay), `src/gui_assets.rs` (the
  compiled-in `assets/main.css` + fonts). A thin, disposable adapter
  over the Core.
- `crates/starter-tui` — the TUI frontend (Ratatui `=0.30.2` +
  Crossterm `=0.29.0`): `src/app.rs` (the `CoreMsg` event loop and
  `AppState`), `src/screens/` (showcase, settings, about+shortcuts,
  find, setup, install, uninstall, the update center), `src/bootstrap.rs` +
  `src/liberrors.rs` (the pre-app screens), `src/term.rs`,
  `src/theme.rs`, `src/glyphs.rs`, `src/line.rs`. The retired Persian
  terminal pipeline (`src/rtl.rs`, `src/persian_shaper.rs`,
  `src/persian_font.rs`) is retained as UNCOMPILED historical source —
  never re-add it to `lib.rs`.
- `crates/starter-launcher` — frontend selection dispatch
  (`--gui`/`--tui`/saved default, `--requirements`, `--list-themes`,
  `--version`, `--help`); no domain logic.
- `build.sh` — the release build (the one sanctioned Bash exception,
  §3); reads the version from `Cargo.toml` and GATES on the changelog
  section existing.
- `build.md` — the line-by-line documentation of `build.sh`; updated in
  the same change whenever the script changes.
- `CHANGELOG.md` — the bilingual release notes the updater embeds.
- `agent/` — the ONE home of every agent-facing document (Blueprint
  §23.11): this `agent/AGENTS.md`, `agent/ARCHITECTURE.md`,
  `agent/PLATFORM_SUPPORT.md`, the family Agent Pack (the Blueprint,
  DOCUMENT_MAP.md, theming_system.md, shortcut.md, the GUI/TUI
  appearance records, the pack changelog) and
  `agent/docs/SESSION_STATE.md` — the session ledger: read it first,
  append to it last. The project root carries only `README.md`,
  `CHANGELOG.md` and the build pair; the root `AGENTS.md` is a short
  pointer, never a duplicate.
- Contract batteries: `crates/starter-core/tests/family_contracts.rs`,
  `crates/starter-core/tests/multi_frontend_contracts.rs`,
  `crates/starter-tui/tests/tui_render.rs`,
  `crates/starter-tui/tests/interaction_flow.rs`, the launcher's unit
  tests in `crates/starter-launcher/src/main.rs`, and the TUI snapshot
  example `crates/starter-tui/examples/render_snapshot.rs`.

## 8. Language — and the NO-EXTRA-COPY rule

User-visible copy goes through the shared i18n catalogue in EVERY
language the product ships — hardcoded UI strings are bugs. Which
languages a product ships is an owner decision: the family default is
English, and the TUI renders English by default (Blueprint §22.12).
THIS project IS the Sakura Starter: it carries the owner-approved
English + Persian catalogue — its GUI is bilingual (live switching,
Ctrl+L), its TUI renders English from the same catalogue
(`AppState::language()` is always `En`). When working on the Starter,
preserve the catalogue, the switching system and the translation
structures exactly, and change none of them without the owner. The
changelog itself is bilingual per rule 4.

**The no-extra-copy rule (99 %):** in 99 % of cases the UI carries no
explanatory copy. Controls are self-explanatory — a label, a value, a
button. Delete intro paragraphs, "what this page does" lines,
per-control descriptions, hint notes and any sentence that merely
restates what the controls under it already do. Button labels are
preferably ONE word («برگشت», «پیش‌فرض»); two or more words are allowed
when clarity genuinely needs them.

Allowed exceptions — short, practical, precise explanatory copy IS
permitted for:

- important errors and failure recovery guidance;
- dangerous/destructive operations and security warnings;
- genuinely complex or ambiguous capabilities;
- missing-dependency states and empty states that are not
  self-explanatory;
- real product/system limitations the user must know about.

Engineering documentation — code comments, the session ledger, contract
tests, `ARCHITECTURE.md`, `build.md` — is NOT user copy; it stays as
detailed as engineering needs. Only the UI must not turn into a manual.
