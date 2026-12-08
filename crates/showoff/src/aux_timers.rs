//! ShowOff NVSE's aux timers (`SHOWOFF-NVSE/AuxTimers.h`, `internal/AuxTimers.cpp`): named
//! countdowns kept per mod and per owner, counted down once a frame at the main loop
//! ([`main_loop`]), with the events `OnTimerStart`, `OnTimerStop` and `OnTimerUpdate`
//! ([`crate::events`]).
//!
//! - **Where a timer goes** ([`Info`], "copied from JIP's jip_core.h": JIP LN's `AuxVarInfo`): a
//!   name beginning `*` is temporary (never saved), any other is saved in the co-save
//!   ([`crate::cosave`]); a name whose first character after an optional `*` is `_` is shared by
//!   every mod (mod index 0xFF), any other belongs to the calling script's mod; the owner is the
//!   form argument (a reference's base form) or else the calling reference (the player for none).
//! - **A timer** ([`Timer`]): the time it counts down from, the time left and its flags
//!   ([`flag`]): which modes it runs in, seconds or frames, auto-restart, paused, which time
//!   multipliers and pauses it follows, whether each frame sends `OnTimerUpdate`.
//! - **A frame** ([`main_loop`]): the temporary timers, then the saved ones, each map walked in its
//!   order ([`crate::containers`]); a timer whose owner is gone is dropped; a running one loses the
//!   frame's time (or one frame), sends `OnTimerUpdate` if asked, and at 0 or below sends
//!   `OnTimerStop`, then restarts (sending `OnTimerStart`) or is erased. The timers
//!   `AuxTimerStop` marked go at the end ([`remove_pending`]).
//!
//! A script that starts or stops timers from a timer event while the timers count down: 1.84
//! queues a timer `AuxTimerStart` would make then (IntoTheRough's fix) and inserts the queue after
//! both walks. The port makes the timer at once instead, and keeps it out of the frame by its own
//! rule: before the first event of the frame it takes the timers both maps hold (temporary and
//! saved, by mod, owner, name and generation), walks only those, and finds each again by its name
//! and generation after every event. A timer made, or stopped and made again, takes a new
//! generation ([`Timer::generation`], in memory only). So a timer started from an event is in the
//! maps at once (the commands find it, its `OnTimerStart` is sent) and counts from the next frame,
//! whichever map or owner it is in, even under the name of a timer it replaced; a timer an event
//! stopped or erased is passed over.
//!
//! The countdown logic and its flags are Demorome's own (ShowOff NVSE 1.84 at 3df48c8); the
//! owner and mod scheme and the maps are JIP LN NVSE's (GPL-3.0). The log lines ShowOff writes to
//! its own log file (an owner gone, a removal not found) are left out.

use crate::containers::{default_map, Name, UnorderedMap};
use crate::events::{self, TimerEvent};
use crate::ShowOff;
use engine_core::prelude::*;
use jip::commands::jip_fn_aux_variable::{name_scope, subject_id};
use jip::cosave::lookup_form;

/// `AuxTimerValue::Flags`.
pub mod flag {
    /// On by default.
    pub const RUN_IN_MENU_MODE: u32 = 1;
    pub const RUN_IN_GAME_MODE: u32 = 2;
    /// Counts seconds; off, frames.
    pub const COUNT_IN_SECONDS: u32 = 4;
    pub const DEFAULTS: u32 = RUN_IN_MENU_MODE | RUN_IN_GAME_MODE | COUNT_IN_SECONDS;
    /// Off by default.
    pub const AUTO_REMOVE_ON_LOAD_AND_MAIN_MENU: u32 = 8;
    pub const AUTO_RESTARTS: u32 = 0x10;
    pub const IS_PAUSED: u32 = 0x20;
    pub const NOT_AFFECTED_BY_TIME_MULT_IN_MENU_MODE: u32 = 0x40;
    pub const DONT_RUN_WHEN_GAME_PAUSED: u32 = 0x80;
    pub const RUN_ON_TIMER_UPDATE_EVENT: u32 = 0x100;
    pub const IGNORE_TURBO: u32 = 0x200;
    pub const NOT_AFFECTED_BY_TIME_MULT_IN_GAME_MODE: u32 = 0x400;
    /// Hidden: the timer goes at the end of the frame, and no command finds it until then.
    pub const PENDING_REMOVAL: u32 = 0x8000_0000;
}

/// `AuxTimerValue`: the time it counts down from, the time left (stopped at 0 or below), its
/// flags; and the port's own `generation` (in memory only, not in the co-save): which making of
/// the timer under its name this is ([`Timers::find_or_make`]), so that a frame's walk passes
/// over a timer stopped and made again since the frame began.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timer {
    pub countdown: f64,
    pub remaining: f64,
    pub flags: u32,
    pub generation: u64,
}

impl Default for Timer {
    fn default() -> Self {
        Timer {
            countdown: 0.0,
            remaining: 0.0,
            flags: flag::DEFAULTS,
            generation: 0,
        }
    }
}

impl Timer {
    /// `SetTimeToCountdown`: both times.
    pub fn set_countdown(&mut self, time: f64) {
        self.countdown = time;
        self.remaining = time;
    }

    /// `RestartTimer`: the time left back to the start, and not paused.
    pub fn restart(&mut self) {
        self.remaining = self.countdown;
        self.flags &= !flag::IS_PAUSED;
    }

    /// `IsPendingRemoval`.
    pub fn pending_removal(&self) -> bool {
        self.flags & flag::PENDING_REMOVAL != 0
    }
}

/// An owner's timers by name (`AuxTimerVarsMap`), the owners by id (`AuxTimerOwnersMap`), the
/// mods by index (`AuxTimerModsMap`).
pub type Vars = UnorderedMap<Name, Timer>;
pub type Owners = UnorderedMap<u32, Vars>;
pub type Mods = UnorderedMap<u32, Owners>;

/// A timer `AuxTimerStop` marked, to go at the end of the frame (`AuxTimerPendingRemoval`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Removal {
    pub mod_index: u32,
    pub owner: u32,
    pub name: Vec<u8>,
}

/// The timers: the saved ones (`s_auxTimerMapArraysPerm`) and the temporary ones
/// (`s_auxTimerMapArraysTemp`), and the removals waiting for each (`g_auxTimersToRemovePerm`,
/// `g_auxTimersToRemoveTemp`). The game's, in [`ShowOff`]'s shared slot (`g_AuxTimerLock`).
pub struct Timers {
    pub saved: Mods,
    pub temp: Mods,
    pub removals_saved: Vec<Removal>,
    pub removals_temp: Vec<Removal>,
    /// The last generation given ([`Timer::generation`]).
    pub generation: u64,
}

impl Default for Timers {
    fn default() -> Self {
        Timers {
            saved: default_map(),
            temp: default_map(),
            removals_saved: Vec::new(),
            removals_temp: Vec::new(),
            generation: 0,
        }
    }
}

impl Timers {
    /// The saved or the temporary map (`AuxTimerMapInfo::ModsMap`).
    pub fn map(&mut self, temp: bool) -> &mut Mods {
        if temp {
            &mut self.temp
        } else {
            &mut self.saved
        }
    }

    /// The saved or the temporary removals.
    fn removals(&mut self, temp: bool) -> &mut Vec<Removal> {
        if temp {
            &mut self.removals_temp
        } else {
            &mut self.removals_saved
        }
    }

    // Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/internal/AuxTimers.cpp:
    // GetTimerValue (`createIfNotFound` false).
    /// The timer `info` names, unless it is waiting to go (then it is not found).
    pub fn find(&mut self, info: &Info) -> Option<&mut Timer> {
        let timer = self.entry(info.temp, info.mod_index, info.owner, &info.name)?;
        (!timer.pending_removal()).then_some(timer)
    }

    // Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/internal/AuxTimers.cpp:
    // GetTimerValue (`createIfNotFound` true).
    /// The timer `info` names, made (with the defaults) when it is not there, no longer waiting
    /// to go. A timer made, or one waiting to go made again, takes a new generation: to the
    /// frame's walk it is another timer.
    pub fn find_or_make(&mut self, info: &Info) -> &mut Timer {
        self.generation += 1;
        let generation = self.generation;
        let (timer, made) = self
            .map(info.temp)
            .emplace_with(info.mod_index, default_map)
            .0
            .emplace_with(info.owner, default_map)
            .0
            .emplace_with(Name(info.name.clone()), Timer::default);
        if made || timer.pending_removal() {
            timer.generation = generation;
        }
        timer.flags &= !flag::PENDING_REMOVAL;
        timer
    }

    /// The entry of a timer, waiting to go or not.
    pub fn entry(
        &mut self,
        temp: bool,
        mod_index: u32,
        owner: u32,
        name: &[u8],
    ) -> Option<&mut Timer> {
        self.map(temp)
            .get_mut(&mod_index)?
            .get_mut(&owner)?
            .get_mut(&Name(name.to_vec()))
    }

    /// A removal for the end of the frame (`AuxTimerStop`).
    pub fn queue_removal(&mut self, info: &Info) {
        let removal = Removal {
            mod_index: info.mod_index,
            owner: info.owner,
            name: info.name.clone(),
        };
        self.removals(info.temp).push(removal);
    }
}

/// The timers of the game.
pub fn timers(e: &mut Engine) -> &mut Timers {
    &mut e.ext::<ShowOff>().timers
}

/// A timer as a command names it (`AuxTimerMapInfo` by name): its owner, mod, name and whether
/// it is temporary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Info {
    pub owner: u32,
    pub mod_index: u32,
    pub name: Vec<u8>,
    pub temp: bool,
}

impl Info {
    // Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/AuxTimers.h:
    // AuxTimerMapInfo::AuxTimerMapInfo (by name), and JIP LN NVSE's GetSubjectID.
    /// The timer `name` of the form argument (a reference's base form) or else `this`, under
    /// `script`'s mod unless shared; `None` for an empty name or no owner.
    pub fn new(e: &Engine, form: u32, this: u32, script: u32, name: &[u8]) -> Option<Info> {
        if name.is_empty() {
            return None;
        }
        let owner = subject_id(e, form, this);
        if owner == 0 {
            return None;
        }
        let (temp, mod_index) = name_scope(e, script, name);
        Some(Info {
            owner,
            mod_index,
            name: name.to_vec(),
            temp,
        })
    }

    /// `IsPublic`: shared by every mod.
    pub fn public(&self) -> bool {
        self.mod_index == 0xff
    }
}

/// `TimeGlobal::secondsPassed` (`g_timeGlobal` `0x011F6394`, `+0xC`); the global time
/// multiplier (`00716440`, `cdecl`, a `double`); V.A.T.S.'s time multiplier (`009C8CC0`,
/// `thiscall` on `0x011F2250`, a `double`); `MenuMode` (`00702360`, `cdecl`).
const SECONDS_PASSED: u32 = 0x011f_63a0;
const GLOBAL_TIME_MULT: u32 = 0x0071_6440;
const VATS_TIME_MULT: u32 = 0x009c_8cc0;
const VATS_TIME_OBJECT: u32 = 0x011f_2250;
const MENU_MODE: u32 = 0x0070_2360;
/// The player (`g_thePlayer`, `*011DEA3C`) and its `isUsingTurbo` (`+0xE21`); the game setting
/// `fTurboTimeMultiplier` (`0x011D0FA8`, its value at `+4`).
pub const PLAYER: u32 = 0x011d_ea3c;
const IS_USING_TURBO: u32 = 0xe21;
const TURBO_TIME_MULTIPLIER: u32 = 0x011d_0fa8;
/// `g_startMenu` (`0x011DAAC0`), `ConsoleManager::GetSingleton` (`0071B160`, `cdecl`, create)
/// and `IsConsoleOpen` (`004A4020`, `thiscall`).
const START_MENU: u32 = 0x011d_aac0;
const CONSOLE_INSTANCE: u32 = 0x0071_b160;
const CONSOLE_IS_OPEN: u32 = 0x004a_4020;

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/internal/utility.cpp: IsGamePaused.
/// The start menu or the console is open.
fn game_paused(e: &mut Engine) -> bool {
    if e.mem.u32(START_MENU) != 0 {
        return true;
    }
    let console = e.call(CONSOLE_INSTANCE, &args![1u32]).u32();
    e.call(CONSOLE_IS_OPEN, &args![console]).bool()
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/ShowOffNVSE.cpp: MessageHandler
// (`kMessage_MainGameLoop`'s timers), and SHOWOFF-NVSE/internal/AuxTimers.cpp: DoCountdown.
/// At the main loop: with any timer, the time multipliers and the menu mode taken, the saved
/// timers marked changed for the co-save (when there are any), the temporary timers and then the
/// saved ones counted down; then the removals. (ShowOff takes the multipliers every frame, timers
/// or not: plain reads of the game's state, left out when there is nothing to count.)
pub fn main_loop(e: &mut Engine) {
    let t = timers(e);
    let (saved, temp) = (!t.saved.is_empty(), !t.temp.is_empty());
    if saved || temp {
        let global = e.call(GLOBAL_TIME_MULT, &[]).f64();
        let vats = e.call(VATS_TIME_MULT, &args![VATS_TIME_OBJECT]).f64();
        let menu = e.call(MENU_MODE, &[]).bool();
        if saved {
            crate::cosave::mark_changed(e, crate::cosave::changed::TIMERS);
        }
        let walks = [true, false].map(|temp| (temp, frame_timers(e, temp)));
        for (temp, mods) in walks {
            countdown(e, global, vats, menu, temp, mods);
        }
    }
    remove_pending(e);
}

/// What a frame takes off a timer that counts seconds: the frame's seconds without the global
/// time multiplier, with V.A.T.S.'s, and with it but not the player's turbo.
#[derive(Clone, Copy)]
struct Deltas {
    plain: f64,
    with_mult: f64,
    no_turbo: f64,
    menu: bool,
}

/// The timers a map holds at the start of the frame: each mod's owners' names and generations,
/// in the map's order.
type FrameTimers = Vec<(u32, Vec<(u32, Vec<(Name, u64)>)>)>;

fn frame_timers(e: &mut Engine, temp: bool) -> FrameTimers {
    let names = |vars: &Vars| -> Vec<(Name, u64)> {
        vars.iter()
            .map(|(k, t)| (k.clone(), t.generation))
            .collect()
    };
    let owners = |owners: &Owners| -> Vec<(u32, Vec<(Name, u64)>)> {
        owners.iter().map(|(o, vars)| (*o, names(vars))).collect()
    };
    timers(e)
        .map(temp)
        .iter()
        .map(|(m, o)| (*m, owners(o)))
        .collect()
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/internal/AuxTimers.cpp:
// Impl::DoCountdown.
/// One map's countdown (temporary or saved): nothing when it held no timers at the start of the
/// frame; else the frame's times, and each timer it held then ([`frame_timers`]) in the map's
/// order, each owner left empty and then each mod left empty erased.
fn countdown(e: &mut Engine, global: f64, vats: f64, menu: bool, temp: bool, mods: FrameTimers) {
    if mods.is_empty() {
        return;
    }
    let seconds = f64::from(e.mem.f32(SECONDS_PASSED));
    let with_mult = seconds * vats;
    let player = e.mem.u32(PLAYER);
    let no_turbo = if e.mem.u8(player + IS_USING_TURBO) != 0 {
        with_mult / f64::from(e.mem.f32(TURBO_TIME_MULTIPLIER + 4))
    } else {
        with_mult
    };
    let d = Deltas {
        plain: seconds / global,
        with_mult,
        no_turbo,
        menu,
    };
    for (m, owners) in mods {
        for (owner, names) in owners {
            for (name, generation) in names {
                let at = At {
                    temp,
                    m,
                    owner,
                    name: &name.0,
                    generation,
                };
                count_one(e, &at, d);
            }
            if let Some(owners) = timers(e).map(temp).get_mut(&m) {
                if owners.get(&owner).is_some_and(|v| v.is_empty()) {
                    owners.erase(&owner);
                }
            }
        }
        let map = timers(e).map(temp);
        if map.get(&m).is_some_and(|o| o.is_empty()) {
            map.erase(&m);
        }
    }
}

/// A timer of the frame's walk: its map, mod, owner, name and generation.
struct At<'a> {
    temp: bool,
    m: u32,
    owner: u32,
    name: &'a [u8],
    generation: u64,
}

/// The timer's flags and time left, if it is still the one the walk took (an event may have
/// erased it, or stopped it and made it again).
fn now(e: &mut Engine, at: &At) -> Option<Timer> {
    let t = timers(e).entry(at.temp, at.m, at.owner, at.name).copied()?;
    (t.generation == at.generation).then_some(t)
}

/// Erases a timer from its owner (`Iterator::Remove`).
fn erase(e: &mut Engine, temp: bool, m: u32, owner: u32, name: &[u8]) {
    if let Some(vars) = timers(e)
        .map(temp)
        .get_mut(&m)
        .and_then(|o| o.get_mut(&owner))
    {
        vars.erase(&Name(name.to_vec()));
    }
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/internal/AuxTimers.cpp:
// Impl::DoCountdown (one timer).
/// One timer's frame: dropped when its owner is gone; else unless paused, waiting to go, or held
/// by the game's pause, and when it runs in this mode, its time taken off (the frame's seconds,
/// as a `float`, by its multipliers; or one frame), `OnTimerUpdate` sent when it asks for it, and
/// at 0 or below (still there, not stopped by the events) `OnTimerStop`, then (unless an event
/// stopped or restarted it) restarted with `OnTimerStart` or erased.
fn count_one(e: &mut Engine, at: &At, d: Deltas) {
    let &At {
        temp,
        m,
        owner,
        name,
        ..
    } = at;
    let Some(t) = now(e, at) else {
        return;
    };
    let form = lookup_form(e, owner);
    if form == 0 {
        erase(e, temp, m, owner, name);
        return;
    }
    if t.flags & flag::IS_PAUSED != 0 || t.pending_removal() {
        return;
    }
    if t.flags & flag::DONT_RUN_WHEN_GAME_PAUSED != 0 && game_paused(e) {
        return;
    }
    let runs = (t.flags & flag::RUN_IN_MENU_MODE != 0 && d.menu)
        || (t.flags & flag::RUN_IN_GAME_MODE != 0 && !d.menu);
    if !runs {
        return;
    }
    let passed: f32 = if t.flags & flag::COUNT_IN_SECONDS != 0 {
        let plain = (t.flags & flag::NOT_AFFECTED_BY_TIME_MULT_IN_MENU_MODE != 0 && d.menu)
            || (t.flags & flag::NOT_AFFECTED_BY_TIME_MULT_IN_GAME_MODE != 0 && !d.menu);
        let delta = if plain {
            d.plain
        } else if t.flags & flag::IGNORE_TURBO != 0 {
            d.no_turbo
        } else {
            d.with_mult
        };
        delta as f32
    } else {
        1.0
    };
    if let Some(timer) = timers(e).entry(temp, m, owner, name) {
        timer.remaining -= f64::from(passed);
    }
    let perm = name.first() != Some(&b'*');
    let public = name.get(usize::from(!perm)) == Some(&b'_');
    let ev = events::Dispatch {
        owner,
        name,
        mod_index: m,
        public,
        form,
    };
    if t.flags & flag::RUN_ON_TIMER_UPDATE_EVENT != 0 {
        events::dispatch(e, TimerEvent::Update, &ev, Some(passed.to_bits()));
    }
    let Some(t) = now(e, at) else {
        return;
    };
    let ended = t.remaining <= 0.0;
    if t.pending_removal() || !ended {
        return;
    }
    events::dispatch(e, TimerEvent::Stop, &ev, None);
    let Some(t) = now(e, at) else {
        return;
    };
    if t.pending_removal() || t.remaining > 0.0 {
        return;
    }
    if t.flags & flag::AUTO_RESTARTS != 0 {
        if let Some(timer) = timers(e).entry(temp, m, owner, name) {
            timer.remaining = timer.countdown;
        }
        events::dispatch(e, TimerEvent::Start, &ev, None);
    } else {
        erase(e, temp, m, owner, name);
    }
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/internal/AuxTimers.cpp:
// RemovePendingTimers, Impl::RemovePendingTimers.
/// The timers `AuxTimerStop` marked, temporary then saved: each still marked is erased (one
/// started again since is kept), with its owner and mod when they are left empty; the lists
/// empty.
pub fn remove_pending(e: &mut Engine) {
    for temp in [true, false] {
        let t = timers(e);
        let removals = std::mem::take(t.removals(temp));
        if removals.is_empty() {
            continue;
        }
        let map = t.map(temp);
        let mut mods = Vec::new();
        for r in removals {
            let Some(owners) = map.get_mut(&r.mod_index) else {
                continue;
            };
            let Some(vars) = owners.get_mut(&r.owner) else {
                continue;
            };
            let key = Name(r.name);
            if !vars.get(&key).is_some_and(Timer::pending_removal) {
                continue;
            }
            vars.erase(&key);
            if vars.is_empty() {
                owners.erase(&r.owner);
                mods.push(r.mod_index);
            }
        }
        for m in mods {
            if map.get(&m).is_some_and(|o| o.is_empty()) {
                map.erase(&m);
            }
        }
    }
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/internal/AuxTimers.cpp:
// HandleAutoRemoveTempTimers.
/// Before a load and at the main menu: the temporary timers flagged to go then are erased (with
/// no `OnTimerStop`; one waiting to go is passed over), and every owner and mod left empty.
pub fn auto_remove_temp(e: &mut Engine) {
    let map = &mut timers(e).temp;
    map.retain(|_, owners| {
        owners.retain(|_, vars| {
            vars.retain(|_, t| {
                t.pending_removal() || t.flags & flag::AUTO_REMOVE_ON_LOAD_AND_MAIN_MENU == 0
            });
            !vars.is_empty()
        });
        !owners.is_empty()
    });
}

#[cfg(test)]
#[path = "aux_timers_tests.rs"]
mod tests;
