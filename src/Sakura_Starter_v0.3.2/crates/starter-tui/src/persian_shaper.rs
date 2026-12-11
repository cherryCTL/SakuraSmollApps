//! App-side Arabic-script shaping into presentation forms — v0.9.21.
//!
//! WHY THIS EXISTS. A terminal cell grid cannot draw glyphs — an application
//! can only choose CODEPOINTS. "HarfBuzz-grade" shaping from inside a TUI
//! therefore means exactly what the classic arabic-reshaper tools (and
//! persiterm, whose approach the field report endorsed) do: run the Unicode
//! Arabic joining algorithm in the application and emit each letter's
//! contextual form as its presentation-form codepoint (U+FB50..U+FDFF,
//! U+FE70..U+FEFF). For the bundled Vazirmatn this is pixel-identical to
//! what HarfBuzz would produce: the font's own GSUB `init`/`medi`/`fina`
//! features map every base letter straight to those codepoints (verified
//! with fontTools), and its cmap carries 100% of the forms below in BOTH
//! weights — the tables were generated against those cmaps so a form that
//! Vazirmatn lacks can never be emitted (`scripts/gen_arabic_tables.py`).
//!
//! What the shaper does to one Arabic-script run (a "piece", see `rtl.rs`):
//!
//! * every joining letter becomes its contextual form — initial/medial/
//!   final/isolated per its neighbours' joining classes;
//! * `لام` pairs ligate to U+FEF5..U+FEFC, choosing the ISOLATED or FINAL
//!   variant by whether anything joins into the lam — the same two-variant
//!   model HarfBuzz's own fallback shaper uses (`uniFEDF+uniFE8E → FEFB`,
//!   `uniFEE0+uniFE8E → FEFC`);
//! * ZWNJ (U+200C) is consumed: the letter before it takes its closing
//!   form, the letter after its opening form — the cursive break the mark
//!   asks for, with NO space and NO mark left for a terminal to mishandle
//!   (the v0.9.16 space substitution is retired);
//! * ZWJ (U+200D) is consumed the other way: the neighbours take their
//!   joined forms;
//! * combining marks (harakat) are transparent to every neighbour decision
//!   and pass through unchanged;
//! * digits, punctuation and unknown letters pass through unchanged.
//!
//! The output is still in LOGICAL order — `rtl.rs` decides per terminal
//! whether to send it as-is (shaping terminals such as kitty reverse each
//! Arabic run themselves) or pre-reversed for display (every terminal
//! without an Arabic shaper).
//!
//! Provenance of the data: joining classes and base→form mappings are
//! HarfBuzz 11.3.0's own `joining_table`/`shaping_table`
//! (`hb-ot-shaper-arabic-table.hh`) — the exact data kitty's shaper uses —
//! filtered to the entries whose forms exist in both bundled Vazirmatn
//! weights. Regenerate with `scripts/gen_arabic_tables.py`.

use unicode_bidi::BidiClass;

// ── Joining classes ─────────────────────────────────────────────────────────

/// The Unicode joining types the algorithm needs (transparent marks are
/// classified locally, see [`is_transparent`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Joining {
    /// Joins to the previous letter only (ا د ذ ر ز ژ و …).
    Right,
    /// Joins on both sides (ب ت س … and the Persian پ چ ک گ ی).
    Dual,
    /// Join-causing connector (tatweel, ZWJ).
    Cause,
    /// Everything else — never joins (digits, punctuation, ZWNJ, …).
    Non,
}

impl Joining {
    /// Can a letter of this class connect to the letter that FOLLOWS it?
    fn joins_forward(self) -> bool {
        matches!(self, Joining::Dual | Joining::Cause)
    }

    /// Can a letter of this class connect to the letter that PRECEDES it?
    fn joins_backward(self) -> bool {
        matches!(self, Joining::Right | Joining::Dual | Joining::Cause)
    }
}

/// Joining classes for the Arabic block and the zero-width marks, from
/// HarfBuzz's joining_table (`scripts/gen_arabic_tables.py`). Anything not
/// listed is non-joining.
const JOINING_RUNS: &[(u32, u32, Joining)] = &[
    (0x0600, 0x0605, Joining::Non),
    (0x0608, 0x0608, Joining::Non),
    (0x060B, 0x060B, Joining::Non),
    (0x0620, 0x0620, Joining::Dual),
    (0x0621, 0x0621, Joining::Non),
    (0x0622, 0x0625, Joining::Right),
    (0x0626, 0x0626, Joining::Dual),
    (0x0627, 0x0627, Joining::Right),
    (0x0628, 0x0628, Joining::Dual),
    (0x0629, 0x0629, Joining::Right),
    (0x062A, 0x062E, Joining::Dual),
    (0x062F, 0x0632, Joining::Right),
    (0x0633, 0x063A, Joining::Dual),
    (0x0640, 0x0640, Joining::Cause),
    (0x0641, 0x0647, Joining::Dual),
    (0x0648, 0x0648, Joining::Right),
    (0x0649, 0x064A, Joining::Dual),
    (0x066E, 0x066F, Joining::Dual),
    (0x0671, 0x0673, Joining::Right),
    (0x0674, 0x0674, Joining::Non),
    (0x0675, 0x0677, Joining::Right),
    (0x0678, 0x0687, Joining::Dual),
    (0x0688, 0x0699, Joining::Right),
    (0x069A, 0x06BF, Joining::Dual),
    (0x06C0, 0x06C0, Joining::Right),
    (0x06C1, 0x06C2, Joining::Dual),
    (0x06C3, 0x06CB, Joining::Right),
    (0x06CC, 0x06CC, Joining::Dual),
    (0x06CD, 0x06CD, Joining::Right),
    (0x06CE, 0x06CE, Joining::Dual),
    (0x06CF, 0x06CF, Joining::Right),
    (0x06D0, 0x06D1, Joining::Dual),
    (0x06D2, 0x06D3, Joining::Right),
    (0x06D5, 0x06D5, Joining::Right),
    (0x06FA, 0x06FC, Joining::Dual),
    (0x06FF, 0x06FF, Joining::Dual),
    // The zero-width marks (HarfBuzz assigns the same classes).
    (0x200B, 0x200B, Joining::Non), // ZWSP — also a hard non-joiner
    (0x200C, 0x200C, Joining::Non), // ZWNJ
    (0x200D, 0x200D, Joining::Cause), // ZWJ
    (0x200E, 0x200F, Joining::Non), // LRM / RLM
    (0x061C, 0x061C, Joining::Non), // ALM
];

fn joining_of(ch: char) -> Joining {
    let code = ch as u32;
    for &(first, last, joining) in JOINING_RUNS {
        if code >= first && code <= last {
            return joining;
        }
    }
    Joining::Non
}

/// Combining marks are transparent: they ride their base letter and never
/// influence any joining decision. Detected through the bidi class (every
/// non-spacing mark is `NSM`), so no new dependency is needed.
fn is_transparent(ch: char) -> bool {
    unicode_bidi::bidi_class(ch) == BidiClass::NSM
}

// ── Contextual forms ────────────────────────────────────────────────────────

/// (base, initial, medial, final, isolated) for every letter whose forms
/// exist in BOTH bundled Vazirmatn weights — from HarfBuzz's shaping_table
/// (`scripts/gen_arabic_tables.py`). `None` marks a form the letter cannot
/// take (right-joining letters have no initial/medial; ء joins nothing).
type Forms = (char, Option<char>, Option<char>, Option<char>, Option<char>);

const FORMS: &[Forms] = &[
    ('\u{0621}', None, None, None, Some('\u{FE80}')), // ء
    ('\u{0622}', None, None, Some('\u{FE82}'), Some('\u{FE81}')), // آ
    ('\u{0623}', None, None, Some('\u{FE84}'), Some('\u{FE83}')), // أ
    ('\u{0624}', None, None, Some('\u{FE86}'), Some('\u{FE85}')), // ؤ
    ('\u{0625}', None, None, Some('\u{FE88}'), Some('\u{FE87}')), // إ
    ('\u{0626}', Some('\u{FE8B}'), Some('\u{FE8C}'), Some('\u{FE8A}'), Some('\u{FE89}')), // ئ
    ('\u{0627}', None, None, Some('\u{FE8E}'), Some('\u{FE8D}')), // ا
    ('\u{0628}', Some('\u{FE91}'), Some('\u{FE92}'), Some('\u{FE90}'), Some('\u{FE8F}')), // ب
    ('\u{0629}', None, None, Some('\u{FE94}'), Some('\u{FE93}')), // ة
    ('\u{062A}', Some('\u{FE97}'), Some('\u{FE98}'), Some('\u{FE96}'), Some('\u{FE95}')), // ت
    ('\u{062B}', Some('\u{FE9B}'), Some('\u{FE9C}'), Some('\u{FE9A}'), Some('\u{FE99}')), // ث
    ('\u{062C}', Some('\u{FE9F}'), Some('\u{FEA0}'), Some('\u{FE9E}'), Some('\u{FE9D}')), // ج
    ('\u{062D}', Some('\u{FEA3}'), Some('\u{FEA4}'), Some('\u{FEA2}'), Some('\u{FEA1}')), // ح
    ('\u{062E}', Some('\u{FEA7}'), Some('\u{FEA8}'), Some('\u{FEA6}'), Some('\u{FEA5}')), // خ
    ('\u{062F}', None, None, Some('\u{FEAA}'), Some('\u{FEA9}')), // د
    ('\u{0630}', None, None, Some('\u{FEAC}'), Some('\u{FEAB}')), // ذ
    ('\u{0631}', None, None, Some('\u{FEAE}'), Some('\u{FEAD}')), // ر
    ('\u{0632}', None, None, Some('\u{FEB0}'), Some('\u{FEAF}')), // ز
    ('\u{0633}', Some('\u{FEB3}'), Some('\u{FEB4}'), Some('\u{FEB2}'), Some('\u{FEB1}')), // س
    ('\u{0634}', Some('\u{FEB7}'), Some('\u{FEB8}'), Some('\u{FEB6}'), Some('\u{FEB5}')), // ش
    ('\u{0635}', Some('\u{FEBB}'), Some('\u{FEBC}'), Some('\u{FEBA}'), Some('\u{FEB9}')), // ص
    ('\u{0636}', Some('\u{FEBF}'), Some('\u{FEC0}'), Some('\u{FEBE}'), Some('\u{FEBD}')), // ض
    ('\u{0637}', Some('\u{FEC3}'), Some('\u{FEC4}'), Some('\u{FEC2}'), Some('\u{FEC1}')), // ط
    ('\u{0638}', Some('\u{FEC7}'), Some('\u{FEC8}'), Some('\u{FEC6}'), Some('\u{FEC5}')), // ظ
    ('\u{0639}', Some('\u{FECB}'), Some('\u{FECC}'), Some('\u{FECA}'), Some('\u{FEC9}')), // ع
    ('\u{063A}', Some('\u{FECF}'), Some('\u{FED0}'), Some('\u{FECE}'), Some('\u{FECD}')), // غ
    ('\u{0641}', Some('\u{FED3}'), Some('\u{FED4}'), Some('\u{FED2}'), Some('\u{FED1}')), // ف
    ('\u{0642}', Some('\u{FED7}'), Some('\u{FED8}'), Some('\u{FED6}'), Some('\u{FED5}')), // ق
    ('\u{0643}', Some('\u{FEDB}'), Some('\u{FEDC}'), Some('\u{FEDA}'), Some('\u{FED9}')), // ك
    ('\u{0644}', Some('\u{FEDF}'), Some('\u{FEE0}'), Some('\u{FEDE}'), Some('\u{FEDD}')), // ل
    ('\u{0645}', Some('\u{FEE3}'), Some('\u{FEE4}'), Some('\u{FEE2}'), Some('\u{FEE1}')), // م
    ('\u{0646}', Some('\u{FEE7}'), Some('\u{FEE8}'), Some('\u{FEE6}'), Some('\u{FEE5}')), // ن
    ('\u{0647}', Some('\u{FEEB}'), Some('\u{FEEC}'), Some('\u{FEEA}'), Some('\u{FEE9}')), // ه
    ('\u{0648}', None, None, Some('\u{FEEE}'), Some('\u{FEED}')), // و
    ('\u{0649}', Some('\u{FBE8}'), Some('\u{FBE9}'), Some('\u{FEF0}'), Some('\u{FEEF}')), // ى
    ('\u{064A}', Some('\u{FEF3}'), Some('\u{FEF4}'), Some('\u{FEF2}'), Some('\u{FEF1}')), // ي
    ('\u{0671}', None, None, Some('\u{FB51}'), Some('\u{FB50}')),
    ('\u{0679}', Some('\u{FB68}'), Some('\u{FB69}'), Some('\u{FB67}'), Some('\u{FB66}')),
    ('\u{067E}', Some('\u{FB58}'), Some('\u{FB59}'), Some('\u{FB57}'), Some('\u{FB56}')), // پ
    ('\u{0686}', Some('\u{FB7C}'), Some('\u{FB7D}'), Some('\u{FB7B}'), Some('\u{FB7A}')), // چ
    ('\u{0688}', None, None, Some('\u{FB89}'), Some('\u{FB88}')),
    ('\u{0691}', None, None, Some('\u{FB8D}'), Some('\u{FB8C}')),
    ('\u{0698}', None, None, Some('\u{FB8B}'), Some('\u{FB8A}')), // ژ
    ('\u{06A4}', Some('\u{FB6C}'), Some('\u{FB6D}'), Some('\u{FB6B}'), Some('\u{FB6A}')),
    ('\u{06A9}', Some('\u{FB90}'), Some('\u{FB91}'), Some('\u{FB8F}'), Some('\u{FB8E}')), // ک
    ('\u{06AD}', Some('\u{FBD5}'), Some('\u{FBD6}'), Some('\u{FBD4}'), Some('\u{FBD3}')),
    ('\u{06AF}', Some('\u{FB94}'), Some('\u{FB95}'), Some('\u{FB93}'), Some('\u{FB92}')), // گ
    ('\u{06BA}', None, None, Some('\u{FB9F}'), Some('\u{FB9E}')),
    ('\u{06BE}', Some('\u{FBAC}'), Some('\u{FBAD}'), Some('\u{FBAB}'), Some('\u{FBAA}')),
    ('\u{06C6}', None, None, Some('\u{FBDA}'), Some('\u{FBD9}')),
    ('\u{06C7}', None, None, Some('\u{FBD8}'), Some('\u{FBD7}')),
    ('\u{06C8}', None, None, Some('\u{FBDC}'), Some('\u{FBDB}')),
    ('\u{06C9}', None, None, Some('\u{FBE3}'), Some('\u{FBE2}')),
    ('\u{06CB}', None, None, Some('\u{FBDF}'), Some('\u{FBDE}')),
    ('\u{06CC}', Some('\u{FBFE}'), Some('\u{FBFF}'), Some('\u{FBFD}'), Some('\u{FBFC}')), // ی
    ('\u{06D2}', None, None, Some('\u{FBAF}'), Some('\u{FBAE}')),
    ('\u{06D3}', None, None, Some('\u{FBB1}'), Some('\u{FBB0}')),
];

/// The lam-alef ligatures: (alef, isolated ligature, final ligature). The
/// FINAL variant is used when a letter joins into the lam, matching
/// HarfBuzz's fallback model (`uniFEDF+uniFE8E → FEFB`,
/// `uniFEE0+uniFE8E → FEFC`).
const LIGATURES: &[(char, char, char)] = &[
    ('\u{0622}', '\u{FEF5}', '\u{FEF6}'), // لآ
    ('\u{0623}', '\u{FEF7}', '\u{FEF8}'), // لأ
    ('\u{0625}', '\u{FEF9}', '\u{FEFA}'), // لإ
    ('\u{0627}', '\u{FEFB}', '\u{FEFC}'), // لا
];

// ── The shaper ──────────────────────────────────────────────────────────────

/// The first index at or after `from` whose character is not a transparent
/// mark (None when the run ends first).
fn next_solid(chars: &[char], from: usize) -> Option<usize> {
    let mut index = from;
    while index < chars.len() {
        if !is_transparent(chars[index]) {
            return Some(index);
        }
        index += 1;
    }
    None
}

/// Does the nearest solid character LEFT of `index` join forward — i.e. can
/// the letter at `index` connect to it? Transparent marks are skipped; the
/// ZWNJ (non-joining) blocks, the ZWJ (join-causing) connects.
fn prev_joins_forward(chars: &[char], index: usize) -> bool {
    let mut index = index;
    while index > 0 {
        index -= 1;
        if is_transparent(chars[index]) {
            continue;
        }
        return joining_of(chars[index]).joins_forward();
    }
    false
}

/// Does the nearest solid character at or after `from` join backward — i.e.
/// can the letter at `from - 1` connect to it?
fn next_joins_backward(chars: &[char], from: usize) -> bool {
    match next_solid(chars, from) {
        Some(index) => joining_of(chars[index]).joins_backward(),
        None => false,
    }
}

/// Shape one Arabic-script run from LOGICAL order into contextual
/// presentation forms, still in LOGICAL order (see the module docs). The
/// output occupies exactly the same number of terminal cells as the input:
/// letters and forms are one cell each, the lam+alef pair that
/// `unicode-width` measures as one cell becomes its one-cell ligature, and
/// the consumed ZWNJ/ZWJ/ZWSP marks never measured any.
pub fn shape_arabic(piece: &str) -> String {
    let chars: Vec<char> = piece.chars().collect();
    let mut out = String::with_capacity(piece.len());
    let mut index = 0;
    while index < chars.len() {
        let ch = chars[index];
        // The joining marks are consumed — their effect on the neighbours
        // is already encoded in the forms chosen around them.
        if matches!(ch, '\u{200B}' | '\u{200C}' | '\u{200D}') {
            index += 1;
            continue;
        }
        // Combining marks ride along, untouched and invisible to joining.
        if is_transparent(ch) {
            out.push(ch);
            index += 1;
            continue;
        }
        // Lam + alef ligature: unicode-width measures the pair as ONE cell,
        // so it must be emitted as one of the one-cell ligature forms.
        if ch == '\u{0644}' {
            if let Some(alef_index) = next_solid(&chars, index + 1) {
                if let Some(&(_, isolated, final_form)) =
                    LIGATURES.iter().find(|&&(alef, _, _)| alef == chars[alef_index])
                {
                    out.push(if prev_joins_forward(&chars, index) {
                        final_form
                    } else {
                        isolated
                    });
                    index = alef_index + 1;
                    continue;
                }
            }
        }
        // Contextual form by joining class and neighbours.
        let form = match joining_of(ch) {
            Joining::Right => {
                if prev_joins_forward(&chars, index) {
                    forms_of(ch).2
                } else {
                    forms_of(ch).3
                }
            }
            Joining::Dual => match (
                prev_joins_forward(&chars, index),
                next_joins_backward(&chars, index + 1),
            ) {
                (true, true) => forms_of(ch).1, // medial
                (false, true) => forms_of(ch).0, // initial
                (true, false) => forms_of(ch).2, // final
                (false, false) => forms_of(ch).3, // isolated
            },
            // Tatweel draws its own connector; everything else (digits,
            // punctuation, unknown letters) passes through unchanged.
            _ => None,
        };
        out.push(form.unwrap_or(ch));
        index += 1;
    }
    out
}

/// (initial, medial, final, isolated) for a base letter — None for every
/// slot when the letter has no forms in the bundled font.
fn forms_of(ch: char) -> (Option<char>, Option<char>, Option<char>, Option<char>) {
    for &(base, initial, medial, final_form, isolated) in FORMS {
        if base == ch {
            return (initial, medial, final_form, isolated);
        }
    }
    (None, None, None, None)
}

/// Does this character have contextual forms in the bundled font (and
/// therefore must never reach the terminal cells unshaped)? Digits and
/// punctuation do not — they pass through unchanged by design.
pub fn has_joining_forms(ch: char) -> bool {
    let (initial, medial, final_form, isolated) = forms_of(ch);
    initial.is_some() || medial.is_some() || final_form.is_some() || isolated.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use unicode_width::UnicodeWidthStr;

    fn shaped(text: &str) -> String {
        shape_arabic(text)
    }

    #[test]
    fn a_lone_letter_takes_its_isolated_form() {
        // ب isolated = U+FE8F; ی isolated = U+FBFC.
        assert_eq!(shaped("ب"), "\u{FE8F}");
        assert_eq!(shaped("ی"), "\u{FBFC}");
        assert_eq!(shaped("ا"), "\u{FE8D}");
        assert_eq!(shaped("ژ"), "\u{FB8A}");
    }

    #[test]
    fn a_two_letter_word_joins_initial_to_final() {
        // «اب»: ا never joins forward, so both letters stand alone —
        // isolated ا, isolated ب.
        assert_eq!(shaped("اب"), "\u{FE8D}\u{FE8F}");
        // «بب»: ب joins both ways — initial then final.
        assert_eq!(shaped("بب"), "\u{FE91}\u{FE90}");
    }

    #[test]
    fn middle_letters_take_the_medial_form() {
        // «ببب»: initial, medial, final.
        assert_eq!(shaped("ببب"), "\u{FE91}\u{FE92}\u{FE90}");
        // «سالم» without the lam-alef ligature impossible — use «مثقل»:
        // م initial, ث medial, ق medial, ل final.
        assert_eq!(
            shaped("مثقل"),
            "\u{FEE3}\u{FE9C}\u{FED8}\u{FEDE}"
        );
    }

    #[test]
    fn right_joining_letters_never_take_initial_or_medial() {
        // «ارب»: ا isolated, ر isolated (the ا does not join forward),
        // ب isolated (the ر does not join forward either).
        assert_eq!(shaped("ارب"), "\u{FE8D}\u{FEAD}\u{FE8F}");
        // «بر»: ب initial, ر final — connected.
        assert_eq!(shaped("بر"), "\u{FE91}\u{FEAE}");
    }

    #[test]
    fn lam_alef_ligates_with_the_contextual_variant() {
        // «سلام»: س initial, the lam-alef FINAL ligature (س joins into it),
        // م isolated (the alef never joins forward).
        assert_eq!(shaped("سلام"), "\u{FEB3}\u{FEFC}\u{FEE1}");
        // «لا» alone: the ISOLATED ligature.
        assert_eq!(shaped("لا"), "\u{FEFB}");
        // «الا»: ا isolated, lam-alef final (nothing joins into the lam —
        // the ا before it does not join forward)… wait: the ا does NOT join
        // forward, so the lam takes nothing from it → ISOLATED ligature.
        assert_eq!(shaped("الا"), "\u{FE8D}\u{FEFB}");
        // «بلا»: ب initial joins into the lam → FINAL ligature, ا… none
        // after; «بلا» = ب + لا(final).
        assert_eq!(shaped("بلا"), "\u{FE91}\u{FEFC}");
        // Every alef variant has its own ligature pair.
        assert_eq!(shaped("لآ"), "\u{FEF5}");
        assert_eq!(shaped("لأ"), "\u{FEF7}");
        assert_eq!(shaped("لإ"), "\u{FEF9}");
        assert_eq!(shaped("بلآ"), "\u{FE91}\u{FEF6}");
    }

    #[test]
    fn zwnj_breaks_the_join_without_a_space() {
        // «می‌کند»: م initial, ی FINAL (closed by the ZWNJ), ک INITIAL
        // (opened by it), ن medial, د final. No space, no mark.
        assert_eq!(
            shaped("می\u{200C}کند"),
            "\u{FEE3}\u{FBFD}\u{FB90}\u{FEE8}\u{FEAA}"
        );
        // «سایت‌ها» = س ا ی ت ZWNJ ه ا: س initial (joining the ا),
        // ا FINAL (joined by the س), ی initial (the ا does not join
        // forward), ت final (closed by the mark), ه initial (opened by
        // it), ا final (joined by ه).
        assert_eq!(
            shaped("سایت\u{200C}ها"),
            "\u{FEB3}\u{FE8E}\u{FBFE}\u{FE96}\u{FEEB}\u{FE8E}"
        );
        // The mark itself never survives.
        assert!(!shaped("a\u{200C}b").contains('\u{200C}'));
        // A ZWNJ between lam and alef blocks the ligature, as written
        // Persian requires (می‌لای… never merges).
        assert_eq!(shaped("ل\u{200C}ا"), "\u{FEDD}\u{FE8D}");
    }

    #[test]
    fn zwj_forces_the_join_and_is_consumed() {
        // «می» + ZWJ + «کند» — the joiner connects both sides: ی MEDIAL,
        // ک MEDIAL, exactly like the fully joined «میکند».
        assert_eq!(
            shaped("می\u{200D}کند"),
            "\u{FEE3}\u{FBFF}\u{FB91}\u{FEE8}\u{FEAA}"
        );
        assert!(!shaped("می\u{200D}کند").contains('\u{200D}'));
    }

    #[test]
    fn digits_and_punctuation_pass_through_unchanged() {
        assert_eq!(shaped("۰۱۲۳۴۵۶۷۸۹"), "۰۱۲۳۴۵۶۷۸۹");
        assert_eq!(shaped("۴۵٪"), "۴۵٪");
        assert_eq!(shaped("،؟؛"), "،؟؛");
    }

    #[test]
    fn combining_marks_ride_along_and_never_break_a_join() {
        // A fatha between two joinable letters: transparent — ب initial,
        // mark, ب final.
        assert_eq!(
            shaped("ب\u{064E}ب"),
            "\u{FE91}\u{064E}\u{FE90}"
        );
    }

    #[test]
    fn non_arabic_text_passes_through_unchanged() {
        assert_eq!(shaped("Sakura Starter"), "Sakura Starter");
        assert_eq!(shaped("12.5 MB"), "12.5 MB");
        assert_eq!(shaped(""), "");
    }

    #[test]
    fn the_output_occupies_exactly_the_measured_cells() {
        // unicode-width counts lam+alef as ONE cell; the ligature keeps
        // that width. Every other letter is one cell before and after.
        for text in [
            "سلام",
            "دنیا",
            "می\u{200C}کند",
            "سایت\u{200C}ها",
            "برنامه",
            "تنظیمات",
            "عینی",
            "۴۵٪",
            "به\u{200C}روز",
            "حالا",
        ] {
            let output = shaped(text);
            assert_eq!(
                UnicodeWidthStr::width(output.as_str()),
                UnicodeWidthStr::width(text),
                "width changed for {text:?} → {output:?}"
            );
        }
    }

    #[test]
    fn persian_words_shape_exactly_like_the_reference_renderer() {
        // «برنامه» = ب-ر-ن-ا-م-ه: ب initial (joining ر), ر final (joined
        // by ب), ن initial (the ر does not join forward), ا final (joined
        // by ن), م initial (the ا does not join forward), ه final (joined
        // by م).
        assert_eq!(
            shaped("برنامه"),
            "\u{FE91}\u{FEAE}\u{FEE7}\u{FE8E}\u{FEE3}\u{FEEA}"
        );
        // «تنظیمات» = ت-ن-ظ-ی-م-ا-ت: ت initial, ن medial, ظ medial,
        // ی medial, م medial, ا final, ت isolated (the alef never joins
        // forward).
        assert_eq!(
            shaped("تنظیمات"),
            "\u{FE97}\u{FEE8}\u{FEC8}\u{FBFF}\u{FEE4}\u{FE8E}\u{FE95}"
        );
    }
}
