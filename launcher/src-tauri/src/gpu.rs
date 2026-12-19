// SPDX-License-Identifier: GPL-3.0-or-later
//! The graphics adapters of this PC (launcher 2.1.0: the engine runs on AMD only).
//! A start is always an AMD start; the adapters found are kept to say whether the card can run
//! the engine and to size the memory plan from the Radeon's own memory.

/// PCI vendor ids.
pub const VENDOR_AMD: u32 = 0x1002;
/// Microsoft Basic Render Driver: never a choice.
pub const VENDOR_MICROSOFT: u32 = 0x1414;

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize)]
pub struct Adapter {
    pub name: String,
    pub vendor_id: u32,
    pub device_id: u32,
    /// Dedicated video memory in MiB (an integrated GPU has little or none).
    pub vram_mb: u64,
}

/// "AMD" when this PC has a Radeon adapter, "" when it has none.
pub fn detected_vendor(adapters: &[Adapter]) -> &'static str {
    if adapters.iter().any(|a| a.vendor_id == VENDOR_AMD) {
        "AMD"
    } else {
        ""
    }
}

/// The Radeon a start runs on (the one with the most dedicated memory: a discrete card over an
/// integrated one).
pub fn amd_adapter(adapters: &[Adapter]) -> Option<&Adapter> {
    adapters.iter().filter(|a| a.vendor_id == VENDOR_AMD).max_by_key(|a| a.vram_mb)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(name: &str, vendor_id: u32, vram_mb: u64) -> Adapter {
        Adapter { name: name.into(), vendor_id, device_id: 0, vram_mb }
    }

    #[test]
    fn should_find_the_radeon_and_ignore_every_other_adapter() {
        let hybrid = [a("Radeon Graphics", VENDOR_AMD, 512), a("Radeon RX 9060 XT", VENDOR_AMD, 16304), a("Other card", 0x10de, 24000)];
        assert_eq!(detected_vendor(&hybrid), "AMD");
        assert_eq!(amd_adapter(&hybrid).map(|x| x.name.as_str()), Some("Radeon RX 9060 XT"));
        assert_eq!(detected_vendor(&[a("Microsoft Basic Render Driver", VENDOR_MICROSOFT, 0)]), "");
        assert_eq!(detected_vendor(&[a("Intel Arc A770", 0x8086, 16000)]), "");
        assert!(amd_adapter(&[a("Other card", 0x10de, 8000)]).is_none());
    }
}
