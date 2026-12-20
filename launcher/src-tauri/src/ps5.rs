// SPDX-License-Identifier: GPL-3.0-or-later
//! "PS5 preset (quality)" (launcher 2.2.0, engine V2.8 on). A quality preset inspired by the
//! "PS5 Pro" profile of larp-more-better (GPL-3.0), translated to AMD by the engine: it only raises
//! game settings, never lowers them, and costs card memory and FPS by design.
//!
//! The launcher's whole part is one switch: `BOGDY_PRESET_PS5=1` in the start's environment when the
//! player chose it and the chosen engine is V2.8 or newer. Nothing else is passed: the engine owns the
//! table of values. Never on by default; a configuration without the key keeps it off.

use serde::Serialize;

/// The engine's switch (read by the engine V2.8 on; the start script keeps it because the engine
/// reads it, older engines drop it).
pub const ENV_KEY: &str = "BOGDY_PRESET_PS5";
const ENV_ON: &str = "1";

/// The first engine version that has the preset (test and rc tags count as their version).
pub const MIN_ENGINE: (u64, u64, u64) = (2, 8, 0);

/// Card memory below this is warned about (GiB, rounded as the levels round it): the preset raises
/// shadows, BVH quality and turns VRS off, so more VRAM is used. Warned only, never in the way.
pub const MIN_VRAM_GB: u64 = 12;

/// Whether the engine `tag` takes the preset.
pub fn engine_takes(tag: &str) -> bool {
    crate::providers::at_least(tag, MIN_ENGINE)
}

/// Whether a card of `vram_mb` MiB is under [`MIN_VRAM_GB`]. Unknown memory (0): no warning, as the
/// checks before PLAY never call an unknown a problem.
pub fn low_vram(vram_mb: u64) -> bool {
    vram_mb > 0 && (vram_mb + 512) / 1024 < MIN_VRAM_GB
}

/// The environment the preset adds to a start of `tag`: the switch only when `chosen` and the engine
/// takes it; nothing otherwise (an older engine shows the option greyed out).
pub fn env(chosen: bool, tag: &str) -> Option<(&'static str, &'static str)> {
    (chosen && engine_takes(tag)).then_some((ENV_KEY, ENV_ON))
}

/// What the Play page shows for the option.
#[derive(Serialize, Debug, Default, Clone, PartialEq)]
pub struct Status {
    /// The player's saved choice.
    pub chosen: bool,
    /// The chosen engine version takes it (V2.8 on); else the option is greyed out ("requires V2.8").
    pub available: bool,
    /// The Radeon's own memory, MiB (0: unknown).
    pub vram_mb: u64,
    /// Under 12 GB: a warning, the player may still choose it.
    pub low_vram: bool,
    /// Whether a start now would send the switch.
    pub active: bool,
}

pub fn status(chosen: bool, tag: &str, vram_mb: u64) -> Status {
    let available = engine_takes(tag);
    Status { chosen, available, vram_mb, low_vram: low_vram(vram_mb), active: env(chosen, tag).is_some() }
}

/// A start's environment without the preset: the safe start after a crash raises nothing.
pub fn strip(env: &mut Vec<(String, String)>) {
    env.retain(|(k, _)| k != ENV_KEY);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_send_the_switch_only_when_chosen_on_v2_8_or_newer() {
        for tag in ["v2.8.0", "v2.8.0-test1", "v2.8.0-rc2", "v2.8.1", "v2.9.0", "v3.0.0", "2.8.0"] {
            assert_eq!(env(true, tag), Some(("BOGDY_PRESET_PS5", "1")), "{tag}");
            assert_eq!(env(false, tag), None, "{tag}");
        }
        for tag in ["v2.7.0", "v2.7.9", "v2.7.0-test2", "v2.6.0", "v1.8.0", "", "latest", "v2.8"] {
            assert_eq!(env(true, tag), None, "{tag}");
        }
    }

    #[test]
    fn should_be_off_by_default() {
        let s = status(bool::default(), "v2.8.0", 16 * 1024);
        assert!(!s.chosen && !s.active && s.available);
        assert_eq!(env(bool::default(), "v2.8.0"), None);
    }

    #[test]
    fn should_grey_out_older_engines_but_keep_the_choice() {
        let s = status(true, "v2.7.0", 16 * 1024);
        assert!(s.chosen && !s.available && !s.active);
        let s = status(true, "v2.8.0", 16 * 1024);
        assert!(s.chosen && s.available && s.active);
    }

    #[test]
    fn should_warn_under_12_gb_but_never_block() {
        // What Windows reports for 8, 12 and 16 GB Radeons.
        assert!(low_vram(8176));
        assert!(low_vram(10 * 1024));
        assert!(!low_vram(12272));
        assert!(!low_vram(16304));
        assert!(!low_vram(0), "unknown memory: no warning");
        let s = status(true, "v2.8.0", 8176);
        assert!(s.low_vram && s.active, "warned, still sent");
    }

    #[test]
    fn should_leave_a_safe_start_without_the_preset() {
        let mut e = vec![("VICTORY_LAUNCHER_SWITCHES".to_string(), "HDR=0".to_string()), (ENV_KEY.to_string(), "1".to_string())];
        strip(&mut e);
        assert_eq!(e, vec![("VICTORY_LAUNCHER_SWITCHES".to_string(), "HDR=0".to_string())]);
    }
}
