# Sakura Architecture and Coding Style

**Status:** normative family-wide engineering authority.  
**Scope:** every Sakura application, regardless of its selected GUI, TUI, platform adapter, storage backend, or infrastructure technology.

## 1. Core assumption: change is normal

Design every application with the expectation that a feature, module, backend, frontend, dependency, or technology may later be added, changed, removed, or completely replaced. This is not a future enhancement; it is a fundamental Sakura design constraint.

A change should remain local to the part that owns it. Updating one module must not unexpectedly break unrelated modules. Where two or more modules genuinely depend on one another's contract, update them together in one reviewed, atomic change or provide an explicit versioned compatibility boundary. Never leave a known half-migrated system.

## 2. Required architectural layers

Keep responsibilities distinct. Names and crate boundaries may vary; the boundaries and dependency direction may not.

### 2.1 Domain Core

The Core owns product meaning and rules: domain models, invariants, validation, use cases, state transitions, durable job semantics, and decisions that must be consistent regardless of presentation.

The Core must be usable without starting a GUI or TUI. It must not import or expose frontend framework types, widgets, markup trees, renderer objects, window objects, terminal drawing primitives, frontend input events, or toolkit lifecycle types. It must also avoid leaking operating-system, database, HTTP-client, or other replaceable implementation types into domain contracts.

### 2.2 Application API

Frontends and external consumers interact with the Core through one clear Application API. The API describes application intent and meaning, not presentation mechanics.

Its contracts may include typed commands, queries, outcomes, errors, events, state updates, job progress, cancellation, and lifecycle operations as required by the product. They must not expose toolkit-specific data or pre-rendered GUI/TUI content as the only representation of meaning.

Use a direct in-process API when Core and frontend share a process and that is sufficient. Use IPC/RPC only when process isolation, a persistent worker, multiple independent clients, or a separately running Core justifies it. Transport must not become a second implementation of business logic.

### 2.3 Adapters

Adapters translate between the stable Core/API contracts and replaceable technologies:

- frontend adapters connect any selected GUI, TUI, or additional client;
- platform adapters handle operating-system capabilities;
- infrastructure adapters handle storage engines, HTTP clients, process execution, credential providers, and similar external systems.

Keep dependencies for a selected technology local to its adapter. A frontend adapter must not become the owner of product rules. GUI and TUI adapters must not depend on each other.

### 2.4 Composition and launch

A composition/launcher layer wires Core services, adapters, and the selected frontend set. It may choose which adapters to start and pass dependencies into them. It must not own domain rules, persistence semantics, canonical validation, or duplicated business workflows.

## 3. Dependency direction

The dependency graph must be explicit, acyclic, and directed toward stable contracts:

- the Core does not depend on a frontend or replaceable infrastructure implementation;
- adapters depend on the Core-owned ports or Application API;
- frontends depend on the Application API, not on Core internals;
- sibling features communicate through public contracts or events, not private implementation reach-through;
- the composition layer may depend on the pieces it assembles, but those pieces must not depend back on the composition layer.

Avoid circular dependencies, hidden global state, sibling-module reach-through, broad shared mutable state, duplicated registries, and central “god modules”.

## 4. Module ownership and boundaries

Every meaningful module has one clear owner and one defined responsibility. Its boundary should make it possible to understand what may change without reading the whole application.

For each meaningful module, document as appropriate:

- its purpose and responsibilities;
- the public contract it exposes;
- its inputs, outputs, and error model;
- the state and persisted data it owns;
- direct dependencies and permitted dependency direction;
- lifecycle, concurrency, cancellation, and resource ownership;
- schema/migration obligations;
- tests that protect its contract and affected consumers.

A module does not automatically need its own Cargo crate. Use a separate crate when it creates a real independent build, dependency, security, ownership, reuse, or replacement boundary. Use ordinary Rust modules for smaller cohesive responsibilities. Modularity means clear ownership and safe replacement, not maximum file or crate count.

## 5. Safe change and replacement procedure

Before changing a module, backend, API, or technology:

1. Identify its canonical owner and inspect its existing contract.
2. Map direct and transitive consumers, including build, packaging, configuration, persisted data, migrations, tests, and documentation.
3. Classify the change as additive, compatible, or breaking.
4. Determine whether existing consumers can remain compatible.
5. If a consumer must change, migrate the owner and all affected consumers together in one reviewed, atomic change set. When separate releases are unavoidable, define an explicit versioned compatibility boundary.
6. Add or update owner-level contract tests and regression/integration tests for affected consumers.
7. Remove the old implementation and dependencies only after all consumers have moved.
8. Record migration, rollback/recovery, and temporary compatibility-layer removal conditions where relevant.

Do not hide a broken contract behind silent fallback, duplicate logic, or weakened tests. Do not update one side of a dependency while knowingly leaving the other side incompatible.

## 6. Frontend and technology replacement

A GUI or TUI is a replaceable client of the Application API. No frontend framework is mandatory and no closed allow-list exists. Dioxus, Ratatui, GTK, Qt, and other technologies are examples only; selection is governed by the user's request and the project's real language, platform, licence, accessibility, security, performance, packaging, and maintenance constraints.

Replacing a frontend should normally affect only its adapter, local dependencies, selection/registration, build and package mapping, and frontend-specific appearance/accessibility/interaction tests. It must not require rewriting the Core, Application API, domain models, business rules, or persistence contracts just because the renderer changed.

The same rule applies to infrastructure technology swaps. A database, HTTP client, operating-system integration, credential provider, or job backend should be replaceable behind its owned boundary. If the contract itself genuinely must change, follow Section 5 and migrate all affected consumers together.

The Core must not know which frontend is currently active or whether any frontend is running. Frontend switching, where applicable, is orchestration over the configured adapters, not a reason to couple Core logic to a renderer.

## 7. Rust coding style and implementation constraints

- Rust is the authored application language for domain logic, APIs, frontends, tests, networking, storage, workers, and platform integration.
- Keep non-Rust presentation files passive and declarative. CSS or an equivalent stylesheet may style a selected renderer; it must not contain application logic or business decisions.
- Do not add JavaScript/TypeScript or shell scripts for product behaviour. Every Sakura application must have exactly one project-owned Bash script named `build.sh` at the project root. This is the only shell-script exception and is mandatory for build, test, compilation, packaging, and release-artifact orchestration only. It must not contain runtime/product behaviour or act as the application's installer/uninstaller. Do not create separate per-platform build scripts or helper shell scripts; keep the central script modular through small functions and explicit dispatch.
- Prefer clear names, explicit types, small cohesive functions, and narrow public interfaces. Avoid clever control flow, magic values, unnecessary generics, speculative abstractions, and duplicated state.
- Use typed errors for expected failures. Do not turn recoverable user, filesystem, network, or platform errors into panics. Error messages should identify the failed operation and give a useful recovery path when possible.
- Keep blocking work off frontend event/render paths. Bound concurrent work and channels where relevant; define cancellation, timeout, shutdown, and ownership for long-running tasks.
- Never construct shell command strings from user input. When a process must be started, pass the executable and arguments separately through the relevant adapter and validate the inputs.
- Pin selected dependency versions in the project's dependency records. Verify compatibility, maintenance, licence, MSRV, platform support, and runtime packaging before adopting or upgrading a technology. Do not use floating `latest` dependencies in a delivered product.

## 8. Central build system (`build.sh`)

### 8.1 One entrypoint and a narrow responsibility

Every application has exactly one executable `build.sh` in the project root. It is the canonical command for developer builds and release-artifact preparation across every implemented platform. Do not create `build-linux.sh`, `build-windows.sh`, duplicate packaging scripts, or shell helpers. Keep shared steps in reusable functions and platform-specific work behind named platform dispatch functions inside this one script.

`build.sh` may perform environment checks, dependency/toolchain preparation, tests, Cargo compilation, asset validation, packaging, runtime-dependency checks, checksums, and copying finished artifacts into the release staging directory. It must not contain product/domain logic, run as part of normal application behaviour, or silently install/uninstall the app or delete user data. Installation and removal are separate platform/application lifecycle operations; see `platform/PLATFORM_SUPPORT.md`.

### 8.2 One source of build decisions

Resolve build decisions from the actual project configuration and its canonical frontend-selection and platform-target records (`checks` or their project-defined equivalents). These records must identify enabled frontends, selected implementations, approved platforms/package formats, and whether a non-default target was explicitly requested. The script must not maintain competing framework or platform registries. It must know which platform/architecture combinations are actually implemented.

Linux AppImage is the family default. Flatpak is enabled only by an explicit user request. Every non-Linux target is opt-in under `platform/PLATFORM_SUPPORT.md`; a build flag may select or narrow an approved target, but must never activate an unrequested one. A requested build variant may also narrow the enabled frontend set, but it must never compile or package a disabled frontend. Include only the selected target/frontend dependencies, binaries, assets, and runtime stack. A platform or frontend name is not supported merely because a flag exists; its toolchain, source adapters, compile path, package path, and validation must exist.

The central script should provide a simple and discoverable interface. A bare invocation may show an interactive menu when attached to a terminal; pressing Enter should use documented defaults. Explicit command-line arguments should skip the menu, and non-interactive/CI runs must never wait for input. Provide help, platform/target selection, release/debug selection, test control, and a deliberate cache-clean operation. `--yes` or an equivalent mode must accept defaults without prompting. Exact flag spellings may suit the project, but behaviour must be deterministic and documented in `build.sh` itself.

### 8.3 Shared build pipeline and platform extension

Keep the common pipeline in one place and dispatch only the platform-specific steps:

1. Resolve the project root, application identity/version, enabled frontends, build profile, requested platform, architecture, and output paths.
2. Preflight the host OS, Rust/Cargo toolchain, target triple, required native development libraries, selected frontend requirements, required assets, and available disk space. Do not demand GUI libraries for a TUI-only target or unrelated platform tools for another target.
3. Ensure required target toolchains and packaging tools are available. Prefer a valid existing system tool when suitable; otherwise reuse a verified cached copy or fetch it once. Resolve these tools before expensive tests/compilation, not as a surprise at the final packaging step.
4. Run relevant tests before compilation by default. A deliberate no-test option may exist for constrained or diagnostic builds, but a release must not silently skip required tests. Scope tests to the enabled product parts while always protecting Core contracts.
5. Compile with the locked dependency graph and the selected profile, target, features, and frontend set. Compile only the binaries required by that selection.
6. Package through the selected platform's packaging function, validate the artifact and its runtime requirements, generate checksums where applicable, and stage the finished artifact(s) in `dist/`.

Add a secondary platform only after the user explicitly requests it. Implement its real OS-facing code behind the relevant platform adapters, register the approved target in the project's canonical platform configuration, and add its required preflight, target/toolchain, compile, package, install/update integration where applicable, and verification functions to the same `build.sh`. Each entry should declare its target triple/architecture, host-build or cross-build requirements, native dependencies, selected frontends, artifact format, and checks. Reuse shared pipeline functions; do not copy the whole pipeline for each platform. For Linux, AppImage remains the default. When Flatpak is explicitly requested, add its manifest/resources and package/validation path to this same `build.sh`; do not create a separate Flatpak build script. Keep AppImage unless the user explicitly asks to replace or remove it. Do not claim a platform or package format is supported until its package and runtime path have been verified on the declared target. See `platform/PLATFORM_SUPPORT.md` for the target priority and approval gate.

The supplied NetScope `build.sh` is a concrete project-specific example, not a default platform policy or a closed family platform list. Its Windows executable and Linux-to-Windows cross-compilation are specific to that requested project; they do not authorise adding Windows to new Sakura apps without a request. Its explicit macOS retirement, AppImage-specific native/bundled modes, WebView2 handling, GTK/WebKit checks, and exact artifact names must not be copied as universal requirements. Preserve existing behaviour when extending that actual project unless the owner asks to change it; choose the appropriate target and packaging model for each other Sakura app under `platform/PLATFORM_SUPPORT.md`.

### 8.4 Reproducible compilation and release gates

Use the project's committed `Cargo.lock` and locked Cargo operations for repeatable builds. If a lockfile must be created during initial setup, make that a deliberate bootstrap step and commit the resolved lockfile; normal builds must not silently update dependency versions. Validate that the application version agrees with its canonical package/source metadata. Before a release, validate the current changelog entry against that version when the project follows the Sakura changelog policy.

Run tests before the expensive compile/package steps unless the user explicitly selects a documented skip. A successful compile alone is not proof of a working package. Validate the produced artifact's expected files, architecture, selected frontend set, executable permissions/signature where relevant, and required runtime libraries. For portable packages, check that dependencies intended to be bundled really resolve from the package; distinguish bundled dependencies from libraries deliberately provided by the target OS. Do not copy every host library indiscriminately or bundle core system libraries without a format-specific, tested reason.

Check required artwork and other assets before compilation/packaging. The supplied script checks `assets/icon.png` and `assets/custom_fonts/`; those are examples of project-owned asset checks, not mandatory assets for every application. Missing required assets should produce an actionable error or an explicit user decision, not a silently broken release.

The finished release artifact belongs in the project's `dist/` directory, which is the canonical staging location for release automation. A user-selected external output location (for example, Desktop) may receive an additional copy, but caches, intermediate AppDirs, binaries from failed builds, and temporary packaging trees must not accumulate in the project root. Name artifacts with enough identity to distinguish application version, platform, architecture, and any meaningful frontend/profile variant. Generate a checksum for release artifacts when the platform supports it.

### 8.5 Build inventory and disk-space protection

Never place Cargo downloads, compilation outputs, large downloaded toolchains, or temporary package trees in the source project. Keep them in a dedicated development inventory outside the project. The supplied script uses `/home/SakuraDevInv` when writable, falls back to `$HOME/SakuraDevInv`, and permits an explicit `SAKURA_DEV_INV` override. Preserve that simple override/fallback principle, but namespace app-owned compilation state by AppID so building one Sakura application cannot clean or overwrite another application's target directory.

A suitable family layout is:

```text
<SakuraDevInv>/
├── cargo/                         # reusable Cargo registry/index/git source cache
├── tools/<platform>/<tool-version>/ # verified, reusable external build tools
└── apps/<appid>/
    ├── target/                    # this app's CARGO_TARGET_DIR only
    ├── staging/                   # disposable package assembly area
    └── state/                     # generation key and lockfile snapshot
```

`CARGO_HOME` may use the reusable Cargo cache. `CARGO_TARGET_DIR` must be isolated per app (and the build state must distinguish target/profile/frontend/feature configurations) so one app's cleanup cannot remove another app's outputs. Versioned tool downloads should live in a stable tools cache and be reused when valid. App-specific shims or generated helper objects belong in that app's inventory, not in the source tree.

Use a generation record to identify reusable compilation state. At minimum track the app/workspace identity, Rust toolchain identity, `Cargo.lock` fingerprint, target platform/architecture, profile, enabled frontend set, and feature/build flags that alter outputs. Reuse a matching generation incrementally. When the application version changes, remove stale workspace outputs without deleting downloaded crate sources or every dependency cache. When the lockfile changes, identify changed or removed packages and prune only their stale build outputs where Cargo permits; untouched dependency artifacts should remain reusable. A full target clean is reserved for an unknown/incompatible generation, a toolchain change that invalidates outputs, a corrupt cache, or an explicit user request.

Provide a deliberate prune operation. Its normal scope should remove this app's compilation target/cache only; it must preserve the reusable Cargo download cache and verified tool downloads so the next build does not need to fetch them again. A deeper cache purge must be a separate, explicit action with clear scope and confirmation. Never use a broad `rm -rf` against the whole inventory or a shared parent as routine cleanup.

Before tests and compilation, check free space and warn early when a full build may not fit. After the build, report the size of the Cargo cache, this app's target, tools, staging, and total inventory. Configure a reasonable per-app budget/threshold and warn or prune known stale generations before storage grows without bound. The supplied script's 5 GB preflight warning and 12 GB inventory warning are examples to tune, not mandatory constants for every app.

Temporary package staging must be deterministic and disposable: clear the previous app-owned staging directory before use and remove it on normal exit, build failure, and interrupt/termination (for example, through shell traps). Never leave a complete staging tree in `/tmp` after each run.

### 8.6 Safe tool caching and offline behaviour

Download only tools required by the selected target. Store each tool under a stable, versioned cache path; validate that the cached file is executable and structurally usable before reuse. Download to a temporary `.part` file, verify it, then atomically rename it into the cache. A failed/interrupted download must not replace a previously valid cached tool. If a valid system tool is available, it may be used as a fallback. Resolve and cache all required packaging runtimes/toolchains early enough that a network error does not waste a complete test and compile run.

A warm cache should permit later builds without network access for already-resolved tools and dependencies. Provide a clear message when a first-time tool download genuinely requires the network. Do not redownload a valid tool on every invocation, and do not keep unused architectures or obsolete versions indefinitely; remove them only through an explicit, safe cache-maintenance rule.

### 8.7 Working with a supplied build script

When an existing project or uploaded `build.sh` is supplied, read the complete script before editing it. Inventory its flags, defaults, interactive/CI behaviour, supported platforms, target triples, frontend variants, preflight checks, test scope, version/changelog gates, tool downloads, cache paths, generation/prune rules, staging cleanup, packaging, dependency validation, output locations, and checksums. Treat the current script—not a summary or remembered version—as the implementation truth.

Preserve working behaviour and user-requested decisions. Add or replace platform paths through the existing central dispatch and shared functions; do not rewrite the script from scratch or remove a working target merely to simplify the file. Before delivery, at minimum perform a syntax check, verify help/argument handling and cleanup paths where safe, and report any build/package paths that could not be exercised. Keep the script readable through named functions and clearly separated sections; comments should explain non-obvious constraints, not repeat the entire implementation.

## 9. Persistence and migration safety

Persisted settings and user data are contracts, not incidental implementation details. Give each datum one canonical owner. Keep application data outside replaceable binaries/packages and separate settings, durable data, cache, temporary runtime files, and credentials.

A change to the shape or meaning of persisted data requires a schema/version strategy, migration tests, and user-data preservation. Migrations should be recoverable: prepare and validate the new representation before replacing the old one; preserve a backup or rollback route for destructive changes. Never silently downgrade to plaintext storage for secrets.

A storage backend may be replaced behind its adapter. A schema or domain-contract change must be coordinated with every affected consumer.

## 10. Testing and evidence

Tests protect boundaries, not only individual functions. A module change should include:

- unit tests for local behaviour;
- public-contract tests for its exposed interface;
- regression/integration tests for affected consumers;
- migration and user-data preservation tests when data contracts change;
- frontend adapter tests for every enabled frontend;
- parity checks for shared capabilities only when both GUI and TUI are enabled;
- a replacement-oriented check showing that an adapter can be substituted without changing the Core contract.

The Core must compile, initialize, and exercise its use cases without a display server, GUI runtime, or TTY. Dependency checks should verify that the Core does not pull in frontend or infrastructure implementation dependencies.

A successful compile does not prove runtime, packaging, installation, accessibility, or platform support. Report only tests actually run and distinguish `passed`, `failed`, `incomplete`, and `not verified`.

## 11. Avoid overengineering

Do not equate modularity with micro-crates, dynamic loading, plugin marketplaces, trait objects everywhere, or an abstraction for every type. Introduce a boundary when ownership, dependencies, lifecycle, replacement, testing, or reuse justify it. Prefer the smallest design that keeps Core independent and likely future changes local.

For frontend enablement, toolkit defaults, and user-request handling, use `frontends/FRONTEND_SELECTION.md`. For the family product philosophy, see `BLUEPRINT.md`.
