// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! RAPL energy measurement (Linux only).
//!
//! Phase 3 of DeepSeek benchmark restructuring plan.
//!
//! Reads `/sys/class/powercap/intel-rapl:*/energy_uj` for Intel CPUs
//! or `/sys/class/powercap/amd-rapl:*/energy_uj` for AMD CPUs.
//! Falls back to "not available" on non-Linux or when powercap is absent.

use std::fs;

#[derive(Debug, Clone, Default)]
pub(crate) struct EnergySnapshot {
    pub total_energy_uj: u64,
    pub package_count: u32,
    pub available: bool,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct EnergyMetrics {
    pub available: bool,
    pub total_energy_joules: f64,
    pub avg_power_watts: f64,
    pub energy_per_frame_uj: f64,
    pub energy_per_cell_nj: f64,
    pub package_count: u32,
}

impl EnergySnapshot {
    /// Read current RAPL energy from all packages.
    pub(crate) fn now() -> Self {
        let mut total_uj: u64 = 0;
        let mut pkg_count: u32 = 0;
        let mut found = false;

        // Scan /sys/class/powercap/ for any -rapl: entries with energy_uj
        // AMD CPUs use the intel-rapl interface (kernel naming legacy)
        // Note: entries in /sys/class/ are symlinks — fs::read_to_string
        // follows symlinks automatically, so this works.
        if let Ok(entries) = fs::read_dir("/sys/class/powercap") {
            for entry in entries.flatten() {
                let name = entry.file_name();
                let name_str = name.to_string_lossy();
                // Match intel-rapl:0, amd-rapl:0, etc. (top-level packages only,
                // not sub-domains like intel-rapl:0:0 which have 2 colons)
                let colon_count = name_str.matches(':').count();
                if name_str.contains("-rapl:") && colon_count == 1 {
                    // Use the real path (resolve symlink) for reading
                    let real_path = fs::canonicalize(entry.path()).unwrap_or_else(|_| entry.path());
                    let energy_path = real_path.join("energy_uj");
                    match fs::read_to_string(&energy_path) {
                        Ok(energy_str) => {
                            if let Ok(uj) = energy_str.trim().parse::<u64>() {
                                total_uj = total_uj.saturating_add(uj);
                                pkg_count += 1;
                                found = true;
                            }
                        }
                        Err(_) => {
                            // Permission denied or file doesn't exist — skip silently
                        }
                    }
                }
            }
        }

        Self {
            total_energy_uj: total_uj,
            package_count: pkg_count,
            available: found,
        }
    }

    /// Compute delta between two snapshots.
    pub(crate) fn delta(
        &self,
        before: &Self,
        elapsed_secs: f64,
        total_frames: u64,
        total_cells: u64,
    ) -> EnergyMetrics {
        if !self.available || !before.available {
            return EnergyMetrics::default();
        }

        // Handle counter wraparound (RAPL counters can wrap).
        // BD-07: wrapping_sub is the standard idiom for counter deltas —
        // it is correct for both normal (self >= before) and wraparound
        // (self < before) cases, and avoids the previous off-by-one where
        // the explicit `u64::MAX - before + self` formula yielded 0 instead
        // of 1 when the counter wrapped from MAX to 0.
        let energy_delta_uj = self.total_energy_uj.wrapping_sub(before.total_energy_uj);

        let energy_joules = energy_delta_uj as f64 / 1_000_000.0;
        let power_watts = if elapsed_secs > 0.0 {
            energy_joules / elapsed_secs
        } else {
            0.0
        };
        let energy_per_frame = if total_frames > 0 {
            energy_delta_uj as f64 / total_frames as f64
        } else {
            0.0
        };
        let energy_per_cell = if total_cells > 0 {
            (energy_delta_uj as f64 * 1000.0) / total_cells as f64
        } else {
            0.0
        };

        EnergyMetrics {
            available: true,
            total_energy_joules: energy_joules,
            avg_power_watts: power_watts,
            energy_per_frame_uj: energy_per_frame,
            energy_per_cell_nj: energy_per_cell,
            package_count: self.package_count,
        }
    }
}
