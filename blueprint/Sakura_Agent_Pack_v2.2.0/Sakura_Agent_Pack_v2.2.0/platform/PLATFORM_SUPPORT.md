# Platform Support Policy

## 1. Primary platform, package format, and opt-in targets

Linux is Sakura's primary and default platform. A new application targets Linux first and uses **AppImage as its default distribution artifact**. Add Flatpak support only when the user explicitly requests it. Do not add DEB, RPM, Snap, distro-specific packages, or another Linux distribution format unless the user asks for that format. A request for Flatpak normally adds it alongside AppImage; replace or remove AppImage only when the user explicitly asks for that change.

No non-Linux platform may be added by assumption. Secondary targets require an explicit user request and are prioritised in this order:

1. **Windows**
2. **Android**, but only when the selected application/frontend technology and required dependencies genuinely support Android.
3. **macOS**
4. **Any other platform** explicitly requested by the user.

This is a priority order for requested platform work, not permission to implement all targets. If the user requests several targets, use this order to plan and prioritise them; implement the requested scope only. If a target is technically infeasible with the selected technology or project constraints, explain the verified blocker and ask for direction instead of silently changing the requested technology or claiming support.

When no secondary platform is requested, keep the application code, dependencies, CI matrix, package definitions, and `build.sh` limited to Linux. Do not add empty adapters, placeholder targets, speculative dependencies, or unrequested platform branches. Existing working platform support in a supplied project is preserved unless the user asks to remove or replace it; this rule prevents new unrequested targets, not safe maintenance of an existing one.

For every explicitly requested secondary platform, implement the necessary platform-specific code/adapters and add its real preflight, toolchain, compile, package, and verification path to the same project-root `build.sh`. Record the approved platform/package targets once in the project's canonical configuration and make application code, CI, and `build.sh` consume the same decision. A command-line flag alone does not establish support. Detailed build architecture is owned by `ARCHITECTURE.md` Section 8.

For Linux desktop integration, prioritise Wayland. Test X11 when the product declares it supported; do not infer X11 compatibility from a successful compile. Do not assume the user has GNOME, KDE, Hyprland, a specific compositor, systemd, or a particular terminal. Detect the actual capabilities the product needs and report missing optional or required dependencies accurately.

## 2. Linux user data and credentials

Use the canonical `SakuraSuit/<app-dir-key>` identity under the user's XDG locations. `<app-dir-key>` is derived once from the AppID as `sakura_<appid>` (replace hyphens with underscores); see the identity rule in `BLUEPRINT.md`.

| Data | Linux location |
|---|---|
| Configuration | `${XDG_CONFIG_HOME:-~/.config}/SakuraSuit/<app-dir-key>/` |
| Durable application data | `${XDG_DATA_HOME:-~/.local/share}/SakuraSuit/<app-dir-key>/` |
| Cache and runtime files | `${XDG_CACHE_HOME:-~/.cache}/SakuraSuit/<app-dir-key>/` |

Keep settings, durable records, cache, temporary runtime files, credentials, and user-downloaded content separate. Replacing or updating an application must not remove persistent user data. A normal uninstall removes only the application's owned installation artifacts; it preserves settings, durable records, credentials, and downloaded/user-created content by default. Any option to delete settings or history must be a separate, explicit user choice. Never delete the shared `SakuraSuit` parent or infer ownership from a broad directory name.

Use a shared credential-store abstraction. On Linux, use an available Secret Service-compatible provider such as GNOME Keyring or KWallet. If a secure store is unavailable, fail safely or request explicit opt-in to a documented encrypted fallback. Never silently store secrets as plaintext in ordinary settings files.

## 3. Installation, update, and uninstallation

The central `build.sh` builds and packages distributable artifacts; it does not install or uninstall the application. Do not add install/remove side effects to the build script. The real application or its platform package/installer owns the installation lifecycle, using the actual project identity and platform adapter.

On Linux, prefer user-level installation unless the owner explicitly requests a system-wide install. Register only the required app-owned launcher, desktop entry, icon, command/symlink, and autostart items in their appropriate user locations. Keep an inventory of the exact paths the app created so removal can reverse those changes without guessing.

An update replaces application binaries and app-owned integration metadata only. It must preserve the user's configuration, durable data, credentials, and downloaded content. An ordinary uninstall removes the exact app-owned binaries, launcher entries, icons, symlinks, and other integration items created by that app. Preserve user data by default; offer a separate, clearly described remove-settings/data action only with explicit confirmation. Downloaded or user-created content is never removed implicitly.

Before deleting anything, resolve the exact AppID-derived paths and verify they remain inside the app's own directories. Never use broad recursive deletion against `SakuraSuit`, a shared applications directory, the user's home, or an unverified path. If an install/update/remove operation fails partway, report what changed and provide a safe recovery path. Do not claim that a package format or installation method is supported until its install, update, and uninstall behaviour has been tested.

## 4. Platform boundaries

Keep domain rules and portable data contracts separate from operating-system mechanisms. Place OS-facing operations behind small typed adapters when a product actually uses them. Examples include user paths, credential storage, notifications, process/terminal launch, file dialogs, clipboard, file/folder opening, desktop integration, autostart, appearance detection, and privileged operations.

Implement and test the Linux adapter now. Do not add speculative empty adapters or platform-specific branches throughout product logic. A future platform should be added at the platform boundary without rewriting the Core.

## 5. Requested secondary-platform implementation

A secondary-platform request must have a platform-specific scope covering the target toolchain, runtime, frontend compatibility, OS adapters, packaging, installation/update/uninstallation, credentials, data migration, and acceptance testing. Android work is conditional on genuine support from the selected technology and dependencies; do not promise an Android port merely because Rust itself is portable.

Until the full target path is verified, label it accurately as `not implemented`, `not tested`, or `planned`. Never call it supported because a dependency has bindings, a target compiles, or a build path exists. Apply the priority order and explicit-request gate from Section 1; iOS and other unlisted targets fall under “any other requested platform.”

## 6. Verification and reporting

For each claimed platform, record the actual OS/distribution baseline, architecture, toolchain, selected frontend technology, runtime dependencies, commands, date, and result. Distinguish:

- source compatibility;
- successful compilation/linking;
- interactive runtime behaviour;
- packaging and launch behaviour;
- installation/update/uninstallation;
- accessibility and input behaviour.

A compile proves only compilation. A package that starts with `--version` does not prove an interactive GUI works. A TUI render test does not prove a real terminal/PTY lifecycle. Do not overstate the evidence.

## 7. Linux integration principles

Use native user-level conventions such as XDG directories, desktop entries, portals where appropriate, system notifications, and available credential stores. Prefer Wayland-aware integrations while preserving declared X11 support. Process execution and its safety rules are owned by the platform adapters described in `ARCHITECTURE.md`.

Only include runtime dependencies for the selected frontends and features. A disabled frontend must not pull in its toolkit or runtime stack. See `frontends/FRONTEND_SELECTION.md` for selection policy and `ARCHITECTURE.md` for adapter boundaries.
