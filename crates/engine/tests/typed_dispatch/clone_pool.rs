//! `BSClonePool` (`engine_typed::scene::clone_pool`) against its translation: the pool's
//! constructor and `MakeClones`.
//!
//! The world: the log, the pool list and the pools, doubles of the scope timer, the pointer and
//! list operations, the cloning process and the clone, and the natives the pool reaches
//! (`004ee810` and `00633c90` are reached as translations here, so they are listed as plain
//! callees).

use super::*;
use engine_typed::scene::clone_pool;

const TIMER_SCOPE_CONSTRUCT: u32 = 0x0040_4eb0;
const TIMER_SCOPE_DESTROY: u32 = 0x0040_4ee0;
const POOLS_ADD: u32 = 0x005a_e3d0;
const CLONING_PROCESS_CONSTRUCT: u32 = 0x004a_d050;
const CLONING_PROCESS_DESTROY: u32 = 0x004a_d270;
const NI_OBJECT_CLONE: u32 = 0x00a5_d2c0;
const POOL_ADD_CLONE: u32 = 0x0063_1540;
const POOL_MEMBER_CLEAR: u32 = 0x004e_e920;
const HEAP_ALLOCATE: u32 = 0x0040_1000;
const POINTER_DESTRUCT: u32 = 0x0045_cec0;

/// The `typed_call!` addresses that go by address here: their direct branches run in other tests.
const BY_ADDRESS: &[u32] = &[
    0x004e_e810, // dispatch: the list node's constructor
    0x0040_4eb0, // scene: the scope timer's enter
    0x0040_4ee0, // scene: the scope timer's leave
    0x004b_0c80, // scene: the pool's constructor
    0x0063_3c90, // animation: the smart pointer's init
    0x0045_cec0, // dispatch: the smart pointer's release
    0x0068_15c0, // leaf
    0x0072_6070, // leaf
    0x0082_56d0, // leaf
];

fn world(e: &mut Engine) {
    e.map(LOG, 0x4000);
    e.register(TIMER_SCOPE_CONSTRUCT, |e, a| {
        e.mem.set_u32(LOG, a[0]);
        e.mem.set_u32(LOG + 4, a[1]);
        e.mem.set_u32(LOG + 8, a[2]);
        e.mem.set_u32(LOG + 0xc, a[3]);
        e.mem.set_u32(LOG + 0x10, a[4]);
        ret(a[0])
    });
    e.register(TIMER_SCOPE_DESTROY, |e, a| {
        e.mem.set_u32(LOG + 0x14, a[0]);
        Ret::default()
    });
    e.register(POOLS_ADD, |e, a| {
        e.mem.set_u32(LOG + 0x18, a[0]);
        e.mem.set_u32(LOG + 0x1c, e.mem.u32(a[1]));
        Ret::default()
    });
    e.register(CLONING_PROCESS_CONSTRUCT, |e, a| {
        e.mem.set_u32(LOG + 0x20, a[0]);
        e.mem.set_u32(LOG + 0x24, a[1]);
        Ret::default()
    });
    e.register(CLONING_PROCESS_DESTROY, |e, a| {
        e.mem.set_u32(LOG + 0x28, a[0]);
        Ret::default()
    });
    e.register(NI_OBJECT_CLONE, |e, a| {
        e.mem.set_u32(LOG + 0x2c, a[0]);
        e.mem.set_u32(LOG + 0x30, a[1]);
        ret(0x9000)
    });
    e.register(POOL_ADD_CLONE, |e, a| {
        e.mem.set_u32(LOG + 0x34, a[0]);
        e.mem.set_u32(LOG + 0x38, a[1]);
        Ret::default()
    });
    e.register(POOL_MEMBER_CLEAR, |e, a| {
        e.mem.set_u32(LOG + 0x3c, a[0]);
        Ret::default()
    });
    e.register(0x0063_3c90, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register_double(HEAP_ALLOCATE, |e, a| ret(e.mem.alloc(a[0])));
    e.register(POINTER_DESTRUCT, |_, _| Ret::default());
}

#[test]
fn clone_pool_construct() {
    Diff::new(entry!(0x004b_0c80, clone_pool::construct(Ptr) -> Ptr))
        .goes_by_address(BY_ADDRESS)
        .setup(|e, _| {
            world(e);
            let this = e.mem.alloc(0xc);
            e.mem.set_u32(this, 9);
            vec![this]
        })
        .goes_by_address(BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn clone_pool_make_clones() {
    Diff::new(entry!(0x004b_0910, clone_pool::make_clones(Ptr, Ptr, u32)))
        .translation_calls_plainly(&[0x004b_0c80])
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 2])])
        .setup(|e, case| {
            world(e);
            // The pool list: a node whose item is a pool or 0, its next a second node.
            let this = e.mem.alloc(8);
            let first = e.mem.alloc(0xc);
            e.mem.set_u32(first, 0x8000);
            let second = e.mem.alloc(8);
            e.mem
                .set_u32(this, if case.word(0) != 0 { first } else { 0 });
            e.mem.set_u32(this + 4, second);
            e.mem.set_u32(second, 0);
            e.mem.set_u32(second + 4, 0);
            let object = if case.word(0) == 2 { 0 } else { 0x8000 };
            vec![this, object, case.word(1)]
        })
        .goes_by_address(BY_ADDRESS)
        .run()
        .assert_same();
}
