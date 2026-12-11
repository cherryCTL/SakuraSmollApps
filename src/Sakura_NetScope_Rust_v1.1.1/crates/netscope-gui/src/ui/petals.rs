//! v0.9.40: the falling-blossom model — the Rust-owned animation core for
//! the Sidebar's MIDGROUND layer (see `shell.rs` for the three-layer
//! composition). Everything here is presentation-pure, dependency-free Rust
//! (std only): no Dioxus types, no WebView/DOM types, no timers. The Dioxus
//! side (`PetalEmitter` in `ui/shell.rs`) owns exactly one bounded
//! tick loop that polls the real window measurements, freezes the emitter
//! while the island is off-screen or the window is hidden/minimised, and
//! drives `PetalEmitterState::advance` — this module owns every random
//! number, every trajectory, the spawn scheduling, the active-instance
//! identity, the geometry, the lifecycle and the removal, exactly the
//! ownership the Sakura Theme Lab prototype approved (reproduced as results,
//! never as its browser implementation).
//!
//! v0.9.46: the SAME model now serves TWO surfaces — the Sidebar island's
//! midground AND the content panel's midground (the waterfall the content
//! page gained this release; `PetalSurface` picks the geometry) — with the
//! FASTER ENTRY: the spawn band hugs the top edge more closely, the
//! fade-in window is roughly halved and the first Bézier control point
//! dips deeper, so a freshly spawned blossom becomes visible promptly
//! instead of lingering in the invisible band (a field report: "the
//! spawn animation's start drags a bit").
//!
//! v0.9.53: the flight is CSS-DRIVEN and the PHYSICS is GONE. A field
//! report measured the waterfalls at a 5–10 fps crawl and asked for the
//! physics to be deleted outright ("the animation you made — remove the
//! physics from it, both in the settings and in the code; it's useless,
//! it just makes things heavy"). The v0.9.46 window-shake swing, its
//! settings switch and the per-tick DOM flush that fed it are all
//! retired. What replaces them:
//! every blossom's whole trajectory was ALWAYS fully generated at spawn
//! (start/landing points, control points, easing, sway phases, rotation,
//! scale and opacity arcs — the v0.9.41 resize rule's own guarantee),
//! so the emitter now BAKES that immutable trajectory into eleven
//! waypoints (position, rotation, scale, opacity sampled at every 10% of
//! the flight) and emits them ONCE as CSS custom properties
//! (`petal_css`); two shared keyframes (`petal-fall` + `petal-spin` in
//! main.css) run the whole flight ON THE COMPOSITOR — zero per-frame
//! inline-style writes, zero IPC churn, no frame pacing to tune. The
//! emitter's Rust loop keeps only the spawn schedule, the population
//! capping, the expiry culling and the pause/freeze rules, and rewrites
//! the span list ONLY when membership actually changes (a spawn, a
//! cull, a clear, a reveal after the off-screen cleanup) — a few DOM
//! writes per second, not per frame. A mid-flight blossom re-emitted
//! after a freeze resumes exactly where it stopped through a NEGATIVE
//! `--age` animation delay. The v0.9.46 faster-entry and lane rules
//! are untouched.
//!
//! v0.9.54: the waterfall grew THREE ANIMATION FAMILIES — the persisted
//! `waterfall_animation` setting picks which one both surfaces fly
//! (a field report: "put a dropdown for the waterfall animations, to
//! choose between different animations — one flower, the current one;
//! one bubble, bubbles rising from the bottom of the screen to the top;
//! and one blink, things like stars and meteors lighting up and going
//! out at random places across the screen, randomly"). `Flower` is the
//! historical falling-blossom model above, untouched. `Ocean` (born
//! `Bubble`, renamed by a v0.9.62 field report) detaches
//! just below the bottom edge and rides the same Bézier/sway/opacity
//! machinery UPWARD, exiting above the top edge — and every so often a
//! FISH crosses the whole surface (see the v0.9.62 paragraph below).
//! `Blink` holds a random point for a short life — the very opacity arc
//! IS the blink (fade in, shine, fade out) — with ~22% of the draws
//! becoming METEORS, sub-second diagonal streaks whose baked constant
//! rotation points the CSS tail exactly opposite the travel. All three
//! families ride the
//! SAME waypoint contract: `spawn_waterfall` draws the family's
//! parameter set, `petal_css` bakes it identically, the same
//! `petal-fall` + `petal-spin` keyframes interpolate it, and only the
//! RENDERED SPAN'S CLASS (see `PetalSpan` and shell.rs) picks the look —
//! the blossom glyph, the glossy bubble core, the fish, the star dot or
//! the meteor streak. A family change clears the flying population (a
//! bubble mid-rise is not a falling blossom), exactly like a mode
//! change.
//!
//! v0.9.62: the Bubble family grew up and renamed itself OCEAN — a field
//! report: "rename bubble to ocean; add some fish that swim, plus more
//! bubbles — say fifteen percent more bubbles; raise the twinkle count
//! thirty percent; raise the meteors ten percent and randomise their
//! lifetime between one and three seconds". The Ocean family now draws
//! TWO members: ~88% of its spawns stay the rising glossy bubbles the
//! family always flew, and ~12% become FISH — horizontal cruisers that
//! cross the whole surface at their own cruising lane, nose first
//! through a baked CONSTANT rotation (0° or 180°, exactly the meteor's
//! own trick — the silhouette is vertically symmetric, so the flip
//! reads as a fish swimming the other way). The density factors follow
//! the report's own percentages: Ocean and Blink both fly 1.45× the
//! blossom baseline (cap 18→26 under Normal, 6→9 under Reduced, cadence
//! divided by the same 1.45 — the Ocean arm nets the bubbles their +15%
//! over the v0.9.55 count even after the fish take their slice; the
//! Blink arm nets the twinkles their +30%), the meteor draw rides 22%→24%
//! (+10% of the draws) and every meteor now lives a RANDOM 1–3 s
//! instead of the old sub-second streak.
//!
//! v0.9.64: the Ocean family grew its third member and its fish grew a
//! soul (two field reports: "give the fish a bit more life — not only
//! left-to-right; let them rise or dip mid-way, let their speed change,
//! or suddenly turn 180 degrees"; "make seaweed at the bottom of the
//! program that slowly sways left and right at random, with random
//! sizes, small and big — like the bottom of the sea, an aquarium — and
//! keep the counts low, nothing crowded"). The fish now split into
//! CROSSERS (the historical whole-surface crossing, but with deeper
//! mid-flight dives and climbs, a stronger vertical bobbing, a small
//! TAIL FLUTTER and the new `Pulse` easing whose speed swells and sags
//! twice per crossing) and EXPLORERS (~35% of the fish draws — the
//! out-and-back fish: they swim out to their own far turning point, bank
//! through a REAL 180° turn baked into the rotation, and cruise home,
//! exactly the turn the report asked for). The third member is the
//! SEAWEED — a strand rooted at the bottom edge at its own random x,
//! with its own random height, swaying through several slow flutter
//! cycles across a much longer life (2.4× the profile's flight band),
//! capped at a LOW per-surface count (2 on the 250px island, 4 on a
//! wide content panel) so the seabed stays a garden, not a jungle —
//! at the cap the seaweed draw folds back into a bubble until a strand
//! retires. The blade paints through its own `petal-sway-root`
//! keyframes (the body folds at its ROOT, `transform-origin: 50% 100%`,
//! in main.css — v0.9.66 renamed them off `petal-sway`, which the old
//! blossom sway shadowed) while every other rule of the waypoint
//! contract stays
//! identical — the same baking, the same `petal-fall` anchor.
//!
//! v0.9.68: the seaweed left the spawn stream and became a PERENNIAL
//! GARDEN (a field report: "the seaweed count is variable — that's not
//! good; the sidebar panel should carry exactly TWO strands and the
//! content panel THREE; once spawned they must never disappear; and when
//! the window is resized they must stay exactly where they spawned at
//! the bottom"). The transient v0.9.64 draw (~8% of the Ocean spawns, a
//! 20–45 s life, re-rolled at a fresh x on every retirement) is RETIRED:
//! the Ocean stream now spawns only bubbles and fish, and the garden owns
//! the seabed — exactly `SeaweedStrand` per surface (2 on the Sidebar
//! island, 8 on the content panel (v0.9.80: the report found three too
//! sparse), planted once at the first meaningful
//! tick and NEVER re-rolled), rendered OUTSIDE the baked-waypoint flight
//! (a dedicated `petal-sway-perennial` CSS sway, anchored `left:
//! --rootx / top: 100%` so the blade stays planted on the seabed through
//! every height change and keeps its own x through every width change),
//! alive for the whole session (the garden's own clock only advances
//! while the surface runs, so a freeze/reveal re-emit resumes the sway
//! at the exact phase it stood). The same report re-tinted the family:
//! the palette widened to TEN theme-derived entries (the hue-shifted
//! variants join the historical mixes), the FISH draw grew 0.12→0.20
//! (+~2 steady fish per surface) and now rolls its colour — 40% the
//! theme's default, 60% spread across the nine varied entries — and the
//! garden's strands roll 70% default / 30% varied. Every colour still
//! derives from the resolved theme tokens, so light and dark
//! appearances both keep working unchanged.
//!
//! v0.9.100: the CATS family left the garden (a field report: «به کل
//! انیمیشن گربه هارو پاک کن چون به درد نمیخوره» — the whole family,
//! its code and its styles, retired) and the two weathers grew a
//! LIVING SKY of their own (the same report): Rain and Snow now fly
//! THREE MOODS — اروم و دل‌انگیز (CALM: a light drizzle / a sparse
//! soft flurry, the SAME fall speed as every other mood, only the
//! VOLUME is low — relaxing), متعادل (BALANCED: between the two, a
//! proper steady shower / snowfall) and طوفانی (STORMY: a heavy
//! downpour with occasional random thunder+lightning and quick gusts
//! of wind that lean the whole stream left or right; for snow, faster
//! and bigger flakes, a little rain mixed in, and a SNOWBANK settled
//! at the bottom of the surface). The mood re-rolls on its own random
//! clock — every 7–13 minutes («مثلا هر ۱۰ دقیقه که اینم رندومه») —
//! and the weather is ONE SHARED SKY: a process-wide state both
//! surfaces read, so the sidebar island and the content panel always
//! fly the same storm. The v0.9.99 wind/shower states and the
//! v0.9.97 hour curve are retired with it — the mood owns the volume
//! now, and the lightning follows the storm, not the clock.
//! Both weathers also gained their IMPACT (the report: «هواست باشه هم
//! برف هم بارون نیاز دارن به impact»): a droplet now LANDS at the
//! bottom edge and bursts into a small expanding ripple; a snowflake
//! lands in its lane and settles into a soft bloom — each flight's
//! own duration funds its impact window (the trajectory's last leg
//! holds at the landing point while the body vanishes and the impact
//! child plays), so the write-once waypoint contract survives
//! untouched.
//!
//! v0.9.101: the GROUND and the faster impact (the report: «خود
//! انیمیشن ایمکت ۲۰ درصد سریع تر باید باشه … از پایین پایین برنامه
//! تا ۲۰ درصد فضا رو به بالا رو زمین در نطر بگیر برای قطره ها …
//! از سیستمی استفاده کن که با ریسایز برنامه بهم نریزه»). The
//! bottom FIFTH of every surface is now the GROUND (`PetalGeometry::
//! ground_band`): a droplet or a flake draws its landing ANYWHERE in
//! that band — the v0.9.100 landings hugged the very bottom edge
//! («الان ۹۹ درصد قطره ها میان پایین ترین جای برنامه دراپ میشن»),
//! now the impact points spread across the whole floor like drops
//! hitting a receding ground. The band is a FRACTION of the LIVE
//! measured height, never a pixel constant — every spawn draws
//! against the geometry the shell just measured, so a resize can
//! never strand the landings (the fresh band re-derives itself on
//! the very next spawn; in-flight members keep their baked
//! trajectories and age out per the v0.9.41 rule). And both impacts
//! play 20% FASTER now: `IMPACT_RAIN`/`IMPACT_SNOW` moved to the
//! fractions whose impact window is exactly 0.8× the v0.9.100 one —
//! the FALL's own speed is untouched, bit for bit.
//!
//! v0.9.102: the FULLER SKY, the TOP-ONLY ENTRY and the unbraked
//! landing (the report: «حجم برف خیلی کمه حداقل ۲ برابرش کن … حجم
//! بارون هم همینطور توی هر سه حالت … همیشه باید بالاترین نقطه ی
//! برنامه اسپان بشن … الان یهویی از وسط صفحه هم اسپاون میشن …
//! یکم قبل اینکه انیمیشن فریم ایمکت پخش بشه قطره ی بارون یا برف
//! کند میشه … باید بارون بیاد یه جا رسید یه نقطه درجا ناپدید بشه
//! بعد انیمشن ایمپکت نشون داده بشه … برای برف یکمی فرق میکنه ولی
//! خلاصه اش همونه»). THREE fixes landed together:
//!   · the VOLUME doubles — both weather families' population factors
//!     lifted to exactly 2× (rain 8.0→16.0, snow 2.4→4.8): the cap
//!     and the cadence both ride the factor, so the steady on-screen
//!     count doubles in CALM, BALANCED and STORMY alike;
//!   · the ENTRY is top-only — the weather members' entry fade is a
//!     FIXED ~0.1–0.2 s (rain) / ~0.5–1.1 s (snow) window drawn
//!     against the member's own duration (the retired share-of-the-
//!     fall draw left a slow flake invisible near the top and plainly
//!     visible only mid-surface), and a surface returning from the
//!     off-screen span clear RESTARTS its weather flight from the top
//!     (`restart_weather_flights`) instead of re-emitting frozen
//!     members mid-surface at near-peak opacity — the blossoms keep
//!     their resume contract, only the weather restarts;
//!   · the LANDING is unbraked — both impact fractions re-pinned ONTO
//!     the ten-percent waypoint grid (rain lands exactly at 80%, snow
//!     at 90%): the retired fractions fell BETWEEN waypoints, so the
//!     last baked leg crawled the member its final stretch at a
//!     fraction of its fall speed while the impact was already
//!     playing; the snow's easing pool also lost its end-flattening
//!     SoftSine arm (Linear / ModulatedDrift now — the drift's feel
//!     is all sine sway, never the easing). The body then vanishes
//!     near-instantly at the landing (the CSS `raindrop-vanish` is a
//!     ~6% near-step, the snow's `snowflake-vanish` a ~12% quick
//!     melt) and the impact child plays at its own decoupled
//!     `--idur` — the exact approved v0.9.101 ripple/settle speed,
//!     never stretched by the anchor's longer held tail.
//!
//! v0.9.103: the bank became a REAL LANDING (the report: «برای برف که
//! درست کردی یه تیکه از پایین صفحه رو پرف میگیره که خیلی قشنگه …
//! باید دونه های برف بیان روی این تیکه و بیشنن … یه باگی هم این
//! تیکه داره انگار side bar پشتش مشکیه یا سایه داره و این سایه
//! باعث میشه برف های پایین صفحه یهو کات بشه وقتی میرسه به این
//! سایه … یه باگ خیلی بد هم پیدا کردم انیمیشن برف توی تم سفید
//! نامرئیه»). THREE fixes landed together:
//!   · the flakes LAND ON THE BANK — while a snowbank stands, every
//!     new flake's landing is drawn ON the bank's own surface (its
//!     live depth plus a 1–7 px settle spread), so the settle blooms
//!     sit on the drift's top edge instead of sinking behind it; the
//!     bare ground band keeps serving the calm/balanced skies;
//!   · the bank PILES UP — every flake that touches down on a
//!     standing bank deepens it a hair (`Snowbank::grow`, capped at
//!     `MAX_DEPTH` 48 px), so the drift visibly builds while the
//!     storm pours («بیشنن»);
//!   · the CUT is gone and the snow reads in the LIGHT theme — the
//!     stylesheet now pins the layering (flights `z-index: 1` above
//!     the bank's `0`, the lightning flash at `2`) so no DOM-order
//!     path can ever paint the near-opaque bank OVER a descending
//!     flake again (the v0.9.102 rebake put the bank's span LAST —
//!     exactly the "suddenly cut at the shadow" the report saw), and
//!     every snow surface (flake, settle bloom, bank) paints through
//!     the theme's own ink.
//!
//! v0.9.104: the weather colours LEFT the stylesheet for good (the
//! report: «برف هنوز توی تم سفید خرابه … به نظرم وصلش کن هم برف هم
//! بارون رو به سیستم تم بزار رنگ قطره ها و اینجور چیزا رو از تم
//! بگیره اینطوری دیگه مشکلی پیش نمیاد … برای سیستم تم میتونی از
//! انیمیشن گلبرک ها الهام بگیری»). The v0.9.103 CSS-side mix
//! (`--snow-ink: 80% white + 20% --text`) could not ask the theme
//! resolver for contrast — 80% white stayed near-white on the light
//! canvases, so the snow vanished on the white theme AGAIN. The fix is
//! the petals' own recipe, applied to the weather: the palette derives
//! a WEATHER INK in Rust from the theme's resolved tokens (the TEXT
//! ink — the very colour the theme draws its own words with, already
//! contrast-guaranteed ≥ 4.5:1 against every surface by the core
//! resolver — blended with a whisper of the SECONDARY hue), and bakes
//! it into every weather span exactly like `--fill`: a DARK theme
//! keeps its near-white snow while a LIGHT theme gets a deep slate ink
//! that reads plainly on the white canvas. The flake, the settle
//! bloom, the snowbank and the storm's bolt all paint through it; the
//! plain rain streak and its splash keep riding their own `--fill`
//! palette entries (the theme's accent variations — the petals'
//! system, already theme-driven, already contrast-resolved).
//!
//! v0.9.106: the report rolled the v0.9.105 window-ground experiment
//! back («این اپدیت رو کلا فراموش کن برگرد به اپدیت قبلی بعد اونو
//! ادیت بزن و این هارو بهش اضافه کن») — the whole-window third
//! surface that was meant to run the settled snow behind the floating
//! island broke the shell's own BACKGROUND → ANIMATION → ITEMS
//! stacking (the panels' items must always sit ON their waterfall),
//! so the Ground surface is retired wholesale and the two per-surface
//! waterfalls stand exactly as v0.9.104 shipped them. On top of that
//! baseline four edits landed:
//!   · the bank is the SIDEBAR ISLAND'S OWN FLOOR now (the report:
//!     «برف کف فقط توی side panel بشینه اون برف هایی که جمع میشن
//!     منظورمه») — the COLLECTED snow settles only inside the side
//!     panel's rim; the content panel's flakes still land and bloom on
//!     its ground band, but no drift ever gathers there;
//!   · both weather families fly 35% FASTER (`WEATHER_SPEED_LIFT`) —
//!     every droplet, sleet draw and flake in every mood (the report:
//!     «سرعت بارون و قطره هارو هم ۳۵ درصد بیشتر کن توی هر دو
//!     حالت»);
//!   · the on-screen count reads 35% FULLER in every mood
//!     (`WEATHER_VOLUME_LIFT` — the population factor rides 1.35² so
//!     the speed's own life-shortening cannot cancel the fuller sky),
//!     and the spawn gate now pays its cadence through a BUDGET
//!     ACCUMULATOR — the retired single-shot countdown ceil-quantised
//!     every sub-tick interval (a 17.5 ms draw under the 16 ms tick
//!     spawned every second tick), quietly eating part of every
//!     cadence lift since the v0.9.99 stream;
//!   · the emitter loop grew three performance cuts: the per-tick
//!     control clone is gone (the loop borrows the mailbox's snapshot
//!     instead of re-allocating its 22 palette strings ~120×/s), the
//!     rendered span list is no longer cloned wholesale on every
//!     component render (the rsx iterates the signal's read guard
//!     directly), and the span-list writes COALESCE on a 100 ms window
//!     (spawns and culls batch into one signal write per window — the
//!     heavy rain's ~50 membership flips a second become ~10 re-renders
//!     — while control switches, resumes and clears still write at
//!     once).
//!
//! Movement model, per blossom (the Flower family):
//!   · spawns ABOVE the island's top edge (negative local Y) inside the
//!     upper-right source band (58%–98.5% of the width), invisible until it
//!     crosses into the clipped midground;
//!   · selects one of three landing lanes (lower-left 44% / lower-right
//!     44% / lower-middle 12% — probabilities, never quotas) and a random
//!     landing point that respects the rounded bottom corners;
//!   · rides its own cubic Bézier (two independently generated, clamped
//!     control points) with one of six timing profiles, overlapping
//!     horizontal sway plus a weaker vertical oscillation, an initial
//!     rotation + gradual spin + continuous flutter, a restrained size
//!     envelope, and an opacity arc that keeps it visible through the
//!     journey and fades it near its own destination — the whole flight
//!     baked to waypoints once at spawn;
//!   · disappears at the end of its own 8.5–15 s flight (12.5–18.5 s in
//!     the Reduced profile) and is removed — never retained.
//!
//! Modes ride the existing Sakura Appearance settings (`animation_level`
//! + `reduced_motion`) plus the OS reduced-motion preference through
//! `PetalMotionMode::resolve` — no new settings surface is introduced.

use std::fmt::Write;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// v0.9.40: the blossom glyph — the BLACK FLORETTE (U+273F, "✿"), the same
/// decorative glyph the titlebar buttons ride (see `WINDOW_CONTROL_GLYPH`).
/// It resolves through the system font fallback exactly like the titlebar
/// copy (the bundled Vazirmatn fonts do not carry the codepoint) and is a
/// pure decoration: never an interactive control, never announced.
pub const PETAL_GLYPH: &str = "\u{273F}";

/// The emitter's operating mode, resolved once per shell render from the
/// Sakura Appearance settings and the desktop preference —
/// `Normal` runs the full effect, `Reduced` the calmer profile, `Off`
/// stops the emitter and clears every instance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PetalMotionMode {
    #[default]
    Normal,
    Reduced,
    Off,
}

impl PetalMotionMode {
    /// The one resolution point (v0.9.40). v0.9.48 re-cut it (a field
    /// report): the appearance level's OFF rung still stops the emitter
    /// outright, and the OS reduced-motion preference still downgrades
    /// Normal to the calmer Reduced profile — but the user's
    /// reduce-motion TOGGLE no longer touches the blossoms (it governs
    /// the UI micro-animations alone now: dropdowns, the sidebar slide,
    /// button motion); the falling-blossom waterfalls speak through their
    /// own per-surface toggles and the level's presets instead.
    pub fn resolve(animation_level: &str, system_prefers_reduced: bool) -> Self {
        if animation_level == "off" {
            Self::Off
        } else if system_prefers_reduced {
            Self::Reduced
        } else {
            Self::Normal
        }
    }

    /// The density/timing profile the mode runs under.
    pub fn profile(self) -> MotionProfile {
        match self {
            Self::Normal => NORMAL_PROFILE,
            Self::Reduced | Self::Off => REDUCED_PROFILE,
        }
    }
}

/// v0.9.54→v0.9.97: which ANIMATION FAMILY the waterfalls fly — the
/// persisted `waterfall_animation` setting's typed form. `Flower` is the
/// historical falling-blossom model (the default); `Ocean` (born `Bubble`,
/// renamed by a v0.9.62 field report) rises glossy bubbles from the
/// bottom edge to the top — and every so often a FISH crosses the whole
/// surface nose-first; `Blink` scatters random stars that flash on and
/// off across the surface, with the occasional meteor streak; `Rain`
/// (v0.9.97) streaks fast droplets down the surface; `Snow` (v0.9.97)
/// drifts slow soft flakes. v0.9.100: both weathers fly the shared
/// THREE-MOOD sky (see `WeatherMood`) and land with their own IMPACT
/// (the ripple / the settle) — and the `Cats` family (v0.9.98) is
/// RETIRED (a field report: «به کل انیمیشن گربه هارو پاک کن چون به
/// درد نمیخوره»): its variant, its code and its styles are gone, and a
/// stored `"cats"` value folds back onto the Flower default. All five
/// ride the same baked-waypoint flight (see the module docs); only the
/// spawn parameters and the rendered span's class differ.
///
/// ── THE RECIPE for adding a family (v0.9.97, the field report:
/// «برای استایل ها … یه ادیت کوچیک بزن که بشه راحت بهش انیمیشن های
/// بیشتری اضافه کرد») ─────────────────────────────────────────────
/// A new family is exactly SIX touch points, nothing else moves:
///   1. the enum variant + its arm in `from_str`/`as_str` (the slug
///      both persists and round-trips — pick it once, it never migrates);
///   2. the `population_factor` arm (the density multiplier over the
///      blossom baseline — a weather family also answers `WeatherMood`,
///      like Rain and Snow do);
///   3. the `spawn_<family>` fn + its arm in the `spawn_waterfall`
///      dispatcher (draw the whole parameter set; keep the immutable
///      trajectory contract so `petal_css` never branches);
///   4. the `PetalBody` match arm in `ui/shell.rs` — the inner span's
///      class (and the outer `sidebar-petal`/`petal-lightning` swap only
///      when the family needs a non-flight anchor);
///   5. the family's CSS in `assets/main.css` (body look + any keyframes);
///   6. the Settings picker option (`waterfall_animation_options` in
///      `ui/pages.rs`) + the `opt_waterfall_<slug>` label in the core
///      i18n catalogue (EN and FA) + the slug in `Settings::validate`'s
///      allowlist (core `model/settings.rs`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum WaterfallKind {
    #[default]
    Flower,
    Ocean,
    Blink,
    /// v0.9.97: the Rain family — see THE RECIPE above for what a family
    /// is; this one flies the shared weather sky (its volume answers the
    /// live `WeatherMood`) and its stormy mood draws the occasional
    /// lightning flash over the surface.
    Rain,
    /// v0.9.97: the Snow family — slow, soft, calm; v0.9.100: it flies
    /// the same shared sky (faster, bigger flakes with a little rain
    /// mixed in while the storm lasts, and a snowbank settles at the
    /// bottom of the surface).
    Snow,
}

impl WaterfallKind {
    /// Parse the persisted value; anything unknown (including the
    /// retired v0.9.98 `"cats"` slug — the family left in v0.9.100)
    /// folds back onto the Flower default, the historical waterfall.
    /// v0.9.62: the Ocean family keeps the historical `"bubble"` slug —
    /// the setting file an existing install already carries keeps
    /// meaning the same family it chose.
    pub fn from_str(value: &str) -> Self {
        match value {
            "bubble" => Self::Ocean,
            "blink" => Self::Blink,
            "rain" => Self::Rain,
            "snow" => Self::Snow,
            _ => Self::Flower,
        }
    }

    /// The canonical slug — the persisted setting value (the Ocean
    /// family's slug stays `"bubble"`, its birth name, so no stored
    /// configuration migrates). Kept as the
    /// round-trip twin of `from_str` even while the settings write the
    /// family slugs through their own table (v0.9.61: silence the dead-code
    /// warning the newer rustc raises; the pair stays together).
    #[allow(dead_code)]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Flower => "flower",
            Self::Ocean => "bubble",
            Self::Blink => "blink",
            Self::Rain => "rain",
            Self::Snow => "snow",
        }
    }

    /// v0.9.55→v0.9.62: the family's own POPULATION factor. v0.9.55
    /// lifted the Bubble and Blink families ~10% over the blossom
    /// baseline (a field report: "raise the density and count of the
    /// bubbles a little, and the blinks and the meteors a little —
    /// around ten percent more is enough"). v0.9.62 lifts BOTH families
    /// to 1.45× (a field report: "fifteen percent more bubbles, and add
    /// the fish; thirty percent more twinkles; ten percent more
    /// meteors"): the Ocean arm nets its bubbles the +15% over the
    /// v0.9.55 count even after the fish take their ~12% slice of the
    /// stream, and the Blink arm nets the twinkles their +30% — the
    /// cap lifts 18→26 under Normal (6→9 under Reduced) and the spawn
    /// cadence tightens by the same 1.45, because a family's steady
    /// on-screen count is cadence-bound (rate × life), not cap-bound.
    /// v0.9.100: this is the BALANCED-mood baseline now — the live
    /// `WeatherMood`'s own volume factor composes with it inside
    /// `advance` (the retired v0.9.97 hour curve and the v0.9.99
    /// shower wobble are gone; the mood owns the volume).
    /// v0.9.106: the shared SPEED LIFT — both weather families fly
    /// 35% faster (the report: «سرعت بارون و قطره هارو هم ۳۵ درصد بیشتر
    /// کن توی هر دو حالت»). Both spawn arms divide their fall window by
    /// this one constant, so the rain streaks and the snow flakes (and
    /// the snowstorm's mixed sleet, which rides the Rain arm) all fall
    /// at 1.35× their v0.9.104 speed in EVERY mood — the moods keep
    /// owning the volume exactly as before, never the speed.
    /// The impact animations stay on their own approved clocks: their
    /// `--idur` windows are baked as shares of the (now shorter) fall,
    /// so the ripple and the settle bloom keep their own relative
    /// beats — a faster fall simply hands over to the impact sooner.
    pub const WEATHER_SPEED_LIFT: f32 = 1.35;

    /// The VOLUME LIFT the same report asked for alongside the speed —
    /// the on-screen count reads 35% fuller as well («قطره هارو هم ۳۵
    /// درصد بیشتر»). Because a faster droplet is also a SHORTER-LIVED
    /// one (its fall window shrank by the very same 1.35), a plain
    /// ×1.35 on the population factor would leave the steady on-screen
    /// count bit-for-bit where it stood — rate × life cancels exactly.
    /// The factor therefore rides 1.35² ≈ 1.8225: the cadence tightens
    /// past the speed compensation and the CAP rises with it, so the
    /// steady visible population in EVERY mood (calm, balanced,
    /// stormy) genuinely reads one third fuller while every member
    /// falls one third faster. Derived, never hand-tuned: the two
    /// factors below are the v0.9.102 numbers × 1.8225.
    pub const WEATHER_VOLUME_LIFT: f32 = 1.8225;

    pub fn population_factor(self) -> f32 {
        match self {
            Self::Flower => 1.0,
            Self::Ocean | Self::Blink => 1.45,
            // v0.9.97→v0.9.99: rain lives as a STREAM of many small fast
            // members — the v0.9.98 factor (2.2) left only a handful of
            // droplets aloft at any moment (the report: «یکم میزان و حجم
            // بارون کمه» — the volume reads LOW), so the baseline lifts
            // to 8.0× with the quiet pauses scaled to match. v0.9.102
            // doubles it to 16.0× (the report: «حجم بارون هم همینطور
            // توی هر سه حالت اینکارو بکن» — at least double, in every
            // mood). v0.9.106 lifts it to 29.16× (16.0 × `WEATHER_VOLUME_
            // LIFT`) — the report's «۳۵ درصد بیشتر» for the drops ON
            // SCREEN: the lift covers the speed's own 1.35× life
            // shortening AND the visible +35%, so a real shower stays a
            // real shower while falling 35% faster, in every mood alike.
            Self::Rain => 16.0 * Self::WEATHER_VOLUME_LIFT,
            // v0.9.97→v0.9.99: snow is the calm one but no longer the
            // sparse one — the report found the flurry far too thin
            // («حجمش هم الان خیلی کمه باید بیشتر بشه») and lifted the
            // baseline 1.15 → 2.4, with the flakes themselves smaller
            // and softer so the extra count reads as snowfall, not a
            // ball pit. v0.9.102 doubles it to 4.8× (the report:
            // «حجم برف خیلی کمه حداقل ۲ برابرش کن»). v0.9.106 lifts it
            // to 8.75× (4.8 × `WEATHER_VOLUME_LIFT`) — the same +35%
            // on-screen flake count in every mood, still soft, still
            // calm, just falling 35% faster (see `WEATHER_SPEED_LIFT`).
            Self::Snow => 4.8 * Self::WEATHER_VOLUME_LIFT,
        }
    }

    /// v0.9.100: the chance one STORMY-mood tick also draws a lightning
    /// flash (the report: «طوفانی … گاهی رندوم رعد و برق میزنه»). The
    /// v0.9.97 night-hour window is retired — the lightning follows the
    /// storm now, whatever the clock says. A tick lands roughly every
    /// 16–33 ms while the surface flies, so 0.3% per tick reads as a
    /// flash every several seconds of storm — present, never busy — and
    /// the shared weather's own LIGHTNING COOLDOWN (see `WeatherState`)
    /// keeps two flashes from stacking.
    pub const LIGHTNING_CHANCE: f32 = 0.003;
}

/// v0.9.100: the THREE WEATHER MOODS both weather families fly — the
/// report's own states, re-rolled on a random clock («از این به بعد هم
/// بارون هم برف سه حالت دارن که به صورت رندوم توی یه مدت زمان خاص
/// مثلا هر ۱۰ دقیقه که اینم رندومه عوض میشه حالتشون»):
///
///   · CALM (اروم و دل‌انگیز) — the light drizzle / the sparse soft
///     flurry: the fall speed is the SAME as every other mood (the
///     report is explicit: «سرعتش فرقی با بقیه ی حالت ها نداره ولی
///     حجمشون کمه»), only the VOLUME is low; the snow keeps its calm
///     drift and gentle spins — relaxing.
///   · BALANCED (متعادل) — between the two: a proper steady shower /
///     snowfall, neither calm nor storm.
///   · STORMY (طوفانی) — the heavy downpour: occasional random thunder
///     and lightning, quick gusts of wind that change the whole
///     stream's lean from left to right; the snowstorm flies FASTER
///     with BIGGER flakes, a little rain mixed in («یه بارون هم همراه
///     برف هست») and a snowbank settles at the bottom of the surface
///     («کف برنامه هم برفی عه»).
///
/// The mood multiplies the family's own population factor (the volume)
/// exactly like the retired hour curve did — CALM breathes the stream
/// down, STORMY opens it up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum WeatherMood {
    /// اروم و دل‌انگیز — light volume, the same fall speed, relaxing.
    #[default]
    Calm,
    /// متعادل — the steady middle.
    Balanced,
    /// طوفانی — heavy, gusty, thundery.
    Stormy,
}

impl WeatherMood {
    /// The VOLUME factor the mood contributes to the family's own
    /// population factor (the cap and the cadence both scale with it).
    /// The fall speed deliberately does NOT ride the mood for rain
    /// (the report: the calm droplets' speed «فرقی با بقیه ی حالت ها
    /// نداره») — only the snow's drift answers its mood (the storm's
    /// flakes fly faster: «برای برف هم شدید تره سرعتش»).
    pub fn volume_factor(self) -> f32 {
        match self {
            Self::Calm => 0.45,
            Self::Balanced => 1.0,
            Self::Stormy => 2.0,
        }
    }
}

/// v0.9.100: the ONE SHARED SKY — the process-wide weather state both
/// surfaces read (the sidebar island and the content panel fly the SAME
/// storm; per-surface weather would read as two skies over one app).
/// It owns the MOOD (re-rolled every 7–13 minutes around the report's
/// own «هر ۱۰ دقیقه», never a metronome), the WIND (one signed lean
/// every new droplet obeys, re-rolled on the mood's own band — calm
/// barely leans, the storm GUSTS, quick strong shifts that carry the
/// whole stream left or right: «سریع سریع باد هم میاد گاهی و عوض
/// میکنه مسیر بارون رو») and the LIGHTNING COOLDOWN (the shared gap
/// between two flashes so the two surfaces never strobe).
///
/// The state advances on the WALL CLOCK (whichever emitter tick comes
/// first brings it to now — the two surfaces' ticks are idempotent
/// over one another), so a hidden surface never stalls the sky and a
/// paused app simply resumes the same weather. `advance_by` is the
/// pure, testable core; the tests drive it directly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeatherState {
    /// The sky's current mood.
    pub mood: WeatherMood,
    /// The wind's signed lean in px (positive = the stream drifts
    /// right). Drawn on every shift; read by every new droplet/flake.
    pub wind_lean: f32,
    /// Countdown to the next mood re-roll.
    mood_next: Duration,
    /// Countdown to the next wind shift.
    wind_next: Duration,
    /// Countdown until the lightning may draw again (the shared gap).
    lightning_next: Duration,
}

impl Default for WeatherState {
    fn default() -> Self {
        Self {
            mood: WeatherMood::Balanced,
            wind_lean: 0.0,
            // ZERO = re-roll at once: the first advance draws a real
            // sky instead of the placeholder defaults.
            mood_next: Duration::ZERO,
            wind_next: Duration::ZERO,
            lightning_next: Duration::ZERO,
        }
    }
}

impl WeatherState {
    /// The mood re-roll band — 7–13 minutes around the report's own
    /// «مثلا هر ۱۰ دقیقه», never a fixed metronome.
    pub const MOOD_SHIFT: (f32, f32) = (420.0, 780.0);
    /// The wind bands per mood — (strength px, shift seconds): the
    /// calm barely leans and rarely shifts; the balanced breeze; the
    /// storm GUSTS — strong leans re-rolled every few seconds.
    pub const WIND_CALM: ((f32, f32), (f32, f32)) = ((1.0, 9.0), (280.0, 640.0));
    pub const WIND_BALANCED: ((f32, f32), (f32, f32)) = ((6.0, 22.0), (120.0, 380.0));
    pub const WIND_STORMY: ((f32, f32), (f32, f32)) = ((16.0, 46.0), (14.0, 48.0));
    /// The lightning cooldown band — 4–9 s between flashes (the storm
    /// keeps its «گاهی رندوم», never a strobe).
    pub const LIGHTNING_GAP: (f32, f32) = (4.0, 9.0);

    /// The mood's own wind band.
    fn wind_band(mood: WeatherMood) -> ((f32, f32), (f32, f32)) {
        match mood {
            WeatherMood::Calm => Self::WIND_CALM,
            WeatherMood::Balanced => Self::WIND_BALANCED,
            WeatherMood::Stormy => Self::WIND_STORMY,
        }
    }

    /// Draw a fresh wind lean + shift clock for the CURRENT mood.
    fn roll_wind(&mut self, rng: &mut PetalRng) {
        let ((lo, hi), (shift_lo, shift_hi)) = Self::wind_band(self.mood);
        let strength = rng.between(lo, hi);
        // The calm sky sometimes holds its breath entirely (a still
        // air reads calmer than even the gentlest constant lean).
        self.wind_lean = if self.mood == WeatherMood::Calm && rng.chance(0.35) {
            0.0
        } else {
            rng.sign() * strength
        };
        self.wind_next = Duration::from_secs_f32(rng.between(shift_lo, shift_hi));
    }

    /// One tick of the sky's own clocks — advance by `dt` and re-roll
    /// whichever state came due. A mood change re-rolls the wind at
    /// once (the new sky's air is already blowing). Pure state, no
    /// rendering, no clock reads — the tests drive it directly.
    pub fn advance_by(&mut self, dt: Duration, rng: &mut PetalRng) {
        self.mood_next = self.mood_next.saturating_sub(dt);
        if self.mood_next.is_zero() {
            let roll = rng.next_u64() % 3;
            self.mood = match roll {
                0 => WeatherMood::Calm,
                1 => WeatherMood::Balanced,
                _ => WeatherMood::Stormy,
            };
            self.mood_next = Duration::from_secs_f32(rng.between(Self::MOOD_SHIFT.0, Self::MOOD_SHIFT.1));
            // The new sky's own wind, immediately.
            self.roll_wind(rng);
        }
        self.wind_next = self.wind_next.saturating_sub(dt);
        if self.wind_next.is_zero() {
            self.roll_wind(rng);
        }
        self.lightning_next = self.lightning_next.saturating_sub(dt);
    }

    /// Whether the sky currently allows a lightning draw (the shared
    /// cooldown has expired). Read by the emitter's stormy ticks.
    pub fn lightning_armed(&self) -> bool {
        self.lightning_next.is_zero()
    }

    /// A flash was drawn — park the shared cooldown so two surfaces
    /// (or two quick draws) never strobe.
    pub fn note_lightning(&mut self, rng: &mut PetalRng) {
        let gap = rng.between(Self::LIGHTNING_GAP.0, Self::LIGHTNING_GAP.1);
        self.lightning_next = Duration::from_secs_f32(gap);
    }
}

/// The one shared sky — advanced on the WALL CLOCK by whichever
/// emitter tick comes first (each call brings the state exactly to
/// now, so the two surfaces' ticks are idempotent over one another
/// and a hidden surface never stalls the weather).
static WEATHER: Mutex<Option<(WeatherState, Instant)>> = Mutex::new(None);

/// Bring the shared sky to NOW on the wall clock and return a copy of
/// it — the one read point every emitter tick and every spawn rides.
/// Both surfaces see the same mood, the same wind and the same
/// lightning gaps: one app, one sky.
pub fn weather_snapshot(rng: &mut PetalRng) -> WeatherState {
    let mut guard = WEATHER
        .lock()
        .expect("the shared weather sky is poisoned");
    let (state, last) = guard.get_or_insert_with(|| (WeatherState::default(), Instant::now()));
    let now = Instant::now();
    let elapsed = now.duration_since(*last);
    if !elapsed.is_zero() {
        state.advance_by(elapsed, rng);
        *last = now;
    }
    *state
}

/// A lightning flash was drawn somewhere — re-arm the shared sky's
/// cooldown so the next flash keeps its distance (both surfaces, one
/// gap: the app reads one storm, never a strobe).
pub fn weather_note_lightning(rng: &mut PetalRng) {
    let mut guard = WEATHER
        .lock()
        .expect("the shared weather sky is poisoned");
    if let Some((state, _)) = guard.as_mut() {
        state.note_lightning(rng);
    }
}

/// The tests' direct line into the shared sky — force a mood (and the
/// wind lean that rides it) so a battery can pin a storm without
/// waiting on the real clock. Never compiled into a release build.
#[cfg(test)]
pub fn weather_force(mood: WeatherMood, wind_lean: f32) {
    let mut guard = WEATHER
        .lock()
        .expect("the shared weather sky is poisoned");
    *guard = Some((
        WeatherState {
            mood,
            wind_lean,
            mood_next: Duration::from_secs(3600),
            wind_next: Duration::from_secs(3600),
            lightning_next: Duration::ZERO,
        },
        Instant::now(),
    ));
}

/// The per-mode scheduling reference (the approved prototype's numbers):
/// Normal keeps at most 18 blossoms aloft, spawning every 620–1420 ms with
/// a 17% chance of an extra 800–2100 ms quiet pause, each blossom flying
/// 8.5–15 s; Reduced is the calmer profile — at most 6 aloft, 2600–4100 ms
/// between spawns, 12.5–18.5 s flights and 58% of the normal sway.
/// v0.9.55→v0.9.62: these are the BLOSSOM baseline — the Ocean and Blink
/// families ride the same profile scaled by `WaterfallKind::
/// population_factor()` (1.45× denser cap AND cadence, a field report:
/// "fifteen percent more bubbles plus the fish; thirty percent more
/// twinkles — and the meteors ten percent more, their lifetimes
/// randomised between one and three seconds").
#[derive(Clone, Copy, Debug)]
pub struct MotionProfile {
    pub max_petals: usize,
    pub spawn_interval_ms: (u32, u32),
    pub quiet_pause_ms: (u32, u32),
    pub quiet_chance: f32,
    pub flight_secs: (f32, f32),
    pub sway_factor: f32,
}

const NORMAL_PROFILE: MotionProfile = MotionProfile {
    max_petals: 18,
    spawn_interval_ms: (620, 1420),
    quiet_pause_ms: (800, 2100),
    quiet_chance: 0.17,
    flight_secs: (8.5, 15.0),
    sway_factor: 1.0,
};

const REDUCED_PROFILE: MotionProfile = MotionProfile {
    max_petals: 6,
    spawn_interval_ms: (2600, 4100),
    quiet_pause_ms: (900, 2200),
    quiet_chance: 0.22,
    flight_secs: (12.5, 18.5),
    sway_factor: 0.58,
};

/// v0.9.46: which of the TWO blossom surfaces an emitter serves — the
/// Sidebar island's midground (the one width, the float-gap insets) or the
/// CONTENT panel's midground (the full content box beside the sidebar, the
/// same waterfall logic riding a much wider geometry). The surface only
/// shapes the GEOMETRY mapping (`PetalGeometry`); the movement model, the
/// scheduling and the physics are identical on both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PetalSurface {
    /// the Sidebar island (the original v0.9.40 surface).
    #[default]
    Sidebar,
    /// the content panel — the v0.9.46 waterfall behind the page stack.
    Content,
}

/// The three landing lanes along the island's lower area — probabilities in
/// the roll, not fixed quotas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LandingLane {
    Left,
    Middle,
    Right,
}

/// The six motion timing profiles — every blossom picks its own, so some
/// fall steadily, some start slowly, some gather speed and settle.
/// v0.9.64 adds the fish's own SEVENTH: `Pulse` (see below).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PetalEasing {
    Linear,
    EaseIn,
    EaseOut,
    EaseInOut,
    SoftSine,
    ModulatedDrift,
    /// v0.9.64: the fish's own speed pulse — e(t) = t − 0.30·sin(2πt)/2π.
    /// The derivative 1 − 0.30·cos(2πt) stays inside [0.70, 1.30], so the
    /// crossing slows and quickens TWICE without ever stalling or
    /// backtracking (a field report: "let their speed change a bit").
    Pulse,
}

impl PetalEasing {
    pub fn apply(self, progress: f32) -> f32 {
        match self {
            Self::Linear => progress,
            Self::EaseIn => progress * progress,
            Self::EaseOut => 1.0 - (1.0 - progress) * (1.0 - progress),
            Self::EaseInOut => {
                if progress < 0.5 {
                    2.0 * progress * progress
                } else {
                    1.0 - 2.0 * (1.0 - progress) * (1.0 - progress)
                }
            }
            Self::SoftSine => 0.5 - 0.5 * (std::f32::consts::PI * progress).cos(),
            Self::ModulatedDrift => (progress
                + 0.06 * (std::f32::consts::TAU * progress).sin())
            .clamp(0.0, 1.0),
            Self::Pulse => {
                progress - 0.30 * (std::f32::consts::TAU * progress).sin()
                    / std::f32::consts::TAU
            }
        }
    }
}

/// v0.9.40: the tiny in-crate generator — xoshiro256** seeded through
/// splitmix64. The workspace deliberately carries no random-number
/// dependency (the family's exact-pin discipline), and a decorative
/// ambient effect needs nothing heavier: this is a real, well-vetted
/// 64-bit stream (Blackman & Vigna's generator, the reference
/// implementation), seeded from the system clock, the process id and a
/// per-construction counter so two emitters never share a stream.
/// `with_seed` gives the tests a deterministic, reproducible stream.
pub struct PetalRng {
    state: [u64; 4],
}

impl PetalRng {
    /// A deterministic stream (tests and previews only — never production).
    pub fn with_seed(seed: u64) -> Self {
        let mut seed_mix = seed;
        let mut state = [0u64; 4];
        for slot in &mut state {
            *slot = splitmix64(&mut seed_mix);
        }
        if state.iter().all(|&value| value == 0) {
            // The all-zero state is degenerate; any non-zero escape works.
            state[0] = 0x9E37_79B9_7F4A_7C15;
        }
        Self { state }
    }

    /// The production stream — entropy-seeded, never a fixed seed.
    pub fn from_entropy() -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|value| value.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        let pid = u64::from(std::process::id());
        let counter = SPAWN_COUNTER.fetch_add(1, Ordering::Relaxed) as u64;
        Self::with_seed(nanos ^ pid.rotate_left(32) ^ pid.rotate_left(8) ^ counter)
    }

    fn next_u64(&mut self) -> u64 {
        let s = &mut self.state;
        let result = rotl(s[1].wrapping_mul(5), 7).wrapping_mul(9);
        let t = s[1] << 17;
        s[2] ^= s[0];
        s[3] ^= s[1];
        s[1] ^= s[2];
        s[0] ^= s[3];
        s[2] ^= t;
        s[3] = rotl(s[3], 45);
        result
    }

    /// A uniform f32 in [0, 1) — 24 bits of the stream.
    pub fn unit(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / 16_777_216.0
    }

    /// A uniform f32 in [lo, hi] (hi >= lo).
    pub fn between(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }

    /// A uniform u32 in [lo, hi] inclusive (hi >= lo).
    pub fn between_u32(&mut self, lo: u32, hi: u32) -> u32 {
        if hi <= lo {
            return lo;
        }
        let span = u64::from(hi - lo + 1);
        lo + (self.next_u64() % span) as u32
    }

    /// A Bernoulli trial with the given probability.
    pub fn chance(&mut self, probability: f32) -> bool {
        self.unit() < probability
    }

    /// A random direction sign.
    pub fn sign(&mut self) -> f32 {
        if self.chance(0.5) {
            1.0
        } else {
            -1.0
        }
    }

    /// The landing-lane roll: lower-left 44%, lower-right 44%, the rarer
    /// lower-middle 12% — probabilities, never quotas.
    pub fn lane(&mut self) -> LandingLane {
        let roll = self.unit();
        if roll < 0.44 {
            LandingLane::Left
        } else if roll < 0.88 {
            LandingLane::Right
        } else {
            LandingLane::Middle
        }
    }
}

static SPAWN_COUNTER: AtomicU64 = AtomicU64::new(0);

fn rotl(value: u64, bits: u32) -> u64 {
    (value << bits) | (value >> (64 - bits))
}

fn splitmix64(seed_mix: &mut u64) -> u64 {
    *seed_mix = seed_mix.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *seed_mix;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The measured geometry of the midground box, in the Sidebar's own local
/// CSS pixels — the ONE place every spawn, lane, landing and control-point
/// bound is derived from actual measurements. `from_window` derives it from
/// the WebView viewport (the tao window's client area over its scale
/// factor) and the UI scale, mirroring the layout rules the shell already
/// rides: the `zoom: var(--ui-scale)` on `.app-shell` keeps the viewport
/// box fixed and scales the content inside it, so the island's local
/// height is the viewport height divided by the scale, minus the two
/// floating-gap margins; the width is the island's ONE width (v0.9.41
/// retired the ≤1080px 190px step — a narrow window auto-hides the panel
/// outright instead of narrowing it, so the island is never narrower, and
/// the cloud it becomes while narrow carries the same 250px); the corner
/// curves follow the island's radius token minus its rim.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PetalGeometry {
    /// The midground box width (250 — the island's one width at every
    /// window size since v0.9.41).
    pub width: f32,
    /// The midground box height (viewport / ui_scale − the two gaps).
    pub height: f32,
    /// The inner clip radius (the island token minus its rim).
    pub radius: f32,
    /// The invisible spawn band — x within [spawn_x0, spawn_x1], y at
    /// −[spawn_above_min, spawn_above_max] (negative = above the island).
    pub spawn_x0: f32,
    pub spawn_x1: f32,
    pub spawn_above_min: f32,
    pub spawn_above_max: f32,
    /// The landing lanes' usable horizontal inset (corner + padding).
    pub inset_x: f32,
    pub lane_left: (f32, f32),
    pub lane_middle: (f32, f32),
    pub lane_right: (f32, f32),
    /// The random bottom inset band the landing Y rides.
    pub bottom_inset_min: f32,
    pub bottom_inset_max: f32,
}

impl PetalGeometry {
    /// The shared shell tokens this geometry mirrors (main.css).
    pub const FLOAT_GAP: f32 = 12.0;
    pub const ISLAND_RADIUS: f32 = 18.0;
    pub const RIM: f32 = 3.0;
    /// v0.9.41: the island's one width — `--sidebar-width`'s single value.
    /// The retired ≤1080px 190px step never applies anymore: a narrow
    /// window hides the panel outright (it never narrows), so the midground
    /// box is 250px at every window size the island is ever visible at.
    pub const ISLAND_WIDTH: f32 = 250.0;
    /// The midground's own clip radius — the island's inner curve.
    pub const INNER_RADIUS: f32 = Self::ISLAND_RADIUS - Self::RIM;

    /// Derive the midground geometry from the real WebView viewport
    /// (logical px) and the UI scale — the width is the island's one
    /// constant width, so the viewport's WIDTH argument is intentionally
    /// unused (kept for the call-site's measured shape; v0.9.41 retired
    /// the ≤1080px step that used to read it). The zoom probe (v0940
    /// preview) confirmed the mapping: the shell's box stays
    /// viewport-sized while its content scales, so the island's local
    /// height is `viewport_h / ui_scale − 2 × float-gap`.
    pub fn from_window(_viewport_w: f32, viewport_h: f32, ui_scale: f32) -> Self {
        let scale = if ui_scale.is_finite() && ui_scale > 0.05 {
            ui_scale
        } else {
            1.0
        };
        Self::with_dimensions(
            Self::ISLAND_WIDTH,
            (viewport_h / scale - 2.0 * Self::FLOAT_GAP).max(0.0),
            Self::INNER_RADIUS,
        )
    }

    /// v0.9.46: the CONTENT panel's own surface — the same waterfall on
    /// the content box beside the sidebar. `sidebar_in_flow` is the
    /// sidebar's on-screen FLOW state (the wide expanded panel): while
    /// the island occupies the layout (250px + its two float gaps) the
    /// content box is the viewport minus exactly that footprint; every
    /// hidden state (the manual cloud, the narrow auto-hide — both keep
    /// the panel out of the flow, absolute) gives the content the whole
    /// viewport width. The height is the FULL window height — the
    /// main-area box runs edge to edge, no float gaps, no rim.
    pub fn for_content(
        viewport_w: f32,
        viewport_h: f32,
        ui_scale: f32,
        sidebar_in_flow: bool,
    ) -> Self {
        let scale = if ui_scale.is_finite() && ui_scale > 0.05 {
            ui_scale
        } else {
            1.0
        };
        let sidebar_footprint = if sidebar_in_flow {
            Self::ISLAND_WIDTH + 2.0 * Self::FLOAT_GAP
        } else {
            0.0
        };
        Self::with_dimensions(
            (viewport_w / scale - sidebar_footprint).max(0.0),
            (viewport_h / scale).max(0.0),
            0.0,
        )
    }

    /// The one shared shape builder — every fraction band scales with the
    /// measured box, so the waterfall reads identically at 250px and at a
    /// full content panel. v0.9.46: the spawn band hugs the top edge more
    /// closely (the faster entry — see the module doc) and the clip radius
    /// is a parameter (the content surface carries no island rim).
    fn with_dimensions(width: f32, height: f32, radius: f32) -> Self {
        // The invisible spawn region: the upper-right source band, with the
        // vertical reach scaled by the measured height. v0.9.46: the band
        // hugs the top edge more closely than the v0.9.40 8–72px reach — a
        // freshly spawned blossom crosses into the visible area promptly
        // (the field report's "the spawn animation's start drags a bit").
        let spawn_x0 = 0.58 * width;
        let spawn_x1 = 0.985 * width;
        let height_reference = (height / 860.0).clamp(0.28, 1.28);
        let spawn_above_min = (5.0 * height_reference).clamp(3.0, 10.0);
        let spawn_above_max = (46.0 * height_reference).clamp(14.0, 70.0);

        // The landing lanes: three bands along the lower area, all inside
        // the usable width the rounded bottom corners leave.
        let inset_x = radius + 6.0;
        let usable = (width - 2.0 * inset_x).max(0.0);
        let lane_left = (inset_x, inset_x + 0.34 * usable);
        let lane_middle = (inset_x + 0.40 * usable, inset_x + 0.60 * usable);
        let lane_right = (inset_x + 0.66 * usable, inset_x + usable);

        // The landing Y's random bottom inset: 24–54 px on short islands
        // growing to 38–78 px on tall ones, so the endpoints spread
        // naturally inside the lower area instead of hugging one line.
        let growth = ((height - 400.0) / 500.0).clamp(0.0, 1.0);
        let bottom_inset_min = 24.0 + 14.0 * growth;
        let bottom_inset_max = 54.0 + 24.0 * growth;

        Self {
            width,
            height,
            radius,
            spawn_x0,
            spawn_x1,
            spawn_above_min,
            spawn_above_max,
            inset_x,
            lane_left,
            lane_middle,
            lane_right,
            bottom_inset_min,
            bottom_inset_max,
        }
    }

    /// Too small for a meaningful effect (the emitter parks cleanly).
    pub fn is_meaningful(&self) -> bool {
        self.width >= 120.0 && self.height >= 240.0
    }

    /// The lane's landing x-band.
    pub fn landing_bounds(&self, lane: LandingLane) -> (f32, f32) {
        match lane {
            LandingLane::Left => self.lane_left,
            LandingLane::Middle => self.lane_middle,
            LandingLane::Right => self.lane_right,
        }
    }

    /// v0.9.101: the GROUND BAND — the bottom fifth of the surface,
    /// the floor the weather families land on (the report: «از پایین
    /// پایین برنامه تا ۲۰ درصد فضا رو به بالا رو زمین در نطر بگیر
    /// برای قطره ها که بتونن توی اون زمین دراپ بشن»). A droplet or a
    /// flake draws its landing ANYWHERE inside this band, so the
    /// impact points spread across the whole floor instead of hugging
    /// the very bottom edge. The band is a FRACTION of the LIVE
    /// measured height — never a pixel constant — which is the
    /// resize-proof system the report asked for («از سیستمی استفاده
    /// کن که با ریسایز برنامه بهم نریزه»): every spawn draws against
    /// the geometry the shell has JUST measured, so after any resize
    /// the very next landings already ride the fresh band (in-flight
    /// members keep their baked trajectories and age out per the
    /// v0.9.41 rule). The meaningful floor (`is_meaningful`, height ≥
    /// 240) keeps the band at ≥ 48 px — a real floor at every size
    /// the effect ever runs at.
    pub fn ground_band(&self) -> f32 {
        0.20 * self.height
    }

    /// The sway amplitude scale for the measured island (the 250px-wide
    /// island carries the reference amplitudes; a smaller one would calm
    /// down).
    pub fn sway_scale(&self) -> f32 {
        (self.width / Self::ISLAND_WIDTH).clamp(0.7, 1.25)
    }

    /// The Bézier control-point safety bounds — a loose margin around the
    /// island so paths can swing past its edges without escaping the clip
    /// far enough to look mechanical.
    fn control_x_bounds(&self) -> (f32, f32) {
        (-0.12 * self.width, 1.12 * self.width)
    }

    fn control_y_bounds(&self) -> (f32, f32) {
        (
            -(self.spawn_above_max + 0.10 * self.height),
            1.05 * self.height,
        )
    }
}

/// One blossom's complete immutable movement configuration — generated
/// once at spawn and never mutated afterwards (the age accumulates in the
/// emitter's instance record; see `PetalEmitterState`). Every field is an
/// independently drawn random value, so no two blossoms share a curve.
#[derive(Clone, Copy, Debug)]
pub struct PetalMotion {
    pub id: u64,
    /// v0.9.54: the ANIMATION FAMILY this member flies — the dispatcher
    /// (`spawn_waterfall`) drew this whole parameter set for it, and the
    /// renderer picks the span's look (blossom glyph / bubble core /
    /// star / meteor streak) from it.
    pub kind: WaterfallKind,
    /// The Blink family's meteor flag — a diagonal streak rather than a
    /// twinkling star. False for every other family.
    pub meteor: bool,
    /// v0.9.62: the Ocean family's FISH flag — a horizontal cruiser
    /// rather than a rising bubble. False for every other family.
    /// v0.9.68: the seaweed flag that lived here is RETIRED — the
    /// seaweed is no longer a member of the transient spawn stream but
    /// the PERENNIAL GARDEN (see `SeaweedStrand`), so no stream spawn
    /// ever sets a seaweed look again.
    pub fish: bool,
    /// v0.9.97: the Rain family's LIGHTNING flag — a full-surface flash
    /// rather than a droplet: the outer span swaps to the
    /// `.petal-lightning` anchor (never the waypoint flight) and the
    /// body paints the bolt at the baked `--lx`. False for every other
    /// member and every other family.
    pub lightning: bool,
    /// v0.9.100: the IMPACT fraction — Some(f) when this member LANDS
    /// at the bottom and plays its impact (the rain's ripple, the
    /// snow's settle): `f` is the fraction of the whole flight at
    /// which the trajectory reaches its landing point (the remaining
    /// 1−f funds the impact window — the anchor HOLDS at the landing
    /// point through it while the body vanishes and the impact child
    /// plays). None for every other member (the historical fade-out
    /// arc owns the exit).
    pub impact: Option<f32>,
    /// The spawn point (y is negative — above the island's top edge).
    pub start: (f32, f32),
    /// The landing point (inside the lane band, above the rounded bottom).
    pub end: (f32, f32),
    pub control1: (f32, f32),
    pub control2: (f32, f32),
    pub duration_secs: f32,
    pub easing: PetalEasing,
    pub rotation_start: f32,
    /// Signed — the random rotational direction times the total spin.
    pub rotation_total: f32,
    pub flutter_amplitude: f32,
    pub flutter_cycles: f32,
    pub flutter_phase: f32,
    pub sway_h: f32,
    pub sway_h2: f32,
    pub sway_v: f32,
    pub sway_cycles: f32,
    pub sway_cycles2: f32,
    pub sway_phase: f32,
    pub sway_phase2: f32,
    pub scale_base: f32,
    pub scale_wobble: f32,
    pub scale_cycles: f32,
    pub glyph_size: f32,
    pub peak_opacity: f32,
    pub fade_in_end: f32,
    pub colour: u8,
}

impl PetalMotion {
    /// The interpolated render state at `progress` (0.0–1.0 of the
    /// flight) — the SAME arithmetic the per-frame render rode before
    /// v0.9.53; it now runs ONCE per waypoint at spawn instead of every
    /// tick, so the baked CSS flight follows the identical trajectory.
    pub fn sample(&self, progress: f32) -> PetalWaypoint {
        let progress = progress.clamp(0.0, 1.0);
        let eased = self.easing.apply(progress);
        let (bezier_x, bezier_y) = cubic_bezier(
            self.start,
            self.control1,
            self.control2,
            self.end,
            eased,
        );
        // Overlapping horizontal sway waves plus the weaker vertical
        // oscillation — phase-locked to this blossom's own progress.
        let wave1 = (progress * self.sway_cycles + self.sway_phase) * std::f32::consts::TAU;
        let wave2 = (progress * self.sway_cycles2 + self.sway_phase2) * std::f32::consts::TAU;
        let x = bezier_x + self.sway_h * wave1.sin() + self.sway_h2 * wave2.sin();
        let y = bezier_y + self.sway_v * (wave1 * 0.5 + 1.1).sin();
        // Rotation: the random initial orientation, the gradual overall
        // spin, and the continuous small flutter.
        let rotation = self.rotation_start
            + self.rotation_total * progress
            + self.flutter_amplitude
                * ((progress * self.flutter_cycles + self.flutter_phase)
                    * std::f32::consts::TAU)
                    .sin();
        // The restrained size envelope: slightly small at entry, natural
        // through the flight, a slight settle near the destination — plus
        // a tiny continuous wobble, never pulsing.
        let envelope = if progress < 0.20 {
            0.86 + 0.14 * (progress / 0.20)
        } else if progress > 0.88 {
            1.0 - 0.10 * ((progress - 0.88) / 0.12)
        } else {
            1.0
        };
        let wobble = 1.0
            + self.scale_wobble
                * ((progress * self.scale_cycles + self.sway_phase) * std::f32::consts::TAU)
                    .sin();
        let scale = self.scale_base * envelope * wobble;
        // The opacity arc: fade in through the entry, hold near the peak
        // through the central journey (a 5% mid-flight dip keeps it
        // alive), fade out from 88% to the blossom's own end — the tail
        // is squared so the fade stays gentle just past 88% and then
        // completes decisively at the blossom's own destination.
        let opacity = if progress < self.fade_in_end {
            self.peak_opacity * smooth_step(progress / self.fade_in_end)
        } else if progress < 0.88 {
            let span = 0.88 - self.fade_in_end;
            self.peak_opacity
                * (1.0
                    - 0.05
                        * (std::f32::consts::PI * ((progress - self.fade_in_end) / span)).sin())
        } else {
            let tail = ((progress - 0.88) / 0.12).clamp(0.0, 1.0);
            self.peak_opacity * (1.0 - tail) * (1.0 - tail)
        };
        PetalWaypoint {
            x,
            y,
            rotation,
            scale,
            opacity,
        }
    }
}

/// The render state of one blossom at ONE point of its flight — what
/// `PetalMotion::sample` interpolates and what the v0.9.53 waypoint
/// baking writes into the CSS custom properties (the old per-frame
/// `PetalFrame` equivalent, computed per waypoint instead of per tick).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PetalWaypoint {
    /// The blossom centre in the midground's local CSS px.
    pub x: f32,
    pub y: f32,
    pub rotation: f32,
    pub scale: f32,
    pub opacity: f32,
}

/// One live blossom: its immutable motion plus the accumulated flight
/// age (the emitter's clock advances the age while running; a paused
/// emitter freezes it — v0.9.53: no physics state rides the instance
/// any more, the flight itself runs in CSS).
#[derive(Clone, Copy, Debug)]
pub struct PetalInstance {
    pub motion: PetalMotion,
    pub age: Duration,
}

/// The emitter's entire lifecycle state — the active collection, the
/// spawn schedule, the current measured geometry, and (v0.9.53) the
/// RENDERED SPAN CACHE: every petal's css is baked ONCE, at its spawn
/// (age 0), and never rewritten while it lives — a population write
/// then touches only the one span that entered or left, so the keyed
/// diff writes NOTHING for the survivors and their CSS animations
/// never restart. `advance` is the single mutation entry point the
/// Dioxus tick loop calls, so the lifecycle is fully testable without
/// any renderer.
#[derive(Clone, Debug)]
pub struct PetalEmitterState {
    pub petals: Vec<PetalInstance>,
    /// v0.9.68: the PERENNIAL SEAWEED GARDEN — the bottom-rooted strands
    /// that never leave. Planted exactly once per surface while the Ocean
    /// family flies (2 on the Sidebar island, 8 on the content panel —
    /// v0.9.80 raised it from 3), never re-rolled, never expired; cleared
    /// only by an Off mode, a
    /// family switch away from Ocean or a surface too small to be
    /// meaningful (see `advance`).
    pub garden: Vec<SeaweedStrand>,
    /// v0.9.100: the SNOWBANK — the settled snow a snowstorm leaves at
    /// the bottom of this surface («کف برنامه هم برفی عه یعنی یکم برف
    /// نشسته»). One bank per surface, planted while the Snow family
    /// flies under the STORMY mood and MELTS away (a slow fade over its
    /// own countdown) once the sky calms; cleared outright by an Off
    /// mode, a family switch away from Snow or a too-small surface.
    pub snowbank: Option<Snowbank>,
    /// The garden's own clock — advances ONLY while the surface runs (a
    /// hidden/frozen surface stands still, exactly like a flying petal's
    /// age), so a re-emit after the off-screen span cleanup resumes each
    /// strand's sway at the exact phase it stood.
    garden_clock: Duration,
    /// Whether every strand's one-shot wake fade-in has completed — a
    /// re-emit after the wake bakes a zero wake duration so the strand
    /// never fades in twice.
    garden_woken: bool,
    /// Which surface this emitter serves — the garden count follows it
    /// (2 Sidebar / 3 Content). Fixed for a component's lifetime; a
    /// change (never expected in practice) replants defensively.
    surface: PetalSurface,
    /// The baked span cache — mirrors the petal membership; css baked
    /// at each petal's spawn and rebaked (with frozen ages) only on a
    /// palette change or a resume after the off-screen clear. The
    /// garden's perennial spans ride the same cache.
    pub spans: Vec<PetalSpan>,
    /// The palette the span cache was baked with — a change rebakes.
    span_palette: Option<PetalPalette>,
    pub next_id: u64,
    /// Countdown to the next spawn (the emitter's own clock).
    pub next_spawn_in: Duration,
    pub mode: PetalMotionMode,
    /// v0.9.54: the animation family this emitter flies (the persisted
    /// `waterfall_animation` choice; see `set_kind`).
    pub kind: WaterfallKind,
    pub geometry: Option<PetalGeometry>,
}

impl Default for PetalEmitterState {
    fn default() -> Self {
        Self::new()
    }
}

impl PetalEmitterState {
    pub fn new() -> Self {
        Self {
            petals: Vec::new(),
            garden: Vec::new(),
            snowbank: None,
            garden_clock: Duration::ZERO,
            garden_woken: false,
            surface: PetalSurface::Sidebar,
            spans: Vec::new(),
            span_palette: None,
            next_id: 1,
            // A short random-free ramp so the first blossom appears soon
            // after the shell paints (the schedule randomises afterwards).
            // v0.9.46: the ramp tightened 500→320ms — with the faster entry
            // the first blossom crosses into view promptly (the field
            // report: "the spawn animation's start drags a bit").
            next_spawn_in: Duration::from_millis(320),
            mode: PetalMotionMode::Normal,
            // v0.9.54: the historical flower family is the shipped
            // default — the Settings picker re-cuts the stream at once.
            kind: WaterfallKind::Flower,
            geometry: None,
        }
    }

    /// v0.9.68: the surface this emitter serves — the garden count
    /// follows it (2 strands on the Sidebar island, 3 on the content
    /// panel, the field report's own numbers). Each `PetalEmitter`
    /// component serves one surface for its whole lifetime, so this is
    /// normally a stable no-op; a change replants the garden defensively
    /// (the count is part of the strand's identity).
    pub fn set_surface(&mut self, surface: PetalSurface) {
        if self.surface != surface {
            self.surface = surface;
            self.garden.clear();
            self.garden_woken = false;
            self.garden_clock = Duration::ZERO;
            self.spans.retain(|span| !span.perennial);
            // v0.9.106: the bank is the SIDEBAR island's own floor — a
            // surface switch (never expected in practice; each emitter
            // serves one surface for its lifetime) melts it away with
            // the garden rather than carrying a sidebar drift onto the
            // content panel, where no bank may stand.
            self.snowbank = None;
            self.spans.retain(|span| !span.snowbank);
        }
    }

    /// The garden count for a surface — exactly 2 on the Sidebar island,
    /// 8 across the content panel (v0.9.80, the field report's own number:
    /// «به جای ۳ تا علف ۸ تا علف باید داشته باشه» — the report found the
    /// content seabed too sparse).
    pub fn garden_count(surface: PetalSurface) -> usize {
        match surface {
            PetalSurface::Sidebar => 2,
            PetalSurface::Content => 8,
        }
    }

    /// A mode change regenerates the population — Off clears outright, a
    /// profile switch clears so the new cadence starts clean. v0.9.68: Off
    /// also uproots the garden (the whole effect is parked); a
    /// Normal/Reduced profile switch KEEPS it — a strand is
    /// profile-independent and must never read as "moved" (the report:
    /// "once spawned they must not disappear"). v0.9.100: the SNOWBANK
    /// follows the same rule as the garden — a profile switch keeps it,
    /// Off melts it away with the rest of the effect.
    pub fn set_mode(&mut self, mode: PetalMotionMode) {
        if self.mode != mode {
            self.mode = mode;
            self.petals.clear();
            self.spans.clear();
            if mode == PetalMotionMode::Off {
                self.garden.clear();
                self.garden_woken = false;
                self.garden_clock = Duration::ZERO;
                self.snowbank = None;
            }
        }
    }

    /// v0.9.54: a FAMILY change regenerates the population — a bubble
    /// mid-rise is not a falling blossom, so the old family's in-flight
    /// members leave with the switch and the new family's stream starts
    /// clean, exactly like a mode change. Setting the same family again
    /// is a no-op (a control echo never resets the stream). v0.9.68: the
    /// garden is the Ocean family's own seabed — leaving Ocean uproots
    /// it, returning replants it fresh (a settings change, never a
    /// resize). v0.9.100: the SNOWBANK is the Snow family's own ground
    /// — leaving Snow clears it, returning replants it fresh.
    pub fn set_kind(&mut self, kind: WaterfallKind) {
        if self.kind != kind {
            self.kind = kind;
            self.petals.clear();
            self.spans.clear();
            if kind != WaterfallKind::Ocean {
                self.garden.clear();
                self.garden_woken = false;
                self.garden_clock = Duration::ZERO;
            }
            if kind != WaterfallKind::Snow {
                self.snowbank = None;
            }
        }
    }

    /// v0.9.41: a geometry change (window resize, the UI scale, a layout
    /// step) NEVER disturbs the flying population — every blossom's whole
    /// trajectory (spawn point, landing point, both control points, easing
    /// and duration) was fully generated at spawn and never mutates, so a
    /// blossom aloft already knows exactly where it lands and how it
    /// travels; it keeps flying through the resize and simply ages out at
    /// its own destination. Only the NEXT spawns are drawn against the
    /// fresh measurements, so the stream re-converges on the new island
    /// size at the schedule's own pace. (The v0.9.40 policy — wipe the
    /// obsolete trajectories on a significant change — is retired: a
    /// resize must never read as a reset of the effect.)
    pub fn set_geometry(&mut self, geometry: PetalGeometry) {
        self.geometry = Some(geometry);
    }

    /// v0.9.46: the physics gate followed the shell's control — RETIRED
    /// in v0.9.53 with the whole per-blossom swing (see the module
    /// header: the field report asked for the physics to be deleted
    /// outright, and the CSS-driven flight has no impulse to feed).

    /// Rebake every live petal's span css at its CURRENT age — a resume
    /// after the off-screen span cleanup re-enters the DOM mid-flight
    /// (each span's negative --age delay anchors its animation exactly
    /// where the frozen flight stood), and a palette change repaints
    /// the whole flock in place. v0.9.68: the garden's perennial spans
    /// ride the same rebake — each strand's css re-anchors its sway at
    /// the exact phase the frozen garden clock stands. v0.9.100: the
    /// SNOWBANK's span rides it too — a bank that re-enters the DOM
    /// mid-melt keeps its melt countdown and phase.
    /// Called by `advance` on a palette flip and by the shell when a
    /// surface re-enters view mid-flight.
    pub fn rebake_spans(&mut self, palette: &PetalPalette) {
        self.span_palette = Some(palette.clone());
        let mut spans: Vec<PetalSpan> = self
            .petals
            .iter()
            .map(|instance| PetalSpan {
                id: instance.motion.id,
                kind: instance.motion.kind,
                meteor: instance.motion.meteor,
                fish: instance.motion.fish,
                lightning: instance.motion.lightning,
                perennial: false,
                snowbank: false,
                css: petal_css(&instance.motion, instance.age, palette),
            })
            .collect();
        spans.extend(self.garden.iter().map(|strand| {
            PetalSpan {
                id: strand.id,
                kind: WaterfallKind::Ocean,
                meteor: false,
                fish: false,
                lightning: false,
                perennial: true,
                snowbank: false,
                css: seaweed_css(strand, self.garden_clock, self.garden_woken, palette),
            }
        }));
        if let Some(bank) = self.snowbank {
            spans.push(bank.span(palette));
        }
        self.spans = spans;
    }

    /// v0.9.102: the WEATHER families' REVEAL RESTART — a surface
    /// coming back from the off-screen span clear must never re-emit
    /// rain or snow MID-FLIGHT (the report: «همیشه باید بالاترین نقطه
    /// ی برنامه اسپان بشن … الان یهویی از وسط صفحه هم اسپاون میشن»):
    /// a droplet or flake re-entering the DOM at its frozen age pops in
    /// mid-surface at near-peak opacity, exactly the "suddenly spawning
    /// from the middle" the report saw. The blossoms keep their resume
    /// contract («once spawned they must not disappear») — only the
    /// WEATHER flight restarts from the top: every in-flight member of
    /// a Rain or Snow sky leaves here, the stream refills from above
    /// the top edge at its own cadence, and the GROUND anchors (the
    /// garden strands, the snowbank) keep standing — they never fly.
    /// Called by the shell on the reveal, right before the rebake; a
    /// no-op for the non-weather families and for an empty sky.
    pub fn restart_weather_flights(&mut self) {
        if matches!(self.kind, WaterfallKind::Rain | WaterfallKind::Snow) {
            self.petals.clear();
            // The span cache follows: the flight members' baked spans
            // (droplets, flakes, the sub-second lightning flashes) leave
            // with their motions — only the GROUND anchors (the garden
            // strands, the snowbank) keep their spans, so the next
            // `advance` push appends to a clean cache and the renderer
            // never re-emits a frozen mid-flight member.
            self.spans.retain(|span| span.perennial || span.snowbank);
        }
    }

    /// The baked span cache, ready to diff against what the DOM holds —
    /// the keyed span list touches only its own members when it lands.
    pub fn span_list(&self) -> &[PetalSpan] {
        &self.spans
    }

    /// One emitter tick: age every blossom by `dt`, cull the finished ones
    /// and maybe spawn a new instance against the measured geometry (never
    /// past the mode's maximum, scaled up for a wider CONTENT surface so
    /// the waterfall keeps its density). v0.9.53: no frames come back —
    /// the flight runs in CSS — so the return value is simply whether the
    /// RENDERED POPULATION changed (a spawn, a cull, a wipe, a palette
    /// rebake or a GARDEN change), the only moments the renderer ever
    /// needs to rewrite the span list. A NEW petal's css is baked HERE,
    /// once, at age zero: the survivors' css never changes, so their
    /// animations never restart and the keyed diff writes nothing for
    /// them (the WebProcess drift that recomputing every span's --age on
    /// every write produced is gone with it).
    pub fn advance(&mut self, dt: Duration, rng: &mut PetalRng, palette: &PetalPalette) -> bool {
        let profile = self.mode.profile();
        if self.mode == PetalMotionMode::Off {
            let cleared =
                !self.petals.is_empty() || !self.garden.is_empty() || self.snowbank.is_some();
            self.petals.clear();
            self.garden.clear();
            self.snowbank = None;
            self.garden_woken = false;
            self.garden_clock = Duration::ZERO;
            self.spans.clear();
            return cleared;
        }
        let meaningful = self
            .geometry
            .map(|geometry| geometry.is_meaningful())
            .unwrap_or(false);
        if !meaningful {
            // Too narrow or too short for a meaningful effect — the
            // emitter parks cleanly, nothing accrues. v0.9.68: the garden
            // is UPROOTED here too (a surface under the meaningful floor
            // cannot host a seabed); v0.9.100: the SNOWBANK melts here
            // as well; the re-plant when the surface grows
            // back is the only re-roll a too-small window can cause.
            let cleared =
                !self.petals.is_empty() || !self.garden.is_empty() || self.snowbank.is_some();
            self.petals.clear();
            self.garden.clear();
            self.snowbank = None;
            self.garden_woken = false;
            self.garden_clock = Duration::ZERO;
            self.spans.clear();
            return cleared;
        }
        // v0.9.100: the SHARED SKY — one process-wide weather state both
        // surfaces read (brought to now on the wall clock by whichever
        // tick came first). Every NEW droplet and flake reads its mood
        // and its wind at spawn; the volume arithmetic below answers
        // the mood; the snowbank answers the Snow family's mood; the
        // lightning answers the Rain family's stormy mood.
        let weather = weather_snapshot(rng);
        // A palette change repaints the flock in place (each petal's css
        // is rebaked at its CURRENT age, so the flights re-anchor exactly
        // where they stand — a one-time rewrite per theme switch).
        let mut rebaked = false;
        if self.span_palette.as_ref() != Some(palette) {
            self.rebake_spans(palette);
            rebaked = !self.petals.is_empty() || !self.garden.is_empty() || self.snowbank.is_some();
        }
        // v0.9.103: this tick's SNOW TOUCHDOWNS — counted by the aging
        // loop below (a flake crosses its landing moment), spent by
        // the bank's PILE step after the lifecycle.
        let mut snow_landings = 0u32;
        for instance in &mut self.petals {
            let age_before = instance.age;
            instance.age += dt;
            // v0.9.103: count the SNOW FLAKES crossing their landing
            // moment THIS tick — the crossing is the touchdown that
            // piles a standing bank deeper (the report: «باید دونه های
            // برف بیان روی این تیکه و بیشنن»). The landing moment is
            // the impact fraction of the flight (the same waypoint the
            // CSS holds the anchor at); a sleet droplet answers a Rain
            // kind and never counts, and a flake spawned by a
            // bank-less sky still crosses — the growth gate below
            // decides whether a bank stands to receive it.
            if instance.motion.kind == WaterfallKind::Snow {
                if let Some(f_land) = instance.motion.impact {
                    let land_at =
                        Duration::from_secs_f32(instance.motion.duration_secs * f_land);
                    if age_before < land_at && instance.age >= land_at {
                        snow_landings += 1;
                    }
                }
            }
        }
        // v0.9.68: the garden's own clock advances with the running
        // surface (and only then), so a frozen surface holds every
        // strand's sway phase exactly where it stood.
        self.garden_clock += dt;
        if !self.garden_woken && self.garden_clock >= WAKE_SECS {
            self.garden_woken = true;
        }
        // The expiry cull drops both the petal and its baked span.
        let before = self.petals.len();
        let expired: Vec<u64> = self
            .petals
            .iter()
            .filter(|instance| instance.age.as_secs_f32() >= instance.motion.duration_secs)
            .map(|instance| instance.motion.id)
            .collect();
        if !expired.is_empty() {
            self.petals
                .retain(|instance| instance.age.as_secs_f32() < instance.motion.duration_secs);
            self.spans.retain(|span| !expired.contains(&span.id));
        }
        let culled = self.petals.len() < before;

        // v0.9.68: the PERENNIAL GARDEN — planted exactly once per surface
        // while the Ocean family flies, and never re-rolled afterwards
        // (a field report: "exactly two strands on the sidebar panel,
        // three on the content panel; once spawned they must not
        // disappear" — v0.9.80 raised the content count to 8, a later
        // report: the seabed read too sparse). The strands root at their own x with a stratified
        // spread (slot + jitter) so the fixed count never reads as a
        // crowd, and their css is baked into the span cache below. The
        // RETIRED v0.9.64 transient draw (~8% of the Ocean spawns, capped
        // 2/4, retired at expiry) is gone — the stream spawns only
        // bubbles and fish now, and the garden owns the seabed.
        let mut garden_changed = false;
        if self.kind == WaterfallKind::Ocean {
            let count = Self::garden_count(self.surface);
            if self.garden.len() < count {
                if let Some(geometry) = self.geometry {
                    while self.garden.len() < count {
                        let id = self.next_id;
                        self.next_id += 1;
                        let slot = self.garden.len();
                        self.garden
                            .push(plant_seaweed(id, rng, &geometry, slot, count));
                    }
                    garden_changed = true;
                }
            }
            // A path that cleared the whole span cache while KEEPING the
            // garden (the Normal/Reduced profile switch) heals here: the
            // perennial spans return on the very next tick.
            if !self.garden.is_empty()
                && !self.spans.iter().any(|span| span.perennial)
            {
                garden_changed = true;
            }
            if garden_changed {
                self.spans.retain(|span| !span.perennial);
                let clock = self.garden_clock;
                let woken = self.garden_woken;
                for strand in &self.garden {
                    self.spans.push(PetalSpan {
                        id: strand.id,
                        kind: WaterfallKind::Ocean,
                        meteor: false,
                        fish: false,
                        lightning: false,
                        perennial: true,
                        snowbank: false,
                        css: seaweed_css(strand, clock, woken, palette),
                    });
                }
            }
        }

        // v0.9.100: the SNOWBANK — the snowstorm's settled ground
        // («کف برنامه هم برفی عه یعنی یکم برف نشسته»). v0.9.106: the
        // bank is the SIDEBAR ISLAND'S OWN FLOOR now (the report:
        // «برف کف فقط توی side panel بشینه اون برف هایی که جمع میشن
        // منظورمه») — the COLLECTED snow settles only inside the side
        // panel's rim, exactly like an island sitting in its own drift;
        // the content panel's flakes still LAND and settle-bloom on its
        // ground band, but they never pile into a bank there. It SETTLES
        // while the Snow family flies under the STORMY mood (a slow grow
        // over ~9 s, its own random depth), it MELTS away (a slow fade
        // over its countdown) the moment the sky calms or another family
        // takes over, and a melt already running cancels if the storm
        // returns. The span rides the write-once discipline: planted
        // once, rebaked ONCE when the melt starts, removed when the
        // countdown ends.
        let mut bank_changed = false;
        if self.kind == WaterfallKind::Snow && self.surface == PetalSurface::Sidebar {
            match self.snowbank {
                None => {
                    if weather.mood == WeatherMood::Stormy {
                        let id = self.next_id;
                        self.next_id += 1;
                        let bank = Snowbank::settle(id, rng);
                        self.spans.push(bank.span(palette));
                        self.snowbank = Some(bank);
                        bank_changed = true;
                    }
                }
                Some(bank) => match bank.melt_in {
                    None => {
                        if weather.mood != WeatherMood::Stormy {
                            // The storm left — the bank melts.
                            let mut melting = bank;
                            melting.begin_melt(rng);
                            if let Some(slot) =
                                self.spans.iter_mut().find(|span| span.id == melting.id)
                            {
                                *slot = melting.span(palette);
                            }
                            self.snowbank = Some(melting);
                            bank_changed = true;
                        }
                    }
                    Some(countdown) => {
                        let remaining = countdown.saturating_sub(dt);
                        if remaining.is_zero() {
                            // The melt finished — the ground is bare.
                            let id = bank.id;
                            self.snowbank = None;
                            self.spans.retain(|span| span.id != id);
                            bank_changed = true;
                        } else if weather.mood == WeatherMood::Stormy {
                            // The storm returned mid-melt — the bank
                            // settles again.
                            let mut standing = bank;
                            standing.cancel_melt();
                            if let Some(slot) =
                                self.spans.iter_mut().find(|span| span.id == standing.id)
                            {
                                *slot = standing.span(palette);
                            }
                            self.snowbank = Some(standing);
                            bank_changed = true;
                        } else {
                            self.snowbank = Some(Snowbank {
                                melt_in: Some(remaining),
                                ..bank
                            });
                        }
                    }
                },
            }
        }

        // v0.9.103: the PILE — every flake that touched down this tick
        // deepens a STANDING bank a hair («باید دونه های برف بیان روی
        // این تیکه و بیشنن»); a melting bank takes no pile (the thaw is
        // already washing it out) and a saturated bank stops the
        // rewrites (`grow` answers false). v0.9.106: with the bank now
        // the SIDEBAR's own floor, the pile only ever feeds that one
        // island drift (a Content surface holds no bank, so its flakes
        // land on the bare ground band and melt away). The span's css
        // rewrites IN PLACE — the anchor's `--depth` grows, the
        // settle/melt keyframes never restart (their own durations ride
        // `--grow` / `--melt`, both unchanged by the depth).
        if snow_landings > 0 {
            if let Some(bank) = self.snowbank.as_mut() {
                if bank.melt_in.is_none() {
                    let mut grew = false;
                    for _ in 0..snow_landings {
                        grew |= bank.grow(rng);
                    }
                    if grew {
                        let bank_span = bank.span(palette);
                        if let Some(slot) =
                            self.spans.iter_mut().find(|span| span.id == bank_span.id)
                        {
                            *slot = bank_span;
                        }
                        bank_changed = true;
                    }
                }
            }
        }

        // v0.9.106: the spawn gate pays its cadence out of THIS tick's
        // budget with an ACCUMULATOR. The retired single-shot check
        // (countdown → zero → one spawn → reset) ceil-quantised every
        // sub-tick interval: a 17.5 ms draw under a 16 ms tick spawned
        // every SECOND tick (29.5 ms effective, a third of the storm's
        // true cadence lost), and the v0.9.102 doubling had already
        // been quietly eaten the same way. The accumulator spends the
        // tick's whole `dt` against the pending countdown — spawning
        // while budget remains and carrying the unspent remainder into
        // the next interval — so the drawn cadence lands exactly and
        // the v0.9.106 volume lift reads its full 1.35× in every mood.
        // The cap still bounds every iteration, and a due-at-cap
        // countdown keeps its zero (the next tick with room catches
        // up — never more than the one tick's budget, never a burst).
        let mut budget = dt;
        // The maximum caps the population: at the cap the spawn is skipped
        // (the countdown stays due and retries) rather than exceeded —
        // the stream sometimes looks denser, sometimes calmer, never
        // overflowing. v0.9.46: a CONTENT surface is much wider than the
        // 250px island, so the cap scales with the square root of the
        // width ratio (a 1000px-wide content panel carries up to 1.6×
        // the island's population — the square root keeps the DENSITY
        // comparable instead of quadrupling it with the area).
        // v0.9.55→v0.9.62: the family's own density factor rides the same
        // cap (Ocean and Blink fly 18→26 under Normal, 6→9 under
        // Reduced) and tightens the spawn cadence below — the field
        // reports asked for more of the bubbles (plus the new fish),
        // the twinkles and the meteors, each family's own share.
        // `meaningful` above guarantees the geometry is set.
        let width = self
            .geometry
            .map(|geometry| geometry.width)
            .unwrap_or(PetalGeometry::ISLAND_WIDTH);
        let density = (width / PetalGeometry::ISLAND_WIDTH)
            .sqrt()
            .clamp(1.0, 1.6);
        // v0.9.100: the family's density factor now COMPOSES with the
        // SHARED SKY's mood volume (the retired v0.9.97 hour curve and
        // the v0.9.99 shower wobble are gone — the mood owns the
        // volume: the calm drizzle breathes the stream down to less
        // than half, the storm opens it to double). The non-weather
        // families keep the constant 1.0 mood (their maths is
        // bit-for-bit the v0.9.62 stream).
        let mood_factor = match self.kind {
            WaterfallKind::Rain | WaterfallKind::Snow => weather.mood.volume_factor(),
            _ => 1.0,
        };
        let kind_factor = self.kind.population_factor() * mood_factor;
        let max_petals = (profile.max_petals as f32 * density * kind_factor).round() as usize;
        let mut spawned = false;
        while self.petals.len() < max_petals {
            if self.next_spawn_in > budget {
                self.next_spawn_in -= budget;
                break;
            }
            budget -= self.next_spawn_in;
            self.next_spawn_in = Duration::ZERO;
            let Some(geometry) = self.geometry else {
                break;
            };
            {
                let id = self.next_id;
                self.next_id += 1;
                // v0.9.54: the family dispatcher draws the new member's
                // whole parameter set (flower / ocean / blink / rain /
                // snow — the snowstorm's mixed rain rides the Rain arm
                // through the dispatcher itself).
                // v0.9.103: a STANDING bank's live depth rides the
                // spawn — the new flake lands ON the drift's surface;
                // a melting bank answers None (the bare ground band
                // serves the thaw's sky, exactly like a bank-less
                // calm or balanced snowfall).
                let bank_depth = self
                    .snowbank
                    .filter(|bank| bank.melt_in.is_none())
                    .map(|bank| bank.depth);
                let motion = spawn_waterfall(
                    id,
                    rng,
                    &geometry,
                    profile,
                    self.kind,
                    &weather,
                    bank_depth,
                );
                // Bake the new petal's span ONCE, at age zero — this css
                // is immutable for the petal's whole flight.
                self.spans.push(PetalSpan {
                    id,
                    kind: motion.kind,
                    meteor: motion.meteor,
                    fish: motion.fish,
                    lightning: motion.lightning,
                    perennial: false,
                    snowbank: false,
                    css: petal_css(&motion, Duration::ZERO, palette),
                });
                self.petals.push(PetalInstance {
                    motion,
                    age: Duration::ZERO,
                });
                // The next interval: the mode's cadence plus the occasional
                // extra quiet pause. v0.9.55→v0.9.62: the family's density
                // factor divides the drawn cadence (Ocean/Blink spawn
                // ~45% sooner than the blossom baseline — 1.45 after the
                // v0.9.55 1.10; the Flower baseline is bit-for-bit
                // unchanged — dividing by 1.0 draws the same number).
                let base =
                    rng.between_u32(profile.spawn_interval_ms.0, profile.spawn_interval_ms.1);
                let base = ((base as f32 / kind_factor).round() as u32).max(1);
                let mut interval = Duration::from_millis(u64::from(base));
                if rng.chance(profile.quiet_chance) {
                    // v0.9.99: the quiet pause scales with the family's
                    // density too — a pause sized for a blossom's 10 s
                    // flight is a full drought between a stream's 1.5 s
                    // droplets (the Rain family's cadence collapsed to a
                    // drip before this). The Flower baseline divides by
                    // 1.0 — bit-for-bit unchanged.
                    let pause =
                        rng.between_u32(profile.quiet_pause_ms.0, profile.quiet_pause_ms.1);
                    let pause = ((pause as f32 / kind_factor).round() as u32).max(1);
                    interval += Duration::from_millis(u64::from(pause));
                }
                self.next_spawn_in = interval;
                spawned = true;
            }
        }
        // v0.9.100: the Rain family's LIGHTNING — a STORMY-mood,
        // Normal-mode tick draws one full-surface flash with
        // LIGHTNING_CHANCE while the shared sky's cooldown is armed
        // (the report: «گاهی رندوم رعد و برق میزنه» — the retired
        // v0.9.97 night-hour window is gone; the storm owns the flash
        // whatever the clock says). It bypasses the droplet cap on
        // purpose (a flash is an event, not a population member), it
        // never draws under the Reduced profile (a strobing flash is
        // exactly what reduced motion asks to avoid), and a drawn
        // flash re-arms the SHARED cooldown so the two surfaces never
        // strobe over each other.
        if self.kind == WaterfallKind::Rain
            && self.mode == PetalMotionMode::Normal
            && weather.mood == WeatherMood::Stormy
            && weather.lightning_armed()
            && rng.chance(WaterfallKind::LIGHTNING_CHANCE)
        {
            if let Some(geometry) = self.geometry {
                let id = self.next_id;
                self.next_id += 1;
                let motion = spawn_lightning(id, rng, &geometry);
                self.spans.push(PetalSpan {
                    id,
                    kind: motion.kind,
                    meteor: false,
                    fish: false,
                    lightning: true,
                    perennial: false,
                    snowbank: false,
                    css: petal_css(&motion, Duration::ZERO, palette),
                });
                self.petals.push(PetalInstance {
                    motion,
                    age: Duration::ZERO,
                });
                spawned = true;
            }
            // Re-arm the shared sky's cooldown whether or not this
            // surface had the geometry to draw the bolt.
            weather_note_lightning(rng);
        }
        spawned || culled || rebaked || garden_changed || bank_changed
    }
}

/// Generate one blossom's complete movement configuration against the
/// measured geometry — every value independently drawn.
pub fn spawn_petal(
    id: u64,
    rng: &mut PetalRng,
    geometry: &PetalGeometry,
    profile: MotionProfile,
) -> PetalMotion {
    // 1–2. The invisible spawn: the upper-right source band, ABOVE the
    // island's top edge (negative local Y) — the blossom exists outside the
    // clip and only becomes visible as it enters.
    let start_x = rng.between(geometry.spawn_x0, geometry.spawn_x1);
    let start_y = -rng.between(geometry.spawn_above_min, geometry.spawn_above_max);

    // 3. The lane and the exact landing point inside it.
    let lane = rng.lane();
    let (lane_lo, lane_hi) = geometry.landing_bounds(lane);
    let end_x = rng.between(lane_lo, lane_hi);
    let end_y = geometry.height - rng.between(geometry.bottom_inset_min, geometry.bottom_inset_max);

    // 4–5. The signed travel; 6. the two Bézier control points — fractions
    // of the ACTUAL travel direction, so lower-left blossoms drift left
    // and lower-right ones can drift right, each with bounded jitter,
    // clamped to the safety margin around the island.
    let dx = end_x - start_x;
    let dy = end_y - start_y;
    let (control_x_min, control_x_max) = geometry.control_x_bounds();
    let (control_y_min, control_y_max) = geometry.control_y_bounds();
    let t1 = rng.between(0.18, 0.38);
    let j1 = rng.between(-0.13, 0.13) * geometry.width;
    let control1_x = (start_x + dx * t1 + j1).clamp(control_x_min, control_x_max);
    // v0.9.46: the first control point dips DEEPER into the travel (the
    // 0.14–0.34 band of v0.9.40 rose to 0.24–0.46) — the blossom leaves
    // the invisible band and crosses the top edge promptly instead of
    // lingering above the island (the faster entry).
    let v1 = rng.between(0.24, 0.46) + rng.between(-0.025, 0.045);
    let control1_y = (start_y + dy * v1).clamp(control_y_min, control_y_max);
    let t2 = rng.between(0.66, 0.88);
    let j2 = rng.between(-0.16, 0.16) * geometry.width;
    let control2_x = (start_x + dx * t2 + j2).clamp(control_x_min, control_x_max);
    let v2 = rng.between(0.62, 0.88) + rng.between(-0.06, 0.06);
    let control2_y = (start_y + dy * v2).clamp(control_y_min, control_y_max);

    // 7. The motion timing profile — one of six, drawn per blossom.
    let easing = match rng.next_u64() % 6 {
        0 => PetalEasing::Linear,
        1 => PetalEasing::EaseIn,
        2 => PetalEasing::EaseOut,
        3 => PetalEasing::EaseInOut,
        4 => PetalEasing::SoftSine,
        _ => PetalEasing::ModulatedDrift,
    };

    // 8. Rotation, sway, flutter, scale, opacity, colour, duration —
    // all per-blossom, the sway amplitudes scaled to the measured island
    // and the mode's calm-down factor. (The v0.9.40 prototype also drew a
    // per-blossom `glow` intensity, but the rendering rides the palette's
    // own five fixed glow shadows — v0.9.43 retired the vestigial field.)
    let sway_scale = geometry.sway_scale() * profile.sway_factor;
    let rotation_total = rng.sign() * rng.between(95.0, 285.0);
    let scale_cycles = rng.between(0.9, 1.8);

    PetalMotion {
        id,
        // v0.9.54: the historical family — the dispatcher's default arm.
        kind: WaterfallKind::Flower,
        meteor: false,
        fish: false,
        lightning: false,
        impact: None,
        start: (start_x, start_y),
        end: (end_x, end_y),
        control1: (control1_x, control1_y),
        control2: (control2_x, control2_y),
        duration_secs: rng.between(profile.flight_secs.0, profile.flight_secs.1),
        easing,
        rotation_start: rng.between(-90.0, 90.0),
        rotation_total,
        flutter_amplitude: rng.between(9.0, 28.0),
        flutter_cycles: rng.between(1.25, 4.0),
        flutter_phase: rng.between(0.0, 1.0),
        sway_h: rng.between(7.0, 31.0) * sway_scale,
        sway_h2: rng.between(2.1, 17.0) * sway_scale,
        sway_v: rng.between(3.5, 17.0) * sway_scale * 0.5,
        sway_cycles: rng.between(0.8, 2.15),
        sway_cycles2: rng.between(0.5, 1.3),
        sway_phase: rng.between(0.0, 1.0),
        sway_phase2: rng.between(0.0, 1.0),
        scale_base: rng.between(0.86, 1.22),
        scale_wobble: rng.between(0.02, 0.06),
        scale_cycles,
        glyph_size: rng.between(15.5, 29.5),
        peak_opacity: rng.between(0.52, 0.88),
        // v0.9.46: the fade-in window roughly halved (0.075–0.16 →
        // 0.035–0.085 of the flight) — the blossom reaches full presence
        // shortly after crossing into view (the faster entry).
        fade_in_end: rng.between(0.035, 0.085),
        colour: (rng.next_u64() % PetalPalette::COLOURS as u64) as u8,
    }
}

/// v0.9.54: the ANIMATION FAMILY dispatcher the emitter's spawn path
/// rides — Flower keeps the historical `spawn_petal` untouched (the
/// default waterfall); Bubble and Blink draw their own parameter sets
/// against the same geometry, the same profile and the same immutable
/// trajectory contract, so the CSS flight baking (`petal_css`) never
/// branches on the family. v0.9.68: the seaweed BUDGET flag is RETIRED
/// with the transient seaweed draw itself — the Ocean stream spawns
/// only bubbles and fish now, and the perennial garden (see
/// `plant_seaweed`) owns the seabed outside this dispatcher.
/// v0.9.97: Rain and Snow join through their own arms — see THE
/// RECIPE on `WaterfallKind` for the full six-touch-point list.
/// v0.9.100: the dispatcher carries the SHARED SKY's snapshot — the
/// Rain arm reads the live WIND lean, and the Snow arm answers the
/// mood: a snowstorm's flakes fly faster and bigger, and ~1 draw in 5
/// becomes a RAIN DROPLET instead («یه بارون هم همراه برف هست» — the
/// sleet a real snowstorm carries). Every OTHER family ignores the
/// weather entirely. v0.9.103: `bank_depth` carries the standing
/// snowbank's live depth to the Snow arm (None while no bank stands
/// or the thaw runs it out) — the other families never read it.
pub fn spawn_waterfall(
    id: u64,
    rng: &mut PetalRng,
    geometry: &PetalGeometry,
    profile: MotionProfile,
    kind: WaterfallKind,
    weather: &WeatherState,
    bank_depth: Option<f32>,
) -> PetalMotion {
    match kind {
        WaterfallKind::Flower => spawn_petal(id, rng, geometry, profile),
        WaterfallKind::Ocean => spawn_bubble(id, rng, geometry, profile),
        WaterfallKind::Blink => spawn_blink(id, rng, geometry, profile),
        WaterfallKind::Rain => spawn_rain(id, rng, geometry, profile, weather.wind_lean),
        WaterfallKind::Snow => spawn_snow(id, rng, geometry, profile, weather, bank_depth),
    }
}

/// v0.9.54: one rising BUBBLE — the Bubble family's spawn (a field
/// report: "one bubble — bubbles come up from the bottom of the screen
/// to the top"). The bubble detaches just BELOW the bottom edge at a
/// random x across the whole usable width (invisible until it enters
/// the clipped midground — the blossom's negative-Y trick, mirrored at
/// the opposite edge), rides its own Bézier upward with the gentle
/// sideways sway water gives, and exits ABOVE the top edge. It fades in
/// as it enters and fades out near the top through the same opacity
/// arc; its rotation is a tiny wander so the specular highlight plays
/// across the rim through the flight, and its restrained size envelope
/// reads as the slight expansion of a bubble climbing into lower
/// pressure.
/// v0.9.62: the family grew up into OCEAN and now draws TWO members —
/// ~80% of the draws stay these rising bubbles and ~20% become FISH
/// (see `spawn_fish`; v0.9.68 raised the fish slice 0.12→0.20, a field
/// report: "تعدادشان هم دو تا بیشتر شود" — two more steady fish per
/// surface). The v0.9.64 transient seaweed draw is RETIRED: the
/// perennial garden (see `plant_seaweed`) owns the seabed now, so this
/// dispatcher never roots a strand again.
pub fn spawn_bubble(
    id: u64,
    rng: &mut PetalRng,
    geometry: &PetalGeometry,
    profile: MotionProfile,
) -> PetalMotion {
    // v0.9.62→v0.9.68: the fish draw — 20% of the Ocean family's spawns
    // swim instead of rising (a field report: "add some fish that swim",
    // then "تعدادشان هم دو تا بیشتر شود": 0.12→0.20 nets ≈+2 steady
    // fish on every surface at the family's cap).
    if rng.chance(0.20) {
        return spawn_fish(id, rng, geometry, profile);
    }
    let inset = geometry.inset_x;
    let usable_max = (geometry.width - inset).max(inset);
    let start_x = rng.between(inset, usable_max);
    let start_y = geometry.height + rng.between(4.0, 26.0);
    let drift = rng.sign() * rng.between(0.0, 0.24) * geometry.width;
    let end_x = (start_x + drift).clamp(inset, usable_max);
    let end_y = -rng.between(geometry.spawn_above_min, geometry.spawn_above_max);

    // The two Bézier control points — fractions of the upward travel,
    // clamped to the same safety margins the blossoms respect.
    let dx = end_x - start_x;
    let dy = end_y - start_y;
    let (control_x_min, control_x_max) = geometry.control_x_bounds();
    let (control_y_min, control_y_max) = geometry.control_y_bounds();
    let t1 = rng.between(0.22, 0.42);
    let j1 = rng.between(-0.10, 0.10) * geometry.width;
    let control1_x = (start_x + dx * t1 + j1).clamp(control_x_min, control_x_max);
    let control1_y =
        (start_y + dy * rng.between(0.24, 0.46)).clamp(control_y_min, control_y_max);
    let t2 = rng.between(0.60, 0.84);
    let j2 = rng.between(-0.08, 0.08) * geometry.width;
    let control2_x = (start_x + dx * t2 + j2).clamp(control_x_min, control_x_max);
    let control2_y =
        (start_y + dy * rng.between(0.60, 0.86)).clamp(control_y_min, control_y_max);

    // Bubbles gather speed as they rise (buoyancy) — the slow-start
    // timing profiles stay out of the pool.
    let easing = match rng.next_u64() % 3 {
        0 => PetalEasing::EaseIn,
        1 => PetalEasing::EaseInOut,
        _ => PetalEasing::SoftSine,
    };

    let sway_scale = geometry.sway_scale() * profile.sway_factor;

    PetalMotion {
        id,
        kind: WaterfallKind::Ocean,
        meteor: false,
        fish: false,
        lightning: false,
        impact: None,
        start: (start_x, start_y),
        end: (end_x, end_y),
        control1: (control1_x, control1_y),
        control2: (control2_x, control2_y),
        duration_secs: rng.between(profile.flight_secs.0, profile.flight_secs.1),
        easing,
        rotation_start: rng.between(-6.0, 6.0),
        rotation_total: rng.sign() * rng.between(4.0, 14.0),
        flutter_amplitude: rng.between(1.5, 5.0),
        flutter_cycles: rng.between(0.8, 2.2),
        flutter_phase: rng.between(0.0, 1.0),
        sway_h: rng.between(5.0, 15.0) * sway_scale,
        sway_h2: rng.between(2.0, 9.0) * sway_scale,
        sway_v: rng.between(2.0, 8.0) * sway_scale * 0.4,
        sway_cycles: rng.between(0.7, 1.6),
        sway_cycles2: rng.between(0.4, 1.1),
        sway_phase: rng.between(0.0, 1.0),
        sway_phase2: rng.between(0.0, 1.0),
        scale_base: rng.between(0.92, 1.18),
        scale_wobble: rng.between(0.01, 0.05),
        scale_cycles: rng.between(0.5, 1.2),
        // The bubble's own signature: small glossy diameters and a
        // subtler peak ink than a blossom.
        glyph_size: rng.between(5.0, 16.0),
        peak_opacity: rng.between(0.42, 0.78),
        fade_in_end: rng.between(0.04, 0.10),
        colour: (rng.next_u64() % PetalPalette::COLOURS as u64) as u8,
    }
}

/// v0.9.62: one swimming FISH — the Ocean family's second member (a
/// field report: "rename bubble to ocean; add some fish that swim"). A
/// horizontal cruiser that enters just off one side edge and rides a
/// nearly straight Bézier — the water's own rhythm — instead of the
/// bubble's rise. The nose points ALONG the travel through a baked
/// CONSTANT rotation — 0° or 180°, exactly the meteor's own trick: the
/// silhouette is vertically symmetric, so the flip reads as a fish
/// swimming the other way. It keeps the family's opacity arc (fades in
/// as it enters, fades out as it leaves) and a bigger, flatter glyph
/// than any bubble — the CSS body draws the silhouette at roughly 2.6×
/// this width.
///
/// v0.9.64: the fish grew a soul (a field report: "give them a bit more
/// life — not only left-to-right; let them rise or dip mid-way, let
/// their speed change, or suddenly turn 180 degrees"). The EXPLORERS —
/// the out-and-back fish that cross most of
/// the surface, bank through a REAL 180° turn and swim home
/// (`spawn_explorer_fish`) — were ~35% of the draws through v0.9.65; the
/// rest stay CROSSERS, the historical
/// whole-surface crossing, now with deeper mid-flight dives and climbs,
/// a stronger vertical bobbing, a small TAIL FLUTTER and the `Pulse`
/// easing in the pool (`spawn_crosser_fish`).
/// v0.9.66: the explorer draw fell to ~1% — ONE IN EVERY HUNDRED FISH
/// (a field report: "reduce the percentage of the fish that turn 180
/// degrees — every hundred fish, only one should turn"). The turn stays
/// exactly as real when it happens; it is simply an event now, not a
/// habit.
pub fn spawn_fish(
    id: u64,
    rng: &mut PetalRng,
    geometry: &PetalGeometry,
    profile: MotionProfile,
) -> PetalMotion {
    // v0.9.66: 0.35 → 0.01 — one explorer in every hundred fish (the
    // field report's own ratio: "هر ۱۰۰ تا ماهی ۱ دونه باید دور بزنه").
    if rng.chance(0.01) {
        return spawn_explorer_fish(id, rng, geometry, profile);
    }
    spawn_crosser_fish(id, rng, geometry, profile)
}

/// v0.9.64: the CROSSER — the historical whole-surface crossing, now
/// alive (a field report: "let them rise or dip mid-way, let their speed
/// change"): the Bézier's control points carry a DEEPER vertical jitter
/// (±38px, the mid-way dives and climbs the report asked for), the
/// vertical bobbing swells (5–16px), a small TAIL FLUTTER (±5–9°, the
/// body wagging through the cruise) and the `Pulse` easing joins the
/// pool — the crossing slows and quickens twice without ever stalling.
/// The nose still rides the baked constant rotation (plus at most a
/// ±16° banked lean), and the horizontal travel is still the Bézier
/// itself — never a sway wave, so a fish never swims backwards.
fn spawn_crosser_fish(
    id: u64,
    rng: &mut PetalRng,
    geometry: &PetalGeometry,
    profile: MotionProfile,
) -> PetalMotion {
    // The cruising lane: anywhere in the vertical span, well inside the
    // safety margins.
    let lane_y = rng.between(0.10 * geometry.height, 0.90 * geometry.height);
    // The direction and the crossings: just off one side edge to just
    // off the other — the whole surface, every time.
    let dir = rng.sign();
    let overshoot = 0.06 * geometry.width;
    let (start_x, end_x) = if dir > 0.0 {
        (-overshoot, geometry.width + overshoot)
    } else {
        (geometry.width + overshoot, -overshoot)
    };
    // A wider lane wander between the two ends — the cruise is not a
    // ruled line, and the ends lean into the water's drift.
    let start_y = lane_y + rng.between(-16.0, 16.0);
    let end_y = lane_y + rng.between(-16.0, 16.0);
    // The two Bézier control points — fractions of the crossing, with
    // the DEEPER vertical jitter (the mid-way dives and climbs), clamped
    // to the safety margins the blossoms respect.
    let dx = end_x - start_x;
    let dy = end_y - start_y;
    let (control_x_min, control_x_max) = geometry.control_x_bounds();
    let (control_y_min, control_y_max) = geometry.control_y_bounds();
    let control1_x =
        (start_x + dx * rng.between(0.30, 0.44)).clamp(control_x_min, control_x_max);
    let control1_y = (start_y + dy * rng.between(0.3, 0.6) + rng.between(-38.0, 38.0))
        .clamp(control_y_min, control_y_max);
    let control2_x =
        (start_x + dx * rng.between(0.56, 0.72)).clamp(control_x_min, control_x_max);
    let control2_y = (start_y + dy * rng.between(0.4, 0.7) + rng.between(-30.0, 30.0))
        .clamp(control_y_min, control_y_max);

    // A cruise with a pulse — the steady profiles plus the speed swells.
    let easing = match rng.next_u64() % 4 {
        0 => PetalEasing::Linear,
        1 => PetalEasing::EaseInOut,
        2 => PetalEasing::SoftSine,
        _ => PetalEasing::Pulse,
    };

    let sway_scale = geometry.sway_scale() * profile.sway_factor;
    // The nose rides the CONSTANT baked rotation — 180° when swimming
    // toward +x (the silhouette's head faces −x at 0°, the meteor's own
    // head-first convention), 0° when swimming toward −x — plus at most
    // a ±16° banked lean that drifts in through the flight.
    let nose = if dir > 0.0 { 180.0 } else { 0.0 };

    PetalMotion {
        id,
        kind: WaterfallKind::Ocean,
        meteor: false,
        fish: true,
        lightning: false,
        impact: None,
        start: (start_x, start_y),
        end: (end_x, end_y),
        control1: (control1_x, control1_y),
        control2: (control2_x, control2_y),
        // The crossing rides the profile's own flight lengths — the
        // whole surface crossed at a calm cruise (8.5–15 s under
        // Normal, 12.5–18.5 s under Reduced).
        duration_secs: rng.between(profile.flight_secs.0, profile.flight_secs.1),
        easing,
        rotation_start: nose,
        rotation_total: rng.sign() * rng.between(0.0, 16.0),
        // v0.9.64: the TAIL FLUTTER — a small wag (±5–9°) through the
        // cruise, the body's own swimming beat.
        flutter_amplitude: rng.between(5.0, 9.0),
        flutter_cycles: rng.between(1.5, 3.5),
        flutter_phase: rng.between(0.0, 1.0),
        // The water's own rhythm: a stronger vertical bobbing only —
        // the horizontal travel is the Bézier itself, never a sway
        // wave, so a fish never swims backwards.
        sway_h: 0.0,
        sway_h2: 0.0,
        sway_v: rng.between(5.0, 16.0) * sway_scale,
        sway_cycles: rng.between(1.0, 2.8),
        sway_cycles2: 0.0,
        sway_phase: rng.between(0.0, 1.0),
        sway_phase2: 0.0,
        scale_base: rng.between(0.95, 1.20),
        scale_wobble: rng.between(0.015, 0.045),
        scale_cycles: rng.between(0.6, 1.4),
        // A fish outsizes every bubble — the CSS silhouette draws at
        // ~2.6× this width.
        glyph_size: rng.between(15.0, 26.0),
        peak_opacity: rng.between(0.55, 0.90),
        fade_in_end: rng.between(0.05, 0.12),
        // v0.9.68: the crosser's own colour roll — 40% the theme's
        // default, 60% the varied entries.
        colour: fish_colour(rng),
    }
}

/// v0.9.64: the EXPLORER — the out-and-back fish, the report's own "suddenly
/// turn 180 degrees" (a field report: "not only left-to-right — let them
/// rise or dip mid-way, let their speed change, or suddenly turn 180
/// degrees"). The fish enters just off one side edge, swims OUT to its own
/// far turning point (55–88% of the width), banks through a REAL 180°
/// turn — the rotation sweeps the full half-turn exactly through the
/// Bézier's apex, passing vertical as it rounds the far point, and ends
/// facing the way it swims — then cruises HOME to rest between 4% and
/// 28% of the width. The Bézier's control points ride BEYOND the
/// turning point, so the curve sweeps out, rounds and carries the fish
/// back; the easing pool is the pair that reads right for a turn (the
/// speed sags into the apex and gathers on the way home): EaseInOut or
/// the Pulse. The out-and-back is the longer errand — up to a third
/// more crossing time than the straight cruise.
fn spawn_explorer_fish(
    id: u64,
    rng: &mut PetalRng,
    geometry: &PetalGeometry,
    profile: MotionProfile,
) -> PetalMotion {
    // The exploring lane: anywhere in the vertical span, well inside the
    // safety margins.
    let lane_y = rng.between(0.10 * geometry.height, 0.90 * geometry.height);
    let dir = rng.sign();
    let overshoot = 0.06 * geometry.width;
    let start_x = if dir > 0.0 {
        -overshoot
    } else {
        geometry.width + overshoot
    };
    // The far turning point and the homecoming rest — the out-and-back.
    let out = rng.between(0.55, 0.88) * geometry.width;
    let home = rng.between(0.04, 0.28) * geometry.width;
    let (turn_x, home_x) = if dir > 0.0 {
        (out, home)
    } else {
        (geometry.width - out, geometry.width - home)
    };
    let start_y = lane_y + rng.between(-12.0, 12.0);
    let end_y = lane_y + rng.between(-18.0, 18.0);

    // The two Bézier control points ride BEYOND the turning point — the
    // curve sweeps out, rounds the far turn and carries the fish home.
    let (control_x_min, control_x_max) = geometry.control_x_bounds();
    let (control_y_min, control_y_max) = geometry.control_y_bounds();
    let beyond = rng.between(0.02, 0.18) * geometry.width * dir;
    let control1_x = (turn_x + beyond).clamp(control_x_min, control_x_max);
    let control1_y = (start_y + rng.between(-34.0, 34.0)).clamp(control_y_min, control_y_max);
    let control2_x = (turn_x + rng.between(-0.10, 0.02) * geometry.width * dir)
        .clamp(control_x_min, control_x_max);
    let control2_y = (end_y + rng.between(-26.0, 26.0)).clamp(control_y_min, control_y_max);

    // The turn wants the speed to sag into the apex and gather on the
    // way home — both profiles read right.
    let easing = match rng.next_u64() % 2 {
        0 => PetalEasing::EaseInOut,
        _ => PetalEasing::Pulse,
    };

    let sway_scale = geometry.sway_scale() * profile.sway_factor;
    let nose = if dir > 0.0 { 180.0 } else { 0.0 };
    // The REAL turn: the full ±180° rides the rotation across the flight,
    // so the fish banks through its own apex (passing vertical) and ends
    // facing the way it swims home. The sign picks which way it banks.
    let rotation_total = rng.sign() * 180.0;

    PetalMotion {
        id,
        kind: WaterfallKind::Ocean,
        meteor: false,
        fish: true,
        lightning: false,
        impact: None,
        start: (start_x, start_y),
        end: (home_x, end_y),
        control1: (control1_x, control1_y),
        control2: (control2_x, control2_y),
        // The out-and-back is the longer errand — up to a third more
        // crossing time than the straight cruise.
        duration_secs: rng.between(profile.flight_secs.0, profile.flight_secs.1)
            * rng.between(1.0, 1.33),
        easing,
        rotation_start: nose,
        rotation_total,
        // The same tail flutter the crossers wag.
        flutter_amplitude: rng.between(5.0, 9.0),
        flutter_cycles: rng.between(1.5, 3.0),
        flutter_phase: rng.between(0.0, 1.0),
        sway_h: 0.0,
        sway_h2: 0.0,
        sway_v: rng.between(3.0, 9.0) * sway_scale,
        sway_cycles: rng.between(1.0, 2.4),
        sway_cycles2: 0.0,
        sway_phase: rng.between(0.0, 1.0),
        sway_phase2: 0.0,
        scale_base: rng.between(0.95, 1.20),
        scale_wobble: rng.between(0.015, 0.045),
        scale_cycles: rng.between(0.6, 1.4),
        glyph_size: rng.between(15.0, 26.0),
        peak_opacity: rng.between(0.55, 0.90),
        fade_in_end: rng.between(0.05, 0.12),
        // v0.9.68: the explorer rolls its colour exactly like the
        // crossers — 40% the theme's default, 60% the varied entries.
        colour: fish_colour(rng),
    }
}

/// v0.9.68: the one-shot WAKE window — a freshly planted strand fades
/// in over 1.6 s, once. A re-emit after the wake bakes a zero wake
/// duration, so a strand never fades in twice.
const WAKE_SECS: Duration = Duration::from_millis(1600);

/// v0.9.68: one PERENNIAL seaweed strand — the Ocean family's seabed
/// member, grown up from the v0.9.64 transient draw (a field report:
/// "the seaweed count is variable — that's not good; the sidebar panel
/// should carry exactly TWO and the content panel THREE; once spawned
/// they must never disappear; when the window is resized they must stay
/// exactly where they spawned at the bottom"). A strand is PLANTED once
/// at its own x (a stratified slot plus jitter, so the fixed count never
/// reads as a crowd) and never re-rolled, uprooted only by an Off mode,
/// a family switch away from Ocean or a surface too small to be
/// meaningful. It renders OUTSIDE the baked-waypoint flight: the CSS
/// anchors the blade at `left: var(--rootx); top: 100%` of the surface,
/// so the seabed holds it through every HEIGHT change and its x stays
/// put through every WIDTH change — exactly the report's rule — and the
/// blade banks around its root forever through the looping
/// `petal-sway-perennial` keyframes (`alternate`, one leg
/// `--swayd` seconds, so a full back-and-forth is two legs). The sway's
/// phase rides the garden's own clock: the emitter bakes the phase into
/// a negative animation delay at every re-emit, so a freeze/reveal
/// resumes the sway exactly where it stood — the strand never even
/// stutters, let alone disappears.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SeaweedStrand {
    pub id: u64,
    /// The root x, in the surface's local CSS px — FIXED at plant time
    /// and immune to every later resize (the report's own rule).
    pub root_x: f32,
    /// The blade height, 34–88 px (the v0.9.64 report's "random sizes,
    /// small and big" keeps its range).
    pub height: f32,
    /// The strand's palette index — 70% of the strands keep the theme's
    /// default colour (index 0), 30% a varied entry (a v0.9.68 field
    /// report: "برای علف‌ها ۷۰ درصدشان رنگ عادی تم رو داشته باشن").
    pub colour: u8,
    /// The prevailing lean the blade settles into (a few degrees off
    /// vertical, the current it grows in).
    pub lean_deg: f32,
    /// The sway amplitude around the lean, 4–9° each way.
    pub sway_amplitude_deg: f32,
    /// ONE sway leg in seconds (3.6–8.5); the CSS alternates direction,
    /// so a full back-and-forth takes two legs.
    pub sway_secs: f32,
    /// The resting peak opacity (the strand fades in to this once, then
    /// holds it for its whole life).
    pub peak_opacity: f32,
}

/// v0.9.68: the FISH colour roll — 40% of the fish keep the theme's
/// DEFAULT colour (palette entry 0), the rest spread uniformly across
/// the nine varied entries (a field report: "از روی تمی که هست رنگ‌های
/// مختلف بگیرن، هر ماهی رنگ خودشو داشته باشه ولی ۴۰ درصد ماهی‌ها رنگ
/// دیفالت تم رو داشته باشن").
fn fish_colour(rng: &mut PetalRng) -> u8 {
    if rng.chance(0.40) {
        0
    } else {
        1 + (rng.next_u64() % (PetalPalette::COLOURS as u64 - 1)) as u8
    }
}

/// v0.9.68: the SEAWEED colour roll — 70% of the strands keep the
/// theme's default colour, 30% a varied entry (the same field report's
/// own split for the garden).
fn seaweed_colour(rng: &mut PetalRng) -> u8 {
    if rng.chance(0.70) {
        0
    } else {
        1 + (rng.next_u64() % (PetalPalette::COLOURS as u64 - 1)) as u8
    }
}

/// v0.9.68: plant ONE strand — the stratified spread: the usable width
/// divides into `count` slots and the strand roots inside its own slot
/// (15%–85% of the slot, jittered), so the fixed per-surface count (2 on
/// the Sidebar island, 3 on the content panel) never reads as a crowd
/// and no two strands share a root. The blade height keeps the v0.9.64
/// report's own range ("random sizes, small and big"), the sway draws
/// its own lean, amplitude and leg length, and the colour rolls the
/// garden's 70/30 split.
fn plant_seaweed(
    id: u64,
    rng: &mut PetalRng,
    geometry: &PetalGeometry,
    slot: usize,
    count: usize,
) -> SeaweedStrand {
    let inset = geometry.inset_x;
    let usable = (geometry.width - 2.0 * inset).max(0.0);
    let slot_width = usable / (count.max(1) as f32);
    let slot_lo = inset + slot_width * slot as f32;
    let root_x = rng.between(slot_lo + slot_width * 0.15, slot_lo + slot_width * 0.85);
    SeaweedStrand {
        id,
        root_x,
        height: rng.between(34.0, 88.0),
        colour: seaweed_colour(rng),
        lean_deg: rng.sign() * rng.between(1.0, 6.0),
        sway_amplitude_deg: rng.between(4.0, 9.0),
        sway_secs: rng.between(3.6, 8.5),
        peak_opacity: rng.between(0.50, 0.75),
    }
}

/// v0.9.68: bake ONE strand's whole perennial life into the CSS custom
/// properties the garden's own rules read (`.seaweed-perennial` anchors
/// the outer span, `petal-sway-perennial` + `seaweed-wake` animate the
/// blade — see main.css). The sway delay is the garden clock's phase
/// modulo the strand's full cycle (two legs — the CSS alternates), so a
/// re-emitted strand resumes mid-sway; the wake duration collapses to
/// zero once the strand has woken, so it never fades in twice.
fn seaweed_css(
    strand: &SeaweedStrand,
    clock: Duration,
    woken: bool,
    palette: &PetalPalette,
) -> String {
    let cycle = 2.0 * strand.sway_secs;
    let phase = clock.as_secs_f32().rem_euclid(cycle);
    let mut css = String::with_capacity(256);
    let _ = write!(
        css,
        "--rootx:{:.1}px;--size:{:.1}px;--fill:{};--glow:{};--swaymin:{:.1}deg;--swaymax:{:.1}deg;--swayd:{:.2}s;--swaydelay:-{:.3}s;--peak:{:.2};--waked:{}s;",
        strand.root_x,
        strand.height,
        palette.fill(strand.colour),
        palette.glow(strand.colour),
        strand.lean_deg - strand.sway_amplitude_deg,
        strand.lean_deg + strand.sway_amplitude_deg,
        strand.sway_secs,
        phase,
        strand.peak_opacity,
        if woken { 0.0 } else { 1.6 },
    );
    css
}

/// v0.9.100: the SNOWBANK — the settled snow a snowstorm leaves at the
/// bottom of the surface (the report: «کف برنامه هم برفی عه یعنی یکم
/// برف نشسته»). Not a flight at all: one full-width bank per surface,
/// planted the moment the Snow family's STORMY mood settles in and
/// melted away (a slow fade over its own countdown) once the sky
/// calms. The bank's DEPTH and the melt's length are drawn once at
/// planting; the span renders through the `.snowbank` anchor (never
/// the `petal-fall` waypoint flight) whose `snowbank-settle` /
/// `snowbank-melt` keyframes grow it in and wash it out.
/// v0.9.103: the bank is a LANDING now, not just a look (the report:
/// «باید دونه های برف بیان روی این تیکه و بیشنن») — the flakes land
/// ON its surface (see `spawn_snow`'s `bank_depth` draw) and every
/// landing deepens the drift a hair (`grow`, capped at `MAX_DEPTH`),
/// so the pile visibly builds while the storm pours.
#[derive(Clone, Copy, Debug)]
pub struct Snowbank {
    /// The span id (the emitter's own `next_id` draw).
    pub id: u64,
    /// The bank's settled depth in px (drawn at planting — every
    /// storm leaves its own amount; v0.9.103: the landings may pile
    /// it deeper afterwards, never past `MAX_DEPTH`).
    depth: f32,
    /// The melt's total length (drawn at planting; the countdown
    /// below rides it).
    melt_secs: f32,
    /// None while the bank STANDS (the storm holds); Some(countdown)
    /// while it MELTS — the emitter's own dt drives it down and the
    /// span leaves at zero.
    pub melt_in: Option<Duration>,
}

impl Snowbank {
    /// How long a fresh bank takes to settle in (the grow animation's
    /// own beat — a slow build, never a pop).
    const SETTLE_SECS: f32 = 9.0;
    /// The depth band — «یکم برف نشسته»: a little snow, 14–30 px.
    const DEPTH: (f32, f32) = (14.0, 30.0);
    /// The melt length band — a gentle thaw, 5–8 s.
    const MELT_SECS: (f32, f32) = (5.0, 8.0);
    /// v0.9.103: the pile's CEILING — the landings may deepen the
    /// drift, but a Sakura bank stays «یکم برف نشسته», a low drift,
    /// never a wall. The cap also parks the growth maths: once the
    /// depth saturates, `grow` answers false and the span rewrites
    /// stop, so the write-once discipline resumes untouched.
    const MAX_DEPTH: f32 = 48.0;

    /// Plant a fresh bank under a young storm.
    pub fn settle(id: u64, rng: &mut PetalRng) -> Self {
        Self {
            id,
            depth: rng.between(Self::DEPTH.0, Self::DEPTH.1),
            melt_secs: rng.between(Self::MELT_SECS.0, Self::MELT_SECS.1),
            melt_in: None,
        }
    }

    /// The storm left — begin the melt (the span rebakes once, into
    /// its melting css).
    pub fn begin_melt(&mut self, rng: &mut PetalRng) {
        self.melt_secs = rng.between(Self::MELT_SECS.0, Self::MELT_SECS.1);
        self.melt_in = Some(Duration::from_secs_f32(self.melt_secs));
    }

    /// The storm returned mid-melt — the bank settles back in.
    pub fn cancel_melt(&mut self) {
        self.melt_in = None;
    }

    /// v0.9.103: one flake touched down ON the standing bank — the
    /// pile deepens a hair («بیشنن»). Returns whether the depth moved
    /// (a saturated bank answers false, so the caller skips the span
    /// rewrite and the cache never churns past the cap).
    pub fn grow(&mut self, rng: &mut PetalRng) -> bool {
        if self.depth >= Self::MAX_DEPTH {
            return false;
        }
        self.depth = (self.depth + rng.between(0.06, 0.22)).min(Self::MAX_DEPTH);
        true
    }

    /// The bank's whole rendered span — the `.snowbank` anchor plus
    /// the css its rules read (`--depth` the settled depth, `--grow`
    /// the settle-in beat, `--melt` the melt's own length when the
    /// thaw is running). v0.9.104: the span also bakes the palette's
    /// BANK INK (`--bank-ink`) — the drift paints through the
    /// theme-derived ink lifted toward white, so it reads as snow on
    /// the light themes too (the raw weather ink at the bank's alphas
    /// painted a black mass on the white canvas).
    pub fn span(&self, palette: &PetalPalette) -> PetalSpan {
        let mut css = String::with_capacity(128);
        let _ = write!(
            css,
            "--depth:{:.1}px;--grow:{:.1}s;--bank-ink:{};",
            self.depth,
            Self::SETTLE_SECS,
            palette.bank_ink(),
        );
        if self.melt_in.is_some() {
            let _ = write!(css, "--melt:{:.1}s;", self.melt_secs);
        }
        PetalSpan {
            id: self.id,
            kind: WaterfallKind::Snow,
            meteor: false,
            fish: false,
            lightning: false,
            perennial: false,
            snowbank: true,
            css,
        }
    }
}

/// v0.9.54: one blinking STAR or METEOR — the Blink family's spawn (a
/// field report: "one blink — things like stars and meteors light up
/// and go out at random places across the screen, randomly"). A star
/// (the common case, ≈78% of the draws) picks a random position ANYWHERE
/// inside the surface and holds it for its whole short life: the very
/// opacity arc the blossoms ride IS the blink (fade in, shine, fade
/// out), and the wider scale wobble swells the twinkle. The rarer
/// METEOR (≈22%, riding to ~24% in v0.9.62 — a field report: "raise the
/// meteors ten percent") streaks diagonally across the upper half —
/// since v0.9.62 for a RANDOM 1–3 s lifetime (a field report:
/// "randomise their lifetime between one and three seconds"), the
/// streak's own cruise instead of the old sub-second flash: the baked
/// CONSTANT rotation points the CSS tail exactly
/// opposite the travel direction, so the bright head leads and the
/// streak smokes behind it for the whole flight.
pub fn spawn_blink(
    id: u64,
    rng: &mut PetalRng,
    geometry: &PetalGeometry,
    profile: MotionProfile,
) -> PetalMotion {
    // v0.9.62: the meteor draw rides 22%→24% (+10% of the draws — a
    // field report: "raise the meteors ten percent").
    let meteor = rng.chance(0.24);
    let inset = geometry.inset_x;
    let usable_max = (geometry.width - inset).max(inset);
    // The blink life is a small fraction of a blossom's flight — the
    // star lives ~1.4–2.5 s under Normal (~2.1–3.1 s under Reduced); the
    // meteor lives its own RANDOM 1–3 s (v0.9.62: a field report asked
    // for exactly that spread).
    let (start, end, control1, control2, duration, flight_angle) = if meteor {
        let start_x = rng.between(inset, usable_max);
        let start_y = rng.between(0.04 * geometry.height, 0.42 * geometry.height);
        let dir = rng.sign();
        let travel_x = dir * rng.between(0.16, 0.34) * geometry.width;
        let travel_y = rng.between(0.10, 0.26) * geometry.height;
        let end_x = (start_x + travel_x).clamp(inset, usable_max);
        let end_y = (start_y + travel_y).min(0.96 * geometry.height);
        // The streak's legs are straight-ish — a meteor flies its own
        // line, never a curve.
        (
            (start_x, start_y),
            (end_x, end_y),
            (
                start_x + (end_x - start_x) * 0.3,
                start_y + (end_y - start_y) * 0.3,
            ),
            (
                start_x + (end_x - start_x) * 0.7,
                start_y + (end_y - start_y) * 0.7,
            ),
            // v0.9.62: the meteor's RANDOM 1–3 s lifetime — the streak's
            // own calm cruise (a field report: "randomise their lifetime
            // between one and three seconds").
            rng.between(1.0, 3.0),
            travel_y.atan2(end_x - start_x).to_degrees(),
        )
    } else {
        let x = rng.between(inset, usable_max);
        let y = rng.between(0.05 * geometry.height, 0.95 * geometry.height);
        // The star never travels — the control points carry a ±2.5px
        // jitter so the Bézier is essentially the one point.
        (
            (x, y),
            (x, y),
            (x + rng.between(-2.5, 2.5), y + rng.between(-2.5, 2.5)),
            (x + rng.between(-2.5, 2.5), y + rng.between(-2.5, 2.5)),
            rng.between(
                profile.flight_secs.0 / 6.0,
                profile.flight_secs.1 / 6.0,
            ),
            0.0,
        )
    };
    let easing = if meteor {
        match rng.next_u64() % 2 {
            0 => PetalEasing::Linear,
            _ => PetalEasing::EaseOut,
        }
    } else {
        match rng.next_u64() % 2 {
            0 => PetalEasing::SoftSine,
            _ => PetalEasing::EaseInOut,
        }
    };
    let (rotation_start, glyph_size, peak_opacity, fade_in_end) = if meteor {
        // The meteor's streak body is drawn along its own +x and the
        // CSS tail gradient fades toward +x — rotating by the travel
        // angle plus 180° points the bright head along the flight and
        // the tail exactly behind it, for the whole flight (the spin
        // stays constant: rotation_total is zero, no flutter).
        (
            flight_angle + 180.0,
            rng.between(2.0, 3.5),
            rng.between(0.66, 0.95),
            rng.between(0.06, 0.16),
        )
    } else {
        // The star is a round dot — rotation is meaningless, and the
        // slower fade-in builds the blink.
        (
            0.0,
            rng.between(2.5, 5.0),
            rng.between(0.66, 1.0),
            rng.between(0.16, 0.34),
        )
    };

    PetalMotion {
        id,
        kind: WaterfallKind::Blink,
        meteor,
        fish: false,
        lightning: false,
        impact: None,
        start,
        end,
        control1,
        control2,
        duration_secs: duration,
        easing,
        rotation_start,
        rotation_total: 0.0,
        flutter_amplitude: 0.0,
        flutter_cycles: 0.0,
        flutter_phase: 0.0,
        // Stars twinkle through opacity and scale alone — the whole
        // sway family stays out of the Blink draw.
        sway_h: 0.0,
        sway_h2: 0.0,
        sway_v: 0.0,
        sway_cycles: 0.0,
        sway_cycles2: 0.0,
        sway_phase: 0.0,
        sway_phase2: 0.0,
        // The twinkle swell: a wider, gentler wobble than a blossom's.
        scale_base: rng.between(0.80, 1.25),
        scale_wobble: rng.between(0.06, 0.18),
        scale_cycles: rng.between(0.5, 1.5),
        glyph_size,
        peak_opacity,
        fade_in_end,
        colour: (rng.next_u64() % PetalPalette::COLOURS as u64) as u8,
    }
}

/// The cubic Bézier point at parameter `t`.
fn cubic_bezier(
    start: (f32, f32),
    control1: (f32, f32),
    control2: (f32, f32),
    end: (f32, f32),
    t: f32,
) -> (f32, f32) {
    let u = 1.0 - t;
    let a = u * u * u;
    let b = 3.0 * u * u * t;
    let c = 3.0 * u * t * t;
    let d = t * t * t;
    (
        a * start.0 + b * control1.0 + c * control2.0 + d * end.0,
        a * start.1 + b * control1.1 + c * control2.1 + d * end.1,
    )
}

fn smooth_step(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The control plane the shell hands the midground each render: the
/// resolved mode, the island's on-screen state (the narrow auto-hide and
/// the wide collapse, both with their peek/pin reveals), the UI scale the
/// geometry mapping needs, and the theme-derived palette. It flows to the
/// emitter through a NON-reactive mailbox, so prop changes never restart
/// the tick loop — they wake, freeze, re-profile or re-tint the live
/// emitter instead (a restart would wipe the flying population on every
/// hover peek).
#[derive(Clone, Debug, PartialEq)]
pub struct PetalControl {
    pub mode: PetalMotionMode,
    /// v0.9.54: the ANIMATION FAMILY this surface's waterfall flies —
    /// the persisted `waterfall_animation` choice, one paint for BOTH
    /// waterfall surfaces (the sidebar island's and the content
    /// panel's): they are one waterfall system.
    pub kind: WaterfallKind,
    /// Whether the island is on screen (hidden/collapsed panels freeze).
    pub shown: bool,
    pub ui_scale: f32,
    pub palette: PetalPalette,
    /// v0.9.46: which of the two blossom surfaces this emitter serves —
    /// the Sidebar island's midground or the content panel's midground.
    /// It only picks the geometry mapping; everything else is identical.
    pub surface: PetalSurface,
    /// v0.9.46: the CONTENT emitter's geometry input — whether the
    /// sidebar island currently occupies the flow (250px + its two float
    /// gaps); every hidden state leaves the content the whole viewport.
    /// Unused by the Sidebar surface.
    pub sidebar_in_flow: bool,
}

impl Default for PetalControl {
    fn default() -> Self {
        Self {
            mode: PetalMotionMode::Normal,
            kind: WaterfallKind::Flower,
            shown: true,
            ui_scale: 1.0,
            palette: PetalPalette::default(),
            surface: PetalSurface::Sidebar,
            sidebar_in_flow: true,
        }
    }
}

/// v0.9.68: TEN colour variations derived from the resolved theme tokens
/// (Primary, Secondary, Label) — never a per-theme hardcode, never a
/// theme-name branch: every catalogue entry and both appearances ride the
/// same resolver output. Entry 0 is the theme's DEFAULT colour (the
/// primary token verbatim) — the fish roll keeps it 40% of the time and
/// the seaweed garden 70% (the field report's own splits); entries 1–9
/// spread the variety: the four historical mixes plus five HUE-SHIFTED
/// derivatives of the theme's own tokens (±28°/±55° of the primary, +36°
/// of the secondary, −36° of the primary–secondary blend), so a light
/// AND a dark theme both read as "many colours, all from this theme".
/// Each entry also carries its subtle text glow.
/// v0.9.104: the palette also owns the WEATHER INK — the ONE ink every
/// weather surface that must not vanish (the snowflake, the settle
/// bloom, the storm's bolt) paints through. The retired v0.9.103
/// CSS-side mix (`--snow-ink: 80% white + 20% --text`) could not ask
/// the theme resolver for contrast, and 80% white stayed near-white
/// on the light canvases — the report's «انیمیشن برف توی تم سفید
/// نامرئیه» AGAIN. The petals' own recipe fixes it (the report:
/// «برای سیستم تم میتونی از انیمیشن گلبرگ ها الهام بگیری»): the ink
/// is DERIVED IN RUST from the theme's own resolved tokens — the TEXT
/// ink (the very colour the theme draws its own words with, already
/// contrast-guaranteed ≥ 4.5:1 against every surface by the core
/// resolver) blended with a whisper of the SECONDARY hue, so a DARK
/// theme keeps its near-white snow while a LIGHT theme gets a deep
/// slate ink that reads plainly on the white canvas. Rust bakes it
/// into every weather span exactly like `--fill` — no CSS-side colour
/// arithmetic on the weather path at all. The palette also carries
/// the BANK INK — the same weather ink lifted toward white
/// (`BANK_INK_LIFT`): the dark themes' bank keeps its beloved white
/// drift while the light themes' drift lands on a readable MID tone
/// (the raw slate ink at the bank's alphas read as a black mass on
/// the white canvas — the first v0.9.104 cut's own field check).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct PetalPalette {
    fill: [String; Self::COLOURS],
    glow: [String; Self::COLOURS],
    /// v0.9.104: the WEATHER INK — the theme's own text ink with a
    /// whisper of its secondary hue (see the struct docs). Empty only
    /// on the `Default` placeholder (the CSS fallback `var(--text)`
    /// covers it); every live palette resolves it from the tokens.
    weather_ink: String,
    /// v0.9.104: the BANK INK — the weather ink lifted toward white
    /// (the settled drift reads as SNOW, not as a dark mass, on both
    /// appearances). Same placeholder rules as the weather ink.
    bank_ink: String,
}

impl PetalPalette {
    /// The palette's own width — every uniform roll (`% COLOURS`) and
    /// every varied-entry roll (`1 + % (COLOURS − 1)`) derives from it.
    pub const COLOURS: usize = 10;

    /// The share of the theme's SECONDARY hue folded into the weather
    /// ink — enough to carry the theme's mood (a violet whisper on the
    /// violet themes), never enough to leave the "snow reads white on
    /// dark / slate on light" contract (the report: «رنگ قطره ها و
    /// اینجور چیزا رو از تم بگیره»).
    pub const WEATHER_INK_HUE_SHARE: u8 = 18;

    /// v0.9.104: how far the BANK INK lifts the weather ink toward
    /// white — the drift keeps its snow read on BOTH appearances: the
    /// dark themes' near-white ink stays near-white (a touch brighter,
    /// still the beloved drift) while the light themes' deep slate
    /// lands on a soft readable MID tone (the raw ink painted the
    /// light-theme bank as a black mass — the field check's own
    /// «انگار پشتش مشکیه» all over again, from the other side).
    pub const BANK_INK_LIFT: u8 = 40;

    pub fn from_tokens(primary: &str, secondary: &str, label: &str, text: &str) -> Self {
        let p = parse_hex(primary);
        let s = parse_hex(secondary);
        let l = parse_hex(label);
        let blend_ps = mix(p, s, 50);
        let roles = [
            p,                             // 0 — the theme default
            s,                             // 1 — the secondary
            blend_ps,                      // 2 — the historical mixes
            mix(s, l, 45),                 // 3
            mix(p, l, 62),                 // 4
            hue_shift(p, 28.0),            // 5 — hue-shifted primaries
            hue_shift(p, -28.0),           // 6
            hue_shift(s, 36.0),            // 7 — a hue-shifted secondary
            hue_shift(p, 55.0),            // 8
            hue_shift(blend_ps, -36.0),    // 9 — a hue-shifted blend
        ];
        let mut fill = [const { String::new() }; Self::COLOURS];
        let mut glow = [const { String::new() }; Self::COLOURS];
        for (index, rgb) in roles.iter().enumerate() {
            fill[index] = format!("#{:02X}{:02X}{:02X}", rgb.0, rgb.1, rgb.2);
            glow[index] = format!("0 0 6px rgba({},{},{},.32)", rgb.0, rgb.1, rgb.2);
        }
        // v0.9.104: the WEATHER INK — the theme's text ink (already
        // contrast-resolved against every surface) with the secondary's
        // hue whispered in. Dark themes: near-white stays near-white.
        // Light themes: the near-black text keeps the ink plainly
        // visible on the white canvas.
        let ink = mix(parse_hex(text), s, Self::WEATHER_INK_HUE_SHARE);
        // v0.9.104: the BANK INK — the same ink lifted toward white
        // (`BANK_INK_LIFT`): the settled drift reads as SNOW on both
        // appearances, never as a dark mass on the light canvas.
        let bank = mix(ink, (255, 255, 255), Self::BANK_INK_LIFT);
        Self {
            fill,
            glow,
            weather_ink: format!("#{:02X}{:02X}{:02X}", ink.0, ink.1, ink.2),
            bank_ink: format!("#{:02X}{:02X}{:02X}", bank.0, bank.1, bank.2),
        }
    }

    pub fn fill(&self, index: u8) -> &str {
        &self.fill[(index as usize) % Self::COLOURS]
    }

    pub fn glow(&self, index: u8) -> &str {
        &self.glow[(index as usize) % Self::COLOURS]
    }

    /// v0.9.104: the WEATHER INK — the one theme-derived colour every
    /// must-not-vanish weather surface paints through (the flake, the
    /// settle bloom, the storm's bolt). Baked into the spans by
    /// `petal_css` exactly like `--fill`.
    pub fn weather_ink(&self) -> &str {
        &self.weather_ink
    }

    /// v0.9.104: the BANK INK — the weather ink lifted toward white
    /// (`BANK_INK_LIFT`), the tone the settled snowbank paints through
    /// so the drift reads as snow on both appearances. Baked into the
    /// bank's own span.
    pub fn bank_ink(&self) -> &str {
        &self.bank_ink
    }

    /// The whole variation set (the preview tooling dump rides this).
    /// v0.9.43: the dump test is their ONE caller, so they compile only
    /// under `cfg(test)` — release builds never carry the dead pair.
    #[cfg(test)]
    pub fn fill_string(&self) -> [&str; Self::COLOURS] {
        std::array::from_fn(|index| self.fill(index as u8))
    }

    /// The whole glow set (the preview tooling dump rides this).
    #[cfg(test)]
    pub fn glow_string(&self) -> [&str; Self::COLOURS] {
        std::array::from_fn(|index| self.glow(index as u8))
    }
}

/// v0.9.53: one RENDERED blossom — its identity plus the whole flight
/// baked into CSS custom properties. The span list is written ONLY when
/// the population changes; the CSS keyframes in main.css
/// (`petal-fall` + `petal-spin`) interpolate between the eleven baked
/// waypoints on the compositor, so no per-frame inline style exists any
/// more.
#[derive(Clone, Debug, PartialEq)]
pub struct PetalSpan {
    pub id: u64,
    /// v0.9.54: the animation family this member flies — the renderer
    /// picks the span's look (the blossom glyph / the bubble core / the
    /// star or the meteor streak) from it.
    pub kind: WaterfallKind,
    /// The Blink family's meteor flag — a streak rather than a star.
    pub meteor: bool,
    /// v0.9.62: the Ocean family's fish flag — a swimming cruiser
    /// rather than a rising bubble. False for every other family.
    pub fish: bool,
    /// v0.9.97: the Rain family's LIGHTNING flag — a full-surface
    /// flash: the outer span swaps to the `.petal-lightning` anchor
    /// (never the `petal-fall` waypoint flight) and the body paints
    /// the bolt. False for every other member.
    pub lightning: bool,
    /// v0.9.68: the PERENNIAL GARDEN flag — this span is a seaweed
    /// strand, not a transient flight: the renderer swaps the outer
    /// span's class to the bottom-anchored `.seaweed-perennial` anchor
    /// (never the `petal-fall` waypoint flight) and the body to the
    /// looping blade. False for every member of the spawn stream.
    pub perennial: bool,
    /// v0.9.100: the SNOWBANK flag — this span is the storm's settled
    /// snow at the bottom of the surface, not a transient flight: the
    /// renderer swaps the outer span's class to the bottom-anchored
    /// `.snowbank` anchor (never the `petal-fall` waypoint flight) and
    /// the body paints nothing (the bank is its own layered gradient).
    /// False for every member of the spawn stream.
    pub snowbank: bool,
    pub css: String,
}

/// The number of waypoints each blossom's flight is baked into — the
/// keyframes in main.css interpolate at every 10% of the flight
/// (0%, 10%, …, 100%), which keeps the Bézier curve, the sway waves, the
/// flutter, the size envelope and the opacity arc all legible while the
/// style string stays small enough to emit once per blossom.
pub const PETAL_WAYPOINTS: usize = 11;

/// v0.9.100→v0.9.102: the IMPACT fractions — the share of a weather
/// member's whole flight at which its trajectory reaches the LANDING
/// point (the remaining share funds the impact window: the anchor
/// holds at the landing while the body vanishes and the impact child
/// plays). v0.9.101 tightened both windows by exactly 20% (the
/// report: «خود انیمیشن ایمکت ۲۰ درصد سریع تر باید باشه»). v0.9.102
/// re-pins both fractions ONTO THE TEN-PERCENT WAYPOINT GRID (the
/// report: «یکم قبل اینکه انیمیشن فریم ایمکت پخش بشه قطره ی بارون
/// یا برف کند میشه»): the v0.9.101 fractions (5/6 ≈ 0.833, 45/49 ≈
/// 0.918) fell BETWEEN waypoints, so the last baked leg crawled the
/// droplet the final stretch at a fraction of its fall speed while
/// the ripple was already blooming — the pre-impact brake the report
/// saw. Rain now lands exactly at the 80% waypoint (the 90% and 100%
/// waypoints hold the landing) and snow at the 90% one (the 100%
/// waypoint holds) — the last MOVING leg ends precisely at the
/// landing, so the body arrives at full fall speed and the impact
/// starts on the very same frame. The impact's own visible speed is
/// untouched: `petal_css` bakes `--idur` as the ripple's own length
/// (0.2× the fall for rain, 4/45× the fall for snow — bit-for-bit
/// the approved v0.9.101 timings), decoupled from the anchor's now
/// slightly longer held tail, which only funds the cull while the
/// body is already gone.
pub const IMPACT_RAIN: f32 = 0.8;
pub const IMPACT_SNOW: f32 = 0.9;

/// v0.9.97→v0.9.100: one falling RAIN DROPLET — the Rain family's
/// stream member. The droplet enters from the invisible band ABOVE the
/// top edge at a random x across the whole usable width, falls
/// near-straight with the shared WIND's slant, and its flight is FAST
/// — a fixed 0.16 slice of the profile's own flight window (roughly
/// 1.4–2.4 s of fall under Normal). The fall speed is the SAME in
/// every mood (the report is explicit: «سرعتش فرقی با بقیه ی حالت
/// ها نداره ولی حجمشون کمه» — the mood owns the VOLUME, never the
/// speed); the storm's extra violence arrives through the fuller
/// stream, the gustier wind and the lightning instead.
/// v0.9.100: the IMPACT — the droplet now LANDS (never exits below
/// the floor) and bursts into a small expanding ripple: the flight's
/// own duration funds the impact window (the trajectory reaches its
/// landing point at `IMPACT_RAIN` of the whole flight and HOLDS there
/// through the rest while the body vanishes and the `.petal-splash`
/// child plays — see `petal_css`'s impact baking and main.css's
/// `raindrop-vanish` / `rain-splash` keyframes). v0.9.101: the landing
/// is drawn ANYWHERE on the GROUND — the bottom fifth of the surface
/// (`PetalGeometry::ground_band`), so the ripples spread across the
/// floor instead of hugging the bottom edge. v0.9.102: the landing
/// sits exactly ON the 80% waypoint (no pre-impact crawl — the report:
/// «باید بارون بیاد یه جا رسید یه نقطه درجا ناپدید بشه بعد انیمشن
/// ایمپکت نشون داده بشه») and the entry fade is a FIXED ~0.1–0.2 s
/// window, never a share of the fall — the streak reads as entering
/// from the very top edge, not materialising mid-surface
/// («همیشه باید بالاترین نقطه ی برنامه اسپان بشن»).
fn spawn_rain(
    id: u64,
    rng: &mut PetalRng,
    geometry: &PetalGeometry,
    profile: MotionProfile,
    wind_lean: f32,
) -> PetalMotion {
    // v0.9.99: rain falls EVERYWHERE — the full usable width, not the
    // blossom's upper-right source band (a shower that only falls on
    // one side reads as a leak, not weather).
    let inset = geometry.inset_x;
    let start_x = rng.between(inset, (geometry.width - inset).max(inset));
    let start_y = -rng.between(geometry.spawn_above_min, geometry.spawn_above_max);
    // The wind: the shared sky's live lean carried by every droplet
    // in the air, plus a small per-droplet jitter (also baked into the
    // streak's rotation so the body points along its own travel).
    let wind = wind_lean + rng.between(-4.0, 4.0);
    let end_x = (start_x + wind).clamp(-0.08 * geometry.width, 1.08 * geometry.width);
    // v0.9.101: the drop lands ON THE GROUND — the bottom fifth of the
    // surface (the report's own «از پایین پایین برنامه تا ۲۰ درصد
    // فضا رو به بالا رو زمین»), the hover drawn UNIFORMLY across the
    // whole band so the ripples spread across the floor instead of
    // hugging the very bottom edge (the 1 px floor keeps the lowest
    // ripple readable, never clipped under the edge). The band rides
    // the live measured height — the resize-proof system (see
    // `PetalGeometry::ground_band`).
    let hover = rng.between(1.0, geometry.ground_band().max(2.0));
    let end_y = geometry.height - hover;
    let (control_x_min, control_x_max) = geometry.control_x_bounds();
    let (control_y_min, control_y_max) = geometry.control_y_bounds();
    // The near-straight legs: the Bézier controls sit on the chord, so
    // the drop flies its own line (a raindrop never curves).
    let control1_x = (start_x + (end_x - start_x) * 0.34).clamp(control_x_min, control_x_max);
    let control1_y = (start_y + (end_y - start_y) * 0.34).clamp(control_y_min, control_y_max);
    let control2_x = (start_x + (end_x - start_x) * 0.70).clamp(control_x_min, control_x_max);
    let control2_y = (start_y + (end_y - start_y) * 0.70).clamp(control_y_min, control_y_max);
    // Mostly a constant fall; every third drop gathers a little speed.
    let easing = match rng.next_u64() % 3 {
        0 | 1 => PetalEasing::Linear,
        _ => PetalEasing::EaseIn,
    };
    let lean = (end_x - start_x).atan2(end_y - start_y).to_degrees();
    // v0.9.100: the fall draws its own window, then the impact takes
    // its share — the whole flight is the fall stretched over 0.8, so
    // the fall SPEED itself is bit-for-bit the old draw's. v0.9.106:
    // the shared SPEED LIFT divides the window — every droplet (and
    // every sleet draw the snowstorm mixes in through this arm) falls
    // 35% faster in every mood, exactly the report's «سرعت بارون …
    // ۳۵ درصد بیشتر … توی هر دو حالت».
    let fall_secs = rng.between(profile.flight_secs.0, profile.flight_secs.1) * 0.16
        / WaterfallKind::WEATHER_SPEED_LIFT;
    let duration_secs = fall_secs / IMPACT_RAIN;
    PetalMotion {
        id,
        kind: WaterfallKind::Rain,
        meteor: false,
        fish: false,
        lightning: false,
        impact: Some(IMPACT_RAIN),
        start: (start_x, start_y),
        end: (end_x, end_y),
        control1: (control1_x, control1_y),
        control2: (control2_x, control2_y),
        duration_secs,
        easing,
        // The streak points along its own travel — constant, no spin,
        // no flutter (a raindrop does not tumble).
        rotation_start: lean,
        rotation_total: 0.0,
        flutter_amplitude: 0.0,
        flutter_cycles: 0.0,
        flutter_phase: 0.0,
        sway_h: rng.between(0.6, 3.2),
        sway_h2: rng.between(0.2, 1.4),
        sway_v: 0.0,
        sway_cycles: rng.between(0.7, 1.8),
        sway_cycles2: rng.between(0.4, 1.1),
        sway_phase: rng.between(0.0, 1.0),
        sway_phase2: rng.between(0.0, 1.0),
        scale_base: rng.between(0.9, 1.1),
        scale_wobble: rng.between(0.0, 0.02),
        scale_cycles: rng.between(0.6, 1.2),
        glyph_size: rng.between(7.5, 15.5),
        // v0.9.99: a brighter streak — the v0.9.98 band (0.34–0.68)
        // vanished into the panel on a still frame. v0.9.104: lifted
        // again (0.45–0.85 → 0.55–0.92) — the theme-driven era: the
        // streaks ride the theme's own fills, and the light themes'
        // white canvases washed the low half of the band into faint
        // flecks (the first v0.9.104 cut's field check).
        peak_opacity: rng.between(0.55, 0.92),
        // v0.9.102: the entry fade is a FIXED ~0.10–0.20 s window drawn
        // as a share of THIS droplet's own flight — the retired fraction
        // draw (0.10–0.22 of the fall) left a slow streak materialising
        // well below the top edge on longer falls, which read as drops
        // spawning mid-surface (the report: «الان یهویی از وسط صفحه هم
        // اسپاون میشن»). The fixed window fades the streak in right as
        // it crosses the top edge, so every drop reads as entering from
        // the very top.
        fade_in_end: (rng.between(0.10, 0.20) / duration_secs).min(0.5),
        colour: (rng.next_u64() % PetalPalette::COLOURS as u64) as u8,
    }
}

/// v0.9.97→v0.9.100: one drifting SNOWFLAKE — the Snow family's
/// member (the field report: «برای snow باید اروم و ارامش بخش باشه
/// انگار صبح زمستون باشه که مدرسه نیست همجا بسته اس و تو خونه پشت
/// بنچره ای»). The flake enters from above like a blossom, lands in a
/// normal lane, and takes its time — SMALL, SOFT flakes with a RANDOM
/// fall speed (mostly the calm drift, the occasional quicker flurry)
/// and a RANDOM gentle spin («هم توی سرعت فرود هم سرعت چرخش… معمولا
/// ارومه»).
/// v0.9.100: the flake answers the SHARED SKY's mood — CALM keeps the
/// classic small-soft-slow relaxing flake («حجم کم با سرعت اروم و
/// چرخش های ملایم قشنگ ریلکس»), BALANCED the same, and STORMY flies
/// a proper snowstorm: FASTER flakes («برای برف هم شدید تره سرعتش»),
/// BIGGER ones («خود گلوله های برف یکم بزرگ ترن»), a wider spin, and
/// the shared wind's lean carried into the landing (the blizzard's
/// drift) — plus the dispatcher's ~20% RAIN draws («یه بارون هم همراه
/// برف هست») and the settled SNOWBANK at the bottom of the surface
/// (see `Snowbank`). And every flake LANDS now: its flight funds its
/// own SETTLE window (the trajectory holds at the landing point while
/// the flake fades and the `.petal-settle` bloom plays — the soft
/// impact the report asked for). v0.9.101: the landing is drawn
/// ANYWHERE on the GROUND — the bottom fifth of the surface, the same
/// band the droplets land in (`PetalGeometry::ground_band`) — so the
/// settle blooms spread across the whole floor. v0.9.102: the landing
/// sits exactly ON the 90% waypoint and the drift's easing pool lost
/// its end-decelerating member (the report: «یکم قبل اینکه انیمیشن
/// فریم ایمکت پخش بشه قطره ی بارون یا برف کند میشه … برای برف یکمی
/// فرق میکنه ولی خلاصه اش همونه») — the retired SoftSine flattened
/// its slope to zero at the landing, braking every other flake right
/// before its settle; the pool is Linear / ModulatedDrift now, both
/// carrying a constant-or-better slope through the landing, so the
/// flake drifts in at its own fall speed and the settle takes over
/// the same frame. The entry fade is a FIXED ~0.5–1.1 s window too —
/// the retired fraction draw stretched a slow flake's fade over whole
/// seconds, leaving it invisible near the top and plainly visible
/// only mid-surface (the report: «الان یهویی از وسط صفحه هم اسپاون
/// میشن»). v0.9.103: the flake lands ON THE BANK when one stands —
/// the emitter passes the standing snowbank's live depth down
/// (`bank_depth`), the landing rides the drift's own surface, and
/// every touchdown piles the bank a hair deeper (see `Snowbank::grow`
/// and the emitter's landing-crossing wiring in `advance`).
fn spawn_snow(
    id: u64,
    rng: &mut PetalRng,
    geometry: &PetalGeometry,
    profile: MotionProfile,
    weather: &WeatherState,
    bank_depth: Option<f32>,
) -> PetalMotion {
    let stormy = weather.mood == WeatherMood::Stormy;
    // The snowstorm's sleet: ~1 draw in 5 becomes a rain droplet
    // riding the same wind («یه بارون هم همراه برف هست»). v0.9.103:
    // the sleet keeps the bare GROUND band even under a standing
    // bank — a droplet cuts into the drift's face, a flake sits on
    // it; only the flakes ride the `bank_depth` surface.
    if stormy && rng.chance(0.20) {
        return spawn_rain(id, rng, geometry, profile, weather.wind_lean);
    }
    let start_x = rng.between(geometry.spawn_x0, geometry.spawn_x1);
    let start_y = -rng.between(geometry.spawn_above_min, geometry.spawn_above_max);
    let lane = rng.lane();
    let (lane_lo, lane_hi) = geometry.landing_bounds(lane);
    // v0.9.100: the blizzard's drift — the storm carries the shared
    // wind's lean into the landing (the calm sky keeps the classic
    // lane geometry untouched).
    let lean = if stormy { weather.wind_lean * 0.6 } else { 0.0 };
    let end_x = (rng.between(lane_lo, lane_hi) + lean)
        .clamp(geometry.inset_x - 8.0, geometry.width - geometry.inset_x + 8.0);
    // v0.9.101→v0.9.103: the flake lands ON THE GROUND — the same
    // bottom fifth the droplets land in (the retired lane inset drew
    // every flake into one narrow 24–78 px strip above the floor; the
    // ground band spreads the settle blooms across the whole floor).
    // The 2 px floor keeps the lowest bloom readable; the band rides
    // the live measured height (`PetalGeometry::ground_band` — the
    // resize-proof system). v0.9.103: while a SNOWBANK stands, the
    // landing rides the bank's OWN surface instead — its live depth
    // plus a 1–7 px settle spread, so the bloom sits on the drift's
    // top edge and the pile reads as the flake resting on it (the
    // report: «باید دونه های برف بیان روی این تیکه و بیشنن»); the
    // depth stays inside the ground band at every draw, so the
    // resize-proof contract holds on the bank as well.
    let hover = match bank_depth {
        Some(depth) => depth + rng.between(1.0, 7.0),
        None => rng.between(2.0, geometry.ground_band().max(3.0)),
    };
    let end_y = geometry.height - hover;
    let dx = end_x - start_x;
    let dy = end_y - start_y;
    let (control_x_min, control_x_max) = geometry.control_x_bounds();
    let (control_y_min, control_y_max) = geometry.control_y_bounds();
    let t1 = rng.between(0.20, 0.42);
    let control1_x = (start_x + dx * t1 + rng.between(-0.10, 0.10) * geometry.width)
        .clamp(control_x_min, control_x_max);
    let control1_y = (start_y + dy * rng.between(0.24, 0.46)).clamp(control_y_min, control_y_max);
    let t2 = rng.between(0.62, 0.86);
    let control2_x = (start_x + dx * t2 + rng.between(-0.10, 0.10) * geometry.width)
        .clamp(control_x_min, control_x_max);
    let control2_y = (start_y + dy * rng.between(0.60, 0.88)).clamp(control_y_min, control_y_max);
    // The drift keeps its motion through the landing — v0.9.102: the
    // retired SoftSine arm flattened its slope to zero at progress 1,
    // braking the flake right before its settle bloom (the report:
    // «قطره ی بارون یا برف کند میشه»); the pool is Linear /
    // ModulatedDrift now — a constant fall or a gently breathing one,
    // both still moving at full fall speed into the landing. The
    // drift's own feel is all sine sway, never the easing.
    let easing = match rng.next_u64() % 2 {
        0 => PetalEasing::Linear,
        _ => PetalEasing::ModulatedDrift,
    };
    let sway_scale = geometry.sway_scale() * profile.sway_factor;
    // The RANDOM FALL SPEED — usually the calm drift, every sixth-ish
    // flake a quicker flurry; the STORMY mood shifts the whole window
    // down (the blizzard's flakes genuinely fly faster). v0.9.106: the
    // shared SPEED LIFT divides every window — the calm drift, the
    // quick flurry and the blizzard alike all fall 35% faster, so the
    // RELATIVE feel between the moods keeps its exact old shape.
    let speed_factor = if rng.chance(0.15) {
        rng.between(0.60, 0.95)
    } else if stormy {
        rng.between(0.75, 1.30)
    } else {
        rng.between(1.15, 2.05)
    } / WaterfallKind::WEATHER_SPEED_LIFT;
    // v0.9.100: the settle window follows the fall — the whole flight
    // is the fall stretched over IMPACT_SNOW.
    let fall_secs = rng.between(profile.flight_secs.0, profile.flight_secs.1) * speed_factor;
    let duration_secs = fall_secs / IMPACT_SNOW;
    PetalMotion {
        id,
        kind: WaterfallKind::Snow,
        meteor: false,
        fish: false,
        lightning: false,
        impact: Some(IMPACT_SNOW),
        start: (start_x, start_y),
        end: (end_x, end_y),
        control1: (control1_x, control1_y),
        control2: (control2_x, control2_y),
        duration_secs,
        easing,
        // The RANDOM SPIN — a wide spread from the flakes that barely
        // turn to the ones that wheel through more than half a turn,
        // still never a tumble (the storm's spin runs a little wider).
        rotation_start: rng.between(-70.0, 70.0),
        rotation_total: rng.sign() * if stormy {
            rng.between(10.0, 300.0)
        } else {
            rng.between(6.0, 230.0)
        },
        flutter_amplitude: rng.between(0.0, 6.5),
        flutter_cycles: rng.between(0.4, 2.2),
        flutter_phase: rng.between(0.0, 1.0),
        sway_h: rng.between(10.0, 32.0) * sway_scale,
        sway_h2: rng.between(3.0, 14.0) * sway_scale,
        sway_v: rng.between(3.0, 9.0) * sway_scale * 0.5,
        sway_cycles: rng.between(0.6, 1.4),
        sway_cycles2: rng.between(0.4, 1.0),
        sway_phase: rng.between(0.0, 1.0),
        sway_phase2: rng.between(0.0, 1.0),
        scale_base: rng.between(0.92, 1.14),
        scale_wobble: rng.between(0.01, 0.04),
        scale_cycles: rng.between(0.7, 1.5),
        // v0.9.99: smaller, softer — a snowfall, not a ball pit.
        // v0.9.100: the storm's flakes run a little BIGGER («خود
        // گلوله های برف یکم بزرگ ترن»).
        glyph_size: if stormy {
            rng.between(3.5, 7.5)
        } else {
            rng.between(2.5, 5.5)
        },
        // v0.9.104: lifted (0.38–0.72 → 0.52–0.88) — the flakes ride the
        // theme's own ink now, and the light themes' white canvases
        // washed the low half of the retired band into soft smudges
        // (the first v0.9.104 cut's field check); the dark themes keep
        // their soft pale snow — the floor rises, the ceiling stays
        // under the storm's fuller flakes.
        peak_opacity: rng.between(0.52, 0.88),
        // v0.9.102: the entry fade is a FIXED ~0.5–1.1 s window drawn
        // as a share of THIS flake's own flight — the retired fraction
        // draw (0.08–0.18 of the fall) stretched a slow flake's fade
        // over whole seconds (up to ~6 s on the calmest draws), leaving
        // it nearly invisible above the top edge and plainly visible
        // only mid-surface — flakes that "appeared from the middle"
        // (the report: «همیشه باید بالاترین نقطه ی برنامه اسپان بشن»).
        // The fixed window fades each flake in right as it crosses the
        // top edge, whatever its fall length.
        fade_in_end: (rng.between(0.5, 1.1) / duration_secs).min(0.25),
        colour: (rng.next_u64() % PetalPalette::COLOURS as u64) as u8,
    }
}

/// v0.9.97→v0.9.100: one LIGHTNING FLASH — the Rain family's storm
/// event (the report: «طوفانی … گاهی رندوم رعد و برق میزنه»). Not a
/// flight at all: the motion's waypoints are one fixed point (the
/// bolt's x at the top edge) and its duration is under a second; the
/// renderer swaps the outer anchor to `.petal-lightning` (a
/// full-surface flash overlay whose keyframes double-strike) and the
/// body paints the bolt at the baked `--lx`. The emitter draws it with
/// `WaterfallKind::LIGHTNING_CHANCE` while the SHARED SKY's mood is
/// STORMY and its lightning cooldown is armed, and the mode is Normal
/// — never under the Reduced profile (a flash is a vestibular trigger,
/// the reduced-motion cut is the safe one). The retired v0.9.97
/// night-hour window is gone: the storm owns the flash, not the
/// clock.
fn spawn_lightning(id: u64, rng: &mut PetalRng, geometry: &PetalGeometry) -> PetalMotion {
    let x = rng.between(0.12 * geometry.width, 0.88 * geometry.width);
    PetalMotion {
        id,
        kind: WaterfallKind::Rain,
        meteor: false,
        fish: false,
        lightning: true,
        impact: None,
        start: (x, 0.0),
        end: (x, 0.0),
        control1: (x, 0.0),
        control2: (x, 0.0),
        duration_secs: rng.between(0.7, 1.0),
        easing: PetalEasing::Linear,
        rotation_start: 0.0,
        rotation_total: 0.0,
        flutter_amplitude: 0.0,
        flutter_cycles: 0.0,
        flutter_phase: 0.0,
        sway_h: 0.0,
        sway_h2: 0.0,
        sway_v: 0.0,
        sway_cycles: 0.0,
        sway_cycles2: 0.0,
        sway_phase: 0.0,
        sway_phase2: 0.0,
        scale_base: 1.0,
        scale_wobble: 0.0,
        scale_cycles: 0.0,
        glyph_size: 0.0,
        peak_opacity: 1.0,
        fade_in_end: 0.0,
        colour: 0,
    }
}

/// Bake one blossom's whole immutable flight into the CSS custom
/// properties the shared keyframes read (`--p*k*x/--p*k*y/--o*k` for the
/// falling element, `--r*k/--s*k` for the spinning glyph, plus
/// `--d` duration, `--age` negative delay, `--size`, `--fill` and
/// `--glow`). Purely presentational — every number comes from the
/// Rust-owned model, sampled ONCE here at the eleven waypoints.
pub fn petal_css(motion: &PetalMotion, age: Duration, palette: &PetalPalette) -> String {
    // The duration, minus the age already flown (a re-emitted mid-flight
    // blossom resumes exactly where it stopped through the negative delay).
    let age_secs = age.as_secs_f32().clamp(0.0, motion.duration_secs);
    let mut css = String::with_capacity(768);
    let _ = write!(
        css,
        "--d:{:.3}s;--age:-{:.3}s;--size:{:.1}px;--fill:{};--glow:{};",
        motion.duration_secs,
        age_secs,
        motion.glyph_size,
        palette.fill(motion.colour),
        palette.glow(motion.colour),
    );
    // v0.9.97: the lightning flash's bolt x — the only extra variable
    // the `.petal-lightning` anchor's bolt ::before reads (the flash
    // itself is a full-surface overlay; the waypoint block below stays
    // baked but unused, like the seaweed's own anchor).
    if motion.lightning {
        let _ = write!(css, "--lx:{:.1}px;", motion.start.0);
    }
    // v0.9.104: the WEATHER INK — the theme-derived ink baked into
    // every weather span whose surfaces must never vanish on a light
    // canvas: the Snow family's flake/settle and the Rain family's
    // lightning bolt. Derived in Rust from the theme's resolved tokens
    // (the report: «رنگ قطره ها و اینجور چیزا رو از تم بگیره … برای
    // سیستم تم میتونی از انیمیشن گلبرگ ها الهام بگیری») — the same
    // Rust-side palette the blossoms ride, replacing the retired
    // CSS-side `--snow-ink` colour-mix that could not ask the resolver
    // for contrast and left the snow near-white on the light themes.
    // The plain rain streak keeps riding its own `--fill` palette
    // entry (the theme's own accent variations, already
    // contrast-resolved) — the petals' own system.
    if motion.kind == WaterfallKind::Snow || motion.lightning {
        let _ = write!(css, "--weather-ink:{};", palette.weather_ink());
    }
    // v0.9.100→v0.9.102: the IMPACT window — the landing point's delay
    // (minus the age already flown, so a re-emitted mid-impact member
    // resumes inside its ripple) and the impact's OWN length. The
    // body's vanish animation and the impact child's ripple both read
    // them. v0.9.102: `--idur` is DECOUPLED from the anchor's held
    // tail — the grid-aligned landing fractions (0.8 / 0.9) fund a
    // slightly longer held tail than the impact needs, so the ripple
    // keeps its own exact approved length instead of stretching with
    // the tail: rain's ripple stays 0.2× the fall and snow's settle
    // 4/45× the fall, bit-for-bit the v0.9.101 timings (the report
    // asked the impact FASTER, never slower). The tail's extra slack
    // simply pads the cull while the body is already gone.
    if let Some(f_land) = motion.impact {
        let delay = (motion.duration_secs * f_land - age_secs).max(-motion.duration_secs);
        let ripple = match motion.kind {
            // 0.2 × the fall: (fall = duration × 0.8) × 0.2.
            WaterfallKind::Rain => motion.duration_secs * 0.16,
            // 4/45 × the fall: (fall = duration × 0.9) × 4/45.
            _ => motion.duration_secs * 0.08,
        };
        let _ = write!(css, "--idelay:{:.3}s;--idur:{:.3}s;", delay, ripple);
    }
    for k in 0..PETAL_WAYPOINTS {
        let progress = k as f32 / (PETAL_WAYPOINTS - 1) as f32;
        // v0.9.100: an IMPACT member's flight is remapped onto its
        // landing fraction — the trajectory reaches the landing point
        // at `f_land` of the whole flight and HOLDS there through the
        // impact window (every waypoint past the landing repeats it,
        // so the baked legs freeze the anchor on the floor while the
        // body vanishes and the ripple plays). The opacity holds near
        // the peak through the window too: the body and the impact
        // child own their own exits now, so the anchor must not fade
        // them out early (the arc's own fade-out tail is skipped by
        // sampling the opacity no further than the arc's 0.88 mark).
        let waypoint = match motion.impact {
            Some(f_land) => {
                let mapped = (progress / f_land).min(1.0);
                let mut waypoint = motion.sample(mapped);
                waypoint.opacity = motion.sample(mapped.min(0.88)).opacity;
                waypoint
            }
            None => motion.sample(progress),
        };
        let _ = write!(
            css,
            "--p{k}x:{x:.1}px;--p{k}y:{y:.1}px;--o{k}:{o:.3};--r{k}:{r:.1}deg;--s{k}:{s:.3};",
            k = k,
            x = waypoint.x,
            y = waypoint.y,
            o = waypoint.opacity,
            r = waypoint.rotation,
            s = waypoint.scale,
        );
    }
    css
}

/// The hex-token helpers (the same arithmetic the core theme resolver
/// rides, in-crate so the GUI owns its presentation mixes).
fn parse_hex(value: &str) -> (u8, u8, u8) {
    let value = value.trim_start_matches('#');
    if value.len() != 6 {
        return (120, 120, 120);
    }
    let r = u8::from_str_radix(&value[0..2], 16).unwrap_or(120);
    let g = u8::from_str_radix(&value[2..4], 16).unwrap_or(120);
    let b = u8::from_str_radix(&value[4..6], 16).unwrap_or(120);
    (r, g, b)
}

fn mix(a: (u8, u8, u8), b: (u8, u8, u8), weight_b: u8) -> (u8, u8, u8) {
    let w = weight_b as u16;
    let inv = 100 - w;
    (
        ((a.0 as u16 * inv + b.0 as u16 * w + 50) / 100) as u8,
        ((a.1 as u16 * inv + b.1 as u16 * w + 50) / 100) as u8,
        ((a.2 as u16 * inv + b.2 as u16 * w + 50) / 100) as u8,
    )
}

/// v0.9.68: rotate one theme token's HUE by `degrees`, keeping its own
/// saturation and lightness — the palette's extra variety stays
/// theme-derived (a light theme's variants stay light, a dark theme's
/// stay dark) instead of hardcoding a secondary set of "ocean" colours.
fn hue_shift(rgb: (u8, u8, u8), degrees: f32) -> (u8, u8, u8) {
    let (r, g, b) = (
        f32::from(rgb.0) / 255.0,
        f32::from(rgb.1) / 255.0,
        f32::from(rgb.2) / 255.0,
    );
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let lightness = (max + min) / 2.0;
    let span = max - min;
    if span < 1.0e-6 {
        return rgb; // achromatic — a hue rotation is a no-op
    }
    let saturation = if lightness <= 0.5 {
        span / (max + min)
    } else {
        span / (2.0 - max - min)
    };
    let hue_degrees = {
        let segment = if (max - r) < 1.0e-9 {
            // The red-max arm can go negative (g < b) — wrap mod 6 the
            // standard formula's own way, never an ad-hoc +4.
            ((g - b) / span).rem_euclid(6.0)
        } else if (max - g) < 1.0e-9 {
            (b - r) / span + 2.0
        } else {
            (r - g) / span + 4.0
        } * 60.0;
        segment.rem_euclid(360.0)
    };
    let shifted = (hue_degrees + degrees).rem_euclid(360.0);
    // hue -> chroma through the HSL triangle, then back to RGB.
    let chroma = (1.0 - (2.0 * lightness - 1.0).abs()) * saturation;
    let secondary = chroma * (1.0 - ((shifted / 60.0).rem_euclid(2.0) - 1.0).abs());
    let (r1, g1, b1) = match (shifted / 60.0) as u32 {
        0 => (chroma, secondary, 0.0),
        1 => (secondary, chroma, 0.0),
        2 => (0.0, chroma, secondary),
        3 => (0.0, secondary, chroma),
        4 => (secondary, 0.0, chroma),
        _ => (chroma, 0.0, secondary),
    };
    let lift = lightness - chroma / 2.0;
    (
        ((r1 + lift).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((g1 + lift).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((b1 + lift).clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn geometry() -> PetalGeometry {
        PetalGeometry::from_window(1280.0, 800.0, 1.0)
    }

    /// v0.9.100: the weather-forcing batteries' serialisation lock —
    /// the shared sky is ONE global, so two batteries forcing moods in
    /// parallel would race each other's storms. Every test that calls
    /// `weather_force` holds this lock for its whole body.
    static WEATHER_TEST_LOCK: Mutex<()> = Mutex::new(());

    /// v0.9.100: the batteries' own STILL SKY — a balanced mood with a
    /// zero wind and parked clocks, so a spawn's draw answers its own
    /// parameters and never the wall clock.
    fn calm_weather() -> WeatherState {
        WeatherState {
            mood: WeatherMood::Balanced,
            wind_lean: 0.0,
            mood_next: Duration::from_secs(3600),
            wind_next: Duration::from_secs(3600),
            lightning_next: Duration::ZERO,
        }
    }

    #[test]
    fn geometry_maps_the_real_layout_rules() {
        let g = geometry();
        assert_eq!(g.width, 250.0);
        // 800px viewport at scale 1: 800 - 24 = 776 (the probed mapping).
        assert!((g.height - 776.0).abs() < 0.5, "{}", g.height);
        assert_eq!(g.radius, 15.0);
        // The zoom probe mapping: the local height divides by the scale.
        let scaled = PetalGeometry::from_window(1280.0, 800.0, 1.3);
        assert!((scaled.height - (800.0 / 1.3 - 24.0)).abs() < 0.5);
        // v0.9.41: the island's width never steps with the viewport — the
        // retired ≤1080px 190px step is gone (a narrow window auto-hides
        // the panel instead of narrowing it), so every window size carries
        // the same 250px midground box.
        assert_eq!(PetalGeometry::from_window(1000.0, 800.0, 1.0).width, 250.0);
        assert_eq!(PetalGeometry::from_window(860.0, 800.0, 1.0).width, 250.0);
        assert_eq!(PetalGeometry::ISLAND_WIDTH, 250.0);
        assert!(!geometry().is_meaningful() || geometry().height >= 240.0);
    }

    #[test]
    fn spawns_stay_in_the_invisible_band_above_the_island() {
        let g = geometry();
        let mut rng = PetalRng::with_seed(7);
        for _ in 0..100 {
            let motion = spawn_petal(1, &mut rng, &g, NORMAL_PROFILE);
            // 100% above the top boundary: strictly negative Y, within the
            // measured band.
            assert!(motion.start.1 < 0.0, "spawned inside the island");
            assert!(motion.start.1 <= -g.spawn_above_min);
            assert!(motion.start.1 >= -g.spawn_above_max);
            // The horizontal source band.
            assert!(motion.start.0 >= g.spawn_x0 - 0.01);
            assert!(motion.start.0 <= g.spawn_x1 + 0.01);
        }
    }

    #[test]
    fn landing_lanes_follow_the_reference_distribution() {
        let g = geometry();
        let mut rng = PetalRng::with_seed(11);
        let mut left = 0;
        let mut middle = 0;
        let mut right = 0;
        let total = 600;
        let mut seen_x = std::collections::HashSet::new();
        for _ in 0..total {
            let motion = spawn_petal(1, &mut rng, &g, NORMAL_PROFILE);
            // Recover the lane from the landing point.
            let x = motion.end.0;
            if x < g.lane_left.1 {
                left += 1;
            } else if x > g.lane_right.0 {
                right += 1;
            } else {
                middle += 1;
            }
            // Every landing stays inside the usable rounded boundary.
            assert!(x >= g.inset_x - 0.01, "{} below the left bound", x);
            assert!(x <= g.width - g.inset_x + 0.01);
            assert!(motion.end.1 <= g.height - g.bottom_inset_min + 0.01);
            assert!(motion.end.1 >= g.height - g.bottom_inset_max - 0.01);
            seen_x.insert((x * 10.0) as u64);
        }
        // ~44 / ~44 / ~12 within statistical tolerance.
        let share = |count: usize| count as f32 / total as f32;
        assert!(
            (share(left) - 0.44).abs() < 0.05,
            "left lane {}",
            share(left)
        );
        assert!(
            (share(right) - 0.44).abs() < 0.05,
            "right lane {}",
            share(right)
        );
        assert!(
            (share(middle) - 0.12).abs() < 0.05,
            "middle lane {}",
            share(middle)
        );
        // The destinations are not fixed or repeatedly identical.
        assert!(seen_x.len() > total / 2);
    }

    #[test]
    fn trajectories_are_direction_aware_and_bounded() {
        let g = geometry();
        let mut rng = PetalRng::with_seed(13);
        let (control_x_min, control_x_max) = g.control_x_bounds();
        let (control_y_min, control_y_max) = g.control_y_bounds();
        let mut drifted_right = 0;
        let mut drifted_left = 0;
        for _ in 0..200 {
            let motion = spawn_petal(1, &mut rng, &g, NORMAL_PROFILE);
            assert!(motion.control1.0 >= control_x_min && motion.control1.0 <= control_x_max);
            assert!(motion.control2.0 >= control_x_min && motion.control2.0 <= control_x_max);
            assert!(motion.control1.1 >= control_y_min && motion.control1.1 <= control_y_max);
            assert!(motion.control2.1 >= control_y_min && motion.control2.1 <= control_y_max);
            if motion.end.0 > motion.start.0 {
                drifted_right += 1;
            } else {
                drifted_left += 1;
            }
        }
        // Both horizontal directions occur — the lanes carry the travel
        // direction, not a single leftward curve.
        assert!(drifted_right > 0, "no blossom drifts right");
        assert!(drifted_left > 0, "no blossom drifts left");
    }

    #[test]
    fn bezier_paths_are_continuous() {
        let g = geometry();
        let mut rng = PetalRng::with_seed(17);
        for _ in 0..50 {
            let motion = spawn_petal(1, &mut rng, &g, NORMAL_PROFILE);
            let mut previous = cubic_bezier(
                motion.start,
                motion.control1,
                motion.control2,
                motion.end,
                0.0,
            );
            for step in 1..=40 {
                let t = step as f32 / 40.0;
                let point = cubic_bezier(
                    motion.start,
                    motion.control1,
                    motion.control2,
                    motion.end,
                    t,
                );
                let jump = (point.0 - previous.0).hypot(point.1 - previous.1);
                assert!(jump < 80.0, "a discontinuous segment");
                previous = point;
            }
        }
    }

    #[test]
    fn rotation_easing_and_appearance_vary() {
        let g = geometry();
        let mut rng = PetalRng::with_seed(19);
        let mut clockwise = 0;
        let mut profiles = std::collections::HashSet::new();
        let mut colours = std::collections::HashSet::new();
        for _ in 0..300 {
            let motion = spawn_petal(1, &mut rng, &g, NORMAL_PROFILE);
            if motion.rotation_total > 0.0 {
                clockwise += 1;
            }
            let spin = motion.rotation_total.abs();
            assert!(spin >= 95.0 && spin <= 285.0, "spin {}", spin);
            assert!(motion.rotation_start >= -90.0 && motion.rotation_start <= 90.0);
            assert!(motion.flutter_amplitude >= 9.0 && motion.flutter_amplitude <= 28.0);
            assert!(motion.glyph_size >= 15.5 && motion.glyph_size <= 29.5);
            assert!(motion.duration_secs >= 8.5 && motion.duration_secs <= 15.0);
            assert!(motion.peak_opacity >= 0.52 && motion.peak_opacity <= 0.88);
            profiles.insert(motion.easing);
            colours.insert(motion.colour);
        }
        // Both rotational directions, several timing profiles, every
        // palette variation (v0.9.68: ten of them).
        assert!(clockwise > 0 && clockwise < 300);
        assert!(profiles.len() >= 3);
        assert!(colours.len() == PetalPalette::COLOURS);
    }

    #[test]
    fn opacity_stays_visible_and_fades_late() {
        let g = geometry();
        let mut rng = PetalRng::with_seed(23);
        for _ in 0..60 {
            let motion = spawn_petal(1, &mut rng, &g, NORMAL_PROFILE);
            let at = |fraction: f32| motion.sample(fraction).opacity;
            let peak = motion.peak_opacity;
            // Entering: below the peak while fading in.
            assert!(at(motion.fade_in_end * 0.5) < peak);
            // The central journey: mostly visible (never a mid-flight
            // disappearance).
            for fraction in [0.3_f32, 0.45, 0.6, 0.75] {
                assert!(at(fraction) > peak * 0.85, "vanished mid-flight");
            }
            // The final stretch: fading towards its own destination.
            assert!(at(0.95) < peak * 0.3, "no late fade-out");
            assert!(at(0.995) < peak * 0.08);
            // Finished: the emitter's retain rule owns the removal (the
            // expiry cull), the model itself just clamps.
            assert_eq!(at(1.0), 0.0);
        }
    }

    #[test]
    fn the_emitter_caps_spawns_and_culls_finished_blossoms() {
        let g = geometry();
        let mut rng = PetalRng::with_seed(29);
        let mut state = PetalEmitterState::new();
        state.set_geometry(g);
        let palette = PetalPalette::from_tokens("#B48CE8", "#D5ADE0", "#9D97C5", "#EBE7F1");
        let tick = Duration::from_millis(33);
        // Drive far past the longest flight: the population never exceeds
        // the cap and settles into the scheduled stream — and the tick
        // reports a population change exactly when one happened.
        let mut changed_ticks = 0;
        for _ in 0..3000 {
            if state.advance(tick, &mut rng, &palette) {
                changed_ticks += 1;
            }
            assert!(state.petals.len() <= 18, "exceeded the maximum");
        }
        assert!(changed_ticks > 0, "no spawn was ever reported");
        // Fast-forward every survivor past its own duration: all cull,
        // and the cull is REPORTED (the renderer rewrites the span list
        // exactly then).
        for _ in 0..4 {
            assert!(state.advance(Duration::from_secs(20), &mut rng, &palette));
        }
        // Every petal still live after the jump is a post-jump spawn inside
        // its own flight (the retain rule holds the invariant).
        assert!(state
            .petals
            .iter()
            .all(|instance| instance.age.as_secs_f32() < instance.motion.duration_secs));
        // Off parks and clears through set_mode — the SHELL's
        // rendered-mode check (mode_turned) is what reports the rewrite,
        // and the settled emitter itself reports nothing further.
        state.set_mode(PetalMotionMode::Off);
        assert!(state.petals.is_empty());
        assert!(!state.advance(tick, &mut rng, &palette));
        // The span cache mirrors the population exactly.
        assert!(state.span_list().is_empty());
    }

    /// v0.9.46: the content panel's own surface mapping — the width is
    /// the viewport minus the sidebar's flow footprint (the island plus
    /// its two float gaps) while the island is IN the flow, and the whole
    /// viewport in every hidden state; the height runs edge to edge with
    /// no float-gap inset. The content cap scales with the square root of
    /// the width ratio (density, not area).
    #[test]
    fn the_content_surface_maps_the_content_box_and_scales_its_population() {
        let with_sidebar =
            PetalGeometry::for_content(1280.0, 800.0, 1.0, true);
        assert!((with_sidebar.width - (1280.0 - 250.0 - 24.0)).abs() < 0.5);
        assert!((with_sidebar.height - 800.0).abs() < 0.5);
        assert_eq!(with_sidebar.radius, 0.0);
        // Every hidden sidebar state (the manual cloud, the narrow
        // auto-hide) leaves the content the whole viewport width.
        let without_sidebar =
            PetalGeometry::for_content(1280.0, 800.0, 1.0, false);
        assert!((without_sidebar.width - 1280.0).abs() < 0.5);
        // The zoom mapping divides through the UI scale, exactly like the
        // sidebar island's own height.
        let zoomed = PetalGeometry::for_content(1300.0, 910.0, 1.3, true);
        assert!((zoomed.width - (1300.0 / 1.3 - 274.0)).abs() < 0.5);
        assert!((zoomed.height - 910.0 / 1.3).abs() < 0.5);
        // The population cap: a 1056px-wide content surface carries
        // sqrt(1056/250) ≈ 2.06 → clamped to 1.6× the island's 18 —
        // while the island itself (250px) keeps exactly 18.
        let mut rng = PetalRng::with_seed(41);
        let palette = PetalPalette::from_tokens("#B48CE8", "#D5ADE0", "#9D97C5", "#EBE7F1");
        let mut content = PetalEmitterState::new();
        content.set_geometry(without_sidebar);
        for _ in 0..3000 {
            content.advance(Duration::from_millis(33), &mut rng, &palette);
        }
        assert!(
            content.petals.len() <= 29,
            "the content cap is 1.6× the island's 18 (≈29), got {}",
            content.petals.len()
        );
        // The island keeps its own cap — the density never waters the
        // sidebar down or floods it.
        let mut island = PetalEmitterState::new();
        island.set_geometry(geometry());
        for _ in 0..3000 {
            island.advance(Duration::from_millis(33), &mut rng, &palette);
        }
        assert!(island.petals.len() <= 18);
    }

    /// v0.9.53: the CSS FLIGHT BAKING — the whole immutable trajectory
    /// lands in the span's custom properties once, the eleven waypoints
    /// track the model's own sampling arithmetic exactly, and a
    /// mid-flight age becomes the NEGATIVE `--age` delay that resumes a
    /// re-emitted blossom exactly where it stopped. (The v0.9.46 swing
    /// test that lived here — the window-shake physics — is retired with
    /// the physics itself.)
    #[test]
    fn the_flight_bakes_to_css_waypoints_that_track_the_model() {
        let g = geometry();
        let mut rng = PetalRng::with_seed(43);
        let palette = PetalPalette::from_tokens("#B48CE8", "#D5ADE0", "#9D97C5", "#EBE7F1");
        let motion = spawn_petal(7, &mut rng, &g, NORMAL_PROFILE);

        // A fresh blossom: full duration, no age offset.
        let css = petal_css(&motion, Duration::ZERO, &palette);
        assert!(css.contains(&format!("--d:{:.3}s;--age:-0.000s;", motion.duration_secs)));
        assert!(css.contains(&format!("--size:{:.1}px;", motion.glyph_size)));
        assert!(css.contains(&format!("--fill:{};", palette.fill(motion.colour))));
        assert!(css.contains(&format!("--glow:{};", palette.glow(motion.colour))));
        // Every waypoint var exists and matches the model's own sample at
        // the same progress — the CSS flight IS the Rust trajectory.
        for k in 0..PETAL_WAYPOINTS {
            let progress = k as f32 / (PETAL_WAYPOINTS - 1) as f32;
            let waypoint = motion.sample(progress);
            assert!(
                css.contains(&format!("--p{k}x:{x:.1}px;", k = k, x = waypoint.x)),
                "waypoint {k} x missing"
            );
            assert!(
                css.contains(&format!("--p{k}y:{y:.1}px;", k = k, y = waypoint.y)),
                "waypoint {k} y missing"
            );
            assert!(
                css.contains(&format!("--o{k}:{o:.3};", k = k, o = waypoint.opacity)),
                "waypoint {k} opacity missing"
            );
            assert!(
                css.contains(&format!("--r{k}:{r:.1}deg;", k = k, r = waypoint.rotation)),
                "waypoint {k} rotation missing"
            );
            assert!(
                css.contains(&format!("--s{k}:{s:.3};", k = k, s = waypoint.scale)),
                "waypoint {k} scale missing"
            );
        }
        // The opacity arc's endpoints: the flight leaves invisibility at
        // the spawn (the fade-in starts from zero — the spawn point rides
        // its own sway terms, so the POSITION is checked through the
        // sample-equality above, never as an exact start match) and ends
        // dark at the landing point.
        let first = motion.sample(0.0);
        assert!(first.opacity.abs() < 0.001, "the entry starts invisible");
        let last = motion.sample(1.0);
        assert!(last.opacity.abs() < 0.001, "the landing ends dark");

        // A mid-flight blossom: the baked age matches its own clock, so
        // the negative delay resumes it exactly where it stopped.
        let age = Duration::from_secs_f32(motion.duration_secs * 0.3);
        let css_mid = petal_css(&motion, age, &palette);
        assert!(css_mid.contains(&format!("--age:-{:.3}s;", 0.3 * motion.duration_secs)));
        // The trajectory vars are IDENTICAL — the flight never mutates,
        // only the delay moves.
        let strip_age = |css: &str| -> String {
            let age_start = css.find("--age:").expect("the age var rides early");
            let size_start = css.find(";--size:").expect("the size var follows");
            format!("{}{}", &css[..age_start], &css[size_start..])
        };
        assert_eq!(strip_age(&css), strip_age(&css_mid));

        // The emitter's render cache: one span per live blossom, css baked
        // ONCE at its spawn and STABLE across later ticks — the survivors'
        // css never changes, so the keyed diff writes nothing for them and
        // their CSS animations never restart.
        let mut state = PetalEmitterState::new();
        state.set_geometry(g);
        for _ in 0..600 {
            state.advance(Duration::from_millis(33), &mut rng, &palette);
        }
        assert!(!state.petals.is_empty());
        let spans_before: Vec<PetalSpan> = state.span_list().to_vec();
        assert_eq!(spans_before.len(), state.petals.len());
        for (span, instance) in spans_before.iter().zip(state.petals.iter()) {
            assert_eq!(span.id, instance.motion.id);
            assert!(span.css.contains("--p0x:") && span.css.contains("--s10:"));
        }
        // A later stretch of ticks leaves every survivor's css EXACTLY as
        // it was baked — no --age drift, no animation restarts, no churn.
        let snapshot: Vec<(u64, String)> = spans_before
            .iter()
            .map(|span| (span.id, span.css.clone()))
            .collect();
        for _ in 0..30 {
            state.advance(Duration::from_millis(33), &mut rng, &palette);
        }
        let spans_after: Vec<PetalSpan> = state.span_list().to_vec();
        for (id, css) in &snapshot {
            if let Some(span) = spans_after.iter().find(|span| &span.id == id) {
                assert_eq!(span.css, *css, "a survivor's css drifted (id {id})");
            }
        }
        // A palette change rebakes the whole flock at the ages it STOOD —
        // the css changes once, and the --age anchors each flight where it
        // stood (the rebake runs before the tick's own aging, so the ages
        // are snapshotted first).
        let other = PetalPalette::from_tokens("#6D4BA3", "#8B6BBF", "#938FC0", "#252932");
        let ages_before: Vec<(u64, f32)> = state
            .petals
            .iter()
            .map(|instance| (instance.motion.id, instance.age.as_secs_f32()))
            .collect();
        assert!(state.advance(Duration::from_millis(33), &mut rng, &other));
        let rebaked: Vec<PetalSpan> = state.span_list().to_vec();
        assert_eq!(rebaked.len(), state.petals.len());
        for span in &rebaked {
            // A petal that spawned on this very tick (the v0.9.106
            // accumulator pays its cadence wherever the budget lands)
            // rides its own fresh age-zero bake — it is not part of the
            // rebake under test, so the pre-tick snapshot skips it.
            let Some(&(_, baked_age)) = ages_before.iter().find(|(id, _)| *id == span.id)
            else {
                continue;
            };
            assert!(span.css.contains(&format!("--age:-{:.3}s;", baked_age)));
        }
        // A resume after the off-screen clear: rebake_spans re-emits every
        // flight at its frozen age.
        state.rebake_spans(&palette);
        for (span, instance) in state.span_list().iter().zip(state.petals.iter()) {
            assert!(span
                .css
                .contains(&format!("--age:-{:.3}s;", instance.age.as_secs_f32())));
        }
    }

    /// v0.9.54: the BUBBLE family — every bubble detaches BELOW the bottom
    /// edge and exits ABOVE the top edge (the mirrored invisible bands),
    /// keeps its whole journey inside the horizontal safety margins, rides
    /// the profile's own flight lengths, and carries the small glossy
    /// diameters and the subtler peak ink a bubble reads with.
    /// v0.9.62: the family is OCEAN and draws a second member — the FISH
    /// (v0.9.68: ~20% of the draws, a field report: "تعدادشان هم دو تا
    /// بیشتر شود" — two more steady fish per surface): a horizontal
    /// whole-surface crossing at its own cruising lane, nose first
    /// through a baked constant 0°/180° rotation (a field report: "rename
    /// bubble to ocean; add some fish that swim").
    /// v0.9.64: the fish split into CROSSERS and EXPLORERS (the out-and-back
    /// 180°-turn fish). v0.9.68: the seaweed LEFT this dispatcher for the
    /// perennial garden — its own battery lives below.
    /// v0.9.66: the explorers fell to ONE IN EVERY HUNDRED fish (a field
    /// report: "reduce the turners — every 100 fish, 1 should turn"), so
    /// this 100-draw battery no longer expects one on stage — the
    /// dedicated battery below pins the new ratio on a large sample,
    /// and this battery keeps checking every explorer that DOES surface
    /// against the full structural contract.
    #[test]
    fn bubbles_start_below_the_bottom_and_exit_above_the_top() {
        let g = geometry();
        let mut rng = PetalRng::with_seed(53);
        let mut fish = 0;
        let mut explorers = 0;
        for _ in 0..100 {
            let motion = spawn_bubble(1, &mut rng, &g, NORMAL_PROFILE);
            assert_eq!(motion.kind, WaterfallKind::Ocean);
            assert!(!motion.meteor);
            if motion.fish {
                fish += 1;
                // The cruising lane stays inside the vertical span.
                assert!(
                    motion.start.1 >= 0.06 * g.height && motion.start.1 <= 0.94 * g.height,
                    "the fish lane left the surface: {}",
                    motion.start.1
                );
                // The nose still rides the CONSTANT baked rotation —
                // 180° when entering from the left, 0° from the right.
                let entering_right = motion.start.0 < 0.0;
                assert_eq!(
                    motion.rotation_start,
                    if entering_right { 180.0 } else { 0.0 },
                    "the fish nose {}",
                    motion.rotation_start
                );
                if motion.rotation_total.abs() >= 170.0 {
                    // v0.9.64: the EXPLORER — the out-and-back fish. It
                    // enters just off one side edge, banks through the
                    // REAL 180° turn (the full half-turn baked into the
                    // rotation), and swims home to rest well INSIDE the
                    // surface — never off the far edge.
                    explorers += 1;
                    assert!(
                        (motion.rotation_total - 180.0).abs() < 0.01
                            || (motion.rotation_total + 180.0).abs() < 0.01,
                        "the explorer turned {}",
                        motion.rotation_total
                    );
                    let home = motion.end.0;
                    assert!(
                        home >= 0.04 * g.width && home <= 0.28 * g.width
                            || home >= g.width - 0.28 * g.width
                                && home <= g.width - 0.04 * g.width,
                        "the explorer rested off-home: {home}"
                    );
                    // The out-and-back is the longer errand — up to a
                    // third more than the straight cruise.
                    assert!(
                        motion.duration_secs >= 8.5 && motion.duration_secs <= 15.0 * 1.33 + 0.01
                    );
                } else {
                    // v0.9.64: the CROSSER — the historical whole-surface
                    // crossing, entering off one edge and exiting off the
                    // other, with at most the ±16° banked lean.
                    assert!(
                        motion.start.0 < 0.0 && motion.end.0 > g.width
                            || motion.start.0 > g.width && motion.end.0 < 0.0,
                        "the crossing fish did not cross the whole surface"
                    );
                    assert!(motion.rotation_total.abs() <= 16.0);
                    assert!(motion.duration_secs >= 8.5 && motion.duration_secs <= 15.0);
                }
                // Both fish share the water's rhythm: the bobbing is
                // vertical only — never a horizontal sway wave (a fish
                // never swims backwards) — and the tail wags a little
                // (v0.9.64's flutter, a fish that does not tumble).
                assert_eq!(motion.sway_h, 0.0);
                assert_eq!(motion.sway_h2, 0.0);
                assert!(motion.sway_v > 0.0);
                assert!(motion.flutter_amplitude >= 5.0 && motion.flutter_amplitude <= 9.0);
                // A fish outsizes every bubble.
                assert!(motion.glyph_size >= 15.0 && motion.glyph_size <= 26.0);
            } else {
                // Detached below the bottom edge, inside the depth band.
                assert!(
                    motion.start.1 >= g.height + 4.0 - 0.01,
                    "a bubble spawned above the bottom edge"
                );
                assert!(motion.start.1 <= g.height + 26.0 + 0.01);
                // The exit rides the same above-the-top band the blossoms
                // spawn in (the mirrored invisible band).
                assert!(motion.end.1 <= -g.spawn_above_min + 0.01);
                assert!(motion.end.1 >= -g.spawn_above_max - 0.01);
                // The bubble's own signature: small glossy diameters,
                // subtler ink, the profile's own flight lengths.
                assert!(motion.glyph_size >= 5.0 && motion.glyph_size <= 16.0);
                assert!(motion.peak_opacity >= 0.42 && motion.peak_opacity <= 0.78);
                assert!(motion.duration_secs >= 8.5 && motion.duration_secs <= 15.0);
            }
            // The whole journey respects the safety margins — both
            // members' control points.
            let (control_x_min, control_x_max) = g.control_x_bounds();
            let (control_y_min, control_y_max) = g.control_y_bounds();
            for point in [motion.control1, motion.control2] {
                assert!(point.0 >= control_x_min - 0.01 && point.0 <= control_x_max + 0.01);
                assert!(point.1 >= control_y_min - 0.01 && point.1 <= control_y_max + 0.01);
            }
        }
        // Both members occur over the seeded sample (~20% fish — v0.9.68
        // raised the draw 0.12→0.20; the explorers are the v0.9.66 RARITY
        // — one in every hundred fish — so their PRESENCE is no longer
        // expected in a 100-draw sample; whatever DOES surface was fully
        // checked above, and the ratio itself is pinned by the dedicated
        // battery below).
        assert!(fish > 0, "no fish ever swam");
        assert!(fish < 45, "the fish crowded the ocean: {fish} of 100");
        assert!(explorers <= fish, "more explorers than fish");
        // The dispatcher's arm and the slugs round-trip — the Ocean
        // family keeps its birth slug "bubble" so no stored setting
        // migrates.
        assert_eq!(
            spawn_waterfall(
                1,
                &mut rng,
                &g,
                NORMAL_PROFILE,
                WaterfallKind::Ocean,
                &calm_weather(),
                None,
            )
            .kind,
            WaterfallKind::Ocean
        );
        assert_eq!(WaterfallKind::from_str("bubble"), WaterfallKind::Ocean);
        assert_eq!(WaterfallKind::from_str("flower"), WaterfallKind::Flower);
        assert_eq!(WaterfallKind::from_str("blink"), WaterfallKind::Blink);
        // v0.9.97→v0.9.100: the new weathers round-trip their own
        // slugs — and a genuinely unknown family (the next dream —
        // "ferrets"?) still folds onto the blossom default. The retired
        // v0.9.98 "cats" slug folds onto the blossom default too (the
        // family left in v0.9.100, and a stored choice keeps meaning
        // SOMETHING sane).
        assert_eq!(WaterfallKind::from_str("rain"), WaterfallKind::Rain);
        assert_eq!(WaterfallKind::from_str("snow"), WaterfallKind::Snow);
        assert_eq!(WaterfallKind::from_str("cats"), WaterfallKind::Flower);
        assert_eq!(WaterfallKind::from_str("ferrets"), WaterfallKind::Flower);
        assert_eq!(WaterfallKind::Flower.as_str(), "flower");
        assert_eq!(WaterfallKind::Ocean.as_str(), "bubble");
        assert_eq!(WaterfallKind::Blink.as_str(), "blink");
        assert_eq!(WaterfallKind::Rain.as_str(), "rain");
        assert_eq!(WaterfallKind::Snow.as_str(), "snow");
    }

    /// v0.9.100: the THREE MOODS — the report's own states. CALM is the
    /// light one (less than half the balanced volume, the SAME fall
    /// speed), BALANCED the steady middle, STORMY the heavy one (double
    /// the volume); the lightning follows the storm, never the clock.
    #[test]
    fn v0100_the_three_weather_moods_own_the_volume() {
        // The volume ladder: calm < balanced < storm, exactly doubled.
        assert!((WeatherMood::Calm.volume_factor() - 0.45).abs() < 1e-6);
        assert!((WeatherMood::Balanced.volume_factor() - 1.0).abs() < 1e-6);
        assert!((WeatherMood::Stormy.volume_factor() - 2.0).abs() < 1e-6);
        assert!(WeatherMood::Calm.volume_factor() < WeatherMood::Balanced.volume_factor());
        assert!(
            WeatherMood::Balanced.volume_factor() < WeatherMood::Stormy.volume_factor()
        );
        // The lightning chance the stormy tick draws.
        assert!((WaterfallKind::LIGHTNING_CHANCE - 0.003).abs() < 1e-6);
    }

    /// v0.9.100: the SHARED SKY's own clocks — the mood re-rolls on its
    /// 7–13 minute band (around the report's «هر ۱۰ دقیقه»), the wind
    /// re-rolls on the MOOD's own band (the calm barely leans and
    /// rarely shifts, the storm gusts strong and quick), a mood change
    /// re-rolls the wind at once, and the lightning cooldown parks
    /// itself after every flash.
    #[test]
    fn v0100_the_shared_sky_rolls_its_moods_and_winds() {
        // The bands themselves.
        assert_eq!(WeatherState::MOOD_SHIFT, (420.0, 780.0));
        assert_eq!(WeatherState::WIND_CALM, ((1.0, 9.0), (280.0, 640.0)));
        assert_eq!(WeatherState::WIND_BALANCED, ((6.0, 22.0), (120.0, 380.0)));
        assert_eq!(WeatherState::WIND_STORMY, ((16.0, 46.0), (14.0, 48.0)));
        assert_eq!(WeatherState::LIGHTNING_GAP, (4.0, 9.0));
        // A seeded THREE-hour sky: the mood rolls a dozen-plus times,
        // the wind rolls many more, and every mood surfaces.
        let mut sky = WeatherState::default();
        let mut rng = PetalRng::with_seed(100);
        let mut moods = std::collections::HashSet::new();
        let mut winds = std::collections::HashSet::new();
        for _ in 0..108_000 {
            // 100 ms per tick: three hours.
            sky.advance_by(Duration::from_millis(100), &mut rng);
            moods.insert(sky.mood);
            winds.insert(sky.wind_lean.to_bits());
        }
        assert!(moods.len() == 3, "three hours of sky draw every mood");
        assert!(winds.len() > 20, "three hours of sky shift their wind often");
        // Every wind sits inside its mood's own band (a storm lean is
        // strong, a calm lean is gentle — the sky never mixes them).
        let mut sky = WeatherState {
            mood: WeatherMood::Stormy,
            wind_lean: 0.0,
            mood_next: Duration::from_secs(3600),
            wind_next: Duration::from_millis(10),
            lightning_next: Duration::ZERO,
        };
        for _ in 0..200 {
            sky.advance_by(Duration::from_secs(1), &mut rng);
            assert!(
                sky.wind_lean.abs() >= 16.0 - 1e-4 && sky.wind_lean.abs() <= 46.0 + 1e-4,
                "the storm's lean left its band: {}",
                sky.wind_lean
            );
        }
        // A mood change re-rolls the wind AT ONCE: the parked wind
        // clock (an hour out) gives way to the NEW mood's own band the
        // very tick the mood rolls.
        let mut sky = WeatherState {
            mood: WeatherMood::Calm,
            wind_lean: 0.0,
            mood_next: Duration::from_millis(1),
            wind_next: Duration::from_secs(3600),
            lightning_next: Duration::ZERO,
        };
        sky.advance_by(Duration::from_secs(1), &mut rng);
        assert!(
            sky.wind_next < Duration::from_secs(3600),
            "the mood change re-rolled the wind with the new sky's own band"
        );
        // …and the fresh lean sits inside whatever mood the roll drew
        // (the calm's still air aside).
        let lean_hi = match sky.mood {
            WeatherMood::Calm => 9.0,
            WeatherMood::Balanced => 22.0,
            WeatherMood::Stormy => 46.0,
        };
        assert!(
            sky.wind_lean.abs() <= lean_hi + 1e-4,
            "the fresh lean fits its mood: {}",
            sky.wind_lean
        );
        // The lightning cooldown: armed at rest, parked by a flash,
        // re-armed as the clock eats the gap.
        let mut sky = WeatherState::default();
        assert!(sky.lightning_armed());
        sky.note_lightning(&mut rng);
        assert!(!sky.lightning_armed(), "the flash parks the gap");
        sky.advance_by(Duration::from_secs(10), &mut rng);
        assert!(sky.lightning_armed(), "the gap expires");
    }

    /// v0.9.97→v0.9.100: the Rain and Snow members draw inside their
    /// contracts — the droplet enters above the top edge, LANDS at the
    /// bottom edge (never exits below it) with a fast flight whose lean
    /// follows the shared sky's wind, and funds its own ripple window;
    /// the flake enters above, lands in a lane with a RANDOM fall speed
    /// (mostly slow, the occasional quicker flurry) and the smaller
    /// softer v0.9.99 window, and funds its own settle window; the
    /// lightning flash stays a short fixed-point event with the bolt x
    /// baked into its css.
    #[test]
    fn v0997_the_rain_and_snow_members_draw_their_contracts() {
        let g = geometry();
        let weather = calm_weather();
        let mut rng = PetalRng::with_seed(97);
        // v0.9.99: the flurry/calm split — counted against the calm
        // band's own floor (1.15 × 8.5 = 9.775 s): a flake FASTER than
        // the floor is certainly a flurry draw, every calm draw sits
        // above it (n=120, ~15% flurry draws, ~64% of those land under
        // the floor → expect ~11; the seed makes it deterministic,
        // the bounds keep it honest).
        let mut flurry_under_floor = 0usize;
        for id in 1..=120u64 {
            let drop =
                spawn_waterfall(id, &mut rng, &g, NORMAL_PROFILE, WaterfallKind::Rain, &weather, None);
            assert_eq!(drop.kind, WaterfallKind::Rain);
            assert!(!drop.lightning && !drop.fish && !drop.meteor);
            assert!(drop.start.1 < 0.0, "the droplet enters above the top edge");
            // v0.9.101: the drop LANDS on the GROUND — anywhere in the
            // bottom fifth of the surface, never below the floor (the
            // old contract's below-the-bottom exit retired with the
            // v0.9.100 impact; the v0.9.100 bottom-edge hug retired
            // with the ground band).
            assert!(
                drop.end.1 <= g.height - 1.0 + 1e-4 && drop.end.1 >= g.height - g.ground_band() - 1e-4,
                "the droplet lands on the ground band: {}",
                drop.end.1
            );
            assert_eq!(drop.impact, Some(IMPACT_RAIN), "the droplet funds its ripple");
            // The whole flight is the fall stretched over the impact
            // fraction — v0.9.106 lifts the fall speed 35%, so the
            // window shrank to ~1.26–2.22 s under Normal (the v0.9.104
            // 1.7–3.0 s one ÷ WEATHER_SPEED_LIFT).
            assert!(
                drop.duration_secs
                    >= 8.5 * 0.16 / WaterfallKind::WEATHER_SPEED_LIFT / IMPACT_RAIN - 1e-4
            );
            assert!(
                drop.duration_secs
                    <= 15.0 * 0.16 / WaterfallKind::WEATHER_SPEED_LIFT / IMPACT_RAIN + 1e-4
            );
            assert!(drop.sway_h <= 3.2 + 1e-4, "a raindrop never sways wide");
            // A CALM wind (the default state's 0.0 lean) keeps the
            // whole stream's drift inside the per-droplet jitter —
            // the lean is the wind's, never the droplet's own.
            assert!(
                (drop.end.0 - drop.start.0).abs() <= 4.0 + 1e-4,
                "the calm-wind droplet never drifts beyond its jitter"
            );
            let flake =
                spawn_waterfall(id, &mut rng, &g, NORMAL_PROFILE, WaterfallKind::Snow, &weather, None);
            assert_eq!(flake.kind, WaterfallKind::Snow);
            assert!(flake.start.1 < 0.0, "the flake enters above the top edge");
            // v0.9.101: the flake lands on the same GROUND band as the
            // droplets — the retired lane inset's narrow strip is gone.
            assert!(
                flake.end.1 <= g.height - 2.0 + 1e-4
                    && flake.end.1 >= g.height - g.ground_band() - 1e-4,
                "the flake lands on the ground band: {}",
                flake.end.1
            );
            assert_eq!(flake.impact, Some(IMPACT_SNOW), "the flake funds its settle");
            // v0.9.99: the RANDOM FALL SPEED — the whole window spans the
            // quick flurry band through the calm drift; the sample sees
            // both, and MOSTLY the calm one. v0.9.100: the whole flight
            // stretches over the settle fraction. v0.9.106: the shared
            // SPEED LIFT divides the window (the bounds below ride it).
            assert!(
                flake.duration_secs
                    >= 8.5 * 0.60 / WaterfallKind::WEATHER_SPEED_LIFT / IMPACT_SNOW - 1e-4
            );
            assert!(
                flake.duration_secs
                    <= 15.0 * 2.05 / WaterfallKind::WEATHER_SPEED_LIFT / IMPACT_SNOW + 1e-4
            );
            if flake.duration_secs < 9.7 / WaterfallKind::WEATHER_SPEED_LIFT {
                flurry_under_floor += 1;
            }
            assert!(flake.sway_h >= 10.0 * 0.7 - 1e-4, "the drift sways");
            // The v0.9.99 window: smaller, softer flakes (v0.9.104
            // lifted the opacity floor so the light themes' inked
            // flakes read — the size window is untouched).
            assert!(flake.glyph_size >= 2.5 - 1e-4 && flake.glyph_size <= 5.5 + 1e-4);
            assert!(flake.peak_opacity >= 0.52 - 1e-4 && flake.peak_opacity <= 0.88 + 1e-4);
            // The RANDOM SPIN — the wide band, some barely turning.
            assert!(flake.rotation_total.abs() >= 6.0 - 1e-4);
            assert!(flake.rotation_total.abs() <= 230.0 + 1e-4);
        }
        assert!(
            flurry_under_floor >= 4 && flurry_under_floor <= 30,
            "the flurry share drifted: {flurry_under_floor}/120"
        );
        assert!(
            120 - flurry_under_floor >= 85,
            "the calm drift is the norm: {} / 120",
            120 - flurry_under_floor
        );
        // The lightning flash: a sub-second fixed-point event with the
        // --lx baked for the bolt — and NO impact (a flash is an event,
        // not a landing).
        let bolt = spawn_lightning(99, &mut rng, &g);
        assert!(bolt.lightning);
        assert_eq!(bolt.kind, WaterfallKind::Rain);
        assert_eq!(bolt.impact, None);
        assert!(bolt.duration_secs >= 0.7 - 1e-4 && bolt.duration_secs <= 1.0 + 1e-4);
        assert_eq!(bolt.start, bolt.end);
        let palette = PetalPalette::from_tokens("#B48CE8", "#D5ADE0", "#9D97C5", "#EBE7F1");
        let css = petal_css(&bolt, Duration::ZERO, &palette);
        assert!(css.contains("--lx:"), "the bolt's x is baked: {css}");
    }

    /// v0.9.100→v0.9.102: the IMPACT baking — the ripple/settle window's
    /// delay and length ride the css (`--idelay`/`--idur`), the landing
    /// sits EXACTLY ON a waypoint (v0.9.102: 80% for rain, 90% for snow)
    /// and every waypoint past it HOLDS the landing point (the anchor
    /// freezes on the floor the very frame it arrives — no pre-impact
    /// crawl), the impact's own `--idur` is DECOUPLED from the anchor's
    /// held tail (the exact v0.9.101 ripple/settle speed), and the
    /// opacity never fades before the impact window (the body and the
    /// impact child own their own exits).
    #[test]
    fn v0100_the_impact_bakes_its_window() {
        let g = geometry();
        let weather = calm_weather();
        let palette = PetalPalette::from_tokens("#B48CE8", "#D5ADE0", "#9D97C5", "#EBE7F1");
        let mut rng = PetalRng::with_seed(101);
        let drop =
            spawn_waterfall(1, &mut rng, &g, NORMAL_PROFILE, WaterfallKind::Rain, &weather, None);
        let css = petal_css(&drop, Duration::ZERO, &palette);
        // The window itself: the delay is the landing fraction of the
        // whole flight — pinned ON the waypoint grid, so the arrival,
        // the body's vanish and the splash all start the same frame.
        // The duration is the impact's OWN length, decoupled from the
        // anchor's held tail (0.2× the fall — the exact v0.9.101 ripple).
        let f_land = drop.impact.unwrap();
        assert!((f_land - 0.8).abs() < 1e-6, "the rain lands on the 80% waypoint");
        let delay = drop.duration_secs * f_land;
        let ripple = drop.duration_secs * 0.16;
        assert!(css.contains(&format!("--idelay:{:.3}s;", delay)));
        assert!(css.contains(&format!("--idur:{:.3}s;", ripple)));
        let fall = drop.duration_secs * f_land;
        assert!(
            (ripple / fall - 0.2).abs() < 1e-3,
            "the ripple keeps the v0.9.101 speed: {}",
            ripple / fall
        );
        // The held landing: the landing waypoint and every one past it
        // bake ONE point — the sampled landing (the end plus the
        // flight's own final sway), identical across every held
        // waypoint. The 80%, 90% and 100% waypoints hold exactly the
        // same spot (the 80% one IS the arrival).
        let number = |css: &str, name: &str| -> f32 {
            css.split(name)
                .nth(1)
                .unwrap()
                .split(';')
                .next()
                .unwrap()
                .trim_end_matches("px")
                .parse::<f32>()
                .unwrap()
        };
        let hold_x = number(&css, "--p10x:");
        let hold_y = number(&css, "--p10y:");
        assert!((number(&css, "--p9x:") - hold_x).abs() < 0.05);
        assert!((number(&css, "--p9y:") - hold_y).abs() < 0.05);
        assert!(
            (number(&css, "--p8x:") - hold_x).abs() < 0.05,
            "the 80% waypoint IS the landing — the arrival ends the fall"
        );
        assert!(
            (number(&css, "--p8y:") - hold_y).abs() < 0.05,
            "the 80% waypoint IS the landing — the arrival ends the fall"
        );
        // The no-crawl guarantee: the last MOVING leg (70%→80%) covers
        // a real stretch of the fall — the v0.9.101 fractions fell
        // between waypoints and left this leg crawling at a fraction
        // of the fall speed while the ripple was already blooming.
        let leg = hold_y - number(&css, "--p7y:");
        let fall_span = hold_y - number(&css, "--p0y:");
        assert!(
            leg / fall_span > 0.08,
            "the last moving leg keeps the fall's own pace: {leg} of {fall_span}"
        );
        // …and the held spot IS the landing point, within the droplet's
        // own sway envelope (the last waves never exceed sway_h+sway_h2).
        assert!((hold_x - drop.end.0).abs() < drop.sway_h + drop.sway_h2 + 0.1);
        assert!((hold_y - drop.end.1).abs() < 6.0);
        // The opacity holds through the window: the last waypoint keeps
        // at least 90% of the peak (the old fade-out tail is gone).
        let opacity = |css: &str, name: &str| -> f32 {
            css.split(name)
                .nth(1)
                .unwrap()
                .split(';')
                .next()
                .unwrap()
                .parse::<f32>()
                .unwrap()
        };
        assert!(
            opacity(&css, "--o10:") >= drop.peak_opacity * 0.9,
            "the anchor stays visible through the ripple"
        );
        // The mid-flight resume: a droplet re-baked at its LIVE age
        // moves the impact delay back by exactly the age.
        let css_late = petal_css(&drop, Duration::from_secs_f32(delay + 0.05), &palette);
        assert!(
            css_late.contains(&format!("--idelay:-0.0")),
            "a resumed mid-ripple droplet carries a negative delay: {css_late}"
        );
        // The snowflake funds its own softer settle the same way — its
        // landing pinned on the 90% waypoint, the 100% one holding.
        let flake =
            spawn_waterfall(2, &mut rng, &g, NORMAL_PROFILE, WaterfallKind::Snow, &weather, None);
        let snow_css = petal_css(&flake, Duration::ZERO, &palette);
        let snow_f = flake.impact.unwrap();
        assert!((snow_f - IMPACT_SNOW).abs() < 1e-6);
        assert!((snow_f - 0.9).abs() < 1e-6, "the snow lands on the 90% waypoint");
        let snow_ripple = flake.duration_secs * 0.08;
        let snow_fall = flake.duration_secs * snow_f;
        assert!(
            snow_css.contains(&format!("--idur:{:.3}s;", snow_ripple)),
            "the settle keeps its own decoupled length: {snow_css}"
        );
        assert!(
            (snow_ripple / snow_fall - 4.0 / 45.0).abs() < 1e-3,
            "the settle keeps the v0.9.101 speed: {}",
            snow_ripple / snow_fall
        );
        assert!((number(&snow_css, "--p9y:") - number(&snow_css, "--p10y:")).abs() < 0.05);
        // Every non-weather member keeps the classic fade-out arc —
        // no impact window, no held waypoints.
        let blossom = spawn_waterfall(3, &mut rng, &g, NORMAL_PROFILE, WaterfallKind::Flower, &weather, None);
        let blossom_css = petal_css(&blossom, Duration::ZERO, &palette);
        assert!(!blossom_css.contains("--idelay:"), "a blossom never funds a ripple");
        assert!(blossom_css.contains("--o10:0.000"), "the blossom's own fade stays");
    }

    /// v0.9.101→v0.9.102: the GROUND BAND and the faster impact (the
    /// report: «خود انیمیشن ایمکت ۲۰ درصد سریع تر باید باشه … از پایین
    /// پایین برنامه تا ۲۰ درصد فضا رو به بالا رو زمین در نطر بگیر برای
    /// قطره ها … از سیستمی استفاده کن که با ریسایز برنامه بهم نریزه»;
    /// v0.9.102: «یکم قبل اینکه انیمیشن فریم ایمکت پخش بشه قطره ی بارون
    /// یا برف کند میشه»). The weather landings spread across the bottom
    /// FIFTH of the surface — both halves of the band genuinely
    /// populated, never collapsed back onto the bottom edge; the band is
    /// a FRACTION of the live measured height so every resize re-derives
    /// it on the very next spawn; and both impacts keep EXACTLY their
    /// approved v0.9.101 lengths (0.2× the fall for the rain ripple,
    /// 4/45× for the snow settle — the decoupled `--idur`) while the
    /// FALL keeps its own speed bit for bit and now lands ON the
    /// waypoint grid, never crawling into its own impact.
    #[test]
    fn v0101_the_ground_band_spreads_the_landings_and_the_impact_runs_faster() {
        let weather = calm_weather();
        let mut rng = PetalRng::with_seed(103);
        let g = geometry();
        // The ground IS the bottom fifth — and the meaningful floor
        // (height ≥ 240) keeps it a real floor at every size.
        let band = g.ground_band();
        assert!((band - 0.20 * g.height).abs() < 1e-4, "the ground is the bottom fifth");
        assert!(band >= 48.0 - 1e-4, "the meaningful floor keeps a real band");
        // The landings: every droplet and flake inside the band, and
        // BOTH halves of the band genuinely populated (the uniform
        // draw never collapses back onto the very bottom edge the
        // v0.9.100 draws hugged).
        let (mut drop_top, mut drop_low) = (0usize, 0usize);
        let mut flake_top = 0usize;
        for id in 1..=240u64 {
            let drop =
                spawn_waterfall(id, &mut rng, &g, NORMAL_PROFILE, WaterfallKind::Rain, &weather, None);
            assert!(
                drop.end.1 <= g.height - 1.0 + 1e-4 && drop.end.1 >= g.height - band - 1e-4,
                "the droplet lands on the ground: {}",
                drop.end.1
            );
            if drop.end.1 < g.height - band * 0.5 {
                drop_top += 1;
            } else {
                drop_low += 1;
            }
            // v0.9.102: the impact's OWN length is decoupled from the
            // anchor's held tail — the ripple rides `--idur` = 0.16 × the
            // whole flight = 0.2 × the fall (EXACTLY the approved
            // v0.9.101 speed, itself 0.8× the v0.9.100 one), while the
            // landing itself sits ON the 80% waypoint so the fall never
            // crawls into its own ripple. The fall keeps its own speed
            // window untouched, bit for bit.
            let f_land = drop.impact.unwrap();
            assert!((f_land - 0.8).abs() < 1e-6, "the landing sits on the waypoint grid");
            let fall = drop.duration_secs * f_land;
            let ripple = drop.duration_secs * 0.16;
            assert!(
                (ripple / fall - 0.2).abs() < 1e-3,
                "the ripple keeps the v0.9.101 speed: {}",
                ripple / fall
            );
            assert!(
                ((ripple / fall) / 0.25 - 0.8).abs() < 1e-3,
                "exactly 0.8× the v0.9.100 ripple"
            );
            assert!(
                fall >= 8.5 * 0.16 / WaterfallKind::WEATHER_SPEED_LIFT - 1e-4
                    && fall <= 15.0 * 0.16 / WaterfallKind::WEATHER_SPEED_LIFT + 1e-4,
                "the fall keeps its own lifted speed: {fall}"
            );

            let flake =
                spawn_waterfall(id, &mut rng, &g, NORMAL_PROFILE, WaterfallKind::Snow, &weather, None);
            assert!(
                flake.end.1 <= g.height - 2.0 + 1e-4 && flake.end.1 >= g.height - band - 1e-4,
                "the flake lands on the ground: {}",
                flake.end.1
            );
            if flake.end.1 < g.height - band * 0.5 {
                flake_top += 1;
            }
            // The settle window: the decoupled `--idur` funds 4/45×
            // the fall — again exactly 0.8× the v0.9.100 settle — and
            // the landing sits ON the 90% waypoint.
            let snow_f = flake.impact.unwrap();
            assert!((snow_f - 0.9).abs() < 1e-6, "the snow lands on the waypoint grid");
            let snow_fall = flake.duration_secs * snow_f;
            let snow_settle = flake.duration_secs * 0.08;
            assert!(
                (snow_settle / snow_fall - 4.0 / 45.0).abs() < 1e-3,
                "the settle runs 20% faster: {}",
                snow_settle / snow_fall
            );
            assert!(
                ((snow_settle / snow_fall) / (1.0 / 9.0) - 0.8).abs() < 1e-3,
                "exactly 0.8× the v0.9.100 settle"
            );
        }
        assert!(
            drop_top >= 80 && drop_low >= 80,
            "the droplets spread across the ground: {drop_top}/{drop_low} of 240"
        );
        assert!(
            flake_top >= 80 && flake_top <= 160,
            "the flakes spread across the ground: {flake_top}/240 in the top half"
        );
        // The RESIZE-PROOF system: the band rides the LIVE measured
        // height — a shorter surface, a taller one and a full-height
        // content panel each re-derive their own band, and the very
        // next spawns land inside the fresh one.
        for resized in [
            PetalGeometry::from_window(1280.0, 420.0, 1.0),
            PetalGeometry::from_window(1280.0, 1400.0, 1.0),
            PetalGeometry::for_content(1920.0, 900.0, 1.0, true),
        ] {
            let fresh_band = resized.ground_band();
            assert!(
                (fresh_band - 0.20 * resized.height).abs() < 1e-4,
                "the fresh band re-derives from the live height"
            );
            for id in 1..=40u64 {
                let drop = spawn_waterfall(
                    id,
                    &mut rng,
                    &resized,
                    NORMAL_PROFILE,
                    WaterfallKind::Rain,
                    &weather,
                    None,
                );
                assert!(
                    drop.end.1 <= resized.height - 1.0 + 1e-4
                        && drop.end.1 >= resized.height - fresh_band - 1e-4,
                    "a post-resize droplet lands on the fresh band: {} of {}",
                    drop.end.1,
                    resized.height
                );
            }
        }
        // The proportionality itself: half the height, half the band —
        // no pixel constant anywhere in the system.
        let tall = PetalGeometry::from_window(1280.0, 1400.0, 1.0);
        let short = PetalGeometry::from_window(1280.0, 700.0, 1.0);
        assert!(
            (tall.ground_band() / short.ground_band() - tall.height / short.height).abs() < 1e-3,
            "the band scales with the height, not with pixels"
        );
    }

    /// v0.9.102: the FULLER SKY, the TOP-ONLY ENTRY and the unbraked
    /// landing (the report: «حجم برف خیلی کمه حداقل ۲ برابرش کن … حجم
    /// بارون هم همینطور توی هر سه حالت … همیشه باید بالاترین نقطه ی
    /// برنامه اسپان بشن … یکم قبل اینکه انیمیشن فریم ایمکت پخش بشه
    /// قطره ی بارون یا برف کند میشه»). The volume factors double
    /// EXACTLY (and the emitter genuinely spawns ~2× the stream over a
    /// fixed window), the entry fades become FIXED-TIME windows measured
    /// in seconds against each member's own flight, the snow's easing
    /// pool loses its end-braking SoftSine arm, and the weather flights
    /// RESTART from the top on a reveal instead of popping back in
    /// mid-surface.
    #[test]
    fn v0102_the_fuller_skies_enter_from_the_top_and_land_unbraked() {
        // The whole battery holds the weather lock: the emitter windows
        // below read the SHARED sky through `advance`, so a parallel
        // battery forcing its own storm must never race these counts.
        let _sky = WEATHER_TEST_LOCK
            .lock()
            .expect("the weather battery lock is poisoned");
        weather_force(WeatherMood::Balanced, 0.0);
        let g = geometry();
        let weather = calm_weather();
        let palette = PetalPalette::from_tokens("#B48CE8", "#D5ADE0", "#9D97C5", "#EBE7F1");

        // ── The VOLUME: the v0.9.102 doubling (rain 8.0→16.0, snow
        //    2.4→4.8) still holds as the BASELINE, and v0.9.106 lifts
        //    both by exactly `WEATHER_VOLUME_LIFT` (1.35² ≈ 1.8225) on
        //    top of it — the report's «۳۵ درصد بیشتر» on-screen count,
        //    compensated for the speed's own 1.35× life-shortening — so
        //    the cap and the cadence — everything the factor drives —
        //    rise with them, in every mood (the mood factors themselves
        //    are untouched: 0.45 / 1.0 / 2.0).
        assert_eq!(
            WaterfallKind::Rain.population_factor(),
            16.0 * WaterfallKind::WEATHER_VOLUME_LIFT
        );
        assert_eq!(
            WaterfallKind::Snow.population_factor(),
            4.8 * WaterfallKind::WEATHER_VOLUME_LIFT
        );
        assert!(
            (WaterfallKind::Rain.population_factor() / 8.0
                - 2.0 * WaterfallKind::WEATHER_VOLUME_LIFT)
                .abs()
                < 1e-6,
            "the rain volume keeps its v0.9.102 doubling under the lift"
        );
        assert!(
            (WaterfallKind::Snow.population_factor() / 2.4
                - 2.0 * WaterfallKind::WEATHER_VOLUME_LIFT)
                .abs()
                < 1e-6,
            "the snow volume keeps its v0.9.102 doubling under the lift"
        );
        for mood in [WeatherMood::Calm, WeatherMood::Balanced, WeatherMood::Stormy] {
            let share = mood.volume_factor();
            assert!(
                (WaterfallKind::Rain.population_factor() * share
                    / (8.0 * share)
                    - 2.0 * WaterfallKind::WEATHER_VOLUME_LIFT)
                    .abs()
                    < 1e-6,
                "the lifted doubling holds in the {mood:?} mood"
            );
        }

        // The emitter's own arithmetic: over one fixed window, the
        // rain stream out-spawns the blossom baseline by an order of
        // the doubled factor (cadence-bound: ~16 draws per blossom
        // draw) and the snow stream by its own wide multiple — and
        // the doubled factors are exactly what the cap maths rides.
        let count_over_window = |kind: WaterfallKind, seed: u64| {
            let mut state = PetalEmitterState::new();
            state.set_geometry(g);
            state.set_kind(kind);
            let mut rng = PetalRng::with_seed(seed);
            let mut total = 0usize;
            for _ in 0..6000 {
                let before = state.petals.len();
                state.advance(Duration::from_millis(33), &mut rng, &palette);
                total += state.petals.len().saturating_sub(before);
            }
            total
        };
        let blossom_spawns = count_over_window(WaterfallKind::Flower, 5);
        let rain_spawns = count_over_window(WaterfallKind::Rain, 5);
        let snow_spawns = count_over_window(WaterfallKind::Snow, 5);
        assert!(
            rain_spawns >= blossom_spawns * 8,
            "the doubled rain stream vastly out-spawns the baseline: \
             {rain_spawns} vs {blossom_spawns}"
        );
        assert!(
            snow_spawns >= blossom_spawns * 2,
            "the doubled snow stream clearly out-spawns the baseline: \
             {snow_spawns} vs {blossom_spawns}"
        );

        // ── The TOP-ONLY ENTRY: every weather member's entry fade is a
        //    FIXED-time window — rain ~0.10–0.20 s, snow ~0.50–1.10 s —
        //    drawn as a share of its OWN flight, so the member reads as
        //    entering at the very top edge whatever its fall length
        //    (the retired share draws stretched a slow flake's fade
        //    over whole seconds, materialising it mid-surface).
        let mut rng = PetalRng::with_seed(104);
        for _ in 0..120 {
            let drop =
                spawn_waterfall(1, &mut rng, &g, NORMAL_PROFILE, WaterfallKind::Rain, &weather, None);
            let fade_secs = drop.fade_in_end * drop.duration_secs;
            assert!(
                fade_secs >= 0.10 - 1e-3 && fade_secs <= 0.20 + 1e-3,
                "the droplet's entry fade is the fixed window: {fade_secs}s"
            );
            let flake =
                spawn_waterfall(2, &mut rng, &g, NORMAL_PROFILE, WaterfallKind::Snow, &weather, None);
            let flake_fade = flake.fade_in_end * flake.duration_secs;
            assert!(
                flake_fade >= 0.50 - 1e-3 && flake_fade <= 1.10 + 1e-3,
                "the flake's entry fade is the fixed window: {flake_fade}s"
            );
            // ── The UNBRAKED LANDING: the snow's easing pool carries a
            //    constant-or-better slope through the landing — the
            //    end-flattening SoftSine arm is retired (a flake that
            //    brakes to a standstill right before its settle bloom
            //    reads exactly as the report's «کند میشه»).
            assert!(
                matches!(
                    flake.easing,
                    PetalEasing::Linear | PetalEasing::ModulatedDrift
                ),
                "the flake never brakes into its landing: {:?}",
                flake.easing
            );
            assert!((flake.impact.unwrap() - IMPACT_SNOW).abs() < 1e-6);
            assert!((drop.impact.unwrap() - IMPACT_RAIN).abs() < 1e-6);
        }

        // ── The REVEAL RESTART: a weather sky returning from the
        //    off-screen span clear restarts its flight FROM THE TOP —
        //    the frozen mid-flight members AND their baked spans leave
        //    (they would otherwise pop back in mid-surface at near-peak
        //    opacity, or worse, ride the next `advance` push back into
        //    the renderer), while the ground anchors (a standing
        //    snowbank) keep their place and the non-weather families
        //    keep their resume contract.
        let mut emitter = PetalEmitterState::new();
        emitter.set_geometry(g);
        emitter.set_kind(WaterfallKind::Rain);
        let tick = Duration::from_millis(33);
        for _ in 0..400 {
            emitter.advance(tick, &mut rng, &palette);
        }
        assert!(!emitter.petals.is_empty(), "the stream flies before the hide");
        assert!(!emitter.spans.is_empty(), "the stream's spans are cached");
        emitter.restart_weather_flights();
        assert!(
            emitter.petals.is_empty(),
            "the reveal restarts the rain from the top"
        );
        assert!(
            emitter.spans.is_empty(),
            "the frozen flight spans leave with their motions"
        );
        // The blossoms are untouched by the weather restart.
        let mut blossoms = PetalEmitterState::new();
        blossoms.set_geometry(g);
        blossoms.set_kind(WaterfallKind::Flower);
        for _ in 0..400 {
            blossoms.advance(tick, &mut rng, &palette);
        }
        assert!(!blossoms.petals.is_empty());
        blossoms.restart_weather_flights();
        assert!(
            !blossoms.petals.is_empty(),
            "the blossoms keep their resume contract"
        );
        // The snowbank survives the restart — it is ground, not flight.
        weather_force(WeatherMood::Stormy, 20.0);
        let mut snowy = PetalEmitterState::new();
        snowy.set_geometry(g);
        snowy.set_kind(WaterfallKind::Snow);
        for _ in 0..200 {
            snowy.advance(tick, &mut rng, &palette);
        }
        let bank_id = snowy
            .snowbank
            .expect("the storm settles its bank")
            .id;
        assert!(!snowy.petals.is_empty());
        snowy.restart_weather_flights();
        assert!(snowy.petals.is_empty(), "the snow flight restarts too");
        assert!(
            snowy.snowbank.is_some() && snowy.snowbank.unwrap().id == bank_id,
            "the bank keeps standing through the restart"
        );
        assert!(
            snowy.spans.iter().any(|span| span.id == bank_id),
            "the bank's span stays in the cache"
        );
        assert!(
            snowy.spans.iter().all(|span| span.snowbank),
            "only the ground anchors survive the restart: {:?}",
            snowy.spans.iter().map(|span| span.id).collect::<Vec<_>>()
        );
        // The tests' own sky is left calm for the batteries after.
        weather_force(WeatherMood::Balanced, 0.0);
    }

    /// v0.9.103: the flakes LAND ON THE STANDING BANK and PILE it —
    /// the report: «برای برف که درست کردی یه تیکه از پایین صفحه رو
    /// پرف میگیره که خیلی قشنگه … باید دونه های برف بیان روی این
    /// تیکه و بیشنن». The spawn draws its landing on the bank's own
    /// live surface (the bare ground band keeps serving the bank-less
    /// and the melting skies), every touchdown deepens the standing
    /// drift a hair — capped at `MAX_DEPTH` — and a melting bank never
    /// takes a pile (the thaw already owns its depth).
    #[test]
    fn v0103_the_flakes_land_on_the_bank_and_pile_it() {
        let _sky = WEATHER_TEST_LOCK
            .lock()
            .expect("the weather battery lock is poisoned");
        weather_force(WeatherMood::Stormy, 12.0);
        let g = geometry();
        let band = g.ground_band();
        let storm = WeatherState {
            mood: WeatherMood::Stormy,
            wind_lean: 12.0,
            ..calm_weather()
        };
        let mut rng = PetalRng::with_seed(1030);
        // ── The LANDING rides the bank's own surface: with a standing
        //    22 px bank every flake settles 1–7 px above the drift's
        //    top edge, never down on the bare floor — and never outside
        //    the ground band either (the resize-proof contract holds on
        //    the bank). The sleet keeps the bare band (a droplet cuts
        //    into the drift's face, a flake sits on it).
        let mut flakes = 0usize;
        let mut sleet = 0usize;
        for _ in 0..240 {
            let motion = spawn_waterfall(
                1,
                &mut rng,
                &g,
                NORMAL_PROFILE,
                WaterfallKind::Snow,
                &storm,
                Some(22.0),
            );
            match motion.kind {
                WaterfallKind::Rain => {
                    sleet += 1;
                    assert!(
                        motion.end.1 <= g.height - 1.0 + 1e-4
                            && motion.end.1 >= g.height - band - 1e-4,
                        "the sleet keeps the bare ground band: {}",
                        motion.end.1
                    );
                }
                _ => {
                    flakes += 1;
                    assert!(
                        motion.end.1 <= g.height - 22.0 - 1.0 + 1e-4
                            && motion.end.1 >= g.height - 22.0 - 7.0 - 1e-4,
                        "the flake lands ON the bank's surface: {}",
                        motion.end.1
                    );
                }
            }
        }
        assert!(flakes >= 160, "the storm keeps its flakes: {flakes}/240");
        assert!(sleet >= 20, "the sleet share rides too: {sleet}/240");
        // A bank-less sky keeps the classic ground-band draw.
        for _ in 0..60 {
            let motion = spawn_waterfall(
                2,
                &mut rng,
                &g,
                NORMAL_PROFILE,
                WaterfallKind::Snow,
                &storm,
                None,
            );
            if motion.kind == WaterfallKind::Snow {
                assert!(
                    motion.end.1 <= g.height - 2.0 + 1e-4
                        && motion.end.1 >= g.height - band - 1e-4,
                    "the bank-less flake lands on the bare band: {}",
                    motion.end.1
                );
            }
        }
        // ── The PILE — `grow` deepens a standing bank a hair and
        //    answers false once saturated; the cap is a hard ceiling.
        let mut bank = Snowbank::settle(900, &mut rng);
        let planted = bank.depth;
        assert!(planted >= 14.0 - 1e-4 && planted <= 30.0 + 1e-4);
        assert!(bank.grow(&mut rng), "a fresh bank takes the pile");
        assert!(bank.depth > planted, "the pile deepened the drift");
        bank.depth = Snowbank::MAX_DEPTH;
        assert!(!bank.grow(&mut rng), "a saturated bank stops the pile");
        assert!(
            (bank.depth - Snowbank::MAX_DEPTH).abs() < 1e-4,
            "the cap is a hard ceiling"
        );
        // ── The emitter: a long storm piles the standing bank toward
        //    the cap, the span's baked depth grows with it, and the
        //    MELT freezes the pile (a thawing bank never deepens).
        let palette = PetalPalette::from_tokens("#B48CE8", "#D5ADE0", "#9D97C5", "#EBE7F1");
        let mut emitter = PetalEmitterState::new();
        emitter.set_geometry(g);
        emitter.set_kind(WaterfallKind::Snow);
        let tick = Duration::from_millis(33);
        for _ in 0..12_000 {
            emitter.advance(tick, &mut rng, &palette);
        }
        let bank = emitter
            .snowbank
            .expect("the storm holds its bank through the long pour");
        assert!(
            bank.depth >= 30.0,
            "the landings piled the drift past the planted band: {}",
            bank.depth
        );
        assert!(
            bank.depth <= Snowbank::MAX_DEPTH + 1e-4,
            "the cap holds: {}",
            bank.depth
        );
        let bank_span = emitter
            .spans
            .iter()
            .find(|span| span.id == bank.id)
            .expect("the bank's span rides the cache");
        let baked_depth = bank_span
            .css
            .split("--depth:")
            .nth(1)
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .trim_end_matches("px")
            .parse::<f32>()
            .unwrap();
        assert!(
            (baked_depth - bank.depth).abs() < 0.2,
            "the span's baked depth tracks the pile: {baked_depth} vs {}",
            bank.depth
        );
        // The melt freezes the pile: the sky calms, the thaw starts,
        // and the in-flight touchdowns after it never deepen the drift
        // (the thaw runs 5–8 s, so the loop leaves when the bank does).
        weather_force(WeatherMood::Calm, 0.0);
        let mut melt_depth = None;
        for _ in 0..400 {
            emitter.advance(tick, &mut rng, &palette);
            let Some(bank) = emitter.snowbank else { break; };
            if melt_depth.is_none() {
                assert!(bank.melt_in.is_some(), "the thaw runs");
                melt_depth = Some(bank.depth);
            }
            assert_eq!(
                bank.depth,
                melt_depth.unwrap(),
                "a melting bank never takes a pile"
            );
        }
        assert!(melt_depth.is_some(), "the melt window was observed");
        // The tests' own sky is left calm for the batteries after.
        weather_force(WeatherMood::Balanced, 0.0);
    }

    /// v0.9.106: the bank is the SIDEBAR ISLAND'S OWN FLOOR (the
    /// report: «برف کف فقط توی side panel بشینه اون برف هایی که جمع
    /// میشن منظورمه») — the COLLECTED snow settles only inside the
    /// side panel's rim. The CONTENT surface keeps its flakes (they
    /// still land, settle-bloom and vanish on its ground band) but
    /// NEVER gathers a drift: no bank plants there, no span paints
    /// there, and the sidebar's own drift never leaks across a
    /// surface switch. The same battery pins the SPEED LIFT: both
    /// families' fall windows shrank by exactly `WEATHER_SPEED_LIFT`
    /// (the report: «سرعت بارون و قطره هارو هم ۳۵ درصد بیشتر کن توی
    /// هر دو حالت»), while the volume lift rides the population
    /// factors (pinned in the v0.9.102 battery above).
    #[test]
    fn v0106_the_bank_is_the_side_panels_own_floor() {
        let _sky = WEATHER_TEST_LOCK
            .lock()
            .expect("the weather battery lock is poisoned");
        let palette = PetalPalette::from_tokens("#B48CE8", "#D5ADE0", "#9D97C5", "#EBE7F1");
        let tick = Duration::from_millis(33);
        // ── The SPEED LIFT, on the draws themselves — every droplet's
        //    fall window is the v0.9.104 one ÷ 1.35 (rain: 1.36–2.40 s
        //    → 1.007–1.778 s), so the whole stream visibly flies a
        //    third faster; the flake's calm drift window shrank the
        //    same way (its absolute ceiling fell 30.75 s → 22.78 s).
        assert_eq!(WaterfallKind::WEATHER_SPEED_LIFT, 1.35);
        let g = geometry();
        let mut rng = PetalRng::with_seed(1060);
        let calm = calm_weather();
        for _ in 0..240 {
            let drop = spawn_waterfall(1, &mut rng, &g, NORMAL_PROFILE, WaterfallKind::Rain, &calm, None);
            let fall = drop.duration_secs * IMPACT_RAIN;
            assert!(
                fall >= 8.5 * 0.16 / 1.35 - 1e-3 && fall <= 15.0 * 0.16 / 1.35 + 1e-3,
                "the droplet's lifted fall window: {fall}s"
            );
            let flake =
                spawn_waterfall(2, &mut rng, &g, NORMAL_PROFILE, WaterfallKind::Snow, &calm, None);
            let flake_fall = flake.duration_secs * IMPACT_SNOW;
            assert!(
                flake_fall >= 8.5 * 0.60 / 1.35 - 1e-3
                    && flake_fall <= 15.0 * 2.05 / 1.35 + 1e-3,
                "the flake's lifted drift window: {flake_fall}s"
            );
            assert!(
                flake_fall <= 15.0 * 2.05 / 1.35 + 1e-3,
                "the retired unlifted ceiling (30.75 s) is gone"
            );
        }
        // ── The CONTENT surface never settles a bank — a long stormy
        //    pour over the wide panel flies flakes and lands them, but
        //    the drift only ever gathers on the sidebar island: no
        //    bank plants, no snowbank span paints, and the flakes land
        //    on the BARE ground band (never on a bank surface).
        weather_force(WeatherMood::Stormy, 30.0);
        let content_geometry = PetalGeometry::for_content(1400.0, 800.0, 1.0, false);
        let band = content_geometry.ground_band();
        let mut content = PetalEmitterState::new();
        content.set_surface(PetalSurface::Content);
        content.set_geometry(content_geometry);
        content.set_kind(WaterfallKind::Snow);
        for _ in 0..2_000 {
            content.advance(tick, &mut rng, &palette);
        }
        assert!(
            content.snowbank.is_none(),
            "the content panel never gathers a drift"
        );
        assert!(
            !content.spans.iter().any(|span| span.snowbank),
            "no bank span ever paints on the content panel"
        );
        assert!(
            !content.petals.is_empty(),
            "the content panel keeps its flakes"
        );
        // The content flakes still LAND — every snow motion's end sits
        // on the bare ground band (the bank surface draw is gone there).
        for motion in &content.petals {
            if motion.motion.kind == WaterfallKind::Snow {
                assert!(
                    motion.motion.end.1 <= content_geometry.height - 2.0 + 1e-4
                        && motion.motion.end.1
                            >= content_geometry.height - band - 1e-4,
                    "the content flake lands on the bare band: {}",
                    motion.motion.end.1
                );
            }
        }
        // ── The SIDEBAR island keeps its own drift — the SAME storm
        //    settles exactly one bank inside the island's rim, exactly
        //    as v0.9.103 shipped it (the landing-ON-the-bank contract
        //    stays the sidebar's own).
        let mut island = PetalEmitterState::new();
        island.set_geometry(g);
        island.set_kind(WaterfallKind::Snow);
        for _ in 0..600 {
            island.advance(tick, &mut rng, &palette);
        }
        let bank = island
            .snowbank
            .expect("the sidebar island keeps its own drift");
        assert!(
            island.spans.iter().any(|span| span.id == bank.id && span.snowbank),
            "the sidebar's bank span paints inside the island"
        );
        // ── The drift never leaks across a surface switch — a sidebar
        //    emitter that (defensively) turns Content-side melts its
        //    bank away with the garden, span and all.
        island.set_surface(PetalSurface::Content);
        assert!(island.snowbank.is_none(), "the surface switch melts the bank");
        assert!(
            !island.spans.iter().any(|span| span.snowbank),
            "the surface switch clears the bank's span"
        );
        // The tests' own sky is left calm for the batteries after.
        weather_force(WeatherMood::Balanced, 0.0);
    }

    /// v0.9.104: the WEATHER INK follows the THEME — the petals' own
    /// recipe, applied to the weather (the report: «به نظرم وصلش کن هم
    /// برف هم بارون رو به سیستم تم بزار رنگ قطره ها و اینجور چیزا رو
    /// از تم بگیره اینطوری دیگه مشکلی پیش نمیاد … برای سیستم تم
    /// میتونی از انیمیشن گلبرگ ها الهام بگیری»). The ink derives IN
    /// RUST from the theme's resolved tokens — the TEXT ink with a
    /// whisper of the SECONDARY hue — so a DARK theme keeps its
    /// near-white snow (the approved look) while a LIGHT theme gets a
    /// deep slate ink that reads plainly on the white canvas (the
    /// retired v0.9.103 CSS-side `--snow-ink` mix kept 80% white and
    /// stayed near-white on the light canvases: «برف هنوز توی تم سفید
    /// خرابه»). Every weather span that must not vanish bakes it: the
    /// flake's flight, the snowbank, and the storm's bolt; the plain
    /// rain streak keeps its own `--fill` palette entry (the theme's
    /// accent variations — the petals' system, already theme-driven).
    #[test]
    fn v0104_the_weather_ink_follows_the_theme() {
        // ── The DERIVATION — the dark theme's near-white text keeps the
        //    ink near-white; the light theme's near-black text turns it
        //    into a deep slate that clears 4.5:1 on the light canvas;
        //    both carry the theme's violet whisper (the blue channel
        //    leads the red on the violet theme).
        let dark = PetalPalette::from_tokens("#B48CE8", "#D5ADE0", "#9D97C5", "#EBE7F1");
        let light = PetalPalette::from_tokens("#6D4BA3", "#8B6BBF", "#938FC0", "#252932");
        let ink_of = |hex: &str| {
            let hex = hex.trim_start_matches('#');
            (
                u8::from_str_radix(&hex[0..2], 16).unwrap(),
                u8::from_str_radix(&hex[2..4], 16).unwrap(),
                u8::from_str_radix(&hex[4..6], 16).unwrap(),
            )
        };
        let dark_ink = ink_of(dark.weather_ink());
        assert!(
            dark_ink.0 >= 200 && dark_ink.1 >= 200 && dark_ink.2 >= 200,
            "the dark theme keeps its near-white snow: {}",
            dark.weather_ink()
        );
        assert!(
            dark_ink.2 > dark_ink.0,
            "the ink carries the theme's hue whisper: {}",
            dark.weather_ink()
        );
        let light_ink = ink_of(light.weather_ink());
        assert!(
            light_ink.0 <= 100 && light_ink.1 <= 100 && light_ink.2 <= 110,
            "the light theme's ink is a deep slate: {}",
            light.weather_ink()
        );
        // The WCAG contrast of the light ink on the resolver's light
        // canvas seed (#F3F3F3) — the resolver guarantees the TEXT
        // itself ≥ 4.5:1 and the 18% hue whisper keeps it.
        let luminance = |c: (u8, u8, u8)| {
            let channel = |v: u8| {
                let s = v as f64 / 255.0;
                if s <= 0.04045 {
                    s / 12.92
                } else {
                    ((s + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * channel(c.0) + 0.7152 * channel(c.1) + 0.0722 * channel(c.2)
        };
        let canvas = ink_of("#F3F3F3");
        let contrast = (luminance(canvas) + 0.05) / (luminance(light_ink) + 0.05);
        assert!(
            contrast >= 4.5,
            "the light ink clears 4.5:1 on the light canvas: {contrast:.2} ({})",
            light.weather_ink()
        );
        // ── The BAKING — the flake's flight and the storm's bolt
        //    carry the ink; the bank's span bakes its own LIFTED ink;
        //    a blossom's flight and a plain droplet's carry none (they
        //    ride --fill, the theme's own palette — the petals'
        //    system).
        let g = geometry();
        let mut rng = PetalRng::with_seed(1040);
        let still = calm_weather();
        let flake = spawn_waterfall(
            1,
            &mut rng,
            &g,
            NORMAL_PROFILE,
            WaterfallKind::Snow,
            &still,
            None,
        );
        let flake_css = petal_css(&flake, Duration::ZERO, &dark);
        assert!(flake_css.contains(&format!("--weather-ink:{};", dark.weather_ink())));
        let drop = spawn_waterfall(
            2,
            &mut rng,
            &g,
            NORMAL_PROFILE,
            WaterfallKind::Rain,
            &still,
            None,
        );
        assert!(
            !petal_css(&drop, Duration::ZERO, &dark).contains("--weather-ink:"),
            "the plain droplet rides its own --fill palette entry"
        );
        let bolt = spawn_lightning(3, &mut rng, &g);
        assert!(petal_css(&bolt, Duration::ZERO, &dark)
            .contains(&format!("--weather-ink:{};", dark.weather_ink())));
        let blossom = spawn_petal(4, &mut rng, &g, NORMAL_PROFILE);
        assert!(!petal_css(&blossom, Duration::ZERO, &dark).contains("--weather-ink:"));
        // The bank's span bakes its OWN ink — the weather ink lifted
        // toward white: the dark theme's drift stays near-white while
        // the light theme's drift lands on a soft readable MID tone
        // (never the raw ink's black mass, never an invisible white).
        let dark_bank = ink_of(dark.bank_ink());
        assert!(
            dark_bank.0 >= 200 && dark_bank.1 >= 200 && dark_bank.2 >= 200,
            "the dark theme's bank keeps its white drift: {}",
            dark.bank_ink()
        );
        let light_bank = ink_of(light.bank_ink());
        assert!(
            light_bank.0 >= 120 && light_bank.0 <= 200,
            "the light theme's bank lands on a soft mid tone ({}), never a black mass, never an invisible white",
            light.bank_ink()
        );
        assert!(light_bank.0 > light_ink.0, "the bank ink lifts the weather ink");
        let bank = Snowbank::settle(5, &mut rng);
        assert!(bank
            .span(&light)
            .css
            .contains(&format!("--bank-ink:{};", light.bank_ink())));
        // The emitter's rebake carries the fresh inks: a palette flip
        // repaints the standing bank in place.
        let mut emitter = PetalEmitterState::new();
        emitter.snowbank = Some(Snowbank::settle(6, &mut rng));
        emitter.rebake_spans(&light);
        assert!(emitter
            .spans
            .iter()
            .any(|span| span.css.contains(&format!("--bank-ink:{};", light.bank_ink()))));
    }

    /// v0.9.100: the SNOWSTORM — the stormy sky reshapes the Snow
    /// family: ~20% of the draws become RAIN droplets («یه بارون هم
    /// همراه برف هست»), the flakes fly FASTER (the storm's own speed
    /// window) and a touch BIGGER, the wind's lean carries into the
    /// landing, and the SNOWBANK settles at the bottom of the surface
    /// while the storm lasts («کف برنامه هم برفی عه») — melting away
    /// over its own countdown once the sky calms, settling back in if
    /// the storm returns mid-melt.
    #[test]
    fn v0100_the_snowstorm_mixes_its_rain_and_settles_its_bank() {
        let _sky = WEATHER_TEST_LOCK
            .lock()
            .expect("the weather battery lock is poisoned");
        let g = geometry();
        let storm = WeatherState {
            mood: WeatherMood::Stormy,
            wind_lean: 30.0,
            ..calm_weather()
        };
        let mut rng = PetalRng::with_seed(102);
        // The mixed rain: roughly one draw in five is a droplet.
        let mut droplets = 0usize;
        let mut flakes = 0usize;
        let mut storm_flake_seen = false;
        for _ in 0..300 {
            let motion =
                spawn_waterfall(1, &mut rng, &g, NORMAL_PROFILE, WaterfallKind::Snow, &storm, None);
            match motion.kind {
                WaterfallKind::Rain => {
                    droplets += 1;
                    assert_eq!(motion.impact, Some(IMPACT_RAIN));
                }
                _ => {
                    flakes += 1;
                    assert_eq!(motion.impact, Some(IMPACT_SNOW));
                    // The storm's flakes run bigger than the calm
                    // window's whole band.
                    if motion.glyph_size > 5.5 {
                        storm_flake_seen = true;
                    }
                    // The storm's wind carries into the landing (a
                    // right lean lands the flake right of its lane
                    // draw — the calm keeps the lane geometry).
                    assert!(
                        motion.end.0 >= g.inset_x - 8.0 - 1e-4
                            && motion.end.0 <= g.width - g.inset_x + 8.0 + 1e-4,
                        "the blizzard's drift left the surface: {}",
                        motion.end.0
                    );
                }
            }
        }
        assert!(droplets >= 35 && droplets <= 95, "the sleet share: {droplets}/300");
        assert!(flakes >= 205, "the snowstorm keeps its flakes: {flakes}/300");
        assert!(storm_flake_seen, "the storm's flakes run bigger");
        // The calm sky never mixes a drop in.
        for _ in 0..60 {
            let motion =
                spawn_waterfall(1, &mut rng, &g, NORMAL_PROFILE, WaterfallKind::Snow, &calm_weather(), None);
            assert_eq!(motion.kind, WaterfallKind::Snow, "the calm snowfall is pure");
        }
        // The SNOWBANK lifecycle, through the emitter itself (the sky
        // forced stormy → the bank settles; forced calm → it melts
        // over its countdown and leaves; the storm back → it settles
        // again).
        let palette = PetalPalette::from_tokens("#B48CE8", "#D5ADE0", "#9D97C5", "#EBE7F1");
        weather_force(WeatherMood::Stormy, 20.0);
        let mut emitter = PetalEmitterState::new();
        emitter.set_geometry(g);
        emitter.set_kind(WaterfallKind::Snow);
        let tick = Duration::from_millis(33);
        for _ in 0..60 {
            emitter.advance(tick, &mut rng, &palette);
        }
        let bank_id = emitter
            .snowbank
            .expect("the storm settles its bank")
            .id;
        let bank_span = emitter
            .spans
            .iter()
            .find(|span| span.id == bank_id)
            .expect("the bank's span rides the cache");
        assert!(bank_span.snowbank, "the bank's span carries its own flag");
        assert!(bank_span.css.contains("--depth:"), "the bank bakes its depth");
        assert!(!bank_span.css.contains("--melt:"), "a standing bank never melts");
        // The storm leaves — the melt begins on the very next tick.
        weather_force(WeatherMood::Calm, 0.0);
        emitter.advance(tick, &mut rng, &palette);
        assert!(
            emitter.snowbank.unwrap().melt_in.is_some(),
            "the calm sky starts the melt"
        );
        let bank_span = emitter
            .spans
            .iter()
            .find(|span| span.id == bank_id)
            .expect("the melting bank's span stays");
        assert!(bank_span.css.contains("--melt:"), "the melt bakes its css");
        // The melt runs out — the bank leaves.
        for _ in 0..400 {
            emitter.advance(tick, &mut rng, &palette);
        }
        assert!(emitter.snowbank.is_none(), "the melt finishes");
        assert!(
            !emitter.spans.iter().any(|span| span.id == bank_id),
            "the melted bank's span is gone"
        );
        // The storm returns — a fresh bank settles.
        weather_force(WeatherMood::Stormy, 20.0);
        for _ in 0..60 {
            emitter.advance(tick, &mut rng, &palette);
        }
        assert!(emitter.snowbank.is_some(), "the returning storm settles a fresh bank");
        // Leaving the Snow family clears the bank outright.
        emitter.set_kind(WaterfallKind::Flower);
        assert!(emitter.snowbank.is_none(), "leaving Snow melts the bank at once");
        // The tests' own sky is left calm for the batteries after.
        weather_force(WeatherMood::Balanced, 0.0);
    }

    /// v0.9.97→v0.9.100: the STORMY-mood emitter draws its occasional
    /// lightning — storm and Normal mode only, never under a calm or
    /// balanced sky and never under the Reduced profile (a strobing
    /// flash is exactly what reduced motion asks to avoid). The retired
    /// night-hour window is gone: the storm owns the flash, whatever
    /// the clock says.
    #[test]
    fn v0997_the_emitter_draws_lightning_under_its_storm_only() {
        let _sky = WEATHER_TEST_LOCK
            .lock()
            .expect("the weather battery lock is poisoned");
        let g = geometry();
        let palette = PetalPalette::from_tokens("#B48CE8", "#D5ADE0", "#9D97C5", "#EBE7F1");
        let tick = Duration::from_millis(33);
        // A long storm run: with the fixed seed the 0.3% draws land —
        // the seed makes the whole sequence deterministic.
        weather_force(WeatherMood::Stormy, 12.0);
        let mut storm = PetalEmitterState::new();
        storm.set_geometry(g);
        storm.set_kind(WaterfallKind::Rain);
        let mut rng = PetalRng::with_seed(23);
        // The flash lives under a second, so the check must catch it
        // WHILE it flies — scan every tick's live spans, not the end
        // state (a flash drawn at tick 400 is long expired at 12000).
        let mut saw_flash = false;
        for _ in 0..12000 {
            storm.advance(tick, &mut rng, &palette);
            if storm.spans.iter().any(|span| span.lightning) {
                saw_flash = true;
                break;
            }
        }
        assert!(saw_flash, "a 12000-tick storm run draws at least one flash");
        // The very same seed under a CALM sky: never a flash at ANY
        // tick of the whole run (the mood gates the draw, not the
        // clock).
        weather_force(WeatherMood::Calm, 0.0);
        let mut calm_sky = PetalEmitterState::new();
        calm_sky.set_geometry(g);
        calm_sky.set_kind(WaterfallKind::Rain);
        let mut rng = PetalRng::with_seed(23);
        for _ in 0..12000 {
            calm_sky.advance(tick, &mut rng, &palette);
            assert!(
                !calm_sky.spans.iter().any(|span| span.lightning),
                "a calm-sky tick never flashes"
            );
        }
        // And under the STORM again but the Reduced profile: the flash
        // is a vestibular trigger, the reduced-motion cut stays.
        weather_force(WeatherMood::Stormy, 12.0);
        let mut calm = PetalEmitterState::new();
        calm.set_geometry(g);
        calm.set_kind(WaterfallKind::Rain);
        calm.set_mode(PetalMotionMode::Reduced);
        let mut rng = PetalRng::with_seed(23);
        for _ in 0..12000 {
            calm.advance(tick, &mut rng, &palette);
            assert!(
                !calm.spans.iter().any(|span| span.lightning),
                "the Reduced profile never flashes"
            );
        }
        // The tests' own sky is left balanced for the batteries after.
        weather_force(WeatherMood::Balanced, 0.0);
    }

    /// v0.9.66: the explorer RATIO — the field report's own words: "reduce
    /// the percentage of the fish that turn 180 degrees — every 100 fish,
    /// 1 should turn". A large seeded sample through the REAL dispatcher
    /// (`spawn_fish` — never the private arms directly) pins the draw at
    /// ~1%: the turn stays a REAL ±180° out-and-back when it happens, it
    /// is simply an event now, not a habit. The bounds ride ±4σ of the
    /// binomial (n = 60 000 draws, p = 0.01 → expected 600, σ ≈ 24.5),
    /// so a healthy generator sits comfortably inside while any drift of
    /// even half a percent busts out.
    #[test]
    fn explorers_turn_one_in_every_hundred_fish() {
        let g = geometry();
        let mut rng = PetalRng::with_seed(966);
        let draws = 60_000;
        let mut fish = 0;
        let mut explorers = 0;
        for _ in 0..draws {
            let motion = spawn_fish(1, &mut rng, &g, NORMAL_PROFILE);
            fish += 1;
            if motion.rotation_total.abs() >= 170.0 {
                explorers += 1;
                // The turn is still the REAL baked half-turn.
                assert!(
                    (motion.rotation_total - 180.0).abs() < 0.01
                        || (motion.rotation_total + 180.0).abs() < 0.01,
                    "the explorer turned {}",
                    motion.rotation_total
                );
                // …and it still swims HOME to rest inside the surface.
                let home = motion.end.0;
                assert!(
                    home >= 0.04 * g.width && home <= 0.28 * g.width
                        || home >= g.width - 0.28 * g.width
                            && home <= g.width - 0.04 * g.width,
                    "the explorer rested off-home: {home}"
                );
            } else {
                // The crosser keeps at most its ±16° banked lean.
                assert!(motion.rotation_total.abs() <= 16.0);
            }
        }
        assert_eq!(fish, draws);
        // ONE IN EVERY HUNDRED — 1% ± 4σ (0.833%..1.167% of the draws).
        assert!(
            explorers >= 500 && explorers <= 700,
            "the explorer draw drifted off 1-in-100: {explorers} of {draws}"
        );
        let ratio = explorers as f32 / draws as f32;
        assert!(ratio < 0.035, "the turn is still a habit: {ratio:.4}");
    }

    /// v0.9.68: the PERENNIAL GARDEN — the seaweed's own model (a field
    /// report: "the seaweed count is variable — that's not good; the
    /// sidebar panel should carry exactly TWO strands and the content
    /// panel THREE; once spawned they must never disappear; when the
    /// window is resized they must stay exactly where they spawned at
    /// the bottom"). The strand roots at its own stratified x, the
    /// height keeps the v0.9.64 report's "random sizes" range, the sway
    /// is the looping ±4–9° around a small lean, and the emitter plants
    /// EXACTLY the per-surface count ONCE and keeps it for the whole
    /// session: nothing re-rolls, nothing expires, a resize never moves
    /// a root, and only the Off mode, a family switch away from Ocean or
    /// a too-small surface uproots the garden.
    #[test]
    fn the_perennial_garden_plants_the_exact_count_and_never_lets_go() {
        let g = geometry();
        let mut rng = PetalRng::with_seed(71);
        // The plant: every strand roots INSIDE its own slot of the
        // stratified spread, keeps the report's height range, and rolls
        // its own sway and lean.
        let palette = PetalPalette::from_tokens("#B48CE8", "#D5ADE0", "#9D97C5", "#EBE7F1");
        for count in [2usize, 3, 8] {
            for slot in 0..count {
                let strand = plant_seaweed(slot as u64 + 1, &mut rng, &g, slot, count);
                let inset = g.inset_x;
                let usable = g.width - 2.0 * inset;
                let slot_width = usable / count as f32;
                let slot_lo = inset + slot_width * slot as f32;
                assert!(
                    strand.root_x >= slot_lo && strand.root_x <= slot_lo + slot_width,
                    "strand {} of {} rooted outside its slot: {}",
                    slot,
                    count,
                    strand.root_x
                );
                assert!(strand.height >= 34.0 && strand.height <= 88.0);
                assert!(strand.sway_amplitude_deg >= 4.0 && strand.sway_amplitude_deg <= 9.0);
                assert!(strand.lean_deg.abs() <= 6.0);
                assert!(strand.sway_secs >= 3.6 && strand.sway_secs <= 8.5);
                assert!(strand.peak_opacity >= 0.50 && strand.peak_opacity <= 0.75);
                assert!((strand.colour as usize) < PetalPalette::COLOURS);
                // The strand's css bakes the anchor and the sway window.
                let css = seaweed_css(&strand, Duration::ZERO, false, &palette);
                assert!(css.contains(&format!("--rootx:{:.1}px;", strand.root_x)));
                assert!(css.contains(&format!("--size:{:.1}px;", strand.height)));
                assert!(css.contains(&format!("--swayd:{:.2}s;", strand.sway_secs)));
                assert!(css.contains("--waked:1.6s;"));
                // A woken strand's re-emit never fades in again, and the
                // sway delay carries the garden clock's phase.
                let css_woken =
                    seaweed_css(&strand, Duration::from_secs_f32(12.0), true, &palette);
                assert!(css_woken.contains("--waked:0s;"));
                let cycle = 2.0 * strand.sway_secs;
                let expected = 12.0f32.rem_euclid(cycle);
                assert!(css_woken.contains(&format!("--swaydelay:-{:.3}s;", expected)));
            }
        }

        // The emitter: the SIDEBAR surface plants EXACTLY 2 strands, the
        // CONTENT surface EXACTLY 8 (v0.9.80) — at once, on the first
        // meaningful tick — and both counts HOLD through a very long
        // window (the strand never expires; the count never creeps).
        let run = |surface| {
            let mut state = PetalEmitterState::new();
            state.set_surface(surface);
            state.set_geometry(match surface {
                PetalSurface::Sidebar => geometry(),
                PetalSurface::Content => {
                    PetalGeometry::for_content(1400.0, 800.0, 1.0, false)
                }
            });
            state.set_kind(WaterfallKind::Ocean);
            let mut rng = PetalRng::with_seed(79);
            let expected = PetalEmitterState::garden_count(surface);
            let mut peak = 0usize;
            for _ in 0..4000 {
                state.advance(Duration::from_millis(33), &mut rng, &palette);
                peak = peak.max(state.garden.len());
                assert!(state.garden.len() <= expected);
            }
            (state, peak)
        };
        let (mut island, island_peak) = run(PetalSurface::Sidebar);
        assert_eq!(island_peak, 2, "the island must carry exactly 2 strands");
        assert_eq!(island.garden.len(), 2);
        let (content, content_peak) = run(PetalSurface::Content);
        assert_eq!(content_peak, 8, "the content panel must carry exactly 8");
        assert_eq!(content.garden.len(), 8);

        // A window resize NEVER moves a root: the strands keep their
        // exact x through every geometry change (the CSS anchors the
        // seabed, so the height needs no re-root either).
        let before: Vec<(u64, f32, f32)> = island
            .garden
            .iter()
            .map(|strand| (strand.id, strand.root_x, strand.height))
            .collect();
        island.set_geometry(PetalGeometry::from_window(1600.0, 1040.0, 1.0));
        let mut rng = PetalRng::with_seed(81);
        for _ in 0..200 {
            island.advance(Duration::from_millis(33), &mut rng, &palette);
        }
        let after: Vec<(u64, f32, f32)> = island
            .garden
            .iter()
            .map(|strand| (strand.id, strand.root_x, strand.height))
            .collect();
        assert_eq!(before, after, "a resize re-rolled the garden");

        // The garden rides the span cache: every strand has a perennial
        // span, and the garden spans survive while the stream culls.
        let perennials = island
            .span_list()
            .iter()
            .filter(|span| span.perennial)
            .count();
        assert_eq!(perennials, 2);

        // Off uproots the garden; returning replants it fresh.
        island.set_mode(PetalMotionMode::Off);
        assert!(island.garden.is_empty());
        let mut rng = PetalRng::with_seed(83);
        island.set_mode(PetalMotionMode::Normal);
        for _ in 0..100 {
            island.advance(Duration::from_millis(33), &mut rng, &palette);
        }
        assert_eq!(island.garden.len(), 2);

        // Leaving the Ocean family uproots it too; returning replants.
        let (mut content, _) = run(PetalSurface::Content);
        content.set_kind(WaterfallKind::Flower);
        assert!(content.garden.is_empty());
        let mut rng = PetalRng::with_seed(85);
        content.set_kind(WaterfallKind::Ocean);
        for _ in 0..100 {
            content.advance(Duration::from_millis(33), &mut rng, &palette);
        }
        assert_eq!(content.garden.len(), 8);
    }

    /// v0.9.68: the COLOUR SPLITS — the fish keep the theme's default
    /// colour exactly 40% of the time and spread the other 60% across the
    /// nine varied entries; the seaweed garden keeps it 70%; and the
    /// palette itself is TEN theme-derived entries whose entry 0 IS the
    /// primary token (a field report: "از روی تمی که هست رنگ‌های مختلف
    /// بگیرن، هر ماهی رنگ خودشو داشته باشه ولی ۴۰ درصد ماهی‌ها رنگ دیفالت
    /// تم رو داشته باشن… برای علف‌ها ۷۰ درصدشان رنگ عادی تم").
    #[test]
    fn fish_and_seaweed_roll_the_theme_colour_splits() {
        let mut rng = PetalRng::with_seed(97);
        let draws = 40_000;
        let mut default_fish = 0usize;
        let mut fish_colours = std::collections::HashSet::new();
        for _ in 0..draws {
            let colour = fish_colour(&mut rng);
            if colour == 0 {
                default_fish += 1;
            } else {
                assert!((colour as usize) < PetalPalette::COLOURS);
                fish_colours.insert(colour);
            }
        }
        // 40% ± 4σ (σ = √(p·q/n) ≈ 0.0024 → ±0.97%).
        let default_share = default_fish as f32 / draws as f32;
        assert!(
            (default_share - 0.40).abs() < 0.010,
            "the fish default-colour share drifted: {default_share:.4}"
        );
        assert!(
            fish_colours.len() >= 8,
            "the varied fish entries never filled: {}",
            fish_colours.len()
        );

        let mut default_strands = 0usize;
        let mut strand_colours = std::collections::HashSet::new();
        for _ in 0..draws {
            let colour = seaweed_colour(&mut rng);
            if colour == 0 {
                default_strands += 1;
            } else {
                strand_colours.insert(colour);
            }
        }
        let strand_share = default_strands as f32 / draws as f32;
        assert!(
            (strand_share - 0.70).abs() < 0.012,
            "the seaweed default-colour share drifted: {strand_share:.4}"
        );
        assert!(!strand_colours.is_empty());

        // The palette: TEN entries, entry 0 the primary VERBATIM, and the
        // hue-shifted arms genuinely rotate the hue (a different fill).
        let palette = PetalPalette::from_tokens("#B48CE8", "#D5ADE0", "#9D97C5", "#EBE7F1");
        assert_eq!(palette.fill_string().len(), PetalPalette::COLOURS);
        assert_eq!(palette.fill_string()[0], "#B48CE8");
        assert_eq!(palette.fill_string()[1], "#D5ADE0");
        assert_ne!(palette.fill_string()[5], palette.fill_string()[0]);
        assert_ne!(palette.fill_string()[6], palette.fill_string()[0]);
        assert_ne!(palette.fill_string()[7], palette.fill_string()[1]);

        // hue_shift rotates the hue while keeping lightness: a neutral
        // grey never moves, a saturated colour does.
        assert_eq!(hue_shift((120, 120, 120), 90.0), (120, 120, 120));
        let shifted = hue_shift((200, 60, 160), 120.0);
        assert_ne!(shifted, (200, 60, 160));
        let (original, rotated) = ((200, 60, 160), shifted);
        let luminance = |rgb: (u8, u8, u8)| {
            (f32::from(rgb.0) + f32::from(rgb.1) + f32::from(rgb.2)) / 3.0
        };
        assert!((luminance(original) - luminance(rotated)).abs() < 8.0);
    }

    /// v0.9.64→v0.9.68: the PREVIEW RENDERER — emits one Ocean scene's
    /// live spans (stream css baked by the REAL `petal_css`, garden css
    /// by the REAL `seaweed_css`) as JSON for
    /// `scripts/preview/build_v0968_previews.py`, which wraps them in
    /// the page the visual check screenshots. v0.9.66's WHOLE-SHEET rule
    /// still applies: the builder embeds the entire stylesheet so a
    /// keyframe-name collision can never hide from the preview again.
    /// v0.9.68: the garden is a first-class scene member — three
    /// perennial strands (the content panel's own count) plus fish in
    /// their rolled colours and rising bubbles.
    /// Deliberately `#[ignore]`d — it is tooling, not a contract; run it
    /// by name:
    /// `cargo test -p sakura-netscope-gui --bin sakura-netscope-gui --
    /// render_v0968_preview_spans --ignored --nocapture`.
    #[test]
    #[ignore]
    fn render_v0968_preview_spans() {
        use std::fmt::Write as _;
        // The content-panel surface the ocean scene previews: 940×420.
        let g = PetalGeometry::for_content(940.0, 420.0, 1.0, false);
        // The palette rides the env (dark — the default — or light), the
        // same token pair the v0940 preview scenes ride; the seed rides
        // the env too, so a scene can be re-rolled without a recompile
        // (tooling ergonomics — the shipped defaults stay fixed).
        let light = std::env::var("PREVIEW_PALETTE")
            .map(|value| value.eq_ignore_ascii_case("light"))
            .unwrap_or(false);
        let palette = if light {
            PetalPalette::from_tokens("#6D4BA3", "#8B6BBF", "#938FC0", "#252932")
        } else {
            PetalPalette::from_tokens("#B48CE8", "#D5ADE0", "#9D97C5", "#EBE7F1")
        };
        let seed = std::env::var("PREVIEW_SEED")
            .ok()
            .and_then(|value| value.parse::<u64>().ok())
            .unwrap_or(2024);
        let mut rng = PetalRng::with_seed(seed);

        let mut json = String::from("[");

        // 1) The PERENNIAL GARDEN — the content panel's exact strand
        // count (v0.9.80: 8), planted through the REAL plant path and
        // rendered at a mid-session garden clock.
        let clock = Duration::from_secs_f32(17.0);
        let garden_total = PetalEmitterState::garden_count(PetalSurface::Content);
        for slot in 0..garden_total {
            let strand = plant_seaweed(slot as u64 + 1, &mut rng, &g, slot, garden_total);
            let css = seaweed_css(&strand, clock, true, &palette);
            let _ = write!(
                json,
                "{{\"css\":\"{}\",\"body\":\"garden\"}},",
                css.replace('"', "\\\"")
            );
        }

        // 2) The stream: a crosser and an explorer mid-flight, plus two
        // rising bubbles — all baked by the REAL petal_css at chosen
        // mid-flight ages.
        let mut motions: Vec<(PetalMotion, f32)> = Vec::new();
        let mut crosser = None;
        {
            // Mid-turn: the apex of the out-and-back.
            let explorer = spawn_explorer_fish(40, &mut rng, &g, NORMAL_PROFILE);
            motions.push((explorer, 0.50 * explorer.duration_secs));
        }
        let mut guard = 0;
        while crosser.is_none() && guard < 500 {
            guard += 1;
            let motion = spawn_fish(50, &mut rng, &g, NORMAL_PROFILE);
            if motion.rotation_total.abs() < 170.0 {
                crosser = Some(motion);
            }
        }
        if let Some(motion) = crosser {
            motions.push((motion, 0.42 * motion.duration_secs));
        }
        let mut bubbles = 0;
        while bubbles < 3 {
            let motion = spawn_waterfall(
                60 + bubbles as u64,
                &mut rng,
                &g,
                NORMAL_PROFILE,
                WaterfallKind::Ocean,
                &calm_weather(),
                None,
            );
            if !motion.fish {
                bubbles += 1;
                motions.push((motion, 0.35 * motion.duration_secs));
            }
        }
        for (motion, age) in &motions {
            let css = petal_css(motion, Duration::from_secs_f32(*age), &palette);
            let body = if motion.fish { "fish" } else { "bubble" };
            let _ = write!(
                json,
                "{{\"css\":\"{}\",\"body\":\"{}\",\"rotation_total\":{}}},",
                css.replace('"', "\\\""),
                body,
                motion.rotation_total
            );
        }
        json.pop();
        json.push(']');
        let file = if light {
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../scripts/preview/v0968_spans_light.json"
            )
        } else {
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../scripts/preview/v0968_spans.json")
        };
        std::fs::write(file, json).expect("the preview spans file writes");
    }

    /// v0.9.54: the BLINK family — the stars hold ONE random point for
    /// their whole short life (the opacity arc IS the blink), the meteors
    /// streak diagonally downward with the baked rotation that points the
    /// CSS tail exactly opposite the travel, and both fly far shorter
    /// lives than any blossom. The meteor roll is a probability, not a
    /// quota — over a large seeded sample both variants occur.
    #[test]
    fn blink_stars_hold_their_point_and_meteors_streak_downhill() {
        let g = geometry();
        let mut rng = PetalRng::with_seed(59);
        let mut stars = 0;
        let mut meteors = 0;
        for _ in 0..200 {
            let motion = spawn_blink(1, &mut rng, &g, NORMAL_PROFILE);
            assert_eq!(motion.kind, WaterfallKind::Blink);
            // The meteor flag is exactly "the member travels".
            assert_eq!(motion.meteor, motion.start != motion.end);
            if motion.meteor {
                meteors += 1;
                // The streak travels: downhill, bounded, 1–3 s — the
                // v0.9.62 RANDOM lifetime (a field report: "randomise
                // their lifetime between one and three seconds").
                assert!(motion.end.1 > motion.start.1, "the meteor falls");
                assert!(motion.duration_secs >= 1.0 && motion.duration_secs <= 3.0);
                // The baked rotation points the tail exactly opposite the
                // travel — head first, streak smoking behind.
                let travel = (motion.end.0 - motion.start.0, motion.end.1 - motion.start.1);
                let angle = travel.1.atan2(travel.0).to_degrees();
                assert!(
                    (motion.rotation_start - (angle + 180.0)).abs() < 0.01,
                    "the tail points {} vs {}",
                    motion.rotation_start,
                    angle + 180.0
                );
                assert_eq!(motion.rotation_total, 0.0);
                // Meteors never sway — they fly their own line.
                assert_eq!(motion.sway_h, 0.0);
            } else {
                stars += 1;
                // The star never travels — the Bézier is essentially the
                // one point.
                assert_eq!(motion.start, motion.end);
                let wander = (motion.control1.0 - motion.start.0).abs()
                    + (motion.control1.1 - motion.start.1).abs()
                    + (motion.control2.0 - motion.start.0).abs()
                    + (motion.control2.1 - motion.start.1).abs();
                assert!(wander <= 10.5, "the star's controls wandered {wander}px");
                // Short life: the blink lasts ~1.4–2.5 s under Normal.
                assert!(
                    motion.duration_secs >= NORMAL_PROFILE.flight_secs.0 / 6.0 - 0.01
                        && motion.duration_secs <= NORMAL_PROFILE.flight_secs.1 / 6.0 + 0.01
                );
                // A star is a round dot — no rotation of any kind.
                assert_eq!(motion.rotation_start, 0.0);
                assert_eq!(motion.rotation_total, 0.0);
            }
            // Both variants share the bright, small family ink.
            assert!(motion.peak_opacity >= 0.66 && motion.peak_opacity <= 1.0);
            assert!(motion.glyph_size >= 2.0 && motion.glyph_size <= 5.0);
        }
        // Both variants occur over the seeded sample (≈22% meteors).
        assert!(stars > 100, "stars {stars}");
        assert!(meteors > 20, "meteors {meteors}");
        assert!(meteors < 80, "the meteor roll {meteors} of 200");
        // The dispatcher's arm.
        assert_eq!(
            spawn_waterfall(
                1,
                &mut rng,
                &g,
                NORMAL_PROFILE,
                WaterfallKind::Blink,
                &calm_weather(),
                None,
            )
            .kind,
            WaterfallKind::Blink
        );
    }

    /// v0.9.54: the FAMILY SWITCH — the emitter regenerates its population
    /// under the new look (a bubble mid-rise is not a falling blossom),
    /// the spans carry the family (and the meteor flag) the renderer keys
    /// on, and every family rides the SAME baked-css contract, so the
    /// flight baking itself never branches on the family.
    #[test]
    fn a_kind_switch_regenerates_the_population_under_the_new_look() {
        let g = geometry();
        let mut rng = PetalRng::with_seed(61);
        let palette = PetalPalette::from_tokens("#B48CE8", "#D5ADE0", "#9D97C5", "#EBE7F1");
        let mut state = PetalEmitterState::new();
        state.set_geometry(g);
        for _ in 0..600 {
            state.advance(Duration::from_millis(33), &mut rng, &palette);
        }
        assert!(!state.petals.is_empty());
        assert!(
            state
                .petals
                .iter()
                .all(|instance| instance.motion.kind == WaterfallKind::Flower)
        );
        assert!(
            state
                .span_list()
                .iter()
                .all(|span| span.kind == WaterfallKind::Flower && !span.meteor)
        );

        // The switch itself clears the old family's in-flight members…
        state.set_kind(WaterfallKind::Ocean);
        assert!(state.petals.is_empty());
        assert!(state.span_list().is_empty());
        // …and the stream re-populates purely under the new family, with
        // every span carrying the family and the SAME css contract.
        // v0.9.62: the Ocean family surfaces BOTH of its members — the
        // rising bubbles AND the swimming fish (≈12% of the draws).
        let mut seen_fish = false;
        for _ in 0..600 {
            state.advance(Duration::from_millis(33), &mut rng, &palette);
            for span in state.span_list() {
                seen_fish |= span.fish;
            }
        }
        assert!(!state.petals.is_empty());
        assert!(
            state
                .petals
                .iter()
                .all(|instance| instance.motion.kind == WaterfallKind::Ocean)
        );
        // v0.9.68: the span cache also carries the garden's perennial
        // strands — the stream's own spans are the non-perennial ones.
        let stream_spans: Vec<&PetalSpan> = state
            .span_list()
            .iter()
            .filter(|span| !span.perennial)
            .collect();
        for (span, instance) in stream_spans.iter().zip(state.petals.iter()) {
            assert_eq!(span.id, instance.motion.id);
            assert_eq!(span.kind, WaterfallKind::Ocean);
            assert!(!span.meteor);
            assert_eq!(span.fish, instance.motion.fish);
            if span.fish {
                // v0.9.64: the nose still ENTERS head-first — the first
                // waypoint sits at the entry nose (0° or 180°, ± the
                // entry flutter and the tiny lean) — and what the flight
                // does afterwards is the member's own: the CROSSER holds
                // its bearing through at most the ±16° banked lean and
                // the ±9° tail wag, while the EXPLORER ends facing the
                // OTHER way (the full 180° turn the field report asked
                // for).
                let deg = |name: &str| -> f32 {
                    span.css
                        .split(name)
                        .nth(1)
                        .unwrap()
                        .split(';')
                        .next()
                        .unwrap()
                        .trim_end_matches("deg")
                        .parse::<f32>()
                        .unwrap()
                };
                let bearing_ok = |value: f32| -> bool {
                    let folded = value.rem_euclid(360.0);
                    (folded - 0.0).abs() <= 10.0
                        || (folded - 180.0).abs() <= 10.0
                        || (folded - 360.0).abs() <= 10.0
                };
                let r_start = deg("--r0:");
                let r_end = deg("--r10:");
                assert!(
                    bearing_ok(r_start),
                    "the fish entered sideways: {r_start}"
                );
                if instance.motion.rotation_total.abs() >= 170.0 {
                    // The explorer really turned — the two bearings sit a
                    // half-turn apart.
                    assert!(
                        (r_end - r_start).abs() >= 160.0,
                        "the explorer never turned: {r_start} → {r_end}"
                    );
                    assert!(
                        bearing_ok(r_end),
                        "the explorer finished sideways: {r_end}"
                    );
                } else {
                    // The crosser keeps its bearing through the lean and
                    // the wag.
                    assert!(
                        (r_end - r_start).abs() <= 40.0,
                        "the crossing fish tumbled: {r_start} → {r_end}"
                    );
                }
            }
            assert!(
                span.css.starts_with("--d:")
                    && span.css.contains("--p10y:")
                    && span.css.contains("--s10:")
                    && span.css.contains("--o0:")
            );
        }
        assert!(seen_fish, "no fish ever surfaced in the ocean family");

        // The Blink family: stars AND meteors surface (≈24% of the draws
        // since v0.9.62), every span flagged accordingly.
        state.set_kind(WaterfallKind::Blink);
        assert!(state.petals.is_empty());
        let mut seen_meteor = false;
        let mut seen_star = false;
        for _ in 0..3000 {
            state.advance(Duration::from_millis(33), &mut rng, &palette);
            for span in state.span_list() {
                assert_eq!(span.kind, WaterfallKind::Blink);
                seen_meteor |= span.meteor;
                seen_star |= !span.meteor;
            }
        }
        assert!(seen_meteor, "no meteor ever surfaced");
        assert!(seen_star, "no star ever surfaced");
        assert!(
            state
                .petals
                .iter()
                .all(|instance| instance.motion.kind == WaterfallKind::Blink)
        );

        // Re-setting the SAME family is a no-op — a control echo never
        // resets the stream.
        let population_before = state.petals.len();
        state.set_kind(WaterfallKind::Blink);
        assert_eq!(state.petals.len(), population_before);
        assert_eq!(state.span_list().len(), state.petals.len());
    }

    /// v0.9.55→v0.9.62: the family's own DENSITY BUMP — v0.9.55 lifted the
    /// families ~10% ("a little more of the bubbles and a little more of
    /// the blinks/meteors — around ten percent more"); v0.9.62 lifts BOTH
    /// families to 1.45× (a field report: "fifteen percent more bubbles
    /// plus the fish; thirty percent more twinkles; ten percent more
    /// meteors"). The Blossom baseline stays byte-identical (factor 1.0);
    /// the Ocean and Blink families fly 1.45× denser: their population cap
    /// lifts 18→26 under Normal (9 under Reduced) AND — the part that
    /// actually shows on screen — their spawn cadence tightens by the same
    /// 1.45, because a family's steady on-screen count is cadence-bound
    /// (rate × life), not cap-bound. Over one fixed window the Ocean and
    /// Blink families therefore out-spawn the flower baseline by ~45%
    /// — the report's own arithmetic, netting the bubbles their +15%
    /// (even after the fish take their slice) and the twinkles their
    /// +30%.
    #[test]
    fn the_ocean_and_blink_families_fly_the_v0962_density_report() {
        // The factors themselves — the blossom untouched, the other two
        // lifted to 1.45 by the v0.9.62 field report.
        assert_eq!(WaterfallKind::Flower.population_factor(), 1.0);
        assert_eq!(WaterfallKind::Ocean.population_factor(), 1.45);
        assert_eq!(WaterfallKind::Blink.population_factor(), 1.45);

        let g = geometry();
        let palette = PetalPalette::from_tokens("#B48CE8", "#D5ADE0", "#9D97C5", "#EBE7F1");
        // The lifted cap never overflows: 18 × 1.45 rounds to 26, and
        // the stream honours it however the draws cluster.
        let mut bubbles = PetalEmitterState::new();
        bubbles.set_geometry(g);
        bubbles.set_kind(WaterfallKind::Ocean);
        let mut rng = PetalRng::with_seed(83);
        for _ in 0..3000 {
            bubbles.advance(Duration::from_millis(33), &mut rng, &palette);
        }
        assert!(bubbles.petals.len() <= 26, "exceeded the lifted cap");

        // The cadence is the visible half: count every NEW member the
        // same window draws per family (the flower runs the historical
        // cadence; the other two divide their interval draws by 1.45).
        // Both comparisons ride the SAME seed so the draw stream is
        // comparable family-to-family.
        let count_over_window = |kind: WaterfallKind, seed: u64| {
            let mut state = PetalEmitterState::new();
            state.set_geometry(g);
            state.set_kind(kind);
            let mut rng = PetalRng::with_seed(seed);
            let mut total = 0usize;
            for _ in 0..6000 {
                let before = state.petals.len();
                state.advance(Duration::from_millis(33), &mut rng, &palette);
                total += state.petals.len().saturating_sub(before);
            }
            total
        };
        let flower_spawns = count_over_window(WaterfallKind::Flower, 5);
        for (kind, spawns) in [
            (WaterfallKind::Ocean, count_over_window(WaterfallKind::Ocean, 5)),
            (WaterfallKind::Blink, count_over_window(WaterfallKind::Blink, 5)),
        ] {
            assert!(
                spawns > flower_spawns,
                "the {kind:?} cadence must out-spawn the flower baseline: \
                 {spawns} vs {flower_spawns}"
            );
            // ~45% — the report's own arithmetic (1.45×), never a
            // two-thirds more.
            assert!(
                (spawns as f32 / flower_spawns.max(1) as f32) < 1.65,
                "the {kind:?} cadence grew past the report's share: {spawns} vs {flower_spawns}"
            );
        }
    }

    /// v0.9.46: the FASTER ENTRY — the spawn band hugs the top edge, the
    /// fade-in window is roughly halved and the first control point dips
    /// deep enough that the blossom crosses into view promptly.
    #[test]
    fn the_spawn_entry_is_faster() {
        let g = geometry();
        let mut rng = PetalRng::with_seed(47);
        for _ in 0..120 {
            let motion = spawn_petal(1, &mut rng, &g, NORMAL_PROFILE);
            // The fade-in window is at most 8.5% of the flight (the
            // v0.9.40 band reached 16%).
            assert!(motion.fade_in_end <= 0.085, "fade-in end {}", motion.fade_in_end);
            // The first control point dips at least a fifth of the way
            // through the vertical travel.
            let v1 = (motion.control1.1 - motion.start.1)
                / (motion.end.1 - motion.start.1);
            assert!(v1 >= 0.20, "the first control point no longer dips: {v1}");
            // Every blossom is at full presence within 8.5% of its own
            // flight (the v0.9.40 entry could take twice that) — and at
            // least half-visible by 2%.
            let at = |fraction: f32| motion.sample(fraction).opacity;
            assert!(
                at(0.085) >= motion.peak_opacity * 0.97,
                "the entry fade still drags at 8.5% (fade_in_end {})",
                motion.fade_in_end
            );
            // And the entry is genuinely faster than v0.9.40: at 4% of
            // the flight every blossom is at least a quarter-lit (the
            // retired 0.075–0.16 window left a fresh blossom at ~4% of
            // its peak at the same point).
            assert!(
                at(0.04) >= motion.peak_opacity * 0.25,
                "a blossom is barely visible at 4% of its flight"
            );
        }
        // The spawn band hugs the top edge more closely: the deepest spawn
        // is never more than 70px above the island.
        assert!(g.spawn_above_max <= 70.0);
    }

    #[test]
    fn resizes_keep_the_flying_population_and_only_new_spawns_ride_the_fresh_geometry() {
        let mut rng = PetalRng::with_seed(31);
        let palette = PetalPalette::from_tokens("#B48CE8", "#D5ADE0", "#9D97C5", "#EBE7F1");
        let mut state = PetalEmitterState::new();
        state.set_geometry(geometry());
        // Grow a population.
        for _ in 0..600 {
            state.advance(Duration::from_millis(33), &mut rng, &palette);
        }
        assert!(!state.petals.is_empty());
        // v0.9.41: a significant resize NEVER wipes the flying population —
        // every blossom's whole trajectory was fully generated at spawn
        // (it already knows where it lands and how it travels), so the
        // survivors keep their EXACT immutable endpoints through the
        // resize and simply age out at their own destinations.
        let before: Vec<(u64, (f32, f32))> = state
            .petals
            .iter()
            .map(|instance| (instance.motion.id, instance.motion.end))
            .collect();
        assert!(before.len() > 3, "no population to carry through the resize");
        let taller = PetalGeometry::from_window(1280.0, 900.0, 1.0);
        state.set_geometry(taller);
        state.advance(Duration::from_millis(33), &mut rng, &palette);
        let after: Vec<(u64, (f32, f32))> = state
            .petals
            .iter()
            .map(|instance| (instance.motion.id, instance.motion.end))
            .collect();
        // Every survivor kept its own landing point — nothing restarted.
        for (id, end) in &after {
            assert!(
                before.iter().any(|(prior_id, prior_end)| {
                    prior_id == id && (prior_end.0 - end.0).abs() < 0.01 && (prior_end.1 - end.1).abs() < 0.01
                }),
                "blossom {id} lost its precomputed trajectory"
            );
        }
        // The fresh measurements apply to the NEXT spawns only: flying the
        // emitter on against the taller island for ~80 s (far past every
        // pre-resize flight of 8.5–15 s), every blossom aloft is a
        // post-resize spawn and they all land inside the NEW height band.
        for _ in 0..2400 {
            state.advance(Duration::from_millis(33), &mut rng, &palette);
        }
        assert!(!state.petals.is_empty());
        for instance in &state.petals {
            assert!(
                instance.motion.end.1 <= taller.height - taller.bottom_inset_min + 0.01,
                "a post-resize spawn landed above the fresh bottom band"
            );
            assert!(
                instance.motion.end.1 >= taller.height - taller.bottom_inset_max - 0.01,
                "a post-resize spawn landed below the fresh bottom band"
            );
        }
        // Sub-pixel polling noise obviously changes nothing either.
        state.set_geometry(PetalGeometry::from_window(1280.5, 640.4, 1.0));
        assert!(!state.petals.is_empty());
        // A too-small island still parks the emitter cleanly (the v0.9.40
        // clean-disable rule stands — only ordinary resizes stopped
        // wiping).
        let mut tiny = PetalEmitterState::new();
        tiny.set_geometry(PetalGeometry::from_window(300.0, 150.0, 1.0));
        for _ in 0..400 {
            assert!(!tiny.advance(Duration::from_millis(33), &mut rng, &palette));
        }
        assert!(tiny.petals.is_empty());
    }

    #[test]
    fn the_reduced_profile_is_calmer() {
        let reduced = REDUCED_PROFILE;
        assert_eq!(reduced.max_petals, 6);
        assert_eq!(reduced.spawn_interval_ms, (2600, 4100));
        assert_eq!(reduced.flight_secs, (12.5, 18.5));
        assert!((reduced.sway_factor - 0.58).abs() < 0.001);
        let g = geometry();
        let mut rng = PetalRng::with_seed(37);
        for _ in 0..40 {
            let motion = spawn_petal(1, &mut rng, &g, reduced);
            assert!(motion.duration_secs >= 12.5 && motion.duration_secs <= 18.5);
            assert!(motion.sway_h <= 31.0 * 0.58 + 0.01);
        }
        // The mode resolution ladder (v0.9.48): the level's OFF rung stops
        // and clears, the OS preference downgrades, everything else runs
        // Normal — the user's reduce-motion toggle no longer touches the
        // blossoms (the per-surface waterfall toggles speak for them).
        assert_eq!(
            PetalMotionMode::resolve("off", false),
            PetalMotionMode::Off
        );
        assert_eq!(
            PetalMotionMode::resolve("normal", true),
            PetalMotionMode::Reduced
        );
        assert_eq!(
            PetalMotionMode::resolve("half", false),
            PetalMotionMode::Normal
        );
        assert_eq!(
            PetalMotionMode::resolve("minimum", false),
            PetalMotionMode::Normal
        );
        assert_eq!(
            PetalMotionMode::resolve("full", false),
            PetalMotionMode::Normal
        );
    }

    #[test]
    fn the_palette_derives_ten_theme_variations() {
        let palette = PetalPalette::from_tokens("#B48CE8", "#D5ADE0", "#9D97C5", "#EBE7F1");
        for fill in &palette.fill {
            assert!(fill.starts_with('#') && fill.len() == 7, "{fill}");
        }
        for glow in &palette.glow {
            assert!(glow.starts_with("0 0 6px rgba("), "{glow}");
        }
        // v0.9.68: TEN distinct ink colours (the historical five plus the
        // five hue-shifted derivatives).
        let unique: std::collections::HashSet<&String> = palette.fill.iter().collect();
        assert_eq!(unique.len(), PetalPalette::COLOURS);
        // The index wraps safely at the new width.
        assert_eq!(palette.fill(10), palette.fill(0));
        // The baked css carries every presentation field: duration, the
        // negative resume delay, the glyph size, the palette fill and the
        // glow, and the full waypoint set.
        let motion = spawn_petal(
            1,
            &mut PetalRng::with_seed(23),
            &geometry(),
            NORMAL_PROFILE,
        );
        let css = petal_css(&motion, Duration::from_secs_f32(2.0), &palette);
        assert!(css.starts_with("--d:"));
        assert!(css.contains("--age:-2.000s;"));
        assert!(css.contains(&format!("--size:{:.1}px;", motion.glyph_size)));
        assert!(css.contains(&format!("--fill:{};", palette.fill(motion.colour))));
        assert!(css.contains("--glow:0 0 6px rgba("));
        assert!(css.contains("--p0x:") && css.contains("--p10y:") && css.contains("--r0:")
            && css.contains("--r10:") && css.contains("--s0:") && css.contains("--s10:")
            && css.contains("--o0:") && css.contains("--o10:"));
    }

    #[test]
    fn the_rng_is_deterministic_when_seeded_and_streams_differ() {
        let mut a = PetalRng::with_seed(99);
        let mut b = PetalRng::with_seed(99);
        for _ in 0..64 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
        let mut c = PetalRng::with_seed(100);
        assert_ne!(a.next_u64(), c.next_u64());
        // The uniform window.
        for _ in 0..1000 {
            let value = a.unit();
            assert!((0.0..1.0).contains(&value));
            let between = a.between(-2.5, 4.5);
            assert!(between >= -2.5 && between <= 4.5);
        }
        // Two entropy streams never collide on their first draws.
        assert_ne!(PetalRng::from_entropy().next_u64(), PetalRng::from_entropy().next_u64());
    }

    /// Preview tooling ONLY (never the app): with NETSCOPE_PETAL_DUMP set
    /// to a path, this writes the exact render frames the real model
    /// produces — every position, rotation, scale and opacity comes from
    /// `PetalMotion::frame`, so the v0940 HTML previews animate from
    /// Rust-owned numbers and the browser is never the source of truth.
    /// Inert without the env var, so ordinary test runs never touch the
    /// filesystem.
    #[test]
    fn dump_petal_frames_for_preview_tooling() {
        let path = match std::env::var("NETSCOPE_PETAL_DUMP") {
            Ok(path) if !path.is_empty() => path,
            _ => return,
        };
        let geometry = PetalGeometry::from_window(1280.0, 800.0, 1.0);
        // Both preview scenes' theme tokens (identical to the tokens the
        // v0940 preview HTML rides — dark and light) so the dumped palettes
        // match every rendered scene; the blossoms themselves carry only
        // their palette INDEX, the HTML picks the appearance.
        let palette_dark = PetalPalette::from_tokens("#B48CE8", "#D5ADE0", "#9D97C5", "#EBE7F1");
        let palette_light = PetalPalette::from_tokens("#6D4BA3", "#8B6BBF", "#938FC0", "#252932");

        fn blossom_json(
            id: u64,
            rng: &mut PetalRng,
            geometry: &PetalGeometry,
            profile: MotionProfile,
        ) -> serde_json::Value {
            let motion = spawn_petal(id, rng, geometry, profile);
            let samples: Vec<serde_json::Value> = (0..=64)
                .map(|step| {
                    let fraction = (step as f32 / 64.0).min(0.998);
                    let waypoint = motion.sample(fraction);
                    serde_json::json!({
                        "t": fraction,
                        "x": waypoint.x,
                        "y": waypoint.y,
                        "r": waypoint.rotation,
                        "s": waypoint.scale,
                        "o": waypoint.opacity,
                    })
                })
                .collect();
            serde_json::json!({
                "id": id,
                "duration": motion.duration_secs,
                "end": [motion.end.0, motion.end.1],
                "start": [motion.start.0, motion.start.1],
                "size": motion.glyph_size,
                "colour": motion.colour,
                "easing": format!("{:?}", motion.easing),
                "samples": samples,
            })
        }

        // Normal: a representative 16-blossom flight (seeded — the preview
        // stream is reproducible); Reduced: the calmer 4-blossom flight.
        let mut rng = PetalRng::with_seed(7);
        let normal: Vec<serde_json::Value> = (1..=16)
            .map(|id| blossom_json(id, &mut rng, &geometry, NORMAL_PROFILE))
            .collect();
        let mut rng = PetalRng::with_seed(11);
        let reduced: Vec<serde_json::Value> = (17..=20)
            .map(|id| blossom_json(id, &mut rng, &geometry, REDUCED_PROFILE))
            .collect();

        fn palette_json(palette: &PetalPalette) -> serde_json::Value {
            serde_json::json!({
                "fill": palette.fill_string(),
                "glow": palette.glow_string(),
                // v0.9.104: the weather ink rides the dump too, so the
                // preview scenes paint the snow/bolt surfaces with the
                // very ink the app bakes.
                "weather_ink": palette.weather_ink(),
            })
        }

        let document = serde_json::json!({
            "geometry": {
                "width": geometry.width,
                "height": geometry.height,
                "radius": geometry.radius,
            },
            "palettes": {
                "dark": palette_json(&palette_dark),
                "light": palette_json(&palette_light),
            },
            "normal": normal,
            "reduced": reduced,
        });
        std::fs::write(&path, document.to_string())
            .expect("the preview petal dump is writable");
    }

    /// v0.9.100 preview tooling (never the app): the preview dump — the RAIN, the SNOW (calm and
    /// storm, with the storm's mixed sleet and its settled snowbank)
    /// at live mid-session states so the visual pass can photograph
    /// the real baked spans — the same WHOLE-SHEET rule the earlier
    /// preview builders ride (the HTML embeds the entire main.css).
    /// Deliberately `#[ignore]`d; run it by name:
    /// `cargo test -p sakura-netscope-gui --bin sakura-netscope-gui --
    /// render_v0100_preview_spans --ignored --nocapture`.
    #[test]
    #[ignore]
    fn render_v0100_preview_spans() {
        let _sky = WEATHER_TEST_LOCK
            .lock()
            .expect("the weather battery lock is poisoned");
        let palette = PetalPalette::from_tokens("#B48CE8", "#D5ADE0", "#9D97C5", "#EBE7F1");
        let tick = Duration::from_millis(33);

        fn span_json(css: &str, cls: &str, body: &str) -> serde_json::Value {
            serde_json::json!({
                "css": css.replace('"', "\\\""),
                "cls": cls,
                "body": body,
            })
        }

        // The CALM rain — a light drizzle under the still sky (the
        // preview re-bakes each droplet at its LIVE age; a spawn-age
        // frame parks every drop above the top edge — invisible in a
        // still).
        weather_force(WeatherMood::Calm, 0.0);
        let mut calm_rain = PetalEmitterState::new();
        calm_rain.set_geometry(PetalGeometry::from_window(1280.0, 800.0, 1.0));
        calm_rain.set_kind(WaterfallKind::Rain);
        let mut rng = PetalRng::with_seed(202);
        for _ in 0..2200 {
            calm_rain.advance(tick, &mut rng, &palette);
        }
        let calm_rain_spans: Vec<serde_json::Value> = calm_rain
            .petals
            .iter()
            .filter(|instance| !instance.motion.lightning)
            .map(|instance| {
                span_json(
                    &petal_css(&instance.motion, instance.age, &palette),
                    "sidebar-petal",
                    "rain",
                )
            })
            .collect();

        // The STORM — a heavy leaned downpour with the lightning's
        // double-strike and the wind's gusts.
        weather_force(WeatherMood::Stormy, -34.0);
        let mut storm = PetalEmitterState::new();
        storm.set_geometry(PetalGeometry::from_window(1280.0, 800.0, 1.0));
        storm.set_kind(WaterfallKind::Rain);
        // The bolt lives under a second, so the still must catch it
        // WHILE it flies — the first flash's span is frozen as the
        // stage's bolt (the frozen pose reads fine in a still).
        let mut bolt_span: Option<serde_json::Value> = None;
        for _ in 0..2600 {
            storm.advance(tick, &mut rng, &palette);
            if bolt_span.is_none() {
                if let Some(instance) = storm.petals.iter().find(|i| i.motion.lightning) {
                    bolt_span = Some(span_json(
                        &petal_css(&instance.motion, Duration::ZERO, &palette),
                        "petal-lightning",
                        "bolt",
                    ));
                }
            }
        }
        let storm_spans: Vec<serde_json::Value> = storm
            .petals
            .iter()
            .filter(|instance| !instance.motion.lightning)
            .map(|instance| {
                span_json(
                    &petal_css(&instance.motion, instance.age, &palette),
                    "sidebar-petal",
                    "rain",
                )
            })
            .collect();
        let storm_bolts: Vec<serde_json::Value> =
            bolt_span.into_iter().collect();

        // The CALM snow — the sparse, soft, relaxing flurry.
        weather_force(WeatherMood::Calm, 0.0);
        let mut snow = PetalEmitterState::new();
        snow.set_geometry(PetalGeometry::from_window(1280.0, 800.0, 1.0));
        snow.set_kind(WaterfallKind::Snow);
        for _ in 0..2600 {
            snow.advance(tick, &mut rng, &palette);
        }
        let snow_spans: Vec<serde_json::Value> = snow
            .petals
            .iter()
            .map(|instance| {
                span_json(
                    &petal_css(&instance.motion, instance.age, &palette),
                    "sidebar-petal",
                    "snow",
                )
            })
            .collect();

        // The SNOWSTORM — faster, bigger flakes, the mixed sleet, and
        // the settled SNOWBANK at the bottom.
        weather_force(WeatherMood::Stormy, 26.0);
        let mut blizzard = PetalEmitterState::new();
        blizzard.set_geometry(PetalGeometry::from_window(1280.0, 800.0, 1.0));
        blizzard.set_kind(WaterfallKind::Snow);
        for _ in 0..2600 {
            blizzard.advance(tick, &mut rng, &palette);
        }
        let blizzard_spans: Vec<serde_json::Value> = blizzard
            .petals
            .iter()
            .map(|instance| {
                span_json(
                    &petal_css(&instance.motion, instance.age, &palette),
                    "sidebar-petal",
                    if instance.motion.kind == WaterfallKind::Rain { "rain" } else { "snow" },
                )
            })
            .collect();
        let bank_css = blizzard
            .snowbank
            .map(|bank| bank.span(&palette))
            .map(|span| span_json(&span.css, "snowbank", ""))
            .unwrap_or(serde_json::Value::Null);

        // The tests' own sky is left balanced for the batteries after.
        weather_force(WeatherMood::Balanced, 0.0);

        let document = serde_json::json!({
            "calm_rain": calm_rain_spans,
            "storm": storm_spans,
            "bolts": storm_bolts,
            "calm_snow": snow_spans,
            "blizzard": blizzard_spans,
            "snowbank": bank_css,
        });
        let file = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../scripts/preview/v0100_spans.json"
        );
        std::fs::write(file, document.to_string()).expect("the preview spans file writes");
    }

    /// v0.9.101 preview dump — the GROUND BAND edition of the same four
    /// stages (the calm drizzle, the storm, the flurry, the blizzard):
    /// every landing now rides the bottom fifth of the stage and every
    /// impact window is 0.8× the v0.9.100 one, so the stills show the
    /// ripples and settles spread across the floor.
    /// Deliberately `#[ignore]`d; run it by name:
    /// `cargo test -p sakura-netscope-gui --bin sakura-netscope-gui --
    /// render_v0101_preview_spans --ignored --nocapture`.
    #[test]
    #[ignore]
    fn render_v0101_preview_spans() {
        let _sky = WEATHER_TEST_LOCK
            .lock()
            .expect("the weather battery lock is poisoned");
        let palette = PetalPalette::from_tokens("#B48CE8", "#D5ADE0", "#9D97C5", "#EBE7F1");
        let tick = Duration::from_millis(33);
        let stage = || PetalGeometry::from_window(1280.0, 800.0, 1.0);

        fn span_json(css: &str, cls: &str, body: &str) -> serde_json::Value {
            serde_json::json!({
                "css": css.replace('"', "\\\""),
                "cls": cls,
                "body": body,
            })
        }

        // The CALM rain — the drizzle now lands across the whole ground.
        weather_force(WeatherMood::Calm, 0.0);
        let mut calm_rain = PetalEmitterState::new();
        calm_rain.set_geometry(stage());
        calm_rain.set_kind(WaterfallKind::Rain);
        let mut rng = PetalRng::with_seed(2101);
        for _ in 0..2200 {
            calm_rain.advance(tick, &mut rng, &palette);
        }
        let calm_rain_spans: Vec<serde_json::Value> = calm_rain
            .petals
            .iter()
            .filter(|instance| !instance.motion.lightning)
            .map(|instance| {
                span_json(
                    &petal_css(&instance.motion, instance.age, &palette),
                    "sidebar-petal",
                    "rain",
                )
            })
            .collect();

        // The STORM — the leaned downpour with its bolt.
        weather_force(WeatherMood::Stormy, -34.0);
        let mut storm = PetalEmitterState::new();
        storm.set_geometry(stage());
        storm.set_kind(WaterfallKind::Rain);
        let mut bolt_span: Option<serde_json::Value> = None;
        for _ in 0..2600 {
            storm.advance(tick, &mut rng, &palette);
            if bolt_span.is_none() {
                if let Some(instance) = storm.petals.iter().find(|i| i.motion.lightning) {
                    bolt_span = Some(span_json(
                        &petal_css(&instance.motion, Duration::ZERO, &palette),
                        "petal-lightning",
                        "bolt",
                    ));
                }
            }
        }
        let storm_spans: Vec<serde_json::Value> = storm
            .petals
            .iter()
            .filter(|instance| !instance.motion.lightning)
            .map(|instance| {
                span_json(
                    &petal_css(&instance.motion, instance.age, &palette),
                    "sidebar-petal",
                    "rain",
                )
            })
            .collect();
        let storm_bolts: Vec<serde_json::Value> = bolt_span.into_iter().collect();

        // The CALM snow — the settle blooms now spread across the floor.
        weather_force(WeatherMood::Calm, 0.0);
        let mut snow = PetalEmitterState::new();
        snow.set_geometry(stage());
        snow.set_kind(WaterfallKind::Snow);
        for _ in 0..2200 {
            snow.advance(tick, &mut rng, &palette);
        }
        let snow_spans: Vec<serde_json::Value> = snow
            .petals
            .iter()
            .map(|instance| {
                span_json(
                    &petal_css(&instance.motion, instance.age, &palette),
                    "sidebar-petal",
                    "snow",
                )
            })
            .collect();

        // The SNOWSTORM — the sleet and the settled bank.
        weather_force(WeatherMood::Stormy, 26.0);
        let mut blizzard = PetalEmitterState::new();
        blizzard.set_geometry(stage());
        blizzard.set_kind(WaterfallKind::Snow);
        for _ in 0..2600 {
            blizzard.advance(tick, &mut rng, &palette);
        }
        let blizzard_spans: Vec<serde_json::Value> = blizzard
            .petals
            .iter()
            .map(|instance| {
                span_json(
                    &petal_css(&instance.motion, instance.age, &palette),
                    "sidebar-petal",
                    if instance.motion.kind == WaterfallKind::Rain { "rain" } else { "snow" },
                )
            })
            .collect();
        let bank_css = blizzard
            .snowbank
            .map(|bank| bank.span(&palette))
            .map(|span| span_json(&span.css, "snowbank", ""))
            .unwrap_or(serde_json::Value::Null);

        // The tests' own sky is left balanced for the batteries after.
        weather_force(WeatherMood::Balanced, 0.0);

        let document = serde_json::json!({
            "calm_rain": calm_rain_spans,
            "storm": storm_spans,
            "bolts": storm_bolts,
            "calm_snow": snow_spans,
            "blizzard": blizzard_spans,
            "snowbank": bank_css,
        });
        let file = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../scripts/preview/v0101_spans.json"
        );
        std::fs::write(file, document.to_string()).expect("the preview spans file writes");
    }

    /// v0.9.104 preview dump — the THEME-INK edition: the same stages
    /// as v0101 but rendered under the LIGHT theme's palette (the
    /// report: «برف هنوز توی تم سفید خرابه»), so every span's css
    /// bakes the light theme's own weather ink and the stills prove
    /// the snow, the bank and the bolt read on the white canvas. A
    /// dark-theme blizzard rides along for the side-by-side (the dark
    /// keeps its white). Deliberately `#[ignore]`d; run it by name:
    /// `cargo test -p sakura-netscope-gui --bin sakura-netscope-gui --
    /// render_v0104_preview_spans --ignored --nocapture`.
    #[test]
    #[ignore]
    fn render_v0104_preview_spans() {
        let _sky = WEATHER_TEST_LOCK
            .lock()
            .expect("the weather battery lock is poisoned");
        // The two appearances' own palettes — the same token sets the
        // v0940 preview scenes ride, each now feeding its own text ink
        // into the weather ink derivation.
        let light = PetalPalette::from_tokens("#6D4BA3", "#8B6BBF", "#938FC0", "#252932");
        let dark = PetalPalette::from_tokens("#B48CE8", "#D5ADE0", "#9D97C5", "#EBE7F1");
        let tick = Duration::from_millis(33);
        let stage = || PetalGeometry::from_window(1280.0, 800.0, 1.0);

        fn span_json(css: &str, cls: &str, body: &str) -> serde_json::Value {
            serde_json::json!({
                "css": css.replace('"', "\\\""),
                "cls": cls,
                "body": body,
            })
        }

        // The LIGHT calm snow — the soft flurry over the white canvas.
        weather_force(WeatherMood::Calm, 0.0);
        let mut light_snow = PetalEmitterState::new();
        light_snow.set_geometry(stage());
        light_snow.set_kind(WaterfallKind::Snow);
        let mut rng = PetalRng::with_seed(2104);
        for _ in 0..2200 {
            light_snow.advance(tick, &mut rng, &light);
        }
        let light_snow_spans: Vec<serde_json::Value> = light_snow
            .petals
            .iter()
            .map(|instance| {
                span_json(
                    &petal_css(&instance.motion, instance.age, &light),
                    "sidebar-petal",
                    "snow",
                )
            })
            .collect();

        // The LIGHT blizzard — the sleet, the bigger flakes and the
        // settled bank, all through the light theme's ink.
        weather_force(WeatherMood::Stormy, 26.0);
        let mut light_blizzard = PetalEmitterState::new();
        light_blizzard.set_geometry(stage());
        light_blizzard.set_kind(WaterfallKind::Snow);
        for _ in 0..2600 {
            light_blizzard.advance(tick, &mut rng, &light);
        }
        let light_blizzard_spans: Vec<serde_json::Value> = light_blizzard
            .petals
            .iter()
            .map(|instance| {
                span_json(
                    &petal_css(&instance.motion, instance.age, &light),
                    "sidebar-petal",
                    if instance.motion.kind == WaterfallKind::Rain { "rain" } else { "snow" },
                )
            })
            .collect();
        let light_bank = light_blizzard
            .snowbank
            .map(|bank| bank.span(&light))
            .map(|span| span_json(&span.css, "snowbank", ""))
            .unwrap_or(serde_json::Value::Null);

        // The LIGHT storm — the leaned downpour and the inked bolt.
        let mut light_storm = PetalEmitterState::new();
        light_storm.set_geometry(stage());
        light_storm.set_kind(WaterfallKind::Rain);
        let mut bolt_span: Option<serde_json::Value> = None;
        for _ in 0..2600 {
            light_storm.advance(tick, &mut rng, &light);
            if bolt_span.is_none() {
                if let Some(instance) = light_storm.petals.iter().find(|i| i.motion.lightning) {
                    bolt_span = Some(span_json(
                        &petal_css(&instance.motion, Duration::ZERO, &light),
                        "petal-lightning",
                        "bolt",
                    ));
                }
            }
        }
        let light_storm_spans: Vec<serde_json::Value> = light_storm
            .petals
            .iter()
            .filter(|instance| !instance.motion.lightning)
            .map(|instance| {
                span_json(
                    &petal_css(&instance.motion, instance.age, &light),
                    "sidebar-petal",
                    "rain",
                )
            })
            .collect();
        let light_bolts: Vec<serde_json::Value> = bolt_span.into_iter().collect();

        // The DARK blizzard — the side-by-side: the dark theme's snow
        // stays white through its own ink.
        let mut dark_blizzard = PetalEmitterState::new();
        dark_blizzard.set_geometry(stage());
        dark_blizzard.set_kind(WaterfallKind::Snow);
        for _ in 0..2600 {
            dark_blizzard.advance(tick, &mut rng, &dark);
        }
        let dark_blizzard_spans: Vec<serde_json::Value> = dark_blizzard
            .petals
            .iter()
            .map(|instance| {
                span_json(
                    &petal_css(&instance.motion, instance.age, &dark),
                    "sidebar-petal",
                    if instance.motion.kind == WaterfallKind::Rain { "rain" } else { "snow" },
                )
            })
            .collect();
        let dark_bank = dark_blizzard
            .snowbank
            .map(|bank| bank.span(&dark))
            .map(|span| span_json(&span.css, "snowbank", ""))
            .unwrap_or(serde_json::Value::Null);

        // The tests' own sky is left balanced for the batteries after.
        weather_force(WeatherMood::Balanced, 0.0);

        let document = serde_json::json!({
            "light_calm_snow": light_snow_spans,
            "light_blizzard": light_blizzard_spans,
            "light_snowbank": light_bank,
            "light_storm": light_storm_spans,
            "light_bolts": light_bolts,
            "dark_blizzard": dark_blizzard_spans,
            "dark_snowbank": dark_bank,
        });
        let file = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../scripts/preview/v0104_spans.json"
        );
        std::fs::write(file, document.to_string()).expect("the preview spans file writes");
    }

    /// v0.9.106 preview dump — the SIDE PANEL'S OWN SNOWBANK edition: the
    /// two surfaces side by side under the SAME stormy sky so the still
    /// can prove the report's own two asks — the collected drift gathers
    /// ONLY on the sidebar island (the content panel's flakes land on
    /// its bare ground band and never pile), and both weather families
    /// fly the faster, fuller stream. Deliberately `#[ignore]`d; run it
    /// by name: `cargo test -p sakura-netscope-gui --bin sakura-netscope-gui --
    /// render_v0106_preview_spans --ignored --nocapture`.
    #[test]
    #[ignore]
    fn render_v0106_preview_spans() {
        let _sky = WEATHER_TEST_LOCK
            .lock()
            .expect("the weather battery lock is poisoned");
        let dark = PetalPalette::from_tokens("#B48CE8", "#D5ADE0", "#9D97C5", "#EBE7F1");
        let tick = Duration::from_millis(33);
        let (vw, vh) = (1280.0, 800.0);

        fn span_json(css: &str, cls: &str, body: &str) -> serde_json::Value {
            serde_json::json!({
                "css": css.replace('"', "\\\""),
                "cls": cls,
                "body": body,
            })
        }

        // ── The SNOWSTORM on BOTH surfaces — the sidebar island's own
        //    sky (its flakes land ON its bank) and the content panel's
        //    (its flakes land on the bare band; NO bank ever gathers).
        weather_force(WeatherMood::Stormy, 26.0);
        let sidebar_geometry = PetalGeometry::from_window(vw, vh, 1.0);
        let content_geometry = PetalGeometry::for_content(vw, vh, 1.0, true);
        let mut rng = PetalRng::with_seed(2106);
        let mut sidebar_snow = PetalEmitterState::new();
        sidebar_snow.set_geometry(sidebar_geometry);
        sidebar_snow.set_kind(WaterfallKind::Snow);
        for _ in 0..2_600 {
            sidebar_snow.advance(tick, &mut rng, &dark);
        }
        let sidebar_snow_spans: Vec<serde_json::Value> = sidebar_snow
            .petals
            .iter()
            .map(|instance| {
                span_json(
                    &petal_css(&instance.motion, instance.age, &dark),
                    "sidebar-petal",
                    if instance.motion.kind == WaterfallKind::Rain { "rain" } else { "snow" },
                )
            })
            .collect();
        let sidebar_bank = sidebar_snow
            .snowbank
            .map(|bank| bank.span(&dark))
            .map(|span| span_json(&span.css, "snowbank", ""))
            .unwrap_or(serde_json::Value::Null);

        let mut content_snow = PetalEmitterState::new();
        content_snow.set_surface(PetalSurface::Content);
        content_snow.set_geometry(content_geometry);
        content_snow.set_kind(WaterfallKind::Snow);
        for _ in 0..2_600 {
            content_snow.advance(tick, &mut rng, &dark);
        }
        let content_snow_spans: Vec<serde_json::Value> = content_snow
            .petals
            .iter()
            .map(|instance| {
                span_json(
                    &petal_css(&instance.motion, instance.age, &dark),
                    "sidebar-petal",
                    if instance.motion.kind == WaterfallKind::Rain { "rain" } else { "snow" },
                )
            })
            .collect();
        // The contract the still proves: the content panel carries NO
        // bank of its own.
        assert!(
            content_snow.snowbank.is_none(),
            "the preview's content panel never gathers a drift"
        );

        // ── The RAINSTORM on BOTH surfaces — the faster, fuller stream.
        let mut sidebar_rain = PetalEmitterState::new();
        sidebar_rain.set_geometry(sidebar_geometry);
        sidebar_rain.set_kind(WaterfallKind::Rain);
        for _ in 0..2_600 {
            sidebar_rain.advance(tick, &mut rng, &dark);
        }
        let sidebar_rain_spans: Vec<serde_json::Value> = sidebar_rain
            .petals
            .iter()
            .filter(|instance| !instance.motion.lightning)
            .map(|instance| {
                span_json(
                    &petal_css(&instance.motion, instance.age, &dark),
                    "sidebar-petal",
                    "rain",
                )
            })
            .collect();

        let mut content_rain = PetalEmitterState::new();
        content_rain.set_surface(PetalSurface::Content);
        content_rain.set_geometry(content_geometry);
        content_rain.set_kind(WaterfallKind::Rain);
        for _ in 0..2_600 {
            content_rain.advance(tick, &mut rng, &dark);
        }
        let content_rain_spans: Vec<serde_json::Value> = content_rain
            .petals
            .iter()
            .filter(|instance| !instance.motion.lightning)
            .map(|instance| {
                span_json(
                    &petal_css(&instance.motion, instance.age, &dark),
                    "sidebar-petal",
                    "rain",
                )
            })
            .collect();

        // The tests' own sky is left balanced for the batteries after.
        weather_force(WeatherMood::Balanced, 0.0);

        let document = serde_json::json!({
            "sidebar_snow": sidebar_snow_spans,
            "sidebar_snowbank": sidebar_bank,
            "content_snow": content_snow_spans,
            "content_snowbank": serde_json::Value::Null,
            "sidebar_rain": sidebar_rain_spans,
            "content_rain": content_rain_spans,
        });
        let file = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../scripts/preview/v0106_spans.json"
        );
        std::fs::write(file, document.to_string()).expect("the preview spans file writes");
    }

    /// v0.9.106 DEBUG harness — measures the real steady-state population
    /// and cadence of the two weather families under every mood at the
    /// live app's 16 ms tick (the measurement pair that verified the
    /// 1.35× volume lift in every mood: with the lifts disabled the
    /// same harness reads the v0.9.104 baseline). Not a contract; a
    /// measurement aid. `#[ignore]`d; run by name.
    #[test]
    #[ignore]
    fn measure_v0106_steady_state() {
        fn measure(kind: WaterfallKind, mood: WeatherMood) {
            weather_force(mood, 12.0);
            let palette = PetalPalette::from_tokens("#B48CE8", "#D5ADE0", "#9D97C5", "#EBE7F1");
            let g = PetalGeometry::from_window(1280.0, 800.0, 1.0);
            let tick = Duration::from_millis(16);
            let mut rng = PetalRng::with_seed(42);
            let mut state = PetalEmitterState::new();
            state.set_geometry(g);
            state.set_kind(kind);
            let mut spawns = 0u32;
            let mut last_next_id = 1u64;
            let mut peak = 0usize;
            let mut sum_len = 0u64;
            let mut samples = 0u64;
            for i in 0..8000 {
                state.advance(tick, &mut rng, &palette);
                // Count TRUE spawns through the emitter's own id counter
                // (a spawn culled in the same tick must still count).
                let now_len = state.petals.len();
                let now_next = state.next_id;
                if now_next > last_next_id {
                    spawns += (now_next - last_next_id) as u32;
                }
                last_next_id = now_next;
                peak = peak.max(now_len);
                if i >= 4000 {
                    sum_len += now_len as u64;
                    samples += 1;
                }
            }
            println!(
                "{kind:?} / {mood:?}: steady avg {:.1}, peak {peak}, rate {:.2}/s, life {:.1}s",
                sum_len as f64 / samples as f64,
                spawns as f64 / 128.0,
                (sum_len as f64 / samples as f64) / (spawns as f64 / 128.0),
            );
        }
        for mood in [WeatherMood::Calm, WeatherMood::Balanced, WeatherMood::Stormy] {
            weather_force(mood, 12.0);
            measure(WaterfallKind::Rain, mood);
            measure(WaterfallKind::Snow, mood);
        }
        weather_force(WeatherMood::Balanced, 0.0);
    }
}
