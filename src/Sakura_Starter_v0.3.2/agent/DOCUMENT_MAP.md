# SAKURA AGENT PACK — DOCUMENT MAP

**AGENT_PACK_VERSION: 1.5.0** (see `docs/AGENT_PACK_CHANGELOG.md`).

This map defines, for every document in the Agent Pack: its responsibility,
what it is the primary reference for, how the files complement each other,
which are renderer-specific, which one wins on a conflict, and exactly what
an agent must read — at session start and before each kind of change.

## 1. The Agent Pack and the Sakura Starter — one system, two halves

- **The Agent Pack** (this folder) defines the engineering standard and the
  development rules: what MUST hold for every Sakura product.
- **The Sakura Starter** is the official base project — the practical,
  runnable implementation of the family's shared capabilities (the
  Blank Project of Blueprint §23, grown from the reference product line).
- The two complement each other: **the Blueprint says what must be
  followed; the Starter shows how the shared capabilities are actually
  implemented.**
- An agent developing a Sakura product MUST examine BOTH, in that spirit.
- When a ready capability exists in the Starter, **the priority is to use
  (or narrowly extend) the Starter's existing implementation** — never to
  rebuild, wrap or duplicate it. Product-specific capabilities are the
  only thing built from scratch.
- Starter-specific rules (its approved bilingual catalogue, its concrete
  navigation system, its build system) live with the Starter and in the
  sections flagged "Starter" below — they are not general family law
  unless promoted through the Blueprint's revision workflow (§0.E.3).

## 2. Reading order — MANDATORY at the start of every session

1. `AGENTS.md` — operating rules for every assistant.
2. `agent/docs/SESSION_STATE.md` (in the PROJECT tree) — the canonical tree
   and the engineering ledger: what happened, what is pinned by tests
   (§23.11: the ledger lives in the project's `agent/` folder).
3. The active `SAKURA_FAMILY_BLUEPRINT_4.7.0.md` — the pack's ONLY
   Blueprint file (§23.11: the active revision replaces its predecessor
   in place; historical revisions never ride along — their content stays
   in the Blueprint's §20 version table).
4. `theming_system.md` — the one theme authority.
5. `shortcut.md` — the shortcut authority: the Reference Implementation
   mappings (extracted from the real registry, shipped in the Starter) are
   recorded; their promotion to family law still awaits the owner's
   standard.
6. `gui/gui_appearance.md` — the GUI renderer profile/record.
7. `tui/tui_appearance.md` — the TUI renderer profile/record.
8. `ARCHITECTURE.md` — the product architecture map (template to fill per
   project).
9. `PLATFORM_SUPPORT.md` — honest platform status rules (template to fill
   per project).
10. The project's `build.md`, and `build.sh` itself whenever the build
    process is created or changed.
11. The project's code, tests and contract batteries — always the final
    evidence of what exists.

Items 1–9 are the family standard set and are read at every session start;
items 10–11 live in each project tree. For every change, re-read the
sections that own the touched area:

| The change | Re-read |
|---|---|
| Theme / colours / appearance mode | `theming_system.md` + both appearance records |
| Shortcuts / key bindings | `shortcut.md` + Blueprint §21.4/§22.7 (+ the Starter's registry when it is the base) |
| A product capability | Blueprint (§§21, 23, 24), `ARCHITECTURE.md`, the project's contracts |
| Platform support / a port | Blueprint §0.6 + `PLATFORM_SUPPORT.md` |
| Settings | Blueprint §13 + §21.6 (scope contract) + `ARCHITECTURE.md` |
| Build / packaging / release | `build.sh`, `build.md`, Blueprint §§10.4, 14.7, 15 |
| Docs/standard themselves | `DOCUMENT_MAP.md` + `docs/AGENT_PACK_CHANGELOG.md` |

## 3. Responsibility matrix

| File | Responsibility | Primary reference for |
|---|---|---|
| `AGENTS.md` | How an assistant works: reading order, base-project protocol, changelog/release discipline, version bumping, delivery rules, UI copy rules | Agent process and delivery |
| `SAKURA_FAMILY_BLUEPRINT_4.7.0.md` | The family engineering standard: Rust-only + build-script exception, versioning policy, data/credentials, GUI/TUI profiles, parity + settings scopes, TUI language policy, the Starter/Blank rules (incl. §23.9 Showcase protocol, §23.10 AppID law, §23.11 agent-folder law + the one-blueprint rule, §23.12 release-source law — the family release repository by default), verification | Every engineering decision |
| `theming_system.md` | The theme catalogue, roles, resolver, Dark/Light/System, consumption contract | Anything colour/theme related |
| `shortcut.md` | The binding registry: the verified Reference Implementation mappings (shipped in the Starter) plus the interim rules for reuse and new registrations | Anything shortcut related |
| `gui/gui_appearance.md` | The GUI renderer profile: tokens → renderer, root-shell contract, materials, chrome, observed reference composition | GUI rendering mechanics only |
| `tui/tui_appearance.md` | The TUI renderer profile: terminal adapter, rendering model, frames, observed reference screens | TUI rendering mechanics only |
| `ARCHITECTURE.md` | Per-product architecture map template (crate layout, parity matrix, platform register, where a new feature belongs) | Product structure documentation |
| `PLATFORM_SUPPORT.md` | Per-product honest platform status template | Platform claims and verification |
| `docs/SESSION_STATE.md` | Per-product session ledger template (the ONE-tree rule) | Session continuity |
| `docs/AGENT_PACK_CHANGELOG.md` | The versioned history of THIS pack | Pack versions and rule changes |

Renderer-specific files are exactly `gui/gui_appearance.md` and
`tui/tui_appearance.md`. Everything else is family-level.

## 4. Build documentation — where the build lives

- `build.sh` (in each project root) is THE executable release orchestration
  and the family's single sanctioned Bash exception (Blueprint §10.4).
- `build.md` (beside it, in each project root) is its complete, official
  documentation: line-by-line explanation, the overall pipeline, how to
  maintain and extend the script, and what is reusable across family
  projects.
- The two MUST stay in sync: every change to `build.sh` updates `build.md`
  in the same delivery; `build.md` never documents behaviour the script
  does not have.
- A new product built on the Starter examines the Starter's build system
  first and extends it only as the product requires.

## 5. Conflict precedence

1. **The project's real code, tests and contract batteries** are the
   final evidence of what EXISTS (an agent never "fixes forward" against
   them from memory).
2. **`SAKURA_FAMILY_BLUEPRINT_4.7.0.md`** governs engineering requirements
   — a lower document may not contradict it; if one appears to, the
   Blueprint wins and the contradiction is a bug to report and fix.
3. **The central companion documents** (`theming_system.md`,
   `shortcut.md`) are authoritative inside their own domain.
4. **The renderer profiles** (`gui/gui_appearance.md`,
   `tui/tui_appearance.md`) govern only their renderer's mechanics.
5. **`AGENTS.md`** governs process (reading, versioning, delivery) and
   points into the hierarchy; it does not restate technical law.
6. A supplied **Starter/base project** is the authority on ITS OWN working
   implementation — where a family standard is not yet implemented in it,
   report the gap; do not fork the standard or silently fork the Starter.

No rule may be defined as an independent authority in two files at once.
When a rule moves homes, the old home keeps a pointer, not a copy.

## 6. Active vs historical documents

- The pack carries EXACTLY ONE Blueprint file: the active
  `SAKURA_FAMILY_BLUEPRINT_4.7.0.md`. Historical revisions (4.6.0 and
  lower) are NOT shipped — a revision replaces its predecessor in place,
  and the version history inside the Blueprint (§20) is the only record of
  what every earlier revision changed. Never read, cite or restore a
  lower-numbered blueprint file as the standard.
- The appearance records cite reference-product versions (up to its
  v1.0.0 milestone) as evidence; they record what was observed, they do
  not override the Blueprint.
- The pack's own version history is `docs/AGENT_PACK_CHANGELOG.md`; the
  products' app versions, the Blueprint version and the pack version are
  THREE separate identities (Blueprint §1.4).
