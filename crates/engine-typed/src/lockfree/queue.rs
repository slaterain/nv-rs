//! The lock-free queue (`LockFreeQueue<T>`, Xbox PDB), the maps' sibling: as far as this family
//! reaches it. Its push and pop take the lock at +0x20 and go through the current thread's
//! interface, as the maps' locked members do ([`map::locked`]).

use super::layout::{
    HashListNode, InterfaceManager, LockFreeQueue, NodeSlot, QueueInterface, QueueNode,
};
use super::{
    field_ptr, map, node, FAMILY, OPERATOR_DELETE, OPERATOR_NEW, SCOPE_BEGIN, SCOPE_CONTEXT,
    SCOPE_END, SCOPE_MODE, SOURCE_FILE,
};
use engine_core::ptr::{Layout, Ptr};
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The name of the thread-safe structures' header, for the scope, and the line.
const HEADER_FILE: u32 = 0x0101_71a0;
const ALLOCATE_LINE: u32 = 0x95;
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
        let block = e.call(OPERATOR_NEW, &args![QueueInterface::SIZE]).u32();
        let made = if block == 0 {
            0
        } else {
            let first = index.wrapping_mul(SLOTS_PER_THREAD);
            let slots = e.get(this, LockFreeQueue::pReferencedNodes);
            let second = slots.index(first, 4).byte_add(4).cast::<NodeSlot>();
            let slots = e.get(this, LockFreeQueue::pReferencedNodes);
            let first = slots.index(first, 4);
            let made: Ptr<QueueInterface> = typed_call!(
                FAMILY,
                0x0044_cd00,
                construct_interface(e, Ptr::new(block), this, first, second)
            );
            made.addr()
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

// Typed from 0044cd00
/// A queue interface's constructor (`thiscall(queue, first slot, second slot)`, answers `this`):
/// nothing retired yet.
pub fn construct_interface(
    e: &mut Engine,
    this: Ptr<QueueInterface>,
    queue: Ptr<LockFreeQueue>,
    first_slot: Ptr<NodeSlot>,
    second_slot: Ptr<NodeSlot>,
) -> Ptr<QueueInterface> {
    e.set(this, QueueInterface::queue, queue);
    e.set(this, QueueInterface::first_slot, first_slot);
    e.set(this, QueueInterface::second_slot, second_slot);
    e.set(this, QueueInterface::retired_count, 0);
    e.set(this, QueueInterface::retired, Ptr::NULL);
    this
}

/// `NiPointer<T>` made from an object (`thiscall(holder, object)`), here with null.
const HOLDER_INIT: u32 = 0x0052_8cb0;

// Typed from 0044dfc0
/// A queue node's constructor (`thiscall`, answers `this`): no next node, its holder made empty
/// (`00528cb0` with null).
pub fn construct_node(e: &mut Engine, this: Ptr<QueueNode>) -> Ptr<QueueNode> {
    e.set(this, QueueNode::next, Ptr::NULL);
    e.call(HOLDER_INIT, &args![field_ptr(this, QueueNode::value), 0u32]);
    this
}

// Typed from 0044e4f0
/// Retires a node (`thiscall(node)`): its value released (`006f74f0` with null), the node put on
/// the retired list through its +4 word (`006ecd40`, in place) and counted; when the count reaches
/// the queue's delete batch size (`0084e3a0`), the list is scanned (`0044eed0`).
pub fn retire(e: &mut Engine, this: Ptr<QueueInterface>, node: Ptr<QueueNode>) {
    let _: u32 = typed_call!(
        crate::cell_refs::FAMILY,
        0x006f_74f0,
        crate::cell_refs::queue::task_pointer_assign(
            e,
            field_ptr(node, QueueNode::value).addr(),
            0u32
        )
    );
    let head = e.get(this, QueueInterface::retired);
    e.set(node, QueueNode::value, head.addr());
    e.set(this, QueueInterface::retired, node);
    let count = e.get(this, QueueInterface::retired_count).wrapping_add(1);
    e.set(this, QueueInterface::retired_count, count);
    let queue = e.get(this, QueueInterface::queue);
    let batch = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, queue));
    if e.get(this, QueueInterface::retired_count) == batch {
        typed_call!(FAMILY, 0x0044_eed0, scan_retired(e, this));
    }
}

/// The line the scan names in its scope.
const SCAN_LINE: u32 = 0xd0;
/// A retired node's deleting destructor (`thiscall(flags)`), with 1.
const NODE_DELETE_FLAGS: u32 = 1;

// Typed from 0044eed0
/// The scan of the nodes this thread retired (`thiscall`), in a memory-context scope: a copy of all
/// threads' referenced-node slots (two a thread, the thread count from `0044f3e0`; `operator new`
/// of all ones when the size overflows, `memcpy`), then each node taken off the retired list
/// (`00726070`, in place): one a slot still names goes back on a new list, counted; the others are
/// cut loose (`006ecd40` with null, in place) and deleted (`0044ed50` with 1) unless null. The copy is
/// freed, and the new list and its count replace the old.
pub fn scan_retired(e: &mut Engine, this: Ptr<QueueInterface>) {
    e.with_stack(4, |e, scope| {
        e.call(
            SCOPE_BEGIN,
            &args![scope, SCOPE_CONTEXT, SCOPE_MODE, SOURCE_FILE, SCAN_LINE],
        );
        let queue = e.get(this, QueueInterface::queue);
        let threads = typed_call!(FAMILY, 0x0044_f3e0, thread_count(e, queue));
        let slots = threads << 1;
        let bytes = slots.saturating_mul(NodeSlot::SIZE);
        let copy: Ptr<NodeSlot> = Ptr::new(e.call(OPERATOR_NEW, &args![bytes]).u32());
        let queue = e.get(this, QueueInterface::queue);
        let referenced = e.get(queue, LockFreeQueue::pReferencedNodes);
        let _: Ptr = typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crate::crt::mem::memcpy_wrapper(e, copy.cast(), referenced.cast(), slots << 2)
        );
        let mut kept: Ptr<QueueNode> = Ptr::NULL;
        let mut kept_count = 0u32;
        while !e.get(this, QueueInterface::retired).is_null() {
            let node = e.get(this, QueueInterface::retired);
            let next = Ptr::new(e.get(node, QueueNode::value));
            e.set(this, QueueInterface::retired, next);
            let mut named = false;
            let mut i = 0u32;
            while i < slots {
                if node.addr() == e.get(copy.index(i, NodeSlot::SIZE), NodeSlot::node).addr() {
                    named = true;
                    break;
                }
                i += 1;
            }
            if named {
                e.set(node, QueueNode::value, kept.addr());
                kept = node;
                kept_count = kept_count.wrapping_add(1);
            } else {
                e.set(node, QueueNode::value, 0);
                if !node.is_null() {
                    let _: Ptr<HashListNode> = typed_call!(
                        FAMILY,
                        0x0044_ed50,
                        node::delete(e, node.cast(), NODE_DELETE_FLAGS)
                    );
                }
            }
        }
        e.call(OPERATOR_DELETE, &args![copy]);
        e.set(this, QueueInterface::retired, kept);
        e.set(this, QueueInterface::retired_count, kept_count);
        e.call(SCOPE_END, &args![scope]);
    });
}

// Typed from 0044f3e0
/// How many threads may have an interface to the queue (`thiscall`): `00559450` on its interface
/// manager, the manager's first word.
pub fn thread_count(e: &mut Engine, this: Ptr<LockFreeQueue>) -> u32 {
    let manager = e.get(this, LockFreeQueue::pInterfaceManager);
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, manager))
}

// Typed from 0044f400
/// A queue interface's destructor (`thiscall`): scans (`0044eed0`) until nothing is left retired.
pub fn destroy_interface(e: &mut Engine, this: Ptr<QueueInterface>) {
    while e.get(this, QueueInterface::retired_count) != 0 {
        typed_call!(FAMILY, 0x0044_eed0, scan_retired(e, this));
    }
}

// Typed from 0044f3b0
/// A queue interface's deleting destructor (`thiscall(flags)`, answers `this`):
/// [`destroy_interface`], then the interface freed when bit 0 of `flags` is set.
pub fn delete_interface(
    e: &mut Engine,
    this: Ptr<QueueInterface>,
    flags: u32,
) -> Ptr<QueueInterface> {
    typed_call!(FAMILY, 0x0044_f400, destroy_interface(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

/// The queue's lock (as the map's, at +0x20; `thiscall(lock, 0)` .. `thiscall(lock)`).
const QUEUE_LOCK: u32 = 0x20;
/// The line the clear names in its scope.
const CLEAR_LINE: u32 = 0x115;
/// The deleting destructors' flags: free the block too.
const DELETE_FLAGS: u32 = 1;
/// The size of a queue's interface manager.
const MANAGER_SIZE: u32 = 0x10;

// Typed from 0044e170
/// Empties the queue (`thiscall(keep empty)`), under its lock and in a memory-context scope: the
/// interface manager deleted (`0044ed20` with 1) after its thread count is read (`00559450`), its
/// field and the count cleared, and every node from the head on released (`006f74f0` with null) and
/// deleted (`0044ed50` with 1). Unless `keep_empty`, a new empty node (`0044dfc0`) becomes head and
/// tail, and a new manager (`006c73b0`) for as many threads; a failed allocation leaves null.
pub fn clear(e: &mut Engine, this: Ptr<LockFreeQueue>, keep_empty: bool) {
    let lock = this.addr() + QUEUE_LOCK;
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(e, Ptr::new(lock), 0u32)
    );
    e.with_stack(4, |e, scope| {
        e.call(
            SCOPE_BEGIN,
            &args![scope, SCOPE_CONTEXT, SCOPE_MODE, SOURCE_FILE, CLEAR_LINE],
        );
        let manager = e.get(this, LockFreeQueue::pInterfaceManager);
        let threads = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, manager));
        let manager: Ptr<InterfaceManager> =
            Ptr::new(e.get(this, LockFreeQueue::pInterfaceManager));
        if !manager.is_null() {
            let _: Ptr<InterfaceManager> = typed_call!(
                FAMILY,
                0x0044_ed20,
                super::manager::delete_queue_manager(e, manager, DELETE_FLAGS)
            );
        }
        e.set(this, LockFreeQueue::pInterfaceManager, 0);
        e.set(this, LockFreeQueue::iCount, 0);
        while e.get(this, LockFreeQueue::pHead) != 0 {
            let head: Ptr<QueueNode> = Ptr::new(e.get(this, LockFreeQueue::pHead));
            let next = e.get(head, QueueNode::next);
            let _: u32 = typed_call!(
                crate::cell_refs::FAMILY,
                0x006f_74f0,
                crate::cell_refs::queue::task_pointer_assign(
                    e,
                    field_ptr(head, QueueNode::value).addr(),
                    0u32
                )
            );
            let node: Ptr<HashListNode> = Ptr::new(e.get(this, LockFreeQueue::pHead));
            if !node.is_null() {
                let _: Ptr<HashListNode> =
                    typed_call!(FAMILY, 0x0044_ed50, node::delete(e, node, DELETE_FLAGS));
            }
            e.set(this, LockFreeQueue::pHead, next.addr());
        }
        if !keep_empty {
            let block: Ptr<QueueNode> =
                Ptr::new(e.call(OPERATOR_NEW, &args![QueueNode::SIZE]).u32());
            let node = if block.is_null() {
                block
            } else {
                typed_call!(FAMILY, 0x0044_dfc0, construct_node(e, block))
            };
            e.set(this, LockFreeQueue::pHead, node.addr());
            let head = e.get(this, LockFreeQueue::pHead);
            e.set(this, LockFreeQueue::pTail, head);
            let block: Ptr<InterfaceManager> =
                Ptr::new(e.call(OPERATOR_NEW, &args![MANAGER_SIZE]).u32());
            let made = if block.is_null() {
                block
            } else {
                typed_call!(
                    FAMILY,
                    0x006c_73b0,
                    super::manager::construct(e, block, threads)
                )
            };
            e.set(this, LockFreeQueue::pInterfaceManager, made.addr());
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_fba0,
            crate::dispatch::refs::unlock(e, Ptr::new(lock))
        );
        e.call(SCOPE_END, &args![scope]);
    });
}
