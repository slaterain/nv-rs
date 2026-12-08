//! `NiGeomMorpherUpdateTask` (an Xbox PDB NiAnimation source unit):
//! the task that runs a geometry morpher's pre-display and hands itself back to its pool, its
//! constructor and destructor, the pool's block of tasks, and the static teardown of the block
//! the pool keeps.
//!
//! Fields as the code reads them (Xbox PDB names, PC offsets): `NiTask::m_eStatus` +0x08,
//! `m_spMorphController` +0x0c and `m_spTarget` +0x10; a task is 0x14 bytes. The object pool at
//! `011a940c` is a set (elements +0, capacity +4, used +8) whose blocks are linked through +0xc;
//! each block is a 12-byte header (the task array, the count, the next block) in front of its
//! tasks.
//!
//! **Threads.** The animation family is [`Threads::Both`]; this file does no float arithmetic.

use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

use super::{sequence_update, FAMILY};

/// `NiGeomMorpherUpdateTask`'s vtable (the constructor stores it) and the base vtable its
/// destructor stores (`01069674`), and the task's size.
const NI_GEOM_MORPHER_UPDATE_TASK_VTABLE: u32 = 0x0109_a864;
const BASE_VTABLE: u32 = 0x0106_9674;
const TASK_SIZE: u32 = 0x14;
/// The task's fields.
const STATUS: u32 = 0x08;
const MORPH_CONTROLLER: u32 = 0x0c;
const MORPH_TARGET: u32 = 0x10;
/// Virtual slots: `DeleteThis` (`0x04`), the morph controller's `OnPreDisplay` (`0xa8`) and the
/// task's `Clear` (`0x94`).
const SLOT_DELETE_THIS: u32 = 0x04;
const SLOT_ON_PRE_DISPLAY: u32 = 0xa8;
const SLOT_CLEAR: u32 = 0x94;
/// `DoTask`'s skip byte, the pool's critical section and the object pool.
const DO_TASK_SKIP_PRE_DISPLAY: u32 = 0x011f_5b08;
const POOL_CRITICAL_SECTION: u32 = 0x011f_4180;
const TASK_POOL: u32 = 0x011a_940c;
/// The globals the static teardown works on: the word it clears, the block pointer it tears down
/// (not cleared), and the word copied from `011a9420` to `011a941c`.
const CLEARED_WORD: u32 = 0x011a_9414;
const TASK_BLOCK: u32 = 0x011a_9418;
const COPY_DESTINATION: u32 = 0x011a_941c;
const COPY_SOURCE: u32 = 0x011a_9420;
/// The memory manager singleton, its `Allocate` and `Deallocate` (both overridable), and the
/// array allocation, the sized and array deletes and the vector constructor iterator.
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x0040_1050;
/// The task constructor, destructor body and array allocation (`00a56be0`, `00a56c10`,
/// `00a56ce0`), `NiObject`'s constructor and destructor, and the set's `Realloc`.
const TASK_CONSTRUCT: u32 = 0x00a5_6be0;
const TASK_DESTRUCT: u32 = 0x00a5_6c10;
const TASK_ALLOCATE_ARRAY: u32 = 0x00a5_6ce0;
const NI_OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const NI_OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
const SET_REALLOC: u32 = 0x00a3_11e0;
/// `00e7f900` (`thiscall`, one stack word): the D3D pass
/// release.
const D3D_PASS_RELEASE: u32 = 0x00e7_f900;
/// `EnterCriticalSection` / `LeaveCriticalSection` and `InterlockedIncrement` /
/// `InterlockedDecrement` (import slots).
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

/// The inline `NiPointer` release: `InterlockedDecrement` of the count at +4 and, when it
/// reaches zero, the object's `DeleteThis`.
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, SLOT_DELETE_THIS, &args![]);
    }
}

/// The inline `NiPointer::operator=` for the pointer at `slot`.
fn assign_pointer(e: &mut Engine, slot: u32, new: u32) {
    let old = e.mem.u32(slot);
    if old != new {
        if old != 0 {
            release(e, old);
        }
        e.mem.set_u32(slot, new);
        if new != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![new.wrapping_add(4)]);
        }
    }
}

// Typed from 00a56bb0
/// `NiGeomMorpherUpdateTask::DoTask` (Xbox PDB): unless the byte at `011f5b08` is set, the
/// morph controller's `OnPreDisplay` (slot `0xa8`) runs when the target's reference count is
/// above 1; then the task's `Clear` (slot `0x94`) runs.
pub fn do_task(e: &mut Engine, this: Ptr) {
    let task = this.addr();
    if e.mem.u8(DO_TASK_SKIP_PRE_DISPLAY) == 0 {
        let target = e.mem.u32(task.wrapping_add(MORPH_TARGET));
        if e.mem.u32(target.wrapping_add(4)) > 1 {
            let controller = e.mem.u32(task.wrapping_add(MORPH_CONTROLLER));
            e.vcall(controller, SLOT_ON_PRE_DISPLAY, &args![]);
        }
    }
    e.vcall(task, SLOT_CLEAR, &args![]);
}

// Typed from 00a56be0
/// Unnamed in the engine map: the `NiGeomMorpherUpdateTask` constructor: `NiObject`'s
/// constructor, status 0, the vtable, no morph controller and no target. Returns `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(NI_OBJECT_CONSTRUCT, &args![this]);
    let task = this.addr();
    e.mem.set_u32(task.wrapping_add(STATUS), 0);
    e.mem.set_u32(task, NI_GEOM_MORPHER_UPDATE_TASK_VTABLE);
    e.mem.set_u32(task.wrapping_add(MORPH_CONTROLLER), 0);
    e.mem.set_u32(task.wrapping_add(MORPH_TARGET), 0);
    this
}

/// The destructor body without its last step: releases the target, then the morph controller,
/// and stores the base vtable.
fn destruct_members(e: &mut Engine, task: u32) {
    let target = e.mem.u32(task.wrapping_add(MORPH_TARGET));
    if target != 0 {
        release(e, target);
    }
    let controller = e.mem.u32(task.wrapping_add(MORPH_CONTROLLER));
    if controller != 0 {
        release(e, controller);
    }
    e.mem.set_u32(task, BASE_VTABLE);
}

// Typed from 00a56c10
/// Unnamed in the engine map: the `NiGeomMorpherUpdateTask` destructor body: releases the
/// target and the morph controller, stores the base vtable (`01069674`) and ends in the
/// `NiObject` destructor (`00a5d3d0`).
pub fn destructor_body(e: &mut Engine, this: Ptr) {
    destruct_members(e, this.addr());
    e.call(NI_OBJECT_DESTRUCT, &args![this]);
}

// Typed from 00a56c60
/// Unnamed in the engine map: sets the morph controller
/// and the target (both counted; the old ones released).
pub fn set_controller_and_target(e: &mut Engine, this: Ptr, controller: u32, target: u32) {
    let task = this.addr();
    assign_pointer(e, task.wrapping_add(MORPH_CONTROLLER), controller);
    assign_pointer(e, task.wrapping_add(MORPH_TARGET), target);
}

// Typed from 00a56ce0
/// Unnamed in the engine map (cdecl, the count): a new array of `count` tasks behind a count
/// word: 4 bytes from the memory manager for 0, otherwise `count * 0x14 + 4` bytes from
/// `00aa1420` (all ones on overflow or carry); each task constructed (`00a56be0` through the
/// vector constructor iterator). Returns the first task, or 0 when the allocation fails.
pub fn allocate_task_array(e: &mut Engine, count: u32) -> u32 {
    let block = if count == 0 {
        e.call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, 4u32])
            .u32()
    } else {
        let bytes = count.saturating_mul(TASK_SIZE);
        let bytes = bytes.saturating_add(4);
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1420,
            crate::crt::ni_file::allocate_kind_2(e, bytes)
        )
    };
    if block == 0 {
        return 0;
    }
    let tasks = block.wrapping_add(4);
    e.mem.set_u32(block, count);
    e.call(
        VECTOR_CONSTRUCTOR_ITERATOR,
        &args![tasks, TASK_SIZE, count, TASK_CONSTRUCT],
    );
    tasks
}

// Typed from 00a56d40
/// `NiGeomMorpherUpdateTask::_vector_deleting_destructor_` (Xbox PDB): with bit 1 of `flags`,
/// `this` is an array whose count is the word before it: from the last task to the first the
/// destructor body runs (target and controller released, the base vtable, `NiObject`'s
/// destructor), then, with bit 0, the block (from the count word) goes to the array delete
/// (`00aa1490`, 0x14 bytes each) and the block's address is returned. Without bit 1 the one
/// task's destructor body (`00a56c10`) runs and, with bit 0, the sized delete of 0x14 bytes;
/// `this` is returned.
pub fn vector_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let array = this.addr();
    if flags & 2 == 0 {
        e.call(TASK_DESTRUCT, &args![this]);
        if flags & 1 != 0 {
            typed_call!(
                crate::crt::FAMILY,
                0x00aa_1460,
                crate::crt::ni_file::free_sized(e, this.addr(), TASK_SIZE)
            );
        }
        return array;
    }
    let block = array.wrapping_sub(4);
    let count = e.mem.u32(block);
    let mut task = array.wrapping_add(count.wrapping_mul(TASK_SIZE));
    let mut remaining = count as i32;
    loop {
        remaining = remaining.wrapping_sub(1);
        if remaining < 0 {
            break;
        }
        task = task.wrapping_sub(TASK_SIZE);
        destruct_members(e, task);
        e.call(NI_OBJECT_DESTRUCT, &args![task]);
    }
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1490,
            crate::crt::ni_file::free(e, block); words block, TASK_SIZE);
    }
    block
}

// Typed from 00a56df0
/// Unnamed in the engine map (no arguments): clears
/// `011a9414`; when `011a9418` points to a block, that block's first word is disposed of
/// (when the word in front of it is 0 the block from that word on goes back to the memory
/// manager, otherwise its vtable slot 0 runs with 3), `00e7f900(1)` runs on its third word
/// when that is set, and the block goes back to the memory manager (the pointer is not
/// cleared). Last, copies `011a9420` to `011a941c`.
pub fn destroy_task_block(e: &mut Engine) {
    let block = e.mem.u32(TASK_BLOCK);
    e.mem.set_u32(CLEARED_WORD, 0);
    if block != 0 {
        let first = e.mem.u32(block);
        if first != 0 {
            let header = first.wrapping_sub(4);
            if e.mem.u32(header) == 0 {
                e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, header]);
            } else {
                e.vcall(first, 0, &args![3u32]);
            }
        }
        let third = e.mem.u32(block.wrapping_add(8));
        if third != 0 {
            e.call(D3D_PASS_RELEASE, &args![third, 1u32]);
        }
        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, block]);
    }
    let value = e.mem.u32(COPY_SOURCE);
    e.mem.set_u32(COPY_DESTINATION, value);
}

// Typed from 00a56e60
/// Unnamed in the engine map (thiscall on the task pool,
/// the count): a new block of `count` tasks (a 12-byte header from the memory manager: the
/// array (`00a56ce0`, null for 0), the count and the next block), each task added to the
/// pool's free set (data +0, capacity +4, size +8; grown to twice the capacity, or 1, by
/// `NiTSet::Realloc` when full), then the block is linked in front of the pool's list (+0xc).
/// A failed header allocation leaves a null block the exe then reads and writes through.
pub fn pool_add_block(e: &mut Engine, this: Ptr, count: u32) {
    let pool = this.addr();
    let header = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, 0xcu32])
        .u32();
    if header != 0 {
        e.mem.set_u32(header.wrapping_add(4), count);
        e.mem.set_u32(header.wrapping_add(8), 0);
        let tasks = if count != 0 {
            e.call(TASK_ALLOCATE_ARRAY, &args![count]).u32()
        } else {
            0
        };
        e.mem.set_u32(header, tasks);
    }
    let mut index = 0u32;
    let mut offset = 0u32;
    while index < count {
        let task = if index < e.mem.u32(header.wrapping_add(4)) {
            e.mem.u32(header).wrapping_add(offset)
        } else {
            0
        };
        let capacity = e.mem.u32(pool.wrapping_add(4));
        if e.mem.u32(pool.wrapping_add(8)) == capacity {
            let grown = if capacity != 0 {
                capacity.wrapping_add(capacity)
            } else {
                1
            };
            e.call(SET_REALLOC, &args![pool, grown]);
        }
        let size = e.mem.u32(pool.wrapping_add(8));
        let data = e.mem.u32(pool);
        e.mem.set_u32(data.wrapping_add(size.wrapping_mul(4)), task);
        e.mem.set_u32(pool.wrapping_add(8), size.wrapping_add(1));
        index += 1;
        offset = offset.wrapping_add(TASK_SIZE);
    }
    let list = e.mem.u32(pool.wrapping_add(0xc));
    e.mem.set_u32(header.wrapping_add(8), list);
    e.mem.set_u32(pool.wrapping_add(0xc), header);
}

// Typed from 00a56f10
/// `NiGeomMorpherUpdateTask::Clear` (Xbox PDB): releases and clears the morph controller and
/// the target, then hands the task back to the pool at `011a940c` (`00e7ec00` with the
/// address of a stack word holding the task) inside the pool's critical section
/// (`011f4180`). True.
pub fn clear(e: &mut Engine, this: Ptr) -> bool {
    let task = this.addr();
    let controller = e.mem.u32(task.wrapping_add(MORPH_CONTROLLER));
    if controller != 0 {
        release(e, controller);
        e.mem.set_u32(task.wrapping_add(MORPH_CONTROLLER), 0);
    }
    let target = e.mem.u32(task.wrapping_add(MORPH_TARGET));
    if target != 0 {
        release(e, target);
        e.mem.set_u32(task.wrapping_add(MORPH_TARGET), 0);
    }
    e.call(ENTER_CRITICAL_SECTION, &args![POOL_CRITICAL_SECTION]);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), task);
        typed_call!(
            FAMILY,
            0x00e7_ec00,
            sequence_update::add_unique(e, Ptr::new(TASK_POOL), slot)
        );
    });
    e.call(LEAVE_CRITICAL_SECTION, &args![POOL_CRITICAL_SECTION]);
    true
}
