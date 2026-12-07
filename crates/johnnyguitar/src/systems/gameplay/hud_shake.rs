//! JohnnyGuitar's HUD shudder requests (`JG/internal/JG/CustomHUDShake.cpp`):
//! `SetHUDShudderPower` gives the calling script's mod a power (0 takes its request back),
//! `GetHUDShudderPower` reads it. Each frame of the main loop in game mode, the strongest request
//! above 0 shakes the HUD (`PlayerCharacter`'s HUD shudder, `0094c3a0`). A new game and a load
//! about to start drop every request.

use engine_core::prelude::*;
use std::collections::BTreeMap;
use std::sync::Mutex;

/// `InterfaceManager::GetSingleton` and its `currentMode` (+0xC, 1 in game mode).
const INTERFACE_MANAGER: u32 = 0x011d_8a80;
const CURRENT_MODE: u32 = 0xc;
const GAME_MODE: u32 = 1;
/// The HUD shudder (`0094c3a0`, `cdecl`: the power).
const HUD_SHUDDER: u32 = 0x0094_c3a0;
/// The mod index JohnnyGuitar keeps no request for.
const NO_MOD: u8 = 0xff;

/// `shakeRequests`: a mod index to its power.
#[derive(Default)]
struct Requests(Mutex<BTreeMap<u8, f32>>);

fn requests(e: &Engine) -> Option<std::sync::MutexGuard<'_, BTreeMap<u8, f32>>> {
    let r = e.ext_get::<Requests>()?;
    Some(r.0.lock().unwrap_or_else(|p| p.into_inner()))
}

/// The requests.
pub fn install(e: &mut Engine) {
    e.ext_free::<Requests>();
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/CustomHUDShake.cpp: Reset.
/// Every request dropped. Nothing without JohnnyGuitar's requests.
pub fn reset(e: &mut Engine) {
    if let Some(mut r) = requests(e) {
        r.clear();
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/CustomHUDShake.cpp: Get.
/// The power `mod_index` asked for, 0 for none (and for mod index 0xFF).
pub fn get(e: &Engine, mod_index: u8) -> f32 {
    if mod_index == NO_MOD {
        return 0.0;
    }
    requests(e)
        .and_then(|r| r.get(&mod_index).copied())
        .unwrap_or(0.0)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/CustomHUDShake.cpp: Set.
/// `mod_index`'s request is `power`; a power of 0 drops it.
pub fn set(e: &mut Engine, mod_index: u8, power: f32) {
    e.ext_free::<Requests>();
    let Some(mut r) = requests(e) else {
        return;
    };
    if power == 0.0 {
        r.remove(&mod_index);
    } else {
        r.insert(mod_index, power);
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/CustomHUDShake.cpp:
// GetHUDShakePower.
/// The strongest request (the first of equal ones by mod index), 0 with none.
fn power(e: &Engine) -> f32 {
    let Some(r) = requests(e) else {
        return 0.0;
    };
    let mut values = r.values().copied();
    let Some(first) = values.next() else {
        return 0.0;
    };
    values.fold(first, |max, v| if max < v { v } else { max })
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/CustomHUDShake.cpp: Update.
/// In game mode, the HUD shaken by the strongest request when it is above 0.
pub fn update(e: &mut Engine) {
    let power = power(e);
    if power <= 0.0 {
        return;
    }
    let manager = e.mem.u32(INTERFACE_MANAGER);
    if e.mem.u32(manager + CURRENT_MODE) == GAME_MODE {
        e.call(HUD_SHUDDER, &args![power]);
    }
}
