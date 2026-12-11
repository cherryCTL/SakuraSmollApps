//! Sakura Terminal artwork: the product tree mark and the deterministic
//! privacy grove — both exact ports of the RA-007 generators.
//!
//! The grove is fully deterministic (integer arithmetic on coordinates), so
//! it never changes between frames, exactly like the reference. Output is a
//! grid of cells pre-coloured by semantic class (`pink`/`rose`/`trunk`) so
//! the frame builders can lay it on the Island surface.

use crate::line::Ln;
use crate::theme::TuiTheme;
use ratatui::style::{Color, Style};

/// The large product mark (26 columns, 10 rows) shown beside the main box on
/// wide terminals — English letter-spaced brand rows.
pub const TREE_BIG: [&str; 10] = [
    "        .@@@@@@.",
    "     .@@@o@@@@@o@@.   .",
    "    @@o@@@@@@@@@@o@@@",
    "     ~@@@o@@@@@@@o@@~",
    "  ,    ~~@@@@\\|/@@@~~  .",
    "     .         |         ,",
    "   ,          /|\\    .",
    "           ___|___",
    "      S A K U R A",
    "        NetScope",
];

/// The small product mark (11 columns, 6 rows) used on mid-size terminals.
pub const TREE_SMALL: [&str; 6] = [
    "  .@@@@@.  ",
    " @@o@@@o@@ ",
    "  ~@\\|/@~  ",
    "    \\|/    ",
    "     |     ",
    "  Sakura   ",
];

/// The large product mark (26 columns, 10 rows) beside the main box.
pub fn tree_big() -> &'static [&'static str; 10] {
    &TREE_BIG
}

/// The small product mark (11 columns, 6 rows).
pub fn tree_small() -> &'static [&'static str; 6] {
    &TREE_SMALL
}

/// The brand-row words the colourizer styles as title text.
fn is_brand_row(line: &str) -> bool {
    line.contains("S A K U R A")
        || line.contains("Sakura")
        || line.contains("NetScope")
}

/// Colour one artwork line exactly like the reference `colorize_art`:
/// title words are pink/rose, petals pink/rose, trunk strokes brown.
pub fn colorize_art(line: &str, theme: &TuiTheme) -> Ln {
    if is_brand_row(line) {
        if line.contains("NetScope") {
            return Ln::styled(line, Style::new().fg(theme.rose));
        }
        return Ln::styled(line, theme.bold(theme.pink));
    }
    let source = line.to_string();
    let mut out = Ln::new();
    for character in source.chars() {
        match character {
            '@' => {
                out.push("@", Style::new().fg(theme.pink));
            }
            'o' => {
                out.push("o", Style::new().fg(theme.rose));
            }
            '.' | ',' => {
                out.push(character.to_string(), Style::new().fg(theme.pink));
            }
            '~' => {
                out.push(character.to_string(), Style::new().fg(theme.rose));
            }
            '|' | '/' | '\\' | '_' => {
                out.push(character.to_string(), Style::new().fg(theme.brown));
            }
            _ => {
                out.push(character.to_string(), Style::new());
            }
        }
    }
    out
}

// ── The privacy grove ───────────────────────────────────────────────────────

const FT_L: [&str; 7] = [
    "   .@@@@@.   ",
    " .@@o@@@o@@. ",
    "@@@o@@@@@o@@@",
    " ~@@o@@@o@@~ ",
    "    ~\\|/~    ",
    "      |      ",
    "    _/|\\_    ",
];

const FT_M: [&str; 4] = [" .@@@@@. ", "@@o@@@o@@", " ~@\\|/@~ ", "    |    "];

const FT_S: [&str; 3] = [".@@@.", "~@|@~", "  |  "];

/// Cell classes: pink petal, rose petal, trunk stroke, plain.
#[derive(Clone, Copy, PartialEq, Eq)]
enum CellClass {
    Pink,
    Rose,
    Trunk,
    Plain,
}

const PETALS: [char; 5] = ['.', ',', '*', 'o', '~'];

/// The deterministic grove: `inner_width` × `height` cells, bounded to the
/// reference's safe maximum working area (320 × 64, 20 000 cells).
pub fn build_forest(inner_width: usize, height: usize, theme: &TuiTheme) -> Vec<Ln> {
    let target_w = inner_width;
    let target_h = height;
    let mut w = inner_width.max(1);
    let mut h = height.max(1);
    // Avoid unbounded cell grids on unusually large terminals.
    if w > 320 {
        w = 320;
    }
    if h > 64 {
        h = 64;
    }
    while w * h > 20_000 {
        if w >= h && w > 80 {
            w = (w + 1) / 2;
        } else {
            h = (h + 1) / 2;
        }
    }

    let mut cells = vec![(' ', CellClass::Plain); w * h];

    // Petals in the air and on the ground.
    for y in 0..h {
        for x in 0..w {
            let index = y * w + x;
            if y == h - 1 {
                let k = (((x as i64 * 1_103_515_245 + 12_345) >> 8) % 13) as i64;
                if k < 9 {
                    let petal = PETALS
                        [(((x as i64 * 1_664_525 + 1_013_904_223) >> 11).rem_euclid(5)) as usize];
                    cells[index].0 = petal;
                    cells[index].1 = if (x as i64 + k) % 2 != 0 {
                        CellClass::Pink
                    } else {
                        CellClass::Rose
                    };
                }
            } else if y == h - 2 {
                if (((x as i64 + 7) * 1_103_515_245 + 12_345) >> 9).rem_euclid(11) < 2 {
                    let petal = PETALS[(((x as i64 + 3) * 1_664_525 + 1_013_904_223) >> 12)
                        .rem_euclid(5) as usize];
                    cells[index].0 = petal;
                    cells[index].1 = if x % 2 != 0 {
                        CellClass::Pink
                    } else {
                        CellClass::Rose
                    };
                }
            } else if (((x as i64 * 31 + y as i64 * 17 + 5) * 1_103_515_245 + 12_345) >> 10)
                .rem_euclid(29)
                == 0
            {
                cells[index].0 = '.';
                cells[index].1 = if y % 2 != 0 {
                    CellClass::Pink
                } else {
                    CellClass::Rose
                };
            }
        }
    }

    // Trees of different sizes, largest first, skipped when they would overlap.
    let mut occupied = vec![false; w];
    for spec in [
        ("L", 8i64),
        ("L", 93),
        ("M", 25),
        ("M", 75),
        ("S", 17),
        ("S", 34),
        ("S", 44),
        ("S", 57),
        ("S", 66),
        ("S", 84),
        ("M", 50),
    ] {
        let rows: &[&str] = match spec.0 {
            "L" => &FT_L,
            "M" => &FT_M,
            _ => &FT_S,
        };
        let th = rows.len();
        let tw = rows[0].chars().count();
        let cx = w as i64 * spec.1 / 100;
        let tx = cx - tw as i64 / 2;
        if tx < 0 || tx + tw as i64 > w as i64 {
            continue;
        }
        let tx = tx as usize;
        if (tx.saturating_sub(1)..=(tx + tw).min(w)).any(|x| x < w && occupied[x]) {
            continue;
        }
        for x in tx..(tx + tw).min(w) {
            occupied[x] = true;
        }
        let y0 = h.saturating_sub(1 + th);
        for (r, row) in rows.iter().enumerate() {
            for (c, character) in row.chars().enumerate() {
                if character == ' ' {
                    continue;
                }
                let class = match character {
                    '@' | '.' | ',' => CellClass::Pink,
                    'o' | '~' => CellClass::Rose,
                    _ => CellClass::Trunk,
                };
                if tx + c < w && y0 + r < h {
                    cells[(y0 + r) * w + tx + c] = (character, class);
                }
            }
        }
    }

    // Render runs of the same class as styled spans.
    let mut forest: Vec<Ln> = Vec::with_capacity(h);
    for y in 0..h {
        let mut line = Ln::new();
        let mut current = CellClass::Plain;
        let mut run = String::new();
        for x in 0..w {
            let (character, class) = cells[y * w + x];
            if class != current && !run.is_empty() {
                line.push(std::mem::take(&mut run), class_style(current, theme));
            }
            current = class;
            run.push(character);
        }
        if !run.is_empty() {
            line.push(run, class_style(current, theme));
        }
        forest.push(line);
    }

    // If the terminal is wider/taller than the bounded canvas, pad centred.
    if target_w > w {
        let pad_left = (target_w - w) / 2;
        for line in &mut forest {
            let mut padded = Ln::new();
            padded.gap(pad_left, None);
            padded.push_ln(line);
            *line = padded;
        }
    }
    if target_h > h {
        let top_pad = (target_h - h) / 2;
        let bottom_pad = target_h - h - top_pad;
        let mut padded: Vec<Ln> = Vec::with_capacity(target_h);
        for _ in 0..top_pad {
            padded.push(Ln::new());
        }
        padded.extend(forest);
        for _ in 0..bottom_pad {
            padded.push(Ln::new());
        }
        forest = padded;
    }
    forest
}

fn class_style(class: CellClass, theme: &TuiTheme) -> Style {
    match class {
        CellClass::Pink => Style::new().fg(theme.pink),
        CellClass::Rose => Style::new().fg(theme.rose),
        CellClass::Trunk => Style::new().fg(theme.brown),
        CellClass::Plain => Style::new().fg(Color::Reset),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::ColorCap;
    use sakura_netscope_core::theme::Appearance;

    fn theme() -> TuiTheme {
        TuiTheme::resolve("violet-purple", Appearance::Dark, ColorCap::TrueColor)
    }

    #[test]
    fn forest_is_deterministic_and_sized() {
        let theme = theme();
        let first = build_forest(60, 10, &theme);
        let second = build_forest(60, 10, &theme);
        assert_eq!(
            first.iter().map(Ln::plain).collect::<Vec<_>>(),
            second.iter().map(Ln::plain).collect::<Vec<_>>()
        );
        assert_eq!(first.len(), 10);
        for line in &first {
            assert!(line.width() <= 60);
        }
    }

    #[test]
    fn forest_bounds_huge_canvases() {
        let theme = theme();
        let forest = build_forest(1000, 200, &theme);
        assert_eq!(forest.len(), 200);
        for line in &forest {
            assert!(line.width() <= 1000); // centred padding stays bounded
        }
    }

    #[test]
    fn tree_mark_colouring_uses_the_reference_classes() {
        let theme = theme();
        let line = colorize_art(TREE_BIG[0], &theme);
        assert!(line.plain().contains('@'));
        let title = colorize_art(TREE_BIG[8], &theme);
        assert!(!title.spans.is_empty());
    }
}
