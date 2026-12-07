// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Living rain phenomena: per-column density noise + wind gusts.
//!
//! Two independent, zero-allocation subsystems that make the rain feel
//! like weather rather than a uniform grid:
//!
//! ## Dynamic Density Noise
//!
//! A spatial variety layer: each column has a density modifier in
//! `[DENSITY_NOISE_MIN, DENSITY_NOISE_MAX]` that re-rolls every
//! `DENSITY_NOISE_PERIOD_SECS` seconds. Columns with modifier 1.4 spawn
//! ~40% more droplets; columns with 0.6 spawn ~40% fewer. The hash is
//! O(1) and branchless — a single `wrapping_mul` + `xor` per query.
//!
//! The pattern is stable within each 10-second window so the eye
//! can perceive "this column is dense, that one is sparse" instead of
//! seeing per-frame flicker. At each window boundary the pattern shifts
//! smoothly because the seed changes — no fade, just a new arrangement
//! that itself persists for the next 10 seconds.
//!
//! ## Wind Gusts
//!
//! A four-state machine that periodically surges the global spawn
//! density + speed multiplier:
//!
//! ```text
//! IDLE  ──(30-120s)──▶ ATTACK ──(1-2s)──▶ HOLD ──(0.5-1s)──▶ DECAY ──(3-5s)──▶ IDLE
//!  1.0                 1.0 → peak          peak               peak → 1.0         1.0
//! ```
//!
//! All ramps are linear (no sin/cos). The state machine runs once
//! per `rain_at` call, costs ~5ns when IDLE, and stores zero heap state.

use std::time::{Duration, Instant};

use rand::distr::{Distribution, Uniform};
use rand::{Rng, RngExt, SeedableRng, rngs::StdRng};
// NOTE (NIGHT-dinner-8, rand 0.10): the extension-trait import moved —
// rand_core 0.10 renamed RngCore -> Rng, so rand's old `Rng` extension
// trait (sample / random_range / random) is now `RngExt`. `Rng` here is
// the LOW-LEVEL trait (next_u32/next_u64/fill_bytes): it remains the
// correct minimal bound for the generic rng plumbing below
// (Distribution::sample needs exactly R), while RngExt is in scope for
// the .random_range() call sites.

use crate::constants::*;

/// Wind-gust state machine. Lives as a single field on Cloud; advanced
/// once per frame in `rain_at`. All durations are sampled from the
/// `GUST__MIN_SECS` / `GUST__MAX_SECS` ranges when a transition fires.
#[derive(Debug, Clone)]
pub(crate) struct GustState {
    /// Current phase: Idle / Attack / Hold / Decay.
    phase: GustPhase,
    /// Wall-clock timestamp at which the current phase started.
    phase_start: Instant,
    /// Sampled duration of the current phase. Pre-computed on phase entry
    /// so the per-frame update is a single `elapsed >= duration` check.
    phase_duration: Duration,
    /// Peak multiplier for the active gust (sampled in
    /// `[GUST_PEAK_MIN, GUST_PEAK_MAX]` when ATTACK starts). 1.0 when IDLE.
    peak: f32,
    /// Current output multiplier. Updated by `tick()` each frame via
    /// linear interpolation. Always in `[1.0, peak]`.
    multiplier: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GustPhase {
    /// Waiting for the next gust. Multiplier pinned at 1.0.
    Idle,
    /// Ramp-up: multiplier goes 1.0 → peak over `phase_duration`.
    Attack,
    /// Sustained peak: multiplier pinned at `peak` for `phase_duration`.
    Hold,
    /// Ramp-down: multiplier goes peak → 1.0 over `phase_duration`.
    Decay,
}

impl GustState {
    /// Build a fresh state machine in the IDLE phase. The first IDLE
    /// window samples from `[GUST_IDLE_MIN_SECS, GUST_IDLE_MAX_SECS]` so
    /// the first gust doesn't always arrive at the same time after launch.
    pub(crate) fn new(now: Instant) -> Self {
        // NIGHT-depth-hardening-2: the first IDLE window used to draw
        // from ThreadRng (OS entropy), the one unseeded draw in the
        // gust machine - every later transition samples through the
        // seeded stream passed to tick(). A dedicated one-shot stream
        // keeps launch-time gust timing replayable across runs and
        // restarts without consuming a draw from the main rain stream.
        let mut rng = StdRng::seed_from_u64(RNG_INITIAL_SEED ^ GUST_RNG_XOR);
        let idle_dur = sample_idle_duration(&mut rng);
        Self {
            phase: GustPhase::Idle,
            phase_start: now,
            phase_duration: idle_dur,
            peak: 1.0,
            multiplier: 1.0,
        }
    }

    /// Advance the state machine to `now` and return the current
    /// multiplier. Called exactly once per `rain_at` frame.
    ///
    /// All transitions are deterministic once `phase_duration` is set:
    /// we just compare `now - phase_start >= phase_duration`. When a
    /// phase completes, we sample the next phase's duration from its
    /// configured range and continue.
    pub(crate) fn tick<R: Rng>(&mut self, now: Instant, rng: &mut R) -> f32 {
        let elapsed = now.saturating_duration_since(self.phase_start);
        if elapsed < self.phase_duration {
            // Same phase — interpolate or pin the multiplier.
            self.multiplier = self.interpolate_within_phase(elapsed);
            return self.multiplier;
        }

        // Phase complete — advance and re-sample.
        match self.phase {
            GustPhase::Idle => {
                self.transition_to_attack(now, rng);
            }
            GustPhase::Attack => {
                self.transition_to_hold(now, rng);
            }
            GustPhase::Hold => {
                self.transition_to_decay(now, rng);
            }
            GustPhase::Decay => {
                self.transition_to_idle(now, rng);
            }
        }
        self.multiplier
    }

    // ── Phase transitions ──

    fn transition_to_attack<R: Rng>(&mut self, now: Instant, rng: &mut R) {
        self.phase = GustPhase::Attack;
        self.phase_start = now;
        self.phase_duration =
            sample_range_duration(rng, GUST_ATTACK_MIN_SECS, GUST_ATTACK_MAX_SECS);
        self.peak = rng.random_range(GUST_PEAK_MIN..GUST_PEAK_MAX);
        self.multiplier = 1.0;
    }

    fn transition_to_hold<R: Rng>(&mut self, now: Instant, rng: &mut R) {
        self.phase = GustPhase::Hold;
        self.phase_start = now;
        self.phase_duration = sample_range_duration(rng, GUST_HOLD_MIN_SECS, GUST_HOLD_MAX_SECS);
        self.multiplier = self.peak;
    }

    fn transition_to_decay<R: Rng>(&mut self, now: Instant, rng: &mut R) {
        self.phase = GustPhase::Decay;
        self.phase_start = now;
        self.phase_duration = sample_range_duration(rng, GUST_DECAY_MIN_SECS, GUST_DECAY_MAX_SECS);
        self.multiplier = self.peak;
    }

    fn transition_to_idle<R: Rng>(&mut self, now: Instant, rng: &mut R) {
        self.phase = GustPhase::Idle;
        self.phase_start = now;
        self.phase_duration = sample_idle_duration(rng);
        self.peak = 1.0;
        self.multiplier = 1.0;
    }

    /// NIGHT-hunter-8: shift the phase clock forward by a pause duration.
    ///
    /// `phase_start` is wall-clock, and the gust does not tick while the
    /// rain is fully paused (`rain_at` early-returns). Without this
    /// shift, the first post-resume tick compared `now - phase_start`
    /// (which includes the pause) against `phase_duration` — the phase
    /// had "completed" during the pause, so ONE transition fired and the
    /// multiplier jumped to the next phase's pinned value: a gust
    /// mid-Attack (interpolating toward its peak) landed directly ON the
    /// Hold peak (up to `GUST_PEAK_MAX`) in a single frame — a visible
    /// spawn-scale surge; a gust mid-Decay snapped back to idle 1.0.
    /// Shifting keeps `now - phase_start` identical to its value at the
    /// pause settle, so the gust resumes exactly where it froze. This
    /// matches the §8.5 timestamp-shift family used for every other
    /// wall-clock subsystem (entropy drift, crystal dragon sensor,
    /// storytelling).
    pub(crate) fn shift_in_time(&mut self, delta: Duration) {
        self.phase_start += delta;
    }

    /// Test-only accessor for the determinism regression suite
    /// (NIGHT-depth-hardening-2).
    #[cfg(test)]
    pub(crate) fn first_idle_duration(&self) -> Duration {
        self.phase_duration
    }

    // ── Linear interpolation within the current phase ──

    fn interpolate_within_phase(&self, elapsed: Duration) -> f32 {
        let t = (elapsed.as_secs_f32() / self.phase_duration.as_secs_f32()).clamp(0.0, 1.0);
        match self.phase {
            GustPhase::Idle | GustPhase::Hold => self.multiplier,
            GustPhase::Attack => 1.0 + (self.peak - 1.0) * t,
            GustPhase::Decay => self.peak + (1.0 - self.peak) * t,
        }
    }
}

/// Sample an IDLE duration in `[GUST_IDLE_MIN_SECS, GUST_IDLE_MAX_SECS]`.
fn sample_idle_duration<R: Rng>(rng: &mut R) -> Duration {
    sample_range_duration(rng, GUST_IDLE_MIN_SECS, GUST_IDLE_MAX_SECS)
}

/// Sample a `Duration` in `[min_secs, max_secs]`. Uses Uniform so the
/// distribution is uniform rather than the biased `random()` float cast.
fn sample_range_duration<R: Rng>(rng: &mut R, min_secs: f64, max_secs: f64) -> Duration {
    let dist = Uniform::new_inclusive(min_secs, max_secs)
        .expect("gust duration: min <= max (validated constants)");
    let secs = dist.sample(rng);
    Duration::from_secs_f64(secs)
}

// ── Dynamic density noise ──

/// Compute the per-column density modifier for the given column at the
/// given elapsed time (seconds since process start).
///
/// O(1) and branchless: two `wrapping_mul` + one `xor` + one
/// `wrapping_add` + a divide-by-u32-max normalization. Called once per
/// spawn attempt in `spawn_droplets`.
///
/// The modifier is stable within each `DENSITY_NOISE_PERIOD_SECS` window
/// (the seed is `floor(elapsed / period)`), then re-rolls across
/// windows. Output is always in `[DENSITY_NOISE_MIN, DENSITY_NOISE_MAX]`.
#[inline]
pub(crate) fn column_density_modifier(col: u16, elapsed_secs: f64) -> f32 {
    // v50 audit S-5: u32 overflow at ~13.6 years continuous runtime
    // (DENSITY_NOISE_PERIOD_SECS=10 → 2^32/10 ≈ 4.3 billion seconds ≈
    // 136 years / 10 = 13.6 years). Accepted as LTS ceiling — on overflow
    // the density pattern recycles (not a crash). Changing to u64 would
    // break the hash output and existing tests for no practical benefit.
    let seed = (elapsed_secs / DENSITY_NOISE_PERIOD_SECS).floor() as u32;
    let mixed = (col as u32).wrapping_mul(DENSITY_NOISE_HASH_K)
        ^ seed.wrapping_mul(DENSITY_NOISE_HASH_SEED_K);
    // Map u32 → [0, 1] via divide by u32::MAX. Adding 1 to the divisor
    // avoids a div-by-zero and gives an inclusive upper bound.
    let normalized = mixed as f32 / (u32::MAX as f32 + 1.0);
    DENSITY_NOISE_MIN + normalized * (DENSITY_NOISE_MAX - DENSITY_NOISE_MIN)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    fn fixed_rng() -> StdRng {
        StdRng::seed_from_u64(0xC0DE_C0FFEE)
    }

    // ── Density noise ──

    #[test]
    fn density_modifier_is_bounded() {
        for col in 0u16..256 {
            for secs in [0.0, 1.5, 9.99, 10.0, 10.01, 120.0, 3600.0] {
                let m = column_density_modifier(col, secs);
                assert!(
                    (DENSITY_NOISE_MIN..=DENSITY_NOISE_MAX).contains(&m),
                    "col={col} secs={secs}: modifier {m} out of [{DENSITY_NOISE_MIN}, {DENSITY_NOISE_MAX}]"
                );
            }
        }
    }

    #[test]
    fn density_modifier_is_stable_within_period() {
        // Same column, same period → same modifier.
        for col in 0u16..50 {
            let m1 = column_density_modifier(col, 3.0);
            let m2 = column_density_modifier(col, 5.0);
            let m3 = column_density_modifier(col, 9.999);
            assert_eq!(m1, m2, "col {col}: same period must give same modifier");
            assert_eq!(m1, m3, "col {col}: same period must give same modifier");
        }
    }

    #[test]
    fn density_modifier_changes_across_periods() {
        // At least one column should change modifier between period 0
        // and period 1. (Statistically nearly all will, but we only need
        // one to prove the seed is actually being mixed in.)
        let any_change = (0u16..100)
            .any(|col| column_density_modifier(col, 5.0) != column_density_modifier(col, 15.0));
        assert!(any_change, "modifier must change across period boundary");
    }

    #[test]
    fn density_modifier_varies_across_columns() {
        // At least 10 distinct values across 100 columns in the same
        // period — proves the column index is being mixed in. f32 is not
        // Hash, so we collect to a Vec and dedup manually after sorting
        // by bit-pattern (NaN-safe: bit-equality implies value-equality
        // for finite floats, which these always are).
        let mut values: Vec<f32> = (0u16..100)
            .map(|col| column_density_modifier(col, 5.0))
            .collect();
        values.sort_by(|a, b| a.total_cmp(b));
        values.dedup();
        assert!(
            values.len() >= 10,
            "expected >=10 distinct modifiers across 100 columns, got {}",
            values.len()
        );
    }

    // ── Gust state machine ──

    #[test]
    fn gust_starts_idle_with_multiplier_one() {
        let now = Instant::now();
        let mut g = GustState::new(now);
        let m = g.tick(now, &mut fixed_rng());
        assert!(
            (m - 1.0).abs() < 1e-6,
            "fresh GustState must report multiplier 1.0, got {m}"
        );
    }

    #[test]
    fn gust_idle_stays_at_one_until_duration_elapses() {
        let now = Instant::now();
        let mut rng = fixed_rng();
        let mut g = GustState::new(now);
        // Sample several frames inside IDLE — should never leave 1.0.
        for ms in [0, 100, 500, 1_000, 5_000, 10_000] {
            let t = now + Duration::from_millis(ms);
            let m = g.tick(t, &mut rng);
            assert!(
                (m - 1.0).abs() < 1e-6,
                "IDLE phase must keep multiplier at 1.0 (t={ms}ms, got {m})"
            );
        }
    }

    #[test]
    fn gust_transitions_idle_to_attack_after_idle_duration() {
        let now = Instant::now();
        let mut rng = fixed_rng();
        // Construct directly so we know the exact IDLE duration.
        let mut g = GustState {
            phase: GustPhase::Idle,
            phase_start: now,
            phase_duration: Duration::from_secs_f64(30.0),
            peak: 1.0,
            multiplier: 1.0,
        };
        // Just past IDLE duration → should enter ATTACK.
        let m = g.tick(now + Duration::from_millis(30_100), &mut rng);
        assert_eq!(g.phase, GustPhase::Attack);
        assert!(
            (m - 1.0).abs() < 1e-6,
            "first frame of ATTACK must start at 1.0, got {m}"
        );
        assert!(
            g.peak >= GUST_PEAK_MIN && g.peak <= GUST_PEAK_MAX,
            "peak must be sampled into [GUST_PEAK_MIN, GUST_PEAK_MAX], got {}",
            g.peak
        );
    }

    #[test]
    fn gust_attack_ramps_linearly_to_peak() {
        let now = Instant::now();
        let mut rng = fixed_rng();
        let peak = 1.35_f32;
        let mut g = GustState {
            phase: GustPhase::Attack,
            phase_start: now,
            phase_duration: Duration::from_secs_f64(1.0),
            peak,
            multiplier: 1.0,
        };
        // 0% — start.
        assert!(
            (g.tick(now, &mut rng) - 1.0).abs() < 1e-6,
            "attack at t=0 must be 1.0"
        );
        // 50% — midpoint.
        let mid = g.tick(now + Duration::from_millis(500), &mut rng);
        let expected_mid = 1.0 + (peak - 1.0) * 0.5;
        assert!(
            (mid - expected_mid).abs() < 1e-3,
            "attack midpoint must be ~{expected_mid}, got {mid}"
        );
        // 100% (just under) — approaches peak.
        let near = g.tick(now + Duration::from_millis(990), &mut rng);
        assert!(
            (near - peak).abs() < 0.01,
            "attack near-end must approach peak {peak}, got {near}"
        );
    }

    #[test]
    fn gust_full_cycle_returns_to_idle() {
        let now = Instant::now();
        let mut rng = fixed_rng();
        // Pre-set short durations so the test runs fast.
        let mut g = GustState {
            phase: GustPhase::Idle,
            phase_start: now,
            phase_duration: Duration::from_millis(1),
            peak: 1.0,
            multiplier: 1.0,
        };
        // Walk through all 4 phases.
        let mut t = now;
        // IDLE → ATTACK
        t += Duration::from_millis(2);
        g.tick(t, &mut rng);
        assert_eq!(g.phase, GustPhase::Attack);
        // Force ATTACK to complete quickly by overwriting its duration.
        g.phase_duration = Duration::from_millis(1);
        t += Duration::from_millis(2);
        g.tick(t, &mut rng);
        assert_eq!(g.phase, GustPhase::Hold);
        g.phase_duration = Duration::from_millis(1);
        t += Duration::from_millis(2);
        g.tick(t, &mut rng);
        assert_eq!(g.phase, GustPhase::Decay);
        g.phase_duration = Duration::from_millis(1);
        t += Duration::from_millis(2);
        g.tick(t, &mut rng);
        assert_eq!(g.phase, GustPhase::Idle);
        // After full cycle, multiplier is back at 1.0.
        assert!(
            (g.multiplier - 1.0).abs() < 1e-6,
            "multiplier must return to 1.0 after full cycle, got {}",
            g.multiplier
        );
    }

    #[test]
    fn gust_decay_phase_ramps_back_to_one() {
        let now = Instant::now();
        let mut rng = fixed_rng();
        let peak = 1.4_f32;
        let mut g = GustState {
            phase: GustPhase::Decay,
            phase_start: now,
            phase_duration: Duration::from_secs_f64(4.0),
            peak,
            multiplier: peak,
        };
        // Start of decay: should be at peak.
        assert!(
            (g.tick(now, &mut rng) - peak).abs() < 1e-6,
            "decay at t=0 must be at peak"
        );
        // Mid-decay.
        let mid = g.tick(now + Duration::from_secs(2), &mut rng);
        let expected = peak + (1.0 - peak) * 0.5;
        assert!(
            (mid - expected).abs() < 1e-3,
            "decay midpoint must be ~{expected}, got {mid}"
        );
    }
}

#[cfg(kani)]
mod kani_proofs {
    //! NIGHT-depth-hardening-3: bounded model checking of the density
    //! noise band. This is a proof over EVERY column value and a wide
    //! elapsed range, not a sample like the unit tests.
    use super::*;

    #[kani::proof]
    fn density_modifier_stays_in_band_for_any_input() {
        let col: u16 = kani::any();
        let elapsed: f64 = kani::any();
        // Bound the wall-clock reading to the plausible session span so
        // the float model stays decidable; the band holds per window
        // regardless of absolute magnitude.
        kani::assume(elapsed.is_finite() && elapsed >= 0.0 && elapsed < 1.0e6);
        let modifier = column_density_modifier(col, elapsed);
        assert!(
            (DENSITY_NOISE_MIN..=DENSITY_NOISE_MAX).contains(&modifier),
            "density modifier escaped the documented band"
        );
    }

    /// NIGHT-NETRUNNER-Z2: the calibration tooth - the red path proven
    /// live. A verifier that only ever hears positive verdicts can die
    /// silently: one refactor that trivializes an assert or collapses a
    /// symbolic domain leaves a harness green forever while it proves
    /// nothing. This harness asserts a DELIBERATELY FALSE bound - the
    /// modifier claimed above the band's documented ceiling, violated
    /// by every input in the domain - and must REFUTE with a concrete
    /// counterexample (VERIFICATION FAILED, nonzero exit). The kani
    /// lane's calibration seat inverts the verdict: a green run here is
    /// the red alarm that the instrument itself is dead. The lie rides
    /// no interior structure of the band (no assumption about which
    /// columns sit where), so a band retune cannot flip this guard, and
    /// the band harness above plus the shipped bytes are untouched.
    #[kani::proof]
    fn density_band_calibration_must_refute() {
        let col: u16 = kani::any();
        let elapsed: f64 = kani::any();
        // The same domain bound the band harness uses: the plausible
        // session span, so the calibration measures the same machine
        // the law rides.
        kani::assume(elapsed.is_finite() && elapsed >= 0.0 && elapsed < 1.0e6);
        let modifier = column_density_modifier(col, elapsed);
        // The false claim: every input sits ABOVE the ceiling. The band
        // law pins modifier <= DENSITY_NOISE_MAX for all inputs, so the
        // solver owns a reachable counterexample on every domain the
        // law governs - the refutation is guaranteed reachable, cheap,
        // and independent of the band's interior shape.
        assert!(
            modifier > DENSITY_NOISE_MAX,
            "the calibration lie was not refuted - the red path is dead"
        );
    }
}
