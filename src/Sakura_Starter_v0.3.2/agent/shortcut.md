# SAKURA SHORTCUT REFERENCE — the family shortcut authority

**Companion central document of the Agent Pack (AGENT_PACK_VERSION 1.4.0,
binding on Blueprint 4.7.0).** This file is the SINGLE family
reference for keyboard shortcuts: the shared action registry's action IDs,
their physical keys and modifiers, their scopes, enabled conditions, and
their GUI and TUI projections.

## Current status — the reference mappings are recorded; the family law still awaits the owner's standard

The reference program (Sakura NetScope) has been examined and its real
registry extracted; those bindings now ship inside the **Sakura Starter**
(`crates/starter-core/src/shortcuts.rs` — the ONE registry both frontends
dispatch through). The tables below are the **Reference Implementation
mappings**: verified against real source, not proposals. Until the owner
reviews and approves the family shortcut standard, they bind as the
Starter's registry (every product built on the Starter inherits them
through §1 of `AGENTS.md`), but they are not yet promoted to family law —
do not treat them as a licence to rebind anything on taste.

## The shared action registry (Reference Implementation — Starter registry)

Every binding matches on the **physical key code** (keyboard-layout
independent); labels render per language from the same code (EN "Ctrl+F",
FA "کنترل + ب"). Modifier chords work while an editable control has focus
(standard text-editing chords stay reserved for the focused control); plain
keys never fire from text fields.

| Action ID | Action | Key (Win/Linux) | Key (macOS) | Scope | Behaviour | GUI projection | TUI projection |
|---|---|---|---|---|---|---|---|
| `open-search` | OpenSearch | Ctrl+F | ⌘F | global | opens/closes the Find overlay with a clean query | the finding menu overlay | the Find screen |
| `open-settings` | OpenSettings | Ctrl+, | ⌘, | global | jumps to Settings | Settings page | Settings screen |
| `quit-application` | QuitApplication | Ctrl+Q | ⌘Q | global | the safe shutdown — identical to closing the window | window close | sets the quit flag (terminal restored) |
| `open-about` | OpenAbout | Ctrl+0 | ⌘0 | global | jumps to the shared About page | About page | About screen |
| `paste` | Paste | Ctrl+V | ⌘V | global | pastes into the focused editable control; a deliberate no-op with no target (never Cancel/Quit) | WebView native paste; TUI-managed fields get the shared paste message | reads the clipboard into the focused field (settings editor, install folder prompt) |
| `switch-interface` | SwitchInterface | F1 | F1 | global, **full build only** | the shared §21.10 restart handoff to the other frontend; persists the default interface | restart switch to TUI | restart switch to GUI |
| `navigate-page-1` | NavigatePage(Home) | Ctrl+1 | ⌘1 | global | jump to the first sidebar destination | Home page | Home screen |
| `navigate-page-2` | NavigatePage(Settings) | Ctrl+2 | ⌘2 | global | jump to the second sidebar destination | Settings page | Settings screen |
| `navigate-page-3` | NavigatePage(About) | Ctrl+3 | ⌘3 | global | jump to the third sidebar destination | About page | About screen |
| `open-shortcuts-page` | NavigatePage(Shortcuts) | Ctrl+Shift+S | ⌘⇧S | global | the off-sidebar Shortcuts reference | Shortcuts page | the About page's Shortcuts sub-tab |
| `escape` | Escape | Esc | Esc | global | closes the Find overlay first, then menus/dialogs and page sub-states | overlay/dialog close; blurs a focused field | editor close, sub-tab back, one navigation pop |
| `list-up` | ListUp | ↑ | ↑ | rows, no text focus | row selection up (auto-repeat allowed) | page rows via the shortcut bus | screen rows |
| `list-down` | ListDown | ↓ | ↓ | rows, no text focus | row selection down (auto-repeat allowed) | page rows via the shortcut bus | screen rows |
| `open-selected` | OpenSelected | Enter | Enter | rows, no text focus | activates the selected row (stays native on real buttons/links in the GUI) | page rows | screen rows |
| `copy-row-address` | CopyRowAddress | Ctrl+C | ⌘C | global (focused text keeps native copy) | copies the selected row's value through the system clipboard adapter | row context | the Find result's detail; a missing clipboard reports precisely |
| `open-row-menu` | OpenRowMenu | Shift+F10 | Shift+F10 | rows, needs a selected row | opens the row's context menu | row context menu | row context (product screens) |
| `open-row-menu-key` | OpenRowMenu | Menu | Menu | rows, needs a selected row | the keyboard's menu key — same action as above | row context menu | row context (product screens) |
| `theme-previous` | PreviousTheme | Ctrl+← | ⌘← | global | steps one theme back in the catalogue ring; persists | live re-theme | live re-theme |
| `theme-next` | NextTheme | Ctrl+→ | ⌘→ | global | steps one theme forward; persists | live re-theme | live re-theme |
| `appearance-toggle` | ToggleAppearance | Ctrl+↑ | ⌘↑ | global | dark/light; from "system" it pins the opposite of the currently resolved mode | live | live |
| `appearance-toggle-alt` | ToggleAppearance | Ctrl+↓ | ⌘↓ | global | the documented second key for the same action | live | live |
| `language-toggle` | ToggleLanguage | Ctrl+L | ⌘L | global | flips the interface language (EN ↔ FA) | live language switch | **inert** in the English-only terminal (consumed, never falls through to a field) |

### Projection rules (verified in the reference implementation)

- **One registry, two decoders.** The GUI listener matches
  `KeyboardEvent.code` in the WebView capture phase; the TUI decodes
  Crossterm's physical key data onto the same code vocabulary
  (`TuiKey::shared_action` → `chord_action_for`). Same chord, same action
  ID, both frontends.
- **The Ctrl+digit row is GENERATED** from the canonical sidebar registry
  (`sidebar_pages()`); inserting a product page shifts the digits in BOTH
  frontends at once. `Ctrl+0` is About by its own binding, not the digit
  row.
- **Editable-focus rules:** modifier chords may fire while typing except
  the reserved text-editing chords (Ctrl+A/C/V/X/Z/Y); plain keys (arrows,
  Enter, Esc) never fire from a text field; Escape first blurs the focused
  GUI field; character-free function keys (F1) are safe everywhere.
- **Auto-repeat** is ignored for every binding except `list-up` /
  `list-down` (held-arrow row walking).
- **TUI-only alias:** `q`/`Q` is the terminal's quick-quit alias for
  `QuitApplication`, suppressed while a text surface owns focus; `Ctrl+C`
  is Copy while the TUI is active, never SIGINT.
- **The full-build gate:** `switch-interface` (F1) and the About switch
  button are compiled only into the `sakura_variant_both` build — a
  single-frontend AppImage carries no sibling to hand off to.

### Reference-only bindings (product-specific — NOT in the Starter)

The reference product's registry additionally carried bindings that belong
to ITS product capabilities and did not transfer: `privacy-toggle`
(Ctrl+P), `pause-toggle` (Ctrl+Space), `refresh-data` (F5 / Ctrl+R), and
its page chords for Dashboard/Configs/Mirrors/Speed test/Traffic/SSH
(Ctrl+1…8 and Ctrl+Shift+D/G). A product needing such actions registers
them in the SAME registry — never a second table, never a rebinding of a
shared key.

## Working from a supplied base project (Sakura Starter)

A product built on the Sakura Starter MUST follow the Starter's existing
shortcut system:

- reuse the Starter's action registry and its existing bindings for
  existing actions — never rebind them;
- register every NEW product action in the SAME shared action-registry
  system (one registration, consumed by both frontends), choosing bindings
  consistent with the Starter's existing conventions;
- shortcut hints, footers and the Shortcuts reference page must be
  GENERATED from that registry — never hand-written beside it.

## What this file will contain once the owner's standard is approved

- The promotion (or re-cut) of the Reference Implementation table above
  into the family-law action-ID table.
- The layout-independence rules' final wording (physical-key dispatch,
  Kitty Keyboard Protocol where available, documented fallbacks).
- The process for adding, changing or retiring a binding.
