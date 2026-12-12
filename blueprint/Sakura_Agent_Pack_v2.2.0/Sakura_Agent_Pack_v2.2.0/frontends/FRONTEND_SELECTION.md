# Frontend Selection Policy

**Owner:** this document is the single authority for interpreting user requests and selecting the application's interactive frontends.

## 1. Minimum product shape

A deliverable Sakura application must include at least one interactive frontend: GUI, TUI, or both. A CLI may supplement these interfaces but cannot be the only user-facing interface. A product with neither GUI nor TUI is invalid.

The Core remains independent of all frontends and usable headlessly. The requirement for at least one frontend applies to the shipped product, not to Core tests, workers, or internal automation.

## 2. User request takes precedence

Read the user's request before choosing any frontend technology. For a new project, do not assume that a technology used by another app is mandatory. For an existing project, preserve its working frontend unless the user requests a replacement.

- If the user explicitly requests a GUI or TUI technology, use that technology for the requested frontend, provided it can meet the project's real constraints.
- Do not silently substitute a default when an explicit request is feasible.
- Do not keep the default framework as a hidden, parallel, or fallback frontend unless the user asks for multiple implementations.
- If a requested technology is not feasible, verify the specific blocker and explain it. Do not silently revert to a different framework.
- If no existing project is being extended and the user does not specify a technology, use the family defaults: Dioxus for GUI and Ratatui for TUI. These are defaults only, not mandates or an allow-list. When extending an existing project, retain its current frontend technology unless the user requests a change.

Dioxus, Ratatui, GTK, Qt, Slint, egui, Iced, Tauri, and other names are examples only. This list is not exhaustive. A suitable future GUI or TUI technology must remain selectable without changing the Core architecture.

## 3. Record the decision once in the actual project

The implementation must have one authoritative place in the product workspace that records:

- whether GUI is enabled;
- whether TUI is enabled;
- which implementation is selected for each enabled frontend;
- whether each selection came from an explicit user request or the family default.

A product may call this record `checks` or choose another suitable format. This Agent Pack intentionally provides no manifest, template, or resolver source code. The exact format and code belong to the real application's implementation and should be created only when that application is being built.

Do not scatter framework names, enable/disable decisions, or fallback rules across unrelated modules. Build, launcher, packaging, and frontend composition should consume the same resolved decision instead of maintaining competing tables.

## 4. Supported combinations

| GUI | TUI | Product behaviour |
|---|---|---|
| Enabled | Enabled | Both are clients of the same Core/API. Shared capabilities have equivalent meaning and outcomes. Use the conditional frontend-switch rule in `interaction/SHORTCUTS.md`. |
| Enabled | Disabled | GUI is the complete interactive product. Do not build or package TUI dependencies, binaries, assets, terminal setup, selector, or switch action. |
| Disabled | Enabled | TUI is the complete interactive product. Do not build or package GUI dependencies, binaries, assets, display/window setup, selector, or switch action. |
| Disabled | Disabled | Invalid deliverable product. The Core may still operate headlessly for internal use and testing. |

When both are enabled, share business logic and data contracts, not rendering code. Do not demand pixel-identical GUI and terminal presentation. When only one is enabled, do not leave a dormant second frontend in the product.

## 5. Frontend independence

Each enabled frontend is a replaceable client of the renderer-neutral Application API: it translates user input into typed requests and presents returned results, state, events, and errors. It must not own product rules or persistent-state semantics. Apply the Core/API boundaries and safe-replacement procedure in Sections 2, 5, and 6 of `ARCHITECTURE.md`; do not duplicate them here.

## 6. TUI language policy

Application-authored TUI text is English-only across the Sakura family, regardless of the operating-system locale or the selected TUI toolkit. This includes navigation, page names, settings, help, Learn content, prompts, errors, confirmations, shortcut descriptions, and update notes. A TUI does not add a locale selector, translated UI-copy branch, or application-level RTL/bidirectional layout.

This policy does not restrict user-provided data. Paths, filenames, hostnames, search text, imported records, and other user content must preserve their original Unicode text and be rendered without corruption. GUI localization remains a separate GUI concern.

## 7. Choosing an unfamiliar technology

Before selecting or replacing a technology, verify its current Rust bindings, maintenance status, licence, platform compatibility, accessibility, security posture, performance/resource use, packaging/runtime dependencies, and test facilities. Test a real minimal build/run in the target environment where possible.

Do not infer that a technology works because its name appears in this document or because another Sakura application used it. Only the technology actually selected for the project should contribute its dependencies and runtime requirements. The technology list is open, but every implementation must still comply with the family language and build boundaries in `ARCHITECTURE.md` unless the owner explicitly revises those boundaries.
