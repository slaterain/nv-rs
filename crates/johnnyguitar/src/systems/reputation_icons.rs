//! JohnnyGuitar's reputation icons (`JG/internal/JG/ExtraReputationIcons.cpp`):
//! `SetCustomReputationChangeIcon` gives a reputation (a faction's standing) an icon path per tier
//! (in pain, sad, neutral, very happy), each a copy in the game's heap kept by form id. The game
//! asks JohnnyGuitar first (its call detours) for the icon of the reputation's level box (the tier
//! its fame and infamy levels give) and of its change messages (the tier the message's icon setting
//! gives); a tier without a path, or with an empty one, leaves the game's icon. Kept for the run,
//! never saved or cleared.

use engine_core::extend::{Owner, SiteSlot};
use engine_core::prelude::*;
use std::collections::HashMap;
use std::sync::Mutex;

/// `GetReputationIconHook`: the level box's icon (`TESReputation::GetIcon`, `006167D0`) on both of
/// its paths (`006155F0`).
pub const ICON_SITES: [SiteSlot; 2] = [
    SiteSlot::new(Owner::JohnnyGuitar, 0x0061_56a2),
    SiteSlot::new(Owner::JohnnyGuitar, 0x0061_56fb),
];
/// `GetReputationMessageIconHook`: the change messages' icon setting (`Setting::GetString`,
/// `00403DF0`) in `AddReputationExact` (`00615730`), `AddReputation` (`00615C90`),
/// `RemoveReputationExact` (`00615A00`) and `RemoveReputation` (`00615FA0`); JohnnyGuitar reads the
/// reputation from their frames (`[ebp-0x110]`, `[ebp-0x128]`), the seams give it.
pub const MESSAGE_SITES: [SiteSlot; 8] = [
    SiteSlot::new(Owner::JohnnyGuitar, 0x0061_5855),
    SiteSlot::new(Owner::JohnnyGuitar, 0x0061_594c),
    SiteSlot::new(Owner::JohnnyGuitar, 0x0061_5b19),
    SiteSlot::new(Owner::JohnnyGuitar, 0x0061_5c04),
    SiteSlot::new(Owner::JohnnyGuitar, 0x0061_5e06),
    SiteSlot::new(Owner::JohnnyGuitar, 0x0061_5f0b),
    SiteSlot::new(Owner::JohnnyGuitar, 0x0061_610a),
    SiteSlot::new(Owner::JohnnyGuitar, 0x0061_6203),
];

/// `TESReputation::GetReputationLevel` (`00616950`, `thiscall`: 0 infamy, 1 fame).
const REPUTATION_LEVEL: u32 = 0x0061_6950;

/// The tiers (JohnnyGuitar's tier ids less 1).
pub const IN_PAIN: usize = 0;
pub const SAD: usize = 1;
pub const NEUTRAL: usize = 2;
pub const VERY_HAPPY: usize = 3;

/// The message icon settings that give a tier: `sRepNegativeGainIcon` and `sRepPositiveLossIcon`
/// sad, `sRepNegativeLossIcon` and `sRepPositiveGainIcon` very happy; any other in pain.
const SAD_SETTINGS: [u32; 2] = [0x011c_bad0, 0x011c_bc34];
const VERY_HAPPY_SETTINGS: [u32; 2] = [0x011c_ba00, 0x011c_bd5c];

/// `factionRepIcons`: a reputation's form id to its four paths' copies (0 for a tier never set,
/// JohnnyGuitar's `""`).
#[derive(Default)]
pub struct ReputationIcons(Mutex<HashMap<u32, [u32; 4]>>);

fn icons(e: &Engine) -> std::sync::MutexGuard<'_, HashMap<u32, [u32; 4]>> {
    e.ext_get::<ReputationIcons>()
        .expect("JohnnyGuitar's reputation icons, made at its install")
        .0
        .lock()
        .unwrap_or_else(|p| p.into_inner())
}

/// The map and the seams' handlers.
pub fn install(e: &mut Engine) {
    e.ext_free::<ReputationIcons>();
    for slot in ICON_SITES {
        e.on_site(slot, icon_site);
    }
    for slot in MESSAGE_SITES {
        e.on_site(slot, message_site);
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/ExtraReputationIcons.cpp: Set.
/// The reputation's path for `tier` (0 to 3): a copy of `path` in the game's heap (an empty one
/// too, which reads as none); the copy it replaces freed unless it is empty.
pub fn set(e: &mut Engine, reputation: u32, tier: usize, path: &[u8]) {
    let id = super::form_id(e, reputation);
    let copy = super::heap_copy(e, path);
    let old = std::mem::replace(&mut icons(e).entry(id).or_default()[tier], copy);
    if old != 0 && e.mem.u8(old) != 0 {
        super::heap_free(e, old);
    }
}

/// The reputation's path for `tier` when it is not empty, read while the map is locked and handed
/// out as this engine's copy ([`super::hand_out`]).
fn custom_icon(e: &mut Engine, id: u32, tier: usize) -> Option<u32> {
    let text = {
        let map = icons(e);
        let path = map.get(&id)?[tier];
        if path == 0 || e.mem.u8(path) == 0 {
            return None;
        }
        e.mem.cstr(path)
    };
    Some(super::hand_out(e, &text))
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/ExtraReputationIcons.cpp:
// GetReputationIconHook (its tier).
/// The tier the fame and infamy levels give: in pain, sad, neutral, else very happy.
fn tier_of(fame: u8, infamy: u8) -> usize {
    let (pos, neg) = (fame, infamy);
    if (pos == 0 && neg == 1) || (pos == 2 && (neg == 2 || neg == 3)) || (pos == 3 && neg == 3) {
        IN_PAIN
    } else if ((neg == 2 || neg == 3) && (pos == 0 || pos == 1)) || (pos == 3 && neg == 2) {
        SAD
    } else if ((pos == 0 || pos == 1) && neg == 0) || (pos == 1 && neg == 1) {
        NEUTRAL
    } else {
        VERY_HAPPY
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/ExtraReputationIcons.cpp:
// GetReputationIconHook.
/// The level box's icon (words: the reputation): for a reputation with paths, its fame's then its
/// infamy's level give the tier, and that tier's path answers; else the game's call runs.
fn icon_site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    let reputation = w[0];
    let id = super::form_id(e, reputation);
    if !icons(e).contains_key(&id) {
        return None;
    }
    let fame = e.call(REPUTATION_LEVEL, &args![reputation, 1u32]).u8();
    let infamy = e.call(REPUTATION_LEVEL, &args![reputation, 0u32]).u8();
    custom_icon(e, id, tier_of(fame, infamy))
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/ExtraReputationIcons.cpp:
// GetReputationMessageIconHook.
/// A change message's icon (words: the reputation JohnnyGuitar reads from the change's frame, the
/// icon setting): for a reputation with a form id, its path for the setting's tier; else the
/// game's call runs (JohnnyGuitar's own read of the setting's string is the same).
fn message_site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    let (reputation, setting) = (w[0], w[1]);
    if reputation == 0 {
        return None;
    }
    let id = super::form_id(e, reputation);
    if id == 0 {
        return None;
    }
    let tier = if SAD_SETTINGS.contains(&setting) {
        SAD
    } else if VERY_HAPPY_SETTINGS.contains(&setting) {
        VERY_HAPPY
    } else {
        IN_PAIN
    };
    custom_icon(e, id, tier)
}
