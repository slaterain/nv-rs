//! `fallout/ai/run_008c7790` (the Xbox PDB's source unit): the destructors of the two companion classes and of their shared base, the event table's reset, stop, signal, wait and stage word, the thread-gate test, and the three fixed step sequences that drive the worker threads (with the JIP H12 seam of the animated lights step). Runs on main and on the AI threads like the rest of the family; the sequences pass floats along (a zero, and the one `00453850` reads) and compute none.

use super::FAMILY;
use engine_core::extend::jip_patches;
use engine_core::{args, typed_call, Engine};

/// The global that holds the object `0044edb0` is called on (its `+0x10` is the current
/// procedure index).
const PROCESS_REFERENCE: u32 = 0x011d_ea0c;

/// `004537b0`: a global pointer.
const CURRENT_OBJECT: u32 = 0x0045_37b0;
/// `00713d80`: the address of a static table.
const TABLE: u32 = 0x0071_3d80;

/// Import slot of `ResetEvent` (named by Ghidra): handle.
const RESET_EVENT: u32 = 0x00fd_f1cc;
/// Import slot of `SetEvent` (named by Ghidra): handle.
const SET_EVENT: u32 = 0x00fd_f0d0;
/// Import slot of `WaitForSingleObject` (named by Ghidra): handle, timeout.
const WAIT_FOR_SINGLE_OBJECT: u32 = 0x00fd_f1c8;
/// `operator delete` (`00401030`).
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `0055a2d0` (a thiscall method): its body closes the handle at `+4` of the member it is called on.
const CLOSE_HANDLE_MEMBER: u32 = 0x0055_a2d0;
/// `0052d240` (a thiscall method): destroys a member (its body calls `00483710`).
const DESTROY_MEMBER: u32 = 0x0052_d240;
/// `00aa63c0` (a thiscall method): the destructor of the object's base part.
const DESTROY_BASE: u32 = 0x00aa_63c0;
/// `008c7490` (a method on a slot's worker): its body calls the wait wrapper `004424e0`.
const WORKER_WAIT: u32 = 0x008c_7490;
/// `008c9fb0` (a method on a slot's worker): its body calls the semaphore release wrapper.
const WORKER_RELEASE: u32 = 0x008c_9fb0;
/// The byte `00713d90` returns (set by `008c78c0`, cleared by `008c7990`).
const WORKERS_RUNNING: u32 = 0x011d_fa19;
/// The byte `008c7bc0` returns and `008c80e0` sets.
const SECOND_FLAG_BYTE: u32 = 0x011d_fa18;
/// The object `004424e0` (wait) and `00442550` (release) are called on.
const SEMAPHORE_OBJECT: u32 = 0x011d_fafc;
/// `004424e0` (a fastcall): waits on the handle at `+4` of the object.
const SEMAPHORE_WAIT: u32 = 0x0044_24e0;
/// `00442550` (a fastcall): releases the semaphore whose handle is at `+4` of the object.
const SEMAPHORE_RELEASE: u32 = 0x0044_2550;
/// `__ehvec_dtor` (`00ec5fce`, `RET 0x10`): array, element size, count, destructor.
const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;
/// The destructor of one 12-byte member (`008c7270`).
const MEMBER_DESTRUCTOR: u32 = 0x008c_7270;

// The callees of the stage sequences.
/// `0086fd70`, called on the word the global `PROCESS_REFERENCE` holds.
const STEP_PROCESS_REFERENCE: u32 = 0x0086_fd70;
/// `0087a6b0`, called on `CURRENT_OBJECT`'s result.
const STEP_OBJECT_A6B0: u32 = 0x0087_a6b0;
/// `0087a6d0`, called on `CURRENT_OBJECT`'s result.
const STEP_OBJECT_A6D0: u32 = 0x0087_a6d0;
/// `005c42d0`: returns the global byte `011dea2d`.
const READ_2D_BYTE: u32 = 0x005c_42d0;
/// `00991500(this, byte)`, called on the word at `OBJECT_A`.
const STEP_A_WITH_BYTE: u32 = 0x0099_1500;
/// `00991dc0`, called on the word at `OBJECT_A`.
const STEP_A: u32 = 0x0099_1dc0;
/// The global word `011f1958`.
const OBJECT_A: u32 = 0x011f_1958;
/// `0040fbf0(this, 0)`, called on the object at `OBJECT_B`.
const STEP_B_BEGIN: u32 = 0x0040_fbf0;
/// `0040fba0`, called on the object at `OBJECT_B`.
const STEP_B_END: u32 = 0x0040_fba0;
/// The object at `011f11a0`.
const OBJECT_B: u32 = 0x011f_11a0;
/// The object at `011e0e80`, the one the `ProcessLists` and `0096..` steps are called on.
const OBJECT_C: u32 = 0x011e_0e80;
const STEP_C_CCA0: u32 = 0x0096_cca0;
const STEP_C_CDA0: u32 = 0x0096_cda0;
const STEP_9784C0: u32 = 0x0097_84c0;
/// `0096bcd0(this, 0.0f, 0)`.
const STEP_BCD0: u32 = 0x0096_bcd0;
const STEP_C330: u32 = 0x0096_c330;
/// `0096db30(this, 0.0f, 0, 0)`.
const STEP_DB30: u32 = 0x0096_db30;
/// `ProcessLists::PrintLists` (`008d0600`): `(this, 0.0f, 0)`; its PC body is empty.
const PRINT_LISTS: u32 = 0x008d_0600;
const STEP_C7C0: u32 = 0x0096_c7c0;
const STEP_CB50: u32 = 0x0096_cb50;
/// `0096d520` takes no arguments (it reads a global).
const STEP_D520: u32 = 0x0096_d520;
/// `00455640`, called on the word at `OBJECT_D`.
const STEP_ANIMATED_LIGHTS: u32 = 0x0045_5640;
/// `00453550(this, float)`, called on the word at `OBJECT_D`.
const STEP_SET_FLOAT: u32 = 0x0045_3550;
/// The global word `011dea10`.
const OBJECT_D: u32 = 0x011d_ea10;
/// `00453850`: returns the global float at `011dea30` in `ST0`.
const STEP_GET_FLOAT: u32 = 0x0045_3850;
/// `004772f0`: no arguments.
const STEP_4772F0: u32 = 0x0047_72f0;
/// `005ae270`: no arguments (clears three words of the thread block).
const STEP_AE270: u32 = 0x005a_e270;
/// `005a9d60`: no arguments (writes three words of the thread block).
const STEP_A9D60: u32 = 0x005a_9d60;
/// `00408d60`, called on the object at `OBJECT_E`: the address of a byte (`+4` of the object, a
/// static zero byte when it is null).
const STEP_BYTE_LOCATION: u32 = 0x0040_8d60;
/// The object at `011d73e4`.
const OBJECT_E: u32 = 0x011d_73e4;
/// `006c0720` (no arguments) returns an object that `006c3640` is called on.
const STEP_MAKE_OBJECT: u32 = 0x006c_0720;
/// `006c3640`, called on `006c0720`'s result.
const STEP_USE_OBJECT: u32 = 0x006c_3640;

/// `base + index * 4 + offset` with `index` read as a signed word, as the code indexes.
fn indexed(base: u32, index: i32, offset: u32) -> u32 {
    base.wrapping_add((index as u32).wrapping_mul(4))
        .wrapping_add(offset)
}

/// The object `00713d80` returns.
fn table(e: &mut Engine) -> u32 {
    e.call(TABLE, &args![]).u32()
}

/// `008c79e0(table, slot, stage)`.
fn signal(e: &mut Engine, slot: i32, stage: i32) {
    let this = table(e);
    e.call(0x008c_79e0, &args![this, slot as u32, stage as u32]);
}

/// `008c7a70(table, slot, stage)`.
fn wait(e: &mut Engine, slot: i32, stage: i32) {
    let this = table(e);
    e.call(0x008c_7a70, &args![this, slot as u32, stage as u32]);
}

/// `008c7d80(table, slot, stage)`.
fn set_stage(e: &mut Engine, slot: i32, stage: i32) {
    let this = table(e);
    e.call(0x008c_7d80, &args![this, slot as u32, stage as u32]);
}

/// `00408d60` on its object, then `006c0720` / `006c3640` when the byte it locates is non-zero.
fn optional_step(e: &mut Engine) {
    let byte = e.call(STEP_BYTE_LOCATION, &args![OBJECT_E]).u32();
    if e.mem.u8(byte) != 0 {
        let object = e.call(STEP_MAKE_OBJECT, &args![]).u32();
        e.call(STEP_USE_OBJECT, &args![object]);
    }
}

/// `0086fd70` on the word the process reference global holds.
fn step_process_reference(e: &mut Engine) {
    let reference = e.mem.u32(PROCESS_REFERENCE);
    e.call(STEP_PROCESS_REFERENCE, &args![reference]);
}

/// `step` (`0087a6b0` or `0087a6d0`) on the current object.
fn step_current_object(e: &mut Engine, step: u32) {
    let object = e.call(CURRENT_OBJECT, &args![]).u32();
    e.call(step, &args![object]);
}

/// `00453850` (a float in `ST0`) passed to `00453550` on `OBJECT_D`'s word.
fn step_float(e: &mut Engine) {
    let value = e.call(STEP_GET_FLOAT, &args![]).f32();
    let object = e.mem.u32(OBJECT_D);
    e.call(STEP_SET_FLOAT, &args![object, value]);
}

// Typed from 008c7790
/// Scalar deleting destructor of the object: [`destroy`], then `operator delete` when bit 0 of
/// `flags` is set. Returns `this`.
pub fn delete_this(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x008c_77c0, destroy(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 008c77c0
/// Destructor body: closes the member at +0x3c, then the one at +0x30, then destroys the base
/// part (`00aa63c0`).
pub fn destroy(e: &mut Engine, this: u32) {
    e.call(CLOSE_HANDLE_MEMBER, &args![this.wrapping_add(0x3c)]);
    e.call(CLOSE_HANDLE_MEMBER, &args![this.wrapping_add(0x30)]);
    e.call(DESTROY_BASE, &args![this]);
}

// Typed from 008c7830
/// Scalar deleting destructor of the second class: [`destroy_second`], then `operator delete`
/// when bit 0 of `flags` is set. Returns `this`.
pub fn delete_second(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x008c_7860, destroy_second(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 008c7860
/// Destructor body: destroys the member at +0x50 (`0052d240`), then runs [`destroy`].
pub fn destroy_second(e: &mut Engine, this: u32) {
    e.call(DESTROY_MEMBER, &args![this.wrapping_add(0x50)]);
    typed_call!(FAMILY, 0x008c_77c0, destroy(e, this));
}

// Typed from 008c78c0
/// Resets every event (12 at +0x3c, 8 at +0x6c), zeroes both slots' stage words (+0x0c), sets
/// the running byte and calls `008c9fb0` on every slot that has a worker (+0, +4).
pub fn reset(e: &mut Engine, this: u32) {
    for i in 0..0xc {
        let handle = e.mem.u32(this + 0x3c + i * 4);
        e.call(RESET_EVENT, &args![handle]);
    }
    for i in 0..8 {
        let handle = e.mem.u32(this + 0x6c + i * 4);
        e.call(RESET_EVENT, &args![handle]);
    }
    for i in 0..2 {
        e.mem.set_u32(this + 0x0c + i * 4, 0);
    }
    e.set_global::<u8>(WORKERS_RUNNING, 1);
    for i in 0..2 {
        let worker = e.mem.u32(this + i * 4);
        if worker != 0 {
            e.call(WORKER_RELEASE, &args![worker]);
        }
    }
}

// Typed from 008c7990
/// Calls `008c7490` on every slot that has a worker, then clears the running byte.
pub fn stop(e: &mut Engine, this: u32) {
    for i in 0..2 {
        let worker = e.mem.u32(this + i * 4);
        if worker != 0 {
            e.call(WORKER_WAIT, &args![worker]);
        }
    }
    e.set_global::<u8>(WORKERS_RUNNING, 0);
}

// Typed from 008c79e0
/// When `slot` is below 2 (signed) and the slot has a worker: sets the event of `stage` in the
/// slot's event array (+0x8c) and records `stage` as the slot's current stage (+0x0c).
pub fn signal_stage(e: &mut Engine, this: u32, slot: i32, stage: i32) {
    if slot < 2 && e.mem.u32(indexed(this, slot, 0)) != 0 {
        let events = e.mem.u32(indexed(this, slot, 0x8c));
        let handle = e.mem.u32(indexed(events, stage, 0));
        e.call(SET_EVENT, &args![handle]);
        e.mem.set_i32(indexed(this, slot, 0x0c), stage);
    }
}

// Typed from 008c7a70
/// Waits without timeout on the event of `stage` in `slot`'s event array.
pub fn wait_stage(e: &mut Engine, this: u32, slot: i32, stage: i32) {
    let events = e.mem.u32(indexed(this, slot, 0x8c));
    let handle = e.mem.u32(indexed(events, stage, 0));
    e.call(WAIT_FOR_SINGLE_OBJECT, &args![handle, 0xffff_ffffu32]);
}

// Typed from 008c7d80
/// Records `stage` as the slot's current stage (+0x0c), without any check.
pub fn set_stage_word(e: &mut Engine, this: u32, slot: i32, stage: i32) {
    e.mem.set_i32(indexed(this, slot, 0x0c), stage);
}

/// The step `00455640` on the word at `OBJECT_D`, at `site`. JIP's H12 (its own; group GL's row
/// and handler, `UpdateAnimatedLightsHook`) replaces the call: the seam is asked with [the word]
/// and any answer skips it. One load while JIP is not installed.
fn animated_lights(e: &mut Engine, site: u32) {
    let object = e.mem.u32(OBJECT_D);
    let jip = if e.jip_patches() & jip_patches::INSTALLED != 0 {
        e.site(site, &[object])
    } else {
        None
    };
    if jip.is_none() {
        e.call(STEP_ANIMATED_LIGHTS, &args![object]);
    }
}

// Typed from 008c7bd0
/// One fixed sequence of steps: signals slots and stages of the table between calls into the
/// game's subsystems, then records stages 6, 0xb and 7 and runs the semaphore wait.
pub fn sequence_1(e: &mut Engine) {
    signal(e, 0, 0);
    step_process_reference(e);
    signal(e, 0, 1);
    step_current_object(e, STEP_OBJECT_A6B0);
    let byte = e.call(READ_2D_BYTE, &args![]).u8();
    let object = e.mem.u32(OBJECT_A);
    e.call(STEP_A_WITH_BYTE, &args![object, byte as u32]);
    e.call(STEP_B_BEGIN, &args![OBJECT_B, 0u32]);
    e.call(STEP_C_CCA0, &args![OBJECT_C]);
    e.call(STEP_C_CDA0, &args![OBJECT_C]);
    e.call(STEP_B_END, &args![OBJECT_B]);
    animated_lights(e, 0x008c_7c4e);
    e.call(STEP_B_BEGIN, &args![OBJECT_B, 0u32]);
    e.call(STEP_9784C0, &args![OBJECT_C]);
    e.call(STEP_B_END, &args![OBJECT_B]);
    let object = e.mem.u32(OBJECT_A);
    e.call(STEP_A, &args![object]);
    e.call(STEP_B_BEGIN, &args![OBJECT_B, 0u32]);
    e.call(STEP_BCD0, &args![OBJECT_C, 0.0f32, 0u32]);
    e.call(STEP_D520, &args![]);
    e.call(STEP_C330, &args![OBJECT_C]);
    e.call(STEP_DB30, &args![OBJECT_C, 0.0f32, 0u32, 0u32]);
    e.call(PRINT_LISTS, &args![OBJECT_C, 0.0f32, 0u32]);
    e.call(STEP_C7C0, &args![OBJECT_C]);
    e.call(STEP_CB50, &args![OBJECT_C]);
    e.call(STEP_4772F0, &args![]);
    e.call(STEP_B_END, &args![OBJECT_B]);
    step_float(e);
    set_stage(e, 1, 6);
    typed_call!(FAMILY, 0x008c_80d0, wait_semaphore(e));
    optional_step(e);
    step_current_object(e, STEP_OBJECT_A6D0);
    e.call(STEP_AE270, &args![]);
    e.call(STEP_A9D60, &args![]);
    set_stage(e, 0, 0xb);
    set_stage(e, 1, 7);
}

// Typed from 008c7da0
/// The first companion sequence: the same steps as [`sequence_1`] in another order, signalling
/// slot 0 after each stage and waiting on slot 1's events (stages 1, 3 and 7) instead of
/// recording them.
pub fn sequence_2(e: &mut Engine) {
    signal(e, 0, 0);
    step_process_reference(e);
    signal(e, 0, 1);
    step_current_object(e, STEP_OBJECT_A6B0);
    let byte = e.call(READ_2D_BYTE, &args![]).u8();
    let object = e.mem.u32(OBJECT_A);
    e.call(STEP_A_WITH_BYTE, &args![object, byte as u32]);
    e.call(STEP_C_CCA0, &args![OBJECT_C]);
    e.call(STEP_C_CDA0, &args![OBJECT_C]);
    signal(e, 0, 2);
    animated_lights(e, 0x008c_7e18);
    signal(e, 0, 3);
    let object = e.mem.u32(OBJECT_A);
    e.call(STEP_A, &args![object]);
    signal(e, 0, 4);
    e.call(STEP_9784C0, &args![OBJECT_C]);
    signal(e, 0, 5);
    e.call(STEP_BCD0, &args![OBJECT_C, 0.0f32, 0u32]);
    signal(e, 0, 6);
    e.call(STEP_D520, &args![]);
    signal(e, 0, 0xa);
    wait(e, 1, 1);
    wait(e, 1, 3);
    e.call(STEP_C7C0, &args![OBJECT_C]);
    signal(e, 0, 7);
    step_current_object(e, STEP_OBJECT_A6D0);
    signal(e, 0, 8);
    wait(e, 1, 7);
    typed_call!(FAMILY, 0x008c_80d0, wait_semaphore(e));
    signal(e, 0, 9);
    optional_step(e);
    e.call(STEP_AE270, &args![]);
    e.call(STEP_A9D60, &args![]);
    signal(e, 0, 0xb);
}

// Typed from 008c7f50
/// The second companion sequence: signals slot 1 and waits on slot 0's events between steps.
pub fn sequence_3(e: &mut Engine) {
    signal(e, 1, 0);
    wait(e, 0, 1);
    step_current_object(e, STEP_OBJECT_A6B0);
    e.call(STEP_C330, &args![OBJECT_C]);
    signal(e, 1, 1);
    signal(e, 1, 2);
    wait(e, 0, 2);
    e.call(STEP_DB30, &args![OBJECT_C, 0.0f32, 0u32, 0u32]);
    signal(e, 1, 3);
    e.call(PRINT_LISTS, &args![OBJECT_C, 0.0f32, 0u32]);
    e.call(STEP_CB50, &args![OBJECT_C]);
    signal(e, 1, 4);
    e.call(STEP_4772F0, &args![]);
    signal(e, 1, 5);
    wait(e, 0, 4);
    step_float(e);
    signal(e, 1, 6);
    step_current_object(e, STEP_OBJECT_A6D0);
    wait(e, 0, 8);
    signal(e, 1, 7);
    e.call(STEP_AE270, &args![]);
    e.call(STEP_A9D60, &args![]);
    wait(e, 0, 9);
    wait(e, 0, 0xb);
}

// Typed from 008c80b0
/// Waits on the semaphore object (`004424e0`).
pub fn semaphore_wait(e: &mut Engine) {
    e.call(SEMAPHORE_WAIT, &args![SEMAPHORE_OBJECT]);
}

// Typed from 008c80c0
/// Releases the semaphore object (`00442550`).
pub fn semaphore_release(e: &mut Engine) {
    e.call(SEMAPHORE_RELEASE, &args![SEMAPHORE_OBJECT]);
}

// Typed from 008c80d0
/// Calls `008c80b0` (the semaphore wait).
pub fn wait_semaphore(e: &mut Engine) {
    e.call(0x008c_80b0, &args![]);
}

// Typed from 008c80e0
/// Stores the second flag byte (`011dfa18`); when it was set and `value` is zero, the byte is
/// cleared first and the semaphore released (`008c80c0`).
pub fn set_second_flag(e: &mut Engine, value: u8) {
    if e.global::<u8>(SECOND_FLAG_BYTE) != 0 && value == 0 {
        e.set_global::<u8>(SECOND_FLAG_BYTE, value);
        e.call(0x008c_80c0, &args![]);
    }
    e.set_global::<u8>(SECOND_FLAG_BYTE, value);
}

// Typed from 008c8110
/// Destroys the three 12-byte members at +0x18 with `008c7270` (`__ehvec_dtor`).
pub fn destroy_members(e: &mut Engine, this: u32) {
    e.call(
        VECTOR_DESTRUCT,
        &args![this.wrapping_add(0x18), 0xcu32, 3u32, MEMBER_DESTRUCTOR],
    );
}
