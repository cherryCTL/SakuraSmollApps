//! v0.9.86→v0.9.87: the UPDATE CENTER — the terminal twin of the GUI's
//! update dialog, drawn as its OWN DEDICATED PAGE («انگار توی تب خودشه
//! جدا»): the map row opens the frame at the top and the card sits
//! CENTERED on the whole page, exactly like every other screen, instead
//! of overlaying the live dashboard.
//!
//! Everything the GUI dialog does is here with the same phase set:
//!
//! * the STARTUP local offer — an older installed copy than this running
//!   build asks its one question (✓ update / ✗ decline) with the patch
//!   list cut live from the changelog BUNDLED INTO the binary (every
//!   version strictly between the installed one and this build — the
//!   same `update_notes_between` cut the GUI popup shows);
//! * the SCHEDULED remote check — the interval check runs quietly and
//!   only a FOUND release claims the popup (`Available`), with the
//!   release's own patch list (the bilingual `- fa:`/`- en:` markers
//!   filtered to the interface language);
//! * the MANUAL check — the About button's Installed face opens the
//!   popup in its `Checking` phase and GitHub's answer becomes the
//!   honest up-to-date note, the found-update view or the failure note;
//! * the Update face — the way back in for whichever subject waits (a
//!   declined local plan or a deferred release) re-opens the offer;
//! * the flight — download progress in bytes over a bar, then the
//!   install phase, then the done note that reports every integration
//!   the run refreshed (or the failure note).
//!
//! The page is modal: while a phase is open every plain key routes to
//! it (Enter = ✓, Esc = ✗, the arrows walk a long patch list), and the
//! busy phases (download, install, the local update run) keep the ✓/✗
//! keys inert exactly like the GUI's disabled buttons.

use super::Outcome;
use crate::app::{AppState, CoreMsg};
use crate::glyphs::Glyphs;
use crate::line::{Ln, box_bottom, box_row, box_top, make_bar};
use crate::term::TuiKey;
use crate::theme::TuiTheme;
use ratatui::style::Style;
use sakura_netscope_core::i18n::texts;
use sakura_netscope_core::services::release_check::RemoteRelease;
use sakura_netscope_core::services::updater::UpdatePlan;

/// The popup's phase, driven by the event loop — the same set the GUI's
/// `UpdateDialogPhase` carries.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum UpdatePopupPhase {
    /// Nothing to show.
    #[default]
    Hidden,
    /// The GitHub check is in flight — the blossom asking "looking for
    /// an update".
    Checking,
    /// The check FOUND a newer release — the clickable "an update is
    /// available" view (the headline IS the accept).
    Available,
    /// An update is on offer: ✓ take it / ✗ decline (the startup popup
    /// for a local plan, or the Update button for either subject).
    Offer,
    /// The local update is running.
    Busy,
    /// The remote update is downloading (byte progress).
    Downloading {
        received: u64,
        total: Option<u64>,
    },
    /// The downloaded update is being installed.
    Installing,
    /// The update ran: the summary note.
    Done(String),
    /// The update failed: the explanation.
    Failed(String),
}

impl UpdatePopupPhase {
    /// Every phase that must not be dismissed mid-flight.
    pub fn busy(&self) -> bool {
        matches!(
            self,
            Self::Busy | Self::Downloading { .. } | Self::Installing
        )
    }

    /// Is any phase showing (the modal gate)?
    pub fn open(&self) -> bool {
        !matches!(self, Self::Hidden)
    }

    /// The compact geometry: the spinner and outcome phases keep the
    /// NARROW card, only the content phases (the offer with its patch
    /// list, the found update) take the wide one — the GUI's own
    /// 380px/640px split.
    pub fn compact(&self) -> bool {
        matches!(
            self,
            Self::Checking
                | Self::Busy
                | Self::Downloading { .. }
                | Self::Installing
                | Self::Done(_)
                | Self::Failed(_)
        )
    }
}

/// The shared update-center state: the popup's phase plus the subjects
/// that wait (a declined local plan, a deferred remote release). The
/// About button's Update face lights while ANY subject waits — the
/// terminal face of the GUI shell's `update_plan`/`remote_release`
/// signals.
#[derive(Clone, Debug, Default)]
pub struct UpdateCenter {
    pub phase: UpdatePopupPhase,
    pub local_plan: Option<UpdatePlan>,
    pub release: Option<RemoteRelease>,
    /// v0.9.97: the PINNED remote plan — computed once, off the event
    /// loop, when a release was parked (the GUI's own
    /// `UpdateSubject::Remote(release, plan)`; the render path used to
    /// re-walk the install destinations on every repaint). The Offer
    /// question's old version and the destination row both read this pin.
    pub remote_plan: Option<UpdatePlan>,
    /// The patch list's scroll window (a long changelog walks with the
    /// arrows, the GUI's own in-list scroll region).
    pub notes_offset: usize,
    /// A check (manual or scheduled) is in flight.
    pub check_busy: bool,
}

impl UpdateCenter {
    /// Any subject waiting for the user's answer (the Update face)?
    pub fn waits(&self) -> bool {
        self.local_plan.is_some() || self.release.is_some()
    }

    /// A check or install run is in flight.
    pub fn busy(&self) -> bool {
        self.check_busy || self.phase.busy() || self.phase == UpdatePopupPhase::Checking
    }
}

/// How many patch-list lines the page shows at once — v0.9.87: the card
/// grew with its own dedicated page (the GUI's own five-line list walks
/// with the arrows; a page of its own carries more).
const NOTES_WINDOW: usize = 8;

/// The patch list for the current subject, cut in the interface
/// language: the LOCAL offer's notes come from the changelog bundled
/// into the binary (every version between the installed one and this
/// build); the REMOTE release's notes are its own body, filtered by the
/// language markers.
fn notes_for(state: &AppState) -> Vec<String> {
    let language = state.language();
    if let Some(plan) = &state.update.local_plan {
        // v0.9.97: the list stays up through the BUSY phase too — the
        // GUI renders Offer|Busy together, the question and patch list
        // never vanish under the spinner.
        if matches!(
            state.update.phase,
            UpdatePopupPhase::Offer | UpdatePopupPhase::Busy
        ) {
            return texts(language).update_notes_between(&plan.old_version, &plan.new_version);
        }
    }
    if let Some(release) = &state.update.release {
        return sakura_netscope_core::services::release_notes::lines_for_language(
            &release.notes,
            language,
        );
    }
    Vec::new()
}

/// The destination line (the local plan's or the remote plan's landing
/// path — the GUI's pinned destination row). v0.9.97: the REMOTE branch
/// reads the PINNED plan — never a fresh disk walk per render.
fn destination_for(state: &AppState) -> Option<String> {
    if let Some(plan) = &state.update.local_plan {
        if matches!(
            state.update.phase,
            UpdatePopupPhase::Offer | UpdatePopupPhase::Busy
        ) {
            return Some(plan.destination().display().to_string());
        }
    }
    state
        .update
        .remote_plan
        .as_ref()
        .map(|plan| plan.destination().display().to_string())
}

/// v0.9.97: the Offer question for whichever subject waits — the LOCAL
/// plan's own prompt, or the REMOTE offer with the PINNED plan's old
/// version (the installed copy being replaced — the GUI's own rule; the
/// pin may lag one tick behind the parked release, so the running build
/// stands in until it lands).
fn offer_question(state: &AppState, t: &sakura_netscope_core::i18n::Texts) -> Option<String> {
    if let Some(plan) = &state.update.local_plan {
        Some(t.update_prompt(&plan.old_version, &plan.new_version))
    } else if let Some(release) = &state.update.release {
        let old = state
            .update
            .remote_plan
            .as_ref()
            .map(|plan| plan.old_version.clone())
            .unwrap_or_else(|| {
                sakura_netscope_core::services::updater::CURRENT_VERSION.to_string()
            });
        Some(t.update_remote_offer(&old, &release.version))
    } else {
        None
    }
}

/// The popup box: title row, the phase's body, the pinned action row
/// (the destination beside the ✓/✗ buttons, outside the scrolling
/// patch list so they can never be pushed off-screen — the GUI's own
/// `update-dialog-foot`).
fn popup_box(state: &AppState, w: usize) -> Vec<Ln> {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let t = texts(state.language());
    let inner = w.saturating_sub(4);
    let mut body: Vec<Ln> = Vec::new();

    let fit = |row: Ln, body: &mut Vec<Ln>| {
        let mut row = row;
        row.fit(inner, None);
        body.push(row);
    };

    match &state.update.phase {
        UpdatePopupPhase::Hidden => return Vec::new(),
        UpdatePopupPhase::Checking => {
            fit(
                Ln::styled(format!("{} {}", g.blossom, t.update_check_looking), theme.bold(theme.cyan)),
                &mut body,
            );
            fit(
                Ln::styled(t.update_check_source.to_string(), Style::new().fg(theme.gray)),
                &mut body,
            );
        }
        UpdatePopupPhase::Available => {
            if let Some(release) = &state.update.release {
                // The clickable headline IS the accept — Enter takes it.
                fit(
                    Ln::styled(
                        format!("[ {} ]", t.update_available_headline),
                        theme.bold(theme.pink),
                    ),
                    &mut body,
                );
                fit(
                    Ln::styled(
                        t.update_available_version(&release.version),
                        Style::new().fg(theme.green),
                    ),
                    &mut body,
                );
                push_notes(state, &mut body, inner, theme, g, t);
                if let Some(size) = release.asset_size {
                    fit(
                        Ln::styled(
                            format!("{} · {:.1} MB", release.asset_name, size as f64 / 1_048_576.0),
                            Style::new().fg(theme.gray),
                        ),
                        &mut body,
                    );
                }
            }
        }
        UpdatePopupPhase::Offer => {
            // v0.9.97: the question extraction is shared with the Busy
            // phase (the GUI keeps the whole offer visible while the run
            // is on — its dialog renders Offer|Busy together).
            let Some(question) = offer_question(state, t) else {
                return Vec::new();
            };
            fit(Ln::styled(question, Style::new()), &mut body);
            let heading = if state.update.local_plan.is_some() {
                t.update_notes_heading
            } else {
                t.update_remote_notes_heading
            };
            fit(Ln::styled(heading.to_string(), theme.bold(theme.pink)), &mut body);
            push_notes(state, &mut body, inner, theme, g, t);
        }
        UpdatePopupPhase::Busy => {
            // v0.9.97: the offer STAYS while the updater runs — the
            // question, the heading and the patch list keep their place
            // and the busy blossom rides BELOW them (the GUI's own
            // Offer|Busy dialog, instead of the old bare "Updating…"
            // line that hid what was being updated).
            if let Some(question) = offer_question(state, t) {
                fit(Ln::styled(question, Style::new()), &mut body);
                let heading = if state.update.local_plan.is_some() {
                    t.update_notes_heading
                } else {
                    t.update_remote_notes_heading
                };
                fit(Ln::styled(heading.to_string(), theme.bold(theme.pink)), &mut body);
                push_notes(state, &mut body, inner, theme, g, t);
            }
            fit(
                Ln::styled(format!("{} {}", g.blossom, t.update_busy), theme.bold(theme.cyan)),
                &mut body,
            );
        }
        UpdatePopupPhase::Downloading { received, total } => {
            fit(
                Ln::styled(
                    format!("{} {}", g.blossom, t.update_download_busy),
                    theme.bold(theme.cyan),
                ),
                &mut body,
            );
            let percent = total
                .map(|total| (100.0 * *received as f64 / total.max(1) as f64).clamp(0.0, 100.0));
            if let Some(percent) = percent {
                let mut bar_row = Ln::new();
                let bar = make_bar(inner.saturating_sub(6), percent as i32, theme.green, theme, g);
                bar_row.push_ln(&bar);
                bar_row.push(" ", Style::new());
                bar_row.push(t.percent(percent), Style::new().fg(theme.green));
                fit(bar_row, &mut body);
            }
            fit(
                Ln::styled(t.update_progress_note(*received, *total), Style::new().fg(theme.gray)),
                &mut body,
            );
        }
        UpdatePopupPhase::Installing => {
            fit(
                Ln::styled(format!("{} {}", g.blossom, t.update_install_busy), theme.bold(theme.cyan)),
                &mut body,
            );
        }
        UpdatePopupPhase::Done(note) => {
            fit(Ln::styled(note.clone(), Style::new().fg(theme.green)), &mut body);
        }
        UpdatePopupPhase::Failed(note) => {
            fit(Ln::styled(note.clone(), Style::new().fg(theme.red)), &mut body);
        }
    }

    // The pinned foot: the destination (its full path rides its own row —
    // the terminal's width never shares it with the buttons) above the
    // phase's ✓/✗ actions.
    if let Some(destination) = destination_for(state) {
        let mut row = Ln::styled(destination, Style::new().fg(theme.gray));
        row.fit(inner, None);
        body.push(row);
    }
    let actions = actions_label(state, theme, g, t);
    let mut actions_row = Ln::new();
    actions_row.push(" ", Style::new());
    actions_row.push_ln(&actions);
    actions_row.fit(inner, None);
    body.push(actions_row);

    let mut title = Ln::new();
    let title_word = if state.update.phase == UpdatePopupPhase::Checking {
        t.update_check_title
    } else {
        t.update_title
    };
    title.push(title_word, theme.bold(theme.pink));
    let mut out = vec![box_top(w, &title, theme, g, theme.pink)];
    for row in &body {
        out.push(box_row(w, row, theme, g, theme.pink));
    }
    out.push(box_bottom(w, g, theme.pink));
    out
}

/// The windowed patch list — `NOTES_WINDOW` lines at a time, the arrows
/// walking a longer list (the GUI's one scroll region). Each note WRAPS
/// at the card's width (a word is never cut in half).
fn push_notes(
    state: &AppState,
    body: &mut Vec<Ln>,
    inner: usize,
    theme: &TuiTheme,
    g: &Glyphs,
    t: &sakura_netscope_core::i18n::Texts,
) {
    let notes = notes_for(state);
    if notes.is_empty() {
        return;
    }
    let offset = state.update.notes_offset.min(notes.len().saturating_sub(1));
    let mut shown = 0usize;
    let mut consumed = 0usize;
    let mut stopped_inside = None;
    'outer: for (index, note) in notes.iter().enumerate().skip(offset) {
        consumed = index + 1 - offset;
        let mut words = note.split_whitespace().peekable();
        let mut line = String::new();
        loop {
            match words.next() {
                Some(word) => {
                    let candidate =
                        if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
                    if candidate.chars().count() + 3 > inner {
                        let mut row = Ln::new();
                        row.push(format!("  {} ", g.dot), Style::new().fg(theme.gray));
                        row.push(line, Style::new());
                        body.push(row);
                        shown += 1;
                        if shown >= NOTES_WINDOW {
                            stopped_inside = Some(index);
                            break 'outer;
                        }
                        line = word.to_string();
                    } else {
                        line = candidate;
                    }
                }
                None => {
                    let mut row = Ln::new();
                    row.push(format!("  {} ", g.dot), Style::new().fg(theme.gray));
                    row.push(line, Style::new());
                    body.push(row);
                    shown += 1;
                    if shown >= NOTES_WINDOW {
                        stopped_inside = Some(index);
                        break 'outer;
                    }
                    break;
                }
            }
        }
    }
    let remaining = if let Some(at) = stopped_inside {
        notes.len().saturating_sub(at)
    } else {
        notes.len().saturating_sub(offset + consumed)
    };
    if remaining > 0 {
        let mut row = Ln::styled(
            t.tui_more_notes.replacen("{}", &t.num(remaining), 1),
            Style::new().fg(theme.gray),
        );
        row.fit(inner, None);
        body.push(row);
    }
}

/// The ✓/✗ action labels the pinned foot carries per phase (the GUI's
/// own disabled-button rules: no way out mid-flight).
fn actions_label(
    state: &AppState,
    theme: &TuiTheme,
    g: &Glyphs,
    t: &sakura_netscope_core::i18n::Texts,
) -> Ln {
    let mut actions = Ln::new();
    match &state.update.phase {
        UpdatePopupPhase::Busy | UpdatePopupPhase::Downloading { .. } | UpdatePopupPhase::Installing => {}
        UpdatePopupPhase::Done(_) | UpdatePopupPhase::Failed(_) => {
            actions.push(
                format!("[ Enter {} {} ]", g.bad, t.update_close),
                theme.bold(theme.pink),
            );
        }
        UpdatePopupPhase::Checking => {
            actions.push(
                format!("[ Esc {} {} ]", g.bad, t.update_decline),
                theme.bold(theme.pink),
            );
        }
        // The headline IS the accept in the Available view; both ways
        // show in the terminal.
        UpdatePopupPhase::Available | UpdatePopupPhase::Offer => {
            actions.push(
                format!("[ Enter {} {} ]", g.ok, t.update_confirm),
                theme.bold(theme.pink),
            );
            actions.push("  ", Style::new());
            actions.push(
                format!("[ Esc {} {} ]", g.bad, t.update_decline),
                Style::new().fg(theme.gray),
            );
        }
        UpdatePopupPhase::Hidden => {}
    }
    actions
}

/// v0.9.87: the update center as its OWN DEDICATED PAGE — the map row
/// opens the frame at the top (no page highlights while the update owns
/// the screen) and the BIGGER card sits centered on the whole page
/// («صفحه ی خودش وسط چین درست کن فقط این پاپ اپ اپدیت رو بده»), exactly
/// like every other screen, instead of overlaying the live dashboard.
/// The card keeps the GUI dialog's two geometries, grown for the page:
/// wide for the content phases (the offer with its patch list), narrow
/// for the spinner and outcome phases.
pub fn render_page(state: &AppState, cols: usize, rows: usize) -> Vec<Ln> {
    let theme: &TuiTheme = &state.theme;
    let g: &Glyphs = &state.glyphs;
    let t = texts(state.language());
    let nav = super::nav_shortcut_rows(cols, theme, g, t, super::Screen::Details);
    let compact = state.update.phase.compact();
    let w = if compact {
        (cols.saturating_sub(2)).min(68).max(30)
    } else {
        (cols.saturating_sub(2)).min(92).max(40)
    };
    let card = popup_box(state, w);
    // The card centers on the page's own body — everything under the map
    // row. A very short terminal clips the card's tail (the card never
    // erases the map row it owes the frame).
    let body_h = rows.saturating_sub(nav.len()).max(1);
    let height = card.len().min(body_h);
    let top = body_h.saturating_sub(height) / 2;
    let padx = cols.saturating_sub(card.iter().map(Ln::width).max().unwrap_or(0)) / 2;
    let mut out = nav;
    for _ in 0..top {
        out.push(Ln::new());
    }
    for row in card.into_iter().take(height) {
        let mut padded = Ln::new();
        padded.gap(padx, None);
        padded.push_ln(&row);
        out.push(padded);
    }
    while out.len() < rows {
        out.push(Ln::new());
    }
    out.truncate(rows);
    out
}

/// The modal key handler — routed FIRST for every plain key while a
/// phase is open (Enter = ✓, Esc = ✗, the arrows walk the patch list).
pub fn handle_key(state: &mut AppState, key: &TuiKey) -> Outcome {
    use UpdatePopupPhase as P;
    let phase = state.update.phase.clone();
    match phase {
        P::Busy | P::Downloading { .. } | P::Installing => Outcome::Redraw,
        P::Checking => match key {
            TuiKey::Esc => {
                state.update.phase = P::Hidden;
                Outcome::Redraw
            }
            _ => Outcome::Redraw,
        },
        P::Available | P::Offer => match key {
            TuiKey::Enter => {
                accept(state);
                Outcome::Redraw
            }
            TuiKey::Esc => {
                state.update.phase = P::Hidden;
                Outcome::Redraw
            }
            TuiKey::Up | TuiKey::Char('k') | TuiKey::Char('K') => {
                state.update.notes_offset = state.update.notes_offset.saturating_sub(1);
                Outcome::Redraw
            }
            TuiKey::Down | TuiKey::Char('j') | TuiKey::Char('J') => {
                let notes = notes_for(state);
                let max = notes.len().saturating_sub(1);
                state.update.notes_offset = (state.update.notes_offset + 1).min(max);
                Outcome::Redraw
            }
            _ => Outcome::Redraw,
        },
        P::Done(_) | P::Failed(_) => match key {
            TuiKey::Enter | TuiKey::Esc => {
                // Closing AFTER a finished run clears the spent subject
                // so the About button returns to its resting face (the
                // GUI's own dismiss rule).
                state.update.phase = P::Hidden;
                state.update.local_plan = None;
                state.update.release = None;
                state.update.notes_offset = 0;
                Outcome::Redraw
            }
            _ => Outcome::Redraw,
        },
        P::Hidden => Outcome::Ignore,
    }
}

/// The one ACCEPT, routed by the subject that waits — a LOCAL plan runs
/// the v0.9.63 flow; a REMOTE release downloads then installs through
/// the same shared updater the GUI dialog drives.
fn accept(state: &mut AppState) {
    if state.update.phase.busy() {
        return;
    }
    if let Some(plan) = state.update.local_plan.clone() {
        state.send(CoreMsg::RunUpdateLocalInstall(plan));
    } else if let Some(release) = state.update.release.clone() {
        state.send(CoreMsg::RunUpdateInstall(Box::new(release)));
    }
}
