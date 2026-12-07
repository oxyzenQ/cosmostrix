// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Black hole halo streams (NIGHT-special-1 stage 2.6, re-weighted
//! stage 2.7, five lanes NIGHT-research-10, unified NIGHT-research-11,
//! crown-dominant NIGHT-research-12): the arc-riding companion pool
//! of the disk stack — the per-mote physics half, split from
//! `black_hole.rs` exactly the way `ring.rs` splits the ring physics
//! (the pool bookkeeping, the spawn/advance/draw orchestration and
//! the diff-cleanup stream stay in the main file).
//!
//! Owner read (the 9.9/10 round): the particles curving upward over
//! the hole must double their density, and a NEW mirrored stream must
//! curve downward under it. The owner read (the 9.95/10 round): the
//! upward curve becomes a DOUBLE upward stream, the lower stream a
//! RARE echo. The owner read (NIGHT-research-10, the Interstellar/NASA
//! imagery round): the upper family grows to THREE crowns and the
//! lower family doubles to TWO mirrored arcs. The owner read
//! (NIGHT-research-11, verdict 9.1/10 — the consistency + soft light
//! round): every lane rides the ring's tier-0 mean pace (the
//! lockstep ruling) and every head reads the SOFT warm ceiling (the
//! Hot floor plus the lensing gain plus the soft-head cap — no Core
//! white anywhere in the glyph heads). The owner read
//! (NIGHT-research-12, verdict 9.8/10 — the final polish round): the
//! CROWNS carry the population and must read dense and CONCENTRATED
//! on their arcs (the tight entry spiral below — new riders no
//! longer fly in from far beyond the system, they materialize at
//! the arc's outer fringe and melt into the band — plus the halved
//! wobble band of the concentration ruling), while the lower family
//! drops to a rare elegant echo, few but substantive (the spawn
//! split's LOWER_SHARE — see `BlackHoleRain::spawn`). The design
//! keeps the original DNA: riders orbit the ARC CIRCLE around the
//! shadow, one RK4 Lorenz step per frame (the shared `rk4_lorenz_step`
//! core), the radial coordinate wobbling the arc radius into a thin
//! plasma band, the comet trail, the motion-gated shimmer.
//!
//! The streams: the mote's tag picks the semicircle AND the arc it
//! draws on — tier byte 0 rides the INNER UPPER crown (the
//! 1.30-radius lensing circle — its riders share the road with the
//! far-side lensed image, the white-hot inner crown), tier byte 2
//! rides the MID UPPER crown (the 1.48-radius circle, the second
//! lane of the stage-2.7 double upward stream), tier byte 3 rides
//! the TOP UPPER crown (the 1.66-radius circle, the third lane of
//! the NIGHT-research-10 triple), tier byte 1 rides the INNER LOWER
//! arc (the 1.30-radius mirrored circle under the shadow), and tier
//! byte 4 rides the OUTER LOWER arc (the 1.48-radius mirrored
//! circle, the NIGHT-research-10 second lower ring). The ride is the
//! full circle; the draw filter hides each mote through the opposite
//! semicircle, so the handoffs land at the extremes where the arcs
//! meet the equatorial band — the read of plasma sweeping over the
//! top and under the bottom of the shadow in the same rotational
//! sense as the disk (the upper sweeps run left limb to apex to
//! right limb, the far-side lensing direction).
//!
//! Brightness (NIGHT-research-11, the owner's soft-light ruling):
//! every lane's heads read the SOFT warm ceiling — `halo_head_level`
//! floors the z-ladder base at Hot (all five lanes, upper family and
//! lower family alike — the consistency ruling) and pulls the
//! proximity ladder's distance input inward by the lensing gain (both
//! families are lensed images of the disk), then caps the composed
//! level one rung below Core (`soft_head_level`): the riders burn
//! Hot across their reach — warm, elegant, the full palette without
//! the Core white blend that strained the owner's eyes — from the
//! first breath after the NIGHT-research-12 tight entry (a fresh
//! rider already sits inside the lensed hot zone, so it ignites at
//! the arc's fringe instead of drifting in dim from far beyond),
//! and the comet trails step down from the warm head (Mid, Ghost —
//! the dimming tail of the family ladder).
//!
//! No occlusion rule: the arc circles sit at 1.30, 1.48 and 1.66
//! outer radii with the NIGHT-research-12 0.055 wobble band (the
//! concentration ruling's thin plasma ring), so a rider never dips
//! inside the 1.0-radius silhouette (the tight entry spiral only
//! adds outward distance). The see-saw roll rotates the projection
//! like every other body of the system — a circle maps onto itself,
//! but the riders' phases pivot with the tilted disk extremes,
//! keeping the handoff zone synced with the stack's ends at every
//! attitude.
//!
//! Geometry stays in fractions of the ball outer radius (which is
//! itself a fraction of the viewport's limiting half-extent), so the
//! streams scale with any screen size from 80x24 to 400x100 — the
//! dynamic-screen-size contract the owner pinned this round.

use rand::{
    distr::{Distribution, Uniform},
    rngs::StdRng,
};

use super::super::monolith::BrightnessLevel;
use super::RollFrame;
use super::black_hole::CELL_ASPECT_DIVISOR;
use super::ring::{
    RingMote, floor_head_base_at_hot, level_for_ring_z, proximity_level, ring_r_norm,
    rk4_lorenz_step, soft_head_level,
};

/// Stream tag: the inner upper halo stream (the rider draws on the
/// upper semicircle of the 1.30-radius lensing circle over the
/// shadow — the inner crown of the upper family).
pub(crate) const HALO_STREAM_TAG_UPPER: u8 = 0;

/// Stream tag: the inner lower halo stream (the rider draws on the
/// lower semicircle of the 1.30-radius mirrored circle under the
/// shadow — the inner of the two lower arcs, the mirrored echo).
pub(crate) const HALO_STREAM_TAG_LOWER: u8 = 1;

/// Stream tag: the mid upper halo stream (the rider draws on the
/// upper semicircle of the 1.48-radius circle — the mid crown of
/// the upper family, the second lane of the stage-2.7 double
/// upward stream).
pub(crate) const HALO_STREAM_TAG_UPPER_OUTER: u8 = 2;

/// Stream tag: the top upper halo stream (NIGHT-research-10: the
/// rider draws on the upper semicircle of the 1.66-radius circle —
/// the top crown, the third and outermost lane of the triple crown
/// the owner asked to read thick like the center ring's three-tier
/// stack).
pub(crate) const HALO_STREAM_TAG_UPPER_TOP: u8 = 3;

/// Stream tag: the outer lower halo stream (NIGHT-research-10: the
/// rider draws on the lower semicircle of the 1.48-radius mirrored
/// circle — the outer of the two lower arcs, the second mirrored
/// ring under the shadow).
pub(crate) const HALO_STREAM_TAG_LOWER_OUTER: u8 = 4;

/// True when a stream tag belongs to the upper family (the three
/// crowns over the shadow) — the family split the visibility filter
/// and the head-white ladder key on.
pub(crate) fn halo_stream_is_upper(tier: u8) -> bool {
    !matches!(tier, HALO_STREAM_TAG_LOWER | HALO_STREAM_TAG_LOWER_OUTER)
}

/// Activate a vacant halo stream mote with its stream tag chosen by
/// the caller (the split runs the crown-dominant family shares in
/// the spawn pass — see `BlackHoleRain::spawn` — so the three crowns
/// seat the family's dense CROWN_SHARE slice through their strict
/// round robin while the two mirrored arcs share the rare
/// LOWER_SHARE echo; NIGHT-research-12's sparse-lower ruling: few
/// riders, each well-formed). The rest is the ring motes' own
/// recipe: a uniform random orbital phase (riders spread around
/// the full circle from the first frame), the same textbook Lorenz
/// seed and per-mote pace / lifetime variance — the pools differ
/// only in what the state drives.
pub(crate) fn activate_halo_mote(
    m: &mut RingMote,
    stream_tag: u8,
    lobe_sign: f32,
    palette_slot: u8,
    rand_chance: &Uniform<f32>,
    rng: &mut StdRng,
) {
    m.active = true;
    // Stream tag: reuses the mote's tier byte (the halo pool never
    // reads the ring's tier table — the tag is a plain stream id,
    // stored verbatim so all five lanes round-trip through the
    // clamped tier lookups of the physics below).
    m.tier = stream_tag;
    m.phi = rand_chance.sample(rng) * std::f32::consts::TAU;

    let perturb = crate::constants::LORENZ_SPAWN_PERTURB;
    m.x = lobe_sign + (rand_chance.sample(rng) - 0.5) * 2.0 * perturb;
    m.y = 1.0 + (rand_chance.sample(rng) - 0.5) * 2.0 * perturb;
    m.z = 1.0 + (rand_chance.sample(rng) - 0.5) * 2.0 * perturb;

    m.sim_age = 0.0;
    m.lifetime =
        crate::constants::BLACK_HOLE_HALO_MAX_AGE_SECS * (0.85 + rand_chance.sample(rng) * 0.30);
    m.pace = 0.85 + rand_chance.sample(rng) * 0.30;
    m.palette_slot = palette_slot;
    m.trail_len = 0;
}

/// Advance one stream mote by one frame: the shared RK4 Lorenz step,
/// then the Keplerian angular advance. The lane pace is the ring's
/// own tier-0 mean motion (NIGHT-research-11's lockstep ruling — the
/// old per-lane Keplerian pace ladder, 0.74 / 0.60 / 0.50, read as
/// visibly slower rings and the owner asked for the center ring's
/// speed on every lane); the shear input stays the wobble ratio
/// (normalized around the lane's own arc radius), so the turbulence
/// that thickens the band also speeds and slows the riders — the
/// differential-rotation signature carried onto the arcs exactly as
/// the ring carries it. Returns true when the mote was absorbed
/// (lifetime reached).
pub(crate) fn advance_halo_mote(
    m: &mut RingMote,
    dt_wall: f32,
    dt_lorenz_base: f32,
    omega_base: f32,
) -> bool {
    let dt = dt_lorenz_base * m.pace;
    rk4_lorenz_step(&mut m.x, &mut m.y, &mut m.z, dt);

    // Mean motion at the arc radius: the ring's own mean omega (the
    // lockstep pace — every lane circulates with the disk's main
    // line), sheared by the current wobbled radius exactly like the
    // ring motes (the per-lane normalization keeps the shear
    // amplitude matched to each arc's own scale).
    let arc_in_outer_r = halo_arc_fraction(m);
    let ratio =
        1.0 + (crate::constants::BLACK_HOLE_HALO_WOBBLE_FRACTION * ring_r_norm(m)) / arc_in_outer_r;
    let omega = omega_base * m.pace * ratio.powf(-crate::constants::BLACK_HOLE_RING_KEPLER_EXP);
    m.phi += omega * dt_wall;

    m.sim_age += dt_wall;
    if m.sim_age >= m.lifetime {
        m.active = false;
        m.trail_len = 0;
        return true;
    }
    false
}

/// Project a stream mote onto the screen: the rider's position on
/// its arc circle around the ball center. The mapping runs the angle
/// through minus signs so the phi advance carries the upper sweep
/// left limb -> apex -> right limb — the far-side lensing flow's
/// direction, the rotational sense the owner asked the streams to
/// follow. The attractor's radial coordinate wobbles the arc radius
/// (the thin plasma band); the entry spiral scales the radius for
/// young motes with the halo's own TIGHT excess
/// (`halo_entry_radius_scale` — NIGHT-research-12: a fresh rider
/// appears at the arc's outer fringe and settles within a couple
/// seconds, never a pop-in and never a wandering glyph from far
/// beyond the system); the see-saw roll rotates the disk-plane
/// offset around the hole center like every other body of the
/// system. Returns float cell coordinates — the caller rounds and
/// bounds-checks (no occlusion: the arc band never enters the
/// silhouette).
pub(crate) fn project_halo_mote(
    m: &RingMote,
    cx: f32,
    cy: f32,
    ball_outer_r: f32,
    roll: RollFrame,
) -> (f32, f32) {
    let arc_r = ball_outer_r * halo_arc_fraction(m);
    let r_norm = ring_r_norm(m);
    let entry = halo_entry_radius_scale(m.sim_age);
    let r = (arc_r + crate::constants::BLACK_HOLE_HALO_WOBBLE_FRACTION * ball_outer_r * r_norm)
        .max(0.2)
        * entry;

    // One fused trig evaluation per rider (NIGHT-lts-1 stage 1).
    let (sin_phi, cos_phi) = m.phi.sin_cos();
    let x = -r * cos_phi;
    let y = -r * sin_phi;

    // See-saw roll: same rigid-pivot rotation the ring projection
    // applies (a circle is roll-invariant, but the riders' phases
    // stay synced with the tilted disk's extremes). The trig pair
    // arrives precomputed in the `RollFrame` snapshot (NIGHT-lts-1
    // stage 1) — the angle is shared by every rider of the frame.
    let (x_r, y_r) = if !roll.is_flat() {
        (x * roll.cos - y * roll.sin, x * roll.sin + y * roll.cos)
    } else {
        (x, y)
    };
    let col = cx + x_r * CELL_ASPECT_DIVISOR;
    let line = cy + y_r;
    (col, line)
}

/// Halo entry-spiral radius scale for a rider of the given
/// simulation age (NIGHT-research-12, the owner's concentration
/// ruling): 1 + the halo's own small ENTRY_BOOST at age 0, settling
/// exponentially to 1.0 with the halo's short ENTRY_TAU. The ring
/// motes keep their wide 0.55 drift-in (the disk's accretion read —
/// material visibly falls toward the orbit from beyond the disk),
/// but the ARC family rides tight circles where a 55 percent spawn
/// excess read as particles flying loose of the system (the
/// owner's "still flying outward" report on the crowns). The 0.06
/// excess puts a fresh rider just past the arc's wobble fringe —
/// the melt-in survives as a subtle ignition, the scatter is gone.
pub(crate) fn halo_entry_radius_scale(sim_age: f32) -> f32 {
    1.0 + crate::constants::BLACK_HOLE_HALO_ENTRY_BOOST
        * (-sim_age / crate::constants::BLACK_HOLE_HALO_ENTRY_TAU).exp()
}

/// The stream-visibility filter: a mote draws only on its own
/// semicircle. The disk-plane offset is y = -r sin(phi), so the ride
/// carries the mote ABOVE the equator exactly while sin(phi) > 0 —
/// the upper family's three crowns draw through that half of the
/// lap and hide through the other, the lower family's two mirrored
/// arcs the mirror image. The handoffs land at the circles'
/// horizontal extremes, the zone where the arcs already blend into
/// the equatorial band — the streams read as merging into the disk
/// line and re-emerging from the opposite limb. Crossing into the
/// hidden half retires the trail (the caller's job) so the
/// re-emergence never paints a teleporting tail.
pub(crate) fn halo_mote_visible(m: &RingMote) -> bool {
    let above_center = m.phi.sin() > 0.0;
    halo_stream_is_upper(m.tier) == above_center
}

/// The arc radius fraction of a mote's stream (the tag lookup — the
/// inner crown co-rides the lensing circle, the mid and top crowns
/// ride the wider circles of the triple, the lower family mirrors
/// the inner and mid circles under the shadow).
fn halo_arc_fraction(m: &RingMote) -> f32 {
    match m.tier {
        HALO_STREAM_TAG_UPPER => crate::constants::BLACK_HOLE_HALO_ARC_FRACTION,
        HALO_STREAM_TAG_UPPER_OUTER => crate::constants::BLACK_HOLE_HALO_OUTER_ARC_FRACTION,
        HALO_STREAM_TAG_UPPER_TOP => crate::constants::BLACK_HOLE_HALO_TOP_ARC_FRACTION,
        HALO_STREAM_TAG_LOWER_OUTER => crate::constants::BLACK_HOLE_HALO_LOWER_OUTER_ARC_FRACTION,
        _ => crate::constants::BLACK_HOLE_HALO_LOWER_ARC_FRACTION,
    }
}

/// The stream mote's head brightness (NIGHT-research-11, the owner's
/// soft-light ruling): `dist_norm` is the head's projected distance
/// from the hole's center in ball outer radii. EVERY lane — crown or
/// mirrored arc, the consistency ruling — runs the same composed
/// ladder: the z-ladder base floors at Hot, the proximity ladder's
/// distance input is pulled inward by the lensing gain (both
/// families are lensed images of the far-side disk, the light-path
/// compression that makes the photon ring the brightest structure
/// in the iconic images), and the composed level passes through the
/// soft-head cap — the riders burn at the SOFT warm ceiling (Hot,
/// the full palette without the Core white blend that strained the
/// owner's eyes) across their reach, from the first breath of the
/// NIGHT-research-12 tight entry (a fresh rider's 4 percent spawn
/// excess already sits inside the lensed hot zone, so it ignites at
/// the arc's fringe — the subtle melt-in, never a dim wanderer).
/// The comet trails step down from the warm head through the family
/// ladder, so the lanes read as glowing arcs with dimming tails —
/// soft, elegant, cinematic.
pub(crate) fn halo_head_level(m: &RingMote, dist_norm: f32) -> BrightnessLevel {
    let base = floor_head_base_at_hot(level_for_ring_z(m.z));
    let lensed = dist_norm - crate::constants::BLACK_HOLE_HALO_CROWN_GAIN;
    soft_head_level(proximity_level(base, lensed))
}
