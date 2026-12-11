//! The frame's set-up on the shader side: the rendering system's accumulation tasks and its two task
//! threads' stages (`MTRenderingSystem`, engine map), the shader manager's accumulator and field of
//! view, and the accumulator's lists the set-up and the culling walk fill and empty: the item list the
//! generic register function appends a geometry to, the batch renderers' passes, the room map, the
//! reference volumes' occlusion results.
//!
//! The threads' semaphores and waits are the Windows imports, by address. Floats only in
//! [`fov_ratio`], written over [`Real`]: the exe's operations in its order at the running thread's
//! precision.

use super::FAMILY;
use crate::culling::{self, compound_arrays};
use crate::draw_f;
use crate::native::{to_float, Real};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The byte that turns the rendering task threads on (`011f94b4`).
const THREADS_ENABLED: u32 = 0x011f_94b4;
/// Imports: `CreateSemaphoreA`, `CloseHandle`, `ReleaseSemaphore`, `InterlockedIncrement`,
/// `InterlockedDecrement`, `WaitForSingleObject`, `EnterCriticalSection`, `LeaveCriticalSection`.
const CREATE_SEMAPHORE: u32 = 0x00fd_f0b4;
const CLOSE_HANDLE: u32 = 0x00fd_f07c;
const RELEASE_SEMAPHORE: u32 = 0x00fd_f1b4;
const INCREMENT: u32 = 0x00fd_f1c0;
const DECREMENT: u32 = 0x00fd_f1c4;
const WAIT: u32 = 0x00fd_f1c8;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
/// The memory manager and its allocation (the heap replacer's: by address).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_FREE: u32 = 0x00aa_4060;
/// Accumulating at once without the threads: the `NiCullingProcess` constructor (`thiscall(process,
/// word)`), `BSCullingProcess`'s vtable, `BSShaderUtil::AccumulateScene` (by address; no extender
/// hooks it, JIP LN's commands only call it) and `AccumulateSceneList` (`cdecl(camera, scene or
/// list, process)`), the process's destructor.
const CULLING_PROCESS_NEW: u32 = 0x00a6_9400;
const BS_CULLING_PROCESS_VTABLE: u32 = 0x0101_e2ec;
const ACCUMULATE_SCENE: u32 = 0x00b6_bee0;
const ACCUMULATE_SCENE_LIST: u32 = 0x00b6_bfc0;
const CULLING_PROCESS_DESTROY: u32 = 0x004a_0f60;
/// The shader manager's accumulator (a counted reference) and the two counters `00b540d0` lowers
/// before `00b984f0(0, 0)`.
const ACCUMULATOR: u32 = 0x011f_95ec;
const COUNTER_A: u32 = 0x011f_fa10;
const COUNTER_B: u32 = 0x011f_fa0c;
const AFTER_COUNTERS: u32 = 0x00b9_84f0;
/// `00b54000`'s constants (0.5, pi / 180 and the reference angle, `double`s), the C runtime's `sin`
/// and `cos` (`double` in and out), the float it sets.
const HALF: u32 = 0x0101_1588;
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const REFERENCE_ANGLE: u32 = 0x010a_d6d8;
const SIN: u32 = 0x00ec_a0a0;
const COS: u32 = 0x00ec_9f70;
const FOV_RATIO: u32 = 0x011a_dcc8;
/// `BSShaderAccumulator`: the item list (head +0xc, tail +0x10, count +0x14), the batch renderers
/// (+0x174) and their count (+0x18c), the room map (+0x1b4) and its critical section (+0x200), the
/// reference volumes (+0x140, a list), the last occlusion answer (+0x14c reference, +0x150 result).
const ITEMS_HEAD: u32 = 0xc;
const ITEMS_TAIL: u32 = 0x10;
const ITEMS_COUNT: u32 = 0x14;
const BATCH_RENDERERS: u32 = 0x174;
const BATCH_COUNT: u32 = 0x18c;
const ROOM_MAP: u32 = 0x1b4;
const ROOM_LOCK: u32 = 0x200;
const VOLUMES: u32 = 0x140;
const LAST_REFERENCE: u32 = 0x14c;
const LAST_RESULT: u32 = 0x150;
/// The room map's `RemoveAll` (`thiscall`).
const ROOM_MAP_REMOVE_ALL: u32 = 0x00b6_01a0;
/// A reference volume: its reference (+0x10), occlusion query (+0x14), occluded byte (+0x18),
/// waiting byte (+0x19), pixel count (+0x1c). The query's destructor and its result read
/// (`thiscall(query, out, 1)`: 0 ready, 1 not yet, other failed); the bytes that switch on the wait
/// and the "no query, not occluded" fallback.
const VOLUME_REFERENCE: u32 = 0x10;
const VOLUME_QUERY: u32 = 0x14;
const VOLUME_OCCLUDED: u32 = 0x18;
const VOLUME_WAITING: u32 = 0x19;
const VOLUME_PIXELS: u32 = 0x1c;
const QUERY_DESTROY: u32 = 0x00c4_ed40;
const QUERY_RESULT: u32 = 0x00c4_edf0;
const VOLUME_QUERY_ENABLED: u32 = 0x011f_9fc3;
const VOLUME_QUERY_FALLBACK: u32 = 0x011f_9fc4;

#[inline(always)]
fn word(e: &Engine, at: u32) -> u32 {
    e.mem.u32(at)
}

#[inline(always)]
fn threads_on(e: &Engine) -> bool {
    e.mem.u8(THREADS_ENABLED) != 0
}

/// A counted reference released: its count (+4) lowered, and at 0 its `DeleteThis` (slot 4).
fn release(e: &mut Engine, object: u32) {
    if object != 0 && e.call(DECREMENT, &args![object + 4]).u32() == 0 {
        e.vcall(object, 4, &args![]);
    }
}

/// `NiPointer` assignment into `slot`: a different object releases the old one, is stored and
/// counted.
fn assign(e: &mut Engine, slot: u32, object: u32) {
    let old = word(e, slot);
    if old == object {
        return;
    }
    release(e, old);
    e.mem.set_u32(slot, object);
    if object != 0 {
        e.call(INCREMENT, &args![object + 4]);
    }
}

// Typed from 00ba2d30
/// A slot of the vtable at `010b7f60` (`thiscall`, no stack words): when the function at +0x4c is
/// set, calls it with `this` and answers its `EAX`; otherwise answers 0, the word read.
pub fn holder_slot_call(e: &mut Engine, this: Ptr) -> u32 {
    let function = word(e, this.addr() + 0x4c);
    if function == 0 {
        return 0;
    }
    e.call(function, &args![this]).u32()
}

// Typed from 00ba2d40
/// `thiscall(holder)`: a semaphore holder's constructor: +0 cleared, +8 set to 0x14 (the maximum
/// count), and +4 the semaphore `CreateSemaphoreA(null, +0, 0x14, null)` makes. Answers `this`.
pub fn semaphore_holder_new(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, 0);
    let initial = word(e, t);
    e.mem.set_u32(t + 8, 0x14);
    let handle = e
        .call(CREATE_SEMAPHORE, &args![0u32, initial, 0x14u32, 0u32])
        .u32();
    e.mem.set_u32(t + 4, handle);
    this
}

// Typed from 00ba2d70
/// `thiscall(holder)`: the semaphore holder's destructor: `CloseHandle` on the semaphore at +4;
/// answers its `EAX`.
pub fn semaphore_holder_destroy(e: &mut Engine, this: Ptr) -> u32 {
    let handle = word(e, this.addr() + 4);
    e.call(CLOSE_HANDLE, &args![handle]).u32()
}

// Typed from 00ba2d80
/// `thiscall(system)`: when the rendering task threads are enabled (`011f94b4`), stops each of the
/// two thread objects at +0 and +4: sets its byte +0x48, releases its semaphore (+0x34) once and
/// counts it (+0x30), waits for its handle (+0x40) without a time-out and counts that down
/// (+0x3c), deletes it (vtable slot 0 with 1) and clears the slot.
pub fn stop_threads(e: &mut Engine, this: Ptr) {
    if !threads_on(e) {
        return;
    }
    for index in 0..2u32 {
        let slot = this.addr() + 4 * index;
        let thread = word(e, slot);
        if thread == 0 {
            continue;
        }
        e.mem.set_u8(thread + 0x48, 1);
        let semaphore = word(e, thread + 0x34);
        e.call(RELEASE_SEMAPHORE, &args![semaphore, 1u32, 0u32]);
        e.call(INCREMENT, &args![thread + 0x30]);
        let thread = word(e, slot);
        let handle = word(e, thread + 0x40);
        e.call(WAIT, &args![handle, 0xffff_ffffu32]);
        e.call(DECREMENT, &args![thread + 0x3c]);
        let thread = word(e, slot);
        if thread != 0 {
            e.vcall(thread, 0, &args![1u32]);
        }
        e.mem.set_u32(slot, 0);
    }
}

// Typed from 00ba2f30
/// `thiscall(system)`: with the threads on, both threads' stage counters (+0xc, +0x10) cleared, then
/// each thread object (+0, +4) that exists gets its semaphore (+0x34) released once and counted
/// (+0x30).
pub fn start_threads(e: &mut Engine, this: Ptr) {
    if !threads_on(e) {
        return;
    }
    let t = this.addr();
    e.mem.set_u32(t + 0xc, 0);
    e.mem.set_u32(t + 0x10, 0);
    for k in 0..2 {
        let thread = word(e, t + 4 * k);
        if thread != 0 {
            let semaphore = word(e, thread + 0x34);
            e.call(RELEASE_SEMAPHORE, &args![semaphore, 1u32, 0u32]);
            e.call(INCREMENT, &args![thread + 0x30]);
        }
    }
}

// Typed from 00ba2fa0
/// `thiscall(system)`: with the threads on, each thread object that exists is waited for (its handle
/// +0x40, no time-out) and counted down (+0x3c).
pub fn wait_threads(e: &mut Engine, this: Ptr) {
    if !threads_on(e) {
        return;
    }
    for k in 0..2 {
        let thread = word(e, this.addr() + 4 * k);
        if thread != 0 {
            let handle = word(e, thread + 0x40);
            e.call(WAIT, &args![handle, 0xffff_ffffu32]);
            e.call(DECREMENT, &args![thread + 0x3c]);
        }
    }
}

// Typed from 00ba3030
/// The 0x20-byte accumulation task's destructor (`thiscall`): its three counted objects released,
/// +0x14, +8 and +0 in that order.
pub fn task_destroy(e: &mut Engine, this: Ptr) {
    for at in [0x14, 0x8, 0x0] {
        let object = word(e, this.addr() + at);
        release(e, object);
    }
}

// Typed from 00ba30e0
/// The accumulation task's constructor (`thiscall`): its three object pointers (+0, +8, +0x14)
/// cleared. Answers `this`.
pub fn task_new(e: &mut Engine, this: Ptr) -> Ptr {
    for at in [0x0, 0x8, 0x14] {
        e.mem.set_u32(this.addr() + at, 0);
    }
    this
}

/// Thread `thread`'s stage semaphore holder: `this + 0x18 + 0xc * thread` (its count +0, handle +4).
fn stage_holder(this: u32, thread: i32) -> u32 {
    this.wrapping_add((thread.wrapping_mul(3).wrapping_add(6) as u32).wrapping_mul(4))
}

// Typed from 00ba30f0
/// `MTRenderingSystem::SetThreadStage` (engine map, `thiscall(system, thread, stage)`): with the
/// threads on and `thread` below 2 (signed), that thread's stage semaphore released once and counted.
/// The stage is not read.
pub fn set_thread_stage(e: &mut Engine, this: Ptr, thread: i32, _stage: u32) {
    if !threads_on(e) || thread >= 2 {
        return;
    }
    let holder = stage_holder(this.addr(), thread);
    let semaphore = word(e, holder + 4);
    e.call(RELEASE_SEMAPHORE, &args![semaphore, 1u32, 0u32]);
    e.call(INCREMENT, &args![holder]);
}

// Typed from 00ba3130
/// `thiscall(system, thread, stage)`: with the threads on, until the thread's stage counter (`this +
/// 0xc + 4 * thread`, signed) reaches `stage`, wait on its stage semaphore (no time-out), count it
/// down and the counter up.
pub fn wait_thread_stage(e: &mut Engine, this: Ptr, thread: i32, stage: i32) {
    if !threads_on(e) {
        return;
    }
    let counter = this.addr().wrapping_add((thread as u32).wrapping_mul(4)) + 0xc;
    let holder = stage_holder(this.addr(), thread);
    while e.mem.i32(counter) < stage {
        let handle = word(e, holder + 4);
        e.call(WAIT, &args![handle, 0xffff_ffffu32]);
        e.call(DECREMENT, &args![holder]);
        let value = e.mem.i32(counter);
        e.mem.set_i32(counter, value.wrapping_add(1));
    }
}

// Typed from 00ba3390
/// `MTRenderingSystem::AddAccumTask` (engine map, `thiscall(system, camera, frustum, scene, list,
/// second_list, object, value, index, last)`). With the threads on, task `index` (0x20 bytes at
/// `this + 0x3c + 0x20 * index`) takes `camera` (+0, counted), no frustum (+4), `scene` (+8,
/// counted), the two lists, `object` (+0x14, counted), `value` and `last`; with a `frustum`, a copy
/// of it (a new `BSCompoundFrustum` of 0xa4 bytes from the memory manager, its members copied)
/// becomes the task's. Without the threads it accumulates at once through a `BSCullingProcess` on the
/// stack (`value` at +0x90, `frustum` +0xc0, `object` +0xc4 counted): the scene, then each list.
#[allow(clippy::too_many_arguments)]
pub fn add_accum_task(
    e: &mut Engine,
    this: Ptr,
    camera: u32,
    frustum: u32,
    scene: u32,
    list: u32,
    second_list: u32,
    object: u32,
    value: u32,
    index: u32,
    last: u32,
) {
    if threads_on(e) {
        let task = this.addr().wrapping_add(index << 5);
        assign(e, task + 0x3c, camera);
        let frustum_slot = task + 0x40;
        e.mem.set_u32(frustum_slot, 0);
        assign(e, task + 0x44, scene);
        e.mem.set_u32(task + 0x48, list);
        e.mem.set_u32(task + 0x4c, second_list);
        assign(e, task + 0x50, object);
        e.mem.set_u32(task + 0x54, value);
        e.mem.set_u32(task + 0x58, last);
        if frustum != 0 {
            let block = e
                .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0xa4u32])
                .u32();
            let copy = if block == 0 {
                0
            } else {
                typed_call!(
                    culling::FAMILY,
                    0x00c4_7660,
                    compound_arrays::new(e, Ptr::new(block))
                )
                .addr()
            };
            e.mem.set_u32(frustum_slot, copy);
            typed_call!(
                culling::FAMILY,
                0x00c4_77f0,
                compound_arrays::copy_members(e, Ptr::new(frustum), Ptr::new(copy))
            );
        }
        return;
    }
    e.with_stack(0xc8, |e, process| {
        let p = process.addr();
        e.call(CULLING_PROCESS_NEW, &args![p, 0u32]);
        e.mem.set_u32(p, BS_CULLING_PROCESS_VTABLE);
        for at in [0x90, 0xbc, 0xc0, 0xc4] {
            e.mem.set_u32(p + at, 0);
        }
        if object != 0 {
            e.mem.set_u32(p + 0xc4, object);
            e.call(INCREMENT, &args![object + 4]);
        }
        e.mem.set_u32(p + 0xc0, frustum);
        e.mem.set_u32(p + 0x90, value);
        if scene != 0 {
            e.call(ACCUMULATE_SCENE, &args![camera, scene, p]);
        }
        for list in [list, second_list] {
            if list != 0 {
                e.call(ACCUMULATE_SCENE_LIST, &args![camera, list, p]);
            }
        }
        e.call(CULLING_PROCESS_DESTROY, &args![p]);
    });
}

// Typed from 00b54ac0
/// `BSShaderManager::SetAccumulator` (engine map, `cdecl(accumulator)`): the accumulator into the
/// counted global `011f95ec`.
pub fn set_accumulator(e: &mut Engine, accumulator: u32) {
    assign(e, ACCUMULATOR, accumulator);
}

// Typed from 00b540d0
/// `cdecl()`: the words at `011ffa10` and `011ffa0c` lowered by one, then `00b984f0(0, 0)`.
pub fn lower_counters(e: &mut Engine) {
    for at in [COUNTER_A, COUNTER_B] {
        let v = word(e, at);
        e.mem.set_u32(at, v.wrapping_sub(1));
    }
    e.call(AFTER_COUNTERS, &args![0u32, 0u32]);
}

/// A `double` result of the C runtime stored as a float (and moved quiet when `quiet`).
fn stored(value: f64, quiet: bool) -> u32 {
    let bits = to_float(value).to_bits();
    if quiet {
        x87_quiet_bits(bits)
    } else {
        bits
    }
}

/// [`fov_ratio`] at the running precision.
fn fov_ratio_body<R: Real>(e: &mut Engine, value: u32) {
    let half = e.global::<f64>(HALF);
    let degrees = e.global::<f64>(DEGREES_TO_RADIANS);
    let scaled = R::narrow(R::narrow(R::load(value).wide() * half).wide() * degrees).store();
    let angle = f64::from(f32::from_bits(scaled));
    let sine = stored(e.call(SIN, &args![angle]).f64(), true);
    let cosine = stored(e.call(COS, &args![angle]).f64(), false);
    let quotient = x87_quiet_bits((R::load(sine) / R::load(cosine)).store());
    let reference = e.global::<f64>(REFERENCE_ANGLE);
    let reference_sine = stored(e.call(SIN, &args![reference]).f64(), true);
    let reference_cosine = stored(e.call(COS, &args![reference]).f64(), false);
    let reference_quotient = R::load(reference_sine) / R::load(reference_cosine);
    let ratio = (R::load(quotient) / reference_quotient).store();
    e.mem.set_u32(FOV_RATIO, ratio);
}

// Typed from 00b54000
/// `cdecl(fov)` (the shader manager's unit): with `a = fov * 0.5 * pi / 180` stored as a float,
/// `tan(a) / tan(reference)` as `sin / cos` of each (each `sin` and `cos` stored as a float, the
/// first quotient too), into the float at `011adcc8`.
pub fn fov_ratio(e: &mut Engine, fov: f32) {
    if crate::native::float_precision() {
        fov_ratio_body::<f32>(e, fov.to_bits());
    } else {
        fov_ratio_body::<f64>(e, fov.to_bits());
    }
}

// Typed from 00b65a90
/// The render modes' generic register function (`cdecl(accumulator, geometry, state, property,
/// shader)`, the state and property not read): with a shader, `geometry` appended to the
/// accumulator's item list (a node from the list's pool: `[next, previous, geometry]`). Answers true.
pub fn append_item(
    e: &mut Engine,
    accumulator: u32,
    geometry: u32,
    _state: u32,
    _property: u32,
    shader: u32,
) -> bool {
    if shader == 0 {
        return true;
    }
    let node = typed_call!(
        draw_f::FAMILY,
        0x0043_a010,
        draw_f::helpers::allocate_node(e, Ptr::new(accumulator + ITEMS_COUNT))
    )
    .addr();
    e.mem.set_u32(node + 8, geometry);
    e.mem.set_u32(node, 0);
    let tail = word(e, accumulator + ITEMS_TAIL);
    e.mem.set_u32(node + 4, tail);
    let count = word(e, accumulator + ITEMS_COUNT).wrapping_add(1);
    e.mem.set_u32(accumulator + ITEMS_COUNT, count);
    if tail == 0 {
        e.mem.set_u32(accumulator + ITEMS_HEAD, node);
    } else {
        e.mem.set_u32(tail, node);
    }
    e.mem.set_u32(accumulator + ITEMS_TAIL, node);
    true
}

/// Batch renderer `i` of the accumulator.
fn batch_renderer(e: &Engine, this: u32, i: u32) -> u32 {
    word(
        e,
        this.wrapping_add(BATCH_RENDERERS)
            .wrapping_add(i.wrapping_mul(4)),
    )
}

// Typed from 00b630c0
/// `thiscall(accumulator)`: every batch renderer's passes in use cleared (`00b99bc0(renderer, 0)`).
pub fn clear_passes(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let mut i = 0;
    while i < word(e, t + BATCH_COUNT) {
        let renderer = batch_renderer(e, t, i);
        typed_call!(
            FAMILY,
            0x00b9_9bc0,
            super::batch::clear_renderer(e, Ptr::new(renderer), 0)
        );
        i += 1;
    }
}

// Typed from 00b63a90
/// `thiscall(accumulator)`: the 16-bit counts of every batch renderer's geometry group at +0x54
/// summed. The exe adds them two at a time from a signed count of at least 2, then the odd one; a
/// count that is negative as a signed word gives renderer 0's alone.
pub fn group_items(e: &mut Engine, this: Ptr) -> u32 {
    engine_core::draw_thread::finish_at(e, 0x00b6_3a90);
    let t = this.addr();
    let count = word(e, t + BATCH_COUNT);
    let group_count = |e: &Engine, i: u32| {
        let group = word(e, batch_renderer(e, t, i) + 0x54);
        u32::from(e.mem.u16(group + 2))
    };
    if i32::from_ne_bytes(count.to_ne_bytes()) >= 2 {
        (0..count).fold(0u32, |sum, i| sum.wrapping_add(group_count(e, i)))
    } else if count != 0 {
        group_count(e, 0)
    } else {
        0
    }
}

// Typed from 00b63b60
/// `thiscall(accumulator)`: the room map (+0x1b4) emptied inside its critical section (+0x200).
pub fn clear_rooms(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.call(ENTER_CRITICAL_SECTION, &args![t + ROOM_LOCK]);
    e.call(ROOM_MAP_REMOVE_ALL, &args![t + ROOM_MAP]);
    e.call(LEAVE_CRITICAL_SECTION, &args![t + ROOM_LOCK]);
}

/// A reference volume's occlusion query destroyed and freed, and its word cleared.
fn drop_volume_query(e: &mut Engine, volume: u32) {
    let query = word(e, volume + VOLUME_QUERY);
    if query != 0 {
        e.call(QUERY_DESTROY, &args![query]);
        e.call(MEMORY_FREE, &args![MEMORY_MANAGER, query]);
    }
    e.mem.set_u32(volume + VOLUME_QUERY, 0);
}

/// A waiting volume asked to wait: its query polled until it is not "not yet" (when the wait is on
/// and it has one): ready gives occluded for a zero count and the count; a failure (or the fallback
/// without a query) gives 999999, not occluded. No longer waiting after.
fn poll_volume(e: &mut Engine, volume: u32, wait: u32) {
    let mut fallback = false;
    if e.mem.u8(VOLUME_QUERY_ENABLED) != 0 && word(e, volume + VOLUME_QUERY) != 0 {
        let (state, count) = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), wait);
            let state = loop {
                let query = word(e, volume + VOLUME_QUERY);
                let state = e.call(QUERY_RESULT, &args![query, slot.addr(), 1u32]).u8();
                if state != 1 {
                    break state;
                }
            };
            (state, word(e, slot.addr()))
        });
        if state == 0 {
            e.mem.set_u8(volume + VOLUME_OCCLUDED, u8::from(count == 0));
            e.mem.set_u32(volume + VOLUME_PIXELS, count);
        } else {
            drop_volume_query(e, volume);
            fallback = true;
        }
    } else if e.mem.u8(VOLUME_QUERY_FALLBACK) != 0 {
        fallback = true;
    }
    if fallback {
        e.mem.set_u32(volume + VOLUME_PIXELS, 999_999);
        e.mem.set_u8(volume + VOLUME_OCCLUDED, 0);
    }
    e.mem.set_u8(volume + VOLUME_WAITING, 0);
}

// Typed from 00b63680
/// `thiscall(accumulator, reference, wait)`: whether the reference volume of `reference` (+0x10) is
/// occluded, the last answer kept (+0x14c, +0x150). No volume answers false; a volume still waiting
/// is polled when asked to `wait` ([`poll_volume`]) and is kept as the last answer only once it is no
/// longer waiting. Answers the volume's occluded byte.
pub fn occlusion_result(e: &mut Engine, this: Ptr, reference: u32, wait: u32) -> u8 {
    let t = this.addr();
    if reference == word(e, t + LAST_REFERENCE) {
        return e.mem.u8(t + LAST_RESULT);
    }
    let mut node = word(e, t + VOLUMES);
    let volume = loop {
        if node == 0 {
            return 0;
        }
        let item = word(e, node + 8);
        node = word(e, node);
        if item != 0 && word(e, item + VOLUME_REFERENCE) == reference {
            break item;
        }
    };
    if e.mem.u8(volume + VOLUME_WAITING) != 0 {
        if wait.to_le_bytes()[0] != 0 {
            poll_volume(e, volume, wait);
        }
        if e.mem.u8(volume + VOLUME_WAITING) != 0 {
            return e.mem.u8(volume + VOLUME_OCCLUDED);
        }
    }
    e.mem.set_u32(t + LAST_REFERENCE, reference);
    let result = e.mem.u8(volume + VOLUME_OCCLUDED);
    e.mem.set_u8(t + LAST_RESULT, result);
    result
}
