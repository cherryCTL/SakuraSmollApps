//! The Sakura Terminal frame grammar — an exact Rust port of the RA-007 frame
//! builders (`box_top`, `box_mid`, `box_row`, `box_bottom`, `kv`, `make_bar`,
//! `make_sep`).
//!
//! A line is a sequence of styled text segments; every helper works in
//! terminal *cell* widths (Unicode width per grapheme), never byte or scalar
//! counts. Styles live outside the text, so they never count as visible
//! cells — the structured equivalent of the reference's visible-length
//! arithmetic.
//!
//! v0.9.83: the Persian shaping intake is RETIRED with the RTL pipeline —
//! the TUI renders the English catalogue only.

use crate::glyphs::Glyphs;
use crate::theme::TuiTheme;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use sakura_netscope_core::i18n::Texts;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// One styled segment of a row.
#[derive(Clone, Debug, Default)]
pub struct LineSpan {
    pub text: String,
    pub style: Style,
}

/// One styled terminal row.
#[derive(Clone, Debug, Default)]
pub struct Ln {
    pub spans: Vec<LineSpan>,
}

impl Ln {
    pub fn new() -> Self {
        Self::default()
    }

    /// Plain, unstyled text.
    pub fn text(value: impl AsRef<str>) -> Self {
        let mut line = Self::new();
        line.push(value, Style::new());
        line
    }

    /// One styled segment.
    pub fn styled(value: impl AsRef<str>, style: Style) -> Self {
        let mut line = Self::new();
        line.push(value, style);
        line
    }

    /// Adopt one already-built span as-is — the frame builders re-emit
    /// title spans onto the Island surface.
    pub fn push_span(&mut self, span: LineSpan) -> &mut Self {
        if !span.text.is_empty() {
            self.spans.push(span);
        }
        self
    }

    pub fn push(&mut self, value: impl AsRef<str>, style: Style) -> &mut Self {
        self.push_span(LineSpan {
            text: value.as_ref().to_string(),
            style,
        })
    }

    pub fn push_ln(&mut self, other: &Ln) -> &mut Self {
        self.spans.extend(other.spans.iter().cloned());
        self
    }

    pub fn is_empty(&self) -> bool {
        self.spans.iter().all(|span| span.text.is_empty())
    }

    /// Visible width in terminal cells (grapheme-cluster aware).
    pub fn width(&self) -> usize {
        self.spans.iter().map(|span| span.text.width()).sum()
    }

    /// Append spaces until the line is exactly `width` cells wide.
    pub fn pad_to(&mut self, width: usize, bg: Option<Color>) -> &mut Self {
        let current = self.width();
        if current < width {
            let style = Style::new().bg(bg.unwrap_or(Color::Reset));
            self.push_span(LineSpan {
                text: " ".repeat(width - current),
                style,
            });
        }
        self
    }

    /// Append `count` spaces.
    pub fn gap(&mut self, count: usize, bg: Option<Color>) -> &mut Self {
        if count > 0 {
            let style = Style::new().bg(bg.unwrap_or(Color::Reset));
            self.push_span(LineSpan {
                text: " ".repeat(count),
                style,
            });
        }
        self
    }

    /// Cut the line at `width` cells without breaking grapheme clusters.
    pub fn truncate(&mut self, width: usize) -> &mut Self {
        let mut kept: Vec<LineSpan> = Vec::new();
        let mut used = 0usize;
        'outer: for span in &self.spans {
            let mut chunk = String::new();
            for grapheme in span.text.graphemes(true) {
                let grapheme_width = grapheme.width();
                if used + grapheme_width > width {
                    // The partial chunk built so far still fits.
                    if !chunk.is_empty() {
                        kept.push(LineSpan {
                            text: chunk,
                            style: span.style,
                        });
                    }
                    break 'outer;
                }
                chunk.push_str(grapheme);
                used += grapheme_width;
            }
            if !chunk.is_empty() {
                kept.push(LineSpan {
                    text: chunk,
                    style: span.style,
                });
            }
        }
        self.spans = kept;
        self
    }

    /// Pad or truncate to exactly `width` cells.
    pub fn fit(&mut self, width: usize, bg: Option<Color>) -> &mut Self {
        if self.width() > width {
            self.truncate(width);
        }
        self.pad_to(width, bg);
        self
    }

    /// Apply a background colour to every span that has none (surface fill).
    pub fn paint_bg(&mut self, bg: Option<Color>) -> &mut Self {
        if let Some(bg) = bg {
            for span in &mut self.spans {
                if span.style.bg.is_none() {
                    span.style.bg = Some(bg);
                }
            }
        }
        self
    }

    /// Convert into a Ratatui line for rendering.
    pub fn render(&self) -> Line<'static> {
        Line::from(
            self.spans
                .iter()
                .map(|span| Span::styled(span.text.clone(), span.style))
                .collect::<Vec<_>>(),
        )
    }

    /// The plain text content (used for width tests).
    pub fn plain(&self) -> String {
        self.spans.iter().map(|span| span.text.as_str()).collect()
    }
}

/// v0.9.6: truncate a title so `box_top`/`box_mid` rows always fit their
/// measured width (the reference's long main title overflowed 40-column
/// terminals).
fn clamp_title(title: &Ln, budget: usize) -> Ln {
    if title.width() <= budget {
        return title.clone();
    }
    let mut clamped = title.clone();
    clamped.truncate(budget);
    clamped
}

/// `hline`: `count` repetitions of the horizontal edge glyph.
pub fn hline(g: &Glyphs, count: usize) -> String {
    g.h.repeat(count)
}

/// Fill only cells that still use the terminal's default background.
///
/// Apply this after rendering rows: some spacer spans carry `Color::Reset`,
/// which would otherwise erase a canvas background painted before rendering.
/// Explicit surface colours (Island, Input, Selected, and so on) are retained.
pub fn paint_canvas_background(
    buffer: &mut ratatui::buffer::Buffer,
    area: ratatui::layout::Rect,
    canvas: Color,
) {
    for y in area.y..area.y.saturating_add(area.height) {
        for x in area.x..area.x.saturating_add(area.width) {
            let cell = &mut buffer[(x, y)];
            if cell.bg == Color::Reset {
                cell.bg = canvas;
            }
        }
    }
}

/// v0.9.7: repaint cells that still carry the terminal's DEFAULT foreground
/// with the theme's resolved text colour. In Light appearance the whole
/// canvas is painted a light surface, and a terminal configured for a dark
/// session reports its default foreground as a light colour — every span
/// that never set an explicit foreground (plain `Style::new()` text, the
/// frame brand, typed queries) became invisible against it. Dark keeps the
/// terminal's own foreground, exactly like the reference.
pub fn paint_default_foreground(
    buffer: &mut ratatui::buffer::Buffer,
    area: ratatui::layout::Rect,
    text: Color,
) {
    for y in area.y..area.y.saturating_add(area.height) {
        for x in area.x..area.x.saturating_add(area.width) {
            let cell = &mut buffer[(x, y)];
            if cell.fg == Color::Reset {
                cell.fg = text;
            }
        }
    }
}

// ── Frame builders ──────────────────────────────────────────────────────────

/// The top frame edge with the panel title integrated into it.
/// v0.9.6: a title longer than the measured frame is truncated to fit — a
/// narrow terminal (the family minimum is 40 columns) must never let the
/// title row overflow the panel edge.
/// v0.9.7: the title strip paints the SAME interior surface as the body
/// rows (Island) — a separate elevated strip read as a differently-coloured
/// box around the title; one panel, one surface.
pub fn box_top(w: usize, title: &Ln, theme: &TuiTheme, g: &Glyphs, border: Color) -> Ln {
    let title = clamp_title(title, w.saturating_sub(5));
    let title_len = title.width();
    let fill = w.saturating_sub(title_len + 5);
    let interior = theme.island_bg;
    let mut line = Ln::new();
    // Left corner + one edge cell keep the default background, exactly like
    // the reference sequence (bg switch starts after the first edge cell).
    line.push(g.tl, Style::new().fg(border));
    line.push(g.h, Style::new().fg(border));
    // Title strip on the panel's interior surface.
    line.push(" ", Style::new().bg(interior.unwrap_or(Color::Reset)));
    for span in &title.spans {
        let mut span = span.clone();
        if span.style.bg.is_none() {
            span.style.bg = interior;
        }
        line.push_span(span);
    }
    line.push(
        " ",
        Style::new().fg(border).bg(interior.unwrap_or(Color::Reset)),
    );
    line.push(
        hline(g, fill),
        Style::new().fg(border).bg(interior.unwrap_or(Color::Reset)),
    );
    line.push(
        g.tr,
        Style::new().fg(border).bg(interior.unwrap_or(Color::Reset)),
    );
    line
}

/// A mid-frame divider row with an embedded section title and optional
/// right-aligned text (scroll indicators etc.). The same v0.9.6 title
/// clamp applies so long titles/right labels never overflow the frame.
pub fn box_mid(
    w: usize,
    title: &Ln,
    right: Option<&Ln>,
    theme: &TuiTheme,
    g: &Glyphs,
    border: Color,
) -> Ln {
    let right_len = right.map(|r| r.width()).unwrap_or(0);
    let budget = w.saturating_sub(right_len + 8);
    let title = clamp_title(title, budget);
    let title_len = title.width();
    let island = theme.island_bg;
    let fill = if right.is_some() {
        w.saturating_sub(title_len + right_len + 8)
    } else {
        w.saturating_sub(title_len + 5)
    };
    let mut line = Ln::new();
    line.push(g.ml, Style::new().fg(border));
    line.push(g.h, Style::new().fg(border));
    line.push(" ", Style::new().bg(island.unwrap_or(Color::Reset)));
    for span in &title.spans {
        let mut span = span.clone();
        if span.style.bg.is_none() {
            span.style.bg = island;
        }
        line.push_span(span);
    }
    line.push(
        " ",
        Style::new().fg(border).bg(island.unwrap_or(Color::Reset)),
    );
    line.push(
        hline(g, fill),
        Style::new().fg(border).bg(island.unwrap_or(Color::Reset)),
    );
    if let Some(right) = right {
        line.push(" ", Style::new().bg(island.unwrap_or(Color::Reset)));
        for span in &right.spans {
            let mut span = span.clone();
            if span.style.bg.is_none() {
                span.style.bg = island;
            }
            line.push_span(span);
        }
        line.push(
            " ",
            Style::new().fg(border).bg(island.unwrap_or(Color::Reset)),
        );
        line.push(
            g.h,
            Style::new().fg(border).bg(island.unwrap_or(Color::Reset)),
        );
    }
    line.push(g.mr, Style::new().fg(border));
    line
}

/// The bottom frame edge.
pub fn box_bottom(w: usize, g: &Glyphs, border: Color) -> Ln {
    let mut line = Ln::new();
    line.push(g.bl, Style::new().fg(border));
    line.push(hline(g, w.saturating_sub(2)), Style::new().fg(border));
    line.push(g.br, Style::new().fg(border));
    line
}

/// One body row: `│ content… │` with the interior on the Island surface.
/// The content is padded/truncated to exactly `w - 4` cells.
pub fn box_row(w: usize, content: &Ln, theme: &TuiTheme, g: &Glyphs, border: Color) -> Ln {
    let island = theme.island_bg;
    let mut inner = content.clone();
    // Apply the Island background to foreground-styled spans as well as the
    // padding. Without this, Light mode only coloured empty cells while most
    // text kept the terminal's original background. Explicit backgrounds
    // (for example, the selected surface) remain untouched.
    inner.paint_bg(island);
    inner.fit(w.saturating_sub(4), island);
    let mut line = Ln::new();
    line.push(g.v, Style::new().fg(border));
    line.push(" ", Style::new().bg(island.unwrap_or(Color::Reset)));
    line.push_ln(&inner);
    line.push(" ", Style::new().bg(island.unwrap_or(Color::Reset)));
    line.push(g.v, Style::new().fg(border));
    line
}

// ── Small value builders ────────────────────────────────────────────────────

/// Side-by-side concatenation of two equally-shaped box frames with one
/// separating space between them (the dashboard's panel join, shared with
/// the SSH screen's island pair). The taller frame wins; missing rows of
/// the shorter one pass as blanks.
pub fn join_rows(a: &[Ln], b: &[Ln]) -> Vec<Ln> {
    let height = a.len().max(b.len());
    let mut out = Vec::with_capacity(height);
    for index in 0..height {
        let mut row = Ln::new();
        if let Some(left) = a.get(index) {
            row.push_ln(left);
        }
        row.push(" ", Style::new());
        if let Some(right) = b.get(index) {
            row.push_ln(right);
        }
        out.push(row);
    }
    out
}

/// Semantic status colour for a label, ported from `clr_for`.
pub fn clr_for(label: &str, theme: &TuiTheme) -> Color {
    match label {
        "CONNECTED" | "UP" | "EXCELLENT" | "GOOD" | "ok" | "reply" | "working" => theme.green,
        "DEGRADED" | "DECENT" | "USABLE" | "LOCAL ONLY" | "warn" => theme.yellow,
        "DISCONNECTED" | "DOWN" | "POOR" | "AWFUL" | "bad" | "FAILING" => theme.red,
        _ => theme.gray,
    }
}

/// One key/value row: state icon, cyan label (min 10 cells), value.
pub fn kv(state: &str, label: &str, value: &str, theme: &TuiTheme, g: &Glyphs) -> Ln {
    let (icon, color) = match state {
        "ok" => (g.ok, theme.green),
        "warn" => (g.warn, theme.yellow),
        "bad" => (g.bad, theme.red),
        "unk" => (g.unk, theme.gray),
        _ => (g.dot, Color::Reset),
    };
    let mut line = Ln::new();
    line.push(icon, Style::new().fg(color));
    line.push(" ", Style::new());
    line.push(format!("{label:<10}"), Style::new().fg(theme.cyan));
    line.push(" ", Style::new());
    line.push(value, Style::new().fg(color));
    line
}

/// The progress bar: `[━━──]` with the fill in the semantic colour.
/// `pct < 0` renders an empty bar (unknown).
pub fn make_bar(w: usize, pct: i32, color: Color, theme: &TuiTheme, g: &Glyphs) -> Ln {
    let w = w.max(3);
    let (n, color) = if pct < 0 {
        (0usize, theme.gray)
    } else {
        ((((pct as usize) * w + 50) / 100).min(w), color)
    };
    let mut line = Ln::new();
    line.push("[", Style::new().fg(theme.gray));
    line.push(g.bar_full.repeat(n), Style::new().fg(color));
    line.push(g.bar_empty.repeat(w - n), Style::new().fg(theme.gray));
    line.push("]", Style::new().fg(theme.gray));
    line
}

/// ` 42%` / ` N/A` — fixed four cells.
pub fn pct_text(pct: i32) -> String {
    if pct >= 0 {
        format!("{pct:>3}%")
    } else {
        " N/A".into()
    }
}

/// The `── SITES · ACTIVE ──` section separator inside a panel.
/// v0.9.13: the section word localizes through the shared catalogue.
pub fn make_sep(inner: usize, state: &str, theme: &TuiTheme, g: &Glyphs, t: &Texts) -> Ln {
    let label = format!(" {} {} {} ", t.section_sites, g.dot, state);
    let fill = inner.saturating_sub(2 + label.chars().count());
    let mut line = Ln::new();
    line.push(format!("{}{}", g.h, g.h), Style::new().fg(theme.gray));
    line.push(label, theme.bold(theme.pink));
    line.push(hline(g, fill), Style::new().fg(theme.gray));
    line
}

/// Focused borders render bold, like the reference's `${BOLD}${PINK}` border.
pub fn panel_border_style(theme: &TuiTheme, focused: bool) -> Style {
    let mut style = Style::new().fg(theme.pink);
    if focused {
        style = style.add_modifier(Modifier::BOLD);
    }
    style
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::ColorCap;
    use sakura_netscope_core::theme::Appearance;

    fn test_theme() -> TuiTheme {
        TuiTheme::resolve("violet-purple", Appearance::Dark, ColorCap::TrueColor)
    }

    #[test]
    fn box_top_width_is_exact() {
        let theme = test_theme();
        let g = Glyphs::unicode();
        for width in [40usize, 60, 80] {
            let title = Ln::styled("GLOBAL", theme.bold(theme.pink));
            let line = box_top(width, &title, &theme, &g, theme.pink);
            assert_eq!(line.width(), width, "width mismatch at {width}");
        }
    }

    #[test]
    fn box_mid_with_right_text_keeps_exact_width() {
        let theme = test_theme();
        let g = Glyphs::unicode();
        let title = Ln::styled("PROVIDERS", theme.bold(theme.pink));
        let right = Ln::styled("1-10/10", Style::new().fg(theme.gray));
        let line = box_mid(60, &title, Some(&right), &theme, &g, theme.pink);
        assert_eq!(line.width(), 60);
        let line = box_mid(60, &title, None, &theme, &g, theme.pink);
        assert_eq!(line.width(), 60);
    }

    #[test]
    fn box_row_pads_and_truncates_to_the_frame() {
        let theme = test_theme();
        let g = Glyphs::unicode();
        let line = box_row(40, &Ln::text("short"), &theme, &g, theme.pink);
        assert_eq!(line.width(), 40);
        assert!(line.plain().starts_with('│'));
        assert!(line.plain().ends_with('│'));
        let line = box_row(40, &Ln::text("x".repeat(100)), &theme, &g, theme.pink);
        assert_eq!(line.width(), 40);
    }

    #[test]
    fn truncation_is_grapheme_and_width_aware() {
        // Wide (2-cell) glyphs are cut at the cell budget without breaking a
        // grapheme; the partial glyph is dropped, never split.
        let mut wide = Ln::text("一二三四五");
        wide.truncate(5);
        assert!(wide.width() <= 5);
        assert_eq!(wide.width(), 4);
        let mut ascii = Ln::text("abcdef");
        ascii.truncate(3);
        assert_eq!(ascii.plain(), "abc");
    }

    #[test]
    fn bar_fill_uses_the_rounded_reference_formula() {
        let theme = test_theme();
        let g = Glyphs::unicode();
        let bar = make_bar(10, 50, theme.green, &theme, &g);
        let plain = bar.plain();
        let full = plain.matches(g.bar_full).count();
        let empty = plain.matches(g.bar_empty).count();
        assert_eq!((full, empty), (5, 5));
        let bar = make_bar(10, 0, theme.green, &theme, &g);
        assert_eq!(bar.plain().matches(g.bar_full).count(), 0);
        let unknown = make_bar(10, -1, theme.green, &theme, &g);
        assert_eq!(unknown.plain().matches(g.bar_full).count(), 0);
    }

    #[test]
    fn kv_row_places_icon_label_and_value() {
        let theme = test_theme();
        let g = Glyphs::unicode();
        let t = sakura_netscope_core::i18n::EN;
        let row = kv(
            "ok",
            &format!("{}:", t.tui_internet),
            "CONNECTED",
            &theme,
            &g,
        );
        let plain = row.plain();
        assert!(plain.starts_with(g.ok));
        assert!(plain.contains("Internet:  "));
        assert!(plain.contains("CONNECTED"));
    }
}
