//! The lock-free queue (`LockFreeQueue<T>`, Xbox PDB), the maps' sibling: as far as this family
//! reaches it. Its push and pop take the lock at +0x20 and go through the current thread's
//! interface, as the maps' locked members do ([`map::locked`]).

use super::layout::{LockFreeQueue, NodeSlot};
use super::{map, FAMILY, OPERATOR_NEW, SCOPE_BEGIN, SCOPE_CONTEXT, SCOPE_END, SCOPE_MODE};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The name of the thread-safe structures' header, for the scope, and the line.
const HEADER_FILE: u32 = 0x0101_71a0;
const ALLOCATE_LINE: u32 = 0x95;
/// The queue interface's size and constructor (`thiscall(interface, queue, first slot, second
/// slot)`).
const QUEUE_INTERFACE_SIZE: u32 = 0x14;
const QUEUE_INTERFACE_CONSTRUCT: u32 = 0x0044_cd00;
/// Referenced-node slots a thread.
const SLOTS_PER_THREAD: u32 = 2;

// Typed from 0044b660
/// `LockFreeQueue<T>::AllocateInterface(index)` (Xbox PDB; the queues' virtual slot +4), in a
/// memory-context scope: a queue interface (`operator new(0x14)`, `0044cd00`) on this queue and the
/// two referenced-node slots of thread `index`; null when the allocation failed.
pub fn allocate_interface(e: &mut Engine, this: Ptr<LockFreeQueue>, index: u32) -> u32 {
    e.with_stack(4, |e, scope| {
        e.call(
            SCOPE_BEGIN,
            &args![scope, SCOPE_CONTEXT, SCOPE_MODE, HEADER_FILE, ALLOCATE_LINE],
        );
        let block = e.call(OPERATOR_NEW, &args![QUEUE_INTERFACE_SIZE]).u32();
        let made = if block == 0 {
            0
        } else {
            let first = index.wrapping_mul(SLOTS_PER_THREAD);
            let slots = e.get(this, LockFreeQueue::pReferencedNodes);
            let second = slots.index(first, 4).byte_add(4).cast::<NodeSlot>();
            let slots = e.get(this, LockFreeQueue::pReferencedNodes);
            let first = slots.index(first, 4);
            e.call(
                QUEUE_INTERFACE_CONSTRUCT,
                &args![block, this, first, second],
            )
            .u32()
        };
        e.call(SCOPE_END, &args![scope]);
        made
    })
}

/// The queue interface's push and pop of a counted pointer (`thiscall(interface, slot)`).
const INTERFACE_PUSH: u32 = 0x0044_cd40;
const INTERFACE_POP: u32 = 0x0044_cec0;
/// The queue array's slot run after a push.
const AFTER_PUSH_SLOT: u32 = 4;

// Typed from 00449210
/// The push into queue `index` of an array of queues (`thiscall(index, value)`, `RET 8`): the
/// queue's word from the array at +4, its push ([`push`]), then the array's slot 4.
pub fn push_at(e: &mut Engine, this: u32, index: u32, value: u32) {
    let queues = e.mem.u32(this.wrapping_add(4));
    let queue = e.mem.u32(queues.wrapping_add(index.wrapping_mul(4)));
    typed_call!(FAMILY, 0x0044_9240, push(e, Ptr::new(queue), value));
    e.vcall(this, AFTER_PUSH_SLOT, &args![]);
}

// Typed from 00449240
/// The queue's push (`thiscall(value)`, `RET 4`): under the queue's lock, the current thread's
/// interface pushes it (`0044cd40`).
pub fn push(e: &mut Engine, this: Ptr<LockFreeQueue>, value: u32) {
    map::locked(e, this.cast(), |e, face| {
        e.call(INTERFACE_PUSH, &args![face, value]);
    });
}

// Typed from 00449280
/// The queue's pop into the counted pointer at `out` (`thiscall(out)`, `RET 4`, `AL`): under the
/// queue's lock, the current thread's interface pops (`0044cec0`).
pub fn pop(e: &mut Engine, this: Ptr<LockFreeQueue>, out: u32) -> u8 {
    map::locked(e, this.cast(), |e, face| {
        e.call(INTERFACE_POP, &args![face, out]).u8()
    })
}
