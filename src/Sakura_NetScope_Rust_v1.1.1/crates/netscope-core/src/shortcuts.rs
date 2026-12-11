//! Canonical shortcut registry — the single place every binding lives.
//!
//! The same records provide the key labels shown on the Shortcuts reference
//! page and the browser-side key listener configuration. Change a binding
//! here and it changes everywhere at once (listener, reference page, in-page
//! hints). The listener runs in the WebView capture phase. Modifier chords
//! (Ctrl/⌘ + key) work anywhere, including while an editable control has
//! focus — standard text-editing chords and IME composition stay reserved for
//! the focused control. Plain-key bindings (arrows, Enter, Esc, F5) only fire
//! when no editable control is focused, so typing never triggers them.
//!
//! v0.5.3: bindings match on the PHYSICAL KeyboardEvent.code, never on the
//! produced character, so they are keyboard-layout independent — a Persian
//! layout still triggers Ctrl+F on the same physical key as QWERTY. Labels
//! render per language from the same physical code (EN "Ctrl+F", FA
//! "کنترل + ب"), so adding a language needs no per-language binding table.

use crate::i18n::Language;
use crate::pages::AppPage;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShortcutAction {
    OpenSettings,
    /// Open the global finding menu (Ctrl+F).
    OpenSearch,
    /// v0.7.0 (Blueprint 4.1.0 §9.4): safe application shutdown (Ctrl+Q).
    QuitApplication,
    /// v0.7.0: jump to the shared About page (Ctrl+0).
    OpenAbout,
    /// Switch to the other frontend and make it the saved default (F1), using
    /// the shared §21.10 handoff. About uses the same handoff with a
    /// session-only persistence intent. The Shortcuts reference stays on its
    /// Ctrl+Shift+S chord and separate page.
    SwitchInterface,
    /// v0.7.0: paste clipboard content into the focused editable control
    /// (Ctrl+V). A no-op when no editable target exists — never Cancel/Quit.
    Paste,
    PreviousTheme,
    NextTheme,
    ToggleAppearance,
    /// v0.5.3: cycle the interface language (Ctrl+L).
    ToggleLanguage,
    TogglePrivacy,
    /// Jump directly to one of the pages, in sidebar order.
    NavigatePage {
        page: AppPage,
    },
    TogglePause,
    RefreshData,
    /// Close the finding menu, menus and dialogs, cancel a running speed test.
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
                    AppPage::Dashboard => "رفتن به داشبورد",
                    AppPage::Configs => "رفتن به پیکربندی‌ها",
                    AppPage::Mirrors => "رفتن به میرورهای لینوکس",
                    AppPage::SpeedTest => "رفتن به تست سرعت",
                    AppPage::TrafficWatch => "رفتن به ترافیک",
                    AppPage::SshControl => "رفتن به کنترل SSH",
                    AppPage::Diagnostics => "رفتن به عیب‌یابی",
                    AppPage::Settings => "رفتن به تنظیمات",
                    AppPage::Glossary => "رفتن به واژه‌نامه",
                    AppPage::Shortcuts => "رفتن به میانبرها",
                    AppPage::About => "رفتن به درباره",
                    AppPage::Uninstall => "رفتن به حذف برنامه",
                },
                crate::i18n::Language::En => match page {
                    AppPage::Dashboard => "Jump to the Dashboard page",
                    AppPage::Configs => "Jump to the Configs page",
                    AppPage::Mirrors => "Jump to the Linux mirrors page",
                    AppPage::SpeedTest => "Jump to the Speed test page",
                    AppPage::TrafficWatch => "Jump to the Traffic watch page",
                    AppPage::SshControl => "Jump to the SSH control page",
                    AppPage::Diagnostics => "Jump to the Diagnostics page",
                    AppPage::Settings => "Jump to the Settings page",
                    AppPage::Glossary => "Jump to the Glossary page",
                    AppPage::Shortcuts => "Jump to the Shortcuts page",
                    AppPage::About => "Jump to the About page",
                    // Uninstall never rides a shortcut — the label only serves
                    // defensive completeness for the enum arm.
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
/// jump to exactly these items — nothing else. (On Windows/macOS the
/// Linux-only System mirrors entry is absent, so the digits shift up.)
///
/// v0.7.0 (Blueprint 4.1.0 §9.4): this ordered list is the canonical
/// `PageRegistry` projection both frontends navigate from. The GUI Sidebar
/// and the TUI navigation panels render the same destination IDs in the
/// same order, and Ctrl+1…Ctrl+9 open the same page in both frontends.
pub fn sidebar_pages() -> Vec<AppPage> {
    let mut pages = vec![
        AppPage::Dashboard,
        AppPage::Configs,
        AppPage::SpeedTest,
        AppPage::TrafficWatch,
        AppPage::SshControl,
    ];
    if cfg!(target_os = "linux") {
        pages.insert(1, AppPage::Mirrors);
    }
    pages.extend([AppPage::Settings, AppPage::About]);
    pages
}

/// Pages reachable without a sidebar entry. v0.4.2: they no longer ride the
/// Ctrl+digit row (which is reserved for sidebar items) — each gets its own
/// dedicated Ctrl+Shift chord instead.
pub const OFFSIDEBAR_PAGES: [AppPage; 3] =
    [AppPage::Diagnostics, AppPage::Glossary, AppPage::Shortcuts];

/// Chord for one off-sidebar page: (browser code, Windows/Linux label, macOS label).
const fn offsidebar_chord(page: AppPage) -> (&'static str, &'static str, &'static str) {
    match page {
        AppPage::Diagnostics => ("KeyD", "Ctrl+Shift+D", "⌘⇧D"),
        AppPage::Glossary => ("KeyG", "Ctrl+Shift+G", "⌘⇧G"),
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
/// Source of truth for keyboard labels and WebView dispatch. v0.4.2: a
/// function instead of a const — the Ctrl+digit row is generated from the
/// platform-aware sidebar order, so Ctrl+6 is Settings on Linux (7 sidebar
/// items) and About on Windows/macOS (6 sidebar items), and Diagnostics /
/// Glossary / Shortcuts moved to their own Ctrl+Shift chords. Ctrl+S no longer
/// opens the Search overlay; only Ctrl+F does.
/// v0.5.4: the registry is built once and cached. The generated Ctrl+digit
/// bindings leak their formatted label strings; rebuilding the list on every
/// Shortcuts-page visit and test re-leaked them each time.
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
        // v0.7.0 (Blueprint 4.1.0 §9.4): the cross-frontend application
        // chords. Ctrl+Q requests a safe shutdown from either frontend;
        // Ctrl+0 opens the shared About page; Ctrl+V pastes into the focused
        // editable control (a deliberate no-op when no editable target
        // exists — it is never Cancel/Quit). F1 hands off to the other
        // frontend and saves it as the next ordinary-launch default; About
        // uses the same service without changing that preference.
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
        // v0.9.78: the F1 frontend switch is a FULL-BUILD chord — it moves
        // out of the literal into the cfg-gated push below, because a
        // single-frontend AppImage has no other frontend to hand off to
        // («این دوتا دکمه و شورتکات رو فقط برای full build میزاریم یعنی اگه
        // یه بیلد تکی انجام شد این قابلیت رو نداشته باشه»). The action enum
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
        ShortcutBinding {
            id: "pause-toggle",
            action: ShortcutAction::TogglePause,
            browser_code: "Space",
            shift: false,
            needs_modifier: true,
            text_input_allowed: true,
            label_windows_linux: "Ctrl+Space",
            label_macos: "⌘Space",
        },
        ShortcutBinding {
            id: "refresh-data-f5",
            action: ShortcutAction::RefreshData,
            browser_code: "F5",
            shift: false,
            needs_modifier: false,
            text_input_allowed: false,
            label_windows_linux: "F5",
            label_macos: "F5",
        },
        ShortcutBinding {
            id: "refresh-data-ctrl",
            action: ShortcutAction::RefreshData,
            browser_code: "KeyR",
            shift: false,
            needs_modifier: true,
            text_input_allowed: true,
            label_windows_linux: "Ctrl+R",
            label_macos: "⌘R",
        },
    ];
    // v0.9.78: the F1 frontend switch — present ONLY in the full build
    // (sakura_variant_both; see the comment at the literal above). F1 is a
    // function key, not a text-producing key: safe while an editable
    // control owns focus (it never inserts a character).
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
            // them this copies the selected row's address.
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
            // v0.5.3: the theme ring rides the arrow row — Ctrl+← / Ctrl+→
            // (the pre-0.4.2 Ctrl+[ / Ctrl+] chords retired for good).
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
            // v0.5.3: light/dark on Ctrl+↑ / Ctrl+↓ — the modifier keeps the
            // arrows free for row navigation when no modifier is held.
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
            // v0.5.3: Ctrl+L flips the interface language (EN ↔ FA).
            browser_code: "KeyL",
            shift: false,
            needs_modifier: true,
            text_input_allowed: true,
            label_windows_linux: "Ctrl+L",
            label_macos: "⌘L",
        },
        ShortcutBinding {
            id: "privacy-toggle",
            action: ShortcutAction::TogglePrivacy,
            browser_code: "KeyP",
            shift: false,
            needs_modifier: true,
            text_input_allowed: true,
            // v0.5.3: privacy back on the plain Ctrl+P mnemonic; light/dark
            // moved to the Ctrl+↑ / Ctrl+↓ pair above.
            label_windows_linux: "Ctrl+P",
            label_macos: "⌘P",
        },
    ]);
    list
}

/// Stable dispatch id for one off-sidebar page chord.
const fn offsidebar_binding_id(page: AppPage) -> &'static str {
    match page {
        AppPage::Diagnostics => "open-diagnostics",
        AppPage::Glossary => "open-glossary",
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

    /// v0.5.3: language-aware, layout-independent label rendered from the
    /// PHYSICAL key code — the same binding renders "Ctrl+F" in English and
    /// "کنترل + ب" in Persian (the glyph printed on that physical key for the
    /// Persian ISIRI 9147 layout). One definition per binding; a new language
    /// only needs a modifier word plus its key-cap glyph table in `i18n`.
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

/// v0.7.0 (Blueprint 4.1.0 §9.4): resolve the shared action for a physical
/// key chord — the single lookup both input adapters use so the key always
/// dispatches the same action ID. The GUI listener matches
/// `KeyboardEvent.code`; the TUI decodes Crossterm's physical key data onto
/// the same code vocabulary before calling this.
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
    /// Select (and scroll to) the row with this provider id or process name.
    SelectRow(String),
}

/// Only requests the given page actually understands are pushed onto the bus,
/// so stale entries never replay on a different page later. The Speed test
/// page's Escape (cancel) is handled at the app level instead.
pub fn request_allowed_for_page(page: AppPage, request: &ShortcutRequest) -> bool {
    match page {
        AppPage::Dashboard | AppPage::Configs | AppPage::Mirrors => true,
        AppPage::TrafficWatch => matches!(
            request,
            ShortcutRequest::ListUp
                | ShortcutRequest::ListDown
                | ShortcutRequest::OpenSelected
                | ShortcutRequest::CopyRowAddress
                | ShortcutRequest::Escape
                | ShortcutRequest::SelectRow(_)
        ),
        AppPage::SshControl => matches!(request, ShortcutRequest::Escape),
        // v0.9.79: the Settings page answers Esc — the Sound customize
        // sub-page returns to the settings tabs with it («بهتره این صفحه
        // شخصی‌سازی صدا با دکمهٔ esc برگرده به بخش تنظیمات»); with the
        // sub-page closed the request lands as a no-op.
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
        assert!(registry.len() >= 20);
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
                    // v0.5.3: the modifier state is part of the combination —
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
                        ShortcutAction::RefreshData
                            | ShortcutAction::OpenRowMenu
                            | ShortcutAction::ToggleAppearance
                    ),
                    "action repeated without a documented second key: {:?}",
                    binding.action
                );
            }
        }
    }

    #[test]
    fn display_labels_render_per_language_from_one_definition() {
        // v0.5.3: the label is generated from the physical key code, so the
        // SAME binding renders per-language glyphs — English "Ctrl+F" versus
        // the Persian key-cap glyph "کنترل + ب" (the letter printed on the
        // physical F key of the ISIRI 9147 layout). No per-language binding
        // tables exist anywhere in the app.
        let search = app_shortcuts()
            .into_iter()
            .find(|item| item.id == "open-search")
            .unwrap();
        assert_eq!(search.display_label(Language::En), "Ctrl+F");
        assert_eq!(search.display_label(Language::Fa), "کنترل + ب");
        let privacy = app_shortcuts()
            .into_iter()
            .find(|item| item.id == "privacy-toggle")
            .unwrap();
        assert_eq!(privacy.display_label(Language::En), "Ctrl+P");
        assert_eq!(privacy.display_label(Language::Fa), "کنترل + ح");
        let language = app_shortcuts()
            .into_iter()
            .find(|item| item.id == "language-toggle")
            .unwrap();
        assert_eq!(language.display_label(Language::En), "Ctrl+L");
        assert_eq!(language.display_label(Language::Fa), "کنترل + م");
        let diagnostics = app_shortcuts()
            .into_iter()
            .find(|item| item.id == "open-diagnostics")
            .unwrap();
        assert_eq!(diagnostics.display_label(Language::En), "Ctrl+Shift+D");
        assert_eq!(diagnostics.display_label(Language::Fa), "کنترل + شیفت + ی");
        // Symbol and function keys render identically in both languages.
        let theme_prev = app_shortcuts()
            .into_iter()
            .find(|item| item.id == "theme-previous")
            .unwrap();
        assert_eq!(theme_prev.display_label(Language::En), "Ctrl+←");
        assert_eq!(theme_prev.display_label(Language::Fa), "کنترل + ←");
    }

    #[test]
    fn plain_key_shortcuts_stay_out_of_text_fields() {
        for binding in app_shortcuts() {
            if binding.needs_modifier {
                assert!(binding.text_input_allowed, "{}", binding.id);
            } else if binding.browser_code != "Escape" {
                // Plain keys must never fire from text fields — EXCEPT
                // character-free function keys (F1 switches the frontend),
                // which cannot disturb text entry.
                let is_function_key = binding.browser_code.strip_prefix('F').is_some_and(|rest| {
                    !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit())
                });
                if !is_function_key {
                    assert!(
                        !binding.text_input_allowed,
                        "plain key {} must not fire from text fields",
                        binding.id
                    );
                }
            }
        }
    }

    #[test]
    fn navigation_digits_follow_the_sidebar_top_to_bottom() {
        // v0.4.2: Ctrl+1…Ctrl+N map ONLY to sidebar items, in the exact order
        // they appear in the left (right, RTL) panel. The digit count matches
        // the sidebar length — no digit ever lands on an off-sidebar page.
        let registry = app_shortcuts();
        let sidebar = sidebar_pages();
        let digit_bindings: Vec<&ShortcutBinding> = registry
            .iter()
            .filter(|item| item.id.starts_with("navigate-page-"))
            .collect();
        assert_eq!(digit_bindings.len(), sidebar.len());
        for (index, page) in sidebar.iter().enumerate() {
            let binding = digit_bindings
                .iter()
                .find(|item| item.id == format!("navigate-page-{}", index + 1))
                .unwrap_or_else(|| panic!("missing binding for sidebar slot {}", index + 1));
            assert_eq!(binding.action, ShortcutAction::NavigatePage { page: *page });
            assert!(binding.needs_modifier);
            assert!(!binding.shift);
        }
        // Diagnostics / Glossary / Shortcuts never ride a digit.
        for binding in digit_bindings {
            assert!(
                !matches!(
                    binding.action,
                    ShortcutAction::NavigatePage {
                        page: AppPage::Diagnostics | AppPage::Glossary | AppPage::Shortcuts
                    }
                ),
                "off-sidebar page must not own a digit: {}",
                binding.id
            );
        }
    }

    #[test]
    fn sidebar_order_matches_the_panel_layout() {
        let sidebar = sidebar_pages();
        // Linux shows System mirrors right under Dashboard; other platforms
        // skip it and the digits shift up.
        if cfg!(target_os = "linux") {
            assert_eq!(sidebar.len(), 8);
            assert_eq!(sidebar[1], AppPage::Mirrors);
            assert_eq!(sidebar[6], AppPage::Settings);
            assert_eq!(sidebar[7], AppPage::About);
        } else {
            assert_eq!(sidebar.len(), 7);
            assert_eq!(sidebar[5], AppPage::Settings);
            assert_eq!(sidebar[6], AppPage::About);
        }
        assert_eq!(sidebar[0], AppPage::Dashboard);
        // Every navigation page is either a sidebar item or off-sidebar.
        let mut all = navigation_pages();
        all.sort_by_key(|page| *page as u8);
        assert_eq!(all.len(), 11);
    }

    #[test]
    fn offsidebar_pages_have_dedicated_shift_chords() {
        let registry = app_shortcuts();
        for page in OFFSIDEBAR_PAGES {
            let id = offsidebar_binding_id(page);
            let binding = registry
                .iter()
                .find(|item| item.id == id)
                .unwrap_or_else(|| panic!("missing binding {id}"));
            assert_eq!(binding.action, ShortcutAction::NavigatePage { page });
            assert!(binding.shift, "{id} must be a Shift chord");
            assert!(binding.needs_modifier);
            assert!(binding.text_input_allowed);
            let (_, win, mac) = offsidebar_chord(page);
            assert_eq!(binding.label_windows_linux, win);
            assert_eq!(binding.label_macos, mac);
        }
        // Diagnostics is Ctrl+Shift+D — not Ctrl+6.
        let diagnostics = registry
            .iter()
            .find(|item| item.id == "open-diagnostics")
            .unwrap();
        assert_eq!(diagnostics.browser_code, "KeyD");
        assert_eq!(diagnostics.label_windows_linux, "Ctrl+Shift+D");
    }

    #[test]
    fn search_and_settings_shortcuts_are_registered() {
        // v0.5.3: the search overlay is the finding menu; only Ctrl+F opens it
        // (Ctrl+S was retired); Settings lives on Ctrl+, and the theme ring on
        // Ctrl+← / Ctrl+→.
        assert_eq!(
            label_for(ShortcutAction::OpenSearch),
            if cfg!(target_os = "macos") {
                "⌘F"
            } else {
                "Ctrl+F"
            }
        );
        assert_eq!(
            label_for(ShortcutAction::OpenSettings),
            if cfg!(target_os = "macos") {
                "⌘,"
            } else {
                "Ctrl+,"
            }
        );
        let search_keys = app_shortcuts()
            .into_iter()
            .filter(|item| item.action == ShortcutAction::OpenSearch)
            .map(|item| item.browser_code)
            .collect::<Vec<_>>();
        assert_eq!(search_keys, vec!["KeyF"]);
        let settings = app_shortcuts()
            .into_iter()
            .find(|item| item.action == ShortcutAction::OpenSettings)
            .unwrap();
        assert_eq!(settings.browser_code, "Comma");
        assert!(settings.text_input_allowed);
        let previous = app_shortcuts()
            .into_iter()
            .find(|item| item.action == ShortcutAction::PreviousTheme)
            .unwrap();
        assert_eq!(previous.label_windows_linux, "Ctrl+←");
        assert_eq!(previous.browser_code, "ArrowLeft");
        assert!(previous.text_input_allowed);
        let next = app_shortcuts()
            .into_iter()
            .find(|item| item.action == ShortcutAction::NextTheme)
            .unwrap();
        assert_eq!(next.label_windows_linux, "Ctrl+→");
        assert_eq!(next.browser_code, "ArrowRight");
    }

    #[test]
    fn theme_and_appearance_shortcuts_are_registered() {
        let registry = app_shortcuts();
        assert!(
            registry
                .iter()
                .any(|item| item.action == ShortcutAction::PreviousTheme)
        );
        assert!(
            registry
                .iter()
                .any(|item| item.action == ShortcutAction::NextTheme)
        );
        // v0.5.3: light/dark rides Ctrl+↑ / Ctrl+↓, the theme ring on
        // Ctrl+← / Ctrl+→, privacy on plain Ctrl+P and language on Ctrl+L.
        assert!(
            registry
                .iter()
                .any(|item| item.action == ShortcutAction::ToggleAppearance
                    && item.browser_code == "ArrowUp"
                    && item.needs_modifier)
        );
        assert!(
            registry
                .iter()
                .any(|item| item.action == ShortcutAction::ToggleAppearance
                    && item.browser_code == "ArrowDown"
                    && item.needs_modifier)
        );
        let privacy = registry
            .iter()
            .find(|item| item.id == "privacy-toggle")
            .unwrap();
        assert_eq!(privacy.action, ShortcutAction::TogglePrivacy);
        assert_eq!(privacy.browser_code, "KeyP");
        assert!(!privacy.shift);
        assert_eq!(privacy.label_windows_linux, "Ctrl+P");
        let language = registry
            .iter()
            .find(|item| item.id == "language-toggle")
            .unwrap();
        assert_eq!(language.action, ShortcutAction::ToggleLanguage);
        assert_eq!(language.browser_code, "KeyL");
        assert!(!language.shift);
        assert_eq!(language.label_windows_linux, "Ctrl+L");
    }

    #[test]
    fn pause_and_refresh_and_list_shortcuts_are_registered() {
        let registry = app_shortcuts();
        assert!(
            registry
                .iter()
                .any(|item| item.action == ShortcutAction::TogglePause
                    && item.browser_code == "Space")
        );
        assert!(registry
            .iter()
            .any(|item| item.action == ShortcutAction::RefreshData && item.browser_code == "F5"));
        assert!(
            registry
                .iter()
                .any(|item| item.action == ShortcutAction::RefreshData
                    && item.browser_code == "KeyR")
        );
        assert!(registry.iter().any(
            |item| item.action == ShortcutAction::ListUp && item.browser_code == "ArrowUp"
        ));
        assert!(registry.iter().any(
            |item| item.action == ShortcutAction::OpenSelected && item.browser_code == "Enter"
        ));
        assert!(
            registry.iter().any(
                |item| item.action == ShortcutAction::OpenRowMenu && item.browser_code == "F10"
            )
        );
    }

    #[test]
    fn webview_registry_is_valid_json_and_contains_all_actions() {
        let value: serde_json::Value = serde_json::from_str(&browser_bindings_json()).unwrap();
        let entries = value.as_array().unwrap();
        assert_eq!(entries.len(), app_shortcuts().len());
        // Only Ctrl+F opens the Search overlay now.
        assert!(
            entries
                .iter()
                .any(|entry| entry["id"] == "open-search" && entry["code"] == "KeyF")
        );
        assert!(
            entries
                .iter()
                .any(|entry| entry["id"] == "open-settings" && entry["code"] == "Comma")
        );
        assert!(
            entries
                .iter()
                .all(|entry| entry["mod"] == "primary" || entry["mod"] == "none")
        );
        assert!(
            entries
                .iter()
                .any(|entry| entry["id"] == "pause-toggle" && entry["code"] == "Space")
        );
        // The digit row matches the sidebar length exactly.
        let digit_entries = entries
            .iter()
            .filter(|entry| {
                entry["id"]
                    .as_str()
                    .is_some_and(|id| id.starts_with("navigate-page-"))
            })
            .count();
        assert_eq!(digit_entries, sidebar_pages().len());
        // Off-sidebar chords carry the shift flag.
        assert!(entries.iter().any(|entry| entry["id"] == "open-diagnostics"
            && entry["code"] == "KeyD"
            && entry["shift"] == serde_json::json!(true)));
    }

    #[test]
    fn page_requests_are_filtered_per_page() {
        assert!(request_allowed_for_page(
            AppPage::Dashboard,
            &ShortcutRequest::ListDown
        ));
        assert!(request_allowed_for_page(
            AppPage::Mirrors,
            &ShortcutRequest::OpenRowMenu
        ));
        assert!(!request_allowed_for_page(
            AppPage::TrafficWatch,
            &ShortcutRequest::OpenRowMenu
        ));
        assert!(request_allowed_for_page(
            AppPage::TrafficWatch,
            &ShortcutRequest::ListUp
        ));
        assert!(request_allowed_for_page(
            AppPage::TrafficWatch,
            &ShortcutRequest::SelectRow("firefox".to_string())
        ));
        assert!(request_allowed_for_page(
            AppPage::Dashboard,
            &ShortcutRequest::SelectRow("google-dns".to_string())
        ));
        assert!(!request_allowed_for_page(
            AppPage::Settings,
            &ShortcutRequest::SelectRow("x".to_string())
        ));
        assert!(request_allowed_for_page(
            AppPage::SshControl,
            &ShortcutRequest::Escape
        ));
        // v0.9.79: Settings answers Esc — the Sound customize sub-page
        // returns to the settings tabs with it.
        assert!(request_allowed_for_page(
            AppPage::Settings,
            &ShortcutRequest::Escape
        ));
        // The Speed test page cancels via the app-level handler instead.
        assert!(!request_allowed_for_page(
            AppPage::SpeedTest,
            &ShortcutRequest::Escape
        ));
    }

    #[test]
    fn cross_frontend_chords_use_one_shared_action_identity() {
        // Blueprint 4.1.0 §9.4: Ctrl+Q / Ctrl+0 / F1 / Ctrl+V carry the same
        // action ID and meaning in GUI and TUI. The physical-code resolver
        // is the single lookup both input adapters call, so the binding can
        // never fork between renderers.
        assert_eq!(
            chord_action_for("KeyQ", true),
            Some(ShortcutAction::QuitApplication)
        );
        assert_eq!(
            chord_action_for("Digit0", true),
            Some(ShortcutAction::OpenAbout)
        );
        // v0.9.96: the F1 switch chord is a FULL-BUILD affordance (v0.9.78
        // — it compiles out of single-frontend builds), so the lookup
        // resolves it there and answers nothing here.
        if crate::cli::BUILD_VARIANT == crate::cli::BuildVariant::Both {
            assert_eq!(
                chord_action_for("F1", false),
                Some(ShortcutAction::SwitchInterface)
            );
        } else {
            assert_eq!(
                chord_action_for("F1", false),
                None,
                "a single-frontend build carries no switch chord"
            );
        }
        assert_eq!(chord_action_for("KeyV", true), Some(ShortcutAction::Paste));
        assert_eq!(
            chord_action_for("KeyF", true),
            Some(ShortcutAction::OpenSearch)
        );
        assert_eq!(
            chord_action_for("Comma", true),
            Some(ShortcutAction::OpenSettings)
        );
        assert_eq!(
            chord_action_for("KeyL", true),
            Some(ShortcutAction::ToggleLanguage)
        );
        assert_eq!(
            chord_action_for("ArrowLeft", true),
            Some(ShortcutAction::PreviousTheme)
        );
        assert_eq!(
            chord_action_for("ArrowRight", true),
            Some(ShortcutAction::NextTheme)
        );
        assert_eq!(
            chord_action_for("ArrowUp", true),
            Some(ShortcutAction::ToggleAppearance)
        );
        assert_eq!(
            chord_action_for("KeyC", true),
            Some(ShortcutAction::CopyRowAddress)
        );
        // Renderer-local plain navigation never resolves: the modifier state
        // is part of the identity (plain ↑ is row navigation, Ctrl+↑ is the
        // appearance toggle), and F1 only matches without the modifier.
        assert_eq!(chord_action_for("Enter", true), None);
        assert_eq!(chord_action_for("Escape", true), None);
        assert_eq!(chord_action_for("ArrowUp", false), None);
        assert_eq!(chord_action_for("F1", true), None);
        assert_eq!(chord_action_for("KeyQ", false), None);
    }

    #[test]
    fn digit_destinations_follow_the_canonical_page_registry() {
        // Ctrl+1…Ctrl+9 open the same stable destination ID in both
        // frontends, in the exact canonical sidebar order.
        if cfg!(target_os = "linux") {
            assert_eq!(digit_destination("Digit1"), Some(AppPage::Dashboard));
            assert_eq!(digit_destination("Digit2"), Some(AppPage::Mirrors));
            assert_eq!(digit_destination("Digit7"), Some(AppPage::Settings));
            assert_eq!(digit_destination("Digit8"), Some(AppPage::About));
            assert_eq!(digit_destination("Digit9"), None);
        } else {
            assert_eq!(digit_destination("Digit1"), Some(AppPage::Dashboard));
            assert_eq!(digit_destination("Digit7"), Some(AppPage::About));
        }
        // Ctrl+0 is About through its own dedicated binding, never a digit
        // destination; unknown codes never resolve.
        assert_eq!(digit_destination("Digit0"), None);
        assert_eq!(digit_destination("KeyQ"), None);
        assert_eq!(digit_destination("Digit42"), None);
    }

    #[test]
    fn quit_and_about_labels_are_localised_from_one_definition() {
        let quit = app_shortcuts()
            .into_iter()
            .find(|item| item.id == "quit-application")
            .unwrap();
        assert_eq!(quit.display_label(Language::En), "Ctrl+Q");
        let about = app_shortcuts()
            .into_iter()
            .find(|item| item.id == "open-about")
            .unwrap();
        assert_eq!(about.display_label(Language::En), "Ctrl+0");
        assert_eq!(about.display_label(Language::Fa), "کنترل + ۰");
        // v0.9.96: the switch binding rides the FULL build only (v0.9.78);
        // its label pins exist exactly there.
        if crate::cli::BUILD_VARIANT == crate::cli::BuildVariant::Both {
            let switch_f1 = app_shortcuts()
                .into_iter()
                .find(|item| item.id == "switch-interface")
                .unwrap();
            assert_eq!(switch_f1.display_label(Language::En), "F1");
            assert_eq!(switch_f1.display_label(Language::Fa), "F1");
        } else {
            assert!(
                app_shortcuts()
                    .into_iter()
                    .all(|item| item.id != "switch-interface"),
                "a single-frontend build registers no switch binding"
            );
        }
        // F1 persists the other frontend as the next ordinary-launch default;
        // the Shortcuts reference remains on its own Ctrl+Shift+S chord.
        let shortcuts_page = app_shortcuts()
            .into_iter()
            .find(|item| item.id == "open-shortcuts-page")
            .unwrap();
        assert_eq!(shortcuts_page.browser_code, "KeyS");
        assert!(shortcuts_page.shift);
        assert!(shortcuts_page.needs_modifier);
    }
}
