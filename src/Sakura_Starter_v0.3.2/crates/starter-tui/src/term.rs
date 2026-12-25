//! Terminal lifecycle, event reading and key decoding (Blueprint §22.2).
//!
//! One RAII guard owns raw mode, the alternate screen, the hidden cursor and
//! the Kitty keyboard-enhancement flags; every exit path (normal, error,
//! panic through the installed hook) restores the user's shell. The event
//! reader translates Crossterm events into frontend-neutral `TuiKey`s and
//! applies the reference's repeat gate so held navigation keys repeat at a
//! capped rate while one-shot actions stay one-shot.

use crossterm::event::{
    DisableBracketedPaste, EnableBracketedPaste, KeyCode, KeyEvent, KeyEventKind, KeyModifiers,
    KeyboardEnhancementFlags, PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use crossterm::{execute, style::Print};
use std::io;
use std::time::{Duration, Instant};

use crate::keyboard::physical;

/// A decoded, frontend-neutral key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TuiKey {
    Char(char),
    /// Ctrl + letter/punctuation — the shared application chords decoded
    /// onto the same physical-code vocabulary the GUI listener uses.
    Ctrl(char),
    /// Ctrl + digit (0-9) — page destinations and About.
    CtrlDigit(u8),
    /// Ctrl + arrow — theme/appearance chords.
    CtrlArrow(ArrowDir),
    Up,
    Down,
    Left,
    Right,
    Enter,
    Esc,
    Tab,
    BackTab,
    Space,
    Backspace,
    Delete,
    Insert,
    Home,
    End,
    PageUp,
    PageDown,
    F(u8),
}

/// The four arrow directions (Ctrl+arrow chords).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrowDir {
    Up,
    Down,
    Left,
    Right,
}

impl TuiKey {
    /// The shared physical-code identity (the `KeyboardEvent.code`
    /// vocabulary) for the modifier chords. `None` for renderer-local plain
    /// keys — those never enter the shared registry lookup.
    pub fn browser_code(&self) -> Option<&'static str> {
        match self {
            Self::F(number) => match number {
                // v0.8.0: F1 is the shared frontend-switch chord — a
                // character-free function key, so it resolves through the
                // same registry the GUI listener uses. Other F-keys stay
                // renderer-local until a shared binding needs them.
                1 => Some("F1"),
                _ => None,
            },
            Self::Ctrl(character) => match character {
                // v0.9.7: Ctrl+Space is the shared pause chord — the space
                // key's physical code, not a character code.
                ' ' => Some("Space"),
                ',' => Some("Comma"),
                '.' => Some("Period"),
                '/' => Some("Slash"),
                '-' => Some("Minus"),
                '=' => Some("Equal"),
                '[' => Some("BracketLeft"),
                ']' => Some("BracketRight"),
                ';' => Some("Semicolon"),
                '\'' => Some("Quote"),
                '`' => Some("Backquote"),
                other => {
                    if other.is_ascii_alphabetic() {
                        // The leaked uppercase letter is a compile-time-known
                        // single ASCII char; leak once per distinct value.
                        Some(Box::leak(
                            format!("Key{}", other.to_ascii_uppercase()).into_boxed_str(),
                        ))
                    } else {
                        None
                    }
                }
            },
            Self::CtrlDigit(digit) => Some(match digit {
                0 => "Digit0",
                1 => "Digit1",
                2 => "Digit2",
                3 => "Digit3",
                4 => "Digit4",
                5 => "Digit5",
                6 => "Digit6",
                7 => "Digit7",
                8 => "Digit8",
                _ => "Digit9",
            }),
            Self::CtrlArrow(direction) => Some(match direction {
                ArrowDir::Up => "ArrowUp",
                ArrowDir::Down => "ArrowDown",
                ArrowDir::Left => "ArrowLeft",
                ArrowDir::Right => "ArrowRight",
            }),
            _ => None,
        }
    }

    /// Resolve the shared registry action for this chord (Blueprint 4.1.0
    /// §9.4: both input adapters translate native events into the same
    /// `ShortcutBinding`/`ShortcutAction` registry).
    ///
    /// v0.8.0: character-free function keys (F1) are also resolved through
    /// the registry's no-modifier lookup — the same `chord_action_for(code,
    /// false)` path the GUI's plain-key handling takes — so the frontend
    /// switch can never fork between renderers. The no-modifier lookup is
    /// guarded by `text_input_allowed`, so navigation keys (plain
    /// arrows/Enter, F5) never resolve here.
    pub fn shared_action(&self) -> Option<sakura_starter_core::shortcuts::ShortcutAction> {
        let code = self.browser_code()?;
        sakura_starter_core::shortcuts::chord_action_for(code, true)
            .or_else(|| sakura_starter_core::shortcuts::chord_action_for(code, false))
    }
}

/// Terminal sizes/layout state shared with the renderer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TerminalSize {
    pub cols: u16,
    pub rows: u16,
}

/// The RAII terminal lifecycle guard.
pub struct TerminalGuard {
    active: bool,
}

impl TerminalGuard {
    /// Enter raw mode + the alternate screen, hide the cursor and request the
    /// Kitty keyboard enhancements (disambiguation, event types, alternate
    /// keys, all-keys reporting). Unsupported terminals ignore the request.
    pub fn enter() -> io::Result<Self> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        let enhancement = KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
            | KeyboardEnhancementFlags::REPORT_EVENT_TYPES
            | KeyboardEnhancementFlags::REPORT_ALTERNATE_KEYS
            | KeyboardEnhancementFlags::REPORT_ALL_KEYS_AS_ESCAPE_CODES;
        execute!(
            stdout,
            EnterAlternateScreen,
            PushKeyboardEnhancementFlags(enhancement),
            EnableBracketedPaste,
            crossterm::cursor::Hide
        )?;
        Ok(Self { active: true })
    }

    /// Restore the terminal exactly (called on every exit path).
    pub fn leave(&mut self) {
        if !self.active {
            return;
        }
        self.active = false;
        let mut stdout = io::stdout();
        let _ = execute!(
            stdout,
            DisableBracketedPaste,
            PopKeyboardEnhancementFlags,
            crossterm::cursor::Show,
            LeaveAlternateScreen
        );
        let _ = disable_raw_mode();
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        self.leave();
    }
}

/// The reference's repeat gate: held navigation/theme keys auto-repeat at a
/// capped rate; every other action is one-shot until a different key or a
/// release event arrives.
#[derive(Default)]
pub struct RepeatGate {
    last_key: Option<TuiKey>,
    last_processed: Option<Instant>,
}

impl RepeatGate {
    /// Quiet period after which a same-key press counts as a fresh action.
    const RESET_AFTER: Duration = Duration::from_millis(350);

    fn is_repeatable(key: &TuiKey) -> bool {
        matches!(
            key,
            TuiKey::Up
                | TuiKey::Down
                | TuiKey::Left
                | TuiKey::Right
                | TuiKey::Home
                | TuiKey::End
                | TuiKey::PageUp
                | TuiKey::PageDown
                | TuiKey::Char('k')
                | TuiKey::Char('K')
                | TuiKey::Char('j')
                | TuiKey::Char('J')
                | TuiKey::Char('h')
                | TuiKey::Char('H')
                | TuiKey::Char('l')
                | TuiKey::Char('L')
                | TuiKey::Char('+')
                | TuiKey::Char('=')
                | TuiKey::Char('-')
                | TuiKey::Char('_')
                // v0.7.0: the shared theme/appearance chords (Ctrl+←/→ and
                // Ctrl+↑/↓) repeat while held, like the arrows they ride on.
                | TuiKey::CtrlArrow(_)
        )
    }

    fn delay_for(key: &TuiKey) -> Duration {
        match key {
            TuiKey::CtrlArrow(_) => Duration::from_millis(140),
            _ => Duration::from_millis(85),
        }
    }

    /// Returns `true` when the key event should be processed.
    pub fn process(&mut self, key: TuiKey, kind: KeyEventKind) -> bool {
        if kind == KeyEventKind::Release {
            // Explicit release ends the held-key state.
            if self.last_key == Some(key) {
                self.last_key = None;
            }
            return false;
        }
        let now = Instant::now();
        // A quiet gap means the previous key was genuinely released — a new
        // press is a fresh action, not an auto-repeat (the reference clears
        // the held key on every read timeout for the same reason).
        if let Some(last) = self.last_processed {
            if now.duration_since(last) > Self::RESET_AFTER {
                self.last_key = None;
            }
        }
        if self.last_key == Some(key) {
            if !Self::is_repeatable(&key) {
                return false;
            }
            if let Some(last) = self.last_processed {
                if now.duration_since(last) < Self::delay_for(&key) {
                    return false;
                }
            }
            self.last_processed = Some(now);
            return true;
        }
        self.last_key = Some(key);
        self.last_processed = Some(now);
        true
    }

    /// v0.9.96: the TEXT-SURFACE twin — plain characters pass ungated.
    /// The v0.9.4 gate treats a second identical non-navigation press within
    /// `RESET_AFTER` as an auto-repeat and drops it, which is exactly right
    /// for actions (a held Enter must not fire twice) and exactly WRONG for
    /// typing: a fast double letter ("happy", "apple", a typed path) is two
    /// genuine presses, and the field was eating the second one. While an
    /// editable surface owns focus, only the navigation family keeps the
    /// held-key rhythm (a Find field still scrolls its results with held
    /// arrows); every other key is a fresh character.
    pub fn process_while_editing(&mut self, key: TuiKey, kind: KeyEventKind) -> bool {
        if !Self::is_repeatable(&key) {
            return kind != KeyEventKind::Release;
        }
        self.process(key, kind)
    }
}

/// The reader-side event: a key press, a resize, or a paste (unused for
/// layout, accepted defensively).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TuiEvent {
    Key(TuiKey),
    Resize(TerminalSize),
    Paste(String),
    FocusGained,
    FocusLost,
}

/// The digit a character represents across the digit scripts a keyboard
/// layout can report: ASCII `0-9`, the Extended Arabic-Indic digits
/// `۰-۹` (U+06F0…) and the Arabic-Indic digits `٠-٩` (U+0660…). The Ctrl
/// chords are layout-independent through the kitty protocol's key reporting,
/// but layouts that report the PRODUCED character (Persian ISIRI 9147)
/// deliver the layout's own digit — the physical digit row is still the
/// digit row, so the chord's meaning is preserved.
fn digit_value(character: char) -> Option<u8> {
    match character {
        '0'..='9' => Some(character as u8 - b'0'),
        '\u{06F0}'..='\u{06F9}' => Some((character as u32 - 0x06F0) as u8), // ۰-۹
        '\u{0660}'..='\u{0669}' => Some((character as u32 - 0x0660) as u8), // ٠-٩
        _ => None,
    }
}

/// Translate a Crossterm key event into the neutral key model.
pub fn decode_key(event: KeyEvent) -> Option<TuiKey> {
    // The shared application chords (Blueprint 4.1.0 §9.4/§22.7): every
    // Ctrl combination decodes onto the physical-code vocabulary and is
    // resolved through the shared action registry by the caller. Ctrl+C is
    // Copy and Ctrl+V is Paste while the TUI is active — never SIGINT,
    // cancel or quit.
    let significant =
        KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SUPER | KeyModifiers::META;
    if event.modifiers.contains(KeyModifiers::CONTROL)
        && !event
            .modifiers
            .intersects(KeyModifiers::ALT | KeyModifiers::SUPER | KeyModifiers::META)
    {
        return Some(match event.code {
            // v0.9.7: Ctrl+3 arrives as `Esc + Ctrl` on terminals that
            // report modifier chords by the C0 control code they legacy-send
            // (Ctrl+3 IS the ESC control code, 27). Terminals following the
            // kitty protocol's key-codepoint convention never send this for
            // anything else — Ctrl+[ is `CSI 91;5u` there — so the alias is
            // safe and restores the Ctrl+3 page destination on those
            // terminals (it previously fell through and was dropped).
            KeyCode::Esc => TuiKey::CtrlDigit(3),
            KeyCode::Char(character) => {
                // v0.9.91: the layout tables — the chord rides the
                // PHYSICAL key, so a Persian-layout `d` (produced `ی`)
                // still lands on Ctrl+D (the kitty base-layout key is
                // not surfaced by crossterm; the xkb tables are).
                let character = physical(character);
                if let Some(digit) = digit_value(character) {
                    TuiKey::CtrlDigit(digit)
                } else {
                    TuiKey::Ctrl(character.to_ascii_lowercase())
                }
            }
            KeyCode::Up => TuiKey::CtrlArrow(ArrowDir::Up),
            KeyCode::Down => TuiKey::CtrlArrow(ArrowDir::Down),
            KeyCode::Left => TuiKey::CtrlArrow(ArrowDir::Left),
            KeyCode::Right => TuiKey::CtrlArrow(ArrowDir::Right),
            _ => return None,
        });
    }
    // Ignore other modifier chords we do not define (the reference keeps
    // plain and shifted printable keys only).
    if event.modifiers.intersects(significant) {
        return None;
    }
    Some(match event.code {
        KeyCode::Char(character) => {
            // Shift+letter keeps its letter; punctuation keeps the shifted
            // meaning — Crossterm reports the produced character.
            // v0.9.91: the produced character resolves onto the PHYSICAL
            // US twin first — every letter shortcut fires whatever layout
            // is active (the layout tables' own rule). The TUI is an
            // English-only interface, so its text fields eat Latin keys
            // either way; a character no table knows stays itself.
            let character = physical(character);
            if character == ' ' {
                TuiKey::Space
            } else {
                TuiKey::Char(character)
            }
        }
        KeyCode::Enter => TuiKey::Enter,
        KeyCode::Esc => TuiKey::Esc,
        KeyCode::Tab => TuiKey::Tab,
        KeyCode::BackTab => TuiKey::BackTab,
        KeyCode::Backspace => TuiKey::Backspace,
        KeyCode::Delete => TuiKey::Delete,
        KeyCode::Insert => TuiKey::Insert,
        KeyCode::Home => TuiKey::Home,
        KeyCode::End => TuiKey::End,
        KeyCode::PageUp => TuiKey::PageUp,
        KeyCode::PageDown => TuiKey::PageDown,
        KeyCode::Up => TuiKey::Up,
        KeyCode::Down => TuiKey::Down,
        KeyCode::Left => TuiKey::Left,
        KeyCode::Right => TuiKey::Right,
        KeyCode::F(function) => TuiKey::F(function),
        KeyCode::Null => return None,
        code => {
            let _ = code;
            return None;
        }
    })
}

/// A blocking key reader for non-loop flows (dialog-style screens reuse the
/// loop instead; this exists for `--once`-style simple prompts).
pub fn read_key_blocking(timeout: Duration) -> io::Result<Option<TuiKey>> {
    if crossterm::event::poll(timeout)? {
        if let crossterm::event::Event::Key(key_event) = crossterm::event::read()? {
            return Ok(decode_key(key_event));
        }
    }
    Ok(None)
}

/// Emit text without any control sequences — used by non-interactive paths
/// that must never leak escape codes into a pipe.
pub fn print_plain(text: &str) {
    let mut stdout = io::stdout();
    let _ = execute!(stdout, Print(text));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeat_gate_suppresses_one_shot_actions() {
        let mut gate = RepeatGate::default();
        let key = TuiKey::Char('q');
        assert!(gate.process(key, KeyEventKind::Press));
        // Immediate re-press (auto-repeat burst) is suppressed.
        assert!(!gate.process(key, KeyEventKind::Press));
        assert!(!gate.process(key, KeyEventKind::Repeat));
        // A release ends the held state.
        gate.process(key, KeyEventKind::Release);
        assert!(gate.process(key, KeyEventKind::Press));
    }

    /// v0.9.96: the editing twin — a fast double letter is TYPING, never
    /// an auto-repeat. The plain gate drops the second identical press
    /// within the quiet period; the editing twin passes every character
    /// (the field owns its keys) while the navigation family keeps the
    /// held-key rhythm.
    #[test]
    fn the_editing_gate_passes_double_letters_and_keeps_arrow_repeats() {
        let mut gate = RepeatGate::default();
        // A fast double letter: both presses are genuine characters.
        assert!(gate.process_while_editing(TuiKey::Char('p'), KeyEventKind::Press));
        assert!(
            gate.process_while_editing(TuiKey::Char('p'), KeyEventKind::Press),
            "typing 'pp' fast must not eat the second letter"
        );
        // Releases still never process.
        assert!(!gate.process_while_editing(
            TuiKey::Char('p'),
            KeyEventKind::Release
        ));
        // The navigation family keeps the action gate's rhythm: the burst
        // is suppressed, the paced repeat passes.
        assert!(gate.process_while_editing(TuiKey::Down, KeyEventKind::Press));
        assert!(!gate.process_while_editing(TuiKey::Down, KeyEventKind::Press));
    }

    #[test]
    fn a_quiet_gap_rearms_one_shot_actions() {
        // Two deliberate presses of the same one-shot key separated by a
        // real pause are two actions — legacy terminals cannot report the
        // release, so the gate infers it from the quiet period.
        let mut gate = RepeatGate::default();
        let key = TuiKey::Char('q');
        assert!(gate.process(key, KeyEventKind::Press));
        gate.last_processed = Some(Instant::now() - Duration::from_millis(400));
        assert!(gate.process(key, KeyEventKind::Press));
    }

    #[test]
    fn repeat_gate_allows_capped_navigation_repeats() {
        let mut gate = RepeatGate::default();
        assert!(gate.process(TuiKey::Up, KeyEventKind::Press));
        // The immediate repeat is suppressed by the delay…
        assert!(!gate.process(TuiKey::Up, KeyEventKind::Repeat));
        // …but back-to-back distinct keys reset the state.
        assert!(gate.process(TuiKey::Down, KeyEventKind::Press));
        assert!(gate.process(TuiKey::Up, KeyEventKind::Press));
    }

    #[test]
    fn ctrl_c_decodes_as_the_shared_copy_chord() {
        // Blueprint 4.1.0 §22.7: while the TUI is active, Ctrl+C is Copy —
        // never SIGINT or quit.
        let event = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
        assert_eq!(decode_key(event), Some(TuiKey::Ctrl('c')));
        assert_eq!(TuiKey::Ctrl('c').browser_code(), Some("KeyC"));
    }

    #[test]
    fn every_shared_chord_decodes_onto_the_registry_vocabulary() {
        use sakura_starter_core::shortcuts::ShortcutAction;
        let cases = [
            (
                KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL),
                "KeyF",
                ShortcutAction::OpenSearch,
            ),
            (
                KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL),
                "KeyQ",
                ShortcutAction::QuitApplication,
            ),
            (
                KeyEvent::new(KeyCode::Char('v'), KeyModifiers::CONTROL),
                "KeyV",
                ShortcutAction::Paste,
            ),
            (
                KeyEvent::new(KeyCode::Char('l'), KeyModifiers::CONTROL),
                "KeyL",
                ShortcutAction::ToggleLanguage,
            ),
            (
                KeyEvent::new(KeyCode::Char(','), KeyModifiers::CONTROL),
                "Comma",
                ShortcutAction::OpenSettings,
            ),
            (
                KeyEvent::new(KeyCode::Char('0'), KeyModifiers::CONTROL),
                "Digit0",
                ShortcutAction::OpenAbout,
            ),
            (
                KeyEvent::new(KeyCode::Char('1'), KeyModifiers::CONTROL),
                "Digit1",
                ShortcutAction::NavigatePage {
                    page: sakura_starter_core::AppPage::Home,
                },
            ),
            (
                KeyEvent::new(KeyCode::Left, KeyModifiers::CONTROL),
                "ArrowLeft",
                ShortcutAction::PreviousTheme,
            ),
            (
                KeyEvent::new(KeyCode::Right, KeyModifiers::CONTROL),
                "ArrowRight",
                ShortcutAction::NextTheme,
            ),
            (
                KeyEvent::new(KeyCode::Up, KeyModifiers::CONTROL),
                "ArrowUp",
                ShortcutAction::ToggleAppearance,
            ),
        ];
        for (event, code, action) in cases {
            let key = decode_key(event).unwrap_or_else(|| panic!("{code} did not decode"));
            assert_eq!(key.browser_code(), Some(code));
            assert_eq!(
                key.shared_action(),
                Some(action),
                "{code} resolved the wrong action"
            );
        }
    }

    #[test]
    fn f1_decodes_plain_and_resolves_the_shared_frontend_switch() {
        let event = KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE);
        let key = decode_key(event).unwrap();
        assert_eq!(key, TuiKey::F(1));
        // F1 is a character-free function key: the plain (no-modifier)
        // lookup through the shared registry resolves the frontend switch,
        // exactly as the GUI's listener dispatches the same physical code.
        assert_eq!(key.browser_code(), Some("F1"));
        // v0.9.96: the switch chord is a FULL-BUILD affordance — it
        // compiles out of single-frontend builds (v0.9.78), so the lookup
        // resolves it there and answers nothing here.
        if sakura_starter_core::cli::BUILD_VARIANT
            == sakura_starter_core::cli::BuildVariant::Both
        {
            assert_eq!(
                key.shared_action(),
                Some(sakura_starter_core::shortcuts::ShortcutAction::SwitchInterface)
            );
        } else {
            assert_eq!(
                key.shared_action(),
                None,
                "a single-frontend build carries no switch chord to resolve"
            );
        }
        // Other F-keys stay renderer-local: nothing resolves for them.
        assert!(TuiKey::F(5).browser_code().is_none());
        assert!(TuiKey::F(5).shared_action().is_none());
    }

    #[test]
    fn ctrl_digit_chords_decode_across_every_kitty_encoding() {
        use sakura_starter_core::shortcuts::ShortcutAction;
        // a) the kitty protocol's key-codepoint encoding: CSI 51;5u → Ctrl+3.
        let key = decode_key(KeyEvent::new(KeyCode::Char('3'), KeyModifiers::CONTROL))
            .expect("codepoint encoding must decode");
        assert_eq!(key, TuiKey::CtrlDigit(3));
        assert_eq!(key.browser_code(), Some("Digit3"));
        // …and it opens the About page (the third sidebar destination).
        assert_eq!(
            key.shared_action(),
            Some(ShortcutAction::NavigatePage {
                page: sakura_starter_core::AppPage::About
            })
        );
        // b) the control-code encoding: some terminals report Ctrl+3 as the
        // ESC control code it legacy-sends (CSI 27;5u → Esc + Ctrl).
        let key = decode_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::CONTROL))
            .expect("control-code encoding must decode");
        assert_eq!(key, TuiKey::CtrlDigit(3));
        assert_eq!(
            key.shared_action(),
            Some(ShortcutAction::NavigatePage {
                page: sakura_starter_core::AppPage::About
            })
        );
        // A PLAIN Esc (no modifier) stays the ordinary Esc key — the legacy
        // byte a terminal sends for a bare Escape press.
        assert_eq!(
            decode_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
            Some(TuiKey::Esc)
        );
    }

    #[test]
    fn ctrl_digits_decode_from_persian_layout_digits() {
        // Layouts that report the produced character deliver the layout's
        // own digit glyph; the physical digit row keeps its chord meaning.
        for (character, digit) in [('۳', 3u8), ('۱', 1), ('۹', 9), ('٠', 0), ('٥', 5)] {
            let key = decode_key(KeyEvent::new(
                KeyCode::Char(character),
                KeyModifiers::CONTROL,
            ))
            .unwrap_or_else(|| panic!("{character:?} did not decode"));
            assert_eq!(key, TuiKey::CtrlDigit(digit), "{character:?}");
        }
    }

    #[test]
    fn ctrl_space_decodes_but_resolves_no_shared_action() {
        // The v0.9.7 registry's Ctrl+Space pause chord retired with the
        // product scan cadence — the Starter's registry carries no Space
        // binding. The decode still lands on the physical Space code (so a
        // product can register its own Ctrl+Space chord), but the shared
        // lookup answers nothing.
        let key = decode_key(KeyEvent::new(KeyCode::Char(' '), KeyModifiers::CONTROL)).unwrap();
        assert_eq!(key, TuiKey::Ctrl(' '));
        assert_eq!(key.browser_code(), Some("Space"));
        assert_eq!(key.shared_action(), None);
    }

    #[test]
    fn unknown_modifier_chords_are_ignored() {
        let event = KeyEvent::new(KeyCode::Char('x'), KeyModifiers::ALT);
        assert_eq!(decode_key(event), None);
        // Ctrl+Alt combinations are not shared chords either.
        let event = KeyEvent::new(
            KeyCode::Char('x'),
            KeyModifiers::CONTROL | KeyModifiers::ALT,
        );
        assert_eq!(decode_key(event), None);
    }

    /// v0.9.91: the LAYOUT RULE — a plain key decodes onto its PHYSICAL
    /// US twin, so every letter shortcut fires whatever layout is
    /// active (the report: «باید از خود کلید ها برای شورتکات ها
    /// استفاده بشه … الان فقط با انگلیسی شورتکات ها کار میکنن»).
    #[test]
    fn plain_keys_decode_through_the_layout_tables() {
        // Persian ISIRI 9147: ص rides w, ی rides d, گ rides '.
        assert_eq!(
            decode_key(KeyEvent::new(KeyCode::Char('ص'), KeyModifiers::NONE)),
            Some(TuiKey::Char('w'))
        );
        assert_eq!(
            decode_key(KeyEvent::new(KeyCode::Char('ی'), KeyModifiers::NONE)),
            Some(TuiKey::Char('d'))
        );
        assert_eq!(
            decode_key(KeyEvent::new(KeyCode::Char('گ'), KeyModifiers::NONE)),
            Some(TuiKey::Char('\''))
        );
        // The shifted twin keeps its case: Persian shift+w PRODUCES the
        // dammatan diacritic — the table maps it onto the shifted `W`,
        // so an uppercase arm still fires.
        assert_eq!(
            decode_key(KeyEvent::new(KeyCode::Char('ٌ'), KeyModifiers::SHIFT)),
            Some(TuiKey::Char('W'))
        );
        // Russian and Greek resolve too.
        assert_eq!(
            decode_key(KeyEvent::new(KeyCode::Char('ф'), KeyModifiers::NONE)),
            Some(TuiKey::Char('a'))
        );
        assert_eq!(
            decode_key(KeyEvent::new(KeyCode::Char('ε'), KeyModifiers::NONE)),
            Some(TuiKey::Char('e'))
        );
        // ASCII stays the identity.
        assert_eq!(
            decode_key(KeyEvent::new(KeyCode::Char('k'), KeyModifiers::NONE)),
            Some(TuiKey::Char('k'))
        );
    }

    /// v0.9.91: the Ctrl chords ride the physical key through the same
    /// tables — a Persian-layout Ctrl+D lands on the shared `KeyD`
    /// vocabulary, the Persian digit row keeps the page destinations.
    #[test]
    fn ctrl_chords_decode_through_the_layout_tables() {
        let key = decode_key(KeyEvent::new(
            KeyCode::Char('ی'),
            KeyModifiers::CONTROL,
        ))
        .expect("Persian yeh must decode");
        assert_eq!(key, TuiKey::Ctrl('d'));
        assert_eq!(key.browser_code(), Some("KeyD"));
        // The Persian digit row keeps the page destinations.
        let key = decode_key(KeyEvent::new(
            KeyCode::Char('۲'),
            KeyModifiers::CONTROL,
        ))
        .expect("Persian two must decode");
        assert_eq!(key, TuiKey::CtrlDigit(2));
        assert_eq!(key.browser_code(), Some("Digit2"));
        // Russian home row: Ctrl+ф is the physical Ctrl+A family.
        assert_eq!(
            decode_key(KeyEvent::new(KeyCode::Char('ф'), KeyModifiers::CONTROL)),
            Some(TuiKey::Ctrl('a'))
        );
    }

    /// A character no table knows stays itself — the terminal's own
    /// unknown input is never rewritten.
    #[test]
    fn unknown_characters_decode_as_themselves() {
        assert_eq!(
            decode_key(KeyEvent::new(KeyCode::Char('あ'), KeyModifiers::NONE)),
            Some(TuiKey::Char('あ'))
        );
    }
}
