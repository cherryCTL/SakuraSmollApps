# Shortcuts and Action Registry

## 1. One canonical action registry

When an application has keyboard shortcuts or shared actions, maintain one canonical action registry. Each action has a stable identifier, purpose, scope, and active binding(s). Every enabled frontend projects the same action meaning into its own input system; do not maintain competing shortcut tables.

Generate shortcut hints and help from this registry, or keep them synchronized with it. A page or component must not invent its own binding.

## 2. Conditional frontend switch

The `switch-interface` action is required only when both GUI and TUI are enabled:

- Bind `switch-interface` to **F1** in the application's canonical shortcuts/action file.
- Expose the action in both frontends.
- Switch through the shared frontend handoff/composition layer; do not put frontend switching logic in the Core.
- F1 must perform the switch directly, not open a shortcuts/help page.

When only one frontend is enabled, omit the switch action, F1 binding, default-frontend selector, handoff UI, and cross-frontend switch service. Do not reserve or intercept F1 for frontend switching in a single-frontend application.

## 3. Adding shortcuts

Choose bindings that fit the target operating system, frontend, and focused control. Preserve standard text-editing behaviour. Avoid conflicting bindings, and declare whether an action is shared, GUI-only, or TUI-only. When both frontends exist, keep action identifiers and outcomes consistent even when their visual presentations differ.
