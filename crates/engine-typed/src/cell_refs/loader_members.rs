//! The model loader's small members (`00448bf0` to `004491c0`, and `00449a20`): the add-on node's
//! flag, the drain of the loader's queue of finished tasks (`00448c10`), the IO manager's mode test,
//! `BSPrecisionTimer` (Xbox PDB) and its two members the loader's walk uses, the texture map's
//! forwarders at +0x20, the clone thread's call, a file kind's index, the IO task base's
//! constructor and destructors, and its state word (+0xc) with the compare-and-swap that changes it.
//!
//! **Native.** The exe's order of reads, stores and calls stays. The drain reads the loader's queue
//! word (+0x1c) again before each pop, as the exe does at `00448c50` and `00448c83`. Called with
//! `typed_call!`: the queue's pop, the compare-and-swap and its interlocked exchange, the task
//! pointer's read and release, the live task counter's increment and decrement, `_ftol2`'s x87 body
//! and `operator delete`. Called by address: the functions with no native body yet (the task
//! pointer's constructor `00528cb0`, `GetTimer` `00aa4d80`, the clone thread's `00442630`). Virtual
//! calls stay virtual. The drain's time and the task counter's watch (`NV_QUEUE_CHECK`) are nv-rs's
//! own diagnostics, kept where the translation has them.
//!
//! **Which thread.** Main walks and drains the loader's queues; the loader's threads make, run and
//! finish the tasks. One float step: the timer's reset multiplies the seconds by the timer scale
//! (`FMUL dword` at `00448e47`) and hands the product to `_ftol2` on the x87 stack, so the product
//! rounds to the running thread's precision (24 bits on main) and nowhere else.

use super::{extra_list, queue, FAMILY};
use crate::{crt, dispatch, lockfree};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_mul;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0044_8bf0, addon_flag_0(u32) -> bool),
        entry!(0x0044_8c10, drain_finished(u32) -> bool),
        entry!(0x0044_8de0, not_in_play(u32) -> bool),
        entry!(0x0044_8e00, timer_new(u32) -> u32),
        entry!(0x0044_8e30, timer_reset(u32, f32)),
        entry!(0x0044_8e70, timer_expired(u32) -> bool),
        entry!(0x0044_8ed0, texture_map_add(u32, u32, u32) -> u8),
        entry!(0x0044_8f50, texture_map_remove(u32, u32)),
        entry!(0x0044_8f80, texture_map_find(u32, u32) -> u32),
        entry!(0x0044_9030, clone_thread_call(u32)),
        entry!(0x0044_9050, kind_index(u32) -> u32),
        entry!(0x0044_9090, task_new(u32) -> u32),
        entry!(0x0044_90e0, task_drop(u32)),
        entry!(0x0044_9110, task_state_at_least_4(u32) -> bool),
        entry!(0x0044_9130, task_state_is_6(u32) -> bool),
        entry!(0x0044_9150, task_set_state_5(u32)),
        entry!(0x0044_9170, task_set_state_6(u32)),
        entry!(0x0044_9190, task_change_state(u32, u32, u32) -> bool),
        entry!(0x0044_9a20, task_delete(u32, u32) -> u32),
    ]
}

/// The add-on node's flags byte.
const ADDON_FLAGS: u32 = 0x5a;
/// The loader's queue of finished tasks.
const LOADER_QUEUE: u32 = 0x1c;
/// A task's slot run on main once it is finished.
const TASK_FINISH_SLOT: u32 = 0x14;
/// The task pointer's constructor from an object (`thiscall(holder, object)`).
const TASK_POINTER_CONSTRUCT: u32 = 0x0052_8cb0;
/// The IO manager's mode word, and the mode of play.
const MANAGER_MODE: u32 = 0x68;
const MODE_PLAY: u32 = 6;
/// The timer's words: its start (+0) and its limit (+8), each 64 bits, in the timer's ticks.
const TIMER_START: u32 = 0;
const TIMER_LIMIT: u32 = 8;
const TIMER_WORDS: [u32; 4] = [0, 4, 8, 0xc];
/// `BSPrecisionTimer::GetTimer` (Xbox PDB, `EDX:EAX`) and the ticks a unit of the limit is.
const GET_TIMER: u32 = 0x00aa_4d80;
const TIMER_SCALE: u32 = 0x011a_c39c;
/// The loader's texture map and its slots: the find (8), the add (0x10) and the removal (0x14).
const TEXTURE_MAP: u32 = 0x20;
const MAP_FIND_SLOT: u32 = 8;
const MAP_ADD_SLOT: u32 = 0x10;
const MAP_REMOVE_SLOT: u32 = 0x14;
/// The clone thread's object and the call made on it.
const CLONE_THREAD: u32 = 0x28;
const CLONE_THREAD_CALL: u32 = 0x0044_2630;
/// The IO task base's vtable, its cleared words and the count of live tasks.
const TASK_VTABLE: u32 = 0x0101_7138;
const TASK_CLEARED: [u32; 4] = [8, 0xc, 0x10, 0x14];
const LIVE_TASKS: u32 = 0x011c_3b38;
/// The task's state word, and the states these members test and set.
const TASK_STATE: u32 = 0xc;
const STATE_DONE: u32 = 5;
const STATE_CANCELLED: u32 = 6;
const STATE_STARTED: i32 = 4;

/// A 64-bit word of the timer.
fn timer_word(e: &Engine, at: u32) -> u64 {
    u64::from(e.mem.u32(at)) | u64::from(e.mem.u32(at.wrapping_add(4))) << 32
}

/// Stores a 64-bit word of the timer.
fn set_timer_word(e: &mut Engine, at: u32, value: u64) {
    e.mem.set_u32(at, value as u32);
    e.mem.set_u32(at.wrapping_add(4), (value >> 32) as u32);
}

// Typed from 00448bf0
/// Whether bit 0 of the add-on node's flags is set (`thiscall`, `AL`).
pub fn addon_flag_0(e: &mut Engine, this: u32) -> bool {
    e.mem.u8(this.wrapping_add(ADDON_FLAGS)) & 1 != 0
}

// Typed from 00448c10
/// The model loader's drain of its finished tasks (`thiscall`, `AL` 1): a task pointer on the
/// stack, then while the queue's pop (`00449280`) leaves a task in it, the task's slot 0x14. The
/// pointer is released at the end.
pub fn drain_finished(e: &mut Engine, this: u32) -> bool {
    let _timed = engine_core::hitch::Timed::main(engine_core::hitch::Count::LoaderDrainNs);
    e.with_stack(4, |e, slot| {
        e.call(TASK_POINTER_CONSTRUCT, &args![slot, 0u32]);
        pop_finished(e, this, slot);
        while typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot)) != 0 {
            let task = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
            e.vcall(task, TASK_FINISH_SLOT, &args![]);
            pop_finished(e, this, slot);
        }
        typed_call!(
            FAMILY,
            0x0044_cbf0,
            queue::task_pointer_release(e, slot.addr())
        );
    });
    true
}

/// The pop of the loader's queue into the task pointer at `slot`.
fn pop_finished(e: &mut Engine, this: u32, slot: Ptr) {
    let queue = e.mem.u32(this.wrapping_add(LOADER_QUEUE));
    typed_call!(
        lockfree::FAMILY,
        0x0044_9280,
        lockfree::queue::pop(e, Ptr::new(queue), slot.addr())
    );
}

// Typed from 00448de0
/// Whether the IO manager is outside play: its mode word is not 6 (`thiscall`, `AL`).
pub fn not_in_play(e: &mut Engine, this: u32) -> bool {
    e.mem.u32(this.wrapping_add(MANAGER_MODE)) != MODE_PLAY
}

// Typed from 00448e00
/// `BSPrecisionTimer`'s constructor (`thiscall`): its four words cleared; `this`.
pub fn timer_new(e: &mut Engine, this: u32) -> u32 {
    for offset in TIMER_WORDS {
        e.mem.set_u32(this.wrapping_add(offset), 0);
    }
    this
}

// Typed from 00448e30
/// `BSPrecisionTimer::Reset` (Xbox PDB; `thiscall`, `RET 4`): the start is now (`GetTimer`), the
/// limit `seconds` times the timer scale, the product truncated to 64 bits by `_ftol2`.
pub fn timer_reset(e: &mut Engine, this: u32, seconds: f32) {
    let now = e.call(GET_TIMER, &args![]).u64();
    set_timer_word(e, this.wrapping_add(TIMER_START), now);
    let scale = e.mem.u32(TIMER_SCALE);
    let product = x87_mul(f64::from(seconds), f64::from(f32::from_bits(scale)));
    let ticks = typed_call!(crt::FAMILY, 0x00ec_62f6, crt::math::ftol2_x87(e, product));
    set_timer_word(e, this.wrapping_add(TIMER_LIMIT), ticks);
}

// Typed from 00448e70
/// Whether the timer has run out (`thiscall`, `AL`): now (`GetTimer`) less the start above the
/// limit, both signed 64-bit words (`00448e98`: the high words signed, then the low ones unsigned).
pub fn timer_expired(e: &mut Engine, this: u32) -> bool {
    let now = e.call(GET_TIMER, &args![]).u64();
    let elapsed = now.wrapping_sub(timer_word(e, this.wrapping_add(TIMER_START)));
    let limit = timer_word(e, this.wrapping_add(TIMER_LIMIT));
    (elapsed as i64) > (limit as i64)
}

// Typed from 00448ed0
/// The texture map's add (`thiscall(name, texture)`, `RET 8`, `AL`): a task pointer on the stack
/// made from `texture`, the map's slot 0x10 with `(name, the pointer, 0)`, the pointer released.
pub fn texture_map_add(e: &mut Engine, this: u32, name: u32, texture: u32) -> u8 {
    e.with_stack(4, |e, pointer| {
        e.call(TASK_POINTER_CONSTRUCT, &args![pointer, texture]);
        let map = e.mem.u32(this.wrapping_add(TEXTURE_MAP));
        let added = e
            .vcall(map, MAP_ADD_SLOT, &args![name, pointer, 0u32])
            .u8();
        typed_call!(
            FAMILY,
            0x0044_cbf0,
            queue::task_pointer_release(e, pointer.addr())
        );
        added
    })
}

// Typed from 00448f50
/// The texture map's removal of `name` (`thiscall`, `RET 4`): the map's slot 0x14.
pub fn texture_map_remove(e: &mut Engine, this: u32, name: u32) {
    let map = e.mem.u32(this.wrapping_add(TEXTURE_MAP));
    e.vcall(map, MAP_REMOVE_SLOT, &args![name]);
}

// Typed from 00448f80
/// The texture the map holds for `name`, or 0 (`thiscall`, `RET 4`): an empty task pointer on the
/// stack, the map's slot 8 with `(name, the pointer)`; on its `AL` the pointer's object. The
/// pointer is released either way.
pub fn texture_map_find(e: &mut Engine, this: u32, name: u32) -> u32 {
    e.with_stack(4, |e, pointer| {
        e.call(TASK_POINTER_CONSTRUCT, &args![pointer, 0u32]);
        let map = e.mem.u32(this.wrapping_add(TEXTURE_MAP));
        let found = e.vcall(map, MAP_FIND_SLOT, &args![name, pointer]).u8() != 0;
        let texture = if found {
            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer))
        } else {
            0
        };
        typed_call!(
            FAMILY,
            0x0044_cbf0,
            queue::task_pointer_release(e, pointer.addr())
        );
        texture
    })
}

// Typed from 00449030
/// `00442630` on the clone thread's object (`thiscall`).
pub fn clone_thread_call(e: &mut Engine, this: u32) {
    let thread = e.mem.u32(this.wrapping_add(CLONE_THREAD));
    e.call(CLONE_THREAD_CALL, &args![thread]);
}

// Typed from 00449050
/// A file kind's index (`cdecl`): 0 is 1, 1 is 0, 2 is 3, any other 8.
pub fn kind_index(_e: &mut Engine, kind: u32) -> u32 {
    match kind {
        0 => 1,
        1 => 0,
        2 => 3,
        _ => 8,
    }
}

// Typed from 00449090
/// The IO task base's constructor (`thiscall`): its vtable, the words at +8 to +0x14 cleared, one
/// more live task (`0040b460` on `011c3b38`); `this`.
pub fn task_new(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, TASK_VTABLE);
    for offset in TASK_CLEARED {
        e.mem.set_u32(this.wrapping_add(offset), 0);
    }
    typed_call!(
        dispatch::FAMILY,
        0x0040_b460,
        dispatch::refs::increment(e, Ptr::new(LIVE_TASKS))
    );
    if engine_core::queue_check::enabled() {
        engine_core::queue_check::created(e, this);
    }
    this
}

// Typed from 004490e0
/// The IO task base's destructor (`thiscall`): its vtable, one live task fewer (`004019a0`).
pub fn task_drop(e: &mut Engine, this: u32) {
    if engine_core::queue_check::enabled() {
        engine_core::queue_check::destroyed(e, this);
    }
    e.mem.set_u32(this, TASK_VTABLE);
    typed_call!(
        dispatch::FAMILY,
        0x0040_19a0,
        dispatch::refs::decrement(e, Ptr::new(LIVE_TASKS))
    );
}

// Typed from 00449110
/// Whether the task's state is 4 or more, signed (`thiscall`, `AL`).
pub fn task_state_at_least_4(e: &mut Engine, this: u32) -> bool {
    e.mem.u32(this.wrapping_add(TASK_STATE)) as i32 >= STATE_STARTED
}

// Typed from 00449130
/// Whether the task's state is 6, cancelled (`thiscall`, `AL`).
pub fn task_state_is_6(e: &mut Engine, this: u32) -> bool {
    e.mem.u32(this.wrapping_add(TASK_STATE)) == STATE_CANCELLED
}

// Typed from 00449150
/// The task's state set to 5, done (`thiscall`).
pub fn task_set_state_5(e: &mut Engine, this: u32) {
    e.mem.set_u32(this.wrapping_add(TASK_STATE), STATE_DONE);
}

// Typed from 00449170
/// The task's state set to 6, cancelled (`thiscall`).
pub fn task_set_state_6(e: &mut Engine, this: u32) {
    e.mem.set_u32(this.wrapping_add(TASK_STATE), STATE_CANCELLED);
}

// Typed from 00449190
/// The task's state changed from `expected` to `new` (`thiscall`, `RET 8`, `AL`): the
/// compare-and-swap `004491c0` on the state word.
pub fn task_change_state(e: &mut Engine, this: u32, expected: u32, new: u32) -> bool {
    typed_call!(
        lockfree::FAMILY,
        0x0044_91c0,
        lockfree::node::compare_and_swap(e, Ptr::new(this.wrapping_add(TASK_STATE)), new, expected)
    )
}

// Typed from 00449a20
/// The IO task base's scalar deleting destructor (`thiscall`, `RET 4`): [`task_drop`], then the
/// block freed when bit 0 of `flags` is set; `this`.
pub fn task_delete(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0044_90e0, task_drop(e, this));
    extra_list::free_when(e, this, flags)
}
