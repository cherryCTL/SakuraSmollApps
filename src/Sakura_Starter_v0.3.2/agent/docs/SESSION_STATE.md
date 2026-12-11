# SESSION STATE — the ONE-tree rule (0.3.2, 2026-12-11)

THE CANONICAL TREE IS `/home/z/my-project/download/sakura-starter`.

Every future session MUST start from THIS tree. Never again extract a
user-uploaded zip into a fresh directory and fix forward from it — that
is exactly how a project splits into two diverged builds, each silently
missing the other's work, whose fixes then "read as reverted" (a real
incident in the family history: two trees cut from different bases, one
quietly shipping without the other's prefix system).

This tree is the **Sakura Starter v0.3.1** — the family's official base
project (the Blank Project, Blueprint §23), extracted from the reference
product Sakura NetScope. The Blueprint is the standard
(`agent/SAKURA_FAMILY_BLUEPRINT_4.7.0.md` — the ONE active blueprint file,
§23.11); this tree is the executable
implementation of the family's shared capabilities.

## The ledger (newest first, one block per version)

| 0.3.2 | **The ownership in the filters** — the owner's field report:
«توی sakura starter با زدن دکمه uninstall میری توی صفحه ی uninstall و اونجا
یه گذینه هست به اسم delete copy ... اون گذینه به جای اینکه کپی خود اپ رو
پاک کنه کپی اپ netscope رو پاک میکنه که احمقانه اس. اون pop up که باید
برای گفتن اینکه چیا اپدیت شده رو هم نشون نمیده». The Uninstall page's
"delete copy" (home-copy) item was listing the SIBLING product's AppImage:
`is_sakura_appimage` accepted any stem containing the family word `sakura`
(so `SakuraNetScope-1.1.0-x86_64-native.Appimage` passed and rode the
cleaner's home-copy item, the backup cut and the update walks), and
`shortcut_is_ours` carried the same disease three ways (a
`sakura-netscope.desktop` stem, and the contents fallback
`sakura` + `.appimage`). Both filters now take the AppID ALONE
(`crate::APP_ID` — `starter`, §23.10 single-sourced), never the family
word: the home-copy listing, the install footprint (`is_installed`), the
entry/wrapper targets, the backup gate and the desktop-shortcut discovery
all ride the one product-scoped test. Regression battery:
`a_sibling_products_appimage_is_never_ours` +
`a_sibling_products_shortcut_is_never_ours` (tempdir fixtures, the
sibling's exact file names). The popup's other half:
`update_check_interval_days` ships at 1 (DAILY) instead of 0 (never) —
the field report's own supersession of the old "never by default"; the
scheduled check now runs once a day, so the what's-new popup appears the
day a release lands in the family repository (which today answers an
EMPTY release list — the remote popup shows once the owner publishes
there; the manual About check already says so honestly, and the LOCAL
popup still appears whenever a newer build runs with an older install in
place). Delivered: `download/SakuraStarter-0.3.2-x86_64.AppImage` +
`download/Sakura_Starter_v0.3.2.zip` (repack_v0302). Tests green in
--release (core 170 incl. the two new sibling tests, tui, gui contracts,
family contract re-pinned at the daily rung). Build: the gtkroot dev
prefix (the old /tmp/gtkprefix died with /tmp; /home/z/gtkroot is the
persistent one) + `build.sh --no-test --yes` with the suite run
explicitly first.
| 0.3.1 | **The family release repository** — the owner's field report:
«به صورت دیفالت اپ های ساکورا باید این ادرس گیتهاب رو برای اپدیت چک کنن
تمام اپ های ساکورا که من قراره بسازم توی این ریپوی گیتهابه ولی میتونه
کاربر درخواست بده یه ریپوی دیگه در نظر گرفته بشه
https://github.com/cherryCTL/SakuraSmollApps». The 0.3.0 session had set
the Starter's release source to its OWN repository (`cherryCTL/SakuraStarter`)
under then-§23.12's "one product, one repository" law — the owner's new
direction RE-CUT the law itself (Blueprint 4.6.0 → 4.7.0, Agent Pack
1.3.0 → 1.4.0): the DEFAULT update source of every Sakura product is the
family's ONE shared release repository `cherryCTL/SakuraSmollApps`, and a
different repository is an owner-granted exception assigned when the
requesting user asks for their own. The implementation follows the shared
repository's protocol: `RELEASES_LATEST_URL` → `RELEASES_LIST_URL`
(`…/releases?per_page=100`), `parse_release_check` → the release-LIST
walk `parse_release_list_check` (drafts/prereleases skipped; a release is
OURS only when an asset carries the AppID — `our_asset_from_json` with
`lower.contains(crate::APP_ID)`; a sibling product's release is SKIPPED
without error and never masks our own update sitting deeper in the list;
the SEMVER-newest of ours decides through `updater::version_key`, now
`pub(crate)`); the product-scoped tag form (`starter-v0.4.0`) parses;
`family_contracts` re-cut: `the_release_source_is_the_family_release_
repository` (the family repo + the list endpoint + never
`/releases/latest`), `a_foreign_products_release_is_never_downloaded`
(sibling-only list → `NoReleases`; the sibling-must-not-mask walk) and
the fixture test onto the list JSON; the README's four release-source
sections re-cut (identity table, the update-system bullet, the seam
table, the closing honesty line); the agent folder synced with pack 1.4.0
(blueprint 4.7.0 replaces 4.6.0 in place, DOCUMENT_MAP/banners, the
ARCHITECTURE battery counts 331→333, the PLATFORM update-center row).
Files touched: `crates/starter-core/src/services/release_check.rs`
(rewritten + a 12-test battery), `crates/starter-core/src/services/
updater.rs` (version_key pub(crate)), `crates/starter-core/tests/
family_contracts.rs`, `crates/starter-gui/src/app/mod.rs` (one comment),
`Cargo.toml`/`Cargo.lock` (0.3.1), `CHANGELOG.md`, `README.md`, `agent/`
(pack 1.4.0), `scripts/repack_v0301.py`. NO TUI/launcher source changed.
Delivered: `SakuraStarter-0.3.1-x86_64.AppImage` (the BUNDLE AppImage;
`--version` answers "Sakura Starter 0.3.1" through the extracted AppRun,
`--list-themes` lists the catalogue, the GUI binary carries the family
release-list URL and the bilingual 0.3.1 changelog section) +
`Sakura_Starter_v0.3.1.zip` (cut by `scripts/repack_v0301.py`). This
round the GUI crate COMPILED AND LINKED in this environment (the
restored `/tmp/gtkprefix` dev stack) — the AppImage build is the proof;
every suite green: core 168 + family_contracts 50 + multi_frontend 16,
launcher 5, tui 56+25+13 = 333 (+ the GUI crate's in-file suite still
unrun here — its link is now release-proven, the suite stays carried
from the 0.2.0 verification). |

| 0.3.0 | **The live update source + the one-blueprint pack** — the owner's
field report: «تنها چیزی که مونده اضافه نکردی و جا مونده سیستم اپدیت اپ و
پاپ اپ اپدیت اپ و چک کردن گیتهاب… بعدش بیا توی پوشه ی پروژه تمیز کاری
کن… دوپلیکیت هایی که دیگه نیاز نیست توی پوشه ی agent رو پاک کن مثلا الان
چند نسخه از blueprint هست». (1) The update system went LIVE: the whole
flow (the About manual check, the scheduled startup check on the install
dialog's interval, the "an update is available" popup, the download with
byte progress, the install through `perform_update_from`) already shipped
in 0.1.0/0.2.0 — what was missing was the SOURCE: `RELEASES_LATEST_URL`
was deliberately `None` (the 0.1.0 resting state), so every remote check
answered `NotConfigured` and read as "the update system is missing". It
now points at this product's OWN repository,
`https://api.github.com/repos/cherryCTL/SakuraStarter/releases/latest`
(verified: the owner's GitHub account exists; the repository is not
created yet, so the check honestly answers `NoReleases` — "no release has
been published on GitHub yet" — until the owner pushes the repo and tags
`v0.3.1+`). (2) The NEW family law §23.12 (Blueprint 4.6.0):
**one product, one repository** — GitHub's `releases/latest` answers for
a WHOLE repository, so two Sakura products sharing one would read each
other's tags; and the asset picker now accepts ONLY this product's own
assets (the file name carries the AppID — `SakuraStarter-*`), so a
sibling product's AppImage (e.g. a NetScope release in the same repo) is
never even a candidate: the honest error, never a cross-product install.
(3) The agent-folder cleanup (the owner's duplicate complaint): the pack
now carries EXACTLY ONE blueprint — 4.3.0, 4.4.0 and 4.5.0 deleted from
both `agent/` copies, 4.5.0 replaced in place by 4.6.0 (§23.12 + §20's
history row + the one-blueprint rule in §23.11); the stale references
fixed (ARCHITECTURE.md and this ledger's intro still named 4.4.0).
Files touched: core (release_check.rs — the URL, the §23.12 doc comment,
the own-assets filter, tests re-pinned + `a_foreign_products_release_is_
never_taken`; family_contracts.rs — `the_release_source_is_the_products_
own_repository` + `a_foreign_products_release_is_never_downloaded`
replace the 0.1.0 `is_none()` pin), Cargo.toml/Cargo.lock (0.3.0),
CHANGELOG (0.3.0 section), README (identity table, the update-system
bullet, the seam table, the tree, counts), agent/ (blueprint 4.6.0,
DOCUMENT_MAP 1.3.0, theming/shortcut banners, ARCHITECTURE/PLATFORM
fixes, pack changelog 1.3.0, this ledger), scripts/repack_v0300.py.
NO GUI/TUI source changed — the frontends already routed every phase
through the shared services (multi_frontend_contracts pins the calls);
the GUI crate's link is unverified this round (this sandbox lacks the
GTK dev stack; the 0.3.0 change touches no GUI source, and the bundle
AppImage was built against a user-local GTK/WebKit/xdo prefix extracted
from the distro's own packages — same trixie versions the system ships).
Delivered: `Sakura_Starter_v0.3.0.zip` (byte-verified against this tree)
+ the BUNDLE AppImage `SakuraStarter-0.3.0-x86_64.AppImage` (sha256
881d6e5f8b1bbbe69309f15ee18623cfd483743bc0d282b89fa4f6723d80b1d6;
`--version` answers "Sakura Starter 0.3.0" through the extracted
AppRun, `--list-themes` lists the catalogue, a PTY session of the TUI
launches and exits clean) + `Sakura_Agent_Pack_v1.3.0.zip` (11 files —
the pack lost its two historical blueprints and gained the 4.6.0);
every suite green — core 166, family_contracts 50, multi_frontend 16,
launcher 5, tui 56+13+25 = 331 run here (+ the GUI crate's 36 carried
from the 0.2.0 verification = 367 nominal) — plus the `render_snapshot`
example walk of every screen and every update phase (17 frames).
|
| 0.2.0 | **Sound + Showcase + AppID + the agent folder** — the owner's
field report drove four changes. (1) The Sound section was imported from
the reference product (the report: «بخش sound رو کپی نکردی برای starter…
توی نت اسکوپ هم ایمپرت کن توی برنامه هم gui هم tui»): the engine
(`services/sound.rs` — the freedesktop catalog, custom files, per-event
volumes, the notify bridge), six shared events (click family, update
family, notify), the GUI Sound island + SoundCustomizePage with the
click shim, and the TUI's own sound rows (master volume dial, three
switches, one row per event with the custom-path editor) plus Enter-click
and toggle sounds. (2) The first tab became the SHOWCASE (the report:
«تب اول رو اسمشو عوض کن به showcase… از هر المان ظاهری که توی
netscope استفاده کردیم یه نمونه بزار… خیلی شلوغش هم نکن از هر چیزی
یه دونه»): `ShowcasePage` (GUI) and `screens/showcase.rs` (TUI) — one
live sample of every shared element with AI-facing comments; a product
READS them, then DELETES them and puts its own home in the first tab
(the new Blueprint law). (3) The AppID law (the report: the two-app
install conflict + «با بخش دوم میتونه یه ای دی برای هر اپ درست کنه»):
`APP_ID`/`APP_SLUG`/`APP_DIR_KEY` in core with the coherence contract
test; every identity slot derives from the product name's second word;
plus the launcher SELF-HEAL (`heal_stale_entry`) that rewrites a desktop
entry whose Exec target vanished. (4) The agent-folder law (the report:
«فایل هایی که مربوط به agent هست رو توی یه پوشه به اسم agent بزاره…
دوپلیکیت هست این .md ها»): the filled AGENTS/ARCHITECTURE/
PLATFORM_SUPPORT and docs/SESSION_STATE moved into `agent/`, the root
keeps a pointer AGENTS.md + the human files, the pack's DOCUMENT_MAP and
AGENTS.md teach the layout. Files touched: core (sound.rs, services/mod,
settings model, i18n +~60 fields, lib.rs AppID, desktop_entry heal,
persistence key, search index, pages label), gui (pages.rs showcase +
sound island + customize page, app/mod.rs routing + shim + announce +
heal, main.css), tui (showcase.rs new, settings rows, app.rs wiring,
screens/mod tokens), tests (family_contracts, tui_render, interaction_flow
re-pinned), agent/ restructure, CHANGELOG, this ledger. Delivered:
`Sakura_Starter_v0.2.0.zip` (127 files, byte-verified against this tree)
+ the BUNDLE AppImage `SakuraStarter-0.2.0-x86_64.AppImage` (sha256
f72377fdb57013ef794febfa87c5a4f6583b76cac031e6b2fb976200fb982cbb;
`--version` answers "Sakura Starter 0.2.0" through the bundled loader,
the TUI launches from it in a pty) + `Sakura_Agent_Pack_v1.2.0.zip`;
every suite green — core 165, family_contracts 49, multi_frontend 16,
gui 36, tui 56+13+25, launcher 5 = 365 tests — plus the
`render_snapshot` example walk of every screen.
|
| 0.1.0 | **The extraction** — the Starter's first version. The reference
product (Sakura NetScope) was reduced to the family's shared application
shell: every product-specific capability was removed, every shared
capability was kept, renamed to the Starter identity and re-verified. What
was kept (the shared shell, all of it working and test-pinned): the
workspace of four crates (core / gui / tui / launcher); the GUI shell
(borderless Sakura chrome + custom window controls, floating sidebar
island, petals waterfall families, compiled-in `assets/main.css`, Find
overlay, the Home/Settings(Appearance)/Shortcuts/About/Uninstall pages,
the update + install dialogs, the first-run RequirementsScreen bootstrap);
the TUI shell (the tabs navigation island + per-screen foot island, the
home/settings/about+shortcuts/find/setup/install/uninstall screens, the
modal update center, the bootstrap and library-errors screens, the
CoreMsg event loop, English-only rendering from the shared bilingual
catalogue); the 243-field EN/FA i18n catalogue with live GUI switching;
the theme system (24 themes, dark/light/system resolver, Default/Aero/
Aqua materials at the fixed 50% transparency); the Appearance settings
model with scope-declared fields (shared family + `default_interface`;
`tui_only` glyph mode, terminal backgrounds, `tui_setup_answered`) and
the update-check schedule; the shared shortcut registry (Ctrl+F/,/Q/0/V/
C/L, the theme/appearance arrow chords, Ctrl+1…N, Ctrl+Shift+S, F1 in the
full build); the Find index; the services (cleaner, handoff, libprobe,
release_check, release_notes, requirements, updater); the Linux platform
adapters (desktop entry + install, terminal launch, clipboard, fonts,
rtld, window identity); the launcher with its CLI vocabulary; `build.sh`
+ `vendor/`; the retired Persian terminal pipeline retained as
uncompiled historical source. What was changed for the identity: the
workspace/crate/binary names (`sakura-starter*`), `APP_NAME` =
"Sakura Starter", the config dir `~/.config/SakuraSuit/sakura_starter`,
the desktop identity `sakura-starter.desktop` /
`APP_WINDOW_IDENTITY` = `sakura-starter`, `brand_name`/`window_title`
(EN "Sakura Starter" / FA "پایهٔ ساکورا"), the icon, `Dioxus.toml`,
and — the update seam — `RELEASES_LATEST_URL = None`, so every remote
check honestly answers `NotConfigured` until a product sets its own
repository (the Persian `product_name` still carries the reference
product's brand, «ساکورا نت‌اسکوپ»; dormant in the English-only TUI, a
known rename seam for products). Known cosmetic warning: one dead-code
warning (`destination_screen`, `crates/starter-tui/src/screens/home.rs`).
Files touched: the whole tree — every top-level area (workspace
`Cargo.toml`/`Cargo.lock`, all four `crates/`, `assets/`, `vendor/`,
`build.sh`, `CHANGELOG.md`, `AGENTS.md`, `ARCHITECTURE.md`,
`PLATFORM_SUPPORT.md`, `README.md`, `docs/SESSION_STATE.md`); the
`agent/` pack is carried by its own delivery.
Delivered:
- `SakuraStarter-0.1.0-x86_64.AppImage` (sha256
  c92a3869511775f784cdc53862c875435e63194b1098e1b47b1058ebff8345a1) — built by
  `./build.sh --no-test --yes` (AppImage platform, BOTH variant, bundle mode);
  `--version`, `--list-themes` and `--help` verified from the artifact, plus a
  live PTY session of the TUI (gate → Live → Home → Find → quit, clean exit 0).
- `Sakura_Starter_v0.1.0.zip` — the delivery zip cut by
  `scripts/repack_v0010.py` (127 entries; no target/dist/.git/inventory
  content).
- The one tree itself: /home/z/my-project/download/sakura-starter.
  Earlier in the delivery: the documentation set (`README.md`, `ARCHITECTURE.md`,
`PLATFORM_SUPPORT.md`, this ledger, the root `AGENTS.md` — `build.md` is
a separate delivery). Verified: `cargo test --workspace --exclude
sakura-starter-gui` ALL GREEN, 314 tests (core 153 lib + 49
family_contracts + 13 multi_frontend_contracts; tui 56 lib + 25
tui_render + 13 interaction_flow; launcher 5); `cargo run -p
sakura-starter-tui --example render_snapshot -- 118 40` renders every
screen and update phase (run and reviewed); `cargo check -p
sakura-starter-gui` attempted — it stops in the `gdk-sys` build script's
pkg-config probe (no `gdk-3.0` development files in this sandbox), so
the GUI LINK could not be exercised in the extraction sandbox (missing
system GTK runtime libs) and the GUI crate's compile/link is UNVERIFIED
here (its structure is pinned by the `multi_frontend_contracts`
source-locks instead). No release artifact (AppImage or Windows exe) was
built for 0.1.0 in this environment. |

## The rules

- READ the ledger FIRST in every session; APPEND to it LAST.
- The ledger is the long engineering memory; the changelog (rule 4 of
  AGENTS.md) is the short user-facing cut of the same truth.
- Every version's block records what the field report asked, what was
  done, which files carry it and what was delivered — so a future
  session can never "silently revert" a fix without seeing it here.
- The contract batteries are the enforcement arm: what is written here
  as a fix MUST have its pin in the tests, or it never happened.
- The version in the header line is the workspace version the tree
  currently carries; the bump discipline lives in AGENTS.md §5
  (Blueprint §1: `x` owner-only, `y` features, `z` bugfixes, resets on
  every bump).
- This ledger records ONE product's tree. The Agent Pack's own versioned
  history lives in the pack's `docs/AGENT_PACK_CHANGELOG.md` — never mix
  the two.
