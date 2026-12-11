use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::i18n::Texts;
use crate::ui::petals::{
    PetalControl, PetalEmitterState, PetalGeometry, PetalMotionMode, PetalRng, PetalSpan,
    PetalSurface, WaterfallKind, PETAL_GLYPH,
};
use dioxus::prelude::*;

/// The page registry is owned by the shared core (Blueprint §21); the GUI
/// shell re-exports it so every existing `crate::ui::shell::AppPage` path
/// keeps resolving against the single canonical enum.
pub use crate::pages::AppPage;

/// v0.9.38: the window-control glyph — the BLACK FLORETTE (U+273F,
/// "✿"), the icon the titlebar buttons carried before the v0.9.34
/// blossom SVG. A field-report request retired the five-petal SVG
/// ("change the buttons' icon from that messy flower to ✿ — it was
/// the icon of those titlebar buttons before"): the single text glyph
/// rides currentColor through CSS exactly as the petals it replaced,
/// so the red / yellow / green colour tokens paint it unchanged, and
/// it resolves through the system's font fallback (the bundled fonts
/// do not carry the codepoint — the same resolution the TUI's blossom
/// glyph relies on). v0.9.39 brings the hit targets DOWN 25% at the
/// field report's request ("the titlebar buttons themselves are too
/// big — e.g. 25% smaller would be better"): 21px hit targets with
/// an 18px glyph and an 8px gap between the three; the tooltips and
/// the hover/pressed states are untouched.
const WINDOW_CONTROL_GLYPH: &str = "\u{273F}";

/// v0.9.40: the Sidebar's three-layer island composition.
///
/// The floating sidebar island is now THREE independent visual layers,
/// each with one clear responsibility, occupying exactly the same
/// Sidebar area and keeping one consistent rounded geometry — with NO
/// visible horizontal divider: the division is architectural, living
/// only in the component hierarchy and the rendering order:
///
///   1. `SidebarBackgroundLayer` (z 0) — the island surface itself:
///      the theme-aware background fill, the prominent 3px rim, the
///      squircle corners, the outer card shadow and the inset top
///      highlight. Purely decorative — `pointer-events: none`, it can
///      never capture input.
///   2. `SidebarMidgroundLayer` (z 1) — the falling-blossom animation:
///      a clipping surface inset to the rim's inner face whose
///      `overflow: hidden` + rounded `border-radius` keep every
///      blossom, glow and shadow strictly inside the island, while the
///      outer shell keeps NO global clipping (the foreground's
///      tooltips and floating elements never get cut). Its
///      `PetalEmitter` owns the Rust-driven animation (see
///      `ui/petals.rs` and the emitter's doc comment).
///   3. `SidebarForegroundLayer` (z 2) — the actual interface: the
///      window controls' corner dock, the dock-side search launcher,
///      the chrome row, the navigation, the footer brand. Always above
///      the blossoms, which can never obscure text or buttons,
///      interfere with interaction or swallow a pointer event.
///
/// The `.sidebar` element keeps only the island's GEOMETRY (width,
/// floating margins, the collapse/peek slide) — the surface paint
/// moved to the background layer, the content padding to the
/// foreground layer, both inset to the rim, so every existing
/// absolutely-positioned child (the dock at `top: 0 /
/// inset-inline-start: 0`, the launcher at `top: 7px /
/// inset-inline-end: 12px`) and the whole in-flow rhythm keep their
/// exact v0.9.39 coordinates. The collapse slide, the narrow-window
/// cloud overlay and the hover peek carry all three layers together —
/// they ride the one island.
/// v0.9.45: the TRAFFIC-LIGHT control glyphs — the little ink marks the
/// mac-family dots carry. They ride exactly the glyph span the ✿ rides
/// (currentColor through CSS), dark ink over the fixed mac palette; the
/// classic ×/−/+ marks read at the family's own icon scale (11px — see
/// the .style-traffic rules in main.css) while the BUTTON stays the same
/// 21px hit target the sakura buttons use.
const WINDOW_CONTROL_TRAFFIC_CLOSE: &str = "\u{00D7}";
const WINDOW_CONTROL_TRAFFIC_MAXIMISE: &str = "+";
const WINDOW_CONTROL_TRAFFIC_MINIMISE: &str = "\u{2013}";

/// v0.9.51: the CLASSIC control glyphs — the marks the Windows-style
/// caption buttons carry ("classic shows the buttons like the Windows
/// buttons"). The family was the v0.9.50 Aero-only windows skin, now a
/// persisted choice every material repaints. They ride exactly the
/// glyph span the ✿ and the traffic marks ride (currentColor through
/// CSS). v0.9.51 (a field report: "the marks inside the close and
/// minimise buttons are small but the maximise button's is big — make
/// the close and minimise marks bigger so they read"): the × and the –
/// set at 15px.
/// v0.9.53: the maximise MARK is no longer a font glyph — a second
/// field report measured the U+25A1 box "sitting a bit high and a bit
/// big" in the 21px button, and the text glyph's optical placement
/// genuinely wanders WITH THE FONT (DejaVu draws the box below centre,
/// the common baseline-to-cap-height fonts draw it above) — so the
/// classic maximise button now draws its square PURELY IN CSS (the
/// .glyph-mark-square rule in main.css, a bordered ::after box):
/// geometrically centred in every font, and one notch smaller than the
/// retired 12px text glyph read.
const WINDOW_CONTROL_CLASSIC_CLOSE: &str = "\u{00D7}";
const WINDOW_CONTROL_CLASSIC_MINIMISE: &str = "\u{2013}";

#[component]
pub fn Sidebar(
    active: AppPage,
    on_navigate: EventHandler<AppPage>,
    /// v0.9.35: the window controls are back INSIDE the panel — the
    /// `WindowControlsIsland` is the corner dock, flush with the floating
    /// island's top corner at its inline-start edge (see its doc comment
    /// below; v0.9.36: the dock MIRRORS with the interface language —
    /// top-left in English, top-right in Persian; v0.9.38: the glyph
    /// row's button order mirrors with the language too), and the chrome
    /// row below it stays the borderless window's drag handle.
    borderless: bool,
    /// v0.9.45: the persisted window-control skin the dock paints —
    /// "flower" (the sakura ✿, the unchanged default look) or "mac"
    /// (the traffic-light repaint; a field report: "bring back the
    /// setting that changed the titlebar buttons' look — e.g. between
    /// sakura and mac"). Only the paint swaps; the hit targets, gaps,
    /// dock box and order are identical in both skins.
    control_style: String,
    /// v0.9.50: the resolved MATERIAL the dock's plate dressed in (a
    /// field report: "whenever the style changes the window controls
    /// should change with it — three different window controls") —
    /// v0.9.80 RETIRED the prop with the material repaint ladder
    /// (controls never repaint; the plate keys off the root's
    /// data-material alone), so the Sidebar no longer carries it.
    t: Texts,
    /// v0.9.31: hover tracking for the collapse feature — the app shell
    /// learns when the pointer enters/leaves the panel so a collapsed
    /// sidebar can peek open while the pointer is over it and slide away
    /// the moment it leaves. `None` keeps the sidebar hover-inert.
    on_mouse_enter: Option<EventHandler<()>>,
    on_mouse_leave: Option<EventHandler<()>>,
    /// v0.9.36→v0.9.37: the dock-side search launcher — the magnifier
    /// button in the island's top INLINE-END corner, FACING the
    /// window-controls dock across the chrome row (outside it, never
    /// inside it), opens the global finding menu, the same overlay the
    /// Ctrl+F chord opens. The shell owns the overlay's open state, so
    /// the Sidebar forwards the press through this handler.
    on_open_search: EventHandler<()>,
    /// v0.9.40: the falling-blossom control for the midground layer —
    /// the resolved motion mode (the Appearance settings + the OS
    /// preference, resolved in the app shell), the island's on-screen
    /// state (the narrow auto-hide and the wide collapse, both with their
    /// peek/pin reveals, freeze the emitter), the UI scale the geometry
    /// mapping needs, and the theme-derived palette. See
    /// `ui/petals.rs::PetalControl`.
    petals: PetalControl,
) -> Element {
    rsx! {
        aside {
            class: "sidebar",
            onmouseenter: move |_: MouseEvent| {
                if let Some(handler) = &on_mouse_enter {
                    handler.call(());
                }
            },
            onmouseleave: move |_: MouseEvent| {
                if let Some(handler) = &on_mouse_leave {
                    handler.call(());
                }
            },
            // ── v0.9.40: the three layers ─────────────────────────────
            // Layer 1 — Background: the island surface (fill, rim,
            // squircle corners, shadows), decorative and pointer-inert.
            SidebarBackgroundLayer {}
            // Layer 2 — Midground: the falling blossoms, clipped to the
            // island's rounded inner boundary, behind every control.
            SidebarMidgroundLayer { control: petals }
            // Layer 3 — Foreground: the actual interface — the corner
            // dock, the search launcher, the chrome row, the navigation,
            // the footer brand — above the animation at all times.
            SidebarForegroundLayer {
                active: active,
                on_navigate: on_navigate,
                borderless: borderless,
                control_style: control_style,
                t: t,
                on_open_search: on_open_search,
            }
        }
    }
}

/// v0.9.40: Layer 1 — the Sidebar Island's background surface.
///
/// The `.sidebar` element itself keeps only the island's geometry
/// (width, floating margins, the collapse/peek slide); this layer owns
/// everything the island USED to paint directly — the theme-aware
/// `--island` fill, the prominent 3px `--secondary` rim, the squircle
/// corner curves, the outer card shadow and the light inset top
/// highlight (exactly the v0.9.35→v0.9.39 surface, on exactly the same
/// tokens). It is purely decorative: `pointer-events: none` in CSS, so
/// it can never capture pointer input, and the shell keeps resolving
/// its paint through the single core theme resolver — no
/// theme-specific RGB, no second theme engine, the selected Dark/Light
/// appearance and the Normal material mode unchanged.
#[component]
fn SidebarBackgroundLayer() -> Element {
    rsx! {
        div { class: "sidebar-background-layer", aria_hidden: "true" }
    }
}

/// v0.9.40: Layer 2 — the falling-blossom midground.
///
/// A dedicated clipping surface inset to the rim's inner face
/// (`inset: var(--sidebar-rim)`): its `overflow: hidden` plus its rounded
/// `border-radius` — the island's radius token minus its rim, the exact
/// inner curve — keep every blossom, glow and shadow strictly inside
/// the island, so a blossom spawning ABOVE the island (negative local
/// Y, see `petals.rs`) stays completely invisible until its animated
/// position crosses into the visible area, and nothing ever paints
/// outside the floating island or over its rim. The layer itself is
/// `pointer-events: none` — it can never capture mouse or keyboard
/// input. ONLY this layer clips: the outer Sidebar keeps no global
/// clipping, so the foreground's tooltips and any floating interactive
/// element never get cut. Inside it, the `PetalEmitter` renders
/// the live blossom instances behind all foreground content (z 1 under
/// the foreground's z 2).
#[component]
fn SidebarMidgroundLayer(control: PetalControl) -> Element {
    rsx! {
        div {
            class: "sidebar-midground-layer",
            aria_hidden: "true",
            PetalEmitter { control: control }
        }
    }
}

/// v0.9.46: the CONTENT panel's own midground — the same falling-blossom
/// layer the Sidebar island rides (the same `PetalEmitter`, the same
/// geometry model), spread across the whole content box behind the page
/// stack. It is a pure clipping surface exactly like the sidebar's:
/// `overflow: hidden`, `pointer-events: none`, no radius (the content box
/// runs edge to edge — there is no island rim to inset against), painting
/// strictly BEHIND the content foreground (z 1 under the page viewport's
/// z 2) so every page island, row and control stays fully readable and
/// clickable above it; the blossoms show through the gaps between the
/// page's islands, exactly the reading the sidebar's own three-layer
/// composition gives its navigation.
#[component]
pub fn ContentMidgroundLayer(control: PetalControl) -> Element {
    rsx! {
        div {
            class: "content-midground-layer",
            aria_hidden: "true",
            PetalEmitter { control: control }
        }
    }
}

/// v0.9.40: the falling-blossom emitter — the ONE Rust-owned animation
/// loop a blossom surface runs (never one worker per blossom). v0.9.46:
/// the same component serves BOTH surfaces — the Sidebar island's
/// midground and the content panel's midground; the control's
/// `surface` field picks the geometry mapping.
///
/// Ownership split (the approved Sakura Theme Lab prototype reproduced
/// as results, never as its browser implementation): `ui/petals.rs`
/// owns every random value, every trajectory, the spawn scheduling,
/// the geometry model, the lifecycle and the removal (`advance` is a
/// pure, renderer-free, fully tested mutation step); this component
/// owns only the Dioxus integration —
///
///   · ONE bounded tick loop (a `use_future` sleeping ~120 ms — v0.9.53:
///     the loop no longer advances any per-frame render state, it only
///     schedules spawns, culls expiries and watches the control, so the
///     old ~33 ms cadence is gone with the per-tick DOM flush): never one
///     thread or task per blossom, never an unbounded event loop, never a
///     permanent high-frequency loop over an empty island. Each tick
///     polls the tao window's REAL measurements (`inner_size` /
///     `scale_factor` — pure Rust, no DOM, no `document::eval`, no resize
///     observers) and derives the midground geometry from the same layout
///     rules the shell rides (see `PetalGeometry::from_window` /
///     `PetalGeometry::for_content`);
///   · a NON-reactive control mailbox (`Arc<Mutex<PetalControl>>`):
///     the render body copies the freshest control in, the loop reads
///     it back out — deliberately NOT a signal read inside the future,
///     so prop changes (an Appearance switch, a hover peek, a resize)
///     never RESTART the loop and wipe the flying population; they
///     wake, freeze, re-profile or re-tint the live emitter instead.
///     The loop reads no Dioxus signal at all, so it runs exactly once
///     for the component's lifetime and is dropped with it (unmounting
///     the layer cleans the emitter up for free);
///   · the pause rules: a hidden or minimised window, an island that
///     slid off screen (the wide collapse, the narrow auto-hide — the
///     peek/pin reveals bring it back) FREEZES the emitter clock — the
///     blossom ages stop advancing AND the CSS flights themselves
///     pause (`animation-play-state` through the `--petal-play-state`
///     custom property on the flock wrapper), so the panel resumes
///     mid-flight instead of cutting; the `Off` mode parks the emitter
///     outright and clears every instance; v0.9.46's OFF-SCREEN CLEANUP
///     stays: once a surface has been hidden past its slide (a 600 ms
///     grace, comfortably past the .34s curve) the rendered spans are
///     CLEARED too — nothing keeps composited layers or repaints for an
///     island nobody can see (the field report's "when the sidebar
///     isn't shown, don't render the blossom animation — it may help
///     performance"). The flying POPULATION survives hidden exactly as
///     before (the ages freeze), so the reveal still resumes mid-flight;
///   · v0.9.53: the CSS-DRIVEN FLIGHT — the loop writes the span list
///     ONLY when the population actually changes (a spawn, a cull, a
///     clear, or the re-emission after the off-screen cleanup rewrites
///     it with every live blossom's CURRENT age baked as the negative
///     `--age` delay, so each one resumes exactly where it stopped).
///     The blossoms themselves fly in the shared CSS keyframes
///     (`petal-fall` + `petal-spin` in main.css, reading the eleven
///     baked waypoints as custom properties) on the compositor — the
///     retired v0.9.51 half-rhythm DOM flush, its per-tick inline-style
///     websocket batches and the v0.9.46 physics feed (the window
///     position poll) are all gone: zero per-frame writes, the
///     field report's 5–10 fps crawl with them.
#[component]
fn PetalEmitter(control: PetalControl) -> Element {
    let population = use_signal(Vec::<PetalSpan>::new);
    // The CSS flight clock's play state — one class write per pause or
    // resume, never per tick.
    let paused = use_signal(|| false);
    let desktop = dioxus::desktop::use_window();
    // The control mailbox — created once, never re-set, so no signal
    // dependency ever forms around it (the future captures the Arc).
    let control_mailbox = use_signal(|| Arc::new(Mutex::new(PetalControl::default())));
    {
        let mailbox = control_mailbox.read().clone();
        let mut slot = mailbox.lock().expect("the petal control mailbox is poisoned");
        if *slot != control {
            *slot = control.clone();
        }
    }
    let mailbox_for_loop = control_mailbox.read().clone();
    let desktop_for_loop = desktop.clone();
    let population_sink = population;
    let paused_sink = paused;
    // v0.9.40: use_future keeps a RESTARTABLE (FnMut) constructor, so each
    // run CLONES its captures into the future it returns instead of moving
    // them out of the closure; the loop below reads no Dioxus signal at all,
    // so it runs exactly once for the component's lifetime in practice (a
    // restart only ever happens on a remount — where a fresh emitter state
    // is exactly what the caller wants).
    use_future(move || {
        let mailbox = mailbox_for_loop.clone();
        let desktop = desktop_for_loop.clone();
        let mut population_sink = population_sink;
        let mut paused_sink = paused_sink;
        async move {
            let mut rng = PetalRng::from_entropy();
            let mut state = PetalEmitterState::new();
            let mut last_real = Instant::now();
            let mut rendered_any = false;
            // v0.9.46: when the surface went hidden (for the off-screen
            // span cleanup).
            let mut hidden_since: Option<Instant> = None;
            // v0.9.53: the render side mirrors the emitter's mode so a
            // control change that clears the population (an Off switch, a
            // profile switch) is caught even when the change-report below
            // races the pause path.
            let mut rendered_mode = PetalMotionMode::Normal;
            // v0.9.54: the same mirror for the animation family — a kind
            // switch clears the population through set_kind, and the
            // rendered span list follows on the next running tick even
            // when the switch landed mid-pause.
            let mut rendered_kind = WaterfallKind::Flower;
            // The last tick's running state — the wake only tightens for
            // a surface that was actually animating.
            let mut was_running = false;
            // v0.9.106: the span-list writes COALESCE on this window —
            // while the heavy weather flies, spawns and culls flip the
            // membership dozens of times a second and every flip used to
            // be its own signal write (a full Vec clone plus a component
            // re-render plus a keyed diff each). The flips now batch:
            // at most ONE write per window, with the pending flag
            // carrying the batch across ticks. Control switches, resumes
            // and clears keep their own immediate paths (the window only
            // ever defers ordinary spawn/cull flips, and a deferred
            // insert simply appears ≤100 ms late — under every member's
            // own 100–200 ms entry fade, never perceptible).
            const SPAN_WRITE_WINDOW: Duration = Duration::from_millis(100);
            let mut span_write_pending = false;
            let mut last_span_write: Option<Instant> = None;
            loop {
                // The bounded cadence (v0.9.53): the loop only schedules
                // spawns, culls expiries and watches the control/window
                // state — the flight itself runs in CSS — so a lazy
                // ~120ms wake covers the bookkeeping while the sky is
                // empty. WHILE blossoms fly the wake tightens to ~16ms
                // and every tick asks the WINDOW for a redraw: the
                // desktop webview only paints when the tao event loop
                // pumps, and an idle loop parks in Wait — measured in
                // this very sandbox, the compositor-ready CSS flight
                // rendered at a ~4 Hz crawl until the loop was kept
                // awake (the field report's "5–10 fps" waterfall).
                // The heartbeat costs no IPC and no DOM writes — it
                // only wakes the painter, and it never runs while no
                // blossom is alive or while the surface is paused.
                // v0.9.53: the render heartbeat — while blossoms fly OR the
                // garden stands (v0.9.68), ask the window to paint every
                // wake (~60/s). No IPC, no DOM writes: the CSS animations
                // ride WebKit's own clock and this only keeps the webview
                // pumping at the display rate instead of the idle-event
                // crawl. v0.9.100: the SNOWBANK counts too — a standing
                // bank is exactly as animation-worthy as a flying blossom.
                let animating =
                    !state.petals.is_empty() || !state.garden.is_empty() || state.snowbank.is_some();
                let flying = was_running && animating;
                let wait = if flying {
                    Duration::from_millis(16)
                } else {
                    Duration::from_millis(120)
                };
                tokio::time::sleep(wait).await;

                // The current control snapshot — through the mailbox, never
                // a reactive read, so prop changes never restart this loop.
                // v0.9.106: the tick BORROWS the snapshot instead of
                // cloning it — the old per-tick clone re-allocated the
                // palette's 22 colour strings ~120×/s while the weather
                // flew (two surfaces), pure churn for a value that only
                // ever changes on a real control switch. The guard is
                // taken after the sleep and dropped before the next
                // iteration begins, so it never rides an await point.
                let control_guard = mailbox
                    .lock()
                    .expect("the petal control mailbox is poisoned");
                let control = &*control_guard;

                // The window's real measurements feed the geometry model
                // (the tao window's client area over its scale factor —
                // pure Rust side measurement, no DOM scripting). v0.9.41:
                // a geometry change (a resize, the UI scale) NEVER wipes
                // the flying population — every blossom aloft already
                // knows its whole trajectory (it was fully generated at
                // spawn), so it keeps flying through the resize and ages
                // out at its own destination; the fresh measurements
                // apply to the NEXT spawns only, so the stream simply
                // re-converges on the new island size at the schedule's
                // own pace. v0.9.46: the surface picks the mapping — the
                // Sidebar island's one width and float-gap insets, or the
                // content box beside the (possibly hidden) sidebar.
                let window = desktop.window.inner_size();
                let factor = desktop.window.scale_factor();
                let viewport_ok = window.width > 0 && window.height > 0 && factor > 0.05;
                if viewport_ok {
                    let viewport_w = window.width as f32 / factor as f32;
                    let viewport_h = window.height as f32 / factor as f32;
                    let geometry = match control.surface {
                        PetalSurface::Sidebar => PetalGeometry::from_window(
                            viewport_w,
                            viewport_h,
                            control.ui_scale,
                        ),
                        PetalSurface::Content => PetalGeometry::for_content(
                            viewport_w,
                            viewport_h,
                            control.ui_scale,
                            control.sidebar_in_flow,
                        ),
                    };
                    state.set_geometry(geometry);
                }

                // The mode follows the control: Off parks the emitter and
                // clears every instance; a Normal/Reduced switch clears so
                // the new cadence starts clean.
                state.set_mode(control.mode);
                // v0.9.54: the animation family follows the control the
                // same way — a family switch clears the flying population
                // so the new family's stream starts clean (a bubble
                // mid-rise is not a falling blossom), and setting the same
                // family again is a no-op.
                state.set_kind(control.kind);
                // v0.9.68: the surface follows the control too — the
                // garden count is the surface's own (2 sidebar / 3
                // content). Stable for a component's lifetime in practice.
                state.set_surface(control.surface);

                // Hidden/minimised window, an island that slid off screen,
                // an Off mode or a too-small island: PAUSE — the emitter
                // clock stands still (the ages never advance) AND the CSS
                // flights freeze (the play-state var), so a returning panel
                // resumes mid-flight instead of cutting.
                let window_awake = viewport_ok
                    && desktop.window.is_visible()
                    && !desktop.window.is_minimized();
                let running = control.shown
                    && window_awake
                    && control.mode != PetalMotionMode::Off
                    && state
                        .geometry
                        .map(|geometry| geometry.is_meaningful())
                        .unwrap_or(false);
                let now = Instant::now();
                if !running {
                    last_real = now;
                    was_running = false;
                    // v0.9.106: the pause path writes its clears directly
                    // (below) — any pending coalesced batch is spent with
                    // them, never carried into the resume.
                    span_write_pending = false;
                    if !*paused_sink.read() {
                        paused_sink.set(true);
                    }
                    if control.mode == PetalMotionMode::Off && rendered_any {
                        population_sink.set(Vec::new());
                        rendered_any = false;
                        rendered_mode = PetalMotionMode::Off;
                    }
                    // v0.9.46: the OFF-SCREEN CLEANUP — the slide-out
                    // (.34s) still carries the frozen blossoms with the
                    // island, but once the surface has been hidden past a
                    // 600ms grace the rendered spans clear too: an
                    // invisible island keeps no composited layers, no
                    // repaint surface, no DOM nodes (the flying
                    // population itself survives hidden, so the reveal
                    // still resumes mid-flight exactly as before).
                    if hidden_since.is_none() {
                        hidden_since = Some(now);
                    } else if rendered_any
                        && now.duration_since(hidden_since.unwrap()) > Duration::from_millis(600)
                    {
                        population_sink.set(Vec::new());
                        rendered_any = false;
                    }
                    continue;
                }
                hidden_since = None;
                if *paused_sink.read() {
                    paused_sink.set(false);
                }
                was_running = true;
                // v0.9.102: the WEATHER REVEAL RESTART — a surface coming
                // back from the off-screen span clear (`rendered_any` fell
                // when the spans were wiped) must never re-emit its rain or
                // snow MID-FLIGHT: a droplet or flake re-entering the DOM
                // at its frozen age pops in mid-surface at near-peak
                // opacity — the report's «الان یهویی از وسط صفحه هم
                // اسپاون میشن». The weather flight restarts from the top
                // instead (the blossoms keep their resume contract, and a
                // brief hide that KEPT its spans simply resumes them —
                // nothing is cleared here while the spans still stand).
                if !rendered_any {
                    state.restart_weather_flights();
                }
                let dt = now - last_real;
                last_real = now;
                // v0.9.53: the RENDER HEARTBEAT — while blossoms fly OR the
                // garden stands (v0.9.68), ask the window to paint every
                // wake (~60/s). No IPC, no DOM writes: the CSS animations
                // ride WebKit's own clock and this only keeps the webview
                // pumping at the display rate instead of the idle-event
                // crawl. v0.9.100: the snowbank counts too.
                if !state.petals.is_empty()
                    || !state.garden.is_empty()
                    || state.snowbank.is_some()
                {
                    desktop.window.request_redraw();
                }
                // v0.9.53: one tick, one membership report — the span list
                // is written ONLY when the rendered population actually
                // changed (never per tick; the flight animates in CSS).
                // A control change that wiped the population mid-pause is
                // caught here too (rendered_mode falls out of step), and a
                // surface returning from the off-screen clear re-emits its
                // mid-flight flock with every span rebaked at its frozen
                // age (the negative --age delay resumes exactly where
                // each flight stood). v0.9.100: the snowbank's own
                // plant/melt reports through the same `changed` — one
                // span list write per event, never per frame. v0.9.106:
                // the ordinary spawn/cull flips COALESCE on
                // SPAN_WRITE_WINDOW (at most one signal write per window
                // — the heavy rain's dozens of membership flips a second
                // become ~10 re-renders); a flip inside the window parks
                // itself in `span_write_pending` and flushes with the
                // next tick whose window has opened, so a new member
                // simply enters ≤100 ms late (under its own 100–200 ms
                // entry fade) and a culled one leaves ≤100 ms after its
                // already-invisible end state.
                let resume_emit = !rendered_any
                    && (!state.petals.is_empty()
                        || !state.garden.is_empty()
                        || state.snowbank.is_some());
                // v0.9.100: the SHARED SKY rides the tick inside
                // `advance` itself (the retired v0.9.97 hour curve took
                // the clock read with it — the mood owns the weather).
                let changed = state.advance(dt, &mut rng, &control.palette);
                let mode_turned = rendered_mode != control.mode;
                // v0.9.54: a family switch (or the paused-switch catch)
                // rewrites the span list under the new look exactly like
                // a mode change does.
                let kind_turned = rendered_kind != control.kind;
                let wants_write = changed || mode_turned || kind_turned || resume_emit;
                let window_open = last_span_write.is_none()
                    || now.duration_since(last_span_write.unwrap()) >= SPAN_WRITE_WINDOW;
                if wants_write && !window_open {
                    // A membership flip landed inside the window — batch it
                    // into the next flush instead of writing now.
                    span_write_pending = true;
                } else if (wants_write || span_write_pending) && window_open {
                    if resume_emit {
                        state.rebake_spans(&control.palette);
                    }
                    rendered_mode = control.mode;
                    rendered_kind = control.kind;
                    let spans: Vec<PetalSpan> = state.span_list().to_vec();
                    if !spans.is_empty() {
                        population_sink.set(spans);
                        rendered_any = true;
                    } else if rendered_any {
                        population_sink.set(Vec::new());
                        rendered_any = false;
                    }
                    span_write_pending = false;
                    last_span_write = Some(now);
                }
            }
        }
    });
    // v0.9.106: the render side iterates the signal's read guard
    // DIRECTLY — the retired `population.read().clone()` rebuilt the
    // whole span list (every member's ~500-byte css string included)
    // on EVERY component render, ~50×/s under the heavy rain, pure
    // allocation churn for a list the diff only ever reads.
    let flock_class = {
        let mut flock_class = String::from("petal-flock");
        if !population.read().is_empty() {
            flock_class.push_str(" flying");
        }
        if *paused.read() {
            flock_class.push_str(" petals-paused");
        }
        flock_class
    };
    rsx! {
        div { class: "{flock_class}",
            for span in population.read().iter() {
                span {
                    key: "{span.id}",
                    // v0.9.68: the garden's strands ride their own
                    // bottom-anchored anchor class — never the
                    // petal-fall waypoint flight (the strand never
                    // moves and never expires).
                    class: if span.perennial {
                        "seaweed-perennial"
                    } else if span.snowbank {
                        // v0.9.100: the snowstorm's own settled ground —
                        // a bottom-anchored bank, never the waypoint
                        // flight.
                        "snowbank"
                    } else if span.lightning {
                        // v0.9.97: the lightning flash's own anchor — a
                        // full-surface overlay, never the waypoint flight.
                        "petal-lightning"
                    } else {
                        "sidebar-petal"
                    },
                    style: "{span.css}",
                    PetalBody { kind: span.kind, meteor: span.meteor, fish: span.fish, seaweed: span.perennial, lightning: span.lightning, snowbank: span.snowbank }
                }
            }
        }
    }
}

/// v0.9.54: the member's own BODY — the look each animation family paints
/// between the shared flight (petal-fall positions the outer anchor,
/// petal-spin rotates + scales this inner body). The Flower family keeps
/// the ✿ glyph ink; the Ocean family paints the glossy translucent core
/// — or, when the v0.9.62 fish flag is set, the swimming fish silhouette
/// (the CSS body + tail + eye, head along the travel through the baked
/// constant rotation) — or, when the v0.9.68 seaweed flag is set, the
/// PERENNIAL garden blade (the CSS strand + its side-blade tuft, theme
/// tinted, swaying around its base forever through the
/// `petal-sway-perennial` keyframes while the outer `.seaweed-perennial`
/// anchor holds it on the seabed at its own x); the Blink family
/// paints the bright star dot or — when the meteor flag is set — the
/// streak body whose baked constant rotation points its tail exactly
/// opposite the travel; the Rain family (v0.9.97) paints the thin
/// streaking droplet — or, when the lightning flag is set, the jagged
/// bolt at the baked --lx; the Snow family (v0.9.97) paints the soft
/// round flake. v0.9.100: both weathers LAND now — the droplet renders
/// with its own SPLASH ring (`.petal-splash`, the expanding ripple the
/// impact window plays) and the flake with its own SETTLE bloom
/// (`.petal-settle`), both keyed off the same `--idelay/--idur` the
/// flight bakes; and the snowbank (the storm's settled ground, the
/// `snowbank` flag) paints nothing at all — the bank's own anchor
/// rules carry the whole look. Adding a family? See THE RECIPE on
/// `WaterfallKind`.
#[component]
fn PetalBody(
    kind: WaterfallKind,
    meteor: bool,
    fish: bool,
    seaweed: bool,
    lightning: bool,
    snowbank: bool,
) -> Element {
    let _ = snowbank; // the bank's own anchor rules carry the whole look; the body DOM is empty
    match kind {
        WaterfallKind::Flower => rsx! { span { class: "sidebar-petal-glyph", "{PETAL_GLYPH}" } },
        WaterfallKind::Ocean => {
            if seaweed {
                rsx! { span { class: "sidebar-petal-seaweed" } }
            } else if fish {
                rsx! { span { class: "sidebar-petal-fish" } }
            } else {
                rsx! { span { class: "sidebar-petal-bubble" } }
            }
        }
        WaterfallKind::Blink => {
            if meteor {
                rsx! { span { class: "sidebar-petal-meteor" } }
            } else {
                rsx! { span { class: "sidebar-petal-star" } }
            }
        }
        // v0.9.100: the droplet carries its own impact — the splash
        // ring rides after the streak, both keyed off the same
        // --idelay/--idur window the flight bakes (the bolt keeps its
        // lone jagged self; a flash never lands).
        WaterfallKind::Rain => {
            if lightning {
                rsx! { span { class: "sidebar-petal-bolt" } }
            } else {
                rsx! {
                    span { class: "sidebar-petal-rain" }
                    span { class: "petal-splash" }
                }
            }
        }
        // v0.9.100: the flake carries its own impact — the soft settle
        // bloom rides after the dot.
        WaterfallKind::Snow => rsx! {
            span { class: "sidebar-petal-snow" }
            span { class: "petal-settle" }
        },
    }
}

/// v0.9.40: Layer 3 — the Sidebar's foreground: the actual interface.
///
/// Everything the v0.9.39 Sidebar carried in-flow moves here untouched —
/// the window controls' corner dock and the dock-side search launcher
/// (both absolutely positioned against this layer's padding box, which
/// sits exactly where the old island's padding box sat, so their
/// coordinates are pixel-identical), the borderless chrome row, the
/// two navigation groups at their original v0.9.33 rhythm, and the
/// footer brand. The layer always paints ABOVE the midground's
/// falling blossoms (z 2 over z 1): the blossoms drift behind every
/// text, navigation item, control and button, never obscuring or
/// intercepting anything.
#[component]
fn SidebarForegroundLayer(
    active: AppPage,
    on_navigate: EventHandler<AppPage>,
    borderless: bool,
    /// v0.9.45: the persisted window-control skin the corner dock
    /// paints ("flower" or "mac") — forwarded to the
    /// `WindowControlsIsland` below.
    control_style: String,
    t: Texts,
    /// v0.9.36→v0.9.37: the dock-side search launcher's handler — the
    /// magnifier opens the global finding menu with a clean query.
    on_open_search: EventHandler<()>,
) -> Element {
    // v0.9.107: the `mut` serves the Linux-only Mirrors insert below — the
    // Windows build gets an explicit allow so the cross compile stays
    // warning-clean.
    #[cfg_attr(not(target_os = "linux"), allow(unused_mut))]
    let mut monitor_pages = vec![
        AppPage::Dashboard,
        AppPage::Configs,
        AppPage::SpeedTest,
        AppPage::TrafficWatch,
        AppPage::SshControl,
    ];
    #[cfg(target_os = "linux")]
    monitor_pages.insert(1, AppPage::Mirrors);
    let info_pages = [AppPage::Settings, AppPage::About];
    // v0.9.33: the navigation keeps its ORIGINAL v0.9.31 rhythm — both
    // groups cluster at the top of the panel with the uniform 4px item
    // gap (see .sidebar-nav in main.css). The v0.9.32 proportional
    // spreading (space-evenly + flex-grow shares) is reverted: the field
    // report wants the items at their previous size and place, not
    // stretched down the whole panel.
    let drag_desktop = dioxus::desktop::use_window();
    rsx! {
        div {
            class: "sidebar-foreground-layer",
            // v0.9.35: the window controls' corner dock — the ✿ glyph
            // buttons ride the panel again, tucked against the INNER
            // face of the floating island's top corner at its
            // inline-start edge (an absolutely positioned layer, so the
            // in-flow structure below never shifts). v0.9.36: the dock
            // MIRRORS with the interface language through logical CSS
            // properties — the island's top-LEFT corner in English, its
            // top-RIGHT corner in Persian (the window-side corner in
            // both), like every other sidebar element. v0.9.37: back
            // INSIDE the island's rim (the rim wraps the dock's flush
            // edges — the dock reads carved INTO the island, connected
            // to its rim). v0.9.38: the corner curve comes down to the
            // island's 18px radius token, the two interior walls carry
            // the rim's own 3px lighter rim (the dock reads fully rimmed
            // — part of the island), and the glyph row's order mirrors
            // with the interface direction. Because the dock is INSIDE
            // the sidebar, the collapse and the peek carry it with the
            // island, and the hover lane is full-height in both
            // directions (the mirrored dock sits on the lane's OPPOSITE
            // side in RTL). NO brand text in the panel's top row (the
            // product name lives in the sidebar footer only).
            //
            // v0.9.37: the dock-side search launcher — a 28px magnifier
            // button in the island's top INLINE-END corner, FACING the
            // dock across the chrome row (outside its walls, never
            // inside: a field-report request). It opens the global
            // finding menu through the on_open_search handler; its own
            // styling (.window-dock-search in main.css) keeps the
            // seam-toggle chrome language.
            if borderless {
                WindowControlsIsland { t, control_style: control_style.clone() }
            }
            if borderless {
                button {
                    class: "window-dock-search",
                    r#type: "button",
                    "data-tip": t.tooltip_search,
                    aria_label: t.tooltip_search,
                    onclick: move |_| on_open_search.call(()),
                    SearchLens {}
                }
            }
            // v0.9.31→v0.9.35: the chrome row — the borderless window's
            // grab strip, running along the panel's top past the dock's
            // inline-end wall (v0.9.37: and under the search launcher
            // facing it at the far corner). Its constant height keeps the
            // navigation below from ever shifting.
            div {
                class: "sidebar-chrome-row",
                onmousedown: move |_| {
                    if borderless {
                        let _ = drag_desktop.window.drag_window();
                    }
                },
            }
            nav { class: "sidebar-nav", aria_label: "Application pages",
                for page in monitor_pages {
                    button {
                        class: if active == page { "nav-item active" } else { "nav-item" },
                        aria_current: if active == page { "page" } else { "false" },
                        onclick: move |_| on_navigate.call(page),
                        span { class: "nav-glyph", "{page.glyph()}" }
                        span { class: "nav-label", "{page.label(&t)}" }
                    }
                }
            }
            nav { class: "sidebar-nav", aria_label: "Settings and information",
                for page in info_pages {
                    button {
                        class: if active == page { "nav-item active" } else { "nav-item" },
                        aria_current: if active == page { "page" } else { "false" },
                        onclick: move |_| on_navigate.call(page),
                        span { class: "nav-glyph", "{page.glyph()}" }
                        span { class: "nav-label", "{page.label(&t)}" }
                    }
                }
            }
            // v0.9.3: the sidebar footer keeps the product NAME only — the
            // brand artwork lives on the About page's brand block (v0.9.12:
            // the ONE app icon, assets/icon.png, in every appearance).
            div { class: "sidebar-footer-brand",
                div { class: "brand-identity",
                    strong { "{t.brand_name}" }
                }
            }
        }
    }
}

/// v0.9.35→v0.9.39: the window controls dock — the three ✿ glyph
/// buttons' home, a small attached island / recessed corner compartment
/// carved into the FLOATING SIDEBAR ISLAND's top corner at its
/// inline-start edge.
///
/// The buttons themselves (red close, green maximise, yellow
/// minimise — v0.9.39: the minimise and maximise glyphs TRADED
/// PLACES at the field report's request, so the row reads red,
/// green, yellow left-to-right in English) keep the approved design
/// except for their ICON, their ORDER and their SIZE — v0.9.38 retired
/// the v0.9.34 five-petal blossom SVG for the ✿ text glyph (the icon
/// the buttons carried before v0.9.34 — a field-report request) and
/// retired the row's direction:ltr pin, so the physical order MIRRORS
/// with the interface direction (red, green, yellow left-to-right in
/// English; yellow, green, red in Persian, red at the window-side end
/// in both); v0.9.39 brings the hit targets down 25% — 21px squares
/// with an 18px glyph and an 8px gap (the dock's box follows at
/// 104×38). The component is the first child of the
/// Sidebar (mounted in `Sidebar` above), no longer a plate floating at
/// the window's content-side corner. Its geometry (see
/// .window-controls-island in main.css):
///
///   1. tucked against the INNER face of the island's top and
///      inline-start edges — v0.9.36: the dock MIRRORS with the interface
///      language through the logical `inset-inline-start` property (the
///      island's top-LEFT corner in English, its top-RIGHT corner in
///      Persian — the window-side corner in both directions); v0.9.37
///      field report: the dock is back INSIDE the 3px rim (top: 0 /
///      inset-inline-start: 0 — the v0.9.36 −rim offset parked it OVER the
///      rim and it read as a square slab pasted on the island), so the
///      rim itself wraps the dock's two flush edges — the dock is
///      connected to the island's rim — and its outer corner curve
///      (the island's own radius token, 18px since the v0.9.38 field
///      report asked for rounder-LESS corners) rides the rim's inner
///      curve so the two merge exactly;
///   2. a straight vertical INLINE-END wall and a straight horizontal
///      BOTTOM wall, each carrying the island rim's OWN 3px
///      lighter-secondary rim (v0.9.38: the retired subtle 1px
///      window-chrome divider read as NO border drawn at all, so the
///      dock did not read part of the island) — and NO borders along
///      the top or inline-start edges (the island's rim is the
///      boundary there);
///   3. ONE smooth rounded corner where the two walls meet (tangent to
///      both, squircle where `corner-shape` is supported) — bottom-right
///      in LTR, mirrored to bottom-left in RTL, where a [dir="rtl"]
///      radius rule carries the flipped physical geometry;
///   4. its own THEMED surface (v0.9.36: the selected token — exactly the
///      surface the ACTIVE navigation item wears; a field-report fix, the
///      retired input token read as theme-inert) with a restrained inset
///      shade — integrated with the island, never a separate floating
///      window.
///
/// The dock keeps the plate's old affordances: it doubles as a window
/// drag handle, the button row stops the pointer so clicks stay clicks,
/// and the tooltips ride the buttons' data-tip as before.
#[component]
pub fn WindowControlsIsland(t: Texts, control_style: String) -> Element {
    let desktop = dioxus::desktop::use_window();
    let drag = desktop.clone();
    let minimise = desktop.clone();
    let maximise = desktop.clone();
    let close = desktop;
    let mut maximized = use_signal(|| maximise.window.is_maximized());
    // v0.9.51: the SETTING picks the FAMILY (a field report: "in control
    // style we should have three modes — normal / classic / traffic
    // light"). v0.9.80: the family owns the buttons' WHOLE look now —
    // the material repaints that rode it (the v0.9.50/v0.9.51
    // every-family × every-material ladder) retired with the report:
    // «الان تغیر متریال باعث تغیر چندتا تنظیمات دیگه میشه … با عوض
    // کردن متریال به aero میاد استایل دکمه هارو هم عوض میکنه — اینو
    // عوضش کن»; the dock's plate (.window-controls-island) keeps
    // dressing with the material as the surface it is, keyed off the
    // root's data-material — the BUTTONS never do. The 21px hit
    // targets, the 8px gap, the dock box and the row's order are
    // identical in every family and every material.
    let effective_style = match control_style.as_str() {
        "classic" => "classic",
        "traffic" => "traffic",
        _ => "normal",
    };
    let (close_glyph, maximise_glyph, minimise_glyph) = match effective_style {
        "classic" => (
            WINDOW_CONTROL_CLASSIC_CLOSE,
            // v0.9.53: the maximise mark rides the CSS square below, no
            // text glyph any more — the placeholder keeps the tuple's
            // shape for the other two families.
            "",
            WINDOW_CONTROL_CLASSIC_MINIMISE,
        ),
        "traffic" => (
            WINDOW_CONTROL_TRAFFIC_CLOSE,
            WINDOW_CONTROL_TRAFFIC_MAXIMISE,
            WINDOW_CONTROL_TRAFFIC_MINIMISE,
        ),
        _ => (
            WINDOW_CONTROL_GLYPH,
            WINDOW_CONTROL_GLYPH,
            WINDOW_CONTROL_GLYPH,
        ),
    };
    let row_class = format!("window-controls-row style-{effective_style}");
    // v0.9.53: only the classic family's maximise button draws its mark
    // in CSS (the font-independent centred square) — see
    // .glyph-mark-square in main.css.
    let maximise_mark_is_square = effective_style == "classic";

    rsx! {
        div {
            class: "window-controls-island",
            role: "group",
            aria_label: "Window controls",
            onmousedown: move |_| {
                let _ = drag.window.drag_window();
            },
            // The three ✿ florette glyphs — the row follows the
            // INTERFACE DIRECTION now (v0.9.38: the direction:ltr pin
            // is retired, a field-report request — the buttons' order
            // must REVERSE when the language is Persian; v0.9.39: the
            // minimise and maximise glyphs traded places, a
            // field-report request): red, green, yellow left-to-right
            // in English, mirrored yellow, green, red in Persian, with
            // red riding the window-side end in both directions and one
            // 8px gap between the 21px glyph buttons. v0.9.45: with the
            // mac skin the same three hit targets carry the traffic-
            // light dots and the ×/−/+ marks instead (see the row_class
            // and the .style-mac rules in main.css) — sizes, gaps and
            // order identical.
            div {
                class: "{row_class}",
                onmousedown: move |event: MouseEvent| event.stop_propagation(),
                button {
                    class: "window-control close",
                    r#type: "button",
                    "data-tip": t.tooltip_close,
                    aria_label: "Close window",
                    onclick: move |_| close.close(),
                    span { class: "window-control-glyph", "{close_glyph}" }
                }
                button {
                    class: "window-control maximise",
                    r#type: "button",
                    "data-tip": if *maximized.read() { t.tooltip_restore } else { t.tooltip_maximise },
                    aria_label: if *maximized.read() { "Restore window" } else { "Maximize window" },
                    onclick: move |_| {
                        let next = !maximise.window.is_maximized();
                        maximise.window.set_maximized(next);
                        maximized.set(next);
                    },
                    if maximise_mark_is_square {
                        // v0.9.53: the classic maximise mark — a pure-CSS
                        // square (border-drawn, font-independent centring,
                        // one notch smaller than the retired U+25A1 text
                        // glyph; see .glyph-mark-square in main.css).
                        span { class: "window-control-glyph glyph-mark-square", aria_hidden: "true" }
                    } else {
                        span { class: "window-control-glyph", "{maximise_glyph}" }
                    }
                }
                button {
                    class: "window-control minimise",
                    r#type: "button",
                    "data-tip": t.tooltip_minimise,
                    aria_label: "Minimise window",
                    onclick: move |_| minimise.window.set_minimized(true),
                    span { class: "window-control-glyph", "{minimise_glyph}" }
                }
            }
        }
    }
}

/// v0.9.38: the retired blossom SVG — five notched petals rotated around
/// a dark core — is GONE (a field-report request: the ✿ text glyph
/// WINDOW_CONTROL_GLYPH above replaces it; see the dock's doc comment).
/// The glyph span rides .window-control-glyph in main.css: centred in the
/// (v0.9.39: 21px) hit target, painted by currentColor so the button's
/// colour token (red / yellow / green) dresses it.

/// v0.9.36: the search launcher's magnifier — a lens ring and a handle
/// on `currentColor`. The strokes ride CSS (see .window-dock-search in
/// main.css), exactly the pattern the glyph buttons use for their
/// currentColor text, so the icon follows the theme tokens everywhere
/// and no font glyph dependency is introduced.
#[component]
fn SearchLens() -> Element {
    rsx! {
        svg {
            class: "search-lens",
            view_box: "0 0 24 24",
            width: "16",
            height: "16",
            "aria-hidden": "true",
            circle { class: "lens-ring", cx: "10.5", cy: "10.5", r: "6" }
            line { class: "lens-handle", x1: "15.3", y1: "15.3", x2: "20.6", y2: "20.6" }
        }
    }
}

/// Transparent hit targets that delegate borderless resize to the native OS/compositor.
/// Only mounted on Linux/Windows builds where the active Tao backend exposes this API.
#[component]
pub fn WindowResizeHandles() -> Element {
    use dioxus::desktop::tao::window::ResizeDirection;
    let desktop = dioxus::desktop::use_window();
    let north = desktop.clone();
    let south = desktop.clone();
    let east = desktop.clone();
    let west = desktop.clone();
    let north_east = desktop.clone();
    let north_west = desktop.clone();
    let south_east = desktop.clone();
    let south_west = desktop;
    rsx! {
        div { class: "window-resize-handles", aria_hidden: "true",
            div { class: "window-resize-edge north", onmousedown: move |_| { let _ = north.window.drag_resize_window(ResizeDirection::North); } }
            div { class: "window-resize-edge south", onmousedown: move |_| { let _ = south.window.drag_resize_window(ResizeDirection::South); } }
            div { class: "window-resize-edge east", onmousedown: move |_| { let _ = east.window.drag_resize_window(ResizeDirection::East); } }
            div { class: "window-resize-edge west", onmousedown: move |_| { let _ = west.window.drag_resize_window(ResizeDirection::West); } }
            div { class: "window-resize-edge north-east", onmousedown: move |_| { let _ = north_east.window.drag_resize_window(ResizeDirection::NorthEast); } }
            div { class: "window-resize-edge north-west", onmousedown: move |_| { let _ = north_west.window.drag_resize_window(ResizeDirection::NorthWest); } }
            div { class: "window-resize-edge south-east", onmousedown: move |_| { let _ = south_east.window.drag_resize_window(ResizeDirection::SouthEast); } }
            div { class: "window-resize-edge south-west", onmousedown: move |_| { let _ = south_west.window.drag_resize_window(ResizeDirection::SouthWest); } }
        }
    }
}
