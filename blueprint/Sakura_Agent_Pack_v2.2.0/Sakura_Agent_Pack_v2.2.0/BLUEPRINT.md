BLUEPRINT_VERSION: 5.4.0
BLUEPRINT_PROFILE: SAKURA_FAMILY_CORE_FIRST

# Sakura — Family Blueprint

**Purpose of this document:** define what a Sakura application is, why the family exists, and the small set of principles every Sakura product shares. Detailed implementation guidance is mapped in `GUIDE.md`.

## 1. What Sakura is

Sakura is a family of focused personal utility applications. Its purpose is to remove recurring friction from the owner's everyday computer use: make a repeated task simpler, faster, safer, more understandable, or less mentally demanding.

Sakura is not a generic software catalogue, a feature-collection exercise, or a requirement to make every app look and behave identically. Each application exists to solve a specific, real problem. It should have a clear user, purpose, scope, and useful end-to-end workflows.

A Sakura application should:

- begin with a concrete problem and describe the user's desired outcome before screens or implementation are designed;
- complete useful workflows instead of presenting disconnected controls;
- remain focused on its own purpose and avoid unrelated features;
- prefer reliable existing tools and engines when integration is safer and more maintainable than reimplementation;
- keep the user informed and in control of important actions, destinations, credentials, background work, and destructive changes;
- be lightweight, dependable, understandable, and recoverable when something fails.

## 2. What every Sakura application contains

Every deliverable Sakura application has:

1. **One independent Rust Core** that owns the product's rules and behaviour.
2. **A stable Application API** through which other parts of the application request work and receive results.
3. **At least one interactive frontend:** a GUI, a TUI, or both. A non-interactive CLI may supplement the application but does not replace this requirement.
4. **Adapters** for the selected frontend technologies and for platform or infrastructure capabilities the product actually uses.
5. **A composition/launch layer** that connects the selected parts without becoming the owner of product logic.
6. **One central project-root `build.sh`** that is the single entrypoint for build, test, compilation, packaging, and release-artifact preparation on every implemented target.

Every Sakura application must have exactly one central `build.sh`; platform-specific build paths are added to that script rather than creating separate build scripts. Its detailed responsibilities, storage layout, cleanup rules, and boundaries are defined once in `ARCHITECTURE.md`.

`build.sh` prepares builds and distributable artifacts. It is not the application's runtime, installer, or uninstaller and must not own product behaviour or delete user data.

The Core must remain buildable, testable, initializable, and usable without a GUI or TUI being started. This headless capability is required for tests, workers, automation, diagnostics, and future clients; it does not permit a deliverable product to omit both interactive frontends.

GUI and TUI are examples of frontend types, not a closed technology list. Their selected technologies are governed by `frontends/FRONTEND_SELECTION.md`. Their architecture and code boundaries are governed by `ARCHITECTURE.md`.

## 3. Sakura's shared priorities

The engineering priority order is:

1. **Resource efficiency:** control CPU, RAM, storage, startup cost, idle activity, dependencies, background work, threads, and processes. Some applications must run well on constrained hardware.
2. **Modularity and changeability:** assume any feature, module, backend, frontend, or technology may later be added, changed, removed, or replaced.
3. **Product fitness:** build complete workflows that suit the application's actual purpose and the owner's current environment.

Correctness, security, accessibility, privacy, and data integrity are non-negotiable. They are never traded away to satisfy the priority order.

## 4. Family-wide foundations

Shared capabilities should be implemented once and reused where they make sense. Depending on the product, these may include identity and versioning, settings and persistence, appearance and themes, action/shortcut registration, search, help or learning content, About information, notifications and progress, diagnostics, installation, updates, and safe uninstallation.

This list is a set of possible family foundations, not a mandate to add every capability to every app. Include a capability only when it serves a real product need or is already supplied by a base project that the task requires preserving. Do not create empty placeholders or add a shared subsystem just because another Sakura app has one.

Every shared capability has one canonical owner. Product-specific behaviour belongs to that product. Promotion of a product feature into a family-wide capability requires evidence that it is genuinely reusable and an explicit, reviewed change to the family standard.

## 5. No-bloat and single-source-of-truth principles

Every feature, setting, action, data entity, and visible control must have a clear purpose and one canonical owner. Avoid duplicate controls, duplicated business logic, parallel registries, copied theme logic, redundant labels, and ornamental UI that adds no information.

A shared definition does not mean that every instance shares mutable state. Reusable behaviour is centralized; each instance retains its own state unless the contract explicitly defines shared state.

## 6. Platform and implementation scope

Linux is the primary and default platform for every new Sakura application. AppImage is the default Linux distribution format. Add Flatpak only when the user explicitly requests it; do not add other platforms or package formats by assumption.

Secondary platforms are opt-in and are added only after an explicit user request. Their priority is **Windows → Android (only when the selected application technology genuinely supports it) → macOS → any other requested platform**. This order prioritises requested work; it does not authorise implementing an unrequested target. A requested but infeasible target must be explained rather than silently substituted or falsely claimed as supported.

When a secondary platform is requested, implement its real platform integration and add its complete build/package path to the same project-root `build.sh`. Keep platform-specific operations behind replaceable adapters; see `platform/PLATFORM_SUPPORT.md` for the authoritative policy and `ARCHITECTURE.md` for the implementation/build rules.

Rust is the authored application language. The detailed language, coding-style, dependency, central `build.sh`, and build-storage rules are in `ARCHITECTURE.md`.

## 7. Identity, data, and versioning

Every product is named `Sakura <Product>`. Its AppID is the second word of that name, lowercased. Derive every system-facing identity slot from that one AppID: the desktop entry (`sakura-<appid>.desktop`), icon identity (`sakura-<appid>.png`), window identity, binary names, command name, and per-product directory key (`sakura_<appid>`) under the shared `SakuraSuit` parent. The directory key replaces hyphens in the AppID with underscores. Keep the product name and identity values in one canonical owner; do not hardcode competing identity strings. Renaming a product requires updating all derived slots together and verifying that two Sakura products can be installed side by side without collisions. App version and default appearance choices also have one canonical owner.

Persistent user data must live outside replaceable application binaries and packages. App updates must not erase user data. Changes to persisted formats require explicit versioning, safe migrations, and recovery planning.

Sakura uses its own numeric `x.y.z` version policy, not SemVer: `x` is owner-controlled official-release status, `y` represents feature or behaviour changes, and `z` represents bug fixes. The full rules are in `workflow/AGENT_WORKFLOW.md`.

## 8. Starting or extending an application

A task may optionally include a project file or bundle named **Sakura Starter**. It is a working Sakura application, not an empty template. Its existing Dioxus GUI and Ratatui TUI already provide shared presentation foundations such as themes, animations, menus, navigation, and reusable interface elements.

When Sakura Starter is supplied with this Agent Pack:

1. Inspect its actual project structure and read the relevant source code before changing anything.
2. Treat the supplied code as the source of truth for what already exists and how its features work.
3. Reuse and preserve its working Core, UI foundations, themes, animations, menus, shortcuts, and other existing capabilities.
4. Implement the requested product-specific functionality and connect it to the existing application. For example, for an app that accepts a link and downloads an image, add the link-input and image-download capability and integrate it into the existing interfaces; do not rebuild the theme system, animations, or menus.
5. Do not recreate, duplicate, replace, or restructure working parts without a concrete need. An explicit user request to replace a frontend or another component takes precedence; make the smallest safe replacement and preserve the Core contracts.

If no Sakura Starter or other existing project is supplied, create the application from this Blueprint and the relevant guidance. In either case, the actual project source and current tests—not a historical description—establish what is implemented.

## 9. Detailed guidance

`GUIDE.md` is the document index. It identifies the authoritative file for each topic and the specialist references needed for a task.
