//! Sakura Terminal glyph set — the RA-007 Unicode set with its complete
//! ASCII fallback (Blueprint §22.3).
//!
//! v0.9.13: the "auto" detection mode is RETIRED — the stored preference
//! is a plain on/off whose shipped state is the Unicode set (ASCII art
//! off). `--ascii` on the command line still forces the ASCII set for one
//! session without rewriting the saved preference.

use ratatui::symbols;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Glyphs {
    /// True when this is the ASCII fallback set (v0.9.17: screens pick
    /// ASCII stand-ins for fixed-text markers, e.g. the process category
    /// glyphs).
    pub is_ascii: bool,
    /// Rounded box corners.
    pub tl: &'static str,
    pub tr: &'static str,
    pub bl: &'static str,
    pub br: &'static str,
    /// Horizontal/vertical edges.
    pub h: &'static str,
    pub v: &'static str,
    /// Mid-row separators with a title in the edge.
    pub ml: &'static str,
    pub mr: &'static str,
    pub bar_full: &'static str,
    pub bar_empty: &'static str,
    pub ok: &'static str,
    pub bad: &'static str,
    pub warn: &'static str,
    pub unk: &'static str,
    pub dot: &'static str,
    pub up: &'static str,
    pub dn: &'static str,
    pub mark: &'static str,
    pub blossom: &'static str,
    pub mark2: &'static str,
}

impl Glyphs {
    /// The Unicode reference set.
    pub fn unicode() -> Self {
        Self {
            is_ascii: false,
            tl: "╭",
            tr: "╮",
            bl: "╰",
            br: "╯",
            h: symbols::line::HORIZONTAL,
            v: symbols::line::VERTICAL,
            ml: "├",
            mr: "┤",
            bar_full: "━",
            bar_empty: symbols::line::HORIZONTAL,
            ok: "✓",
            bad: "✗",
            warn: "!",
            unk: "?",
            dot: "·",
            up: "▲",
            dn: "▼",
            mark: "▶",
            blossom: "✿",
            mark2: "▶▶",
        }
    }

    /// The complete ASCII fallback set.
    pub fn ascii() -> Self {
        Self {
            is_ascii: true,
            tl: "+",
            tr: "+",
            bl: "+",
            br: "+",
            h: "-",
            v: "|",
            ml: "+",
            mr: "+",
            bar_full: "#",
            bar_empty: "-",
            ok: "+",
            bad: "x",
            warn: "!",
            unk: "?",
            dot: ".",
            up: "^",
            dn: "v",
            mark: ">",
            blossom: "*",
            mark2: ">>",
        }
    }

    /// Resolve the glyph mode from the stored preference: "ascii" selects
    /// the ASCII fallback set; anything else ("unicode", the retired
    /// "auto", unknown values) selects the Unicode reference set — the
    /// v0.9.13 plain on/off whose shipped state is Unicode.
    pub fn resolve(preference: &str) -> Self {
        if preference.eq_ignore_ascii_case("ascii") {
            Self::ascii()
        } else {
            Self::unicode()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_modes_are_honoured() {
        assert_eq!(Glyphs::resolve("unicode"), Glyphs::unicode());
        assert_eq!(Glyphs::resolve("ascii"), Glyphs::ascii());
        // v0.9.13: the retired "auto" value and unknown garbage resolve to
        // the Unicode set — the shipped default of the plain on/off.
        assert_eq!(Glyphs::resolve("AUTO"), Glyphs::unicode());
        assert_eq!(Glyphs::resolve("emoji"), Glyphs::unicode());
        assert_eq!(Glyphs::resolve(""), Glyphs::unicode());
    }

    #[test]
    fn ascii_set_uses_only_ascii_characters() {
        let ascii = Glyphs::ascii();
        for text in [
            ascii.tl,
            ascii.tr,
            ascii.bl,
            ascii.br,
            ascii.h,
            ascii.v,
            ascii.ml,
            ascii.mr,
            ascii.bar_full,
            ascii.bar_empty,
            ascii.ok,
            ascii.bad,
            ascii.warn,
            ascii.unk,
            ascii.dot,
            ascii.up,
            ascii.dn,
            ascii.mark,
            ascii.blossom,
            ascii.mark2,
        ] {
            assert!(text.is_ascii(), "non-ASCII glyph in fallback set: {text:?}");
        }
    }
}
