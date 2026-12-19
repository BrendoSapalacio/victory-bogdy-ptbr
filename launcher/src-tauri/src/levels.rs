// SPDX-License-Identifier: GPL-3.0-or-later
//! Low / Medium / High for this PC (V2.4 on, where the game menu options work). A level is the
//! Play page's picture, ray tracing and a few game menu options; it is put only when the player
//! presses it, and it leaves every other choice as it is. A starting point by memory size, not a
//! measurement: only the project's own PC was played.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::advice::PcInfo;
use crate::f10::{self, Card};

pub const LEVELS: [&str; 3] = ["low", "medium", "high"];

/// The game menu options a level decides; applying one clears these first.
const MANAGED: [&str; 7] = ["upscaler_mode", "anisotropy", "texture_detail", "crowd_density", "traffic_density", "ray_tracing", "rt_local_shadows"];

#[derive(Debug, Serialize, PartialEq)]
pub struct Level {
    pub level: &'static str,
    pub recommended: bool,
    pub picture: &'static str,
    /// The ray tracing switch.
    pub ray_tracing: bool,
    pub options: Vec<(&'static str, &'static str)>,
}

/// The level by the card's and the PC's memory; an unknown card memory: the middle one.
pub fn recommended(pc: &PcInfo) -> &'static str {
    let gb = |mb: u64| (mb + 512) / 1024;
    match (gb(pc.vram_mb), gb(pc.ram_mb)) {
        (0, _) => "medium",
        (12.., 16..) => "high",
        (8.., 0 | 12..) => "medium",
        _ => "low",
    }
}

/// `clean_shadows`: the player's switch for RX 9000 (on by default); it changes nothing on other cards.
pub fn level(name: &str, pc: &PcInfo, card: Card, clean_shadows: bool) -> Option<Level> {
    let level = *LEVELS.iter().find(|l| **l == name)?;
    let little_vram = pc.vram_mb > 0 && pc.vram_mb < 7 * 1024;
    // The 1440p picture is for a screen that shows it.
    let (picture, ray_tracing, mut options): (_, _, Vec<(&str, &str)>) = match level {
        "low" => ("series-s-fsr", false, vec![("upscaler_mode", "performance"), ("anisotropy", "4x"), ("texture_detail", if little_vram { "1 level down" } else { "full" }), ("crowd_density", "75%"), ("traffic_density", "75%")]),
        "medium" => ("series-s-fsr", true, vec![("anisotropy", "16x"), ("texture_detail", "full"), ("ray_tracing", "lite")]),
        _ => (if pc.height >= 1440 { "1080p-fsr" } else { "series-s-fsr" }, true, vec![("anisotropy", "16x"), ("texture_detail", "full"), ("ray_tracing", "full")]),
    };
    // RX 9000 (issue 16, #13): ray-traced local shadows above low draw blocky, staircase shadows
    // (reported on RX 9070 XT, V2.4.0 and V2.5.0); sun shadows at high were clean. Until the cause
    // is found, a level with ray tracing keeps them at low on these cards, unless the player turned
    // the switch off.
    if ray_tracing && card.rdna4 && clean_shadows {
        options.push(("rt_local_shadows", "low"));
    }
    let rows = f10::rows(card);
    let works = |key: &str, value: &str| rows.iter().any(|r| r.key == key && r.values.contains(&value));
    options.retain(|(k, v)| works(k, v));
    // Without hardware ray tracing the switch stays off.
    let ray_tracing = ray_tracing && works("ray_tracing", "full");
    Some(Level { level, recommended: level == recommended(pc), picture, ray_tracing, options })
}

/// The game menu choices after `level`: the player's own for every row a level does not decide.
pub fn choices(before: &BTreeMap<String, String>, level: &Level) -> BTreeMap<String, String> {
    let mut out: BTreeMap<String, String> = before.iter().filter(|(k, _)| !MANAGED.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect();
    out.extend(level.options.iter().map(|(k, v)| ((*k).to_string(), (*v).to_string())));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pc(vram_gb: u64, ram_gb: u64, height: u32) -> PcInfo {
        PcInfo { vram_mb: vram_gb * 1024, ram_mb: ram_gb * 1024, height, ..PcInfo::default() }
    }

    #[test]
    fn should_recommend_by_memory() {
        assert_eq!(recommended(&pc(16, 48, 1440)), "high");
        assert_eq!(recommended(&pc(16, 8, 1440)), "low");
        assert_eq!(recommended(&pc(8, 16, 1080)), "medium");
        assert_eq!(recommended(&pc(6, 32, 1080)), "low");
        assert_eq!(recommended(&pc(0, 32, 1080)), "medium");
    }

    #[test]
    fn should_only_set_what_works_on_the_card_and_keep_the_players_other_choices() {
        let rx = Card::of(Some("AMD Radeon RX 9060 XT"));
        let old = Card::of(Some("Radeon RX 580 Series"));
        for name in LEVELS {
            for card in [rx, old] {
                let l = level(name, &pc(8, 16, 1080), card, true).unwrap();
                assert!(l.options.iter().all(|(k, v)| f10::known(k, v) && MANAGED.contains(k)), "{name}: {l:?}");
                assert!(crate::known_picture(l.picture), "{name}");
            }
            assert!(!level(name, &pc(8, 16, 1080), old, true).unwrap().ray_tracing);
        }
        assert_eq!(level("high", &pc(16, 48, 1440), rx, true).unwrap().picture, "1080p-fsr");
        assert!(level("ultra", &pc(16, 48, 1440), rx, true).is_none());
        let before = BTreeMap::from([("motion_blur".to_string(), "off".to_string()), ("upscaler_mode".to_string(), "native".to_string())]);
        let after = choices(&before, &level("medium", &pc(8, 16, 1080), rx, true).unwrap());
        assert_eq!(after.get("motion_blur").map(String::as_str), Some("off"));
        assert!(!after.contains_key("upscaler_mode"));
        assert_eq!(after.get("ray_tracing").map(String::as_str), Some("lite"));
    }

    #[test]
    fn should_keep_local_ray_traced_shadows_low_on_rx_9000_only() {
        let local = |l: &Level| l.options.iter().find(|(k, _)| *k == "rt_local_shadows").map(|(_, v)| *v);
        let rx9 = Card::of(Some("AMD Radeon RX 9070 XT"));
        let rx7 = Card::of(Some("AMD Radeon RX 7900 XTX"));
        let none = Card::of(None);
        for name in ["medium", "high"] {
            assert_eq!(local(&level(name, &pc(16, 32, 2160), rx9, true).unwrap()), Some("low"), "{name}");
            assert_eq!(local(&level(name, &pc(16, 32, 2160), rx7, true).unwrap()), None, "{name}");
            assert_eq!(local(&level(name, &pc(16, 32, 2160), none, true).unwrap()), None, "{name}");
        }
        // The low level has no ray tracing, so it leaves the row alone; applying it clears an
        // earlier level's value (the row is managed).
        assert_eq!(local(&level("low", &pc(16, 32, 2160), rx9, true).unwrap()), None);
        let before = BTreeMap::from([("rt_local_shadows".to_string(), "low".to_string())]);
        assert!(!choices(&before, &level("low", &pc(16, 32, 2160), rx9, true).unwrap()).contains_key("rt_local_shadows"));
    }

    #[test]
    fn should_leave_the_local_shadows_alone_when_the_player_turns_the_switch_off() {
        let local = |l: &Level| l.options.iter().find(|(k, _)| *k == "rt_local_shadows").map(|(_, v)| *v);
        let rx9 = Card::of(Some("AMD Radeon RX 9070 XT"));
        let rx7 = Card::of(Some("AMD Radeon RX 7900 XTX"));
        let none = Card::of(None);
        for name in LEVELS {
            assert_eq!(local(&level(name, &pc(16, 32, 2160), rx9, false).unwrap()), None, "{name}");
        }
        // Everything but that row is the same with the switch on or off, on every card.
        for card in [rx9, rx7, none] {
            for name in LEVELS {
                let (on, off) = (level(name, &pc(16, 32, 2160), card, true).unwrap(), level(name, &pc(16, 32, 2160), card, false).unwrap());
                let rest = |l: &Level| l.options.iter().filter(|(k, _)| *k != "rt_local_shadows").cloned().collect::<Vec<_>>();
                assert_eq!((on.picture, on.ray_tracing, rest(&on)), (off.picture, off.ray_tracing, rest(&off)), "{name}");
            }
        }
        // Other cards never get the row, with the switch on or off.
        for clean in [true, false] {
            for card in [rx7, none] {
                for name in LEVELS {
                    assert_eq!(local(&level(name, &pc(16, 32, 2160), card, clean).unwrap()), None);
                }
            }
        }
        // With the switch off a level still clears the row (it is managed, as for every level), so the
        // game menu's own value applies; it does not put "low".
        let own = BTreeMap::from([("rt_local_shadows".to_string(), "high".to_string())]);
        assert!(!choices(&own, &level("high", &pc(16, 32, 2160), rx9, false).unwrap()).contains_key("rt_local_shadows"));
    }
}
