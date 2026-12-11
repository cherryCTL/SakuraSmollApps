BLUEPRINT_VERSION: 4.7.0
BLUEPRINT_PROFILE: FAMILY_MULTI_FRONTEND

# SAKURA MULTI-FRONTEND FAMILY BLUEPRINT

**Blueprint version 4.7.0.** This is the single authoritative Sakura family standard for Rust applications that expose graphical and terminal user interfaces. Every interactive Sakura desktop product MUST provide both a GUI frontend and a TUI frontend, packaged together in the same required Linux AppImage. They are two visual presentations of one application, not two products, editions or levels of functionality. Their visual composition and input rendering are intentionally different, but their product capabilities MUST be 1:1 equivalent: the same pages, panels, tabs/destinations, settings, fields, actions, dialogs, data, validation, status/error states, Find index, help content and workflows. A user MUST be able to complete the same task from either frontend. The two frontends are presentation/input adapters over one shared Rust application core; domain logic, validation, use cases, persistent contracts, feature state transitions and product rules MUST be implemented once. GUI and TUI MUST NOT become separate products or maintain duplicate business logic. No frontend-parity exception is permitted merely because one renderer is easier to implement.

The document contains four normative layers: (1) **Family Core**, which applies to all frontends; (2) **GUI engineering profile**, which preserves the Rust + Dioxus Desktop + RSX + declarative CSS standard and its toolkit, settings, packaging and performance rules; (3) **TUI engineering profile**, which standardises Rust + Ratatui + Crossterm and the terminal engineering rules; and (4) **Multi-Frontend, Blank Template and Release rules**, which govern how both interfaces are built from one product. A profile's renderer-specific rules do not override the shared Core contracts. The older standalone TUI profile is superseded by this unified document; do not maintain a second contradictory family standard.

**Scope of 4.7.0 — engineering only.** This Blueprint standardises how Sakura software is BUILT: code organisation, module boundaries, the Core/frontend separation, platform adapters, data and settings contracts, packaging, testing, the release discipline and the version policy. It deliberately does not standardise how software LOOKS: visual and interaction design (layout, motion, component appearance, sizes and materials) is owned by each product — with ONE shared exception: the theme system machinery (catalogue, semantic roles, resolver, Dark/Light/System behaviour) is family identity, centrally documented in `theming_system.md`. The visual sections of earlier revisions remain retired — see the document map.

The product-neutral App A/App B reference system remains in force: **App A** is the evolving, curated collection of approved positive design and implementation patterns; **App B** is the evolving catalogue of anti-patterns and rejected implementation examples. These labels are roles, not permanent names for particular applications. Product-specific pages, workflows and data models remain unique to their owning apps. The reference sources are recorded only as engineering evidence, never as product specifications to clone; the supplied terminal dashboard source is behavioural evidence for the terminal profile, and its Bash code is not an approved implementation dependency and MUST be reimplemented in Rust.

**Scope:** Linux is the current required build, runtime, test and release target for both GUI and TUI. One combined AppImage containing the launcher, GUI, TUI and app-owned assets is the required normal Linux release artifact; a separate GUI-only or TUI-only package is not a substitute. Wayland is the GUI priority; X11 is tested when declared. TUI is tested in the declared Linux terminal-emulator baseline and over SSH where applicable. Windows/macOS remain future ports requiring explicit owner approval. Rust is the only authored application programming language. GUI MUST use Dioxus Desktop `=0.7.10` (or a later owner-reviewed exact pin); TUI MUST use Ratatui `=0.30.2` with Crossterm `=0.29.0` as the current reviewed baseline (or later owner-reviewed exact pins). `Cargo.toml` and `Cargo.lock` are authoritative for every resolved dependency. Verify current releases, MSRV, licence and runtime packaging when creating or upgrading a project; never use floating `latest` versions in a delivered application.

**Creation modes:** Sakura products may be created either from scratch using this Blueprint alone or by extending the official Sakura Blank Application Template — the **Sakura Starter**, the official base project that carries the family's shared capabilities as a runnable, tested implementation. If a Blank Project / Starter is supplied, it is the starting implementation: inspect it, preserve its working foundation, reuse its existing APIs and add only missing product capabilities. Do not recreate, overwrite, replace or duplicate the scaffold merely because the Blueprint also explains how to build it from scratch. If no Starter is supplied, the AI/developer MUST construct the compliant baseline from this Blueprint before implementing product-specific features.

**Normative language:** “MUST” and “MUST NOT” are requirements. “SHOULD” and “SHOULD NOT” are defaults that may be changed only for a documented product/platform reason. “MAY” is optional.

## Document map and precedence

- **Family Core:** §§0–2, 13, 15–16 and 18–21. These rules apply to both frontends unless a section explicitly names GUI or TUI.
- **GUI engineering profile:** §10 plus the GUI-relevant parts of §§11–16. The toolkit gate, Rust-only rule, settings, packaging and performance budgets.
- **TUI engineering profile:** §22. Ratatui/Crossterm and terminal-specific engineering rules apply only to TUI.
- **Multi-Frontend and project creation:** §§21, 23–24. These rules govern the shared Core, parity, launcher, Blank Project and release process.
- **Companion central documents (the Agent Pack):** the theme system's single reference is `theming_system.md`; the family shortcut reference is `shortcut.md`; the mandatory reading order, the responsibility matrix and the document hierarchy live in `DOCUMENT_MAP.md`. This Blueprint remains the engineering authority; the companions carry the central tables those sections point to, so no table is defined twice.
- **The Sakura Starter:** the official base project (§23) — the practical, runnable implementation of the shared capabilities this Blueprint standardises. The Blueprint says what must be followed; the Starter shows how the shared capabilities are actually implemented. When a ready capability exists in the Starter, using (or narrowly extending) its implementation takes priority over rebuilding it.
- **Retired in 4.3.0:** §§3–9 (theme system, GUI visual language, shell layout, window controls, responsive breakpoints, appearance settings, components/shortcuts), §12 (motion/audio) and §17 (GUI visual acceptance). Visual and interaction design is product-owned now; the historical text remains in the 4.2.x revisions. A tombstone marks each gap so old cross-references stay legible.
- If a general paragraph and a renderer-specific section appear to differ, the shared Core and parity contracts govern capability, data, settings, navigation and action semantics; the named frontend profile governs only rendering/input mechanics. No frontend may omit a capability or fork business logic to satisfy a visual difference.

## Evidence, reference roles and product boundaries

- **Family standard:** mandatory for every Sakura product that uses this profile.
- **App A — positive reference:** the curated, evolving set of approved Sakura family design, interaction, accessibility, component, theme, motion and engineering patterns. Use App A examples when explaining what MUST be done.
- **App B — negative reference:** the curated, evolving set of rejected or harmful UI/implementation patterns. Use App B examples only to explain what MUST NOT be done, why it fails and what the compliant alternative is.
- **Recommended:** preferred engineering practice, not a claim about an inspected implementation.
- **Observed:** a source-backed fact from a registered reference record. State whether it is accepted into App A or retained only as evidence for an App B anti-pattern.
- **Unknown:** not established by inspected code, supplied assets or current platform tests. Do not invent certainty.

### 0.E.1 Reference registry — source provenance without product names

The registry preserves enough version/source context to audit evidence without putting the originating application name into the Blueprint. Source IDs are opaque provenance keys; they are not application names.

| Source ID | Reference role | Snapshot/version | Evidence inspected | Limits |
|---|---|---:|---|---|
| `RA-001` | App A positive baseline | Rust `0.5.9` | `src/app/mod.rs`, `src/ui/shell.rs`, `src/ui/components.rs`, `src/ui/search.rs`, `src/ui/pages.rs`, `src/shortcuts.rs`, `src/theme/catalog.rs`, `src/theme/resolver.rs`, `src/model/settings.rs`, `assets/main.css` | Source archive supplied; no new rendered screenshot included. |
| `RA-002` | App A historical visual evidence | Rust `0.5.4` | Earlier component/theme implementation, tests, stylesheet and supplied SSH-page screenshot | Historical measurements and screenshot samples are labelled as historical; they do not override the current `RA-001` shell. |
| `RA-003` | App A historical engineering evidence | Rust `0.5.5–0.5.6` | Rust child-process/PTY adapter, terminal argument handling, service-manager plans, inherited TTY streams and completion markers | Retain only transferable process/terminal engineering rules; do not copy product-specific SSH pages or workflows. |
| `RA-004` | App A asset-pipeline evidence | Rust `0.5.8` | OS icon vs in-app logo separation, Rust build-time logo/font embedding, custom window-control defaults | Platform-specific exceptions remain documented in the relevant sections. |
| `RA-005` | App A historical legacy evidence | Bash `1.6.2` | Historical behaviour explicitly marked as such in the relevant sections | Evidence only; not a mandate to reproduce terminal or product-specific UI. |
| `RB-001` | App B negative audit source | Rust `0.27.0` | `src/app.rs`, `src/pages/settings.rs`, `src/pages/about.rs`, `src/ui/components.rs`, `src/ui/theme.rs`, `crates/sakura-core/src/theme/catalog.rs`, `crates/sakura-core/src/theme/resolver.rs`, `assets/main.css` | Source/CSS audit only; no rendered screenshot supplied. Only documented anti-patterns are attributed to App B. |
| `RA-006` | App A positive addition | Rust `0.28.0` | `src/ui/find.rs`, `src/ui/shell.rs`, `src/pages/sites.rs`, `assets/main.css` | Positive evidence for bounded fuzzy matching, a clearly visible logical sidebar divider, and Island-heading metadata/action composition; source/CSS audit only, no rendered screenshot supplied. |
| `RB-002` | App B negative audit source | Rust `0.28.0` | `src/pages/settings.rs`, `src/pages/about.rs`, `src/ui/window_controls.rs`, `src/shortcuts.rs`, `src/theme.rs`, `assets/main.css` | Only the specific anti-patterns recorded in this revision are attributed to App B: an outer Settings Island around the category selector, non-wrapping category navigation, redundant font-family selection, selectable window-control styles, and a Find overlay missing category filters/highlight parity; source/CSS audit only, no rendered screenshot supplied. |
| `RA-007` | App A positive TUI visual reference | Bash `2.0.0` | Terminal frame builders (`box_top`, `box_mid`, `box_row`, `box_bottom`), theme/glyph resolver, dashboard composition, Hints panel, responsive frame selection, Settings and Learn screens | Design and interaction evidence only. The Bash implementation is not reusable product code and MUST be reimplemented in Rust/Ratatui. Source archive supplied; no separate terminal screenshot supplied. |

Do not add an originating Sakura app/project name, repository slug, product-specific URL, local project directory or product logo to this registry. The registry role describes the pattern contribution being audited, not a quality judgement about the source application as a whole. If the same source archive later provides both a good and a bad pattern, create separate `RA-*` and `RB-*` evidence records for those distinct findings; the records may point to the same verified snapshot/checksum. When a verified commit hash or archive checksum is available, it MAY be recorded beside the source ID; never invent one. Existing source IDs remain stable. Add a new source ID when a materially different snapshot or separately audited contribution is added.

### 0.E.2 App A and App B are evolving roles, not fixed products

1. **App A is a composite, curated positive reference.** It is not a permanent alias for one application and it is not a command to clone one application's complete UI. It may contain accepted patterns from many different Sakura apps and independently reviewed implementations.
2. **App B is a composite anti-pattern catalogue.** It does not mean that every feature or every line in a source app is bad. Record only the exact rejected pattern, its evidence, its failure mode and the correction.
3. A later source may contribute to either role. Once a good capability is approved, write the normative rule and example as **App A** even when the idea was discovered in a different app. Once a bad pattern is confirmed, write the warning/example as **App B**. Never create App C, App D or a product-named reference class.
4. The role is assigned to the *pattern*, not to the source application. A single source may contribute a positive reusable capability to App A and a separate negative pattern to App B, provided each is independently justified.
5. The Blueprint must not describe an entire product as the design target. It standardises shared family behaviour while preserving each app's unique purpose, workflows, data models, feature set and page composition.

### 0.E.3 Capability promotion workflow — mandatory for future revisions

When reviewing any existing or new Sakura app for a possible Blueprint update:

1. Inspect the actual Rust, RSX, CSS, tests and rendered behaviour where available. Do not promote an idea based only on a screenshot, a description or the fact that another app already implements it.
2. Classify the finding as one of: **family-wide reusable capability**, **product-specific capability**, **positive implementation pattern**, **negative implementation pattern**, or **unknown/unverified**.
3. A good capability belongs in the family Blueprint only when it is genuinely reusable across products, improves a shared concern (for example UI consistency, accessibility, reliability, resource use, security, portability or developer maintainability), and does not force unrelated product workflows onto other apps.
4. After review and approval, express the accepted rule, API contract, constraints, tests and positive code example under **App A**. Do not write the originating app's name or say that the feature came from a named app.
5. For a harmful pattern, document the exact code/behaviour and its consequence under **App B**, followed immediately by the required correction. Do not use the negative example as a general description of the source product.
6. If a feature is useful only to one product (for example, a domain-specific media queue, network diagnostic, provider integration or data model), keep it in that product's own specification. Do not turn it into a family-wide mandate just to make the Blueprint larger.
7. Keep traceability through the opaque source ID in the Reference Registry. The normative body, headings, code comments, examples, change log, acceptance checklist and explanatory prose MUST use only App A for positive references and App B for negative references.
8. Before publishing a Blueprint revision, search the entire document for real Sakura app/project names, repository slugs and product-specific source labels. Remove them from the Blueprint. Third-party platform, runtime, library and tool names may remain when technically necessary. The only permitted reference labels in the normative document are **App A** and **App B**.

### 0.E.4 Reference boundary

A reference source is evidence, not a product specification. Reuse approved family architecture and visual/interaction language; do not copy unrelated product features, providers, data models, menus or workflows. A design pattern becomes part of App A only after it passes the promotion workflow above. A rejected pattern belongs to App B only with a concrete explanation and a compliant replacement.

---

# 0. Sakura family priorities and invariants

## 0.0 Purpose and product philosophy — mandatory

Sakura is a personal utility suite built to remove recurring, practical friction from the owner's everyday computer use. It is not primarily a generic software catalogue, a commercial mass-market product line, or a competition to accumulate the largest number of features. Each application should make a real repeated task simpler, more visible, safer, faster, or less mentally demanding.

- Start from a concrete daily problem or repeated annoyance. Describe the current manual workflow, the failure points, and the desired user outcome before designing screens or adding abstractions.
- Optimise for the owner's actual working environment and habits first. The current desktop target is Linux; do not dilute quality by implementing platforms the owner does not currently use.
- Prefer complete end-to-end workflows over disconnected controls. A visible setting, action, engine, integration, or status indicator is useful only when its complete behaviour works and its result is understandable.
- Treat GUI and TUI as two equal frontends of the same product. Neither is a reduced mode, fallback edition, advanced edition or optional add-on. Every product capability must be usable in both, with only the presentation and renderer-specific input mechanics adapted.
- Reduce the amount of remembering, checking, switching applications, tracking folders, repeating commands, and manually diagnosing failures that the user must do.
- Integrate reliable existing tools and engines when that is safer and more maintainable than reimplementing them. Sakura should coordinate, configure, expose, and explain those tools rather than needlessly duplicate their mature capabilities.
- Keep each app focused on its own problem. Do not add a feature merely because another Sakura app has it or because it is easy to implement.
- Prefer direct, discoverable controls, sensible defaults, useful status, actionable errors, history, and safe recovery over decorative dashboards or unnecessary configuration.
- Protect user autonomy: make destinations, active engines, proxy routing, credentials, background work, and destructive actions visible and controllable where relevant. Never silently change a user's files or settings.
- Keep applications lightweight and dependable. Minimise idle work, startup cost, dependencies, background processes, and repeated manual maintenance.

Examples are illustrative, not family-wide feature requirements: a downloader may reduce the need to remember which media was downloaded, which folder received it, which engine/provider is available, whether an engine needs installing/updating, and how proxy routing is configured. A network utility may help the user quickly understand whether connectivity is healthy, where a failure may be occurring, and what a real speed test reports. Those workflows belong to their respective products; this Blueprint standardises their shared engineering and UI foundations, not their product-specific pages or data models.

A feature should be accepted when it measurably improves a real workflow, is reliable in the owner's current Linux environment, has clear failure and recovery behaviour, and can be maintained without making unrelated parts of the suite more complex.


The mandatory engineering priority order is:

1. **Resource efficiency first:** minimise CPU, RAM, storage, start-up cost, idle activity, unnecessary dependencies, threads, workers, processes and background services. Some Sakura apps will target very constrained hardware.
2. **Modularity, reuse and future changeability second:** assume the owner will repeatedly request new features and changes to existing features. Design for local, additive changes without rewriting unrelated code.
3. **Product fitness third:** keep each app suited to its own purpose — complete real workflows, honest status, safe recovery — with each product owning its own visual design; the family imposes no family-wide visual mandate.

Correctness, security, accessibility, privacy and data integrity are non-negotiable invariants. They are never traded away to satisfy the priority order.

## 0.1 Shared family layers

| Layer | Owns | Rule |
|---|---|---|
| Family foundation | identity conventions, versioning, themes, tokens, persistence paths, packaging and safety | keep consistent across the family; the theme/token layer's single reference is `theming_system.md` |
| Shared implementation infrastructure | reusable components, layout, input, platform adapters, settings, migrations, page/panel registry, action registry and diagnostics | implement the capability once; render it in both frontends |
| Shared presentation contract | page IDs/order, panel IDs/order/content, setting IDs, action IDs, states, labels, validation and navigation semantics | identical in GUI and TUI; only visual/input adapters differ |
| Product features | screens, data, commands, domain rules and workflows | implement once in Core and expose in both frontends |

## 0.2 No-bloat and no-duplication rule — mandatory

Every visible item must have one clear purpose and one canonical place.

- A setting has exactly one canonical visible editor in the appropriate Settings category. Do not repeat it in a toolbar, dashboard, footer, another page or quick-settings panel unless the owner explicitly requests a second control.
- A page title, app identity, breadcrumb, version, status, explanation or brand label must not be repeated merely for decoration. Show it once at the most useful location.
- Do not show the app name in the window title, page header, breadcrumb, sidebar footer and status bar all at once. Pick the one place that gives useful context; native OS metadata may separately require an application name.
- Do not repeat a screen name in both a selected navigation item and a redundant breadcrumb when the breadcrumb adds no new hierarchy.
- Do not show the same setting in Settings and as a toolbar widget. A shortcut may navigate to the canonical setting page, but must not create a second visible editor.
- Help text, footer hints, logos, badges, separators and status messages must be useful. Remove ornamental repetition, filler labels and duplicate branding.
- Do not expose toolkit-generated default menus, sample menus, debug menus or placeholder controls merely because the GUI framework creates them. Disable framework defaults globally; add an application-owned menu only when the product has real, explicitly requested actions for it.
- Do not show generic `Window \| Edit \| Help` menu bars or equivalent framework-generated menu rows. This rule applies to Debug and Release builds and to every supported OS. A mandatory OS-owned system menu is the only exception; document the exact platform restriction and do not imitate it with a redundant in-app menu.
- Do not create panels/cards solely to fill empty space. Group related settings compactly and allow content to determine panel height where appropriate.
- Repetition is allowed only when the owner explicitly requests it or when a repeated status is genuinely necessary for safety and context; document the reason.

The goal is not to remove useful functionality. It is to keep every control in its proper place and remove duplicated presentation.

## 0.3 Single source of truth — mandatory

Every reusable component, behaviour, rule, service and data schema has one canonical implementation per renderer/platform adapter.

- Menus use one shared menu component and renderer. Each menu instance supplies entries and state; it does not copy highlight, spacing, focus or selection logic.
- Lists, buttons, fields, dialogs, notifications, progress indicators, settings rows, window controls, shortcut dispatch, themes, persistence, error presentation and similar repeated patterns follow the same rule.
- Changing one shared behaviour must update every consumer without editing every screen.
- Shared definitions do not imply shared mutable instance state. Each component instance keeps its own value, selection, focus and lifecycle state unless the contract explicitly says otherwise.
- Before creating a component/helper/service, search for its existing owner and extend that implementation when appropriate.
- Local overrides must be explicit, bounded and documented; they must not silently fork shared behaviour.

## 0.4 Modular, extension-first feature architecture — mandatory

Assume that the owner will ask for features A, B and C after the first release. Design for that from the start.

- Organise the source by cohesive product capability and responsibility, not only by file extension or screen name.
- Each feature has a clear owning module, typed public interface, state/data model, error model and tests.
- Separate presentation, domain/use-case logic, process or platform adapters, and persistence.
- A screen must not own business rules. A platform adapter must not own product state. A renderer must not perform blocking network or filesystem work.
- Use small explicit APIs/events. Avoid circular dependencies, broad shared mutable state and a central “god module”.
- Adding a feature should normally touch its owning module, its shared contracts if needed, the relevant UI composition and tests—not unrelated features.
- Add extension points only where a real foreseeable change needs them. Do not build speculative plugin systems or excessive abstraction layers.
- Version persisted schemas and migrate them safely. Optional features must not invalidate old settings or user data.
- Maintain an `ARCHITECTURE.md` module map covering ownership, interfaces, data flow and where a new feature belongs.
- Every feature change includes tests for the feature, its public contract and affected consumers.

## 0.5 Shared app identity

Define product name, command slug, app/config ID, environment prefix, desktop ID, icon asset, default theme and app version once. Derive all UI labels, file paths, package names, desktop metadata, logs and manifests from those canonical values.

## 0.6 Linux-first development and future-portable architecture — mandatory

**Linux is the current implementation, build, runtime, and release target for Sakura desktop GUI applications.** The owner primarily uses Linux; shipping and maintaining Windows/macOS support before it is needed wastes effort and risks weakening the quality of the platform that is actually used. A feature request made in a Linux context means deliver the requested capability on Linux. It does NOT implicitly request a Windows or macOS implementation.

### Current platform obligations

- Build, run, debug, package, and test the application on Linux. Linux is the only currently required desktop release target unless the owner explicitly approves another target.
- Prioritise Wayland. Test X11 as well when the application declares X11 support; do not claim X11 support solely because compilation succeeds.
- Support common Linux desktop environments and compositors without hard-coding one desktop environment. Detect actual capabilities instead of assuming GNOME, KDE, Hyprland, niri, Sway, systemd, or a particular terminal is always present.
- Use Linux-native conventions and services: XDG paths, desktop entries, portals where appropriate, Secret Service-compatible credential storage, Linux notifications, and a configured/default terminal.
- Test the actual Linux runtime dependencies, including the Dioxus WebView stack, on the declared distribution baseline.
- Do not add Windows/macOS CI jobs, release artifacts, installers, native API implementations, or platform-specific dependencies merely to claim theoretical parity.

### Portability architecture — required from day one

The source must be structured so a future port is a deliberate adapter-and-validation project rather than a rewrite. Portability readiness is mandatory; immediate multi-platform delivery is not.

- Separate platform-neutral domain logic, data models, validation, scheduling, workflow rules, and persistence contracts from OS-specific mechanisms.
- Place OS-facing capabilities behind small, typed Rust interfaces when the product actually needs them. Typical boundaries include data/config paths, credential storage, process and terminal launch, notifications, file dialogs, clipboard, file/folder opening, desktop integration, window controls, system appearance, autostart, and privileged operations. Do not create empty speculative adapters for capabilities the product does not use.
- Implement and test the Linux adapter now. Keep Linux-specific APIs, path conventions, environment assumptions, and command discovery inside that adapter rather than leaking them into shared domain logic or page components.
- Do not scatter `cfg(target_os)` branches through UI components and business rules. Use one clear platform facade and cohesive adapter modules.
- Do not model a Linux-only shell, service manager, path, credential provider, or notification mechanism as if it were a universal domain concept. Use typed capability contracts and report the effective Linux capability/state.
- Prefer standard Rust types and explicit input/output contracts at platform boundaries. Avoid exposing Linux-only structs or external command-line syntax in public domain APIs.
- Preserve portable settings/data schemas where sensible. Use versioned migrations and stable logical identifiers rather than persisting transient OS-specific paths or implementation details as the only source of truth. When an OS-specific path must be persisted, identify it as such and define how a future port would resolve or migrate it.
- Document the current Linux implementation, the platform boundary, assumptions, and likely future adapter work in `ARCHITECTURE.md`. Clearly label Windows/macOS as `not implemented`, `not tested`, or `planned`; never call them supported.

### Future port authorisation

- A Windows or macOS port begins only after an explicit owner request. It is a separately scoped project phase with its own capability inventory, adapter implementation, native build, UI/runtime validation, packaging, installation, credential migration, and acceptance tests.
- Before that approval, future-platform notes are design guidance only. They are not requirements to implement stubs, cross-compile, add CI, install SDKs, maintain conditional dependencies, or hold back a Linux release.
- During an authorised port, preserve the established Linux implementation and shared domain contracts. Add the required platform adapter and platform-specific UI/runtime behaviour without regressing Linux.
- A port must classify each capability as `equivalent`, `native-alternative`, `limited-with-reason`, or `not-supported-approved`, with evidence. Do not claim parity based on a successful compile.
- Android/iOS are separate mobile products/targets and are not implied by Linux desktop support. They require explicit owner approval and a separate mobile-first scope.

The design goal is **Linux-first, not Linux-only by accident**: excellent support for the system the owner uses today, with clean boundaries that make a future Windows/macOS port feasible when it becomes useful.

---

# 1. Universal versioning and release identity

One universal numeric `x.y.z` app-version policy for every Sakura app, regardless of language, toolkit, interface type, OS or package format. The three digits have different owners and different meanings, and the maturity ladder (alpha / beta / release) reads straight off them. This is the **Sakura Versioning Policy** — the family's own three-digit scheme. It is deliberately not SemVer: do not apply SemVer precedence or compatibility semantics to it.

## 1.1 The three digits and who may move them

- **`x` — the official release digit.** Only the owner may move it. Moving `x` (most commonly `0` → `1`) declares the app officially released; a later `x` bump opens the next official generation of the product. An agent MUST NEVER bump `x` on its own initiative.
- **`y` — the feature digit.** It moves up when a delivery adds a new capability to the program or changes how the program looks/behaves. This is the digit the agent bumps as part of a normal feature delivery.
- **`z` — the bugfix digit.** It moves the most often: after a bug fix, `z` MUST change. `z` bumps follow the owner's request, after the round of testing that validates the fix.
- **Resets:** when `y` goes up by one, `z` becomes `0`; when `x` goes up, `y` becomes `0` (and `z` with it).
- **Ceiling:** every digit may climb as high as `999` — a version like `0.23.43` is perfectly normal under this policy.
- A new app starts at `0.1.0` with its first working feature cut; `0.0.z` is reserved for pre-feature scaffolding drafts and is never a release.

## 1.2 The maturity ladder — alpha, beta, release

- **Alpha:** while `y` is a single digit (`0`–`9`), the app is alpha — early, expect many bugs.
- **Beta:** from `y = 10` onward (two and three digits, up to `999`) while `x` is still `0`, the app is beta — long-running and stabilising, still pre-official. `0.23.43` is a mature beta: 23 feature waves, 43 bugfix rounds, not yet declared official.
- **Release:** `x ≥ 1` — the owner has declared the app official. The declaration is the owner's alone.

The ladder is a READING of the number, not a separate label anyone assigns: nobody tags `1.0.0-beta` or `0.4.2-alpha`; the digits themselves say it.

## 1.3 History — the retired ladder

Before Blueprint 4.3.0 the policy let only `z` climb once an app passed `0.9.0`, which is how the reference app reached `0.9.108` before its owner-declared `1.0.0`. That ladder is retired. Old tags, binaries and changelog sections carrying it read as history; new apps and new bumps follow §1.1/§1.2 from their first release.

## 1.4 One version, everywhere

- Each product has its own app version. The family Blueprint version, the Blank Template/Starter version, the Agent Documentation Package version (`AGENT_PACK_VERSION`, recorded in the pack's `docs/AGENT_PACK_CHANGELOG.md`) and each product's app version are separate identities (§23.7) and MUST NOT be conflated with one another.
- One release of one app has exactly one authoritative version across its source, About screen, metadata, and all artifacts produced for that release. A future platform port uses the same app-version policy; platform names and architectures belong in artifact metadata/filenames, not in a divergent version.
- Keep one authoritative version value. Generate/synchronise source constants, About metadata, package metadata and release manifests from it. Tests MUST fail if they disagree.
- OS, architecture, target triple, build number, compiler, commit and package format belong in build metadata or filenames, not in a different app version.
- Do not silently downgrade an installed version. Compare numeric version components (not lexicographic strings), stage updates, verify the new payload and atomically replace it. Preserve the old working copy if staging fails.

---

# 2. Persistent data, credentials and portability foundation

Persistent user data MUST be outside the app executable, package, portable folder, AppImage mount or macOS `.app` bundle. Replacing or updating an app binary/package MUST NOT remove settings, history, cache, credentials or downloaded user content. Normal Uninstall follows §14.5: remove app-owned configuration/history by default, preserve downloaded/user-created content, and offer the explicit keep-settings option.

## 2.1 Per-user paths

Use the canonical `SakuraSuit/<app-id>` identity and the current platform's native per-user locations. **Linux is the only currently required implementation.**

| Platform status | Config | Durable data | Cache/runtime |
|---|---|---|---|
| Linux — required now | `${XDG_CONFIG_HOME:-~/.config}/SakuraSuit/<app-id>/` | `${XDG_DATA_HOME:-~/.local/share}/SakuraSuit/<app-id>/` | `${XDG_CACHE_HOME:-~/.cache}/SakuraSuit/<app-id>/` |
| Windows — future port reference, not a current requirement | `%APPDATA%\SakuraSuit\<app-id>\` | `%APPDATA%\SakuraSuit\<app-id>\` or a separately documented `%LOCALAPPDATA%` data path | `%LOCALAPPDATA%\SakuraSuit\<app-id>\` |
| macOS — future port reference, not a current requirement | `~/Library/Application Support/SakuraSuit/<app-id>/` | `~/Library/Application Support/SakuraSuit/<app-id>/` | `~/Library/Caches/SakuraSuit/<app-id>/` |

Separate settings, durable records, caches, and temporary runtime data. Never mix the app's own data with downloaded user content unless the owner explicitly declares that directory as the product download destination. Do not create Windows/macOS path code until a port is authorised; keep path resolution behind the shared Rust path service so it can be added later.

## 2.2 Credentials

Use a shared Rust credential-store abstraction. **Implement Linux now** with Secret Service-compatible providers such as GNOME Keyring or KWallet where available. If the secure store is unavailable, fail safely or request explicit opt-in to a documented encrypted fallback; never silently downgrade to plaintext. Keep the interface independent of Secret Service details so a future authorised port can add Windows Credential Manager and macOS Keychain adapters without changing product-domain code. Those adapters are future port work, not current build requirements.

Do not store passwords, API secrets, browser decryption keys or proxy credentials as plaintext in ordinary settings files. Settings store only a credential reference/identifier and non-secret metadata. If a secure store is unavailable, fail safely or ask for explicit opt-in to a documented encrypted fallback; do not silently downgrade to plaintext.

## 2.3 Migration and replacement guarantee

- Read old app formats without modifying the original until a successful migration is ready.
- Write migrated data to a temporary file/database, validate it, then atomically replace.
- Keep a backup or rollback path for destructive schema migrations.
- Updating an EXE/AppImage/`.app` must not change the data path.
- An app must support A → B → A binary replacement without deleting user data. When schema changes are irreversible, maintain a compatible migration or explicit backup/restore route.

---

# §§3–9 — RETIRED IN 4.3.0 (the visual design system)

These sections carried the family's visual design standard: §3 the theme
system, §4 the GUI visual language, §5 the application shell layout, §6
window controls and window chrome, §7 responsive breakpoints, §8 the
appearance-settings home and §9 the shared components, keyboard shortcut
tables and accessibility detail. Blueprint 4.3.0 retires them all: visual
and interaction design is now owned by each product, and the family
standard governs engineering only (see the document map). The historical
text remains available in the 4.2.x revisions of this document.

---

# 10. Default GUI toolkit and toolkit selection gate

## 10.1 Mandatory family toolkit

**Every Sakura desktop GUI MUST use the same GUI stack: Rust + Dioxus Desktop + Dioxus RSX + declarative CSS.** The current inspected baseline is Dioxus Desktop `=0.7.10`; pin the exact Dioxus version in `Cargo.toml` and `Cargo.lock`. Upgrade it only as a deliberate, tested compatibility change, not during unrelated feature work. Rust owns application state, domain logic, persistence, process work, networking, theme resolution, routing, keyboard handling and all interaction decisions. Dioxus RSX owns component composition; CSS is passive presentation only.

This is not merely a recommendation to choose a similar-looking framework. It is a family-level implementation constraint so that all apps share the same rendering behaviour, CSS tokens, component contracts, focus model, popup mechanics, scaling and responsive rules. A different toolkit must not be selected just because the app is new or because an agent prefers it.

Dioxus Desktop uses a system WebView renderer; Rust code remains native. The current required runtime is Linux, where Dioxus Desktop uses a WebKitGTK/GTK-backed WebView path. GTK/WebKitGTK may therefore appear as a **transitive runtime dependency of Dioxus Desktop**. That backend dependency is permitted and is not the same as using GTK to build the application's UI. Test the required WebKitGTK/runtime packages on the declared Linux distribution baseline and do not claim self-contained portability unless the required runtime is bundled or guaranteed. Windows WebView2 and macOS WKWebView are future port considerations, not current acceptance requirements.

## 10.2 Explicitly prohibited application UI toolkits

The following MUST NOT be used to construct any Sakura **GUI** application UI, either directly or as a parallel graphical widget layer beside Dioxus:

- GTK, GTK 3/4, `gtk-rs`, `gtk4`, `libadwaita` and GTK widget/layout APIs.
- Qt, Qt Widgets, Qt Quick, QML, `cxx-qt` and Qt GUI bindings.
- Slint, egui, iced, Tauri frontend stacks or another GUI/widget framework as a replacement or parallel UI layer.

Do not create windows, menus, buttons, forms, settings panels or page content by instantiating these toolkit widgets. Do not split one app between Dioxus and GTK/Qt windows. Native APIs may be used behind a Rust platform adapter for system integration (window chrome, file selection, notifications, credentials, accessibility or OS services) only when they do not become a second application widget toolkit and preserve the common Dioxus shell.

The current owner decision specifically disallows GTK and Qt as application UI toolkits. Only the owner may change that family restriction by explicitly approving a later Blueprint revision. Mentioning GTK/WebKitGTK as Dioxus' Linux WebView backend does not grant permission to import GTK crates or write GTK widgets.

**TUI scope clarification:** this section governs graphical widget toolkits. It does not prohibit the separately mandated Ratatui terminal renderer in §22. Ratatui MUST be used only for terminal rendering; it MUST NOT create a second graphical window or replace the Dioxus GUI.

## 10.3 Linux compatibility and future-port readiness gate

The mandatory compatibility gate applies to the current Linux target. Do not run a three-OS implementation programme merely to satisfy a theoretical support promise.

For every new app or material platform-facing feature, verify on the declared Linux baseline:
1. native Linux compile and launch;
2. Wayland operation, including resize, minimum-size, maximise/restore, move, close, tiling/floating, and compositor behaviour;
3. X11 operation when X11 is declared supported;
4. HiDPI, fractional scaling, fonts, keyboard layout, text input, Persian/RTL, and IME;
5. accessibility and keyboard/pointer interaction;
6. file dialogs, clipboard, drag-and-drop, notifications, and portals where the product uses them;
7. XDG paths, credential store, terminal discovery, desktop integration, and runtime dependencies where applicable;
8. RAM, idle CPU, start-up time, binary/package size, and background processes;
9. licence compatibility and Linux distribution obligations;
10. supported Linux compositors/distributions and known limitations.

Maintain clean platform boundaries so Windows/macOS can be added later. A source-level future-port review MAY check that domain logic does not depend on Linux-only APIs, but a Windows/macOS build, runtime test, installer, or CI job is not required until the owner authorises that port. Never describe an unbuilt or untested future target as supported.

## 10.4 Rust-only implementation rule — mandatory

**Reference-source exception warning:** legacy reference code still contains active `document::eval` JavaScript in a few old keyboard/focus/scroll/highlight paths. This is not an exemption from the family Rust-only rule. Do not copy those snippets into new apps; reproduce their user-visible outcomes with Rust/Dioxus.

Rust is the one and only application programming language for every Sakura application. This requirement applies to the visible GUI, domain logic, persistence, networking, process orchestration, platform integration, keyboard handling, background workers, tests and release/build orchestration.

- Use Rust (prefer the current stable Rust edition approved for the project) for all application logic and all authored executable source.
- Dioxus components, hooks, event handlers and `rsx!` markup are authored in Rust. A Dioxus RSX tree is not permission to add hand-written HTML, JavaScript or TypeScript files.
- Do not author or embed JavaScript/TypeScript. In particular, do not use `document::eval`, injected script strings, generated browser event listeners, or JavaScript snippets inside Rust source as a shortcut for UI behaviour. Use Dioxus events, Rust state, Rust callbacks and supported native window/input APIs.
- Do not use Python, Bash, POSIX shell, PowerShell, batch files, C, C++, or another language for product behaviour, installers or runtime helpers. The single exception for BUILD orchestration is the sanctioned build script defined in §10.4.1.
- Do not generate `.sh`, `.py`, `.js`, `.ts`, `.bat` or `.ps1` task files at runtime. For process execution, use `std::process::Command` or Tokio's Rust `Command` API with the executable and each argument supplied separately. Never interpolate user input into a shell command string.
- Interactive terminal actions must be launched by a Rust platform adapter that opens the selected terminal with a validated executable and argument vector. Do not create a shell wrapper merely to run SSH, key generation or another interactive command. Preserve the terminal's interactive input/output and report launch failures to the owning UI.
- Build orchestration lives in the project's single sanctioned build script (§10.4.1). Cargo configuration, `Cargo.toml`, `Cargo.lock`, CI workflow YAML and documentation are configuration/metadata, not alternate application languages.
- CSS is permitted only as a passive, declarative presentation stylesheet when required by the selected Dioxus WebView renderer. CSS MUST NOT contain application logic, data processing or behaviour. All semantic choices, theme resolution, dynamic state and interactions remain in Rust. Do not use CSS as a substitute for Rust logic.
- Dependencies may internally contain other implementation languages; that does not authorise Sakura-specific application logic in those languages. Prefer pure-Rust dependencies where practical and document unavoidable native runtime dependencies.
- Keep tests, examples, build helpers and generated snippets in Rust. A code review must search for embedded scripts and runtime-generated shell files before delivery.

Rust process example — executable and arguments remain separate; no shell is invoked:

```rust
use std::process::Stdio;
use tokio::process::Command;

pub async fn check_ssh_client() -> anyhow::Result<()> {
    let output = Command::new("ssh")
        .arg("-V")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await?;

    if !output.status.success() {
        anyhow::bail!("OpenSSH client check failed");
    }

    Ok(())
}
```

Interactive terminal example — keep SSH and terminal I/O in Rust, without a generated shell script:

```rust
use std::{ffi::OsString, path::Path, process::{Command, Stdio}};

pub fn start_ssh_terminal(
    app_executable: &Path,
    host: &str,
    username: &str,
    port: Option<u16>,
) -> anyhow::Result<()> {
    validate_ssh_destination(host, username)?;
    let child_args = vec![
        OsString::from("--ssh-terminal"),
        OsString::from(host),
        OsString::from(username),
        OsString::from(port.map_or_else(String::new, |value| value.to_string())),
    ];
    launch_program_in_terminal(
        "SSH session",
        app_executable,
        &child_args,
    )
}

pub fn run_interactive_ssh(
    host: &str,
    username: &str,
    port: Option<u16>,
) -> anyhow::Result<std::process::ExitStatus> {
    validate_ssh_destination(host, username)?;
    let destination = if username.is_empty() {
        host.to_owned()
    } else {
        format!("{username}@{host}")
    };
    let mut command = Command::new("ssh");
    command.arg("-tt").arg("-o").arg("ConnectTimeout=10");
    if let Some(port) = port {
        anyhow::ensure!(port > 0, "SSH port must be between 1 and 65535");
        command.arg("-p").arg(port.to_string());
    }
    Ok(command
        .arg(destination)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()?)
}
```

The example assumes `validate_ssh_destination` and `launch_program_in_terminal` are shared Rust helpers owned by the SSH/platform modules. The terminal adapter must open the selected terminal with the app executable and separate arguments. The private child mode invokes `run_interactive_ssh`; `-tt` explicitly requests a remote pseudo-terminal, and inherited standard streams preserve interactive password prompts, shell input and terminal output. A successful session may write a small non-secret result marker for the parent app to fold into history. Do not write passwords, private keys or authentication tokens into that marker. Display terminal-launch errors in the owning page; never discard them silently.

Rust UI interaction example — behaviour stays in typed Rust state and callbacks:

```rust
#[component]
pub fn RefreshControl(
    on_refresh: EventHandler<()>,
) -> Element {
    rsx! {
        ActionButton {
            label: "Refresh".to_string(),
            onclick: move |_| on_refresh.call(()),
            disabled: false,
            primary: false,
        }
    }
}
```

A project that contains authored JavaScript, TypeScript, Python, Bash/shell, PowerShell, batch, C or C++ behaviour does not pass this gate, even if its primary files use `.rs` — with the single exception of the sanctioned build script below. Remove or replace the alternate-language implementation before calling the project Rust-only.

### 10.4.1 The one sanctioned exception — the project build script (`build.sh`)

Each project carries exactly ONE release build script at its root, and on Linux its name is `build.sh`, which MAY be authored in Bash. This is the single, deliberate exception to the Rust-only rule, and it is scoped as follows:

- The build script may perform BUILD, PACKAGING and RELEASE-PREPARATION work only: toolchain and dependency preflight, test invocation, cargo builds, asset staging, artifact packaging, checksums and delivery placement. It MUST contain no product behaviour and no runtime logic — nothing the shipped application executes lives in it.
- The script must build the COMPLETE product — the launcher, every shipped frontend binary, the shared Core, the assets, runtime files and metadata the release requires — never a partial, demo or placeholder output as the normal release (§14.7).
- Every project pairs `build.sh` with `build.md` at the project root: the complete, line-accurate documentation of that exact script — every command explained, the overall pipeline, and how to maintain and extend it. The two change together in the same delivery; `build.md` never documents a command the script does not run.
- No other non-Rust helper scripts may live beside it. When part of the build needs logic too complex or too safety-critical for the script, that logic is implemented in Rust and merely invoked by the script.
- The Windows/macOS equivalents (PowerShell or the platform's standard scripting tool) become allowed ONLY when the owner approves that platform's port (§0.6); until then they do not exist.
- A new project created from the Sakura Starter (§23) MUST first examine the Starter's build script and extend it only as the product requires — never rewrite a working build system without a documented reason. What is reusable across family projects and what is product-specific is documented in the reference project's `build.md`.

The reference implementation's `build.sh` is the family's working evidence for this contract: its preflights, changelog gate, bounded build inventory, tool shed, packaging modes and self-checks are the observed pattern a new project adapts (never blindly copies — product names, binary names, desktop entries, icons and vendored dependency sets belong to their owning product).

## 10.5 Platform observations (not a substitute for testing)

- Dioxus Desktop is WebView-based; check the current official Dioxus desktop guide and platform dependencies for the exact pinned release.
- Linux distributions may provide GTK/WebKitGTK packages required internally by the Dioxus WebView backend. Verify these runtime dependencies during packaging; they are not application UI libraries and do not authorise GTK imports or widget composition.
- Use Rust platform adapters for native OS integration while keeping all app-owned pages, controls, menus, dialogs and settings inside the shared Dioxus UI.

Never choose a framework solely because code generation appears easier. AI-generated code is a productivity consideration, not a substitute for runtime and resource testing.

## 10.6 Optional Android companion target — explicit opt-in

A Sakura app MAY provide an Android companion build only after explicit owner approval. Android is outside the current Linux desktop target and is not implied by the Linux-first portability policy. It is a separately scoped mobile project, not a requirement for desktop delivery.

- Dioxus 0.7 documents Android mobile support and `.apk` bundling. This makes an Android package technically possible, but it does not prove that every desktop feature or desktop layout transfers unchanged.
- Use Dioxus mobile support and Rust Android targets. The build environment requires the Android SDK, Android NDK, CMake, a compatible Java/JDK installation, Android platform tools and the relevant Rust Android targets. Pin and document the supported NDK/toolchain versions for reproducible builds.
- The Android app MUST use a mobile-first layout: touch targets, navigation, compact screens, system back behaviour, keyboard/IME, orientation and safe-area handling must be designed and tested for phones/tablets. Do not shrink the desktop sidebar/window layout and call it mobile support.
- Reuse Rust domain rules, data models, validation, networking, theme catalogue, localization catalogue and business logic where technically appropriate. Build a mobile presentation layer and Android platform adapters for permissions, storage, notifications, lifecycle and background work.
- Re-evaluate every desktop capability against Android's sandbox, permission model, background-execution limits and available APIs. A desktop feature may need a mobile-native alternative, an explicit permission flow or an approved unavailable state. Never claim full feature parity merely because the app compiles to an APK.
- Do not assume that desktop paths, desktop shortcuts, OS credential stores, shell access, arbitrary process execution, terminal launching or service management exist on Android. Replace them with secure Android-native flows where possible.
- Android releases MUST be signed with a release key and tested on both a physical device and an emulator. Keep signing secrets outside source control and CI logs.
- The current Dioxus 0.7 bundling guide explicitly lists `.apk` for Android. It does not establish a built-in `.aab` output in this profile. Do not promise Google Play App Bundle delivery until the selected Dioxus/tooling version and release pipeline have been verified to produce and sign the required format.
- Mobile builds are reported separately from Linux desktop release status. A mobile build is never counted as evidence of desktop support, or vice versa.

For a Dioxus project, the official 0.7 guide demonstrates Android development with `dx serve --android`; bundling uses `dx bundle` with the Android target/package configuration supported by the pinned CLI. Confirm the exact CLI flags against the pinned version before putting them into project automation.

---

# 11. Linux desktop integration

Linux GUI apps MUST prioritise Wayland. X11 support SHOULD be provided when the selected toolkit and tested packaging support it reliably. Do not make X11 mandatory if the app cannot support it safely; declare the exact limitation.

- Use standard XDG application IDs, desktop entries, icons, user directories and desktop portals where appropriate.
- Use native toolkit/compositor APIs for window move/resize and file access; do not hard-code compositor internals into the product core.
- Do not require a specific Desktop Environment or Window Manager. Do not require runtime DE detection for custom window-control visibility.
- systemd is the default service/init integration when a Linux feature genuinely requires a service and systemd is present. Check availability; do not assume all Linux systems use systemd. If absent, disable that service integration or use a supported adapter without making the app fail.
- Prefer common platform defaults used by mainstream Linux distributions, but detect capability rather than assuming it.
- Do not elevate the whole GUI app to root. Request privileges only for a narrowly scoped operation and only when required.

## 11.1 Shared native-platform adapter architecture — mandatory

Implement one stable Rust-facing contract for each OS-facing capability the product actually needs. Implement the Linux adapter now; the contract must be portable enough for a future adapter, but do not create speculative empty adapters. At minimum, define adapters when a product needs them for:

- `TerminalLauncher` — open an interactive terminal and run a validated executable with a separate argument vector;
- `AppIntegration` — install/integrate the app into the current user's application launcher;
- `ShortcutManager` — create, inspect and remove the platform's desktop/menu launcher;
- `AppUninstaller` — remove only the application-owned installation artifacts;
- `ShellIntegration` — open a folder, URL, file or native settings page through the OS;
- `NotificationService`, `CredentialStore`, `FileDialog` and `Clipboard` where the product uses them.

The shared Rust feature calls the adapter contract. The adapter reports capabilities, result, error and cleanup ownership. UI pages must not create platform files or invoke native APIs directly. Avoid a central module full of unrelated `cfg(target_os)` branches; keep each adapter cohesive and testable.

## 11.2 Linux interactive terminal — mandatory when terminal access is a feature

The current user-facing intent is to open an interactive Linux terminal for an operation. Use a Rust platform adapter that discovers or uses the configured/default terminal emulator for the active desktop session. Support common launch profiles without assuming one terminal or desktop environment. Allow the user to select a terminal executable/profile when automatic discovery is ambiguous.

- The adapter accepts a validated executable plus `Vec<OsString>`/argument values, never a pre-concatenated shell command.
- Terminal-specific flags belong inside the Linux platform adapter. The feature module supplies a typed command request, working directory, and environment allowlist.
- SSH and other interactive operations must retain a real TTY/PTY, inherited or correctly bridged stdin/stdout/stderr, proper signal handling, and exit status. Use the SSH client's interactive/TTY options when the remote workflow requires them.
- Do not put passwords, private keys, or tokens in command-line arguments, generated scripts, environment dumps, or logs. Prefer the Linux credential service or SSH agent.
- If no supported terminal is found, return an actionable UI error and offer a user-configuration fallback; never silently open an empty terminal window.
- The fact that Bash or another shell is launched as an interactive user terminal does not authorise writing application logic or installer scripts in that language. All Sakura orchestration remains Rust.
- Windows Terminal/PowerShell and macOS Terminal support are future port work. Do not implement or test them for the current Linux release.

### 11.2.1 Rust-owned privileged/long-running terminal tasks — mandatory

A terminal task is a Rust application workflow that happens to require an interactive terminal; it is not a generated shell script.

- Every privileged action that needs a password prompt (for example, enabling a Linux service at boot) MUST be launched through the same native `TerminalLauncher` contract as interactive SSH.
- The terminal MUST run the application's own Rust executable in a dedicated, private child mode (for example `--task <typed-task-id> ...`). Dispatch this mode before GUI initialisation so no second GUI window is opened.
- The feature module validates the task and creates a typed execution plan: executable, individual arguments, working directory, approved environment and expected result. Never create a shell command string by joining/quoting arguments.
- The Rust child invokes the required program using `std::process::Command` with each argument passed separately. It MUST inherit or correctly bridge stdin, stdout and stderr so terminal password prompts, progress and error messages are visible and interactive.
- The child MUST print a clear task title, the operation being performed, actionable failure details and a final success/failure result. Do not open a terminal that only blinks, remains empty or immediately disappears after a hidden failure.
- The child writes a small, non-secret completion record to an app-owned runtime path. The record contains only a task ID/action ID, target identity and exit code/status; it MUST NOT contain passwords, tokens or private keys. Use atomic writing where a partial marker could confuse the parent.
- The GUI removes any stale completion record before launching the child, then waits for the matching task ID/result (with a bounded timeout) before refreshing the displayed state. Do not refresh after an arbitrary fixed delay that may expire while the child is still waiting for sudo authentication.
- A launcher failure is shown in the originating page immediately. A child failure is shown in the terminal and reflected in the originating page after the completion marker arrives. Timeout is a distinct state from command failure.
- Validate service-manager names, unit identifiers, action IDs and file paths at both the GUI boundary and the child-process boundary. Use an allowlisted mapping from typed action IDs to executable/argument plans.
- Never run the entire GUI as root/Administrator. Elevate only the one required operation through the platform's native privilege mechanism.
- A future Windows/macOS port must add an independently validated terminal adapter. Do not reuse Linux terminal flags or launch assumptions on another OS.
- Tests MUST cover typed plan generation, argument separation, invalid target rejection, inherited terminal streams, completion marker matching, stale-marker removal, child failure and parent timeout handling.

### 11.2.2 SSH connection and port diagnostics — mandatory when SSH is provided

- Treat host, username and remote SSH port as independent connection fields. The remote port is the port on which the destination's SSH daemon listens; it is not the local machine's SSH port and it is not the application's proxy port.
- A connection-refused response means the TCP connection to the selected destination/port was actively rejected or no process is listening there. It is not an authentication failure. A timeout is a different network/reachability result; host-key mismatch and authentication failure are separate categories too.
- Do not silently replace a user-selected port or automatically try unrelated ports. Show the actual attempted host and port, then suggest checking the remote daemon's listener and firewall/network route.
- When Termux OpenSSH is a documented target, show a contextual hint that its usual non-root listening port is `8022`; verify the actual `sshd` listener before connecting. Do not suggest `2080` as an SSH default merely because it is a proxy-port default in another screen.
- For a Termux target, the support guidance SHOULD show how to verify the listener using `ss -ltn` and how to start the daemon with `sshd`. The UI must not imply that enabling the desktop computer's `sshd.service` starts the SSH server on the Android phone.
- Preserve OpenSSH's normal known-host verification, authentication methods, identity files and agent. Never disable host-key checking automatically to make a connection succeed.

## 11.3 Linux capability and future-port register

Maintain a platform capability register in `ARCHITECTURE.md`. It records what is actually implemented today and prevents accidental claims of unsupported operating systems. It is not a requirement to implement Windows/macOS now.

| Capability | Linux implementation/status | Portability boundary / future work |
|---|---|---|
| Open interactive terminal | Configured/default Linux terminal adapter; tested on declared desktop sessions | Separate native terminal adapters only after an authorised port |
| Application launcher | XDG `.desktop` entry and installed icon resources where integration is supported | Native shortcut/integration implementation is future port work |
| Credential storage | Secret Service-compatible Linux adapter and safe unavailable-store behaviour | Windows/macOS credential adapters are future port work |
| Paths | XDG config/data/cache/runtime resolution | Future platform path resolution stays behind the path service |
| Notifications / file dialogs / clipboard | Linux-native or toolkit-supported APIs as used by the product | Add target-native implementations only when a port is authorised |
| Window controls / system appearance | Linux backend/compositor-aware behaviour | Native decoration and appearance adapters are future port work |

For each Linux capability record `implemented`, `limited-with-reason`, `not-used`, or `not-tested`, plus test evidence. For Windows/macOS, use `not-implemented` or `planned` until the owner approves a port. Never infer support from portable Rust source alone.

---

# 12. — RETIRED IN 4.3.0 (motion and optional audio)

The former motion/audio section standardised the family animation
baseline and optional sound behaviour. Motion and sound design is
product-owned now; the resource rules that bound any such effects live in
§16.2 (nothing may cost measurable CPU/RAM for decoration, effects pause
when hidden, Reduced Motion honoured). Historical text: the 4.2.x
revisions.

---

# 13. GUI settings, data and security

- Settings have one canonical settings screen and one category owner.
- Every setting declares exactly one scope — `shared`, `gui_only` or `tui_only` (§21.6). Settings that belong to the product's capabilities or shared identity are `shared`; only genuine appearance/renderer settings may be `gui_only`/`tui_only`.
- Appearance is the only category for visual settings.
- Product-specific categories contain only settings that belong to that feature.
- Validate values on load and save; apply safe defaults to missing/invalid values.
- Save atomically, use schema versions, and preserve unknown forward-compatible keys where safe.
- Secrets go to the OS credential store, not TOML/JSON/plaintext config.
- Keep logs bounded and redact credentials, tokens, sensitive URLs and local secrets.
- User data directories are mode/ACL protected where supported.
- Destructive operations require explicit confirmation and a safe default.

---

# 14. Portable GUI packaging, installation, integration and uninstallation

Every Sakura product MUST provide the combined directly launchable Linux AppImage containing both GUI and TUI, plus a Linux per-user installation/integration path with a matching safe uninstall path. These are the current release obligations. Windows/macOS packaging is future port work and is not required until explicitly approved. “Portable”, “integrated/installed” and “uninstalled” are distinct states and MUST be represented accurately in the UI.

## 14.1 Required desktop artifacts

| Platform status | Required portable/distribution artifact | Standard user installation/integration experience |
|---|---|---|
| Linux — required now | Exactly one primary executable combined `.AppImage` containing the launcher, GUI, TUI, bootstrap Requirements screen and all bundleable app-owned runtime/assets. Optional developer artifacts do not replace this release artifact. | About always offers Install to one of `~/AppImages`, `~/Apps` or `~/AppImage`; optional `Add to desktop` and `Make a desktop entry` actions are separate checkboxes. No root required. |
| Windows — future port only | Portable `.exe` or complete portable folder/ZIP when authorised. | Per-user Programs directory, Start Menu shortcut, optional Desktop shortcut, and per-user uninstall registration; not current release work. |
| macOS — future port only | Native `.app` bundle inside a `.dmg` (and optionally `.zip`) when authorised. | DMG drag-to-Applications and LaunchServices integration; not current release work. |

The combined AppImage is the one required portable/distribution artifact and contains both frontends. A package format is a delivery container, not proof that installation/integration happened. An AppImage is intrinsically portable; copying it to a selected home folder and creating launchers is optional per-user integration, not a system package installation. Windows/macOS descriptions in this section are retained only as future-port design notes.

## 14.2 Linux per-user Install and desktop integration

- The About Install dialog MUST offer exactly these home-folder destinations as the family baseline: `~/AppImages`, `~/Apps` and `~/AppImage`. Use one directory radio group and install the application payload into the selected directory. Do not silently substitute `~/Applications`, `/usr`, `/opt` or another path. The initial choice MAY default to `~/AppImages`; remember the user's last selected destination.
- Install is the application copy/integration action, not merely the creation of a launcher. For the required AppImage launch source, copy the combined AppImage itself; it already includes both frontends and the launcher. Do not split or repackage one frontend during Install. Optional developer-only artifacts are not normal install sources. If the current source is package-manager-owned or cannot safely be copied, report that and do not claim the app was installed by copying it.
- Copy atomically into the selected destination. Never truncate or overwrite the currently executing file. Use a temporary sibling file/directory, verify the payload (size/hash/version and required assets) and executable permissions, then rename atomically. Resolve collisions safely; never replace an unrelated file without an explicit confirmation.
- The dialog offers two independent optional actions in this exact order: `Add to desktop`, then `Make a desktop entry`.
- `Add to desktop` creates a `.desktop` launcher in the user's actual XDG Desktop directory (`XDG_DESKTOP_DIR`, falling back to `~/Desktop` only when appropriate). Set executable/trust metadata as supported by the desktop environment and report when desktop launchers are unavailable.
- `Make a desktop entry` creates the application-menu launcher at `${XDG_DATA_HOME:-~/.local/share}/applications/<desktop-id>.desktop` and the app's icon at the corresponding XDG icon-theme path. This is separate from a Desktop shortcut. Checking one MUST NOT silently enable or create the other.
- Both launcher types use validated canonical app metadata and point to the installed copy when one exists. Escape paths/arguments according to the Desktop Entry specification; never interpolate untrusted content.
- Verify the installed copy and every selected integration action before reporting success. If the copy succeeds but one optional launcher fails, report partial success precisely and provide a repair route; do not present a total success message.
- Refresh desktop/icon caches only through supported Rust process APIs and only when the relevant utility exists. Cache-refresh failure must not falsely invalidate a verified copy; it must be reported as an integration limitation.
- On uninstall, remove only the exact app-owned payload, `.desktop` files and icon files recorded by the app's installation manifest. Never delete a shared icon/theme directory or follow an arbitrary symlink outside the owned paths.

## 14.3 Future port reference — Windows installation and integration (not current scope)

- Default per-user install root: `%LOCALAPPDATA%\\Programs\\SakuraSuit\\<app-id>\\`. Allow a user-selected destination when practical. Do not require elevation or write to `Program Files` by default.
- Install the complete executable and any required adjacent runtime/assets atomically. Verify the copied binary and its version before switching the active installation.
- Create a Start Menu `.lnk` under the current user's Programs folder. Offer an optional Desktop `.lnk`; do not create it without the user's choice.
- Register an HKCU uninstall record containing canonical display name, version, publisher, install location and an uninstall command that invokes the Rust application/uninstaller mode. Do not write machine-wide HKLM keys without an explicit privileged installer.
- Use Windows Shell Link/COM APIs from Rust for `.lnk` creation and removal. Do not generate PowerShell or batch scripts to create shortcuts or uninstall the app.
- If the app is running during uninstall, use a small Rust-owned helper/update mode or a safe deferred-delete mechanism so the executable is not deleted while its process is still active. The helper must be part of the signed/verified app payload.
- Remove only the exact owned install directory contents, shortcuts, icon assets and the app's own HKCU uninstall record. Never remove sibling Sakura apps or user data.

## 14.4 Future port reference — macOS DMG installation and integration (not current scope)

- Build a genuine native `.app` bundle with a stable bundle identifier, icon, metadata, architecture declaration and all required non-system runtime assets.
- The DMG SHOULD contain the `.app` and an Applications-folder alias/link so the user can drag the app to `/Applications`. Support a per-user `~/Applications` destination when the user does not have permission to write to `/Applications`.
- Do not claim that opening/mounting a DMG alone installs the app. Installation is complete only after the `.app` is copied to the chosen Applications directory and the copy is verified.
- Register or refresh the app with LaunchServices using native macOS APIs when necessary. Do not use generated shell/AppleScript installers.
- Offer an optional Desktop Finder alias or app-bundle symlink only when the user requests a Desktop shortcut; macOS does not require a Desktop icon for ordinary app installation.
- Uninstall removes the selected `.app` bundle by moving it to Trash using native macOS APIs, after coordinating application shutdown. Preserve user data by default. Never delete unrelated files or shared system components.
- Respect code signing, hardened runtime and notarisation requirements for the declared distribution channel. Do not bypass Gatekeeper or instruct users to disable platform security.

## 14.5 Shared Install/Uninstall UX and safety

Every Sakura product MUST expose one coherent Install/Uninstall flow from the mandatory About action row in both GUI and TUI. Do not create a second competing Settings category.

- The UI must distinguish `Portable`, `Not integrated`, `Installed`, `Update available`, `Uninstalling`, `Uninstalled` and `Unavailable` states as applicable.
- Show the detected source path, selected destination path and exactly which executable/launcher/icon/cache targets will be created or removed. Show useful size information when available.
- Install follows §14.2: choose one of `~/AppImages`, `~/Apps` or `~/AppImage`; offer `Add to desktop` and `Make a desktop entry` as separate options, in that order.
- `Add to desktop` means the XDG Desktop-directory shortcut. `Make a desktop entry` means the `.desktop` application-menu entry under XDG `applications`. Never call both simply “shortcut” in the UI or make them implicit side effects of one another.
- Uninstall MUST remove the installed app payload, app-owned application-menu entry, Desktop shortcut, icon file, app-specific XDG config/data/cache directories, settings/history records, app-scoped credentials, runtime/temp files and other verified artifacts the app generated. These are part of normal uninstall, not a hidden separate cleanup task.
- Preserve downloaded media/files, user-authored content and files in user-selected external destinations. Never treat the output/download directory as disposable app data. Offer an explicit, unchecked-by-default `Keep settings and history for reinstall` option; show the exact retained paths and app-scoped records when selected.
- A package-manager-owned installation is removed through the owning package manager, not by manually deleting package-owned files.
- Maintain a small Rust-readable installation manifest with canonical app ID, version, exact owned paths, hashes where appropriate, shortcut IDs, selected home destination and installation mode. Validate every path against the expected app-owned root before deleting it. Do not trust paths supplied by an edited manifest without validation.
- Installation/update must be atomic or rollback-capable. A failed copy, launcher creation, registration or verification must not leave a half-installed app reported as successful.
- If the app is running from the executable it is being asked to remove, coordinate shutdown or defer only the exact validated executable deletion until the process exits. Never claim complete removal while the running payload remains.
- Installation/uninstallation MUST NOT require a network connection unless the selected package explicitly requires downloading a missing runtime; explain and verify any such requirement before proceeding.
- Use platform-native APIs from Rust. No installer shell scripts, PowerShell scripts, batch files, AppleScript files or Python helpers are allowed.

## 14.6 Runtime dependency and portability guarantees

- Package all non-system runtime dependencies required by the chosen toolkit. If a system WebView/runtime is required (for example Dioxus Desktop), prove it is present in the stated OS baseline or provide an approved, reliable runtime distribution path. Do not call an artifact self-contained when it is not.
- User data never lives in the package or beside the executable by default.
- Replacing portable App A with App B and later restoring App A MUST preserve user data.
- App removal follows §14.5. The normal Uninstall removes app-owned configuration, history and generated state by default, unless the user selects `Keep settings and history for reinstall`; downloaded media/files and user-created content remain preserved. Binary replacement/update never removes those records.
- Use platform signing/notarisation where required by the selected distribution channel.
- Build the current Linux artifact on a supported Linux runner. During an explicitly authorised future port, build Windows/macOS artifacts on suitable native runners where the bundler requires it; do not claim that one host can reliably produce all operating-system artifacts unless verified.

## 14.7 One-command release orchestration

One documented command — the project's sanctioned `build.sh` (§10.4.1) — orchestrates the declared Linux build targets from the same source revision and authoritative app SemVer. Add Windows/macOS jobs only when those ports are explicitly authorised.

- The build produces the COMPLETE product: launcher, GUI, TUI, shared assets and metadata. Single-frontend variants may exist as developer diagnostics, but MUST NOT replace or be presented as the normal release.
- Every change to `build.sh` lands with its `build.md` update in the same delivery (§10.4.1).
- It may use native CI runners for OS-specific SDKs, signing and packaging.
- Output goes to one predictable `dist/<app-version>/linux/<architecture>/` tree for the declared Linux build targets.
- Every declared Linux target/artifact is reported as built, skipped with a reason, or failed.
- A required failed Linux artifact means the Linux release is not successful.
- Verify embedded version, architecture, bundle contents and launchability. Produce checksums and a release manifest.

---

# 15. Build cache and developer workflow

- Cargo Home (`~/.cargo` or platform equivalent) is the shared default registry/source/Git dependency cache for all Rust projects on that machine; do not create a separate download cache for every Sakura app.
- Keep `Cargo.lock` for applications and preserve it across routine source updates.
- Keep build output outside the project source directory so replacing a ZIP/source tree does not erase it.
- A machine-wide `CARGO_TARGET_DIR` MAY be used when the owner wants shared build artifacts. Keep OS, target triple, profile and toolchain outputs separated; verify that binary names/workspace outputs cannot collide. Do not blindly run `cargo clean` against a shared target directory.
- A cross-project compiler cache such as `sccache` MAY be used where appropriate. Cache invalidation must be based on the toolchain, target and dependency fingerprints.
- Build scripts MUST NOT delete global Cargo caches or force redownloads during routine bug fixes.
- Separate debug and release profiles; do not use debug artifacts as release acceptance evidence.
- The build script keeps the project folder clean: downloaded crates, compilation artifacts and fetched build tools live in one reusable dev inventory OUTSIDE the source tree, and staging directories are wiped before use and cleaned on every exit path (the reference project's inventory pattern is the observed evidence).
- A shared build inventory prunes its own stale generations (version / toolchain / lockfile changes) instead of growing unbounded; it also reports its disk budget after every build and never deletes global caches during routine fixes.

---

# 16. Architecture and performance requirements

## 16.1 Architecture boundaries

Keep clear modules for:
- app identity/version and configuration;
- canonical Sakura theme catalogue and token resolver;
- GUI component library and layout primitives;
- page composition and navigation;
- shortcut registry and focus/input routing;
- domain features/use cases;
- background workers/process adapters;
- persistence and schema migrations;
- credentials/platform integration;
- window and OS integration;
- logging/diagnostics;
- packaging/release orchestration.

UI state is not the domain database. The UI must be a projection of explicit app state, not the owner of long-lived business rules.

## 16.2 Performance

- No blocking file, network, process or database operation on the UI thread.
- Idle apps should approach zero CPU use aside from explicitly requested background work.
- Bound threads, tasks, queues, memory buffers, caches, logs and animation effects.
- Do not poll rapidly when an event, notification or reasonable interval is sufficient.
- Render only changed state where the toolkit benefits; avoid rebuilding large subtrees on unrelated updates.
- Lazy-load expensive pages/data when practical.
- Avoid unnecessary shadows, blur, backdrop filters, large image assets, WebView-heavy effects and continuous gradients.
- Profile the release build on the weakest supported hardware, not just a developer workstation.
- Resource efficiency takes priority over decorative effects; simplify effects before reducing core functionality.

## 16.3 Resource budget

Each app declares target budgets for idle/active RAM, idle/active CPU, startup time, package size, worker count and background activity. Measure them on the declared Linux baseline and representative Linux Wayland/X11 sessions. Add Windows/macOS measurements only after an authorised port. No universal number is imposed across every product; a lightweight utility must declare a tighter budget than a media-heavy dashboard.

---

# 17. — RETIRED IN 4.3.0 (GUI visual acceptance)

The former GUI testing chapter was a visual-fidelity acceptance checklist
(themes, window controls, sidebar anatomy, motion, screenshots). Visual
acceptance is defined per product now; release acceptance runs through the
engineering batteries of §24 and the honest reporting rules of §18.3.
Historical text: the 4.2.x revisions.

---

# 18. Workflow for AI agents and developers

## 18.1 Before implementation

1. Read in the mandatory order of `DOCUMENT_MAP.md`: `AGENTS.md`, the project's `docs/SESSION_STATE.md`, the current Blueprint, the central companion documents (`theming_system.md`, `shortcut.md`), then the product request, the source code and prior feature/compatibility contracts. When a base project (the Sakura Starter) is supplied, perform the full §23.2 inspection before ANY edit.
2. Inspect the canonical App A engineering reference (Core services, platform adapters, event/job model, tests) before changing shared infrastructure.
3. Inspect the app being changed: its crate tree, module ownership, public APIs, settings schema, persistence and tests.
4. Inventory existing features, settings, data formats, shortcuts and install paths.
5. Confirm the app's actual requirements and resource budget.
6. Use the mandatory Rust + Dioxus Desktop + RSX + CSS stack. Do not choose GTK, Qt or another GUI toolkit.
7. Define module ownership, the shared component/service APIs, one canonical settings location per concern and the responsive behaviour contract.
8. Confirm that the project uses Rust as its only authored application programming language; reject embedded scripts and generated shell-task files.
9. Define the single source of truth for settings, localization, shortcuts and every shared capability.
10. Treat the App B anti-pattern catalogue as a regression checklist; do not reproduce recorded implementation mistakes.
11. Before changing shared infrastructure, compare against the existing owner implementation and its tests; never implement from memory or a screenshot alone.

## 18.2 Adding or changing a feature
1. Find the owning module/component/service before adding new code.
2. Extend the canonical implementation rather than creating a duplicate.
3. Keep feature logic local and communicate through a small typed API/event contract.
4. Update the affected page without duplicating the same setting/action in another location.
5. Add unit, contract, integration and affected-consumer regression tests.
6. Verify resource impact, accessibility, data migration and responsive behaviour.
7. Update `ARCHITECTURE.md` with the Linux capability register, platform boundaries, test evidence, and explicit future-port status for Windows/macOS.
8. Update changelog and app version according to SemVer when warranted.

## 18.3 Before delivery
- Run format, lint, type-check and test suites.
- Build on a native Linux runner for the current release.
- Test Linux portable launch, install/integration, launcher creation, repair, uninstall and user-data preservation on the declared Linux baseline and supported Wayland/X11 sessions.
- Do not build or test Windows/macOS as a release gate until the owner explicitly authorises those ports.
- Verify the declared responsive behaviour and window/terminal sizes.
- Verify window-manager compatibility and data persistence.
- Report passed, failed, skipped and untested items honestly. Never claim a compile, runtime or platform test that was not run.

---

# 19. Isolated test-version policy

A test build is an isolated experiment, not a canonical release or automatic prerelease.

- Create it only when the owner requests a test copy.
- Use `sakura_<app>_test_version.<N>` with monotonically increasing positive N and a `TEST_VERSION.md` manifest.
- Keep test source/worktree, build output, settings, data, logs, package, credentials and runtime directories isolated.
- Do not overwrite canonical binaries, packages, version files, changelogs or user data.
- Mark test-only source changes using the language's comment syntax and record the test ID/base version.
- Promote only with explicit owner approval; port the minimum approved changes into the current canonical source and replace test markers with provenance markers.

---

# 20. Version history and delivery checklist

| Version | Date | Changes |
|---|---|---|
| 4.7.0 | 2026-12-11 | The owner's release-repository direction (the field report: «به صورت دیفالت اپ های ساکورا باید این ادرس گیتهاب رو برای اپدیت چک کنن تمام اپ های ساکورا که من قراره بسازم توی این ریپوی گیتهابه ولی میتونه کاربر درخواست بده یه ریپوی دیگه در نظر گرفته بشه»): §23.12 is re-cut — the release-source DEFAULT is the family's ONE shared release repository `cherryCTL/SakuraSmollApps` (`https://github.com/cherryCTL/SakuraSmollApps`), where every product the owner builds is released; a different repository is an owner-granted exception assigned when the requesting user asks for their own (the single seam: the constant + the README identity-seam row, never an agent's own initiative). Because the default repository is shared, the check protocol changes with it: the check asks the repository's release LIST (newest first, one bounded page; drafts and prereleases never candidates) and walks it — a release belongs to the product only when an asset carries its AppID (§23.10), sibling releases are skipped without error, the newest of ours decides, the asset picker stays ours-only (architecture-matching first), every release MUST carry at least one own-AppID AppImage asset, product-scoped tags (`netscope-v0.9.82`) are recommended and both tag forms parse, `NoReleases` stays the honest empty answer and `None` the off switch — replacing 4.6.0's one-product-one-repository rule (`<owner>/Sakura<Product>`, `releases/latest`). |
| 4.6.0 | 2026-12-11 | The Starter-0.3.0 revision (the owner’s field report: «سیستم اپدیت اپ و پاپ اپ اپدیت اپ و چک کردن گیتهاب… دوپلیکیت هایی که دیگه نیاز نیست توی پوشه ی agent رو پاک کن»): (1) §23.12 — the release source law: every Sakura product checks and releases in its OWN GitHub repository (`<owner>/Sakura<Product>`, `releases/latest`), because that endpoint answers for a whole repository; the update asset picker accepts only the product’s own assets (the file name carries the AppID — a sibling product’s AppImage is never a candidate), a repository without releases answers `NoReleases` honestly, and `None` remains the explicit off switch; (2) §23.11 — the pack carries EXACTLY ONE Blueprint file: the active revision replaces its predecessor in place, historical revisions never ride along (their content stays in this §20 table) — closing the duplicate-blueprint accumulation (4.3.0/4.4.0/4.5.0 shipped side by side in 1.2.0). |
| 4.5.0 | 2026-12-11 | The Starter-0.2.0 revision (the owner’s field reports): (1) §23.9 — the Showcase protocol: the Starter’s first tab in both frontends is a live one-sample-per-element reference (island + title bar, button, toggle, slider, input, dropdown, stepper, dialog, progress); a product READS it, DELETES it and puts its own home in the first tab — the showcase never ships in a product; (2) §23.10 — the AppID law: every system identity slot (desktop entry, icon, window class, binaries, PATH command, config/data/cache folder key) derives from the product name’s second word through single-sourced Core constants pinned by a coherence contract test, so side-by-side Sakura installs can never collide (the two-app launcher incident); dead launchers self-heal on the next AppImage run; (3) §23.11 — the agent-folder law: every agent-facing document lives in `agent/` (rules, architecture and platform instances, the session ledger, the pack documents); the root keeps only README/CHANGELOG and the build pair, with at most a pointer AGENTS.md; (4) §23.4 — the baseline list gains the Showcase. |
| 4.4.0 | 2026-12-06 | The Starter-ready revision (the owner's Agent Pack direction): (1) §10.4.1 — the project build script (`build.sh`) becomes the single sanctioned Bash exception, paired with mandatory `build.md` documentation, full-output requirement and platform equivalents only after an approved port (the 4.3.0 text banned Bash for build orchestration while the family actually shipped a Bash `build.sh`); (2) §13/§21.6 — the settings scope contract `shared` / `gui_only` / `tui_only`, replacing the ambiguous "TUI never omits a GUI setting" phrasing and resolving the §22.9 v0.9.6 contradiction in §24.2; (3) §22.12 — the TUI's default language is English; additional terminal languages ship only as an explicit owner-approved project, with the Sakura Starter's owner-approved bilingual catalogue recorded as the approved exception; (4) §23 — the Blank Application Template is named the Sakura Starter, the official development base: the seven-step on-boarding inspection, common-capability ownership, frontend-preservation rules, and the Starter's build-system/shortcut-reuse duties; (5) the theme catalogue and resolver formulas move to the companion authority `theming_system.md`, and the family shortcut reference is reserved in `shortcut.md` (§§0.1, 21.4, 22.4, 22.7 now point there); (6) §1 — the policy is named the Sakura Versioning Policy and the Agent Pack version (`AGENT_PACK_VERSION`) is registered as a separate identity. |
| 4.3.0 | 2026-12-05 | The engineering-only re-cut (the owner's direction): (1) the version policy (§1) is replaced — `x` is the owner-declared official-release digit, `y` the feature digit (alpha while single-digit 0–9, beta from 10), `z` the bugfix digit that moves most; `y+1` resets `z`, `x+1` resets `y`; every digit may reach 999 (the retired ladder let only `z` climb past 0.9.0, which is how the reference app reached 0.9.108 before its owner-declared 1.0.0); (2) every visual/product-design section is retired — §§3–9, §12, §17 — so visual and interaction design is product-owned and the Blueprint standardises engineering only: code organisation, the Core/frontend separation, the swappable-frontend rationale (a dead toolkit is replaced by a new frontend written against the same Core API), platform adapters, packaging, testing and release discipline; (3) §22.3 is re-cut as shared terminal rendering primitives, §22.17 trimmed to its engineering rules, the product-specific TUI Configs page (§22.18) removed, and reference-app product names generalised out of the normative text per §0.E.8. |
| 4.2.3 | 2026-11-14 | NetScope implementation-owner revision (bug round): the Kitty About icon transmits with `a=t` (transmit-only) and places with a fixed `p=1` placement id — the old `a=T` "transmit and display" flashed an unscaled image at the cursor over the text and stacked placements; the F1 interface switch restarts a GUI destination directly into the GUI binary (the launcher's first-run wizard hijacked post-upgrade switches) and a TUI destination through the launcher; the persisted setup record no longer pins the app version (a version bump alone no longer re-opens the first-run wizard — only a genuinely new mandatory requirement does); a failed GUI switch surfaces its explanation on every page (status toast), not only on About; the GUI window is created hidden and revealed after the first themed frame, removing the white startup flash. |
| 4.2.2 | 2026-11-14 | NetScope implementation-owner revision: the TUI shortcut footer becomes a permanent two-part area on EVERY screen — the shared navigation map (`CTRL + 1 dashboard · 2 mirrors · …`, modifier joined to the first chord with `+`) above each screen's own contextual row, both in one uniform muted gray; informational status echoes (theme name, language code, refresh interval, privacy notices) are removed from the footer, which is shortcuts-only except for a short-lived blocked-switch error; Settings validation errors moved in-Island; the About identity block places the Kitty program icon at the Island's top-left with the brand beside it and the facts below. |
| 4.2.1 | 2026-11-13 | NetScope implementation-owner revision: automatic first-run Install/Setup is GUI-only while TUI starts directly; F1 persists the destination as the new default and rolls back on failed handoff; About frontend switching now persists the destination default and opens its Dashboard. |
| 4.2.0 | 2026-11-10 | Reassigned global F1 from Shortcuts to immediate GUI↔TUI switching; made Settings → General → Default Interface persist the selected frontend and immediately switch using a transactional handoff; retained About Switch Interface as session-only without changing the saved default; unified F1, Settings and About through one SwitchFrontend service with explicit persistence intent; specified desktop-launched TUI windows must use Sakura OS identity/icon in Dock/taskbar/window switcher, first attempting per-window identity support in the system terminal and otherwise using an optional minimal Sakura terminal host; added Wayland/X11, icon, PTY, clipboard, lifecycle and low-idle-resource acceptance tests; kept Shortcuts accessible through About and Find. |
| 4.1.0 | 2026-11-10 | Clarified that GUI and TUI are equal, 1:1-capability frontends of one application and must ship together in one combined AppImage; made every page, panel, setting, action, data/state, Find category and keyboard binding identical in meaning and availability; added the About Switch to TUI/Switch to GUI action and safe state-preserving frontend handoff; standardised cross-frontend shortcuts including Ctrl+1…Ctrl+9, Ctrl+F, Ctrl+C/V, Ctrl+Q, Ctrl+0 and F1, with q as the TUI quick-quit alias; replaced renderer-specific theme shortcuts with the same shared chords; required the full GUI settings schema to remain accessible from TUI; made the TUI visual language explicitly the Sakura NetScope framed-Island/Hints/responsive design system; added a Rust first-run Requirements screen with Shared/GUI/TUI dependency gates, GUI/TUI default selection, rescan and safe dependency-install guidance; strengthened parity and AppImage acceptance tests. |
| 4.0.0 | 2026-11-10 | Replaced the GUI-only profile boundary with one authoritative Multi-Frontend Family Blueprint; made one shared Rust Core and separate Dioxus GUI/Ratatui TUI frontends mandatory for interactive Sakura products; standardised the Core contracts, event/job model, frontend parity, launcher modes, combined portable release and IPC boundaries; documented the Sakura Terminal visual profile using the supplied terminal source as design evidence only; added the official Blank Project and explicit with-Blank/without-Blank creation workflows, including preservation rules that prevent AI from recreating or duplicating an existing scaffold; added multi-frontend, TUI, template and release acceptance tests. |
| 3.2.0 | 2026-11-09 | Standardised the About utility row as Install → Uninstall → Shortcuts → Learn; defined per-user Install destinations (`~/AppImages`, `~/Apps`, `~/AppImage`) and independent Desktop-shortcut/application-menu-entry options; made normal uninstall remove all app-owned payload/config/data/history/credential/cache/runtime artifacts by default while preserving external downloads and user-created content, with an explicit opt-in to keep settings/history for reinstall; promoted Learn as the user-facing product-specific help page; merged App A's category-filtered FindingMenu presentation/highlights with the positive fuzzy-matching capability from RA-006 and required the same search language for local search fields; standardised sidebar divider visibility, responsive Setting Ribbon wrapping and Island-heading metadata/action slots; fixed all custom window controls to Flower with App A window operations, 40 px hit targets, 16 px gap and the Close → Maximise/Restore → Minimise default; removed font-family and Control Style selectors and fixed English to system-ui and Persian to bundled Vazirmatn; capped physical-key sidebar navigation at Ctrl+1…Ctrl+9 and required keyboard-layout-independent dispatch; added source-role records RA-006/RB-002 and corresponding acceptance tests. |
| 3.1.0 | 2026-11-09 | Changed the Sakura GUI target policy to Linux-first: Linux is the only current required build/runtime/release target, Wayland is prioritised, and Windows/macOS are future ports requiring explicit owner approval; replaced mandatory cross-platform parity with portable Rust domain contracts and a Linux adapter/future-port boundary; added the personal-utility-suite mission focused on removing real daily workflow friction; made Linux XDG paths, Secret Service credentials, Linux terminal/window/desktop integration and AppImage packaging the current implementation requirements; retained Windows/macOS paths, credentials, icons and packaging only as future-port reference notes; updated shortcut labels, acceptance tests, architecture records, release workflow and performance budgets to avoid unneeded multi-platform work. |
| 3.0.0 | 2026-11-09 | Replaced product-name-based references with a role-based App A/App B system; defined App A as an evolving composite of approved positive family patterns and App B as an evolving anti-pattern catalogue; added opaque source IDs and a product-name-free provenance registry; specified the mandatory capability-promotion workflow so reusable ideas discovered in any app are standardised under App A, harmful patterns under App B, and product-specific workflows remain in their owning product specifications; prohibited originating app names, repository slugs and product-specific source labels throughout future Blueprint prose, examples, code comments, changelogs and checklists; retained all 2.9.0 technical rules and source-backed examples under the new aliases. |
| 2.9.0 | 2026-11-09 | Completed a three-way source audit of App A 0.5.9, App B 0.27.0 and Blueprint 2.8.0. Corrected the inaccurate active-Stepper/520 px breakpoint description; distinguished live App A `SakuraSelect` behaviour from its missing Escape/Arrow keyboard handling and added a stronger family keyboard contract; documented exact active responsive breakpoints; identified dormant App A toolbar/stepper/window-alignment/style remnants; recorded active App A `document::eval` exceptions as implementation debt that new apps must not copy; clarified GDK backend environment configuration versus direct GTK widget UI; added App B anti-patterns for non-flipping/inaccessible Dropdown, 20 px decorated and hidden Window Controls, unsupported Rainbow style, wrong selected-button foreground and premature Save success with discarded persistence errors; added optional shared `SectionLabel`/`MetricCard`/`QualityBar`/`FilterChips` contracts, native-select theming rationale, localised accessibility and dialog/meter improvements, and a mandatory screenshot/interaction conformity gate; added an explicit shared-design-vs-product-uniqueness boundary so future apps inherit the Sakura visual grammar without cloning App A feature pages. |
| 2.8.0 | 2026-11-08 | Re-audited App A 0.5.9 theme catalogue/resolver, AppearanceSettings, root token injection, motion class selection and active CSS animations against App B 0.27.0. Made the exact 60/40 accent blend and Dark/Light neutral base/weight formulas mandatory; removed the unsupported per-theme override concept; specified all-six-surface contrast resolution, Primary-button contrast tests, neutral chrome values, Dark/Light/System behaviour and live System polling; documented the exact Theme & surfaces/Typography/Window Controls/Animation Island order and centred dynamic theme selector; added exact transition/keyframe timings, event triggers and root Reduced Motion gates; proved App B's alternate `--c-*`/`--surface-*` token namespace, `ThemeRecord.overrides`, different Dark formula, single-surface contrast approach, missing System mode and stored-but-inert animation settings with source-code anti-patterns; aligned §12 and acceptance tests with the observed App A motion baseline and removed App B audio controls from the default Appearance contract. |
| 2.7.0 | 2026-11-08 | Re-audited the actual App A 0.5.9 RSX render tree and final CSS; made the two-column left-sidebar/right-page anatomy an explicit no-top-toolbar rule at every breakpoint; specified the precise top-sidebar window-control row, centre alignment, transparent treatment, 40 px default hit targets, 16 px gap and default Close → Maximise/Restore → Minimise order; clarified dead `.top-toolbar` CSS versus active UI; expanded App B 0.27.0 anti-patterns with source-backed Rust/CSS extracts for its toolbar, sidebar identity/nav, Settings tabs/global Save, About expanders, missing Find, token aliases, gradient and global text-selection lock; strengthened source-review and screenshot acceptance checks. |
| 2.6.0 | 2026-11-08 | Promoted the inspected App A Rust 0.5.9 interface to the mandatory family-wide GUI baseline; documented its exact shell anatomy and navigation groups, top-of-sidebar Window Controls Island, bottom sidebar identity row, page-header placement, Settings category row and responsive Island grid, live settings persistence, About utility action row and separate Glossary/Shortcuts/Uninstall destinations, global Ctrl+F/⌘F FindingMenu, canonical CSS custom properties and shared component contracts; audited App B 0.27.0 as a concrete negative example; prohibited GTK/Qt and other replacement/parallel widget toolkits while clarifying the allowed transitive WebKitGTK Linux WebView runtime; corrected stale window-control placement and added visual-parity acceptance checks. |
| 2.5.0 | 2026-11-08 | Added a mandatory distinction between the OS application icon and the in-app logo; documented `assets/icon.*` and `assets/logo.png` roles, Rust build-time logo embedding, compact accessible brand placement, platform icon outputs, the App A Vazirmatn font-bundling pipeline and font licence requirements; made the new-install On + Flower window-control defaults explicit while preserving saved user choices; expanded visual asset and typography acceptance checks. |
| 2.4.0 | 2026-11-08 | Required all interactive/privileged terminal work to execute as Rust child tasks rather than generated shell wrappers; specified validated program/argument plans, inherited TTY streams, visible sudo prompts, task-specific non-secret completion markers, result-aware GUI refresh and bounded timeout/error reporting; added SSH error-category guidance distinguishing connection refusal, timeout, host-key and authentication failures; clarified remote-port semantics and Termux OpenSSH port 8022; added terminal-task regression acceptance criteria and recorded the App A 0.5.6 service-action fix. |
| 2.3.0 | 2026-11-08 | Added mandatory Windows/Linux/macOS capability parity for every OS-facing feature; required shared Rust contracts with native platform adapters; specified equivalent Linux terminal, Windows Terminal/PowerShell and macOS Terminal launch behaviour; documented AppImage per-user integration with XDG desktop entries/icons, Windows per-user installation with Start Menu/Desktop `.lnk` and HKCU uninstall registration, and macOS DMG drag-to-Applications, LaunchServices integration and optional Finder alias; defined safe install/repair/uninstall states, exact ownership manifests, rollback, user-data preservation and package-manager ownership rules; added platform-specific installer/shortcut/uninstaller acceptance tests; documented optional Dioxus/Rust Android companion builds, SDK/NDK/JDK and Rust target requirements, APK support, mobile-first UI and platform capability limits. |
| 2.2.0 | 2026-11-08 | Promoted Persian to a complete first-class family language with locale detection, saved language selection, RTL/bidi rules, Persian font and typography requirements; standardized the shared Sakura theme engine behaviour and keyboard controls; made About, Glossary, Shortcuts and Uninstall common GUI utilities; documented the observed App A shortcut registry, physical-key mapping, IME/editing safeguards, platform labels and JavaScript-to-Rust migration boundary; specified glossary data ownership and safe, selective uninstallation of app-owned paths with explicit whole-suite warnings; added a Rust interactive SSH/PTY example, the 0.5.5 SSH/dropdown patch notes and expanded the acceptance checklist. |
| 2.1.0 | 2026-11-08 | Set Rust as the sole authored application programming language; prohibited authored JavaScript/TypeScript, generated shell/Python/PowerShell/batch runtime helpers and shell-based build orchestration; required Rust process APIs with argument vectors; documented the App A Rust GUI as the detailed visual reference; specified Island dimensions, typography, spacing, surfaces, controls, status rows, tables, empty states, search overlays, dialogs, sidebar, motion, RTL and responsive breakpoints; mandated horizontally centred text for both closed dropdown values and open options while keeping the caret at the trailing edge; added visual-fidelity and Rust-only acceptance checks. |
| 2.0.0 | 2026-11-06 | Split the family standard into separate GUI and TUI/CLI profiles; made Dioxus Desktop the default GUI toolkit; added a mandatory cross-platform toolkit compatibility gate; centralised all GUI appearance settings; added an early toolbar-based Window Controls Island and six style choices (superseded by the App A 0.5.9 top-of-sidebar placement and four-style selector in §6); removed mandatory desktop-environment detection; made responsive resizing and tiling compatibility mandatory; added event-driven animation and optional sound; replaced bloated/duplicated branding and settings patterns with single-owner UI rules; made Dark surfaces palette-tinted and window chrome theme-independent; restricted the ASCII Sakura tree to CLI output; clarified that toolkit-generated default/sample/debug menus (including generic `Window | Edit | Help`) are always disabled; changed custom window controls to the On-by-default preference on Windows/Linux/macOS; required app-owned or user-created controls in preference to native title-bar buttons, with native-only fallback solely for a documented OS/compositor restriction or when the user switches controls Off; kept the On/Off setting available on every platform. |
| 1.9.0 | 2026-11-06 | Previous unified family blueprint: shared components, modular feature architecture, cross-platform versioning, portable outputs and build rules. |

Before handover:
- [ ] Correct app identity and one authoritative app version, moved per the §1 digit policy (`x` owner-only; `y` features; `z` bugfixes; resets on every bump).
- [ ] One source of truth for settings, components, shortcuts and every shared capability.
- [ ] Modular, extension-first feature boundaries and a maintained architecture map.
- [ ] No duplicated visible settings/actions or redundant branding.
- [ ] All user-visible copy localised through the shared catalogue in every supported language.
- [ ] The Core has no frontend dependencies; GUI and TUI are thin, disposable adapters over it (§21).
- [ ] Rust is the sole authored application programming language; no embedded scripts or generated shell tasks remain.
- [ ] All terminal interactions use Rust process APIs, preserve interactive TTY behaviour and surface errors.
- [ ] Wayland-first Linux; tested X11 fallback where claimed.
- [ ] Resource budgets measured in release builds.
- [ ] Persistent user data survives portable replacement and app removal.
- [ ] One combined Linux AppImage containing both GUI and TUI is built and verified; no GUI-only/TUI-only artifact is used as the normal release.
- [ ] One Linux release workflow produces all declared Linux artifacts from the same revision and authoritative version.
- [ ] All tests and untested limitations are reported truthfully.
- [ ] Every new family-wide capability passed the promotion workflow in §0.E.3; product-specific workflows were not copied into the family standard.
- [ ] Positive examples/rules use only App A; negative examples/rules use only App B; no originating Sakura app/project name, repository slug or product-specific source label appears anywhere in the Blueprint's normative text.
- [ ] Source traceability uses stable opaque registry IDs only.

# 21. Multi-Frontend Sakura application architecture — mandatory

## 21.1 One product, one Core, multiple frontends

A Sakura interactive application is one product with one authoritative Rust domain/application Core and two independently rendered frontends:

- **GUI frontend:** Rust + Dioxus Desktop + RSX + declarative CSS, governed by §§10–16.
- **TUI frontend:** Rust + Ratatui + Crossterm, governed by §22.
- **Shared Core:** platform-neutral product logic, use cases, validation, domain models, state transitions, job contracts, settings/data schemas and reusable family services. It MUST NOT depend on Dioxus, Ratatui, Crossterm rendering types, DOM/WebView APIs or terminal escape sequences.

Both frontends MUST call the same typed Core APIs. They MUST NOT independently reimplement product rules, networking, download workflows, calculations, persistence semantics, validation, permission checks, retry rules, state machines or destructive-operation policies. A bug fix in a Core rule MUST correct both frontends without duplicating the fix.

The UI designs are product-owned: each product decides its own visual composition, layout and component appearance, in pixels and in terminal cells alike. What the two renderers MUST share is the product itself — the exact same pages/panels and the same setting/action/data models — so a user can complete the same task from either frontend; only geometry, presentation and input mechanics differ between the two renderers.

The frontend crates are disposable adapters by design. The Core never learns which renderer is talking to it: if a frontend toolkit dies or becomes unusable (Dioxus is abandoned, a Ratatui line goes EOL), a replacement frontend is written against the same Core API without touching domain logic, persistence or product rules. That swappability is the whole point of the Core/frontend separation — never let a frontend crate grow business logic that would make it irreplaceable.

Both frontends are mandatory for every normal interactive Sakura desktop product. A frontend may not be excluded because it is costly, inconvenient, or visually different. A product-specific capability may use a terminal-native representation when a pixel-only presentation is impossible, but it MUST retain the same underlying data, user actions, settings, result states and workflow. A genuinely impossible OS/terminal operation may be marked as a scoped capability limitation only after explicit owner approval; it does not permit deleting the containing page/panel or removing the setting from the shared settings model. A command-line-only batch utility may be exempt only when the owner explicitly defines it as a non-interactive CLI rather than a Sakura desktop application. Absence of a Blank Project is not an exemption from either frontend.

## 21.2 Canonical dependency direction

The dependency graph MUST point inward toward the Core:

```text
                 app-launcher
                 /          \
                v            v
           app-gui          app-tui
          (Dioxus)         (Ratatui)
                \            /
                 v          v
                  app-core
                      |
                      v
              sakura-foundation
                      |
                      v
              platform contracts
                      |
                      v
              Linux adapters
```

The exact crate split may be smaller or larger when justified, but dependency direction is mandatory:

- `sakura-foundation` owns family-wide contracts and reusable services that are genuinely shared.
- `app-core` owns product-specific domain logic and use cases.
- `app-gui` owns GUI pages, widgets, focus, GUI routing and GUI view state only.
- `app-tui` owns terminal pages, widgets, terminal event handling, terminal layout and TUI view state only.
- `app-launcher` selects the requested frontend and starts it safely; it MUST NOT contain domain logic.
- `platform-linux` owns XDG paths, credentials, process/terminal launch, desktop integration, notifications and other Linux-specific mechanisms behind typed contracts.

`app-core` and `sakura-foundation` MUST NOT import GUI/TUI crates. GUI MUST NOT import TUI renderer code. TUI MUST NOT import Dioxus/WebView code. Platform adapters MUST NOT own product business rules. Avoid a central “god module”, circular dependencies and broad shared mutable UI state.

A Cargo workspace is the default delivery structure. It MUST reuse one shared workspace dependency graph and `Cargo.lock`. Keep crate boundaries proportional to real responsibility; do not create one crate for every tiny module merely to match the example tree.

## 21.3 Shared Core contract — one implementation of each capability

The Core MUST expose typed, renderer-neutral contracts. A recommended shape is:

```rust
pub trait AppUseCases: Send + Sync {
    async fn execute(&self, command: AppCommand) -> Result<CommandOutcome, AppError>;
    async fn query(&self, query: AppQuery) -> Result<AppViewData, AppError>;
    fn subscribe(&self) -> AppEventStream;
}
```

This is an illustrative contract, not a requirement to adopt this exact trait or async-trait implementation. Use an appropriate concrete service/API where that is simpler and more efficient. The key requirements are:

- Commands express user intent, not GUI widget events or TUI key codes.
- Queries return typed domain/application data, not preformatted terminal strings or GUI markup.
- Events describe meaningful state changes (`JobStarted`, `ProgressChanged`, `Completed`, `Failed`, `SettingsChanged`, etc.) and are independent of how a frontend renders them.
- Errors have stable categories, safe user-facing summaries and optional diagnostic details. Frontends localise and present them; they do not invent their own business error policy.
- Core owns validation and authorization checks. A disabled GUI button or unavailable TUI menu item is not a security or correctness boundary.
- The Core owns durable state and state transitions. Frontends keep only transient presentation state such as the selected row, scroll offset, popup visibility and focused field.
- Long-running tasks return a stable job identifier and emit structured progress/state events. GUI and TUI subscribe to the same event contract and render their own representation.

Do not share rendered strings as the only source of meaning. Use stable message IDs or typed values plus localization arguments. Do not expose Dioxus `Signal`, RSX nodes, Ratatui `Frame`, `Rect`, `Widget`, `Color` or Crossterm `KeyEvent` in public Core APIs.

## 21.4 Shared family infrastructure

The following capabilities MUST have one canonical source/contract for both frontends:

| Capability | Shared owner | Frontend responsibility |
|---|---|---|
| Theme catalogue and semantic roles | Foundation theme service | Render as CSS tokens or terminal styles |
| Settings schema and migrations | Foundation settings service | Present editors and save feedback |
| Persistence and history contracts | Foundation/Core repository layer | Render lists/details |
| Localization message catalogue | Foundation localization | Layout and direction per renderer |
| Shortcut/action registry | Foundation action registry | Dispatch the same action IDs and Linux key/modifier bindings in both; adapt only native event decoding |
| Find indexing and fuzzy matcher | Foundation search service | Render GUI overlay or TUI search view |
| Learn content model | Product Learn registry | Render GUI page or TUI reader |
| About/Install/Uninstall operations | Foundation + Linux adapter | Present GUI Dialog or TUI wizard |
| Job and progress contracts | Core job service | Render GUI progress or TUI gauge/table |
| Notification/error model | Foundation/Core | Render Toast/Dialogs or terminal status/prompt |
| Credentials and secrets | Platform credential adapter | Invoke shared safe operations |
| Product feature rules | Product Core | Display and collect input only |

Never maintain separate GUI and TUI theme catalogues, settings files with incompatible schemas, manually duplicated shortcut lists, fuzzy-matching algorithms, Learn source content, or product rules. Renderer-specific projection code is expected and allowed. The theme catalogue, the semantic roles and the resolver formulas are centrally documented in `theming_system.md` — the one family theme authority both frontends consume; the family shortcut reference is `shortcut.md` — no binding may be invented outside the shared action registry, and no second registry may be created beside it.

## 21.5 State sharing, process boundaries and long-running work

The two frontend binaries compile the same Core source, but separate processes do not share in-memory Rust objects automatically. This distinction MUST be documented honestly:

- When GUI is running, its Core instance owns that process's in-memory job state.
- When TUI is launched separately, it creates its own Core instance and reloads persisted state. It does not automatically attach to the GUI process's memory.
- Both instances use the same canonical per-user persistence and data contracts, with database transactions, locks and migration safety appropriate to concurrent access.
- If a product requires jobs to continue after a frontend exits, or requires GUI and TUI to attach to one live job at the same time, add an explicit Rust background-worker/IPC service with a typed protocol. Do not assume a shared crate or shared SQLite file provides live process coordination.
- A permanent daemon is NOT the default. Add one only when a real product requirement justifies its idle resource cost. Prefer a short-lived worker or an on-demand service where that is sufficient.
- Define which process owns cancellation, shutdown, retries, orphan detection and job recovery. Closing a frontend MUST NOT silently misreport a still-running external process as cancelled or completed.

Persistence is the shared durable source of truth; IPC is an optional live coordination layer, not a replacement for domain contracts.

## 21.6 Capability parity and product-specific exceptions

Every product feature MUST have one shared product capability contract and two complete frontend projections. Use the following implementation classifications:

- `shared-core`: the normal classification. One Core implementation exposes the capability to both frontends.
- `renderer-adaptation`: the same capability/data/action is rendered with a GUI-native or TUI-native control/layout. This is the only normal presentation difference.
- `platform-capability`: an OS, window-manager or terminal capability is exposed through a typed platform adapter. Its availability is detected and reported; it does not create separate product rules.
- `owner-approved-capability-limit`: a narrowly scoped OS/terminal operation cannot exist in one environment for a verifiable technical reason, and the owner has explicitly approved the limitation and its user-facing alternative. This is not permission to remove the containing page, panel, settings category, data or all related actions.

`gui-presentation`, `tui-presentation` and `not-applicable-approved` MUST NOT be used to justify reduced product functionality. A graphical image preview may have a terminal-native preview or a readable image metadata/detail view when the terminal cannot render pixels, but the same gallery, item list, filters, selection, open/copy/export/delete actions and item state MUST exist in both. A terminal subprocess may be shown in a GUI task panel, but the operation, inputs, output/log access, cancellation and outcomes remain the same.

**Settings scope contract.** Every setting declares exactly one scope, recorded in the shared settings schema so both frontends agree on it:

- `shared` — the default. The setting belongs to the product's capabilities or shared identity (theme slug, appearance mode, language, every product-feature preference) and MUST have a complete, canonical editor in BOTH frontends; a value saved in one is exactly what the other reads.
- `gui_only` — settings that configure the GUI window/renderer itself (window controls, native titlebar, UI scale, GUI font size, window-level density). One canonical editor, owned by the GUI.
- `tui_only` — settings that configure the terminal renderer itself (terminal display limits, terminal-specific rendering modes). One canonical editor, owned by the TUI.

A product-capability setting MUST NOT be moved into a renderer-only scope because it is harder to build in one frontend — that is a parity violation dressed as an appearance difference, not an appearance exception. The appearance exception covers only settings a terminal or a window genuinely cannot express; it is never permission to remove a capability, page, panel or action from one frontend.

For every product, maintain a machine-readable or tabulated parity matrix listing every page, panel, setting ID, action ID, dialog, Find category, data field and state. Every row MUST identify the GUI renderer and TUI renderer and pass the same acceptance scenario. A feature is incomplete if it appears in only one frontend, if a setting can only be changed in one, or if a TUI page contains only a reduced summary of the GUI page. Do not force unrelated product-specific workflows from another app; parity is within the same product.

## 21.7 Launcher and frontend selection

Every product MUST provide a Rust-owned launcher with these explicit modes:

```text
app                         Launch the saved default interface
app --gui                   Force GUI for this invocation
app --tui                   Force TUI for this invocation
app --requirements          Open the first-run Requirements/Diagnostics screen
app --version               Print the one authoritative product version
app --help                  Print launcher and supported non-interactive commands
```

Additional product commands MAY exist, but must be documented and must not accidentally start an interactive TUI when stdout/stdin is piped or the process has no usable TTY.

- `Default Interface` is one shared persisted setting with values `GUI` and `TUI`, editable in TUI `Settings → General`, selected during GUI first-run setup, and changed by F1 in either frontend. Every path uses the same setting ID, validation and save path.
- The first-run setup MUST ask which available frontend should become the default. The selected value is saved and used for every later no-argument launch until the user changes it in either frontend's Settings.
- Explicit `--gui` or `--tui` overrides the saved default for that invocation and MUST NOT silently rewrite the preference.
- If no mode is specified, the launcher reads the saved setting. On a first GUI launch, show the GUI setup screen. A TUI launch must not be diverted into the automatic Install/Setup page; it starts directly after its mandatory-runtime gate. The explicit `--requirements` route remains available in either frontend.
- A frontend whose mandatory runtime requirements are missing or incompatible MUST NOT be offered as a runnable choice. Its `Run GUI`/`Run TUI` action is hidden or visibly disabled with the exact missing requirement identified. Do not silently fall back to another frontend.
- If TUI is selected but no controlling TTY exists, report a clear actionable error; do not dump control sequences into a pipe or silently fall back to GUI.
- If launched from a desktop entry with TUI selected, open the TUI in a terminal window that presents the Sakura product's own application identity and icon in the desktop shell (Dock/taskbar, window switcher and window metadata), not the terminal emulator's generic identity. Use a supported terminal emulator through the Linux terminal-launch adapter only when it can assign a per-window application identity and icon without changing the user's global terminal preferences. Use a validated executable and argument vector; never construct a shell command string. If no available system terminal can provide the required per-window identity on the current display backend, use the optional dedicated lightweight Sakura terminal host defined in §21.10.2. Provide an explicit GUI desktop entry/action as well.
- If launched from an existing terminal, run TUI in that terminal; do not spawn a second terminal window.
- If GUI is forced but unavailable because the runtime is missing, report the exact missing runtime and open the Requirements recovery route when possible. Do not silently switch to TUI unless the user explicitly chooses it.
- The launcher performs mode selection and starts the relevant frontend binary. It does not duplicate business logic or embed both UI runtimes into a single always-loaded process.

The default-interface setting is shared and persisted. Any per-invocation override is ephemeral.

## 21.8 Portable release and one product identity

The normal Linux release MUST deliver exactly one primary combined AppImage for the product. That one AppImage contains the Rust launcher, GUI binary, TUI binary, shared assets, localization/theme data, bootstrap Requirements screen and every app-owned runtime file that may legally and reliably be bundled. Both interfaces are always shipped together, even when a particular computer cannot run one of them because a host runtime is missing.

- A combined AppImage MUST dispatch `--gui`, `--tui` and first-run setup without requiring a Rust toolchain on the target computer. Separate GUI-only/TUI-only builds may exist for developer diagnostics, but MUST NOT replace or be presented as the normal product release.
- The TUI executable MUST NOT initialize Dioxus, WebView, a GUI window or GUI-only background services. The GUI executable MUST NOT initialize Ratatui, raw terminal mode or an alternate screen.
- Build both frontends and the launcher from the same workspace revision, shared Core dependency graph and one authoritative SemVer.
- Include every redistributable app-owned dependency/runtime asset required by the package. Detect host-provided system libraries explicitly. In particular, verify Dioxus Desktop's WebKitGTK/WebView runtime requirements on every declared Linux baseline; do not call the GUI self-contained if it still needs host libraries. A missing GUI runtime disables GUI launch, not TUI launch.
- TUI execution over SSH MUST work when its required terminal capabilities are available; it must not require a graphical display server.
- All assets must be embedded or resolved from stable paths inside the package; never depend on the current working directory or a temporary AppImage mount after exit.
- Config, durable data, history, cache, credentials, default frontend preference and frontend-handoff state remain outside the AppImage in canonical XDG per-user paths.
- The single AppImage, embedded GUI/TUI binaries, launcher, desktop entries, About screen and release manifest MUST report one identical authoritative SemVer.

The AppImage is a delivery container, not proof that installation/integration occurred. Existing per-user Install/Uninstall rules in §14 apply to the single combined product identity and its single AppImage payload.

## 21.9 First-run Requirements and frontend selection — mandatory

The automatic first-run Requirements/Setup experience is GUI-only. A first GUI launch with no valid setup record opens the Rust-owned setup screen before the product UI. v0.9.9: the setup record's validity does NOT pin the application version — a version bump alone must never re-open the wizard (that behaviour hijacked post-upgrade F1 switches into the wizard and read as a crashed/stuck switch). The record stays valid while it covers every mandatory requirement id the current manifest declares; only a genuinely NEW mandatory requirement id re-triggers the screen. A TUI launch does not show an automatic setup/install page and proceeds directly to the terminal UI after the normal mandatory-runtime gate. The typed Requirements screen remains available explicitly through `--requirements` and whenever a mandatory-runtime recovery flow needs it; it reuses the same manifest as Diagnostics and launcher capability checks.

The screen is based on the proven information hierarchy of the supplied terminal reference's first-run Requirements panel:

1. `MUST BE INSTALLED` — requirements without which the shared launcher/Core or a specific frontend cannot start safely.
2. `BETTER TO INSTALL` — recommended dependencies that unlock or improve capabilities but do not block the available frontend.
3. `OPTIONAL` — integrations that activate one optional feature only.
4. `DEFAULT INTERFACE` — choose GUI or TUI after checking availability.
5. `RUN` / `CONTINUE` — enabled only for a frontend whose mandatory requirements are satisfied.

The screen MUST show, for each requirement: human-readable name, scope (`Shared`, `GUI`, `TUI` or a named optional feature), requirement class, detected status, detected version where relevant, purpose/feature affected, and actionable install/recovery instructions. Use clear statuses such as `Installed`, `Missing`, `Incompatible`, `Not applicable` and `Unknown`. Do not list an unverified tool as installed and do not report a dependency as missing when its capability is provided by another valid implementation.

**Frontend availability gates:**

- Shared mandatory dependencies gate both interfaces. If a shared requirement is missing, neither frontend may launch; keep the Requirements screen open and explain the exact recovery action.
- GUI-specific mandatory dependencies (including the actual pinned Dioxus/WebView host runtime requirements) gate GUI only. Until every mandatory GUI requirement is verified, do not show or enable `Run GUI` and do not allow GUI to be selected as the saved default. The screen may show a non-interactive `GUI unavailable` row with the missing runtime names.
- TUI-specific mandatory requirements gate TUI only. A real controlling terminal and compatible terminal capabilities are checked at launch; if they are unavailable, do not show/enable `Run TUI` in that context.
- Missing recommended/optional tools never block both interfaces. Disable only the exact feature that needs the missing capability and show its name in the Requirements/Diagnostics list. Never silently remove a product page or pretend the feature is available.
- When both frontends are available, the user MUST choose `GUI` or `TUI` as the default. When only one is available, select that available frontend as the only valid default and keep the unavailable choice disabled until its requirements pass. When neither is available, do not save a default and do not launch either frontend.

After the GUI first-run selection, save `Default Interface` using the shared settings schema and atomic persistence path. Every later ordinary launch uses that value. In the terminal frontend, changing `Settings → General → Default Interface` MUST persist the selected value and immediately hand off to that frontend through §21.10; if handoff fails, restore the previous persisted value and keep the source frontend active. F1 uses the same persistent-default policy in both directions. The About `Switch Interface` action uses the same persistent handoff and rewrites this saved default, just like F1. Explicit `--gui`/`--tui` command-line overrides also remain invocation-only.

The Requirements screen MUST support a `Recheck`/refresh action after the user installs a dependency. It MUST be shown again after an update introduces a new mandatory dependency or changes a runtime compatibility requirement, and it MUST remain available from Diagnostics and `app --requirements`. Do not make the user reinstall the AppImage to re-run detection.

**Dependency installation safety:**

- The application MUST detect the current Linux distribution/package-manager family where possible and show verified package names or a copyable manual command for that distribution. If the distribution is unknown, show the upstream dependency name and official/manual installation route; do not guess package names.
- Never run a package manager, invoke `sudo`, add repositories, install a system package or change system configuration without explicit per-operation user approval. Prefer a clear command the user can copy. When an in-app package-manager action is supported, display the exact package list and requested system changes before confirmation, then invoke the native executable with a validated argv (never a shell script/string).
- Re-probe the actual capability after installation. A successful package-manager exit code alone is not proof that the runtime works.
- The requirement manifest and probe logic MUST be written in Rust. Bash scripts, shell installers, Python helpers and ad-hoc `ldd | grep` presentation logic are not allowed as the application implementation.

**Bootstrap rendering:**

- The automatic first-run setup is rendered by the GUI only. TUI does not show an automatic Install/Setup page.
- When `--requirements` is explicitly requested, or a mandatory-runtime recovery flow needs the Requirements screen, use Ratatui when launched from an existing terminal. From a desktop entry without a controlling TTY, use the GUI screen when GUI runtime checks pass; otherwise open the configured terminal emulator for TUI recovery if TUI is available. If neither renderer can run, print a concise plain-text diagnostic without terminal control sequences.
- Wherever the Requirements screen is available, it uses the same typed requirement rows, classes, statuses and recovery operations; renderer presentation may differ.
- The screen is keyboard-operable, resizes safely and uses the shared Sakura theme/appearance preferences when present; before preferences exist, use the family default theme and Dark appearance.

Do not copy the reference app's product-specific install modes, dependencies, probe logic, settings or features into every Sakura app. Reuse only its Requirements hierarchy, detected/missing status presentation and explicit setup gating. The product owns its own dependency manifest.

## 21.10 Shared frontend switching — the restart handoff — mandatory

Every Sakura product MUST provide three equivalent entry points to the same Rust-owned frontend switch service:

1. **Global `F1`:** immediately switches GUI → TUI or TUI → GUI and makes the destination frontend the saved default for later ordinary launches. This is the primary fast-switch shortcut and MUST NOT open Shortcuts.
2. **Settings → General → Default Interface:** where the product exposes this selector (the TUI Settings page is the canonical home), choosing the other frontend runs the same switch; choosing the current frontend only saves the value, without a restart.
3. **About → Switch Interface:** GUI label `Switch to TUI`; TUI label `Switch to GUI`. This runs the exact same persistent switch as F1 and changes the saved default.

All three entry points invoke the same shared `restart_in_frontend(target)` Core routine. Do not implement three independent launch paths or duplicate switch logic. The destination is the other frontend of the same installed product; do not launch a separately installed GUI-only or TUI-only build.

### 21.10.1 The switch is a restart (v0.9.7)

- The switch is a RESTART, not an in-place handoff: the current frontend exits and the product opens again in the new default, fresh on its home screen. Press F1 in the TUI → the default becomes GUI → the app closes once → the graphical interface opens on its main page (and the reverse for GUI → TUI). No view state is carried across the switch: theme, appearance and language arrive through the shared settings file, and the destination always opens its home dashboard.
- The routine, in order: (1) gate the destination's mandatory requirements and restart vehicle — a blocked switch explains itself and changes nothing; (2) flip the saved `Default Interface` to the destination and persist it through the atomic settings writer; (3) spawn the restart vehicle detached — its own process group, null stdio; (4) return, and the caller exits its own frontend.
- **v0.9.9: the restart vehicle depends on the destination.** A GUI destination restarts DIRECTLY into the GUI binary: the switch has already gated the destination's requirements, so the launcher's first-run layer must never sit between a mid-session switch and the product UI — going through the launcher let a stale setup record (any version upgrade invalidated it) open the Requirements wizard instead of the app, which read as a crashed or stuck switch. A TUI destination still restarts through the launcher: without a controlling TTY the launcher's validated Linux terminal adapter is exactly what opens the terminal window, and the TUI launch path never shows the first-run wizard. When the preferred vehicle is absent, fall back to the other candidate.
- **v0.9.10: under an AppImage, the restart vehicle is the .AppImage FILE.** A process launched from the combined AppImage runs from a temporary `/tmp/.mount_*` payload whose lifetime ends with the process tree the AppImage runtime started (see §14: never depend on a temporary AppImage mount after exit). Spawning a sibling frontend binary from inside that mount and exiting — the v0.9.9 vehicle — made the restarted frontend lose its mount midway through loading, reading as "the switch crashes in the middle and the GUI never opens". When the `APPIMAGE` environment names the still-existing image file, the switch spawns THE APPIMAGE ITSELF with `--gui`/`--tui`: a fresh runtime instance mounts a fresh payload owned by the restarted process tree. Because that route rides the launcher, the switch first refreshes the persisted setup record exactly as the launcher does for an explicit frontend flag that reached the product UI, so the wizard can never hijack the restart. Plain installations keep the v0.9.9 vehicles. The spawned vehicle's stderr is mirrored to `<cache>/frontend-restart.log` so a dying restart leaves a diagnosable trace.
- Every failure path restores the previous saved default before reporting: a failed settings write changes nothing; a failed spawn rolls the setting back. There is no inter-process acknowledgement, no handoff record files, no wait loops — the persisted default IS the transaction.
- Before switching to the GUI, confirm a graphical session exists; without one, keep the TUI open and explain the missing display capability.
- GUI → TUI from a desktop session opens a Sakura-identified terminal window as specified in §21.10.2 (the launcher routes through the validated Linux terminal adapter when it has no controlling TTY). TUI → GUI launches the GUI window in the current graphical session.
- A successful switch from the TUI restores the terminal (raw mode, cursor, alternate screen and mouse/paste modes) on the exit path before the process ends.
- In-flight work follows the product's shared job ownership policy. The restart intentionally starts a fresh frontend: transient in-flight scans simply restart with the destination; durable state lives in the shared persistence. Never silently cancel, duplicate or orphan a job.

### 21.10.2 Sakura identity for desktop-launched TUI windows — mandatory

When a user launches the TUI from a desktop entry or switches GUI → TUI from a graphical desktop, the visible terminal window MUST identify itself as the Sakura application, not as a generic terminal window. The Sakura icon and app identity MUST be visible in the Dock/taskbar, window switcher and applicable window metadata/title. The TUI's own title/header should also identify the product, but a title string alone does not satisfy OS-level identity.

Implementation order:

1. Discover whether the configured/default system terminal supports a **per-window** application ID/class and icon override for the current display backend. Use that capability only for this Sakura-launched window; never change the user's global terminal profile, global icon or default terminal settings.
2. Supply the canonical `assets/icon.png`-derived platform icon and a stable Sakura application identity through the terminal's documented launch options or per-window configuration. Use validated argv and the existing Linux terminal adapter; do not shell out through a constructed command string.
3. Verify the result on both Wayland and X11 where declared. On Wayland, the terminal surface's app_id must resolve to the Sakura desktop identity where the compositor supports it; on X11, the window class/desktop-file association must resolve to the Sakura identity. A renamed title without matching app identity/icon is insufficient.
4. If no supported system terminal can reliably provide a per-window identity/icon on the active backend, launch the TUI through an optional dedicated, lightweight Sakura terminal host. This host is a small Rust-owned terminal window/PTY presentation layer, not a second application frontend and not a replacement for Ratatui. Ratatui remains the TUI renderer; the host only provides the terminal surface, input/output bridge, window metadata, icon, clipboard integration and lifecycle. Keep it optional and include it in the combined AppImage only when the system-terminal route cannot meet the identity requirement or the owner explicitly chooses it.
5. Do not bundle or force a full desktop terminal emulator merely to display TUI. Prefer the system terminal when it meets the identity requirement; otherwise keep the dedicated host minimal, low-idle-resource and limited to the features needed by the Sakura TUI.

The desktop launcher and frontend-switch service MUST select the same identity strategy, and both routes MUST preserve PTY semantics, resize events, Unicode/Persian rendering, clipboard/paste, terminal cleanup, exit status and safe shutdown. The host must not load Dioxus or the GUI runtime. It must not duplicate product logic or own application settings/jobs.

### 21.10.3 Shortcuts destination

The Shortcuts reference remains a dedicated page/destination and remains available from the GUI's About utility row and global Find; in TUI it is reached through the shared `Ctrl+Shift+S` chord and global Find (v0.9.6: the TUI About row carries the four primary actions, and the Shortcuts list itself is unchanged). It is generated from the shared shortcut registry. `F1` is no longer assigned to Shortcuts and MUST NOT open that page in either frontend.

---

# 22. Sakura TUI profile — mandatory terminal frontend

## 22.1 Mandatory Rust TUI toolkit

**Every Sakura TUI MUST use Rust + Ratatui + Crossterm.** The current reviewed dependency baseline as of 2026-11-10 is:

```toml
[dependencies]
ratatui = "=0.30.2"
crossterm = "=0.29.0"
```

- Pin exact compatible versions in `Cargo.toml` and commit `Cargo.lock`. Upgrade only as a deliberate, tested change.
- Ratatui 0.30.2's default Crossterm backend is paired with Crossterm 0.29.0. The dependency tree MUST NOT contain incompatible duplicate Crossterm major/minor lines that create separate event queues or raw-mode state. Verify with `cargo tree -d` and `cargo tree -p crossterm`.
- Ratatui owns terminal widget composition and rendering. Crossterm owns terminal input/events, resize notifications, raw/alternate-screen control, mouse capture and terminal capability interactions.
- Ratatui does not provide the application's event handling or business logic. Implement an explicit Rust event loop/controller.
- The current Ratatui baseline requires Rust 1.86.0 or newer. The workspace toolchain MUST satisfy the MSRV of every pinned dependency. Verify the declared toolchain against both Dioxus and Ratatui before updating a Blank Project.
- Use Ratatui's `TestBackend` for deterministic rendering/layout tests where appropriate.
- Do not use Bash as the TUI renderer or runtime. RA-007 is a design/behaviour reference only. Do not translate the old Bash script line by line into another monolithic file.

A library version in this Blueprint is a reviewed baseline, not a promise that it will remain the newest version. Re-check official release notes, MSRV, backend compatibility, security notices and licence before a new project or a dependency upgrade; record the exact versions actually validated.

## 22.2 TUI architecture and event loop

The TUI frontend MUST be organised around four responsibilities:

1. **Terminal lifecycle:** enter raw mode and alternate screen, configure mouse/bracketed-paste only when used, hide/show cursor as needed, handle resize/focus/interrupt signals, and restore the terminal on every normal or error exit.
2. **Event reader:** translate Crossterm key, paste, mouse and resize events into frontend-neutral TUI actions. Ignore key-release/repeat events unless the action explicitly needs them.
3. **TUI controller:** dispatch user actions to shared Core commands/queries, maintain transient view state and consume Core event streams without implementing product rules.
4. **Renderer:** render the current TUI view model through Ratatui widgets. Rendering MUST be deterministic from the provided state and MUST NOT perform blocking network, file, process or database operations.

Use an RAII terminal guard (or equivalent reliable cleanup owner) so raw mode and alternate-screen state are restored after errors and panics. On an externally delivered SIGINT/SIGTERM, terminal resize, I/O failure or normal quit, attempt safe terminal restoration before exit. While the interactive TUI is active, the `Ctrl+C` keyboard binding is Copy as specified by the shared action registry (§21.4); it MUST NOT be treated as an application interrupt/quit action. Never leave the user's shell in raw mode, with hidden cursor or in the alternate screen after the application exits.

Use a bounded event loop. Coalesce redundant resize/render events, avoid unnecessary fixed-rate redraws, and redraw only when state, input, animation or terminal size requires it. Integrate Tokio only where Core operations are async; do not block the event loop while awaiting network/process/database work. Use bounded channels and cancellation tokens for background tasks. The TUI must display truthful queued/running/paused/completed/failed/cancelled states and actual progress only.

## 22.3 Shared terminal rendering primitives

The TUI's rendering primitives are shared engineering infrastructure, exactly like the GUI's component layer:

- One shared frame/layout builder owns borders, title widths, visible-cell measurement, padding, border rows and content clipping for EVERY screen. Never hand-draw a different frame on each page.
- All content is clipped/wrapped safely by terminal cell width; ANSI/style sequences do not count as visible cells. Use Unicode grapheme/cell-width-aware layout; never measure terminal content by UTF-8 byte length or Rust scalar count alone (§22.12).
- A panel title longer than its measured frame is truncated to the frame width so the title row can never overflow the panel edge.
- Content MUST NOT overwrite borders, overlap sibling panels or exceed terminal bounds.
- Status is communicated with text/symbol PLUS colour; colour alone is never sufficient.
- Use the renderer's buffered/diff rendering; do not clear and repaint the entire terminal on every sample unless a tested terminal limitation requires it.
- Group related controls/data into coherent panels with a clear title; avoid drawing a separate box around every row or value, and never create decorative empty panels.
- The product's visual identity (frame glyphs, palette accents, artwork, spacing rhythm) is product-owned design rendered THROUGH these primitives — never a second rendering system beside them.

## 22.4 Shared theme and appearance in TUI

The 24-record Sakura theme catalogue, slug/name, eight semantic role meanings, source values and resolver formulas are centrally defined in `theming_system.md` — the one family theme authority — and are shared with GUI. TUI MUST NOT contain a second independently maintained catalogue or theme-name-specific branches.

- The shared Rust theme service resolves the same source palette and semantic surface/foreground roles. The TUI renderer consumes the resolved tokens through one `TuiThemeAdapter` that maps them to the available terminal color capability.
- The TUI adapter may quantize RGB to true color, 256-color, 16-color or monochrome output. Quantization is a rendering capability conversion, not a second theme engine.
- Dark/Light appearance remains independent of the selected theme slug. System appearance is resolved by the shared appearance service where a meaningful desktop preference is available; a TUI-only/SSH session without a reliable system appearance source MUST use the stored mode or a documented Dark fallback. It MUST NOT guess from the remote terminal background.
- Preserve the GUI resolver's exact palette/source semantics and six-surface contract. Do not copy the old Bash light-mode formula as a second source of truth. If terminal readability requires a renderer-specific contrast adjustment, apply it as a generic capability/accessibility adaptation after shared resolution, never as a theme-name-specific formula.
- Respect `NO_COLOR`, `TERM=dumb`, explicit `--no-color` and detected monochrome/limited terminals. Provide a useful readable output with no color.
- Theme switching in TUI changes the same persisted theme slug and appearance preference as GUI. It MUST use the exact same shared key bindings as GUI: `Ctrl+←` previous theme, `Ctrl+→` next theme and `Ctrl+↑`/`Ctrl+↓` Dark/Light toggle. Do not keep the legacy TUI-only `,`, `.`, `/` theme bindings as the primary or advertised shortcuts. v0.9.8: no echo note rides the footer when the theme steps — the palette change on screen IS the feedback, and the Settings row carries the name; the footer's rows belong to the shortcuts. The user can also change theme in the shared Settings page.

## 22.5 TUI layout and responsive behaviour

TUI layout is based on terminal columns/rows, not GUI pixel dimensions. Every screen MUST respond to terminal resize events and remeasure on render.

- Establish a documented minimum useful size for each view. A simple screen may work at `40 × 10` cells, matching the RA-007 dashboard's minimum; complex views MUST declare their own minimums and degrade gracefully.
- If a terminal is too small, show a concise size warning or a compact alternative. Never panic, render outside the terminal, overlap interactive controls or silently hide the only way to exit.
- Prefer responsive degradation in this order: clip the shortcut footer to the measured width; collapse secondary metadata; stack side-by-side panels vertically; reduce visible table columns while retaining access to row details; use scrolling; then display an explicit minimum-size message.
- Side-by-side panels are used only when measured space is sufficient. RA-007 used 118 columns for its dashboard to place a 50-column Hints panel beside the main dashboard, and switched to a compact one-column layout below that. v0.9.6: the product dashboard retires that composition — the main Island owns the full width and the two-row shortcut footer carries the keys at every width.
- RA-007 uses a `40 × 10` basic dashboard minimum, a compact mode below 14 terminal rows, a wide mirror layout from 98 columns, and a Speed Test view minimum of `64 × 22`. Treat these as reference examples, not mandatory dimensions for unrelated product pages.
- Short utility/detail screens may use a centred panel with a bounded width (the source's generic screen renderer uses 40–110 columns where practical). Long settings, diagnostics, Learn, tables and history lists may use the full terminal width.
- Keep content readable on narrow terminals. Do not solve overflow by shrinking text to illegibility or relying on horizontal scrolling as the only navigation method.
- For wide terminal windows, use additional width for meaningful columns, side details or graphs, not decorative empty panels.

## 22.6 Dashboard and panel composition

- A dashboard may use two or more logical panels when the product data has genuine parallel groups. Each panel has a clear title and semantic accent.
- Panel frames and inner dividers define hierarchy. Avoid drawing a separate card around every row or value.
- Keep the primary operational information in the main panel; the persistent shortcut footer carries the key documentation (v0.9.6: the side Hints panel is retired).
- Align paired columns, labels, values and progress bars using terminal cell widths. Numeric values SHOULD use tabular alignment. IP-egress rows on the dashboard show the LOCATION NAME ONLY (for example `Tehran, Iran`); the raw address is never concatenated onto the row and stays reachable through Copy and detail views.
- If the terminal becomes too narrow, stack panels or collapse optional columns without changing the underlying data or action semantics.
- Privacy mode is optional and product-driven. When a product displays sensitive local/network/account values, it MAY offer a single action to hide those values and replace the main detail area with a compact Sakura mark or neutral notice. Privacy mode must not alter stored data or silently hide errors.
- Product-specific concepts such as GLOBAL/INSIDE, provider lists or network graphs remain product-specific; only the reusable panel composition rules belong to the family standard.

## 22.7 TUI navigation, shortcuts and the persistent shortcut footer

GUI and TUI MUST use the same shared action registry, action IDs, physical key identities, modifiers, scopes, enabled conditions, input-focus policies and Linux key bindings. The key chord MUST invoke the same semantic action in both frontends. Renderer-specific control navigation (for example moving focus between a terminal widget and a GUI widget) may differ only when there is no corresponding cross-frontend product action; it must not fork shared shortcuts such as page navigation, Find, clipboard, Settings, About, theme, appearance or quit.

- The canonical page/destination registry defines stable page IDs and one logical order. GUI displays those destinations in its Sidebar; TUI displays the same destinations through its own page/navigation panels. `Ctrl+1…Ctrl+9` MUST open the same page ID in both frontends using that canonical order; do not call the mapping GUI-only.
- TUI MUST provide complete keyboard navigation for every interactive control. Tab/Shift+Tab, Arrow keys, Enter, Space, Escape, Home/End and Page Up/Down are used consistently where meaningful. `Esc` closes the topmost dialog/overlay first; otherwise it returns exactly one navigation level/page to the previous view, never jumps unconditionally to the home page.
- Shortcut hints, footers and the Shortcuts reference are GENERATED from the same action registry as the dispatch — what a footer advertises is exactly what the chords do (GUI chord parity). Never hand-write them independently.
- Key labels, page mapping, Shortcuts content, the shortcut footer and actual dispatch MUST be generated from the same action registry. Never hand-write them independently.
- `q`/`Q` is the explicitly requested TUI convenience alias for the shared `QuitApplication` action. `Ctrl+Q` remains the primary, identical binding in GUI and TUI. This alias is not a separate quit behaviour; it is a terminal-only shorthand and MUST never be consumed while an editable field or IME composition owns focus.
- TUI MUST use the shared cross-frontend bindings from the shared action registry (§21.4), including `Ctrl+1…Ctrl+9`, `Ctrl+F`, `Ctrl+C`, `Ctrl+V`, `Ctrl+Q`, `Ctrl+0`, `Ctrl+,`, `Esc`, `F1`, `Ctrl+L`, `Ctrl+←/→` and `Ctrl+↑/↓`. Do not substitute `/`, `,`, `.` or other renderer-specific keys for these shared actions. The binding tables' central reference is `shortcut.md` — until the owner approves the family shortcut standard, the registry's existing bindings are the law and no new family binding may be invented.
- `Ctrl+C` copies selected text/rows/values and `Ctrl+V` pastes into the focused editable control. They MUST NOT be treated as SIGINT, cancel or quit actions while the TUI is active. Bind operation cancellation to the same safe explicit action/confirmation model as GUI (normally `Esc`/a visible Cancel action); never abruptly kill a child process that could corrupt user data.
- Preserve standard text editing and IME behaviour while inputs own focus, except for explicitly global shared shortcuts such as `Ctrl+F`, `Ctrl+Q`, `Ctrl+0` and `F1`, which are handled only when their input-focus policy permits it. `F1` requests a frontend switch; it never opens the Shortcuts page.
- Use Crossterm's keyboard-enhancement/Kitty Keyboard Protocol support when the terminal advertises it to distinguish physical key positions/modifiers and improve keyboard-layout independence. When unsupported, use the most reliable key identity available and expose any real terminal limitation; do not silently change the action's meaning or claim an unsupported chord works.
- v0.9.7: the `Ctrl+digit` page chords decode across every reporting convention. Terminals that report modifier chords by their legacy C0 control code send `Ctrl+3` as the ESC control code (`CSI 27;5u`, `Esc + Ctrl`) — the decoder maps that alias onto `CtrlDigit(3)`, because key-codepoint-convention terminals never send it for anything else (`Ctrl+[` arrives as `CSI 91;5u`). Persian/Arabic-Indic digit layouts (`۰-۹`, `٠-٩`) normalise onto the same ASCII digit. `Ctrl+Space` maps onto the `Space` physical code for the registry's pause chord. A PLAIN `Esc` (no modifier) always stays the ordinary Esc key.
- Since some terminal emulators reserve clipboard chords, configure/test the declared terminal baseline so `Ctrl+C` and `Ctrl+V` reach the application. Implement clipboard access through the Linux clipboard adapter (Wayland/X11 providers such as `wl-copy`/`wl-paste`, `xclip` or `xsel` where available) and supported terminal paste protocols. If the operating system/terminal clipboard capability is unavailable, report that precise capability; do not repurpose the shortcut.
- Mouse input is optional. Keyboard-only operation is mandatory. When mouse is enabled, clicks/scrolling must not be the only way to reach or activate controls.

## 22.8 Find, local search and fuzzy matching in TUI

The search engine, indexed records, categories, ranking, filter state and action outcomes are shared with GUI. The TUI renderer displays the same Find surface through its own shared frame primitives and terminal-native rows:

- The global Find action ID and binding are exactly `Ctrl+F` in both frontends. Do not use `/` as an alternate primary binding. Never intercept it during IME composition; otherwise it must work from every page/region, including normal editable-field focus as defined by the shared action registry (§21.4).
- Find MUST expose the same category set, initial filter state, result records, result ordering/ranking, visible result count, selected result, action target and destination highlight semantics as GUI. Only layout and focus rendering differ.
- Category filters are visible and independently toggleable. Results show the same kind/category marker and metadata; the selected result uses a high-contrast selected row plus a secondary accent/highlight for matched query spans where terminal capabilities allow.
- Arrow keys move selection; Enter opens the result; Escape closes Find and restores the previous view/focus. Page navigation and result highlighting follow the same semantic contract as GUI.
- The TUI Find surface MUST be discoverable through the shared `Ctrl+F` binding (advertised on the dashboard's shortcut footer and the Shortcuts page). It must not become a reduced search limited to the current terminal screen.
- Every product-local search uses the same shared search engine and category model when multiple kinds are involved. TUI controls may be compact text fields/chips, but must not use a different matching algorithm.
- Support exact match, prefix/token match and bounded fuzzy match. Bound query length, result count and ranking work; empty queries must not trigger a broad expensive scan unless the product explicitly asks for it.
- Show a useful No Results state, Clear action, active filter state and result count where appropriate.
- Search results and snippets must be safe to render; strip control characters and untrusted terminal escape sequences from external/user-provided strings before display.

## 22.9 Settings and forms in TUI

TUI Settings use terminal-native presentation and preserve the shared setting IDs, values, validation and persistence rules. The TUI Settings expose the canonical `Default Interface` setting (`GUI`/`TUI`) used by the launcher and GUI first-run setup. The GUI has no General category or duplicate editor. Changing the TUI selector to the OTHER frontend runs the same restart switch as F1 under the rules in §21.10.1; choosing the current frontend only saves the value.

- The GUI settings layout is not copied as a pixel layout. TUI uses a navigable category list/tabs suited to the terminal width; categories, order and selected setting remain the same logical Settings model.
- On narrow terminals, category navigation may collapse to a selector/breadcrumb or a separate category list; it must remain keyboard-operable.
- Every setting has one canonical editor in its owning category. Do not create a second quick-setting editor unless the shared specification explicitly authorises it.
- Values are validated by the shared settings service. Show the stored/effective value, unsaved/invalid state and save failure truthfully. v0.9.8: validation errors (invalid proxy host/port, a missing dependency, a blocked toggle) render as a note row INSIDE the Settings Island, under the list where the edit happened — never as an echo over the shortcut footer.
- Use appropriate terminal controls: boolean toggles, enumerated option lists, numeric editors, text inputs, tables and confirmation prompts. Do not imitate a mouse-only GUI dropdown.
- v0.9.6: TUI Settings list only what the terminal frontend and the shared product behaviour consume. The GUI-window-only Appearance rows — UI scale, density, font family/size, line height, native title bars, window controls (size/gap/order/style) and animation level/reduced motion — are NOT duplicated in TUI: a terminal has no GUI window to configure with them, so the GUI Settings page remains their single owner and editor. The shared settings they write stay valid everywhere; only the terminal's duplicate editors are removed. Appearance in TUI keeps Theme, Dark/Light/System, ASCII/Unicode glyph mode and Language; General keeps the shared `Default Interface`.
- Reset-to-default operations, when present, use the same Core settings reset API and confirmation/scope as GUI.

## 22.10 TUI Dialogs, confirmations and destructive actions

A TUI confirmation is a terminal-native focused dialog/panel/prompt, not a GUI modal imitation.

- Every destructive action identifies exactly what will be changed or deleted and offers explicit Confirm and Cancel actions.
- Escape cancels by default; Enter confirms only when the focused action is the explicit Confirm control. Do not make a destructive primary action implicitly active because it is the first row.
- Uninstall, data deletion, credential removal and overwrite operations show the exact owned targets and preserve user-created/downloaded data as specified in §14.
- Focus remains visible and returns to the invoking control/view after cancellation or completion.
- Prompts must work without a mouse. Do not rely on terminal title, colors or cursor placement alone to communicate a dangerous state.

## 22.11 Progress, tables, metrics and charts

- Use Ratatui widgets for tables, lists, gauges, sparklines, charts and paragraphs where they fit. Compose custom widgets only when a real product requirement cannot be met cleanly by shared primitives.
- Progress is determinate only when the Core supplies a real total/ratio. Otherwise show an indeterminate activity indicator or honest textual state.
- Tables preserve access to all fields on narrow terminals through column priority, row details and scrolling. Important values must not disappear without an alternative.
- Numeric columns use consistent units and aligned decimal/tabular values. Technical identifiers and URLs remain LTR-isolated where possible.
- Live graphs update at a bounded rate and stop when the underlying task/view is inactive. Do not use constant decorative animations.
- All semantic states use the common `ok`, `warn`, `error`, `muted` and `secondary` roles and include readable text/symbols.

## 22.12 Unicode, localization and the terminal language policy

Terminal rendering has capabilities and limitations different from GUI. It MUST be tested on actual terminal emulators; do not infer support from successful compilation.

**The default TUI language is English.** A Sakura TUI ships English copy by default. Additional terminal languages — Persian, RTL, bidirectional text, dedicated terminal fonts — are NOT active family requirements, and extensible infrastructure is not permission to load a product with mandatory Persian shaping, RTL mirroring or terminal-font installation. An additional terminal language is added only as an explicit owner-approved project with real terminal testing (character widths, bidi, input, rendering, paste). The reference product's history is the caution: its Persian terminal pipeline (shaper, bidi placement, bundled fonts) was designed over v0.9.16–21 and retired in v0.9.83; the shipped reference TUI renders English from the very catalogue its bilingual GUI uses, and the retired pipeline remains in-tree as historical source only.

**The Sakura Starter exception (owner-approved).** The Starter carries the owner-approved bilingual (English + Persian) catalogue exactly as the reference ships it: the GUI renders both languages with live switching; the TUI renders English from that same catalogue, the stored language preference is owned by the GUI side, and the retired Persian terminal pipeline is retained as historical source. An agent extending the Starter MUST preserve the catalogue, the switching system and the translation structures — it MUST NOT remove, simplify or silently re-enable them; any change to the Starter's language behaviour is an owner decision.

**Unicode engineering rules (every TUI, every language):**

- Use Unicode-aware grapheme and cell-width measurement (for example, `unicode-segmentation` and `unicode-width`) for clipping, padding, selection and panel geometry. Never use byte count or scalar count as terminal display width.
- Preserve UTF-8 and allow the user to force ASCII glyph mode. Auto mode detects locale/terminal conditions conservatively and never assumes every terminal can render every blossom/box character.
- Keep technical values, URLs, hostnames, file paths, ports, IP addresses and command strings directionally isolated as LTR content — in every language.
- Never break grapheme clusters or combining marks when truncating. Keep cursor and selection indices in grapheme/cell-aware coordinates rather than raw byte offsets.
- Every key hint, label, accessibility/help string and error summary is localized through the shared message catalogue in every language the product ships.
- WHEN a product ships a right-to-left terminal language (an owner-approved exception above): attempt RTL/bidirectional handling using a reviewed Unicode bidi/layout strategy where supported, clearly document terminal-emulator limitations, do not reverse UTF-8 strings manually or reorder individual characters to fake RTL, and test mixed-direction text, digits, punctuation, selection, clipping, wrapping, cursor movement and paste on each declared terminal baseline. A correct GUI RTL implementation does not prove TUI RTL works.

## 22.13 Terminal capability detection and graceful fallback

The TUI MUST detect or conservatively infer:

- interactive TTY availability;
- terminal dimensions;
- color depth (true color, 256, 16, monochrome/disabled);
- Unicode/UTF-8 suitability;
- mouse support when used;
- keyboard protocol enhancements when offered;
- terminal resize/focus support where available.

Respect `NO_COLOR`, `TERM=dumb`, redirected stdin/stdout and explicit user overrides. Provide a readable no-color/ASCII mode. Do not emit ANSI/OSC/Kitty sequences to redirected output unless the user explicitly requests them. Unsupported optional capabilities degrade gracefully; core operations must remain accessible with keyboard and plain text.

## 22.14 Terminal lifecycle, process launch and interactive subprocesses

- TUI terminal mode is owned by one lifecycle guard. Raw mode, alternate screen, cursor visibility, mouse capture and bracketed paste are restored on every exit path.
- Never run a blocking external command, network request or filesystem scan inside the renderer or event reader. Use the shared Core's async/process services and return results through events.
- If a product launches an interactive child command (for example SSH), suspend/restore the TUI terminal state safely, attach the correct controlling TTY, run the child with a validated executable and argument vector, then reinitialise the TUI after the child exits.
- Do not build shell command strings or create `.sh` wrappers. Reuse the Linux Rust terminal-launch adapter in §11.2.
- Handle terminal resize, EOF, terminal disconnect and process termination. If stdout is not a TTY, use a documented non-interactive command or print an actionable error; do not enter raw mode.

## 22.15 TUI performance and resource efficiency

- Keep idle redraw/CPU near zero. Use event-driven updates or a modest bounded tick only when a live metric genuinely requires it.
- Bound event queues, job channels, output buffers, log histories and cached view data.
- Coalesce repeated progress and resize events; never queue an unbounded render backlog.
- Render only when input, state, terminal dimensions or a visible animation changes.
- Avoid unnecessary allocations in high-frequency render paths. Precompute expensive formatting in view-model updates, not inside every widget draw.
- Pause or reduce nonessential live updates when the application is unfocused, hidden by terminal multiplexing where detectable, or the view is not active.
- Profile the release TUI on low-resource Linux hardware and through a typical SSH connection.


## 22.16 Non-interactive CLI is not the TUI

A product MAY expose subcommands such as `--once`, `--diag`, `--version`, `--write-config` or machine-readable output. These are command-line interfaces, not terminal UI screens.

- Non-interactive commands must work in pipes/scripts and return predictable exit codes.
- Provide stable plain text and, where requested, structured formats such as JSON. Do not mix interactive ANSI rendering into machine-readable output.
- Never make a non-interactive command require raw mode, an alternate screen or a GUI runtime.
- CLI commands call the same Core use cases as GUI/TUI; they must not duplicate product logic.
- `--help` documents interactive mode selection and available commands. A CLI subcommand does not replace the mandatory TUI frontend.

---

## 22.17 About, Shortcuts, Learn, Install and Uninstall in TUI

- About mirrors the GUI page's information — identity, the one authoritative version, platform, frontends, toolkit, current language — all from the same identity/build metadata source as GUI.
- Install opens a terminal-native wizard over the SAME Rust installation service and manifest logic as GUI (the approved Linux destinations and independent desktop/menu options of §14.2).
- Uninstall shows the same exact owned paths/artifacts, destructive confirmation, default cleanup behaviour, external-download preservation and optional keep-settings choice as GUI. It MUST NOT implement a weaker or broader deletion path.
- Shortcuts lists the same complete shared action registry — the same bindings, scopes, descriptions and action IDs as GUI. Do not label a shared shortcut as GUI-only/TUI-only.
- Learn renders the same product-specific localized records as GUI, with terminal wrapping, navigation, search and scrolling. Do not maintain a second terminal-only copy of explanations.
- The `Switch to GUI` action uses §21.10's restart switch and stays visible even when disabled; when GUI requirements are unavailable, explain the missing runtime and keep the current TUI active. `F1` also switches directly.
- TUI installation/uninstallation MUST use the same safe Linux platform adapter. No Bash installer, shell script or alternate cleanup implementation is permitted.

---

# 23. Sakura Blank Application Template (the Sakura Starter) and project creation modes — mandatory

The official Blank Application Template is the **Sakura Starter** — the owner-designated base project that carries the family's shared capabilities as a runnable, tested implementation. "Sakura Starter", "Blank Project" and "supplied base project" name the same thing in this section. The Starter is the practical reference for the common family capabilities: what is fully implemented and confirmed in it is NOT rebuilt from scratch in new products. The Blueprint says what must be followed; the Starter shows how the shared capabilities are actually implemented — an agent developing a Sakura product examines BOTH (see `DOCUMENT_MAP.md`).

## 23.1 Two supported creation paths

Every AI-assisted Sakura project MUST follow exactly one of these paths after inspecting the supplied context:

**Path A — Starter/Blank Project supplied:** extend the Sakura Starter (the Blank Application Template) or a previously created project. Treat the supplied repository as the source of truth for current code. Inspect before editing (§23.2). Reuse the existing foundation and architecture. Add product-specific features and only the missing frontends/capabilities. Do not regenerate the project or recreate features already implemented.

**Path B — no Blank Project supplied:** build the compliant foundation from this Blueprint, then add product-specific Core features and both frontends. Do not assume hidden starter files or claim that a scaffold was supplied. Use the canonical workspace structure below as a starting point and adapt only where a documented technical reason exists.

The presence or absence of a Blank Project MUST NOT change the final family standards, quality bar, product capabilities, GUI/TUI parity requirements or test obligations. It changes only how implementation starts.

## 23.2 Required inspection before extending a supplied Blank Project

When a base project or Starter Project is supplied, the following seven-step protocol is MANDATORY before any edit:

1. Examine the project's COMPLETE structure — every crate, module, asset and script.
2. Identify ALL existing capabilities — every feature the Starter already ships.
3. Review the existing code, components, services, settings and behaviours — what each owner does, its public API and its tests.
4. Develop ON the existing structure — new work extends the Starter's architecture, never grows beside it.
5. Do NOT reimplement a capability the Starter already provides in finished form.
6. Do NOT rewrite or replace working code without a concrete, documented reason.
7. Add ONLY the new product-specific capabilities the product needs.

Example: building a music player from the Starter means the GUI system, the TUI system, About, Appearance, Find, Update, Install, Uninstall and every other shared infrastructure the Starter carries are PRESERVED as-is; only the playback system and its product-specific capabilities are added. A new product's specific capabilities MUST NOT break the Starter's shared capabilities.

Concretely, inspect:

1. `Cargo.toml` workspace members, features, target definitions and exact dependency versions;
2. `Cargo.lock`, Rust toolchain/MSRV and build configuration;
3. `ARCHITECTURE.md` and existing module ownership/data-flow documentation;
4. actual crate tree and public APIs for Foundation, Core, GUI, TUI, launcher and platform adapters;
5. existing theme catalogue/resolver and GUI/TUI renderer adapters (their central reference: `theming_system.md`);
6. settings schema, persistence paths, migrations and credentials interfaces;
7. localization catalogue, RTL/font support and terminal language behaviour (§22.12 — the Starter ships the owner-approved bilingual catalogue);
8. shortcut/action registry, Find index/matcher, Learn registry and About/installer flows;
9. job/event system, async runtime, process adapters and error model;
10. existing tests, fixtures, snapshots, build scripts and packaging workflows.

Then run the existing baseline build/tests where feasible before editing. Record the state as `working`, `failing-before-change`, `incomplete` or `unverified`. Do not attribute pre-existing failures to the new feature.

## 23.3 Preservation rules when Blank Project is supplied

- The supplied Blank Project is the implementation starting point, not a reference to be copied into a new directory and discarded.
- Do NOT recreate the workspace, overwrite `Cargo.toml`/`Cargo.lock`, rename crates, replace all source files, regenerate the theme engine, rewrite the shell, or recreate components merely to match an illustrative tree in this Blueprint.
- Do NOT create duplicate modules such as a second `theme`, `settings`, `search`, `shortcuts`, `localization`, `learn`, `installer` or `job_manager` when a valid implementation already exists.
- Use the existing public API and extend it in place when it satisfies the contract. If it does not, make the smallest compatible change and update all consumers/tests.
- Preserve working tests and behaviour. Do not delete or weaken tests to make new code pass.
- Do not upgrade pinned dependencies as unrelated cleanup. Upgrade only when required by the new work or an explicit owner decision, and validate the complete workspace afterward.
- Add only product-owned Core modules, GUI/TUI page composition, domain data and platform capabilities that are genuinely missing.
- If one frontend is absent, add that frontend without rewriting the existing frontend or Core.
- If the supplied project is an older/partial Sakura app rather than a clean Blank Template, treat it as an existing codebase and perform a migration plan; do not pretend it is blank.
- If a family standard is not implemented in the supplied Blank Project, report the gap and implement the missing shared capability once in the correct Foundation/Core owner before creating a local duplicate.
- If the supplied Blank Project conflicts with this Blueprint, preserve unrelated working code, identify the exact conflict, and make the smallest required migration. Never silently claim full compliance while leaving a known contradiction.

## 23.4 Blank Project baseline capabilities

The official Blank Project MUST be a runnable, testable demonstration app with both frontends, not a directory of empty placeholder files. It MUST already include the family-wide capabilities below with functional end-to-end behaviour:

- shared Rust workspace, Core contracts, event/job model, Linux platform adapter and launcher;
- the appearance/theme system (catalogue, resolver, GUI/TUI adapters) when the product ships one;
- Dark/Light/System settings and shared persistence/migration;
- English/Persian localization, GUI RTL and tested TUI Unicode/bidi fallback behaviour — the Starter ships the owner-approved English + Persian catalogue: bilingual GUI, English-rendering TUI (§22.12);
- GUI shell, navigation, common controls, dialogs and responsive layout;
- TUI frame/panel primitives, ASCII/Unicode mode, responsive layout, navigation and event loop;
- one shared shortcut/action registry with identical GUI/TUI Linux key bindings and action IDs; only native event decoding differs;
- global Find, category filters, fuzzy matcher, highlighting and local-search adapters;
- shared Learn content model with at least a few template demonstration entries;
- About, Shortcuts, Learn, Install and safe Uninstall flows;
- shared settings, persistence, schema migrations and error reporting;
- notifications/progress/job primitives and cancellation/recovery contracts;
- installation manifest, shared first-run Requirements/Setup screen, frontend selection and combined AppImage release workflow;
- an About Switch Interface action and safe GUI↔TUI handoff;
- exact GUI/TUI page, panel, settings and shortcut parity;
- tests for Core contracts, GUI/TUI rendering, parity, persistence, dependency gates, handoff and packaging smoke checks.

The Blank Project MUST include a small demonstration feature that proves one use case is implemented once and rendered in both interfaces. This may be a harmless sample/status feature; it MUST NOT impose a product-specific network/download workflow on every new app.

## 23.5 Canonical workspace shape for builds without Blank Project

The following is a recommended starting structure, not a command to restructure a supplied project:

```text
SakuraApp/
├── Cargo.toml                 # workspace + shared dependency pins
├── Cargo.lock
├── rust-toolchain.toml        # reviewed stable toolchain/MSRV
├── ARCHITECTURE.md
├── crates/
│   ├── sakura-foundation/     # theme, settings, i18n, search, actions, Learn contracts
│   ├── app-core/              # product models, use cases, jobs, validation, repositories
│   ├── app-platform-linux/    # XDG, credentials, processes, terminal and desktop adapters
│   ├── app-gui/               # Dioxus frontend only
│   ├── app-tui/               # Ratatui frontend only
│   └── app-launcher/          # default-mode dispatch and CLI routing
├── assets/
│   ├── icon.png
│   ├── logo.png
│   └── fonts/                 # licensed GUI font assets, when required
├── tests/
│   ├── core/
│   ├── gui/
│   ├── tui/
│   └── parity/
└── packaging/linux/
```

Do not add product logic to the launcher or renderer crates. Do not create empty speculative crates that have no current owner. `sakura-foundation` may be split into a few crates only when independent reuse/build boundaries justify it.

## 23.6 Feature implementation workflow

For each new product feature:

1. Define the product requirement, user-visible outcome, domain model, commands/queries, validation, error cases and persistence needs.
2. Implement and test the business logic in `app-core` (or the correct existing shared Foundation service if it is genuinely family-wide).
3. Expose typed state/events/operations through a renderer-neutral API.
4. Implement the GUI projection using the GUI profile.
5. Implement the TUI projection using the TUI profile.
6. Register the action once and use the same cross-frontend physical key bindings from the shared action registry. Renderer-only bindings are allowed only for low-level focus/mouse mechanics, not shared product actions.
7. Add Find index entries and categories where the feature is discoverable; add Learn entries for terms or workflows that need explanation.
8. Add settings only when the feature has a real user preference; place each setting in one canonical category.
9. Add Core tests, GUI interaction/render tests, TUI `TestBackend`/event tests and feature-parity tests.
10. Update `ARCHITECTURE.md`, parity matrix and release notes.

AI MUST NOT implement a page first and invent Core logic afterward. Domain contracts and failure behaviour are designed before presentation.

## 23.7 Shared component and foundation extension policy

**Common-capability ownership.** The Starter is the practical reference for the family's shared capabilities. Before adding ANY Component, Service, Dialog, Settings page or other shared capability, the agent MUST first check whether the Starter already ships a ready instance:

- if a ready instance EXISTS, use it — or extend it narrowly, within its existing architecture and public API;
- if it does NOT exist, first decide whether the capability is genuinely family-wide or product-specific (the promotion workflow §0.E.3); only then implement it, in the correct owner, once.

A ready Starter capability is never re-created, wrapped or forked. A change to shared infrastructure follows the Starter's existing architecture — it never grows a parallel structure beside it.

When a new app needs a family feature not present in the Starter:

- inspect existing Foundation owners and Blueprint contracts first;
- determine whether the capability is truly family-wide or product-specific;
- implement a family-wide feature once in Foundation/Core with a stable public contract and tests;
- implement one adapter for GUI and one for TUI, not two business implementations;
- do not add the capability to every product merely because it is technically reusable; enable it only where the product needs it;
- update the Blank Template/Starter after the capability is approved as family-wide, with a template version/change log and migration notes;
- maintain a distinct Starter/Blank Template SemVer and compatibility declaration. Starter version, family Blueprint version, Agent Pack version and each product's app version are separate version identities and MUST NOT be conflated;
- keep the Blueprint as normative requirements and the Starter as executable implementation. Do not let source code silently redefine the standard.

**Frontend preservation in the Starter.** The Starter presents both frontends as two equivalent interfaces of one product. When developing a new product on it:

- preserve the existing GUI structure and the existing TUI structure;
- develop shared capabilities in BOTH frontends (§21.6) — never two independent logics for one capability;
- do not rebuild the existing Navigation, Find, About, Update or Settings behaviours — extend them in place;
- the appearance exception and renderer-specific settings follow §21.6's settings scope contract exactly.

**The Starter's build system and shortcuts.** Examine the Starter's build system (`build.sh` paired with `build.md`, §10.4.1) before any build change and extend it only as the product requires. Follow the Starter's existing action registry for shortcuts (§22.7 and `shortcut.md`): reuse its bindings for existing actions, and register every new product action in the same shared registry system — never a second, hand-written binding table.

## 23.8 No-Blank generation completeness

When no Blank Project is supplied, the AI/developer MUST create the same working family capabilities listed in §23.4 before product pages. It MUST NOT use “the user did not provide Blank” as a reason to omit TUI, Theme, Find, Shortcuts, Learn, About, installation, persistence or tests. If the full application is too large for one delivery phase, first generate a buildable minimal dual-frontend foundation, clearly record incomplete product features, and continue additively; never fake placeholders as completed capabilities.

## 23.9 The Showcase protocol — the first tab's live element reference

The Starter's FIRST tab in BOTH frontends is the **Showcase**: one LIVE, interactive sample of every shared visual element — the island and its title bar, the button, the toggle, the slider, the input box, the dropdown, the stepper, the dialog (GUI) and the progress bar (TUI) — each carrying code comments that explain how the element is constructed and which component, class or helper builds it. It exists so the builder of a new product (human or AI) SEES the family's element vocabulary before writing the first product page; it is a reading reference, never a shipped feature.

A product built on the Starter MUST follow the protocol in order:

1. **READ** the showcase in both frontends (`ShowcasePage` in the GUI's pages module, the showcase screen module in the TUI) and the element comments it carries;
2. **DELETE** the showcase page from BOTH frontends — the page, its state and its label — when the product's own home page is ready to take the first tab;
3. **REPLACE** the first tab with the product's own home page and rename the first tab's label to that home's own name;
4. **KEEP** the element patterns the showcase demonstrated — the components, CSS classes and terminal helpers are shared infrastructure and stay exactly where they are.

The Showcase MUST NOT ship in a released product: a product tree that still carries the showcase at release has not completed the protocol. The Starter itself is the only tree where the showcase is a shipped page.

## 23.10 The AppID law — install identity derived from the product name

Every Sakura product is named `Sakura <Product>`. The **AppID** is the second word of that name, lowercased (`starter`, `netscope`, …), and EVERY system-facing identity slot of the product DERIVES from it, so any number of Sakura products can be installed side by side on one machine without one ever colliding with another's launcher, icon, window identity, binary, terminal command or settings folder. The slots:

- the desktop entry name: `sakura-<appid>.desktop`;
- the icon theme name: `sakura-<appid>.png` (and the AppImage's internal desktop + icon names written by the build script);
- the window identity: `StartupWMClass`, the Wayland `app_id`, the X11 `WM_CLASS`/prgname and the terminal window class asked of terminal emulators;
- the binary names and the `~/.local/bin` command;
- the per-product config/data/cache folder key `sakura_<appid>` (the slug with `-`→`_`) under the family's shared `SakuraSuit` parent.

The derivation is SINGLE-SOURCED: the Core exposes the AppID constants (`APP_ID`, `APP_SLUG`, `APP_DIR_KEY`) beside `APP_NAME`, and a contract test pins the coherence (name split → slug → folder key → every identity constant). A product that renames itself MUST change the constants and the workspace crate/binary names together; the coherence test fails until every slot agrees. A product MUST NOT hardcode a second identity string beside the derived constants, and MUST NOT ship an identity slot another family member could own. A desktop entry whose `Exec=` target no longer exists SHOULD be self-healed on the next AppImage run (rewrite through the install flow's own writer), because a moved or trashed AppImage must not leave a dead launcher behind.

## 23.11 The agent documentation folder (`agent/`)

Every Sakura project keeps ALL agent-facing documentation in ONE folder named `agent/`:

- the project's filled session rules (`agent/AGENTS.md`) and the pack's template;
- the project's architecture instance and platform-support instance;
- the ONE-tree session ledger (`agent/docs/SESSION_STATE.md`);
- the family pack documents: the active Blueprint, `DOCUMENT_MAP.md`, `theming_system.md`, `shortcut.md`, the GUI/TUI appearance records and the pack changelog.

The project root carries only the human-facing files (`README.md`, `CHANGELOG.md`) and the build pair (`build.sh` + `build.md`). A root `AGENTS.md` MAY exist as a short pointer into `agent/`; it MUST NOT duplicate rules, and no other agent-authored document rides loose at the root. Duplicated AI documents (the same rules at the root AND in the pack folder) are prohibited — one home, one copy.

The pack carries EXACTLY ONE Blueprint file: the active revision. Historical revisions MUST NOT ride along in the folder — their content is preserved by §20's version table, and a stale copy in the folder is exactly the duplicate the one-home rule prohibits. A revision ships by REPLACING the active file (new name, new header version, one §20 history row); it never ships beside its predecessor.

## 23.12 The release source law — the family release repository by default, another repository only by the owner's assignment

Every Sakura product checks for updates against the family's ONE shared release repository by DEFAULT — **`cherryCTL/SakuraSmollApps`** (`https://github.com/cherryCTL/SakuraSmollApps`) — because that is where every product the owner builds is released. The product's remote update source (`RELEASES_LIST_URL` in the Core's release-check service) ships pointing at that repository's release-list endpoint; the shipped default is never a per-product guess, and a freshly created product needs NO release-source decision at all.

A different repository is an EXCEPTION, and the owner grants it: when the user a product is built for asks for their own repository, the owner (alone) re-points that product's constant at it, and the project's README identity-seam table records the assignment. The re-point is the single seam — no other code changes; the whole update flow (the About manual check, the update popup, the scheduled startup check) follows the constant. No agent may re-point a release source on its own initiative, and no product ships pointing at a repository the owner never assigned.

Because the default repository is SHARED, GitHub's endpoints answer for a WHOLE repository, and the newest release in it may belong to a SIBLING product. The check therefore asks the repository's release LIST (newest first, ONE bounded page — the newest hundred entries; draft and prerelease entries are never candidates) and walks it: a release belongs to THIS product only when one of its assets carries the product's AppID in its file name (§23.10 — the build system names every artifact from the product identity); a sibling product's release is SKIPPED without error, and the NEWEST release of ours decides the answer — strictly newer than the running version is an update, anything else is up to date. The walk never takes a sibling's tag for our version and never lets a sibling's newer release mask our own update sitting deeper in the list. The download takes ONLY the chosen release's own assets: the architecture-matching asset of ours first, any of ours as the fallback, a sibling product's AppImage never a candidate. Every release of a product in the shared repository MUST carry at least one of the product's own AppImage assets — a release without one is invisible to the product's check. Release tags in the shared repository SHOULD carry the product's identity (`netscope-v0.9.82`); the parser accepts both that and the bare form (`v0.9.82`).

A repository (or window) without any release of ours answers honestly (`NoReleases`); a release of ours whose tag carries no readable version is an honest error, never a guessed update; a product MAY disable the remote half entirely (`None`), and the check then answers `NotConfigured` without network traffic.

---

# 24. Multi-Frontend verification and release acceptance — mandatory

## 24.1 Architecture and single-source-of-truth tests

- [ ] GUI and TUI import the same `app-core`/Foundation contracts; neither contains copied business rules.
- [ ] Core has no dependency on Dioxus, Ratatui, Crossterm, DOM/WebView APIs or terminal escape sequences.
- [ ] GUI has no dependency on Ratatui rendering; TUI has no dependency on Dioxus/WebView runtime.
- [ ] Theme catalogue, roles, settings schema, localization messages, action registry, Find matcher and Learn content have one canonical owner each.
- [ ] One Core command produces the same domain outcome regardless of which frontend dispatched it.
- [ ] Frontends receive typed state/events; neither parses presentation strings to infer domain state.
- [ ] Concurrent GUI/TUI processes do not corrupt settings/history. Any live job sharing is implemented through an explicit tested IPC/worker contract, not assumed from a shared crate/database.
- [ ] No permanent daemon is introduced without a documented product requirement and measured idle resource budget.

## 24.2 GUI and TUI parity tests

- [ ] Every product page, panel, tab/destination, setting ID, dialog, action ID, Find category, data field and state has a complete GUI and TUI projection; no reduced page or default parity exception exists.
- [ ] GUI and TUI have identical page/destination IDs and ordering; `Ctrl+1…Ctrl+9` opens the same page ID in both.
- [ ] Both frontends invoke the same Core commands/use cases and return consistent success/failure outcomes.
- [ ] Every `shared`-scope setting renders, edits and persists in BOTH frontends; `gui_only`/`tui_only` settings have exactly one canonical editor in their owning renderer; and no product-capability setting hides behind a renderer-only scope (§21.6).
- [ ] Both use the same theme slug, Dark/Light/System mode, localization catalogue, Find records/filter categories/ranking, action IDs, key chords and Learn data.
- [ ] Every shared keyboard action has the same physical key/modifier binding and same semantic result in both frontends.
- [ ] Shared shortcuts match exactly: `Ctrl+1…Ctrl+9` destinations, `Ctrl+F` Find, `Ctrl+C` copy, `Ctrl+V` paste, `Ctrl+Q` quit, `Ctrl+0` About, `Ctrl+,` Settings, `Esc` one-level back/close, `F1` switch frontend, `Ctrl+L` language, `Ctrl+←/→` theme and `Ctrl+↑/↓` Dark/Light; `q` is the TUI quick-quit alias.
- [ ] Job state/progress/cancellation semantics are identical; renderer-specific progress visuals do not change the meaning.
- [ ] TUI-only terminal capability preferences are limited to genuine terminal renderer settings and do not replace shared settings.
- [ ] GUI and TUI About utility actions follow their documented projections (§22.17); About switching persists the new default, restarts the destination frontend and opens its Dashboard.
- [ ] `F1` immediately switches GUI ↔ TUI in both directions, makes the destination the saved default for later ordinary launches, rolls back on failed handoff and never opens Shortcuts.
- [ ] Changing Settings → General → Default Interface persists the new default and immediately switches; a failed handoff restores the previous saved value and keeps the source frontend usable.
- [ ] Product-specific pages and terminology are not copied from the reference products.

## 24.3 Ratatui/Crossterm and terminal tests

- [ ] Exact Ratatui/Crossterm pins are compatible and `cargo tree -d` shows no unintended duplicate Crossterm event backend.
- [ ] TUI launches without loading Dioxus or initializing a GUI/WebView.
- [ ] TUI renders through `TestBackend` tests for representative sizes, empty/loading/error/selected/overflow states.
- [ ] Terminal lifecycle restores raw mode, cursor, alternate screen, mouse capture and paste modes after normal exit, errors and panic tests.
- [ ] Resize events recalculate layouts; too-small terminals show an actionable compact state without panic.
- [ ] Unicode and ASCII modes both work; `NO_COLOR`, `TERM=dumb`, 16/256/true-color and redirected output are tested.
- [ ] English, Persian, mixed-direction values, grapheme width, clipping, wrapping, cursor movement and paste are tested on declared terminal emulators.
- [ ] Keyboard-only navigation works; mouse support is supplemental.
- [ ] Keyboard-layout independence is tested on terminals with Kitty Keyboard Protocol and a documented fallback is tested on terminals without it.
- [ ] SSH session operation is tested where TUI-over-SSH is a declared use case.
- [ ] TUI idle CPU, memory, redraw rate and event queue bounds are measured.

## 24.4 Launcher and portable packaging tests

- [ ] No-argument launcher uses the saved `Default Interface` setting.
- [ ] `--gui` and `--tui` override the selected default for one invocation only.
- [ ] GUI launch from desktop and terminal is verified.
- [ ] TUI launch from an existing terminal reuses that TTY; TUI launch from desktop opens a Sakura-identified terminal window with Sakura icon in Dock/taskbar and window switcher, using validated argv.
- [ ] System-terminal per-window app identity/icon is tested on Wayland and X11; if unsupported, the dedicated lightweight Sakura terminal host is used and tested without loading Dioxus.
- [ ] No-TTY TUI invocation fails clearly without writing terminal control sequences to a pipe.
- [ ] The single required Linux AppImage contains launcher, GUI, TUI, first-run Requirements screen and app-owned assets; it launches either frontend without a Rust toolchain.
- [ ] First-run Requirements screen classifies Shared/GUI/TUI requirements as Must/Recommended/Optional and shows accurate detected states.
- [ ] GUI launch/default selection is unavailable until all mandatory GUI runtime requirements pass; TUI is independently gated by its own requirements and controlling TTY.
- [ ] GUI first-run setup asks for GUI/TUI default when both are available and saves it. The TUI General selector persists the choice and immediately switches to the selected frontend; the GUI has no duplicate Settings editor.
- [ ] Requirements can be rechecked after installation and after updates that introduce new mandatory dependencies.
- [ ] GUI runtime dependencies are accurately declared/tested; TUI works without a display server.
- [ ] F1, Settings Default Interface and About Switch Interface all use the shared handoff service; F1, Settings and About persist-and-switch, and all wait for readiness and roll back safely on failure.
- [ ] About Switch to TUI/Switch to GUI launches the other frontend in the same AppImage, waits for readiness, safely restores TUI terminal state and rolls back on failure.
- [ ] Both frontend binaries, launcher, About metadata, Desktop entries and manifest show the same product version.
- [ ] Persistent settings/data/cache/credentials remain outside the AppImage and survive replacement.
- [ ] Install/Uninstall removes only app-owned artifacts from the installation manifest and preserves external downloads/user content.
- [ ] Release workflow builds all declared artifacts from one source revision and produces checksums and a manifest.

## 24.5 AI delivery report

Every AI-generated Sakura project delivery MUST report:
- which creation path was used (`starter-supplied`, `existing-project-extended`, or `blueprint-from-scratch`);
- which existing Starter/Foundation/Core capabilities and APIs were reused — and confirmation that no ready supplied capability was rebuilt, wrapped or duplicated;
- which new product Core capabilities were added;
- which GUI and TUI features were completed or remain incomplete;
- any approved frontend exceptions;
- exact Rust, Dioxus, Ratatui and Crossterm versions used;
- build/test commands and actual results;
- packaging/runtime limitations and unverified claims.

Never claim a frontend, test, terminal, distribution, AppImage or dependency is verified unless it was actually built/run/tested in the declared environment.

---



## Appendix A. GUI toolkit reference links for the Linux-first profile

These are starting references, not substitutes for the compatibility gate and build tests:

- Dioxus Desktop guide: https://dioxuslabs.com/learn/0.7/guides/platforms/desktop/
- Dioxus Desktop renderer overview/source: https://github.com/DioxusLabs/dioxus/tree/main/packages/desktop
- Linux WebKitGTK WebView runtime (dependency context only; not an application widget toolkit): https://webkitgtk.org/

GTK/Qt widget toolkit references are intentionally not listed as implementation options because §10.2 prohibits their use for Sakura application UI.

Dioxus and system WebView runtime requirements change. Verify the pinned Dioxus release, Linux Wayland/X11 behaviour, WebView dependencies, licence and packaging details when each project is created and before each deliberate family-stack upgrade. The existence of a GTK/WebKitGTK runtime dependency on Linux does not permit GTK UI code. Windows/macOS runtime checks belong to a separately authorised future port.

## Appendix B. Optional Android reference links

- Dioxus 0.7 mobile guide: https://dioxuslabs.com/learn/0.7/guides/platforms/mobile/
- Dioxus 0.7 bundling guide (desktop and mobile package types): https://dioxuslabs.com/learn/0.7/tutorial/bundle/
- Android developer tooling: https://developer.android.com/studio
- Termux OpenSSH package configuration: https://github.com/termux/termux-packages/blob/master/packages/openssh/sshd_config.patch

The cited Dioxus 0.7 bundling guide lists `.apk` as the Android package output and states that mobile signing is not handled by built-in Dioxus utilities. Re-check the exact package formats, signing workflow, Android SDK/NDK baseline and CLI flags for the project's pinned Dioxus release before shipping.

## Appendix C. TUI toolkit and terminal reference links

The TUI toolkit baseline below was checked against the official project documentation on 2026-11-10. Recheck the pinned versions, MSRV and compatibility before each deliberate dependency upgrade.

- Ratatui documentation and current crate release: https://docs.rs/ratatui/latest/ratatui/ (reviewed baseline `0.30.2`).
- Ratatui backends and Crossterm compatibility: https://www.ratatui.rs/concepts/backends/.
- Ratatui terminal and event-handler guide: https://ratatui.rs/how-to/develop-apps/terminal-and-event-handler/.
- Ratatui TestBackend and testing concepts: https://ratatui.rs/.
- Crossterm documentation and current crate release: https://docs.rs/crossterm/latest/crossterm/ (reviewed baseline `0.29.0`).
- Ratatui breaking changes/MSRV record: https://github.com/ratatui/ratatui/blob/main/BREAKING-CHANGES.md.

Ratatui does not own application keyboard/event handling; it relies on the selected backend. Crossterm version conflicts can create separate event queues and raw-mode state, so maintain one compatible Crossterm line across the workspace. See §22.1.

## Appendix D. Reference-source boundary for the terminal profile

- `RA-007` is recorded as behavioural evidence for terminal patterns (responsive layout selection, Unicode/ASCII fallback, status presentation, navigation). It is a design/behaviour reference, not a product specification to clone.
- Bash code, shell process orchestration, global mutable arrays and the source script's internal state are not approved architecture. All production implementations MUST be Rust and follow §§21–23.
- The source's numeric breakpoints are documented as observed reference values in §22.5. They are not universal fixed widths for every Sakura TUI page.
- The GUI engineering profile lives in §§10–16; the TUI engineering profile in §22. The Core, creation and parity requirements in §§21, 23 and 24 bind them together.

# End of Sakura Multi-Frontend Family Blueprint 4.7.0
