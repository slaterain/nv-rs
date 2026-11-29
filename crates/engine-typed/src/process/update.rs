//! `ProcessLists::UpdateProcessLists` (`0096d810`), the process lists' per-frame update the main
//! loop runs after the frame is shown (the P1 stage), with the system time clock's getter and
//! setter it shares with the rest of the game.
//!
//! Stage 1: the objects stay in guest memory; each function stays registered at its exe address.
//! **Floats:** the main thread's only (24-bit precision): the comment timers, the clock, the time
//! with no processing and the crime timer are each one `f32` addition or subtraction, the frame
//! rate `1.0 / frame time` one `f32` division chopped to an integer as `_ftol2` does, and the
//! compares are the exe's (`TEST AH` and the parity jumps: a NaN takes the side the exe's jump
//! gives it). The constants 0.0, 1.0, 2.0 and 100000.0 are the exe's doubles (`01012060`,
//! `01012070`, `01011590`, `0108c160`).

use super::{array, levels, FAMILY};
use crate::ai;
use engine_core::ptr::Ptr;
use engine_core::x87::{fistp_chop, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// The profiling scope's enter and leave (`thiscall(scope, id, mode, file, line)` and
/// `thiscall(scope)`) and the source file's name the exe passes (`ProcessLists.cpp`, line 0x521).
const SCOPE_ENTER: u32 = 0x0040_4eb0;
const SCOPE_LEAVE: u32 = 0x0040_4ee0;
const SOURCE_FILE: u32 = 0x0108_c11c;
/// The frame timer (`011f6394`): its float at +0xc is the frame time (`0084d030`, in place).
const FRAME_TIMER: u32 = 0x011f_6394;
/// The game calendar and its getters: `GetHour` (`00867da0`), the year (`00867c60`), `GetMonth`
/// (`00867d20`) by address, `GetDay` (`00867d60`) the AI family's.
const CALENDAR: u32 = 0x011d_e7b8;
const CALENDAR_HOUR: u32 = 0x0086_7da0;
const CALENDAR_YEAR: u32 = 0x0086_7c60;
const CALENDAR_MONTH: u32 = 0x0086_7d20;
/// Where the update publishes them: the hour (a float), the year, the month and the day (a byte).
const GAME_HOUR: u32 = 0x011e_0358;
const GAME_YEAR: u32 = 0x011e_035c;
const GAME_MONTH: u32 = 0x011a_39c4;
const GAME_DAY: u32 = 0x011e_0360;
/// The player.
const PLAYER: u32 = 0x011d_ea3c;
/// The integer setting whose value 1 runs `004772f0` (`0043d4d0` on it is its word +4, in place).
const SETTING: u32 = 0x011c_3ea4;
/// The byte `00525420` answers (in place).
const PROCESSING_PAUSED: u32 = 0x011d_ea2a;
/// The process lock (`011f11a0`): its try-enter `0078d200` (by address) and the dispatch family's
/// enter and leave.
const PROCESS_LOCK: u32 = 0x011f_11a0;
const LOCK_TRY_ENTER: u32 = 0x0078_d200;
/// The system time clock (`011e0e2c`, a float).
const SYSTEM_TIME_CLOCK: u32 = 0x011e_0e2c;
/// `ProcessLists` fields: `fSecondsPassedNoProcess` (+0), `fPlayerActionCommentTimer` (+0x154),
/// `fPlayerKnockObjectCommentTimer` (+0x158), the process flags of the low (+0x103a9), middle-high
/// (+0x103aa) and middle-low (+0x103ab) lists, `iNumberHighActors` (+0x103b0) and
/// `fCrimeUpdateTimer` (+0x103b4).
const SECONDS_PASSED: u32 = 0;
const ACTION_COMMENT_TIMER: u32 = 0x154;
const KNOCK_COMMENT_TIMER: u32 = 0x158;
const PROCESS_LOW: u32 = 0x103a9;
const PROCESS_MIDDLE_HIGH: u32 = 0x103aa;
const PROCESS_MIDDLE_LOW: u32 = 0x103ab;
const NUMBER_HIGH_ACTORS: u32 = 0x103b0;
const CRIME_UPDATE_TIMER: u32 = 0x103b4;

/// A float field (moved by `FLD`, which quiets a signalling NaN).
fn float_at(e: &Engine, at: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(e.mem.u32(at)))
}

/// The frame time (`0084d030` on the frame timer: its float at +0xc).
fn frame_time(e: &Engine) -> f32 {
    float_at(e, FRAME_TIMER + 0xc)
}

/// The process array (the lists' +4).
fn array_at(this: Ptr) -> Ptr {
    Ptr::new(this.addr().wrapping_add(4))
}

fn lock(e: &mut Engine) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(e, Ptr::new(PROCESS_LOCK), 0u32)
    );
}

fn unlock(e: &mut Engine) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fba0,
        crate::dispatch::refs::unlock(e, Ptr::new(PROCESS_LOCK))
    );
}

/// Whether `00525420` holds processing back (its byte).
fn processing_paused(e: &Engine) -> bool {
    e.mem.u8(PROCESSING_PAUSED) != 0
}

/// Counts a timer down by the frame time while it is not negative (`0.0 <= timer`; a NaN stays).
fn count_down(e: &mut Engine, at: u32) {
    let timer = float_at(e, at);
    if timer >= 0.0 {
        let left = timer - frame_time(e);
        e.mem.set_u32(at, left.to_bits());
    }
}

// Typed from 0096d810
/// `ProcessLists::UpdateProcessLists` (Xbox PDB; `thiscall(lists)`), inside its profiling scope:
/// the two comment timers counted down, the calendar's hour, year, month and day published,
/// `008d5bc0`, `00977cb0` with the player's two action words and `008d1560` run, `004772f0` when
/// the setting at `011c3ea4` is 1; the system time clock moved on by the frame time, the level-0
/// tail kept as `iNumberHighActors` and the frame time added to the time with no processing. Below
/// 50 frames a second (`1 / frame time` chopped) the passes wait: below 10 until a second has gone
/// by with no processing (the frame time added once more while waiting), else for half of what the
/// frame left of a second; the time with no processing starts again from 0.0 when they run. Then
/// the low list (when on, processing is not held back and the lock is free), the middle-low list
/// (when on and not held back) and the middle-high list (when on) are updated under the lock, and
/// the crime timer counts down, or when it is no longer positive `009723f0` runs.
pub fn update_process_lists(e: &mut Engine, this: Ptr) {
    e.with_stack(8, |e, scope| {
        e.call(
            SCOPE_ENTER,
            &args![scope, 0x2au32, 1u32, SOURCE_FILE, 0x521u32],
        );
        update_body(e, this);
        e.call(SCOPE_LEAVE, &args![scope]);
    });
}

fn update_body(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    count_down(e, base.wrapping_add(ACTION_COMMENT_TIMER));
    count_down(e, base.wrapping_add(KNOCK_COMMENT_TIMER));
    let hour = e.call(CALENDAR_HOUR, &args![CALENDAR]).f32();
    e.mem.set_u32(GAME_HOUR, hour.to_bits());
    let year = e.call(CALENDAR_YEAR, &args![CALENDAR]).u32();
    e.mem.set_u32(GAME_YEAR, year);
    let month = e.call(CALENDAR_MONTH, &args![CALENDAR]).u32();
    e.mem.set_u32(GAME_MONTH, month);
    let day = typed_call!(
        ai::FAMILY,
        0x0086_7d60,
        ai::middle_low_process::calendar_day(e, Ptr::new(CALENDAR))
    );
    e.mem.set_u8(GAME_DAY, day.to_le_bytes()[0]);
    typed_call!(FAMILY, 0x008d_5bc0, update_barks(e));
    // `009640b0` and `00964060` take no stack word; the pushed 0 and the first answer are the last
    // two words of `00977cb0` (`RET 0xc`).
    let player = Ptr::new(e.mem.u32(PLAYER));
    let first = first_action_object(e, player);
    let second = first_action_kind(e, player);
    e.call(0x0097_7cb0, &args![base, second, first, 0u32]);
    run_queued_list(e);
    if e.mem.u32(SETTING + 4) == 1 {
        e.call(0x0047_72f0, &[]);
    }
    let step = frame_time(e);
    let clock = float_at(e, SYSTEM_TIME_CLOCK) + step;
    typed_call!(FAMILY, 0x0096_d4b0, set_system_time_clock(e, this, clock));
    let frame_rate = fistp_chop(f64::from(1.0 / step));
    let tail = typed_call!(FAMILY, 0x005b_e5c0, array::level_tail(e, array_at(this), 0));
    e.mem.set_u32(base.wrapping_add(NUMBER_HIGH_ACTORS), tail);
    let passed_at = base.wrapping_add(SECONDS_PASSED);
    let passed = float_at(e, passed_at) + step;
    e.mem.set_u32(passed_at, passed.to_bits());
    let mut run = true;
    if frame_rate < 50 {
        // `FCOMP` with 1.0, `TEST AH, 5`, `JP`: less than a second waits; a second or more (or a NaN)
        // runs and starts again from 0.0.
        let passed = float_at(e, passed_at);
        let left = if passed < 1.0 {
            run = false;
            if frame_rate < 10 {
                passed + step
            } else {
                (1.0 - step) / 2.0 + passed
            }
        } else {
            0.0
        };
        e.mem.set_u32(passed_at, left.to_bits());
    }
    if !run {
        return;
    }
    if e.mem.u8(base.wrapping_add(PROCESS_LOW)) != 0
        && !processing_paused(e)
        && e.call(LOCK_TRY_ENTER, &args![PROCESS_LOCK]).bool()
    {
        typed_call!(FAMILY, 0x0096_b050, levels::update_low(e, this, 0.0, 0));
        unlock(e);
    }
    if e.mem.u8(base.wrapping_add(PROCESS_MIDDLE_LOW)) != 0 && !processing_paused(e) {
        lock(e);
        typed_call!(
            FAMILY,
            0x0096_b470,
            levels::update_middle_low(e, this, 0.0, 0)
        );
        unlock(e);
    }
    if e.mem.u8(base.wrapping_add(PROCESS_MIDDLE_HIGH)) != 0 {
        lock(e);
        typed_call!(
            FAMILY,
            0x0096_b810,
            levels::update_middle_high(e, this, 0.0, 0)
        );
        unlock(e);
    }
    // `TEST AH, 0x41`, `JP`: positive (or NaN) counts down; otherwise the crime update runs.
    let crime_at = base.wrapping_add(CRIME_UPDATE_TIMER);
    let crime = float_at(e, crime_at);
    if crime > 0.0 || crime.is_nan() {
        let left = crime - frame_time(e);
        e.mem.set_u32(crime_at, left.to_bits());
    } else {
        typed_call!(FAMILY, 0x0097_23f0, update_crimes(e, this));
    }
}

// Typed from 0096d490
/// `ProcessLists::GetSystemTimeClock` (Xbox PDB; `thiscall`, `this` not read): the clock's float
/// (`FLD`, a signalling NaN quieted).
pub fn system_time_clock(e: &mut Engine, _this: Ptr) -> f32 {
    float_at(e, SYSTEM_TIME_CLOCK)
}

// Typed from 0096d4b0
/// `ProcessLists::SetSystemTimeClock` (Xbox PDB; `thiscall(lists, clock)`, `this` not read): the
/// clock stored (by `FLD`/`FSTP`), then 0.0 instead when it is above 100000.0 (`TEST AH, 0x41`:
/// a NaN is not), a NaN (`_isnan`) or an infinity (`_finite`).
pub fn set_system_time_clock(e: &mut Engine, _this: Ptr, clock: f32) {
    let clock = f32::from_bits(x87_quiet_bits(clock.to_bits()));
    let kept = if f64::from(clock) > 100_000.0 || !clock.is_finite() {
        0.0
    } else {
        clock
    };
    e.mem.set_u32(SYSTEM_TIME_CLOCK, kept.to_bits());
}

/// The list `008d1560` empties (`011dfe14`) and its head's removal (`0063f7b0`).
const QUEUED_LIST: u32 = 0x011d_fe14;
const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
/// The player's action list (`pListofActions`, +0x60c).
const ACTION_LIST: u32 = 0x60c;

// Typed from 008d1560
/// Empties the list at `011dfe14` (no words; `ECX` not read): while it is not empty (`008256d0`:
/// both its words 0), its first item's slot 0x1c4 runs and the head is removed (`0063f7b0`).
pub fn run_queued_list(e: &mut Engine) {
    while e.mem.u32(QUEUED_LIST.wrapping_add(4)) != 0 || e.mem.u32(QUEUED_LIST) != 0 {
        let item = e.mem.u32(QUEUED_LIST);
        e.vcall(item, 0x1c4, &[]);
        e.call(LIST_REMOVE_HEAD, &args![QUEUED_LIST]);
    }
}

/// The player's first action (the first word of its action list), 0 with no list.
fn first_action(e: &Engine, player: Ptr) -> u32 {
    match e.mem.u32(player.addr().wrapping_add(ACTION_LIST)) {
        0 => 0,
        list => e.mem.u32(list),
    }
}

// Typed from 009640b0
/// `thiscall(player)`: the object (+8) of the first entry of the player's action list (+0x60c), 0
/// when the list is missing or empty.
pub fn first_action_object(e: &mut Engine, this: Ptr) -> u32 {
    match first_action(e, this) {
        0 => 0,
        action => e.mem.u32(action.wrapping_add(8)),
    }
}

// Typed from 00964060
/// `thiscall(player)`: the kind (its first word) of the first entry of the player's action list
/// (+0x60c), 0 when the list is missing or empty.
pub fn first_action_kind(e: &mut Engine, this: Ptr) -> u32 {
    match first_action(e, this) {
        0 => 0,
        action => e.mem.u32(action),
    }
}

/// The five crime lists (`ProcessLists` +0x44), `Crime::ShouldCrimeBeRemoved` (`009eb8a0`),
/// `Crime::ClearActorKnowList` (`009eba30`), the crime's deleting destructor (`008f25e0`) and the
/// list's removal of an item (`00905330`, with a stack word holding it).
const CRIME_LISTS: u32 = 0x44;
const CRIME_SHOULD_BE_REMOVED: u32 = 0x009e_b8a0;
const CRIME_CLEAR_KNOW_LIST: u32 = 0x009e_ba30;
const CRIME_DELETE: u32 = 0x008f_25e0;
const LIST_REMOVE_ITEM: u32 = 0x0090_5330;

// Typed from 009723f0
/// The crime update (`thiscall(lists)`; when the crime timer runs out): each of the five crime
/// lists is walked from its head, and a crime `Crime::ShouldCrimeBeRemoved` wants gone has its
/// actors forget it, leaves the list (the walk starts again from the head) and, when the removal
/// leaves it set, is deleted. Then `fCrimeUpdateTimer` is `iNumberHighActors` plus 10.0 (the exe's
/// double), stored as a float.
pub fn update_crimes(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for kind in 0..5u32 {
        let head = e.mem.u32(base.wrapping_add(CRIME_LISTS + 4 * kind));
        let mut node = head;
        while node != 0 && e.mem.u32(node) != 0 {
            let crime = e.mem.u32(node);
            if e.call(CRIME_SHOULD_BE_REMOVED, &args![crime]).bool() {
                e.call(CRIME_CLEAR_KNOW_LIST, &args![crime]);
                let left = e.with_stack(4, |e, local| {
                    e.mem.set_u32(local.addr(), crime);
                    e.call(LIST_REMOVE_ITEM, &args![head, local]);
                    e.mem.u32(local.addr())
                });
                if left != 0 {
                    e.call(CRIME_DELETE, &args![left, 1u32]);
                }
                node = head;
            } else {
                node = e.mem.u32(node.wrapping_add(4));
            }
        }
    }
    let count = e.mem.i32(base.wrapping_add(NUMBER_HIGH_ACTORS));
    let timer = x87_store32(f64::from(count) + 10.0);
    e.mem.set_u32(base.wrapping_add(CRIME_UPDATE_TIMER), timer);
}

/// The follower barks' list (`011e0098`), the tick count (`00457fe0`), a bark's condition
/// (`008d5e30`), renewal (`008d6000`) and saying (`008d6050`), the speaker's flag byte
/// (`00566950`) and the free (`00401030`).
const BARK_LIST: u32 = 0x011e_0098;
const TICK_COUNT: u32 = 0x0045_7fe0;
const BARK_CONDITION: u32 = 0x008d_5e30;
const BARK_RENEW: u32 = 0x008d_6000;
const BARK_SAY: u32 = 0x008d_6050;
const SPEAKER_FLAG: u32 = 0x0056_6950;
const FREE: u32 = 0x0040_1030;

// Typed from 008d5bc0
/// The follower barks' per-frame update (no words): for each entry (`m_pSpeaker` +0,
/// `m_eBarkType` +4, `m_tNoRepeatExpiration` +8, `m_tNoOtherBarksExpiration` +0xc) with a speaker
/// whose no-repeat time has passed: when its condition holds and the speaker's flag byte is set,
/// the bark is renewed and said; otherwise it is dropped once its other-barks time has passed or
/// the speaker's flag byte is clear: freed and its node removed (`0063f7b0`), the walk staying on
/// the node, which now holds the next entry.
pub fn update_barks(e: &mut Engine) {
    let now = e.call(TICK_COUNT, &[]).u32();
    let mut node = BARK_LIST;
    while node != 0 {
        let entry = e.mem.u32(node);
        let mut remove = false;
        if entry != 0 && e.mem.u32(entry) != 0 && e.mem.u32(entry.wrapping_add(8)) <= now {
            let speaker = e.mem.u32(entry);
            if e.call(BARK_CONDITION, &args![entry]).bool()
                && e.call(SPEAKER_FLAG, &args![speaker]).bool()
            {
                let speaker = e.mem.u32(entry);
                let kind = e.mem.u32(entry.wrapping_add(4));
                e.call(BARK_RENEW, &args![entry, speaker, kind]);
                e.call(BARK_SAY, &args![entry]);
            } else if e.mem.u32(entry.wrapping_add(0xc)) <= now {
                remove = true;
            } else {
                let speaker = e.mem.u32(entry);
                remove = !e.call(SPEAKER_FLAG, &args![speaker]).bool();
            }
        }
        if remove {
            e.call(FREE, &args![entry]);
            e.call(LIST_REMOVE_HEAD, &args![node]);
        } else {
            node = e.mem.u32(node.wrapping_add(4));
        }
    }
}
