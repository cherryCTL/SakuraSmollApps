//! Canonical shortcut registry — the single place every binding lives.
//!
//! The same records provide the key labels shown on the Shortcuts reference
//! page and the browser-side key listener configuration. Change a binding
//! here and it changes everywhere at once (listener, reference page, in-page
//! hints). The listener runs in the WebView capture phase. Modifier chords
//! (Ctrl/⌘ + key) work anywhere, including while an editable control has
//! focus — standard text-editing chords and IME composition stay reserved for
//! the focused control. Plain-key bindings (arrows, Enter, Esc) only fire
//! when no editable control is focused, so typing never triggers them.
//!
//! Bindings match on the PHYSICAL KeyboardEvent.code, never on the produced
//! character, so they are keyboard-layout independent — a Persian layout
//! still triggers Ctrl+F on the same physical key as QWERTY. Labels render
//! per language from the same physical code (EN "Ctrl+F", FA "کنترل + ب"),
//! so adding a language needs no per-language binding table.
//!
//! The bindings below are the SHARED action set, carried over one-to-one
//! from the family reference implementation (Sakura NetScope v1.0.0) — the
//! same physical keys, the same action ids, the same behaviours for every
//! capability the Starter ships. Product-specific actions (a music
//! player's transport keys, a monitor's pause/refresh) are added to THIS
//! registry by the product, never beside it (see `agent/shortcut.md`).

use crate::i18n::Language;
use crate::pages::AppPage;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShortcutAction {
    OpenSettings,
    /// Open the global finding menu (Ctrl+F).
    OpenSearch,
    /// Safe application shutdown (Ctrl+Q).
    QuitApplication,
    /// Jump to the shared About page (Ctrl+0).
    OpenAbout,
    /// Switch to the other frontend and make it the saved default (F1), using
    /// the shared §21.10 handoff. About uses the same handoff with a
    /// session-only persistence intent. The Shortcuts reference stays on its
    /// Ctrl+Shift+S chord and separate page.
    SwitchInterface,
    /// Paste clipboard content into the focused editable control (Ctrl+V).
    /// A no-op when no editable target exists — never Cancel/Quit.
    Paste,
    PreviousTheme,
    NextTheme,
    ToggleAppearance,
    /// Cycle the interface language (Ctrl+L).
    ToggleLanguage,
    /// Jump directly to one of the pages, in sidebar order.
    NavigatePage {
        page: AppPage,
    },
    /// Close the finding menu, menus and dialogs.
    Escape,
    ListUp,
    ListDown,
    OpenSelected,
    CopyRowAddress,
    OpenRowMenu,
}

impl ShortcutAction {
    /// Localised description for the Shortcuts reference page. Descriptions
    /// live in `crate::i18n` so every language stays complete; the binding
    /// page label (Ctrl+N) is composed there too.
    pub fn describe(&self, t: &crate::i18n::Texts) -> &'static str {
        if let ShortcutAction::NavigatePage { page } = self {
            return match t.lang {
                crate::i18n::Language::Fa => match page {
                    AppPage::Home => "رفتن به خانه",
                    AppPage::Settings => "رفتن به تنظیمات",
                    AppPage::Shortcuts => "رفتن به میانبرها",
                    AppPage::About => "رفتن به درباره",
                    // Uninstall never rides a shortcut — the label only serves
                    // defensive completeness for the enum arm.
                    AppPage::Uninstall => "رفتن به حذف برنامه",
                },
                crate::i18n::Language::En => match page {
                    AppPage::Home => "Jump to the Home page",
                    AppPage::Settings => "Jump to the Settings page",
                    AppPage::Shortcuts => "Jump to the Shortcuts page",
                    AppPage::About => "Jump to the About page",
                    AppPage::Uninstall => "Open the Uninstall page",
                },
            };
        }
        t.shortcut_description(self)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShortcutBinding {
    pub id: &'static str,
    pub action: ShortcutAction,
    /// Physical KeyboardEvent.code value. This is layout-independent.
    pub browser_code: &'static str,
    pub shift: bool,
    /// True when the binding requires the platform primary modifier
    /// (Ctrl on Windows/Linux, ⌘ on macOS). False marks plain-key bindings,
    /// which never fire while an editable control has focus (except Escape).
    pub needs_modifier: bool,
    /// Whether this application shortcut may be handled while an editable
    /// control has focus. Standard text-editing chords are still reserved.
    pub text_input_allowed: bool,
    pub label_windows_linux: &'static str,
    pub label_macos: &'static str,
}

/// Pages that appear in the sidebar, in top-to-bottom order. Ctrl+1…Ctrl+N
/// jump to exactly these items — nothing else.
///
/// This ordered list is the canonical `PageRegistry` projection both
/// frontends navigate from. The GUI Sidebar and the TUI navigation island
/// render the same destination IDs in the same order, and Ctrl+1…Ctrl+9
/// open the same page in both frontends. A product built on the Starter
/// inserts its own pages into this list; the shared Settings/About
/// destinations stay at the end.
pub fn sidebar_pages() -> Vec<AppPage> {
    vec![AppPage::Home, AppPage::Settings, AppPage::About]
}

/// Pages reachable without a sidebar entry. They do not ride the Ctrl+digit
/// row (which is reserved for sidebar items) — each gets its own dedicated
/// Ctrl+Shift chord instead.
pub const OFFSIDEBAR_PAGES: [AppPage; 1] = [AppPage::Shortcuts];

/// Chord for one off-sidebar page: (browser code, Windows/Linux label, macOS label).
const fn offsidebar_chord(page: AppPage) -> (&'static str, &'static str, &'static str) {
    match page {
        AppPage::Shortcuts => ("KeyS", "Ctrl+Shift+S", "⌘⇧S"),
        _ => ("", "", ""),
    }
}

/// Every page the Search overlay can navigate to: sidebar items first (same
/// order as the digits), then the off-sidebar pages.
pub fn navigation_pages() -> Vec<AppPage> {
    let mut pages = sidebar_pages();
    pages.extend(OFFSIDEBAR_PAGES);
    pages
}

/// One Ctrl+Digit navigation binding for a sidebar page.
fn navigation_binding(index: usize, page: AppPage) -> ShortcutBinding {
    let digit = (index + 1).to_string();
    ShortcutBinding {
        id: Box::leak(format!("navigate-page-{digit}").into_boxed_str()),
        action: ShortcutAction::NavigatePage { page },
        browser_code: Box::leak(format!("Digit{digit}").into_boxed_str()),
        shift: false,
        needs_modifier: true,
        text_input_allowed: true,
        label_windows_linux: Box::leak(format!("Ctrl+{digit}").into_boxed_str()),
        label_macos: Box::leak(format!("⌘{digit}").into_boxed_str()),
    }
}

/// Source of truth for keyboard labels and WebView dispatch. A function
/// instead of a const — the Ctrl+digit row is generated from the sidebar
/// order, so a product that inserts pages shifts the digits exactly like
/// the sidebar does. The registry is built once and cached: the generated
/// Ctrl+digit bindings leak their formatted label strings, and rebuilding
/// the list on every Shortcuts-page visit would re-leak them each time.
pub fn app_shortcuts() -> Vec<ShortcutBinding> {
    static REGISTRY: std::sync::OnceLock<Vec<ShortcutBinding>> = std::sync::OnceLock::new();
    REGISTRY.get_or_init(build_shortcut_registry).clone()
}

fn build_shortcut_registry() -> Vec<ShortcutBinding> {
    let mut list: Vec<ShortcutBinding> = vec![
        ShortcutBinding {
            id: "open-search",
            action: ShortcutAction::OpenSearch,
            browser_code: "KeyF",
            shift: false,
            needs_modifier: true,
            text_input_allowed: true,
            label_windows_linux: "Ctrl+F",
            label_macos: "⌘F",
        },
        ShortcutBinding {
            id: "open-settings",
            action: ShortcutAction::OpenSettings,
            browser_code: "Comma",
            shift: false,
            needs_modifier: true,
            text_input_allowed: true,
            label_windows_linux: "Ctrl+,",
            label_macos: "⌘,",
        },
        // The cross-frontend application chords. Ctrl+Q requests a safe
        // shutdown from either frontend; Ctrl+0 opens the shared About
        // page; Ctrl+V pastes into the focused editable control (a
        // deliberate no-op when no editable target exists — it is never
        // Cancel/Quit). F1 hands off to the other frontend and saves it as
        // the next ordinary-launch default; About uses the same service
        // without changing that preference.
        ShortcutBinding {
            id: "quit-application",
            action: ShortcutAction::QuitApplication,
            browser_code: "KeyQ",
            shift: false,
            needs_modifier: true,
            text_input_allowed: true,
            label_windows_linux: "Ctrl+Q",
            label_macos: "⌘Q",
        },
        ShortcutBinding {
            id: "open-about",
            action: ShortcutAction::OpenAbout,
            browser_code: "Digit0",
            shift: false,
            needs_modifier: true,
            text_input_allowed: true,
            label_windows_linux: "Ctrl+0",
            label_macos: "⌘0",
        },
        // The F1 frontend switch is a FULL-BUILD chord — a single-frontend
        // AppImage has no other frontend to hand off to. The action enum
        // keeps the variant (single builds simply never resolve it).
        ShortcutBinding {
            id: "paste",
            action: ShortcutAction::Paste,
            browser_code: "KeyV",
            shift: false,
            needs_modifier: true,
            // The focused control owns normal paste; the global binding only
            // matters where a frontend manages its own editable fields (TUI).
            text_input_allowed: true,
            label_windows_linux: "Ctrl+V",
            label_macos: "⌘V",
        },
    ];
    // The F1 frontend switch — present ONLY in the full build
    // (sakura_variant_both). F1 is a function key, not a text-producing
    // key: safe while an editable control owns focus (it never inserts a
    // character).
    #[cfg(sakura_variant_both)]
    list.push(ShortcutBinding {
        id: "switch-interface",
        action: ShortcutAction::SwitchInterface,
        browser_code: "F1",
        shift: false,
        needs_modifier: false,
        text_input_allowed: true,
        label_windows_linux: "F1",
        label_macos: "F1",
    });
    // Ctrl+1…Ctrl+N follow the sidebar top-to-bottom, nothing else.
    for (index, page) in sidebar_pages().into_iter().enumerate() {
        list.push(navigation_binding(index, page));
    }
    for page in OFFSIDEBAR_PAGES {
        let (code, win, mac) = offsidebar_chord(page);
        list.push(ShortcutBinding {
            id: offsidebar_binding_id(page),
            action: ShortcutAction::NavigatePage { page },
            browser_code: code,
            shift: true,
            needs_modifier: true,
            text_input_allowed: true,
            label_windows_linux: win,
            label_macos: mac,
        });
    }
    list.extend([
        ShortcutBinding {
            id: "escape",
            action: ShortcutAction::Escape,
            browser_code: "Escape",
            shift: false,
            needs_modifier: false,
            // Escape is special: it also blurs a focused text field before the
            // page-level handling runs.
            text_input_allowed: true,
            label_windows_linux: "Esc",
            label_macos: "Esc",
        },
        ShortcutBinding {
            id: "list-up",
            action: ShortcutAction::ListUp,
            browser_code: "ArrowUp",
            shift: false,
            needs_modifier: false,
            text_input_allowed: false,
            label_windows_linux: "↑",
            label_macos: "↑",
        },
        ShortcutBinding {
            id: "list-down",
            action: ShortcutAction::ListDown,
            browser_code: "ArrowDown",
            shift: false,
            needs_modifier: false,
            text_input_allowed: false,
            label_windows_linux: "↓",
            label_macos: "↓",
        },
        ShortcutBinding {
            id: "open-selected",
            action: ShortcutAction::OpenSelected,
            browser_code: "Enter",
            shift: false,
            needs_modifier: false,
            text_input_allowed: false,
            label_windows_linux: "Enter",
            label_macos: "Enter",
        },
        ShortcutBinding {
            id: "copy-row-address",
            action: ShortcutAction::CopyRowAddress,
            browser_code: "KeyC",
            shift: false,
            needs_modifier: true,
            // The WebView listener leaves Ctrl+C to focused text fields; outside
            // of them this copies the selected row's address.
            text_input_allowed: true,
            label_windows_linux: "Ctrl+C",
            label_macos: "⌘C",
        },
        ShortcutBinding {
            id: "open-row-menu",
            action: ShortcutAction::OpenRowMenu,
            browser_code: "F10",
            shift: true,
            needs_modifier: false,
            text_input_allowed: false,
            label_windows_linux: "Shift+F10",
            label_macos: "Shift+F10",
        },
        ShortcutBinding {
            id: "open-row-menu-key",
            action: ShortcutAction::OpenRowMenu,
            browser_code: "ContextMenu",
            shift: false,
            needs_modifier: false,
            text_input_allowed: false,
            label_windows_linux: "Menu",
            label_macos: "Menu",
        },
        ShortcutBinding {
            id: "theme-previous",
            action: ShortcutAction::PreviousTheme,
            // The theme ring rides the arrow row — Ctrl+← / Ctrl+→.
            browser_code: "ArrowLeft",
            shift: false,
            needs_modifier: true,
            text_input_allowed: true,
            label_windows_linux: "Ctrl+←",
            label_macos: "⌘←",
        },
        ShortcutBinding {
            id: "theme-next",
            action: ShortcutAction::NextTheme,
            browser_code: "ArrowRight",
            shift: false,
            needs_modifier: true,
            text_input_allowed: true,
            label_windows_linux: "Ctrl+→",
            label_macos: "⌘→",
        },
        ShortcutBinding {
            id: "appearance-toggle",
            action: ShortcutAction::ToggleAppearance,
            // Light/dark on Ctrl+↑ / Ctrl+↓ — the modifier keeps the arrows
            // free for row navigation when no modifier is held.
            browser_code: "ArrowUp",
            shift: false,
            needs_modifier: true,
            text_input_allowed: true,
            label_windows_linux: "Ctrl+↑",
            label_macos: "⌘↑",
        },
        ShortcutBinding {
            id: "appearance-toggle-alt",
            action: ShortcutAction::ToggleAppearance,
            browser_code: "ArrowDown",
            shift: false,
            needs_modifier: true,
            text_input_allowed: true,
            label_windows_linux: "Ctrl+↓",
            label_macos: "⌘↓",
        },
        ShortcutBinding {
            id: "language-toggle",
            action: ShortcutAction::ToggleLanguage,
            // Ctrl+L flips the interface language (EN ↔ FA).
            browser_code: "KeyL",
            shift: false,
            needs_modifier: true,
            text_input_allowed: true,
            label_windows_linux: "Ctrl+L",
            label_macos: "⌘L",
        },
    ]);
    list
}

/// Stable dispatch id for one off-sidebar page chord.
const fn offsidebar_binding_id(page: AppPage) -> &'static str {
    match page {
        AppPage::Shortcuts => "open-shortcuts-page",
        _ => "",
    }
}

impl ShortcutBinding {
    /// Platform-aware English key label ("Ctrl+F" / "⌘F").
    pub fn key_label(&self) -> &'static str {
        if cfg!(target_os = "macos") {
            self.label_macos
        } else {
            self.label_windows_linux
        }
    }

    /// Language-aware, layout-independent label rendered from the PHYSICAL
    /// key code — the same binding renders "Ctrl+F" in English and
    /// "کنترل + ب" in Persian (the glyph printed on that physical key for
    /// the Persian ISIRI 9147 layout). One definition per binding; a new
    /// language only needs a modifier word plus its key-cap glyph table in
    /// `i18n`.
    pub fn display_label(&self, lang: Language) -> String {
        let fa = matches!(lang, Language::Fa);
        let mut parts: Vec<String> = Vec::new();
        if self.needs_modifier {
            parts.push(if cfg!(target_os = "macos") {
                "⌘".to_string()
            } else if fa {
                "کنترل".to_string()
            } else {
                "Ctrl".to_string()
            });
        }
        if self.shift {
            parts.push(if fa {
                "شیفت".to_string()
            } else {
                "Shift".to_string()
            });
        }
        parts.push(crate::i18n::physical_key_glyph(self.browser_code, lang));
        if fa {
            // Persian words need breathing room around the '+' separator;
            // Latin labels stay compact ("Ctrl+F").
            parts.join(" + ")
        } else {
            parts.join("+")
        }
    }
}

/// Language-aware label for one action's primary binding (English form for
/// internal/chrome copy; the reference page uses `display_label`).
pub fn label_for(action: ShortcutAction) -> &'static str {
    let Some(binding) = app_shortcuts()
        .into_iter()
        .find(|item| item.action == action)
    else {
        return "";
    };
    if cfg!(target_os = "macos") {
        binding.label_macos
    } else {
        binding.label_windows_linux
    }
}

/// Resolve the shared action for a physical key chord — the single lookup
/// both input adapters use so the key always dispatches the same action ID.
/// The GUI listener matches `KeyboardEvent.code`; the TUI decodes
/// Crossterm's physical key data onto the same code vocabulary before
/// calling this.
///
/// `code` uses the shared physical-code vocabulary (`KeyQ`, `Digit1`,
/// `Comma`, `ArrowLeft`, `F1`, …). With the primary modifier held, only
/// modifier chords match; without it, only character-free function keys
/// match (F1). Plain navigation keys (arrows, Enter, Esc) are renderer-local
/// control navigation and never resolve here.
pub fn chord_action_for(code: &str, primary_modifier: bool) -> Option<ShortcutAction> {
    app_shortcuts()
        .into_iter()
        .find(|binding| {
            binding.browser_code == code
                && !binding.shift
                && binding.needs_modifier == primary_modifier
                && (primary_modifier || binding.text_input_allowed)
        })
        .map(|binding| binding.action)
}

/// The Ctrl+digit destination for a physical digit code (`Digit1`…`Digit9`),
/// straight from the canonical page order. `Digit0` (About) is handled by its
/// own binding, not this helper; digits past the visible sidebar have no
/// destination (they are reached through normal navigation and Find).
pub fn digit_destination(code: &str) -> Option<AppPage> {
    let rest = code.strip_prefix("Digit")?;
    if rest.len() != 1 {
        return None;
    }
    let digit: usize = rest.parse().ok()?;
    if digit == 0 {
        return None;
    }
    sidebar_pages().into_iter().nth(digit - 1)
}

/// Page-scoped keyboard requests, forwarded from the global handler to the
/// active page through the shared shortcut-bus signal. `SelectRow` is also
/// pushed by the Search overlay after it navigates to the row's page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShortcutRequest {
    ListUp,
    ListDown,
    OpenSelected,
    CopyRowAddress,
    OpenRowMenu,
    Escape,
    /// Select (and scroll to) the row with this id on the active page.
    SelectRow(String),
}

/// Only requests the given page actually understands are pushed onto the
/// bus, so stale entries never replay on a different page later.
pub fn request_allowed_for_page(page: AppPage, request: &ShortcutRequest) -> bool {
    match page {
        // The Settings page answers Esc — a product's settings sub-pages
        // return to the settings tabs with it; with no sub-page open the
        // request lands as a no-op.
        AppPage::Settings => matches!(request, ShortcutRequest::Escape),
        _ => false,
    }
}

/// Serialise only the fields needed by the WebView event listener.
pub fn browser_bindings_json() -> String {
    let bindings = app_shortcuts()
        .into_iter()
        .map(|binding| {
            serde_json::json!({
                "id": binding.id,
                "code": binding.browser_code,
                "shift": binding.shift,
                "mod": if binding.needs_modifier { "primary" } else { "none" },
                "textInputAllowed": binding.text_input_allowed,
            })
        })
        .collect::<Vec<_>>();
    serde_json::to_string(&bindings).unwrap_or_else(|_| "[]".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_has_unique_ids_and_key_combinations() {
        let registry = app_shortcuts();
        assert!(registry.len() >= 15);
        for (index, binding) in registry.iter().enumerate() {
            assert!(!binding.id.is_empty());
            assert!(!binding.browser_code.is_empty());
            assert!(!binding.label_windows_linux.is_empty());
            assert!(!binding.label_macos.is_empty());
            assert!(
                registry[..index].iter().all(|other| other.id != binding.id),
                "duplicate id {}",
                binding.id
            );
            assert!(
                registry[..index].iter().all(|other| {
                    // The modifier state is part of the combination —
                    // Ctrl+↑ (appearance) and plain ↑ (row navigation) are
                    // different chords on the same physical key.
                    other.browser_code != binding.browser_code
                        || other.shift != binding.shift
                        || other.needs_modifier != binding.needs_modifier
                }),
                "duplicate key combination for {}",
                binding.id
            );
        }
    }

    #[test]
    fn repeated_actions_only_cover_documented_second_keys() {
        let registry = app_shortcuts();
        for (index, binding) in registry.iter().enumerate() {
            if registry[..index]
                .iter()
                .any(|other| other.action == binding.action)
            {
                assert!(
                    matches!(
                        binding.action,
                        ShortcutAction::OpenRowMenu | ShortcutAction::ToggleAppearance
                    ),
                    "action repeated without a documented second key: {:?}",
                    binding.action
                );
            }
        }
    }

    #[test]
    fn display_labels_render_per_language_from_one_definition() {
        // The label is generated from the physical key code, so the SAME
        // binding renders per-language glyphs — English "Ctrl+F" versus
        // the Persian key-cap glyph "کنترل + ب" (the letter printed on the
        // physical F key of the ISIRI 9147 layout). No per-language binding
        // tables exist anywhere in the app.
        let search = app_shortcuts()
            .into_iter()
            .find(|item| item.id == "open-search")
            .unwrap();
        assert_eq!(search.display_label(Language::En), "Ctrl+F");
        assert_eq!(search.display_label(Language::Fa), "کنترل + ب");
        let language = app_shortcuts()
            .into_iter()
            .find(|item| item.id == "language-toggle")
            .unwrap();
        assert_eq!(language.display_label(Language::En), "Ctrl+L");
        assert_eq!(language.display_label(Language::Fa), "کنترل + م");
        let shortcuts_page = app_shortcuts()
            .into_iter()
            .find(|item| item.id == "open-shortcuts-page")
            .unwrap();
        assert_eq!(shortcuts_page.display_label(Language::En), "Ctrl+Shift+S");
        assert_eq!(shortcuts_page.display_label(Language::Fa), "کنترل + شیفت + س");
        // Symbol and function keys render identically in both languages.
        let theme_prev = app_shortcuts()
            .into_iter()
            .find(|item| item.id == "theme-previous")
            .unwrap();
        assert_eq!(theme_prev.display_label(Language::En), "Ctrl+←");
        assert_eq!(theme_prev.display_label(Language::Fa), "کنترل + ←");
    }

    #[test]
    fn chord_resolution_matches_physical_codes() {
        assert_eq!(
            chord_action_for("KeyF", true),
            Some(ShortcutAction::OpenSearch)
        );
        assert_eq!(
            chord_action_for("Comma", true),
            Some(ShortcutAction::OpenSettings)
        );
        assert_eq!(
            chord_action_for("Digit0", true),
            Some(ShortcutAction::OpenAbout)
        );
        assert_eq!(chord_action_for("KeyF", false), None);
        assert_eq!(chord_action_for("ArrowUp", false), None);
    }

    #[test]
    fn digit_destinations_follow_the_sidebar_order() {
        assert_eq!(digit_destination("Digit1"), Some(AppPage::Home));
        assert_eq!(digit_destination("Digit2"), Some(AppPage::Settings));
        assert_eq!(digit_destination("Digit3"), Some(AppPage::About));
        assert_eq!(digit_destination("Digit4"), None);
        assert_eq!(digit_destination("Digit0"), None);
    }

    #[test]
    fn navigation_pages_cover_every_reachable_destination() {
        let pages = navigation_pages();
        assert_eq!(pages.len(), 4);
        assert!(pages.contains(&AppPage::Home));
        assert!(pages.contains(&AppPage::Shortcuts));
        // Uninstall never rides the navigation map — its only entry point
        // is the About action row's explicit button.
        assert!(!pages.contains(&AppPage::Uninstall));
    }
}
