//! Persian (and any Arabic-script) terminal text layout — v0.9.21.
//!
//! ## The terminal model
//!
//! Two terminal families can display Arabic script at all, and they want
//! different bytes (verified against kitty 0.42.2's `screen.c`/`fonts.c` and
//! its documented `force_ltr` note):
//!
//! * **Run-shaping terminals** — kitty (the app's blessed terminal: the
//!   launcher prefers it, the Persian pack installs its symbol_map), foot,
//!   ghostty — shape each contiguous Arabic-script run with HarfBuzz and
//!   REVERSE it for display (kitty.conf: "kitty does not support BIDI…
//!   however, for RTL scripts, words are automatically displayed in RTL").
//!   They never reorder runs across a line and never mirror brackets, so
//!   word order, neutrals and mirroring belong to THIS application — but
//!   the letters of each run must arrive in LOGICAL order.
//! * **Every other terminal** (xterm, alacritty, VTE, …) draws one
//!   codepoint per cell, left to right, with no shaping and no bidi. The
//!   only way Persian reads there is fully pre-shaped, pre-reversed text —
//!   the classic arabic-reshaper model (the approach of persiterm, which
//!   the field report endorsed).
//!
//! [`RtlEmission`] picks the family at startup ([`detect_emission`]).
//!
//! ## The shaping itself
//!
//! Since v0.9.21 the application shapes EVERY Arabic run itself, in BOTH
//! modes, into **presentation forms** ([`crate::persian_shaper`]). The two
//! field-report findings that forced the change:
//!
//! 1. **The lam-alef ligature blocked its own word.** v0.9.16–v0.9.20 sent
//!    logical base letters plus a presentation-form lam-alef ligature (the
//!    one-cell width fix) — but HarfBuzz's joining table has NO entry for
//!    the presentation-form blocks (`joining_type()` returns X → non-
//!    joining), so «سلام» rendered as three disconnected pieces «س لا م».
//!    Shaping the whole run fixes the junction: the س arrives as its
//!    INITIAL form, the ligature as its FINAL variant — pixel-identical to
//!    what HarfBuzz would have produced (Vazirmatn's GSUB `init`/`medi`/
//!    `fina` map every base letter straight to those codepoints).
//! 2. **The ZWNJ poison-pill "fix" destroyed compounds.** v0.9.16
//!    substituted every ZWNJ for a real space («می‌کند» → «می کند») after
//!    v0.9.15's mark-carrying cell broke kitty's font runs. With the whole
//!    run shaped by the application the mark is simply CONSUMED: the letter
//!    before it takes its closing form, the letter after its opening form
//!    — the break it asks for, with no space and no mark left for any
//!    terminal to mishandle.
//!
//! Digit runs share the Arabic script, so run-shaping terminals reverse
//! them too — they are sent PRE-reversed in [`RtlEmission::TerminalShaped`]
//! mode (as since v0.9.16) and in reading order in
//! [`RtlEmission::AppShaped`] mode.
//!
//! ## The pipeline
//!
//! All of it happens at the LAST moment (inside `render_screen()` and the
//! bootstrap painter, after every width, `fit` and padding decision —
//! layout math stays on logical text, and the shaper is width-neutral:
//! every form is one cell, the lam-alef pair that `unicode-width`
//! measures as one cell becomes its one-cell ligature, and the consumed
//! marks never measured any):
//!
//! 1. **Per-span bidi placement** (`shape_span_text`) — servo's
//!    `unicode-bidi` computes the visual run order of the span with a
//!    forced RTL paragraph; every RTL-level run is emitted piece by piece
//!    in visual order with each Arabic piece shaped by
//!    [`crate::persian_shaper::shape_arabic`] (logical for a run-shaping
//!    terminal, pre-reversed otherwise) and the neutral characters
//!    mirrored per BiDi rule L4; every LTR-level run (Latin words, Persian
//!    digits) keeps its reading. Non-Arabic spans keep their reading and
//!    only swap edge whitespace.
//! 2. **Line mirroring** (`mirror_line`/`mirror_frame`) — the terminal
//!    equivalent of the GUI's `dir="rtl"`: the span order of every line
//!    reverses (first-read content sits at the RIGHT), box-drawing spans
//!    flip both their character order and their corner glyphs (┌↔┐, ├↔┤,
//!    …) so frames open right-to-left, LTR islands (the progress bar)
//!    keep their internal order, and the line's unfilled slack moves to
//!    the LEFT edge so short lines hug the right side of the terminal.
//!    Span widths never change, so the island walls stay glued to their
//!    columns.
//!
//! Pure Latin/digit spans pass through `shape_span_text` untouched
//! (edge whitespace aside) and the English interface never enters this
//! module at all — English output stays byte-identical.

use crate::line::Ln;
use unicode_bidi::{BidiInfo, Level};

// ── Emission modes ──────────────────────────────────────────────────────────

/// How the shaped Persian text is emitted for the terminal in use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RtlEmission {
    /// A run-shaping terminal (kitty, foot, ghostty): each Arabic-script
    /// run is shaped and REVERSED by the terminal itself, so every run
    /// arrives in LOGICAL order (and Persian digit runs PRE-reversed, so
    /// the terminal's reversal restores their reading).
    TerminalShaped,
    /// Every other terminal: no shaping, no bidi — each run arrives fully
    /// pre-shaped AND pre-reversed for display, digits in reading order.
    AppShaped,
}

/// Which emission the current terminal needs. `SAKURA_TUI_RTL=terminal`
/// or `=app` overrides the detection (the escape hatch when a terminal
/// misbehaves); kitty is recognised by its own environment variables so
/// the detection also works inside tmux.
pub fn detect_emission() -> RtlEmission {
    match std::env::var("SAKURA_TUI_RTL").as_deref() {
        Ok("terminal") => return RtlEmission::TerminalShaped,
        Ok("app") => return RtlEmission::AppShaped,
        _ => {}
    }
    let term = std::env::var("TERM").unwrap_or_default();
    let program = std::env::var("TERM_PROGRAM").unwrap_or_default();
    let run_shaped = std::env::var_os("KITTY_WINDOW_ID").is_some()
        || term == "xterm-kitty"
        || term == "foot"
        || term == "foot-extra"
        || term == "xterm-ghostty"
        || program == "ghostty"
        || program == "kitty";
    if run_shaped {
        RtlEmission::TerminalShaped
    } else {
        RtlEmission::AppShaped
    }
}

// ── Script classification ───────────────────────────────────────────────────

/// The Arabic-script blocks (including the presentation forms the shaper
/// emits). A run-shaping terminal draws every maximal contiguous sequence
/// of these as one RTL harfbuzz run.
fn is_arabic_script(code: u32) -> bool {
    matches!(
        code,
        0x0600..=0x06FF      // Arabic (Persian letters & digits, ، ؟ ٪ ٫)
        | 0x0700..=0x074F    // Syriac (Supplement)
        | 0x0750..=0x077F    // Arabic Supplement
        | 0x08A0..=0x08FF    // Arabic Extended-A
        | 0xFB50..=0xFDFF    // Arabic Presentation Forms-A (incl. lam-alef)
        | 0xFE70..=0xFEFF    // Arabic Presentation Forms-B
    )
}

/// Zero-width marks that ride along inside an Arabic word. The JOINING
/// ones (ZWJ/ZWNJ) are consumed by the shaper; the direction marks
/// (LRM/RLM/ALM) survive to the placement, where `strip_direction_marks`
/// removes them from the emission. ZWSP became a space at the intake.
fn is_joining_mark(code: u32) -> bool {
    matches!(code, 0x200B..=0x200F | 0x061C) // ZWSP..RLM, ALM
}

fn char_is_arabic(ch: char) -> bool {
    let code = ch as u32;
    is_arabic_script(code) || is_joining_mark(code)
}

/// Does the text carry Arabic-script characters (in logical order)?
pub fn contains_arabic(text: &str) -> bool {
    text.chars().any(char_is_arabic)
}

// ── Mirrored pairs (BiDi rule L4) ───────────────────────────────────────────

/// Swap the mirrored glyph pairs inside RTL-level text. The terminals in
/// play do NOT mirror brackets — the application must emit the mirrored
/// glyph.
fn mirror_char(ch: char) -> char {
    match ch {
        '(' => ')',
        ')' => '(',
        '[' => ']',
        ']' => '[',
        '{' => '}',
        '}' => '{',
        '<' => '>',
        '>' => '<',
        '\u{00AB}' => '\u{00BB}', // « »
        '\u{00BB}' => '\u{00AB}',
        '\u{2039}' => '\u{203A}', // ‹ ›
        '\u{203A}' => '\u{2039}',
        '\u{2190}' => '\u{2192}', // ← →
        '\u{2192}' => '\u{2190}',
        other => other,
    }
}

// ── Per-span bidi placement ─────────────────────────────────────────────────

/// One piece of a bidi run: a maximal Arabic-script sequence (letters,
/// Persian digits, ZWNJ — everything one shaping run covers) or a single
/// other character.
enum Piece<'a> {
    Arabic(&'a str),
    Other(char),
}

fn split_pieces(text: &str) -> Vec<Piece<'_>> {
    let mut pieces = Vec::new();
    let mut arabic_start: Option<usize> = None;
    for (index, ch) in text.char_indices() {
        if char_is_arabic(ch) {
            if arabic_start.is_none() {
                arabic_start = Some(index);
            }
        } else {
            if let Some(start) = arabic_start.take() {
                pieces.push(Piece::Arabic(&text[start..index]));
            }
            pieces.push(Piece::Other(ch));
        }
    }
    if let Some(start) = arabic_start.take() {
        pieces.push(Piece::Arabic(&text[start..]));
    }
    pieces
}

fn strip_direction_marks(text: &str) -> String {
    text.chars()
        .filter(|ch| !matches!(*ch, '\u{200E}' | '\u{200F}' | '\u{061C}'))
        .collect()
}

/// Emit one Arabic-script piece of an RTL level for a run-shaping
/// terminal: shaped into presentation forms, still in LOGICAL letter
/// order — the terminal's shaper reverses the run into visual order
/// itself.
fn emit_rtl_piece_shaped_by_terminal(out: &mut String, piece: &str) {
    out.push_str(&crate::persian_shaper::shape_arabic(piece));
}

/// Emit one Arabic-script piece of an RTL level for a plain terminal:
/// shaped AND pre-reversed — the cells are drawn left to right exactly as
/// emitted.
fn emit_rtl_piece_pre_shaped(out: &mut String, piece: &str) {
    out.extend(crate::persian_shaper::shape_arabic(piece).chars().rev());
}

/// Emit one Arabic-script piece of an LTR level (Persian digit groups and
/// the like). A run-shaping terminal reverses such a run too (the digits
/// share the Arabic script), so they are sent PRE-reversed — the
/// terminal's run reversal restores the left-to-right reading. A plain
/// terminal draws them as emitted, so they keep their reading order.
fn emit_ltr_piece(out: &mut String, piece: &str, emission: RtlEmission) {
    let shaped = crate::persian_shaper::shape_arabic(piece);
    match emission {
        RtlEmission::TerminalShaped => out.extend(shaped.chars().rev()),
        RtlEmission::AppShaped => out.push_str(&shaped),
    }
}

/// Swap the leading and trailing whitespace runs of a span that carries no
/// Arabic script. Labels and values are padded on their logical right
/// (`{label:<10}`), and the RTL placement moves an Arabic span's trailing
/// pad to its visual LEFT — without this swap a Latin label ("SSID")
/// kept its pad toward the row icon and floated away from it («ssid از
/// بقیه فاصله داشت»). With the swap every label hugs the icon the same
/// way; a span with no edge whitespace (the common case) is unchanged.
fn swap_edge_whitespace(text: &str) -> String {
    let trimmed_start = text.trim_start();
    if trimmed_start.is_empty() {
        // An all-whitespace span swaps to itself.
        return text.to_string();
    }
    let leading = text.len() - trimmed_start.len();
    let trailing = text.len() - text.trim_end().len();
    if leading == 0 && trailing == 0 {
        return text.to_string();
    }
    let core = &text[leading..text.len() - trailing];
    let mut out = String::with_capacity(text.len());
    out.push_str(&text[text.len() - trailing..]);
    out.push_str(core);
    out.push_str(&text[..leading]);
    out
}

/// Place one text span for the RTL interface (see the module docs): the
/// words come out in their visual order, each Arabic-script word shaped
/// into presentation forms — logical for a run-shaping terminal,
/// pre-reversed otherwise — with Latin runs and numbers readable and
/// brackets mirrored. Text without Arabic script keeps its reading and
/// only swaps its edge whitespace.
pub fn shape_span_text(text: &str, emission: RtlEmission) -> String {
    if !contains_arabic(text) {
        return swap_edge_whitespace(text);
    }
    // A leading RLM forces the paragraph level to RTL even when the span
    // begins with a Latin word or a digit ("SSH فعال", "۸۰۲۲ پورت"); the
    // invisible mark is stripped from the result.
    let mut marked = String::with_capacity(text.len() + 3);
    marked.push('\u{200F}');
    marked.push_str(text);
    let bidi = BidiInfo::new(&marked, Some(Level::rtl()));
    let mut out = String::with_capacity(marked.len());
    for paragraph in &bidi.paragraphs {
        let (levels, runs) = bidi.visual_runs(paragraph, paragraph.range.clone());
        for run in runs {
            let fragment = &marked[run.clone()];
            if levels[run.start].is_rtl() {
                // RTL level: emit the pieces in VISUAL order (reversed),
                // each Arabic piece shaped — the run-shaping terminal
                // reverses it into readable order itself, the plain one
                // needs it pre-reversed — and mirror the neutral
                // characters (rule L4).
                for piece in split_pieces(fragment).into_iter().rev() {
                    match piece {
                        Piece::Arabic(word) => match emission {
                            RtlEmission::TerminalShaped => {
                                emit_rtl_piece_shaped_by_terminal(&mut out, word)
                            }
                            RtlEmission::AppShaped => {
                                emit_rtl_piece_pre_shaped(&mut out, word)
                            }
                        },
                        Piece::Other(ch) => out.push(mirror_char(ch)),
                    }
                }
            } else {
                // LTR level: Latin words keep their reading order as-is;
                // Arabic-script sequences here are numbers (Persian
                // digits, ٪, ٫) — pre-reversed for a run-shaping
                // terminal, plain reading otherwise.
                for piece in split_pieces(fragment) {
                    match piece {
                        Piece::Arabic(digits) => emit_ltr_piece(&mut out, digits, emission),
                        Piece::Other(ch) => out.push(ch),
                    }
                }
            }
        }
    }
    strip_direction_marks(&out)
}

// ── Frame mirroring ─────────────────────────────────────────────────────────

/// Characters a frame-chrome span may consist of: the box-drawing block,
/// the ASCII frame fallbacks and plain spaces.
fn is_frame_char(ch: char) -> bool {
    matches!(ch, ' ' | '-' | '|' | '+' | '=' | '\u{2500}'..='\u{257F}')
}

fn is_frame_span(text: &str) -> bool {
    !text.is_empty() && text.chars().all(is_frame_char)
}

/// The corner/tee glyphs whose direction matters when the frame flips.
fn mirror_frame_char(ch: char) -> char {
    match ch {
        '┌' => '┐',
        '┐' => '┌',
        '└' => '┘',
        '┘' => '└',
        '├' => '┤',
        '┤' => '├',
        '╭' => '╮',
        '╮' => '╭',
        '╰' => '╯',
        '╯' => '╰',
        '╔' => '╗',
        '╗' => '╔',
        '╚' => '╝',
        '╝' => '╚',
        '╠' => '╣',
        '╣' => '╠',
        '╞' => '╡',
        '╡' => '╞',
        '╟' => '╢',
        '╢' => '╟',
        other => other,
    }
}

fn mirror_frame_span(text: &str) -> String {
    text.chars().rev().map(mirror_frame_char).collect()
}

/// Mirror ONE composed line for the RTL interface — the terminal
/// equivalent of the GUI's `dir="rtl"`:
///
/// * every span is transformed: frame chrome flips (order + corner
///   glyphs), text spans run through the bidi placement for `emission`;
/// * the span ORDER reverses, so the first-read content sits at the
///   RIGHT edge;
/// * **LTR islands keep their order** (v0.9.18): a run of consecutive
///   `ltr_lock` spans (the progress bar) is emitted as one group, in its
///   original order and untouched — the span reversal used to flip the
///   bar's own brackets and fill, and `[━━──]` rendered as `]──━━[`;
/// * the line's unfilled slack (`total` minus its width) is prepended as
///   plain padding, so short lines hug the RIGHT side of the terminal
///   and centred frames stay centred.
///
/// The line's width never changes: the island walls stay on their
/// columns.
pub fn mirror_line(line: &Ln, total: usize, emission: RtlEmission) -> Ln {
    let mut out = Ln::new();
    let slack = total.saturating_sub(line.width());
    if slack > 0 {
        out.gap(slack, None);
    }
    // Walk the spans from the END (the mirror reads them back to front);
    // a locked span takes its whole locked run along in order.
    let mut end = line.spans.len();
    while end > 0 {
        if line.spans[end - 1].ltr_lock {
            let mut start = end - 1;
            while start > 0 && line.spans[start - 1].ltr_lock {
                start -= 1;
            }
            for span in &line.spans[start..end] {
                out.push_span(span.clone());
            }
            end = start;
        } else {
            let span = &line.spans[end - 1];
            if is_frame_span(&span.text) {
                out.push(mirror_frame_span(&span.text), span.style);
            } else {
                out.push(shape_span_text(&span.text, emission), span.style);
            }
            end -= 1;
        }
    }
    out
}

/// Mirror a whole composed frame (every screen's `render_screen` output).
pub fn mirror_frame(lines: &[Ln], total: usize, emission: RtlEmission) -> Vec<Ln> {
    lines
        .iter()
        .map(|line| mirror_line(line, total, emission))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::style::Style;
    use unicode_width::UnicodeWidthStr;

    /// The shaped (presentation-form) renderings the expectations below
    /// assert — see persian_shaper.rs for the letter-by-letter derivation.
    const SALAM: &str = "\u{FEB3}\u{FEFC}\u{FEE1}"; // سلام
    const DONYA: &str = "\u{FEA9}\u{FEE7}\u{FBFF}\u{FE8E}"; // دنیا
    const FAAL: &str = "\u{FED3}\u{FECC}\u{FE8E}\u{FEDD}"; // فعال
    const BARNAMEH: &str = "\u{FE91}\u{FEAE}\u{FEE7}\u{FE8E}\u{FEE3}\u{FEEA}"; // برنامه
    const AST: &str = "\u{FE8D}\u{FEB3}\u{FE96}"; // است
    const MIKONAD: &str = "\u{FEE3}\u{FBFD}\u{FB90}\u{FEE8}\u{FEAA}"; // می‌کند
    const BARRASI: &str = "\u{FE91}\u{FEAE}\u{FEAD}\u{FEB3}\u{FBFD}"; // بررسی
    const PORT: &str = "\u{FB58}\u{FEEE}\u{FEAD}\u{FE95}"; // پورت

    fn is_presentation_form(ch: char) -> bool {
        matches!(ch as u32, 0xFB50..=0xFDFF | 0xFE70..=0xFEFF)
    }

    fn shaped_forms(text: &str) -> bool {
        text.chars().all(|ch| is_presentation_form(ch) || !char_is_arabic(ch))
    }

    #[test]
    fn latin_and_digit_text_pass_through_untouched() {
        for emission in [RtlEmission::TerminalShaped, RtlEmission::AppShaped] {
            assert_eq!(shape_span_text("Sakura Starter", emission), "Sakura Starter");
            assert_eq!(shape_span_text("12.5 MB · 42 ms", emission), "12.5 MB · 42 ms");
            assert_eq!(shape_span_text("< Violet Purple >", emission), "< Violet Purple >");
            assert_eq!(shape_span_text("1-10/10", emission), "1-10/10");
            assert_eq!(shape_span_text("", emission), "");
        }
    }

    #[test]
    fn a_pure_persian_word_arrives_shaped_in_logical_order_for_kitty() {
        // The run-shaping terminal reverses the run itself, so the forms
        // arrive LOGICAL: first letter's form first.
        let shaped = shape_span_text("دنیا", RtlEmission::TerminalShaped);
        assert_eq!(shaped, DONYA);
        assert!(shaped_forms(&shaped));
    }

    #[test]
    fn a_pure_persian_word_arrives_shaped_and_reversed_for_plain_terminals() {
        // A plain terminal draws the cells exactly as emitted, so the
        // forms come out in visual order: last letter's form first.
        let shaped = shape_span_text("دنیا", RtlEmission::AppShaped);
        assert_eq!(shaped, DONYA.chars().rev().collect::<String>());
        assert!(shaped_forms(&shaped));
    }

    #[test]
    fn lam_alef_ligates_with_the_contextual_variant_and_keeps_the_width() {
        // «سلام»: س initial + the FINAL lam-alef ligature + م isolated —
        // the junction letters connect, the pair stays one cell.
        let shaped = shape_span_text("سلام", RtlEmission::TerminalShaped);
        assert_eq!(shaped, SALAM);
        assert_eq!(UnicodeWidthStr::width(shaped.as_str()), 3);
        assert_eq!(UnicodeWidthStr::width("سلام"), 3);
        assert_eq!(shape_span_text("لا", RtlEmission::TerminalShaped), "\u{FEFB}");
        assert_eq!(
            shape_span_text("الا", RtlEmission::TerminalShaped),
            format!("\u{FE8D}\u{FEFB}")
        );
    }

    #[test]
    fn word_order_reverses_in_both_emissions() {
        // First-read word at the visual RIGHT in both modes; each word
        // logical (kitty) or reversed (plain).
        assert_eq!(
            shape_span_text("سلام دنیا", RtlEmission::TerminalShaped),
            format!("{DONYA} {SALAM}")
        );
        assert_eq!(
            shape_span_text("سلام دنیا", RtlEmission::AppShaped),
            format!(
                "{} {}",
                DONYA.chars().rev().collect::<String>(),
                SALAM.chars().rev().collect::<String>()
            )
        );
    }

    #[test]
    fn latin_words_inside_persian_keep_their_reading() {
        // A Persian phrase that begins with a Latin word still reads
        // right-to-left: the Latin run sits at the visual LEFT (read
        // last), the Persian word at the RIGHT (read first), both intact.
        let shaped = shape_span_text("SSH فعال", RtlEmission::TerminalShaped);
        assert!(shaped.starts_with(FAAL), "{shaped:?}");
        assert!(shaped.ends_with("SSH"), "{shaped:?}");
        // A whole Latin phrase between Persian words stays contiguous.
        let phrase = shape_span_text("برنامه Sakura Starter است", RtlEmission::TerminalShaped);
        assert_eq!(phrase, format!("{AST} Sakura Starter {BARNAMEH}"));
    }

    #[test]
    fn persian_digits_are_pre_reversed_only_for_run_shaping_terminals() {
        // Persian digits share the Arabic script, so a run-shaping
        // terminal reverses every contiguous digit group — the pipeline
        // pre-reverses, and the number keeps its reading. ASCII
        // separators (-, /) live in the main font and break the script
        // runs, so the groups flip individually, never across the
        // separators.
        assert_eq!(shape_span_text("۴۵٪", RtlEmission::TerminalShaped), "٪۵۴");
        assert_eq!(shape_span_text("۱-۱۰/۱۰", RtlEmission::TerminalShaped), "۱-۰۱/۰۱");
        // A plain terminal draws digits in reading order.
        assert_eq!(shape_span_text("۴۵٪", RtlEmission::AppShaped), "۴۵٪");
        assert_eq!(shape_span_text("۱-۱۰/۱۰", RtlEmission::AppShaped), "۱-۱۰/۱۰");
        // Digits after a Persian word: value at the visual left, word at
        // the right, the colon and space between them in reading order.
        let shaped = shape_span_text("پورت: ۸۰۲۲", RtlEmission::TerminalShaped);
        assert_eq!(shaped, format!("۲۲۰۸ :{PORT}"));
        let plain = shape_span_text("پورت: ۸۰۲۲", RtlEmission::AppShaped);
        assert_eq!(plain, format!("۸۰۲۲ :{}", PORT.chars().rev().collect::<String>()));
    }

    #[test]
    fn numbers_between_persian_words_read_correctly() {
        // "۹۸۰×۶۰۰ (GUI)" — the × resolves RTL, the digit groups and the
        // Latin word stay readable: reading right-to-left gives ۹۸۰, ×,
        // ۶۰۰, (GUI).
        let shaped = shape_span_text("۹۸۰×۶۰۰ (GUI)", RtlEmission::TerminalShaped);
        assert_eq!(shaped, "(GUI) ۰۰۶×۰۸۹");
        let plain = shape_span_text("۹۸۰×۶۰۰ (GUI)", RtlEmission::AppShaped);
        assert_eq!(plain, "(GUI) ۶۰۰×۹۸۰");
    }

    #[test]
    fn mirrored_pairs_open_the_persian_way() {
        // Brackets swap in RTL levels (BiDi rule L4): "(سلام)" renders
        // with the opening paren at the visual RIGHT — which, mirrored,
        // reads exactly like the original. Both emissions carry the same
        // bracket glyphs; only the word inside flips.
        let shaped = shape_span_text("(سلام)", RtlEmission::TerminalShaped);
        assert_eq!(shaped, format!("({SALAM})"));
        let plain = shape_span_text("(سلام)", RtlEmission::AppShaped);
        assert_eq!(plain, format!("({})", SALAM.chars().rev().collect::<String>()));
        // Arrows flip inside Persian text.
        assert_eq!(shape_span_text("→ فعال", RtlEmission::TerminalShaped), format!("{FAAL} ←"));
    }

    #[test]
    fn zwnj_compounds_arrive_as_one_shaped_word_with_no_space() {
        // v0.9.21: the shaper consumes the ZWNJ — «می‌کند» arrives as ONE
        // shaped run (ی closing form before the mark, ک opening form
        // after), with no space and no mark anywhere. The v0.9.16 space
        // substitution (and the «می کند» it produced) is gone.
        let shaped = shape_span_text("می\u{200C}کند", RtlEmission::TerminalShaped);
        assert_eq!(shaped, MIKONAD);
        assert!(!shaped.contains('\u{200C}'));
        assert!(!shaped.contains(' '), "the compound must not be split: {shaped:?}");
        assert_eq!(shaped, shape_span_text("می\u{200C}کند", RtlEmission::AppShaped)
            .chars()
            .rev()
            .collect::<String>());
        // A compound inside a sentence keeps its place among the words:
        // «بررسی می‌کند» → [می‌کند][space][بررسی].
        assert_eq!(
            shape_span_text("بررسی می\u{200C}کند", RtlEmission::TerminalShaped),
            format!("{MIKONAD} {BARRASI}")
        );
        // The full pipeline: the intake keeps the mark, the shaper
        // consumes it.
        let compound = crate::line::Ln::text("سایت\u{200C}ها").plain();
        assert!(compound.contains('\u{200C}'), "the intake keeps the mark");
        let placed = shape_span_text(&compound, RtlEmission::TerminalShaped);
        assert!(!placed.contains('\u{200C}'));
        assert!(!placed.contains(' '), "no space inside the compound: {placed:?}");
        // «نت‌اسکوپ» — the ZWNJ break encoded as ی-closing + ا opening.
        let net = shape_span_text("نت\u{200C}اسکوپ", RtlEmission::TerminalShaped);
        assert_eq!(net, "\u{FEE7}\u{FE96}\u{FE8D}\u{FEB3}\u{FB91}\u{FEEE}\u{FB56}");
    }

    #[test]
    fn latin_labels_swap_their_edge_padding() {
        // v0.9.16: labels pad on their logical right (`{label:<10}`); the
        // RTL placement moves an Arabic span's trailing pad to its visual
        // LEFT, and a Latin label must follow — otherwise "SSID" floated
        // six cells away from its row icon while the Persian labels hugged
        // it («ssid از بقیه فاصله داشت»).
        assert_eq!(shape_span_text("SSID      ", RtlEmission::TerminalShaped), "      SSID");
        assert_eq!(shape_span_text("   RTT", RtlEmission::TerminalShaped), "RTT   ");
        // Right-aligned numeric fields hug the reading start too.
        assert_eq!(shape_span_text(" 42%", RtlEmission::TerminalShaped), "42% ");
        assert_eq!(shape_span_text("     --", RtlEmission::TerminalShaped), "--     ");
        // No edge whitespace — byte-identical, as ever.
        assert_eq!(shape_span_text("Sakura Starter", RtlEmission::TerminalShaped), "Sakura Starter");
        assert_eq!(shape_span_text("Redmi Note 13", RtlEmission::TerminalShaped), "Redmi Note 13");
        assert_eq!(shape_span_text("12.5 MB · 42 ms", RtlEmission::TerminalShaped), "12.5 MB · 42 ms");
        // All-whitespace spans are their own swap.
        assert_eq!(shape_span_text("   ", RtlEmission::TerminalShaped), "   ");
        // The swap never changes the width.
        for text in ["SSID      ", "   RTT", " 42%", "     --", "   "] {
            let shaped = shape_span_text(text, RtlEmission::TerminalShaped);
            assert_eq!(
                UnicodeWidthStr::width(shaped.as_str()),
                UnicodeWidthStr::width(text)
            );
        }
    }

    #[test]
    fn span_width_is_preserved_by_both_emissions() {
        for text in [
            "سلام",
            "سلام دنیا",
            "SSH فعال",
            "پورت: ۸۰۲۲",
            "(سلام)",
            "۴۵٪",
            "می\u{200C}رود",
            "می\u{200C}کند",
            "عیب\u{200C}یابی",
            "سرویس\u{200C}دهنده",
            "وای\u{200C}فای",
            "به\u{200C}روز ۱۱:۴۳:۰۵",
            "۹۸۰×۶۰۰ (GUI)",
            "برنامه Sakura Starter است",
            "SSID      ",
        ] {
            for emission in [RtlEmission::TerminalShaped, RtlEmission::AppShaped] {
                let shaped = shape_span_text(text, emission);
                assert_eq!(
                    UnicodeWidthStr::width(shaped.as_str()),
                    UnicodeWidthStr::width(text),
                    "width changed for {text:?} → {shaped:?} ({emission:?})"
                );
            }
        }
    }

    // ── line mirroring ───────────────────────────────────────────────────

    fn line_of(spans: &[&str]) -> Ln {
        let mut line = Ln::new();
        for text in spans {
            line.push(*text, Style::new());
        }
        line
    }

    #[test]
    fn mirror_line_reverses_span_order_and_right_aligns() {
        // A padded row: content first, trailing pad — mirrored, the pad
        // moves to the LEFT edge and the content hugs the right.
        let mut line = line_of(&["سلام"]);
        line.pad_to(10, None);
        let mirrored = mirror_line(&line, 10, RtlEmission::TerminalShaped);
        assert_eq!(mirrored.plain(), format!("       {SALAM}"));
        assert_eq!(mirrored.width(), 10);
    }

    #[test]
    fn mirror_line_keeps_the_frame_walls_glued() {
        // An island row `│ content…pad │` keeps its walls on both edges; the
        // content sits at the RIGHT wall, its padding at the left.
        let mut inner = line_of(&["سلام"]);
        inner.pad_to(8, None);
        let mut row = line_of(&["│", " "]);
        row.push_ln(&inner);
        row.push(" ", Style::new());
        row.push("│", Style::new());
        let mirrored = mirror_line(&row, row.width(), RtlEmission::TerminalShaped);
        assert_eq!(mirrored.width(), row.width());
        let plain = mirrored.plain();
        assert!(plain.starts_with('│'), "{plain:?}");
        assert!(plain.ends_with('│'), "{plain:?}");
        // The content hugs the RIGHT wall; only padding follows the left.
        assert!(
            plain.ends_with(&format!("{SALAM} │")),
            "content must hug the right wall: {plain:?}"
        );
        assert!(
            plain.starts_with("│    "),
            "padding must follow the left wall: {plain:?}"
        );
    }

    #[test]
    fn mirror_line_flips_the_box_corners() {
        // A `╭─ title ───╮` strip stays a whole box: the corner glyphs
        // swap shapes as the span order reverses, so the frame looks the
        // same from outside while the FILL lands at the left and the
        // title at the right edge (read first in the RTL interface).
        let line = line_of(&["╭", "─", " ", "داشبورد", " ", "───", "╮"]);
        let mirrored = mirror_line(&line, 12, RtlEmission::TerminalShaped);
        let plain = mirrored.plain();
        let dashboard = crate::persian_shaper::shape_arabic("داشبورد");
        assert_eq!(
            plain,
            format!("╭─── {dashboard} ─╮"),
            "the frame must stay whole"
        );
        // Tees swap into their shape-correct roles too.
        assert_eq!(mirror_frame_char('├'), '┤');
        assert_eq!(mirror_frame_char('┤'), '├');
        assert_eq!(mirror_frame_char('╰'), '╯');
        // ASCII frames are their own mirror.
        assert_eq!(mirror_frame_span("+--"), "--+");
    }

    #[test]
    fn mirror_line_centres_what_was_centred() {
        // A centred frame (leading gap + frame) keeps its centre: the
        // implicit slack moves to the LEFT, the explicit gap to the right.
        let mut line = line_of(&["   "]);
        line.push("داشبورد", Style::new());
        let mirrored = mirror_line(&line, 17, RtlEmission::TerminalShaped);
        assert_eq!(mirrored.width(), 17);
        let dashboard = crate::persian_shaper::shape_arabic("داشبورد");
        assert_eq!(mirrored.plain(), format!("       {dashboard}   "));
    }

    #[test]
    fn mirror_line_mirrors_latin_layouts_too() {
        // In the RTL interface even Latin-only rows mirror their LAYOUT
        // (span order + alignment); the Latin text itself never changes.
        let line = line_of(&["CTRL + f", " ", "find"]);
        let mirrored = mirror_line(&line, 20, RtlEmission::TerminalShaped);
        assert_eq!(mirrored.plain(), "       find CTRL + f");
    }

    #[test]
    fn mirror_frame_maps_every_line_and_preserves_widths() {
        let mut first = line_of(&["سلام"]);
        first.pad_to(8, None);
        let second = line_of(&["Settings"]);
        let frame = vec![first, second.clone()];
        let mirrored = mirror_frame(&frame, 20, RtlEmission::TerminalShaped);
        assert_eq!(mirrored.len(), 2);
        // The slack pads every mirrored line up to the terminal width.
        assert_eq!(mirrored[0].width(), 20);
        assert_eq!(mirrored[1].width(), 20);
        assert_eq!(mirrored[1].plain(), "            Settings");
    }

    // ── LTR islands (v0.9.18) ─────────────────────────────────────────────

    #[test]
    fn mirror_line_keeps_the_progress_bar_reading_ltr() {
        // The bar's spans are locked; the mirror moves the whole group as
        // one unit (this row puts it at the visual LEFT, the label at the
        // RIGHT) while the bar itself keeps `[ fill empty ]` — before the
        // lock it rendered `]──━━[`.
        let theme = crate::theme::TuiTheme::resolve(
            "violet-purple",
            sakura_starter_core::theme::Appearance::Dark,
            crate::theme::ColorCap::TrueColor,
        );
        let g = crate::glyphs::Glyphs::unicode();
        let mut row = Ln::text("دانلود");
        row.push(" ", Style::new());
        row.push_ln(&crate::line::make_bar(10, 50, theme.green, &theme, &g));
        let mirrored = mirror_line(&row, 24, RtlEmission::TerminalShaped);
        let plain = mirrored.plain();
        let open = plain.find('[').expect("the bar's [ survives");
        let fill = plain.find("━━━━━").expect("the fill run");
        let empty = plain.find("─────").expect("the empty run");
        let close = plain.find(']').expect("the bar's ] survives");
        assert!(
            open < fill && fill < empty && empty < close,
            "the bar must read [ fill empty ]: {plain:?}"
        );
        // The Persian label sits at the visual RIGHT of the bar.
        let label = crate::persian_shaper::shape_arabic("دانلود");
        let label = plain.rfind(label.as_str()).expect("the label survives");
        assert!(label > close, "the label must read first: {plain:?}");
        assert_eq!(mirrored.width(), 24);
    }

    #[test]
    fn locked_runs_keep_their_internal_order_anywhere_in_the_row() {
        // Two unlocked spans around a locked pair: the row mirrors, the
        // unlocked text swaps sides, the locked pair stays `[AB]`. (The
        // words avoid lam-alef pairs so the widths stay cell-exact.)
        let mut line = Ln::new();
        line.push("راست", Style::new());
        line.push_ltr("[", Style::new());
        line.push_ltr("AB", Style::new());
        line.push_ltr("]", Style::new());
        line.push("چپ", Style::new());
        let mirrored = mirror_line(&line, 20, RtlEmission::TerminalShaped);
        let plain = mirrored.plain();
        let chap = crate::persian_shaper::shape_arabic("چپ");
        let rast = crate::persian_shaper::shape_arabic("راست");
        // The last logical span leads the visual row (after the slack the
        // mirror prepends), the first one closes it — and the locked group
        // rides between them, untouched.
        assert!(
            plain.trim_start().starts_with(chap.as_str()),
            "the trailing span leads the visual row: {plain:?}"
        );
        assert!(
            plain.ends_with(rast.as_str()),
            "the leading span closes the visual row: {plain:?}"
        );
        assert!(plain.contains("[AB]"), "the group is untouched: {plain:?}");
        assert_eq!(mirrored.width(), 20);
    }

    #[test]
    fn unlocked_brackets_still_mirror_inside_rtl_text() {
        // Only the LTR island is exempt: brackets that are PART of the
        // Persian text still take the BiDi L4 mirror, as before.
        let shaped = shape_span_text("(سلام)", RtlEmission::TerminalShaped);
        assert_eq!(shaped, format!("({SALAM})"));
    }

    #[test]
    fn detection_prefers_the_override_and_recognises_kitty() {
        // Env manipulation is process-global; this is the only test that
        // reads these variables, so the mutation cannot race anything.
        fn set(key: &str, value: Option<&str>) {
            // SAFETY: single-threaded with respect to these variables —
            // no other test reads them, and the values are restored below.
            unsafe {
                match value {
                    Some(value) => std::env::set_var(key, value),
                    None => std::env::remove_var(key),
                }
            }
        }
        let saved = (
            std::env::var("SAKURA_TUI_RTL").ok(),
            std::env::var("KITTY_WINDOW_ID").ok(),
            std::env::var("TERM").ok(),
            std::env::var("TERM_PROGRAM").ok(),
        );
        // The override wins over every environment signal.
        set("SAKURA_TUI_RTL", Some("app"));
        set("KITTY_WINDOW_ID", Some("1"));
        assert_eq!(detect_emission(), RtlEmission::AppShaped);
        set("SAKURA_TUI_RTL", Some("terminal"));
        set("KITTY_WINDOW_ID", None);
        assert_eq!(detect_emission(), RtlEmission::TerminalShaped);
        set("SAKURA_TUI_RTL", None);
        // kitty is recognised by its env marker even without TERM.
        set("KITTY_WINDOW_ID", Some("1"));
        set("TERM", None);
        set("TERM_PROGRAM", None);
        assert_eq!(detect_emission(), RtlEmission::TerminalShaped);
        set("KITTY_WINDOW_ID", None);
        // An unknown terminal defaults to the app-shaped emission.
        assert_eq!(detect_emission(), RtlEmission::AppShaped);
        set("SAKURA_TUI_RTL", saved.0.as_deref());
        set("KITTY_WINDOW_ID", saved.1.as_deref());
        set("TERM", saved.2.as_deref());
        set("TERM_PROGRAM", saved.3.as_deref());
    }
}
