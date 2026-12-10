//! The update task and its pool: `NiPSysUpdateTask`'s constructor, destructor, system/time
//! assignment, `DoTask`, its array new and deleting destructor, and the update-task pool's
//! cleanup, refill, take and `Clear`, with the strip particle system's and strip particle data's
//! creation functions.
//!
//! **Floats.** Only copies and comparisons: the time is stored quieted (`FLD`/`FSTP`), written here
//! as the bit operation.

use super::FAMILY;
use crate::image;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

image! {
    /// `NiPSysUpdateTask` (Xbox PDB), 0x14 bytes: an `NiTask` (its vtable and reference count)
    /// holding the particle system it updates and the update time.
    pub struct NiPSysUpdateTask / NiPSysUpdateTaskImage: 0x14 {
        0x00 vtable: u32,
        0x04 m_uiRefCount: u32,
        0x08 unknown_08: u32,
        /// The system to update, reference counted.
        0x0c m_spSystem: u32,
        /// The update time, as a float's bits.
        0x10 m_fTime: u32,
    }
}

/// The class's `NiRTTI` record and the vtables of `NiPSysUpdateTask` and `NiTask`.
const RTTI: u32 = 0x0120_2580;
const UPDATE_TASK_VTABLE: u32 = 0x010b_e45c;
const TASK_VTABLE: u32 = 0x0106_9674;
/// The `NiTask` destructor body (`00a5d3d0`), its constructor (`00a5d3a0`) and the update task's
/// constructor (`00c25850`).
const TASK_DESTRUCTOR: u32 = 0x00a5_d3d0;
const TASK_CONSTRUCTOR: u32 = 0x00a5_d3a0;
const UPDATE_TASK_CONSTRUCTOR: u32 = 0x00c2_5850;
/// The imported interlocked increment and decrement, and the critical section's enter and leave.
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
/// The update-task pool's critical section (`01202600`).
const POOL_LOCK: u32 = 0x0120_2600;
/// The pool (`011aeb98`): its free list's array (+0), count (+8) and the refill size
/// (`011aeba8`); the word the pool's cleanup clears (`011aeba0`), the object it frees
/// (`011aeba4`) and the words it copies (`011aeba8` from `011aebac`).
const POOL: u32 = 0x011a_eb98;
const POOL_FREE_COUNT: u32 = 0x011a_eba0;
const POOL_REFILL_SIZE: u32 = 0x011a_eba8;
const POOL_OBJECT: u32 = 0x011a_eba4;
const POOL_SOURCE: u32 = 0x011a_ebac;
/// The pool's add (`00e7ec00`, `thiscall` on the pool, one word: the address of the task).
const POOL_ADD: u32 = 0x00e7_ec00;
/// The memory manager (`011f6238`), its allocate (`00aa3e40`) and free (`00aa4060`), the array
/// allocate (`00aa1420`) and the two sized deletes (`00aa1460`, `00aa1490`), the vector constructor
/// iterator (`00401050`), and the set reallocation (`00a311e0`).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_FREE: u32 = 0x00aa_4060;
const ARRAY_ALLOCATE: u32 = 0x00aa_1420;
const SIZED_DELETE: u32 = 0x00aa_1460;
const ARRAY_SIZED_DELETE: u32 = 0x00aa_1490;
const VECTOR_CONSTRUCTOR: u32 = 0x0040_1050;
const SET_REALLOC: u32 = 0x00a3_11e0;
/// `00e7f900` (unnamed, `thiscall`, one word): releases the object at +8 of the pool's.
const RELEASE_00E7F900: u32 = 0x00e7_f900;
/// The byte at `011f5b08`: while set, `DoTask` skips the system update.
const SKIP_UPDATE: u32 = 0x011f_5b08;
/// The target's update slot (+0xf4) and the task's own slot +0x94.
const SYSTEM_UPDATE_SLOT: u32 = 0xf4;
const TASK_AFTER_SLOT: u32 = 0x94;
/// The Ni allocation (`00aa13e0`) and the particle system's constructor (`00c1b5c0`).
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const PARTICLE_SYSTEM_CONSTRUCTOR: u32 = 0x00c1_b5c0;
/// The `BSStripParticleSystem` and `BSStripPSysData` vtables.
const STRIP_PARTICLE_SYSTEM_VTABLE: u32 = 0x010b_e35c;
const STRIP_PSYS_DATA_VTABLE: u32 = 0x010b_e514;

/// The task's reference-counted release: decrement its count at +4, and at 0 delete it through
/// vtable slot +4.
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object + 4]).u32() == 0 {
        e.vcall(object, 4, &args![]);
    }
}

/// The destructor body the single and the array deletes share: the update-task vtable, the system
/// released and cleared (then read again, as the exe does), the `NiTask` vtable and its destructor.
fn destroy_task(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, UPDATE_TASK_VTABLE);
    let system = e.mem.u32(this + NiPSysUpdateTask::m_spSystem.off);
    if system != 0 {
        release(e, system);
        e.mem.set_u32(this + NiPSysUpdateTask::m_spSystem.off, 0);
    }
    let system = e.mem.u32(this + NiPSysUpdateTask::m_spSystem.off);
    if system != 0 {
        release(e, system);
    }
    e.mem.set_u32(this, TASK_VTABLE);
    e.call(TASK_DESTRUCTOR, &args![this]);
}

/// A word's low byte (an 8-bit register of the exe).
#[allow(clippy::cast_possible_truncation)]
fn low_byte(word: u32) -> u8 {
    word as u8
}

// Typed from 00c25870
/// `NiPSysUpdateTask::GetRTTI`: the class's `NiRTTI` record.
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c25880
/// `NiPSysUpdateTask::~NiPSysUpdateTask`: the destructor body ([`destroy_task`]).
pub fn destructor(e: &mut Engine, this: Ptr) {
    destroy_task(e, this.addr());
}

// Typed from 00c258e0
/// The task's set-up (`thiscall`, two words): the system assigned at +0xc (the old one released
/// unless it is the same, the new one's count incremented when not null) and the time at +0x10
/// (quieted).
pub fn set_system_and_time(e: &mut Engine, this: Ptr, system: Ptr, time: u32) {
    let t = this.addr();
    let old = e.mem.u32(t + NiPSysUpdateTask::m_spSystem.off);
    if old != system.addr() {
        if old != 0 {
            release(e, old);
        }
        e.mem
            .set_u32(t + NiPSysUpdateTask::m_spSystem.off, system.addr());
        if !system.is_null() {
            e.call(INTERLOCKED_INCREMENT, &args![system.addr() + 4]);
        }
    }
    let time = super::data::quiet(time);
    e.mem.set_u32(t + NiPSysUpdateTask::m_fTime.off, time);
}

// Typed from 00c25930
/// `NiPSysUpdateTask::DoTask`: when the task has a system and the byte at `011f5b08` is clear, the
/// system's slot +0xf4 runs with the quieted time, then the system pointer (read again after the
/// call) is released and cleared. Ends with the task's own slot +0x94.
pub fn do_task(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let system = e.mem.u32(t + NiPSysUpdateTask::m_spSystem.off);
    if system != 0 && e.mem.u8(SKIP_UPDATE) == 0 {
        let time = super::data::quiet(e.mem.u32(t + NiPSysUpdateTask::m_fTime.off));
        e.vcall(system, SYSTEM_UPDATE_SLOT, &args![time]);
        let system = e.mem.u32(t + NiPSysUpdateTask::m_spSystem.off);
        if system != 0 {
            release(e, system);
            e.mem.set_u32(t + NiPSysUpdateTask::m_spSystem.off, 0);
        }
    }
    e.vcall(t, TASK_AFTER_SLOT, &args![]);
}

// Typed from 00c25990
/// The update task array `new` of `count` tasks: a block of `count * 0x14 + 4` bytes (all ones on
/// overflow) from the array allocator, or 4 bytes from the memory manager when the count is 0; its
/// first word the count, the tasks after it constructed by `00401050` with the task constructor.
/// Answers the first task, or null when the allocation fails.
pub fn array_new(e: &mut Engine, count: u32) -> u32 {
    let block = if count == 0 {
        e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 4u32]).u32()
    } else {
        let bytes = count.checked_mul(0x14).unwrap_or(u32::MAX);
        let size = bytes.checked_add(4).unwrap_or(u32::MAX);
        e.call(ARRAY_ALLOCATE, &args![size]).u32()
    };
    if block == 0 {
        return 0;
    }
    let tasks = block + 4;
    e.mem.set_u32(block, count);
    e.call(
        VECTOR_CONSTRUCTOR,
        &args![tasks, 0x14u32, count, UPDATE_TASK_CONSTRUCTOR],
    );
    tasks
}

// Typed from 00c259f0
/// `NiPSysUpdateTask::_vector_deleting_destructor_`: with bit 1 of `flags`, `this` is an array whose
/// count is the word before it: every task is destroyed from the last to the first, the block freed
/// with bit 0 (`00aa1490`, `(block, 0x14)`), and the block is the answer. Without it, the
/// destructor and, with bit 0, the sized delete (`00aa1460`, `(this, 0x14)`); the answer is `this`.
pub fn vector_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let flags = low_byte(flags);
    let t = this.addr();
    if flags & 2 == 0 {
        typed_call!(FAMILY, 0x00c2_5880, destructor(e, this));
        if flags & 1 != 0 {
            e.call(SIZED_DELETE, &args![t, 0x14u32]);
        }
        return t;
    }
    let block = t.wrapping_sub(4);
    let count = e.mem.u32(block);
    let mut task = t.wrapping_add(count.wrapping_mul(0x14));
    let mut left = count as i32;
    loop {
        left = left.wrapping_sub(1);
        if left < 0 {
            break;
        }
        task = task.wrapping_sub(0x14);
        destroy_task(e, task);
    }
    if flags & 1 != 0 {
        e.call(ARRAY_SIZED_DELETE, &args![block, 0x14u32]);
    }
    block
}

// Typed from 00c25ac0
/// The pool's cleanup (no arguments; the class unregistration ends in a jump to it): clears
/// `011aeba0`. When the object at `011aeba4` is set: its array at +0, when set, is deleted through
/// the first element's vtable slot 0 with 3 when the count before it is not 0, else that block (the
/// count word's address) is freed through the memory manager; its member at +8, when set, gets
/// `00e7f900` with 1; and the object is freed through the memory manager. In both cases
/// `011aeba8` takes `011aebac`.
pub fn pool_cleanup(e: &mut Engine) {
    let object = e.mem.u32(POOL_OBJECT);
    e.mem.set_u32(POOL_FREE_COUNT, 0);
    if object != 0 {
        let array = e.mem.u32(object);
        if array != 0 {
            let block = array.wrapping_sub(4);
            if e.mem.u32(block) != 0 {
                e.vcall(array, 0, &args![3u32]);
            } else {
                e.call(MEMORY_FREE, &args![MEMORY_MANAGER, block]);
            }
        }
        let member = e.mem.u32(object.wrapping_add(8));
        if member != 0 {
            e.call(RELEASE_00E7F900, &args![member, 1u32]);
        }
        e.call(MEMORY_FREE, &args![MEMORY_MANAGER, object]);
    }
    let source = e.mem.u32(POOL_SOURCE);
    e.mem.set_u32(POOL_REFILL_SIZE, source);
}

// Typed from 00c25b30
/// The pool's refill (`thiscall` on the pool, `RET 4`: how many tasks): a 0xc-byte chunk from the
/// memory manager holds the task array (null for 0 tasks), the count and the next chunk; each task
/// (null past the chunk's count) is pushed on the pool's free list (array +0, capacity +4, count
/// +8; grown through `00a311e0` to twice the capacity, or 1, when full); then the chunk is linked
/// in front of the pool's chunk list (+0xc).
pub fn pool_refill(e: &mut Engine, this: Ptr, count: u32) {
    let pool = this.addr();
    let chunk = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0xcu32])
        .u32();
    if chunk != 0 {
        e.mem.set_u32(chunk + 4, count);
        e.mem.set_u32(chunk + 8, 0);
        if count != 0 {
            let tasks = typed_call!(FAMILY, 0x00c2_5990, array_new(e, count));
            e.mem.set_u32(chunk, tasks);
        } else {
            e.mem.set_u32(chunk, 0);
        }
    }
    let mut index = 0u32;
    while index < count {
        let task = if index < e.mem.u32(chunk.wrapping_add(4)) {
            e.mem.u32(chunk).wrapping_add(index.wrapping_mul(0x14))
        } else {
            0
        };
        let capacity = e.mem.u32(pool + 4);
        if e.mem.u32(pool + 8) == capacity {
            let grown = if capacity == 0 {
                1
            } else {
                capacity.wrapping_add(capacity)
            };
            e.call(SET_REALLOC, &args![pool, grown]);
        }
        let size = e.mem.u32(pool + 8);
        let array = e.mem.u32(pool);
        e.mem
            .set_u32(array.wrapping_add(size.wrapping_mul(4)), task);
        e.mem.set_u32(pool + 8, size.wrapping_add(1));
        index += 1;
    }
    let chain = e.mem.u32(pool + 0xc);
    e.mem.set_u32(chunk.wrapping_add(8), chain);
    e.mem.set_u32(pool + 0xc, chunk);
}

// Typed from 00c25be0
/// `NiPSysUpdateTask::Clear`: releases and clears the system, then, under the pool's lock, returns
/// the task to the pool (`00e7ec00` with the address of a local holding it). Answers true.
pub fn clear(e: &mut Engine, this: Ptr) -> bool {
    let t = this.addr();
    let system = e.mem.u32(t + NiPSysUpdateTask::m_spSystem.off);
    if system != 0 {
        release(e, system);
        e.mem.set_u32(t + NiPSysUpdateTask::m_spSystem.off, 0);
    }
    e.call(ENTER_CRITICAL_SECTION, &args![POOL_LOCK]);
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), t);
        e.call(POOL_ADD, &args![POOL, local]);
    });
    e.call(LEAVE_CRITICAL_SECTION, &args![POOL_LOCK]);
    true
}

// Typed from 00c25820
/// The `BSStripParticleSystem` creation function: a 0x110-byte block from the Ni allocator (null
/// when it fails), the particle system's constructor on it and the class's vtable.
pub fn strip_particle_system(e: &mut Engine) -> Ptr {
    let block = e.call(NI_ALLOCATE, &args![0x110u32]).u32();
    if block == 0 {
        return Ptr::NULL;
    }
    e.call(PARTICLE_SYSTEM_CONSTRUCTOR, &args![block]);
    e.mem.set_u32(block, STRIP_PARTICLE_SYSTEM_VTABLE);
    Ptr::new(block)
}

// Typed from 00c25850
/// The `NiPSysUpdateTask` constructor: the `NiTask` part, the word at +8 and the system pointer at
/// +0xc cleared, the class's vtable and the time at +0x10 zero. Answers `this`.
pub fn update_task_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(TASK_CONSTRUCTOR, &args![this]);
    let t = this.addr();
    e.mem.set_u32(t + 8, 0);
    e.mem.set_u32(t, UPDATE_TASK_VTABLE);
    e.mem.set_u32(t + NiPSysUpdateTask::m_spSystem.off, 0);
    e.mem.set_u32(t + NiPSysUpdateTask::m_fTime.off, 0);
    this
}

// Typed from 00c25c40
/// Takes an update task from the pool under its lock: an empty free list is refilled first
/// (`00c25b30` with the refill size, which then doubles). The answer is the list's first entry; the
/// count drops by one and the last entry moves to the front.
pub fn take_from_pool(e: &mut Engine) -> u32 {
    e.call(ENTER_CRITICAL_SECTION, &args![POOL_LOCK]);
    if e.mem.u32(POOL_FREE_COUNT) == 0 {
        let size = e.mem.u32(POOL_REFILL_SIZE);
        typed_call!(FAMILY, 0x00c2_5b30, pool_refill(e, Ptr::new(POOL), size));
        let size = e.mem.u32(POOL_REFILL_SIZE);
        e.mem.set_u32(POOL_REFILL_SIZE, size.wrapping_add(size));
    }
    let count = e.mem.u32(POOL_FREE_COUNT).wrapping_sub(1);
    let array = e.mem.u32(POOL);
    let first = e.mem.u32(array);
    e.mem.set_u32(POOL_FREE_COUNT, count);
    let last = e.mem.u32(array.wrapping_add(count.wrapping_mul(4)));
    e.mem.set_u32(array, last);
    e.call(LEAVE_CRITICAL_SECTION, &args![POOL_LOCK]);
    first
}

// Typed from 00c25ca0
/// The `BSStripPSysData` creation function: a 0x90-byte block from the Ni allocator (null when it
/// fails), constructed as an `NiPSysData`, with the class's vtable and the word at +0x7c cleared.
pub fn strip_psys_data(e: &mut Engine) -> Ptr {
    let block = e.call(NI_ALLOCATE, &args![0x90u32]).u32();
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        FAMILY,
        0x00c2_4c90,
        super::objects::psys_data_constructor(e, Ptr::new(block))
    );
    e.mem.set_u32(block, STRIP_PSYS_DATA_VTABLE);
    e.mem.set_u32(block + 0x7c, 0);
    Ptr::new(block)
}
