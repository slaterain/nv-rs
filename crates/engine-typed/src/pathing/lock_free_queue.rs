//! The `LockFreeQueue<bhkRigidBody *>` of the navmesh obstacle manager: its constructor, destructor
//! and clear, the push and pop through the calling thread's interface, the interface's push, pop and
//! node retirement, the thread-interface manager's deleting destructor and destructor, the
//! interface allocation, and the scalar deleting destructor.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;
use crate::lockfree;

/// The queue's vtable (`0106c674`).
const LOCK_FREE_QUEUE_VTABLE: u32 = 0x0106_c674;

/// Callees.
const QUEUE_BASE_CTOR: u32 = 0x0044_d7f0;
const QUEUE_BASE_DTOR: u32 = 0x0044_b4b0;
const REFS_LIST_CTOR: u32 = 0x0096_a2d0;
const QUEUE_THREAD_INTERFACE: u32 = 0x0044_9f80;
const QUEUE_INTERFACE_MANAGER_CTOR: u32 = 0x006c_73b0;
const QUEUE_INTERFACE_DESTROY: u32 = 0x006c_75c0;
const QUEUE_INTERFACE_FREE_BATCH: u32 = 0x006c_7610;
const SPIN_LOCK_LOCK: u32 = 0x0040_fbf0;
const SPIN_LOCK_UNLOCK: u32 = 0x0040_fba0;
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const SCOPE_GUARD_CTOR: u32 = 0x0040_4eb0;
const SCOPE_GUARD_DTOR: u32 = 0x0040_4ee0;
const TASKLET_SET_DATA: u32 = 0x006e_cd40;

/// The queue's field offsets: `pHead`, `pTail`, `iDeleteBatchSize`, `pReferencedNodes`,
/// `pInterfaceManager`, `iCount`; the spin lock sits at `+0x20`.
const P_HEAD: u32 = 0x04;
const P_TAIL: u32 = 0x08;
const DELETE_BATCH_SIZE: u32 = 0x0c;
const P_REFERENCED_NODES: u32 = 0x10;
const P_INTERFACE_MANAGER: u32 = 0x14;
const I_COUNT: u32 = 0x18;
const LOCK: u32 = 0x20;
/// The interface's field offsets: `pOwner`, `pReferencedNodes`, `pReferencedNodesSecond`,
/// `iDeleteCount`, `pDeleteHead`.
const P_OWNER: u32 = 0x00;
const P_REFERENCED: u32 = 0x04;
const P_REFERENCED_SECOND: u32 = 0x08;
const I_DELETE_COUNT: u32 = 0x0c;
const P_DELETE_HEAD: u32 = 0x10;
/// A queue node: `pNext` at `+0`, the value at `+4`.
const NODE_NEXT: u32 = 0x0;
const NODE_VAL: u32 = 0x4;

/// The scope guard's category and the file names the queue code gives it (the constructor, push
/// and clear: `010173f8`; `AllocateInterface`: `0106649c`).
const QUEUE_SCOPE_CATEGORY: u32 = 6;
const QUEUE_SOURCE_PATH: u32 = 0x0101_73f8;
const QUEUE_INTERFACE_SOURCE_PATH: u32 = 0x0106_649c;
/// The queue's virtual slots: `0x08` `IncrementCount`, `0x0c` `DecrementCount`.
const INCREMENT_COUNT_SLOT: u32 = 0x08;
const DECREMENT_COUNT_SLOT: u32 = 0x0c;

/// `NiPointer::operator->`: the pointer held in the slot.
fn pointer_get(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

/// A scope guard around `body` with the category, file name and line the lock-free queue code
/// gives it.
fn with_queue_guard<R>(
    e: &mut Engine,
    path: u32,
    line: u32,
    body: impl FnOnce(&mut Engine) -> R,
) -> R {
    e.with_stack(4, |e, guard| {
        e.call(
            SCOPE_GUARD_CTOR,
            &args![guard, QUEUE_SCOPE_CATEGORY, 1u32, path, line],
        );
        let result = body(e);
        e.call(SCOPE_GUARD_DTOR, &args![guard]);
        result
    })
}

/// A queue node: `operator new(8)` and the list constructor `0096a2d0` (0 when the allocation
/// fails).
fn new_queue_node(e: &mut Engine) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![8u32]).u32();
    if block != 0 {
        e.call(REFS_LIST_CTOR, &args![block]).u32()
    } else {
        0
    }
}

/// The queue's interface manager: `operator new(0x10)` and `006c73b0` (0 when the allocation
/// fails).
fn new_interface_manager(e: &mut Engine, capacity: u32) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![0x10u32]).u32();
    if block != 0 {
        e.call(QUEUE_INTERFACE_MANAGER_CTOR, &args![block, capacity])
            .u32()
    } else {
        0
    }
}

/// `operator delete(this)` when bit 0 of `flags` is set; the tail of every deleting destructor.
fn delete_if_requested(e: &mut Engine, this: Ptr, flags: u32) {
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
}

// Typed from 006c6450
/// The `LockFreeQueue<bhkRigidBody *>` constructor. The `InterfacedClass` base (`0044d7f0`), the
/// vtable `0106c674`, the spin lock at `+0x20` (`0096a2d0`), a list node as head and tail,
/// `iDeleteBatchSize`, the node pointer array (`2 * capacity` words, saturating at 4 GiB) and the
/// interface manager (`006c73b0`). Returns `this`.
pub fn new(e: &mut Engine, this: Ptr, capacity: u32, delete_batch_size: u32) -> Ptr {
    e.call(QUEUE_BASE_CTOR, &args![this]);
    e.mem.set_u32(this.addr(), LOCK_FREE_QUEUE_VTABLE);
    e.call(REFS_LIST_CTOR, &args![this.addr() + LOCK]);
    with_queue_guard(e, QUEUE_SOURCE_PATH, 0xfd, |e| {
        e.mem.set_u32(this.addr() + I_COUNT, 0);
        let node = new_queue_node(e);
        e.mem.set_u32(this.addr() + P_HEAD, node);
        let head = e.mem.u32(this.addr() + P_HEAD);
        e.mem.set_u32(this.addr() + P_TAIL, head);
        e.mem
            .set_u32(this.addr() + DELETE_BATCH_SIZE, delete_batch_size);
        let bytes = u64::from(capacity << 1) * 4;
        let bytes = u32::try_from(bytes).unwrap_or(u32::MAX);
        let nodes = e.call(OPERATOR_NEW, &args![bytes]).u32();
        e.mem.set_u32(this.addr() + P_REFERENCED_NODES, nodes);
        let manager = new_interface_manager(e, capacity);
        e.mem.set_u32(this.addr() + P_INTERFACE_MANAGER, manager);
    });
    this
}

// Typed from 006c65b0
/// `LockFreeQueue<bhkRigidBody_P>::AllocateInterface` (Xbox PDB): builds the `0x14`-byte
/// `LockFreeQueueInterface` (`0044cd00`) of the thread numbered `index`, over its pair of slots in
/// `pReferencedNodes` (`+ 8 * index`). Returns the interface (0 when the allocation fails).
pub fn allocate_interface(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    with_queue_guard(e, QUEUE_INTERFACE_SOURCE_PATH, 0x95, |e| {
        let block = e.call(OPERATOR_NEW, &args![0x14u32]).u32();
        if block == 0 {
            return 0;
        }
        let slots = e
            .mem
            .u32(this.addr() + P_REFERENCED_NODES)
            .wrapping_add(index.wrapping_shl(1).wrapping_mul(4));
        let made: Ptr<lockfree::layout::QueueInterface> = typed_call!(
            lockfree::FAMILY,
            0x0044_cd00,
            lockfree::queue::construct_interface(
                e,
                Ptr::new(block),
                this.cast(),
                Ptr::new(slots),
                Ptr::new(slots.wrapping_add(4))
            )
        );
        made.addr()
    })
}

// Typed from 006c5ff0
/// `LockFreeQueue<bhkRigidBody *>::Push`: under the queue's spin lock, pushes through the calling
/// thread's interface (`00449f80`, then `006c6e60`). `value` is the address of the word to push.
pub fn push(e: &mut Engine, this: Ptr, value: u32) {
    let lock = this.addr() + LOCK;
    e.call(SPIN_LOCK_LOCK, &args![lock, 0u32]);
    let interface = e.call(QUEUE_THREAD_INTERFACE, &args![this.addr()]).u32();
    typed_call!(
        FAMILY,
        0x006c_6e60,
        interface_push(e, Ptr::new(interface), value)
    );
    e.call(SPIN_LOCK_UNLOCK, &args![lock]);
}

// Typed from 006c6030
/// `LockFreeQueue<bhkRigidBody *>::Pop`: under the queue's spin lock, pops through the calling
/// thread's interface (`00449f80`, then `006c6fe0`) into the word at `out`. True when a value was
/// popped.
pub fn pop(e: &mut Engine, this: Ptr, out: u32) -> bool {
    let lock = this.addr() + LOCK;
    e.call(SPIN_LOCK_LOCK, &args![lock, 0u32]);
    let interface = e.call(QUEUE_THREAD_INTERFACE, &args![this.addr()]).u32();
    let popped = typed_call!(
        FAMILY,
        0x006c_6fe0,
        interface_pop(e, Ptr::new(interface), out)
    );
    e.call(SPIN_LOCK_UNLOCK, &args![lock]);
    popped
}

// Typed from 006c6680
/// The `LockFreeQueue<bhkRigidBody *>` destructor: sets the vtable `0106c674`, clears the queue
/// completely (`006c6700` with the flag set), frees the node pointer array and runs the
/// `InterfacedClass` destructor (`0044b4b0`).
pub fn dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), LOCK_FREE_QUEUE_VTABLE);
    typed_call!(FAMILY, 0x006c_6700, clear(e, this, 1));
    let nodes = e.mem.u32(this.addr() + P_REFERENCED_NODES);
    e.call(OPERATOR_DELETE, &args![nodes]);
    e.call(QUEUE_BASE_DTOR, &args![this]);
}

// Typed from 006c6700
/// The clear of the `LockFreeQueue<bhkRigidBody *>`, under the queue's spin lock: the first word
/// of the interface manager is read (its capacity), the manager is destroyed (`006c71a0`),
/// `pInterfaceManager` and `iCount` cleared and every node freed. Unless `release_only` is set, a
/// fresh node becomes head and tail and a new interface manager is built with the old capacity.
pub fn clear(e: &mut Engine, this: Ptr, release_only: u8) {
    let lock = this.addr() + LOCK;
    e.call(SPIN_LOCK_LOCK, &args![lock, 0u32]);
    with_queue_guard(e, QUEUE_SOURCE_PATH, 0x115, |e| {
        let old_manager = e.mem.u32(this.addr() + P_INTERFACE_MANAGER);
        let capacity = pointer_get(e, old_manager);
        if old_manager != 0 {
            typed_call!(
                FAMILY,
                0x006c_71a0,
                interface_manager_delete(e, Ptr::new(old_manager), 1)
            );
        }
        e.mem.set_u32(this.addr() + P_INTERFACE_MANAGER, 0);
        e.mem.set_u32(this.addr() + I_COUNT, 0);
        while e.mem.u32(this.addr() + P_HEAD) != 0 {
            let head = e.mem.u32(this.addr() + P_HEAD);
            let next = e.mem.u32(head + NODE_NEXT);
            e.mem.set_u32(head + NODE_VAL, 0);
            e.call(OPERATOR_DELETE, &args![head]);
            e.mem.set_u32(this.addr() + P_HEAD, next);
        }
        if release_only == 0 {
            let node = new_queue_node(e);
            e.mem.set_u32(this.addr() + P_HEAD, node);
            let head = e.mem.u32(this.addr() + P_HEAD);
            e.mem.set_u32(this.addr() + P_TAIL, head);
            let manager = new_interface_manager(e, capacity);
            e.mem.set_u32(this.addr() + P_INTERFACE_MANAGER, manager);
        }
        e.call(SPIN_LOCK_UNLOCK, &args![lock]);
    });
}

// Typed from 006c6e60
/// The interface's push: appends a node holding the word at `value`. The tail is read and published
/// in this interface's first protected slot, re-read to check it did not move, and its `pNext`
/// examined: a tail that already has a successor is moved on with a compare-and-swap (`004491c0`)
/// and the loop starts again; otherwise the node is linked after the tail with a compare-and-swap
/// and the queue's virtual slot `0x08` (`IncrementCount`) runs. The tail is then swung to the new
/// node and the protected slot cleared.
pub fn interface_push(e: &mut Engine, this: Ptr, value: u32) {
    with_queue_guard(e, QUEUE_SOURCE_PATH, 0x76, |e| {
        let queue = e.mem.u32(this.addr() + P_OWNER);
        let tail_slot = queue + P_TAIL;
        let node = new_queue_node(e);
        let item = e.mem.u32(value);
        e.mem.set_u32(node + NODE_VAL, item);
        let mut tail;
        loop {
            tail = e.mem.u32(tail_slot);
            let protected_slot = e.mem.u32(this.addr() + P_REFERENCED);
            e.mem.set_u32(protected_slot, tail);
            if tail != e.mem.u32(tail_slot) {
                continue;
            }
            let next = e.mem.u32(tail + NODE_NEXT);
            if tail != e.mem.u32(tail_slot) {
                continue;
            }
            if next != 0 {
                compare_and_swap(e, tail_slot, next, tail);
                continue;
            }
            if compare_and_swap(e, tail + NODE_NEXT, node, 0u32) {
                e.vcall(queue, INCREMENT_COUNT_SLOT, &args![]);
                break;
            }
        }
        compare_and_swap(e, tail_slot, node, tail);
        let protected_slot = e.mem.u32(this.addr() + P_REFERENCED);
        e.mem.set_u32(protected_slot, 0);
    });
}

// Typed from 006c6fe0
/// The interface's pop: stores the head node in this interface's first protected slot and its
/// successor in the second, re-reading the head to check it did not move. An empty queue (no
/// successor) clears the first slot, stores 0 at `out` and answers false. A head that equals the
/// tail has the tail moved on with a compare-and-swap (`004491c0`) and the loop starts again.
/// Otherwise the successor's value (`+4`) is copied to `out` and the head swung to the successor
/// with a compare-and-swap; when that succeeds the queue's virtual slot `0x0c` (`DecrementCount`)
/// runs, the successor's value is cleared, both slots are cleared and the old head is retired
/// (`006c7560`); true.
pub fn interface_pop(e: &mut Engine, this: Ptr, out: u32) -> bool {
    let queue = e.mem.u32(this.addr() + P_OWNER);
    let head_slot = queue + P_HEAD;
    let tail_slot = queue + P_TAIL;
    let first_slot = e.mem.u32(this.addr() + P_REFERENCED);
    let second_slot = e.mem.u32(this.addr() + P_REFERENCED_SECOND);
    let head = loop {
        let head = e.mem.u32(head_slot);
        e.mem.set_u32(first_slot, head);
        if head != e.mem.u32(head_slot) {
            continue;
        }
        let tail = e.mem.u32(tail_slot);
        let next = e.mem.u32(head + NODE_NEXT);
        e.mem.set_u32(second_slot, next);
        if head != e.mem.u32(head_slot) {
            continue;
        }
        if next == 0 {
            e.mem.set_u32(first_slot, 0);
            e.mem.set_u32(out, 0);
            return false;
        }
        if head == tail {
            compare_and_swap(e, tail_slot, next, tail);
            continue;
        }
        let value = e.mem.u32(next + NODE_VAL);
        e.mem.set_u32(out, value);
        if compare_and_swap(e, head_slot, next, head) {
            e.vcall(queue, DECREMENT_COUNT_SLOT, &args![]);
            e.mem.set_u32(next + NODE_VAL, 0);
            break head;
        }
    };
    e.mem.set_u32(first_slot, 0);
    e.mem.set_u32(second_slot, 0);
    typed_call!(FAMILY, 0x006c_7560, retire_node(e, this, head));
    true
}

// Typed from 006c71a0
/// The deleting destructor of the queue's interface manager (the object `006c73b0` builds): the
/// destructor (`006c74a0`), then `operator delete` when bit 0 of `flags` is set. Returns `this`.
pub fn interface_manager_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006c_74a0, interface_manager_dtor(e, this));
    delete_if_requested(e, this, flags);
    this
}

// Typed from 006c74a0
/// The destructor of the queue's interface manager: its first word is the number of interfaces; the
/// interface array at `+8` holds eight-byte entries whose second word is an interface, and each
/// interface that exists is destroyed with `006c75c0(interface, 1)`. Then the array is freed with
/// `operator delete` and `0044e360` runs on the word at `+4`.
pub fn interface_manager_dtor(e: &mut Engine, this: Ptr) {
    let mut index = 0;
    while index < typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, this.addr())) {
        // Entry `index` of the array at +8; its second word.
        let entries = e.mem.u32(this.addr() + 8);
        let interface = e.mem.u32(entries + index * 8 + 4);
        if interface != 0 {
            e.call(QUEUE_INTERFACE_DESTROY, &args![interface, 1u32]);
        }
        index += 1;
    }
    let entries = e.mem.u32(this.addr() + 8);
    e.call(OPERATOR_DELETE, &args![entries]);
    let word_at_4 = e.mem.u32(this.addr() + 4);
    typed_call!(
        lockfree::FAMILY,
        0x0044_e360,
        lockfree::manager::tls_free(e, word_at_4)
    );
}

// Typed from 006c7170
/// `LockFreeQueue<bhkRigidBody_P>::_scalar_deleting_destructor_` (Xbox PDB): the destructor
/// (`006c6680`), then `operator delete` when bit 0 of `flags` is set. Returns `this`.
pub fn scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006c_6680, dtor(e, this));
    delete_if_requested(e, this, flags);
    this
}

// Typed from 006c7560
/// The interface's retirement of a popped node: the node's value is cleared, the node is chained in
/// front of the interface's delete list (`006ecd40(node, previous head)` stores the previous head at
/// the node's `+4`), the count of retired nodes goes up, and when it reaches the queue's delete batch
/// size (`0084e3a0` on the owner) `006c7610` frees the batch.
pub fn retire_node(e: &mut Engine, this: Ptr, node: u32) {
    e.mem.set_u32(node + NODE_VAL, 0);
    let previous = e.mem.u32(this.addr() + P_DELETE_HEAD);
    e.call(TASKLET_SET_DATA, &args![node, previous]);
    e.mem.set_u32(this.addr() + P_DELETE_HEAD, node);
    let count = e.mem.u32(this.addr() + I_DELETE_COUNT).wrapping_add(1);
    e.mem.set_u32(this.addr() + I_DELETE_COUNT, count);
    let owner = e.mem.u32(this.addr() + P_OWNER);
    let batch = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner));
    if count == batch {
        e.call(QUEUE_INTERFACE_FREE_BATCH, &args![this]);
    }
}

/// The compare-and-swap of the word at `at` from `expected` to `new` (`004491c0`, the lock-free
/// family's): whether it held `expected`.
fn compare_and_swap(e: &mut Engine, at: u32, new: u32, expected: u32) -> bool {
    typed_call!(
        lockfree::FAMILY,
        0x0044_91c0,
        lockfree::node::compare_and_swap(e, Ptr::new(at), new, expected)
    )
}
