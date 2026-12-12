# AI Agent Workflow

## 1. Session entry

- Identify the actual project workspace from the open repository, user-provided path, or supplied files. Do not assume an old absolute path.
- Read `BLUEPRINT.md`, `GUIDE.md`, `ARCHITECTURE.md`, and this workflow document.
- Load only the specialist references relevant to the requested task.
- Treat the actual project source, tests, and reproducible evidence as the truth about implementation. This Agent Pack contains guidance, not the application's source.

## 2. Before changing an existing project

1. Inspect the complete relevant project structure: workspace, crates/modules, assets, configuration, the full root `build.sh`, tests, and documentation.
2. Inventory existing features, settings, data formats, public APIs, adapters, shortcuts, installation paths, and tests related to the task.
3. Identify the canonical owner of every behaviour being changed. Search for an existing implementation before adding another.
4. Map direct and transitive consumers, including build, packaging, persisted data, migrations, diagnostics, documentation, and tests.
5. Run the relevant baseline build/tests when feasible. Record whether each result is passing, failing before the change, incomplete, or unverified.
6. Report a conflict between the family standard and the supplied project; plan the smallest safe migration. Do not silently fork around the conflict.

When an existing project is supplied, extend its real source tree. Preserve working capabilities and public contracts. Do not recreate the workspace, regenerate existing subsystems, replace dependencies, or duplicate a working feature without a concrete reason. Inspect the supplied source to confirm what exists; do not rely on assumptions or historical descriptions.

When an application implements remote update checking, use the family release repository `cherryCTL/SakuraSmollApps` as the default source. A different repository is an owner-assigned exception; do not change the source on your own initiative. Confirm the current release protocol in the actual project's update implementation before modifying it.

## 3. Implementation sequence

For a new feature:

1. Define the user problem, desired outcome, scope, domain rules, data, validation, errors, and recovery behaviour.
2. Identify whether the capability belongs to a family-wide owner or to the product. Do not promote product-specific logic without a clear reuse case.
3. Design or extend the Core contract first.
4. Implement and test the Core use case without any frontend runtime.
5. Expose the required behaviour through the Application API.
6. Add or update adapters for the enabled frontends and only the platform targets explicitly requested/approved under `platform/PLATFORM_SUPPORT.md`.
7. For a requested secondary platform, update both its platform-specific code and the central `build.sh`; do not add unrequested targets or placeholder adapters.
8. Add integration, regression, persistence, platform, and frontend interaction/render tests for the changed scope.
9. Update the owning documentation and the product changelog.

Do not implement a page first and invent its Core logic afterward. When both GUI and TUI are enabled, implement the same shared capability in both; when only one is enabled, do not create a dormant second projection.

Before changing a module or technology, follow the full change-safety procedure in `ARCHITECTURE.md`.

## 4. Language and build boundaries

Follow the Rust, styling, and dependency rules in `ARCHITECTURE.md` Section 7 and the central build-system rules in Section 8. Implementation files, project manifests, and `build.sh` belong in the real application workspace, never in this Agent Pack.

## 5. Sakura app version policy

Sakura uses a custom numeric `x.y.z` policy. Do not apply SemVer compatibility or precedence rules.

- `x` is the official-release digit. Only the owner may change it.
- `y` is the feature digit. It increases for a new capability or a change to product behaviour/appearance; when it increases, `z` resets to zero.
- `z` is the bug-fix digit. Increase it for a validated bug-fix delivery when requested by the owner.
- Increasing `x` resets `y` and `z`. Each digit may reach 999.
- A new app's first working feature release begins at `0.1.0`; `0.0.z` is reserved for scaffolding drafts.
- Alpha is `x=0` with a one-digit `y`; beta is `x=0` with a two- or three-digit `y`; `x>=1` means the owner declared an official release.

Keep an app's version consistent across source, About information, package metadata, and release artifacts. The app version, Blueprint version, and Agent Pack version are separate identities.

## 6. Product changelog and delivery

Every product version bump must update that product's `CHANGELOG.md` in the same delivery. Add the newest entry at the top. Use a bilingual title with Persian first and English second, followed by short paired `fa` and `en` bullets in the same order and with equivalent meaning. Keep entries user-facing; do not put internal field reports or test logs in the changelog.

Before delivery:

- run the relevant contract, unit, integration, and frontend tests for everything changed;
- build every enabled frontend and the actual package where the environment permits;
- report exactly which checks passed, failed, were incomplete, or were not run;
- disclose missing system libraries, unavailable hardware, network limitations, and unverified platforms;
- verify that no user data, unrelated capability, or existing working test was lost;
- state which existing APIs/capabilities were reused and which were added or replaced.

Never claim a build, runtime, test, installation, or platform result that was not actually observed.

## 7. Agent Pack maintenance

The Agent Pack itself is documentation only. Do not add product source files, implementation templates, executable scripts, or project manifests here. Keep one authoritative statement for each rule; when revising a rule, update its owner and affected links rather than copying the same instructions into several files.
