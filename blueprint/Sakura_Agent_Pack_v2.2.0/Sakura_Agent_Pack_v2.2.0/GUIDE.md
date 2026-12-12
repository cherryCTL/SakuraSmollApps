# Sakura Agent Pack — Guide

**Agent Pack version: 2.2.0**  
**Active Blueprint: `BLUEPRINT.md` (5.4.0)**

This is a documentation package for AI assistants. It describes Sakura's purpose, constraints, architecture, and working rules. It is not application source code, an executable template, or a place to create implementation files. Write code and project configuration only in the actual application workspace when implementation is requested.

## 1. Document map

| File | Authority |
|---|---|
| `BLUEPRINT.md` | Sakura's purpose, product shape, family-wide principles, and the optional supplied base-project workflow. |
| `ARCHITECTURE.md` | Modular design, Core/API boundaries, dependency rules, safe changes, technology replacement, Rust code style, and the mandatory central `build.sh` system (Section 8). |
| `GUIDE.md` | This index and the reading paths below. |
| `frontends/FRONTEND_SELECTION.md` | Frontend requirements, user-request precedence, defaults, and valid GUI/TUI combinations. |
| `interaction/SHORTCUTS.md` | Canonical action/shortcut registry and the conditional F1 rule. |
| `appearance/THEMES.md` | Canonical theme catalogue, semantic roles, and theme-resolution rules. |
| `platform/PLATFORM_SUPPORT.md` | Linux/AppImage default, Flatpak opt-in, secondary-platform priority and approval, platform boundaries, data locations, credentials, installation/update/uninstallation, and support claims. |
| `workflow/AGENT_WORKFLOW.md` | Project inspection, implementation sequence, versioning, testing, and delivery. |

## 2. Reading path

At task start, read `BLUEPRINT.md`, this `GUIDE.md`, `ARCHITECTURE.md`, and `workflow/AGENT_WORKFLOW.md`. Then load only the specialist file(s) relevant to the task. Inspect the actual project source whenever a codebase is supplied.

| Task | Read |
|---|---|
| New Sakura application | Blueprint, Architecture, workflow, frontend selection; then the relevant platform, theme, and shortcut guidance. |
| Extend or change an existing project | Architecture and workflow; inspect the actual modules, contracts, consumers, and tests being changed. |
| Add, change, remove, or replace a module/technology | Architecture first; then its owning specialist document and all affected source contracts. |
| Change build, compile, cache, target, or packaging behaviour | Architecture Section 8 and the complete current project-root `build.sh`; preserve existing working paths. |
| Add or change install/update/uninstall behaviour | Platform Support Section 3 and the actual platform installer/integration code; do not put it in `build.sh`. |
| GUI/TUI selection or replacement | Frontend selection and Architecture. |
| Shortcut or frontend-switch behaviour | Shortcuts; inspect the actual action registry in the project. |
| Theme or appearance behaviour | Themes; inspect and reuse any existing project implementation before changing it. |
| Linux integration or a requested secondary-platform port | Platform support first; then inspect and update the actual platform adapter, canonical target configuration, and `build.sh`. |

## 3. Authority and conflicts

1. The actual supplied project source and current tests establish its implementation.
2. `BLUEPRINT.md` owns family purpose and product invariants.
3. `ARCHITECTURE.md` owns implementation architecture and code style.
4. Each specialist document owns only the topic listed in the document map.
5. This Guide is navigation only; it must not duplicate technical rules.

When a rule is repeated, keep its full definition in its owning document and link to it elsewhere. If the user's explicit request conflicts with a default, the explicit request wins unless it violates a non-negotiable safety, security, or data-integrity requirement. If an existing project differs from a family rule, identify the gap and plan a safe, explicit migration rather than silently claiming compliance.

## 4. Package boundary

This package contains guidance only. It does not contain application source code, project manifests, executable scripts, or build templates. Create or modify implementation files only in the actual application workspace.
