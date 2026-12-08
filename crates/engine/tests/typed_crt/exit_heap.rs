//! `__onexit`, the exit and heap locks' helpers, `_V6_HeapAlloc`, `__callnewh` and the vector
//! destructor's `__finally` block (`engine_typed::crt::exit_heap`), each against its translation.
//!
//! What stands in, besides the family's [`world`]: the critical-section imports the family's
//! `_lock` and `_unlock` reach (the lock table's sections all set up), the exit table's pointers,
//! `_msize` and `__realloc_crt` of `__onexit_nolock`'s tests ([`runtime::onexit_world`]), the
//! small-block heap's stand-ins ([`sbh::heap_world`]), the new handler and the vector's destructor,
//! each logging its words; the destructor runs under the family's `__ArrayUnwind`.

use super::runtime::{onexit_world, ONEXIT_FUNCTION, ONEXIT_INPUTS};
use super::sbh::{heap_world, lock_world};
use super::*;
use engine_typed::crt::exit_heap;

/// The new handler, and the word that says what it answers.
const HANDLER: u32 = 0x0400_0400;
const HANDLER_ANSWER: u32 = OUT + 0x800;
/// `__sbh_threshold` and the encoded new handler.
const THRESHOLD: u32 = 0x0127_0938;
const NEW_HANDLER: u32 = 0x0127_072c;

/// The world of a function of no arguments that only takes or gives back a lock.
fn locks(e: &mut Engine, _: &Case) -> Vec<u32> {
    world(e);
    lock_world(e);
    vec![]
}

#[test]
fn lock_exit() {
    Diff::new(entry!(0x00ec_ccc1, exit_heap::lock_exit()))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(locks)
        .run()
        .assert_same();
}

#[test]
fn unlock_exit() {
    Diff::new(entry!(0x00ec_ccca, exit_heap::unlock_exit()))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(locks)
        .run()
        .assert_same();
}

#[test]
fn onexit_finally() {
    Diff::new(entry!(0x00ec_6589, exit_heap::onexit_finally()))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(locks)
        .run()
        .assert_same();
}

/// Every table `__onexit_nolock`'s test builds (empty, with room, full and growing by its size or
/// by 0x800, the reallocation failing once or twice, the end below the start, byte counts at the
/// limits whose sums wrap), under the exit lock.
#[test]
fn onexit() {
    Diff::new(entry!(0x00ec_6553, exit_heap::onexit(u32) -> u32))
        .common()
        .inputs(&ONEXIT_INPUTS)
        .max_cases(200)
        .setup(|e, case| {
            onexit_world(e, case);
            lock_world(e);
            vec![ONEXIT_FUNCTION]
        })
        .run()
        .assert_same();
}

#[test]
fn heap_alloc_finally() {
    Diff::new(entry!(0x00ec_d1be, exit_heap::heap_alloc_finally()))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(locks)
        .run()
        .assert_same();
}

/// Sizes at, below and above each threshold (unsigned), on an empty heap.
#[test]
fn v6_heap_alloc() {
    Diff::new(entry!(0x00ec_d178, exit_heap::v6_heap_alloc(u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0, 0x10, 0x3f8, 0x3f9, 0xffff_ffff]),
            Input::Of(&[0x3f8, 0, 0x8000_0000]),
        ])
        .setup(|e, case| {
            heap_world(e);
            lock_world(e);
            e.mem.set_u32(THRESHOLD, case.word(1));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// No handler, and one answering 0 or not.
#[test]
fn callnewh() {
    Diff::new(entry!(0x00ed_e20b, exit_heap::callnewh(u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0x20, 0]),
            Input::Of(&[HANDLER, 0]),
            Input::Of(&[1, 0, 0x100]),
        ])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(NEW_HANDLER, case.word(1));
            e.mem.set_u32(HANDLER_ANSWER, case.word(2));
            e.register(HANDLER, |e, a| {
                log(e, 0x0400, a[0]);
                ret(e.mem.u32(HANDLER_ANSWER))
            });
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// A loop that finished, and one that didn't.
#[test]
fn eh_vector_destructor_finally() {
    Diff::new(entry!(
        0x00ec_6019,
        exit_heap::eh_vector_destructor_finally(u32, u32, u32, u32, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1, 5]),
        Input::Of(&[OUT]),
        Input::Of(&[4, 0x10]),
        Input::Of(&[3, 0]),
        Input::Of(&[0x0400_0410]),
    ])
    .setup(|e, case| {
        world(e);
        e.register(0x0400_0410, |e, a| {
            log(e, 0x0410, a[0]);
            ret(0)
        });
        case.words()
    })
    .run()
    .assert_same();
}
