//! The differential test of every typed function of the lock-free map family
//! (`engine_typed::lockfree`) against its translation: here because the translations live in the part
//! crates, and this crate registers them all. Each test builds a real map in guest memory (buckets of
//! sorted nodes, an interface manager, an interface with its node slots, counted values), and runs
//! translation and typed version on it.
//!
//! What stands in: the map's virtual functions (its vtable points at test functions past `.text`),
//! the TLS slot (a guest word), and the map's lock (its entry and exit do nothing here; they are
//! still called, and the calls compare).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::forms::{queued_maps, FORMS};
use engine_typed::lockfree::{
    self, holder, iface, instances, library, manager, map, node, queue, string_map, task_map,
};
use engine_typed::{ai, crt};
use std::cell::Cell;
use std::rc::Rc;

/// The scene family's functions these tests reach through `typed_call!`: their own tests run them,
/// so here they go by address.
const NATIVES_BY_ADDRESS: &[u32] = &[0x004b_0460];

/// Where the test's map functions are registered: past `.text`, one per vtable slot.
const VT_FN: u32 = 0x00ff_1000;
/// The words the stand-ins read, at fixed guest addresses: the interface `AllocateInterface`
/// answers, the TLS slot's value.
const WORLD: u32 = 0x0300_0000;
const W_FACE: u32 = WORLD;
const W_TLS: u32 = WORLD + 4;

/// The map lock's entry and exit, the import slots of `TlsGetValue` and `TlsSetValue`.
const LOCK_ENTER: u32 = 0x0040_fbf0;
const LOCK_LEAVE: u32 = 0x0040_fba0;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const TLS_SET_VALUE: u32 = 0x00fd_f04c;
const TLS_ALLOC: u32 = 0x00fd_f048;
const TLS_FREE: u32 = 0x00fd_f050;
const COMPARE_EXCHANGE: u32 = 0x00fd_f1bc;
const INCREMENT: u32 = 0x00fd_f1c0;
const DECREMENT: u32 = 0x00fd_f1c4;
const CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;

/// The helpers the translations call by address that the typed versions do in place (a typed
/// callee too, so these go at every depth): the marked-pointer and iterator-flag helpers, the empty
/// function, the word getters, the slot release, the list links, the interface getter, the base
/// constructors and destructor, the TLS and bucket getters.
const INLINED: &[u32] = &[
    0x0040_fbe0,
    0x0044_b4b0,
    0x0044_d7f0,
    0x0044_ddc0,
    0x0044_de20,
    0x0044_de40,
    0x0044_de80,
    0x0044_dec0,
    0x0044_df00,
    0x0044_df20,
    0x0044_dff0,
    0x0044_e010,
    0x0044_edb0,
    0x0044_ee20,
    0x0044_f3e0,
    0x0052_9000,
    0x0053_7e90,
    0x0055_9450,
    0x0066_65a0,
    0x006e_bde0,
    0x006e_cba0,
    0x006e_cd40,
    0x0072_6070,
    0x0092_c870,
    0x0096_a2d0,
];

/// The other families' natives the lock-free code calls with `typed_call!` (the C runtime's, the
/// cell references' counted pointers, dispatch's lock and decrement): by address here, each run
/// by its own family's tests.
const OTHER_FAMILIES: &[u32] = &[
    0x0040_1460,
    0x0040_19a0,
    0x0040_fba0,
    0x0040_fbf0,
    0x0044_cbf0,
    0x006f_74f0,
    0x0092_c870,
    0x00ec_78f1,
    0x00ec_79a1,
    0x00ec_7c66,
];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// The memory-context scope's object (4 bytes: the context it keeps) compared as a local: a typed
/// version keeps it alone in its frame, some translations beside other locals. The constructor
/// (`00404eb0`) hands it on as `this` to `00404f00` and the destructor (`00404ee0`) to `00404f70`,
/// their CALLs in the exe. The scene family types all four, so the constructor and destructor reach
/// them by address on both sides (translation and typed), and those calls' first words name the
/// same local.
trait ScopeLocal {
    fn scope_local(self) -> Diff;
}

impl ScopeLocal for Diff {
    fn scope_local(self) -> Diff {
        self.local_at(0x0040_4eb0, 0, 4)
            .local_at(0x0040_4f00, 0, 4)
            .local_at(0x0040_4ee0, 0, 4)
            .local_at(0x0040_4f70, 0, 4)
    }
}

/// A map in guest memory, as the game builds one.
#[allow(dead_code)]
#[derive(Clone, Copy)]
struct World {
    map: u32,
    manager: u32,
    face: u32,
    buckets: u32,
    refs: u32,
    /// A counted object no node holds.
    spare: u32,
}

const NUM_BUCKETS: u32 = 4;

/// The most calls one run makes here is a few hundred: a version that loops stops at this many.
const MAX_CALLS: usize = 5_000;

/// The interlocked compare-exchange (`0043b460`, the dispatch family's): by address here, so the
/// import it calls stands in and a test can make a swap fail ([`fail_cas`]).
const COMPARE_EXCHANGE_BODY: u32 = 0x0043_b460;

/// What nearly every Diff here names, leaves out and limits.
trait LockfreeCase {
    fn lockfree_case(self) -> Diff;
}

impl LockfreeCase for Diff {
    fn lockfree_case(self) -> Diff {
        self.family(&lockfree::LOCKFREE)
            .family(&leaf::LEAVES)
            .ignore_calls(INLINED)
            .max_calls(MAX_CALLS)
            .goes_by_address(&[COMPARE_EXCHANGE_BODY])
            .goes_by_address(OTHER_FAMILIES)
    }
}

/// A counted object with a do-nothing deleting destructor.
fn ref_object(e: &mut Engine, count: u32) -> u32 {
    let vt = e.mem.alloc(8);
    e.mem.set_u32(vt, VT_FN + 0x80);
    let p = e.mem.alloc(0xc);
    e.mem.set_u32(p, vt);
    e.mem.set_u32(p + 8, count);
    p
}

/// A node with `key` and a counted value, linked to `next`.
fn node(e: &mut Engine, key: u32, next: u32) -> u32 {
    let value = ref_object(e, 3);
    let n = e.mem.alloc(0xc);
    e.mem.set_u32(n, key);
    e.mem.set_u32(n + 4, value);
    e.mem.set_u32(n + 8, next);
    n
}

/// The map's virtual functions, as the test's map answers them.
fn register_map_functions(e: &mut Engine) {
    // AllocateInterface(index): the world's interface.
    e.register(VT_FN + 0x04, |e, _| ret(e.mem.u32(W_FACE)));
    // The bucket of a key (two words, the key twice).
    e.register(VT_FN + 0x24, |e, a| {
        let buckets = e.mem.u32(a[0] + 8);
        ret(a[1] % buckets.max(1))
    });
    // A key for a new node (key, value): the key.
    e.register(VT_FN + 0x2c, |_, a| ret(a[1]));
    // Copies a key to `*out`. Key 7 is a node another thread deletes meanwhile: the copy unlinks it.
    e.register(VT_FN + 0x30, |e, a| {
        if a[1] == 7 {
            let buckets = e.mem.u32(a[0] + 0xc);
            let head = e.mem.u32(buckets + 3 * 4) & !1;
            let next = e.mem.u32(head + 8) & !1;
            e.mem.set_u32(buckets + 3 * 4, next);
        }
        e.mem.set_u32(a[2], a[1]);
        ret(0)
    });
    // The search stops at a node whose key is not below the one looked for.
    e.register(VT_FN + 0x34, |_, a| ret(u32::from(a[1] >= a[2])));
    // Equal keys.
    e.register(VT_FN + 0x38, |_, a| ret(u32::from(a[1] == a[2])));
    // IncrementCount, DecrementCount.
    e.register(VT_FN + 0x3c, |e, a| {
        let n = e.mem.u32(a[0] + 0x18);
        e.mem.set_u32(a[0] + 0x18, n.wrapping_add(1));
        ret(0)
    });
    e.register(VT_FN + 0x40, |e, a| {
        let n = e.mem.u32(a[0] + 0x18);
        e.mem.set_u32(a[0] + 0x18, n.wrapping_sub(1));
        ret(0)
    });
    // A counted object's deleting destructor.
    e.register(VT_FN + 0x80, |_, a| ret(a[0]));
    // A key's release when its node is deleted.
    e.register(VT_FN + 0x28, |_, _| ret(0));
    // The interlocked imports and TLS allocation, as Windows answers them on one thread.
    e.register(COMPARE_EXCHANGE, |e, a| {
        let old = e.mem.u32(a[0]);
        if old == a[2] {
            e.mem.set_u32(a[0], a[1]);
        }
        ret(old)
    });
    e.register(INCREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(DECREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(TLS_ALLOC, |_, _| ret(7));
    e.register(TLS_FREE, |_, _| ret(1));
    e.register(CURRENT_THREAD_ID, |_, _| ret(0x1234));
    e.register(LOCK_ENTER, |_, _| ret(0));
    e.register(LOCK_LEAVE, |_, _| ret(0));
    e.register(TLS_GET_VALUE, |e, _| ret(e.mem.u32(W_TLS)));
    e.register(TLS_SET_VALUE, |e, a| {
        e.mem.set_u32(W_TLS, a[1]);
        ret(1)
    });
}

/// The world: buckets 0 empty, 1 = [1, 5], 2 = [2], 3 = [7 (deleted, unlinked by the copy), 11].
/// The interface is the thread's (the TLS slot holds it) when `tls_set`.
fn world(e: &mut Engine, tls_set: bool) -> World {
    register_map_functions(e);
    e.map(WORLD, 0x1000);
    let vt = e.mem.alloc(0x48);
    for slot in (0..0x48).step_by(4) {
        e.mem.set_u32(vt + slot, VT_FN + slot);
    }
    let map = e.mem.alloc(0x40);
    e.mem.set_u32(map, vt);
    let refs = e.mem.alloc(3 * 2 * 4);
    e.mem.set_u32(map + 4, refs);
    e.mem.set_u32(map + 8, NUM_BUCKETS);
    let buckets = e.mem.alloc(NUM_BUCKETS * 4);
    e.mem.set_u32(map + 0xc, buckets);
    e.mem.set_u32(map + 0x10, 100);
    let manager = e.mem.alloc(0x10);
    e.mem.set_u32(map + 0x14, manager);
    e.mem.set_u32(map + 0x18, 5);
    // Buckets.
    let five = node(e, 5, 0);
    let one = node(e, 1, five);
    e.mem.set_u32(buckets + 4, one);
    let two = node(e, 2, 0);
    e.mem.set_u32(buckets + 8, two);
    let eleven = node(e, 11, 0);
    let seven = node(e, 7, eleven | 1);
    e.mem.set_u32(buckets + 12, seven);
    // The interface manager: two threads, TLS slot 5.
    e.mem.set_u32(manager, 2);
    e.mem.set_u32(manager + 4, 5);
    let entries = e.mem.alloc(16);
    e.mem.set_u32(manager + 8, entries);
    e.mem.set_u32(manager + 0xc, 1);
    // The interface of thread 0.
    let face = e.mem.alloc(0x24);
    e.mem.set_u32(face, map);
    e.mem.set_u32(face + 4, refs);
    e.mem.set_u32(face + 8, refs + 4);
    e.mem.set_u32(face + 0xc, refs + 8);
    e.mem.set_u32(W_FACE, face);
    e.mem.set_u32(W_TLS, if tls_set { face } else { 0 });
    let spare = ref_object(e, 2);
    World {
        map,
        manager,
        face,
        buckets,
        refs,
        spare,
    }
}

/// A holder (a one-word slot) holding `object`.
fn holder_of(e: &mut Engine, object: u32) -> u32 {
    let h = e.mem.alloc(4);
    e.mem.set_u32(h, object);
    h
}

/// The world's key compare (slot +0x38), except that a node found equal is marked deleted at once,
/// as another thread's remove right after the search found it would: a find then takes the value
/// and answers 0.
fn mark_on_equal(e: &mut Engine) {
    e.register(VT_FN + 0x38, |e, a| {
        let equal = a[1] == a[2];
        if equal {
            let buckets = e.mem.u32(a[0] + 0xc);
            let count = e.mem.u32(a[0] + 8).max(1);
            let mut n = e.mem.u32(buckets + (a[2] % count) * 4) & !1;
            while n != 0 {
                let next = e.mem.u32(n + 8);
                if e.mem.u32(n) == a[2] {
                    e.mem.set_u32(n + 8, next | 1);
                    break;
                }
                n = next & !1;
            }
        }
        ret(u32::from(equal))
    });
}

/// Where [`fail_cas`] keeps which compare-and-swap fails and how many it has seen.
const FAIL_AT: u32 = WORLD + 8;

/// The interlocked compare-exchange as Windows answers it on one thread, except that call number
/// `nth` (0: none) fails, as when another thread changed the word first: the word is left and the
/// answer is not what the caller expected.
fn fail_cas(e: &mut Engine, nth: u32) {
    e.mem.set_u32(FAIL_AT, nth);
    e.mem.set_u32(FAIL_AT + 4, 0);
    e.register(COMPARE_EXCHANGE, |e, a| {
        let seen = e.mem.u32(FAIL_AT + 4) + 1;
        e.mem.set_u32(FAIL_AT + 4, seen);
        let old = e.mem.u32(a[0]);
        if seen == e.mem.u32(FAIL_AT) {
            return ret(a[2].wrapping_add(4));
        }
        if old == a[2] {
            e.mem.set_u32(a[0], a[1]);
        }
        ret(old)
    });
}

/// The comparisons of the functions with copies at other addresses, shared by the original and its
/// copies.
trait Cases {
    fn destructor_case(self) -> Diff;
    fn deleting_case(self) -> Diff;
    fn assign_case(self) -> Diff;
    fn iterate_words_case(self) -> Diff;
    fn map_find_case(self) -> Diff;
    fn remove_from_bucket_case(self) -> Diff;
    fn scan_deleted_case(self) -> Diff;
    fn search_case(self) -> Diff;
}

impl Cases for Diff {
    // The forms family's scalar deleting destructors of the maps (`0044d8c0` to `0044dce0`): the
    // destructor case with the flags word (bit 0 frees the block), the forms family named with the
    // lock-free family, so each runs the lock-free body it names, as in play.
    fn deleting_case(self) -> Diff {
        self.lockfree_case()
            .family(&FORMS)
            .translation_calls_plainly(&[0x0066_65c0, 0x0052_9300, 0x0052_9330, 0x0052_93c0])
            .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 0x8000_0000, 0xffff_ffff])])
            .setup(|e, case| {
                let w = world(e, true);
                if case.word(0) == 0 {
                    e.mem.set_u32(w.map + 0x14, 0);
                }
                for k in 0..NUM_BUCKETS {
                    e.mem.set_u32(w.buckets + k * 4, 0);
                }
                vec![w.map, case.word(1)]
            })
    }

    // With an interface manager or none.
    fn destructor_case(self) -> Diff {
        self.lockfree_case()
            // The translations empty the map through functions that call the manager's and the
            // interfaces' destructor bodies as plain Rust calls.
            .translation_calls_plainly(&[0x0066_65c0, 0x0052_9300, 0x0052_9330, 0x0052_93c0])
            .inputs(&[Input::Flag])
            .setup(|e, case| {
                let w = world(e, true);
                if case.word(0) == 0 {
                    e.mem.set_u32(w.map + 0x14, 0);
                }
                // The destructor puts the real map's vtable in place, whose functions these engines
                // don't map: so no node to delete through it, the buckets empty.
                for k in 0..NUM_BUCKETS {
                    e.mem.set_u32(w.buckets + k * 4, 0);
                }
                vec![w.map]
            })
    }

    // 0: null, 1: one object, 2: another.
    fn assign_case(self) -> Diff {
        self.lockfree_case()
            .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
            .setup(|e, case| {
                let w = world(e, true);
                let other = ref_object(e, 7);
                let pick = |k: u32| match k {
                    0 => 0,
                    1 => w.spare,
                    _ => other,
                };
                let this = holder_of(e, pick(case.word(0)));
                let from = holder_of(e, pick(case.word(1)));
                vec![this, from]
            })
    }

    fn iterate_words_case(self) -> Diff {
        self.lockfree_case()
            .inputs(&[
                Input::Of(&[0, 1, 2, 3]),
                Input::Of(&[0, 1, 2]),
                Input::Of(&[1, 2, 5]),
                Input::Flag,
            ])
            .setup(|e, case| {
                let w = world(e, true);
                let it = e.mem.alloc(0x10);
                e.mem.set_u32(it + 4, case.word(0));
                e.mem.set_u32(it + 8, case.word(2));
                e.mem.set_u8(it + 0xc, case.word(1) as u8);
                let key_out = e.mem.alloc(4);
                let value_out = e.mem.alloc(4);
                vec![w.map, it, key_out, value_out, case.word(3)]
            })
    }

    fn map_find_case(self) -> Diff {
        self.lockfree_case()
            .inputs(&[Input::Of(KEYS), Input::Flag])
            .setup(|e, case| {
                let w = world(e, case.word(1) != 0);
                let value_out = holder_of(e, 0);
                vec![w.map, case.word(0), value_out]
            })
    }

    fn remove_from_bucket_case(self) -> Diff {
        self.lockfree_case()
            .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(KEYS), Input::Flag])
            .setup(|e, case| {
                let w = world(e, true);
                if case.word(2) != 0 {
                    e.mem.set_u32(w.face + 0x20, 99);
                }
                vec![w.face, case.word(0), case.word(1)]
            })
    }

    // A waiting list of three nodes; none, the middle one, or all named by a referenced-node slot.
    fn scan_deleted_case(self) -> Diff {
        self.lockfree_case()
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, case| {
                let w = world(e, true);
                let third = node(e, 40, 0);
                let second = node(e, 41, 0);
                let first = node(e, 42, 0);
                // Linked through their value words, as the retirement links them.
                e.mem.set_u32(first + 4, second);
                e.mem.set_u32(second + 4, third);
                e.mem.set_u32(third + 4, 0);
                e.mem.set_u32(w.face + 0x1c, first);
                e.mem.set_u32(w.face + 0x20, 3);
                match case.word(0) {
                    1 => e.mem.set_u32(w.refs + 4, second),
                    2 => {
                        e.mem.set_u32(w.refs, first);
                        e.mem.set_u32(w.refs + 12, second);
                        e.mem.set_u32(w.refs + 20, third);
                    }
                    _ => {}
                }
                vec![w.face]
            })
    }

    // Every bucket and key; with the interface's waiting list one short of a full batch, or not, so
    // the retirement of the deleted node in bucket 3 also scans.
    fn search_case(self) -> Diff {
        self.lockfree_case()
            .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(KEYS), Input::Flag])
            .setup(|e, case| {
                let w = world(e, true);
                if case.word(2) != 0 {
                    e.mem.set_u32(w.face + 0x20, 99);
                }
                vec![w.face, case.word(0), case.word(1)]
            })
    }
}

#[test]
fn holder_assign() {
    Diff::new(entry!(0x0092_c820, holder::assign(Ptr<_>, Ptr<_>) -> Ptr))
        .assign_case()
        .run()
        .assert_same();
}

#[test]
fn interface_for_thread() {
    // The TLS slot holds the interface, or not (then one is made: within the limit or past it).
    Diff::new(entry!(
        0x0044_d5c0,
        manager::interface_for_thread(Ptr<_>, Ptr<_>) -> Ptr
    ))
    .lockfree_case()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, case| {
        let w = world(e, case.word(0) != 0);
        e.mem.set_u32(w.manager + 0xc, case.word(1));
        vec![w.manager, w.map]
    })
    .run()
    .assert_same();
}

#[test]
fn make_interface() {
    Diff::new(entry!(
        0x0044_e3a0,
        manager::make_interface(Ptr<_>, Ptr<_>) -> Ptr
    ))
    .lockfree_case()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let w = world(e, false);
        e.mem.set_u32(w.manager + 0xc, case.word(0));
        e.mem.set_u32(w.manager, case.word(1));
        vec![w.manager, w.map]
    })
    .run()
    .assert_same();
}

#[test]
fn first_in_bucket() {
    // Bucket 0 empty, 1 and 2 with nodes, 3 with a node deleted meanwhile; the value holder empty,
    // holding the node's value, or another object.
    Diff::new(entry!(
        0x0044_e550,
        iface::first_in_bucket(Ptr<_>, u32, Ptr<_>, Ptr<_>) -> bool
    ))
    .lockfree_case()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let w = world(e, true);
        let key_out = e.mem.alloc(4);
        let bucket = case.word(0);
        let head = e.mem.u32(w.buckets + bucket * 4);
        let held = match case.word(1) {
            0 => 0,
            1 if head != 0 => e.mem.u32(head + 4),
            _ => w.spare,
        };
        let value_out = holder_of(e, held);
        vec![w.face, bucket, key_out, value_out]
    })
    .run()
    .assert_same();
}

#[test]
fn iterate() {
    // The iterator at each bucket, with no last key, a last key, or at its end; the last key one of
    // the map's or none; keep going or not.
    Diff::new(entry!(
        0x0044_b8d0,
        map::iterate(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, u8) -> bool
    ))
    .lockfree_case()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[1, 2, 5]),
        Input::Flag,
    ])
    .setup(|e, case| {
        let w = world(e, true);
        let it = e.mem.alloc(0x10);
        e.mem.set_u32(it + 4, case.word(0));
        e.mem.set_u32(it + 8, case.word(2));
        e.mem.set_u8(it + 0xc, case.word(1) as u8);
        let key_out = e.mem.alloc(4);
        let value_out = holder_of(e, 0);
        vec![w.map, it, key_out, value_out, case.word(3)]
    })
    .run()
    .assert_same();
}

/// The keys looked for: below, at and past each node of each bucket.
const KEYS: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 11, 12];

#[test]
fn search() {
    Diff::new(entry!(0x0052_9030, iface::search(Ptr<_>, u32, u32) -> u32))
        .search_case()
        .run()
        .assert_same();
}

#[test]
fn search_string_map() {
    Diff::new(entry!(
        0x0066_62a0,
        iface::search_string_map(Ptr<_>, u32, u32) -> u32
    ))
    .search_case()
    .run()
    .assert_same();
}

#[test]
fn retire() {
    // The waiting list empty or not; the count well below, one short of, or past the batch.
    Diff::new(entry!(0x0052_92a0, iface::retire(Ptr<_>, Ptr<_>)))
        .lockfree_case()
        .inputs(&[Input::Flag, Input::Of(&[0, 99, 100])])
        .setup(|e, case| {
            let w = world(e, true);
            // The deleted node of bucket 3, unlinked.
            let seven = e.mem.u32(w.buckets + 12);
            let eleven = e.mem.u32(seven + 8) & !1;
            e.mem.set_u32(w.buckets + 12, eleven);
            if case.word(0) != 0 {
                let earlier = node(e, 30, 1);
                e.mem.set_u32(earlier + 4, 0);
                e.mem.set_u32(w.face + 0x1c, earlier);
            }
            e.mem.set_u32(w.face + 0x20, case.word(1));
            vec![w.face, seven]
        })
        .run()
        .assert_same();
}

#[test]
fn next_in_bucket() {
    // Every bucket and key; the value holder empty or holding another object.
    Diff::new(entry!(
        0x0044_e680,
        iface::next_in_bucket(Ptr<_>, u32, Ptr<_>, Ptr<_>) -> bool
    ))
    .lockfree_case()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(KEYS), Input::Flag])
    .setup(|e, case| {
        let w = world(e, true);
        let key = e.mem.alloc(4);
        e.mem.set_u32(key, case.word(1));
        let held = if case.word(2) != 0 { w.spare } else { 0 };
        let value_out = holder_of(e, held);
        vec![w.face, case.word(0), key, value_out]
    })
    .run()
    .assert_same();
}

#[test]
fn remove_from_bucket() {
    Diff::new(entry!(
        0x0052_8ce0,
        iface::remove_from_bucket(Ptr<_>, u32, u32) -> bool
    ))
    .remove_from_bucket_case()
    .run()
    .assert_same();
}

#[test]
fn remove_from_bucket_string_map() {
    Diff::new(entry!(
        0x0066_6080,
        iface::remove_from_bucket_string_map(Ptr<_>, u32, u32) -> bool
    ))
    .remove_from_bucket_case()
    .run()
    .assert_same();
}

#[test]
fn remove() {
    Diff::new(entry!(0x0052_8bb0, iface::remove(Ptr<_>, u32) -> bool))
        .lockfree_case()
        .inputs(&[Input::Of(KEYS), Input::Flag])
        .setup(|e, case| {
            let w = world(e, true);
            if case.word(1) != 0 {
                e.mem.set_u32(w.face + 0x20, 99);
            }
            vec![w.face, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn first_word_in_bucket() {
    Diff::new(entry!(
        0x0044_ea60,
        iface::first_word_in_bucket(Ptr<_>, u32, Ptr<_>, Ptr<_>) -> bool
    ))
    .lockfree_case()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let w = world(e, true);
        let key_out = e.mem.alloc(4);
        let value_out = e.mem.alloc(4);
        e.mem.set_u32(value_out, 0x5a5a_5a5a);
        vec![w.face, case.word(0), key_out, value_out]
    })
    .run()
    .assert_same();
}

#[test]
fn next_word_in_bucket() {
    Diff::new(entry!(
        0x0044_eb80,
        iface::next_word_in_bucket(Ptr<_>, u32, Ptr<_>, Ptr<_>) -> bool
    ))
    .lockfree_case()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(KEYS)])
    .setup(|e, case| {
        let w = world(e, true);
        let key = e.mem.alloc(4);
        e.mem.set_u32(key, case.word(1));
        let value_out = e.mem.alloc(4);
        e.mem.set_u32(value_out, 0x5a5a_5a5a);
        vec![w.face, case.word(0), key, value_out]
    })
    .run()
    .assert_same();
}

#[test]
fn find_value() {
    // Each bucket, against the value of each of its nodes, a value nobody holds, and 0.
    Diff::new(entry!(
        0x0044_e820,
        iface::find_value(Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .lockfree_case()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
    ])
    .setup(|e, case| {
        let w = world(e, true);
        if case.word(2) != 0 {
            e.mem.set_u32(w.face + 0x20, 99);
        }
        // The value of the bucket's nth node (following the links, marks cleared), else
        // the spare object, else 0.
        let mut n = e.mem.u32(w.buckets + case.word(0) * 4) & !1;
        for _ in 0..case.word(1) {
            if n != 0 {
                n = e.mem.u32(n + 8) & !1;
            }
        }
        let wanted = match (n, case.word(1)) {
            (0, 3) => 0,
            (0, _) => w.spare,
            (n, _) => e.mem.u32(n + 4),
        };
        let value = e.mem.alloc(4);
        e.mem.set_u32(value, wanted);
        vec![w.face, case.word(0), value]
    })
    .run()
    .assert_same();
}

#[test]
fn find() {
    Diff::new(entry!(0x0044_c8e0, iface::find(Ptr<_>, u32, Ptr<_>) -> u8))
        .lockfree_case()
        .inputs(&[Input::Of(KEYS), Input::Flag])
        .setup(|e, case| {
            let w = world(e, true);
            let held = if case.word(1) != 0 { w.spare } else { 0 };
            let value_out = holder_of(e, held);
            vec![w.face, case.word(0), value_out]
        })
        .run()
        .assert_same();
}

#[test]
fn insert() {
    // Every key (new, present, deleted), a plain or counted value, replacing or not.
    Diff::new(entry!(
        0x0044_c000,
        iface::insert(Ptr<_>, u32, u32, u8) -> u32
    ))
    .lockfree_case()
    .scope_local()
    .inputs(&[Input::Of(KEYS), Input::Flag, Input::Flag])
    .setup(|e, case| {
        let w = world(e, true);
        let value = if case.word(1) != 0 { w.spare } else { 0 };
        let holder = holder_of(e, value);
        vec![w.face, case.word(0), holder, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn map_find() {
    Diff::new(entry!(0x0044_bd60, map::find(Ptr<_>, u32, Ptr<_>) -> u8))
        .map_find_case()
        .run()
        .assert_same();
}

#[test]
fn map_find_word() {
    Diff::new(entry!(
        0x0044_9530,
        map::find_word(Ptr<_>, u32, Ptr<_>) -> u8
    ))
    .map_find_case()
    // The translation of the interface's lookup (`006ec830`) calls the bucket find plainly.
    .translation_calls_plainly(&[0x006e_c9b0])
    .run()
    .assert_same();
}

#[test]
fn map_add() {
    // Every key (new, present, deleted), a plain or counted value, replacing or not, the thread's
    // interface made already or not.
    Diff::new(entry!(0x0052_8b60, map::add(Ptr<_>, u32, u32, u8) -> u8))
        .lockfree_case()
        .scope_local()
        .inputs(&[Input::Of(KEYS), Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            let w = world(e, case.word(3) != 0);
            let value = if case.word(1) != 0 { w.spare } else { 0 };
            let holder = holder_of(e, value);
            vec![w.map, case.word(0), holder, case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn map_remove() {
    // Every key (new, present, deleted), the thread's interface made already or not.
    Diff::new(entry!(0x0090_62e0, map::remove(Ptr<_>, u32) -> u8))
        .lockfree_case()
        .scope_local()
        .inputs(&[Input::Of(KEYS), Input::Flag])
        .setup(|e, case| {
            let w = world(e, case.word(1) != 0);
            vec![w.map, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn insert_in_bucket() {
    // Each key (its bucket from the map's rule), a counted value or an empty holder, replacing or
    // not. The scope's local is the typed version's only one: compared as a local.
    Diff::new(entry!(
        0x0044_d070,
        iface::insert_in_bucket(Ptr<_>, u32, u32, Ptr<_>, u8) -> bool
    ))
    .lockfree_case()
    .scope_local()
    .inputs(&[Input::Of(KEYS), Input::Flag, Input::Flag])
    .setup(|e, case| {
        let w = world(e, true);
        let value = if case.word(1) != 0 { w.spare } else { 0 };
        let holder = holder_of(e, value);
        vec![
            w.face,
            case.word(0) % NUM_BUCKETS,
            case.word(0),
            holder,
            case.word(2),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn insert_word_in_bucket() {
    Diff::new(entry!(
        0x0044_d240,
        iface::insert_word_in_bucket(Ptr<_>, u32, u32, Ptr<_>, u8) -> bool
    ))
    .lockfree_case()
    .scope_local()
    .inputs(&[Input::Of(KEYS), Input::Flag])
    .setup(|e, case| {
        let w = world(e, true);
        let word = e.mem.alloc(4);
        e.mem.set_u32(word, 0x1234_5678);
        vec![
            w.face,
            case.word(0) % NUM_BUCKETS,
            case.word(0),
            word,
            case.word(1),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn iterate_words() {
    Diff::new(entry!(
        0x0044_c640,
        map::iterate_words(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, u8) -> bool
    ))
    .iterate_words_case()
    .run()
    .assert_same();
}

#[test]
fn iterate_lip_task_map() {
    Diff::new(entry!(
        0x0090_6570,
        map::iterate_lip_task_map(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, u8) -> bool
    ))
    .iterate_words_case()
    .run()
    .assert_same();
}

#[test]
fn clear() {
    // With an interface manager or none; keeping none or making a new one.
    Diff::new(entry!(0x0044_c480, map::clear(Ptr<_>, u8)))
        .lockfree_case()
        // The manager's deleting destructor's translation calls its body as a plain Rust call.
        .translation_calls_plainly(&[0x0066_65c0])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            let w = world(e, true);
            if case.word(0) == 0 {
                e.mem.set_u32(w.map + 0x14, 0);
            }
            vec![w.map, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_interface_manager() {
    Diff::new(entry!(0x006c_73b0, manager::construct(Ptr<_>, u32) -> Ptr))
        .lockfree_case()
        .inputs(&[Input::Of(&[0, 1, 2, 5])])
        .setup(|e, case| {
            register_map_functions(e);
            let manager = e.mem.alloc(0x10);
            for k in 0..4 {
                e.mem.set_u32(manager + k * 4, 0xdddd_dddd);
            }
            vec![manager, case.word(0)]
        })
        .run()
        .assert_same();
}

/// A map constructor's comparison: max threads, buckets and batch size at their edges, over a map
/// filled with a pattern.
trait ConstructorCase {
    fn constructor_case(self) -> Diff;
}

impl ConstructorCase for Diff {
    fn constructor_case(self) -> Diff {
        self.family(&lockfree::LOCKFREE)
            .family(&leaf::LEAVES)
            .ignore_calls(INLINED)
            // The scope object: one translation keeps it in a bigger frame.
            .scope_local()
            .max_calls(MAX_CALLS)
            .inputs(&[
                Input::Of(&[0, 1, 2]),
                Input::Of(&[0, 1, 4]),
                Input::Of(&[0, 100]),
            ])
            .setup(|e, case| {
                register_map_functions(e);
                let map = e.mem.alloc(0x40);
                for k in 0..0x10 {
                    e.mem.set_u32(map + k * 4, 0xdddd_dddd);
                }
                vec![map, case.word(0), case.word(1), case.word(2)]
            })
    }
}

#[test]
fn construct_map() {
    Diff::new(entry!(
        0x0044_b750,
        map::construct(Ptr<_>, u32, u32, u32) -> Ptr
    ))
    .constructor_case()
    .run()
    .assert_same();
}

#[test]
fn construct_anim_idle_map() {
    Diff::new(entry!(
        0x0044_ba10,
        map::construct_anim_idle_map(Ptr<_>, u32, u32, u32) -> Ptr
    ))
    .constructor_case()
    .run()
    .assert_same();
}

#[test]
fn construct_replacement_kf_list_map() {
    Diff::new(entry!(
        0x0044_bbe0,
        map::construct_replacement_kf_list_map(Ptr<_>, u32, u32, u32) -> Ptr
    ))
    .constructor_case()
    .run()
    .assert_same();
}

#[test]
fn construct_helmet_map() {
    Diff::new(entry!(
        0x0044_be80,
        map::construct_helmet_map(Ptr<_>, u32, u32, u32) -> Ptr
    ))
    .constructor_case()
    .run()
    .assert_same();
}

#[test]
fn construct_model_map() {
    Diff::new(entry!(
        0x0044_c040,
        map::construct_model_map(Ptr<_>, u32, u32, u32) -> Ptr
    ))
    .constructor_case()
    .run()
    .assert_same();
}

#[test]
fn construct_kf_model_map() {
    Diff::new(entry!(
        0x0044_c270,
        map::construct_kf_model_map(Ptr<_>, u32, u32, u32) -> Ptr
    ))
    .constructor_case()
    .run()
    .assert_same();
}

#[test]
fn construct_texture_map() {
    Diff::new(entry!(
        0x0044_c760,
        map::construct_texture_map(Ptr<_>, u32, u32, u32) -> Ptr
    ))
    .constructor_case()
    .run()
    .assert_same();
}

#[test]
fn construct_loaded_file_map() {
    Diff::new(entry!(
        0x0044_c920,
        map::construct_loaded_file_map(Ptr<_>, u32, u32, u32) -> Ptr
    ))
    .constructor_case()
    .run()
    .assert_same();
}

#[test]
fn construct_cell_task_map() {
    Diff::new(entry!(
        0x0052_89e0,
        map::construct_cell_task_map(Ptr<_>, u32, u32, u32) -> Ptr
    ))
    .constructor_case()
    .run()
    .assert_same();
}

#[test]
fn construct_tree_node_map() {
    Diff::new(entry!(
        0x0066_5cb0,
        map::construct_tree_node_map(Ptr<_>, u32, u32, u32) -> Ptr
    ))
    .constructor_case()
    .run()
    .assert_same();
}

#[test]
fn construct_pathing_task_map() {
    Diff::new(entry!(
        0x006e_c660,
        map::construct_pathing_task_map(Ptr<_>, u32, u32, u32) -> Ptr
    ))
    .constructor_case()
    .run()
    .assert_same();
}

#[test]
fn construct_lip_task_map() {
    Diff::new(entry!(
        0x0090_6160,
        map::construct_lip_task_map(Ptr<_>, u32, u32, u32) -> Ptr
    ))
    .constructor_case()
    .run()
    .assert_same();
}

#[test]
fn queue_allocate_interface() {
    Diff::new(entry!(
        0x0044_b660,
        queue::allocate_interface(Ptr<_>, u32) -> u32
    ))
    .lockfree_case()
    .inputs(&[Input::Of(&[0, 1, 2, 0x8000_0001])])
    .setup(|e, case| {
        let queue = e.mem.alloc(0x1c);
        let slots = e.mem.alloc(2 * 3 * 4);
        e.mem.set_u32(queue + 0x10, slots);
        vec![queue, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn scan_deleted() {
    Diff::new(entry!(0x0044_f220, iface::scan_deleted(Ptr<_>)))
        .scan_deleted_case()
        .run()
        .assert_same();
}

#[test]
fn scan_deleted_releasing() {
    Diff::new(entry!(0x0044_f070, iface::scan_deleted_releasing(Ptr<_>)))
        .scan_deleted_case()
        .run()
        .assert_same();
}

#[test]
fn destroy() {
    Diff::new(entry!(0x0044_c3f0, map::destroy(Ptr<_>)))
        .destructor_case()
        .run()
        .assert_same();
}

#[test]
fn destroy_model_map() {
    Diff::new(entry!(0x0044_c1e0, map::destroy_model_map(Ptr<_>)))
        .destructor_case()
        .run()
        .assert_same();
}

#[test]
fn destroy_loaded_file_map() {
    Diff::new(entry!(0x0044_cae0, map::destroy_loaded_file_map(Ptr<_>)))
        .destructor_case()
        .run()
        .assert_same();
}

#[test]
fn destroy_tree_node_map() {
    Diff::new(entry!(0x0066_61e0, map::destroy_tree_node_map(Ptr<_>)))
        .destructor_case()
        .run()
        .assert_same();
}

#[test]
fn destroy_pathing_task_map() {
    Diff::new(entry!(0x006e_c870, map::destroy_pathing_task_map(Ptr<_>)))
        .destructor_case()
        .run()
        .assert_same();
}

#[test]
fn destroy_queued_reference_map() {
    Diff::new(entry!(
        0x0044_d8f0,
        map::destroy_queued_reference_map(Ptr<_>)
    ))
    .destructor_case()
    .run()
    .assert_same();
}

#[test]
fn destroy_anim_idle_map() {
    Diff::new(entry!(0x0044_d9b0, map::destroy_anim_idle_map(Ptr<_>)))
        .destructor_case()
        .run()
        .assert_same();
}

#[test]
fn destroy_replacement_kf_list_map() {
    Diff::new(entry!(
        0x0044_da70,
        map::destroy_replacement_kf_list_map(Ptr<_>)
    ))
    .destructor_case()
    .run()
    .assert_same();
}

#[test]
fn destroy_helmet_map() {
    Diff::new(entry!(0x0044_db30, map::destroy_helmet_map(Ptr<_>)))
        .destructor_case()
        .run()
        .assert_same();
}

#[test]
fn destroy_texture_map() {
    Diff::new(entry!(0x0044_dc50, map::destroy_texture_map(Ptr<_>)))
        .destructor_case()
        .run()
        .assert_same();
}

#[test]
fn destroy_cell_task_map() {
    Diff::new(entry!(0x0052_8be0, map::destroy_cell_task_map(Ptr<_>)))
        .destructor_case()
        .run()
        .assert_same();
}

#[test]
fn destroy_lip_task_map() {
    Diff::new(entry!(0x0090_64e0, map::destroy_lip_task_map(Ptr<_>)))
        .destructor_case()
        .run()
        .assert_same();
}

#[test]
fn interface_of() {
    // The TLS slot holds the interface, or not (one is made).
    Diff::new(entry!(0x0044_9f80, map::interface_of(Ptr<_>) -> Ptr))
        .lockfree_case()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let w = world(e, case.word(0) != 0);
            vec![w.map]
        })
        .run()
        .assert_same();
}

// Stage-1 additions for stage 2: the untyped readers and writers of the maps' body (the moved
// form needs every access to the body typed).

#[test]
fn find_in_bucket() {
    // Each bucket and key (found, not there, deleted meanwhile); the holder empty or holding
    // another object.
    Diff::new(entry!(
        0x0044_d510,
        iface::find_in_bucket(Ptr<_>, u32, u32, Ptr<_>) -> u8
    ))
    .lockfree_case()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(KEYS),
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        let w = world(e, true);
        if case.word(3) != 0 {
            mark_on_equal(e);
        }
        let held = if case.word(2) != 0 { w.spare } else { 0 };
        let value_out = holder_of(e, held);
        vec![w.face, case.word(0), case.word(1), value_out]
    })
    .run()
    .assert_same();
}

#[test]
fn find_word_in_bucket() {
    Diff::new(entry!(
        0x006e_c9b0,
        iface::find_word_in_bucket(Ptr<_>, u32, u32, Ptr<_>) -> u8
    ))
    .lockfree_case()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(KEYS)])
    .setup(|e, case| {
        let w = world(e, true);
        let value_out = e.mem.alloc(4);
        e.mem.set_u32(value_out, 0x5a5a_5a5a);
        vec![w.face, case.word(0), case.word(1), value_out]
    })
    .run()
    .assert_same();
}

#[test]
fn lookup_word() {
    Diff::new(entry!(
        0x006e_c830,
        iface::lookup_word(Ptr<_>, u32, Ptr<_>) -> u8
    ))
    .lockfree_case()
    // Its translation calls the bucket find as a plain Rust call.
    .translation_calls_plainly(&[0x006e_c9b0])
    .inputs(&[Input::Of(KEYS)])
    .setup(|e, case| {
        let w = world(e, true);
        let value_out = e.mem.alloc(4);
        e.mem.set_u32(value_out, 0x5a5a_5a5a);
        vec![w.face, case.word(0), value_out]
    })
    .run()
    .assert_same();
}

#[test]
fn insert_word() {
    // Every key (new, present, deleted), replacing or not.
    Diff::new(entry!(
        0x0044_a130,
        iface::insert_word(Ptr<_>, u32, Ptr<_>, u8) -> u8
    ))
    .lockfree_case()
    .scope_local()
    .inputs(&[Input::Of(KEYS), Input::Flag])
    .setup(|e, case| {
        let w = world(e, true);
        let word = e.mem.alloc(4);
        e.mem.set_u32(word, 0x1234_5678);
        vec![w.face, case.word(0), word, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn remove_string_map() {
    // Every key; the waiting list well below or one short of a full batch.
    Diff::new(entry!(
        0x0066_5f20,
        iface::remove_string_map(Ptr<_>, u32) -> bool
    ))
    .lockfree_case()
    .inputs(&[Input::Of(KEYS), Input::Flag])
    .setup(|e, case| {
        let w = world(e, true);
        if case.word(1) != 0 {
            e.mem.set_u32(w.face + 0x20, 99);
        }
        vec![w.face, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn retire_other() {
    // The waiting list empty or not; the count well below, one short of, or past the batch.
    Diff::new(entry!(0x0066_6510, iface::retire_other(Ptr<_>, Ptr<_>)))
        .lockfree_case()
        .inputs(&[Input::Flag, Input::Of(&[0, 99, 100])])
        .setup(|e, case| {
            let w = world(e, true);
            // The deleted node of bucket 3, unlinked.
            let seven = e.mem.u32(w.buckets + 12);
            let eleven = e.mem.u32(seven + 8) & !1;
            e.mem.set_u32(w.buckets + 12, eleven);
            if case.word(0) != 0 {
                let earlier = node(e, 30, 1);
                e.mem.set_u32(earlier + 4, 0);
                e.mem.set_u32(w.face + 0x1c, earlier);
            }
            e.mem.set_u32(w.face + 0x20, case.word(1));
            vec![w.face, seven]
        })
        .run()
        .assert_same();
}

#[test]
fn remove_value_in_bucket() {
    // Each bucket, against the value of each of its nodes, a value nobody holds, and 0; the
    // waiting list well below or one short of a full batch.
    Diff::new(entry!(
        0x0044_d3f0,
        iface::remove_value_in_bucket(Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .lockfree_case()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        let w = world(e, true);
        fail_cas(e, case.word(3));
        if case.word(2) != 0 {
            e.mem.set_u32(w.face + 0x20, 99);
        }
        let mut n = e.mem.u32(w.buckets + case.word(0) * 4) & !1;
        for _ in 0..case.word(1) {
            if n != 0 {
                n = e.mem.u32(n + 8) & !1;
            }
        }
        let wanted = match (n, case.word(1)) {
            (0, 3) => 0,
            (0, _) => w.spare,
            (n, _) => e.mem.u32(n + 4),
        };
        let value = e.mem.alloc(4);
        e.mem.set_u32(value, wanted);
        vec![w.face, case.word(0), value]
    })
    .run()
    .assert_same();
}

/// A block of `size` bytes filled with a pattern, as an allocation hands out stale bytes.
fn stale_block(e: &mut Engine, size: u32) -> u32 {
    let b = e.mem.alloc(size);
    for off in (0..size).step_by(4) {
        e.mem.set_u32(b + off, 0x5a5a_0000 | off);
    }
    b
}

#[test]
fn node_clear_marked_pointer() {
    Diff::new(entry!(0x0066_65a0, node::clear_marked_pointer(Ptr)))
        .family(&lockfree::LOCKFREE)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let pointer = e.mem.alloc(12);
            for (at, word) in [(0, !case.word(0)), (4, case.word(0)), (8, 0x6b6b_6b6b)] {
                e.mem.set_u32(pointer + at, word);
            }
            vec![pointer + 4]
        })
        .run()
        .assert_same();
}

#[test]
fn node_construct() {
    // A counted value or none.
    Diff::new(entry!(
        0x0044_df40,
        node::construct(Ptr<_>, u32, Ptr<_>) -> Ptr
    ))
    .lockfree_case()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let w = world(e, true);
        let block = stale_block(e, 0xc);
        let value = if case.word(0) != 0 { w.spare } else { 0 };
        let holder = holder_of(e, value);
        vec![block, 9, holder]
    })
    .run()
    .assert_same();
}

#[test]
fn node_construct_word() {
    Diff::new(entry!(
        0x006e_cbd0,
        node::construct_word(Ptr<_>, u32, Ptr<_>) -> Ptr
    ))
    .lockfree_case()
    .inputs(&[Input::Of(&[0, 0x1234_5678])])
    .setup(|e, case| {
        let _ = world(e, true);
        let block = stale_block(e, 0xc);
        let word = e.mem.alloc(4);
        e.mem.set_u32(word, case.word(0));
        vec![block, 9, word]
    })
    .run()
    .assert_same();
}

/// The settings the node, interface and manager tests share, as methods, so that each test is one
/// `Diff::new(..)` chain from its address to `.run().assert_same()`.
trait Kinds {
    /// The family and its leaves, the helpers the typed versions do in place, the call cap.
    fn node_case(self) -> Diff;
    /// [`Kinds::node_case`] with the memory-context scope's local compared as a local.
    fn manager_case(self) -> Diff;
    /// The counted pointer local of the lip task map's finds: one local, whichever frame holds it.
    fn counted_local(self) -> Diff;
}

impl Kinds for Diff {
    fn node_case(self) -> Diff {
        self.lockfree_case()
    }

    fn manager_case(self) -> Diff {
        self.node_case().scope_local()
    }

    fn counted_local(self) -> Diff {
        self.goes_by_address(OTHER_FAMILIES)
            .local_at(0x0044_e370, 0, 4)
            .local_at(0x0044_cbf0, 0, 4)
            .local_at(0x004b_0460, 0, 4)
    }
}

#[test]
fn node_destroy() {
    // A node holding a counted value (its count 3 or 1, so the release frees it or not), or none.
    Diff::new(entry!(0x0044_dd40, node::destroy(Ptr<_>)))
        .node_case()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let _ = world(e, true);
            let n = node(e, 4, 0);
            match case.word(0) {
                0 => e.mem.set_u32(n + 4, 0),
                count => {
                    let value = e.mem.u32(n + 4);
                    e.mem.set_u32(value + 8, count);
                }
            }
            vec![n]
        })
        .run()
        .assert_same();
}

#[test]
fn node_delete() {
    Diff::new(entry!(0x0044_ed50, node::delete(Ptr<_>, u32) -> Ptr))
        .node_case()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let _ = world(e, true);
            let n = node(e, 4, 0);
            vec![n, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn node_delete_plain() {
    Diff::new(entry!(0x0044_dde0, node::delete_plain(Ptr<_>, Ptr<_>)))
        .node_case()
        .inputs(&[Input::Of(&[4, 9])])
        .setup(|e, case| {
            let w = world(e, true);
            let n = node(e, case.word(0), 0);
            vec![w.map, n]
        })
        .run()
        .assert_same();
}

#[test]
fn node_delete_counted() {
    Diff::new(entry!(0x0044_edd0, node::delete_counted(Ptr<_>, Ptr<_>)))
        .node_case()
        .inputs(&[Input::Of(&[1, 3])])
        .setup(|e, case| {
            let w = world(e, true);
            let n = node(e, 4, 0);
            let value = e.mem.u32(n + 4);
            e.mem.set_u32(value + 8, case.word(0));
            vec![w.map, n]
        })
        .run()
        .assert_same();
}

#[test]
fn interface_construct() {
    Diff::new(entry!(
        0x0044_d000,
        iface::construct(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr
    ))
    .node_case()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let w = world(e, true);
        let block = stale_block(e, 0x24);
        let slots = w.refs + 12 * case.word(0);
        vec![block, w.map, slots, slots + 4, slots + 8]
    })
    .run()
    .assert_same();
}

#[test]
fn allocate_interface() {
    // Thread 0 or 1's slots.
    Diff::new(entry!(0x0090_6400, iface::allocate(Ptr<_>, u32) -> Ptr))
        .node_case()
        .scope_local()
        .inputs(&[Input::Of(&[0, 1]), Input::Flag])
        .setup(|e, case| {
            let w = world(e, true);
            if case.word(1) != 0 {
                // `operator new` fails.
                e.register(0x0040_1000, |_, _| ret(0));
            }
            vec![w.map, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn allocate_interface_tree() {
    Diff::new(entry!(
        0x0066_5e30,
        iface::allocate_tree(Ptr<_>, u32) -> Ptr
    ))
    .node_case()
    .scope_local()
    .inputs(&[Input::Of(&[0, 1]), Input::Flag])
    .setup(|e, case| {
        let w = world(e, true);
        if case.word(1) != 0 {
            // `operator new` fails.
            e.register(0x0040_1000, |_, _| ret(0));
        }
        vec![w.map, case.word(0)]
    })
    .run()
    .assert_same();
}

/// The interface with a waiting list of three nodes, none of them named by a node slot, or none.
fn waiting(e: &mut Engine, w: &World, three: bool) {
    if three {
        let third = node(e, 40, 0);
        let second = node(e, 41, 0);
        let first = node(e, 42, 0);
        e.mem.set_u32(first + 4, second);
        e.mem.set_u32(second + 4, third);
        e.mem.set_u32(third + 4, 0);
        e.mem.set_u32(w.face + 0x1c, first);
        e.mem.set_u32(w.face + 0x20, 3);
    }
}

#[test]
fn interface_flush() {
    Diff::new(entry!(0x0044_f200, iface::flush(Ptr<_>)))
        .node_case()
        // Its translation calls the scan as a plain Rust call.
        .translation_calls_plainly(&[0x0044_f220])
        .scope_local()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let w = world(e, true);
            waiting(e, &w, case.word(0) != 0);
            vec![w.face]
        })
        .run()
        .assert_same();
}

#[test]
fn interface_delete() {
    Diff::new(entry!(0x0044_ed80, iface::delete(Ptr<_>, u32) -> Ptr))
        .node_case()
        .translation_calls_plainly(&[0x0044_f220])
        .scope_local()
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let w = world(e, true);
            waiting(e, &w, case.word(0) != 0);
            vec![w.face, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn manager_destroy() {
    // The manager with thread 0's interface in its entry (with a waiting list, or none), or no
    // entry.
    Diff::new(entry!(0x0066_65c0, manager::destroy(Ptr<_>)))
        .manager_case()
        .translation_calls_plainly(&[0x0044_f220])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            let w = world(e, true);
            if case.word(0) != 0 {
                let entries = e.mem.u32(w.manager + 8);
                e.mem.set_u32(entries, 0x1234);
                e.mem.set_u32(entries + 4, w.face);
            }
            waiting(e, &w, case.word(1) != 0);
            vec![w.manager]
        })
        .run()
        .assert_same();
}

#[test]
fn manager_delete() {
    Diff::new(entry!(0x0066_6570, manager::delete(Ptr<_>, u32) -> Ptr))
        .manager_case()
        .translation_calls_plainly(&[0x0066_65c0, 0x0044_f220])
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let w = world(e, true);
            if case.word(0) != 0 {
                let entries = e.mem.u32(w.manager + 8);
                e.mem.set_u32(entries + 4, w.face);
            }
            vec![w.manager, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn first_in_bucket_copy() {
    // As `first_in_bucket`: the lip task map's own copy of it.
    Diff::new(entry!(
        0x0090_6af0,
        iface::first_in_bucket_copy(Ptr<_>, u32, Ptr<_>, Ptr<_>) -> bool
    ))
    .lockfree_case()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let w = world(e, true);
        let key_out = e.mem.alloc(4);
        let bucket = case.word(0);
        let head = e.mem.u32(w.buckets + bucket * 4);
        let held = match case.word(1) {
            0 => 0,
            1 if head != 0 => e.mem.u32(head + 4),
            _ => w.spare,
        };
        let value_out = holder_of(e, held);
        vec![w.face, bucket, key_out, value_out]
    })
    .run()
    .assert_same();
}

#[test]
fn next_in_bucket_copy() {
    // As `next_in_bucket`: the lip task map's own copy of it.
    Diff::new(entry!(
        0x0090_6c10,
        iface::next_in_bucket_copy(Ptr<_>, u32, Ptr<_>, Ptr<_>) -> bool
    ))
    .lockfree_case()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(KEYS),
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        let w = world(e, true);
        if case.word(3) != 0 {
            mark_on_equal(e);
        }
        let key = e.mem.alloc(4);
        e.mem.set_u32(key, case.word(1));
        let held = if case.word(2) != 0 { w.spare } else { 0 };
        let value_out = holder_of(e, held);
        vec![w.face, case.word(0), key, value_out]
    })
    .run()
    .assert_same();
}

/// A holder of the value of the bucket's nth node (marks cleared), of the spare object, or of none.
fn wanted_holder(e: &mut Engine, w: &World, bucket: u32, nth: u32) -> u32 {
    let mut n = e.mem.u32(w.buckets + bucket * 4) & !1;
    for _ in 0..nth {
        if n != 0 {
            n = e.mem.u32(n + 8) & !1;
        }
    }
    let wanted = match (n, nth) {
        (0, 3) => 0,
        (0, _) => w.spare,
        (n, _) => e.mem.u32(n + 4),
    };
    holder_of(e, wanted)
}

#[test]
fn find_counted_value() {
    // Each bucket, against each of its nodes' objects, the spare one, and none; the waiting list
    // well below or one short of a full batch.
    Diff::new(entry!(
        0x0090_6820,
        iface::find_counted_value(Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .counted_local()
    .lockfree_case()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        let w = world(e, true);
        fail_cas(e, case.word(3));
        if case.word(2) != 0 {
            e.mem.set_u32(w.face + 0x20, 99);
        }
        let wanted = wanted_holder(e, &w, case.word(0), case.word(1));
        vec![w.face, case.word(0), wanted]
    })
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn remove_counted_value_in_bucket() {
    Diff::new(entry!(
        0x0090_66d0,
        iface::remove_counted_value_in_bucket(Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .counted_local()
    .lockfree_case()
    // Its translation calls the find as a plain Rust call.
    .translation_calls_plainly(&[0x0090_6820])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        let w = world(e, true);
        fail_cas(e, case.word(3));
        if case.word(2) != 0 {
            e.mem.set_u32(w.face + 0x20, 99);
        }
        let wanted = wanted_holder(e, &w, case.word(0), case.word(1));
        vec![w.face, case.word(0), wanted]
    })
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn interface_flush_counted() {
    Diff::new(entry!(0x0044_f420, iface::flush_counted(Ptr<_>)))
        .node_case()
        .scope_local()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let w = world(e, true);
            waiting(e, &w, case.word(0) != 0);
            vec![w.face]
        })
        .run()
        .assert_same();
}

#[test]
fn interface_delete_counted() {
    Diff::new(entry!(
        0x0052_93c0,
        iface::delete_counted(Ptr<_>, u32) -> Ptr
    ))
    .node_case()
    .scope_local()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let w = world(e, true);
        waiting(e, &w, case.word(0) != 0);
        vec![w.face, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn manager_destroy_counted() {
    // Its translation calls the interface's deleting destructor as a plain Rust call.
    Diff::new(entry!(0x0052_9330, manager::destroy_counted(Ptr<_>)))
        .manager_case()
        .translation_calls_plainly(&[0x0052_93c0])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            let w = world(e, true);
            if case.word(0) != 0 {
                let entries = e.mem.u32(w.manager + 8);
                e.mem.set_u32(entries, 0x1234);
                e.mem.set_u32(entries + 4, w.face);
            }
            waiting(e, &w, case.word(1) != 0);
            vec![w.manager]
        })
        .run()
        .assert_same();
}

#[test]
fn manager_delete_counted() {
    Diff::new(entry!(
        0x0052_9300,
        manager::delete_counted(Ptr<_>, u32) -> Ptr
    ))
    .manager_case()
    .translation_calls_plainly(&[0x0052_9330, 0x0052_93c0])
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let w = world(e, true);
        if case.word(0) != 0 {
            let entries = e.mem.u32(w.manager + 8);
            e.mem.set_u32(entries + 4, w.face);
        }
        vec![w.manager, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn clear_counted() {
    // With an interface manager or none; keeping none or making a new one. Its translation calls
    // the manager's deleting destructor as a plain Rust call (and that, its body and the
    // interfaces' deleting destructor).
    Diff::new(entry!(0x0052_8e40, map::clear_counted(Ptr<_>, u8)))
        .lockfree_case()
        .translation_calls_plainly(&[0x0052_9300, 0x0052_9330, 0x0052_93c0])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            let w = world(e, true);
            if case.word(0) == 0 {
                e.mem.set_u32(w.map + 0x14, 0);
            }
            vec![w.map, case.word(1)]
        })
        .run()
        .assert_same();
}

mod forms {
    //! Stage 2 (the K1 pilot): one map's life run through the switch in every form of the family.
    //!
    //! A map's life (made, filled, looked up, removed from, emptied by a taking iteration and a
    //! clear, filled again, destroyed), for a map of counted values and one of plain words, run the
    //! same in stage 1, the dual run, K1 (`lockfree:moved`, shadows) and K2 (`lockfree:freed`): the
    //! answers and the objects' reference counts are the same in each; the dual run compares and
    //! finds no difference; K1 makes the guest heap's allocations stage 1 makes (same sizes, same
    //! order, same addresses) and K2 none; the moved forms keep poison in the map's moved fields
    //! while it lives; nothing of the family is left in the slab after.
    //!
    //! What stands in here, as for the differential tests above: the map's virtual functions (the
    //! page of the exe's data holding the vtables the constructors and destructors write is mapped
    //! and filled with the test's functions), the TLS slot, the map's lock, the allocator (which
    //! logs each block) and the interlocked imports. `AllocateInterface` is the family's own
    //! (`00906400`), as the game's maps have it, so the interfaces are made in the store.
    use super::*;
    use engine_core::typed::moved::poison;

    /// The exe's data page with the vtables used here: the queued-reference map's (counted values,
    /// `0101747c`) and the KF model map's (plain words, `0101760c`). The interfaced base's
    /// (`01017458`, which the destructors write last, and through which nothing calls) lies on the
    /// same page, its slots overlapping the first one's: it is only mapped.
    const VTABLE_PAGE: u32 = 0x0101_7000;
    /// And on their own pages: the tree node map's (`01066454`, plain words, its own
    /// `AllocateInterface` `00665e30`) and the lip task map's (`0108864c`, counted values).
    const TREE_VTABLE: u32 = 0x0106_6454;
    const LIP_VTABLE: u32 = 0x0108_864c;
    const VTABLES: [u32; 4] = [0x0101_747c, 0x0101_760c, TREE_VTABLE, LIP_VTABLE];
    /// The test's `AllocateInterface` (vtable slot +4): the family's `00906400`, and for the tree
    /// node map its `00665e30`.
    const VT_ALLOCATE: u32 = 0x00ff_2000;
    const VT_ALLOCATE_TREE: u32 = 0x00ff_2010;
    /// The allocator's log: a count, then (1: new or 2: delete, size, address) for each call.
    const LOG: u32 = 0x0310_0000;
    const LOG_BYTES: u32 = 0x1_0000;
    const NEW: u32 = 0x0040_1000;
    const DELETE: u32 = 0x0040_1030;
    /// The map's moved fields (`LockFreeMap`'s K1 stub).
    const MOVED_FIELDS: [u32; 4] = [4, 0xc, 0x10, 0x14];

    fn log(e: &mut Engine, kind: u32, size: u32, at: u32) {
        let n = e.mem.u32(LOG);
        let entry = LOG + 4 + n * 12;
        assert!(entry + 12 <= LOG + LOG_BYTES, "the allocator's log is full");
        e.mem.set_u32(entry, kind);
        e.mem.set_u32(entry + 4, size);
        e.mem.set_u32(entry + 8, at);
        e.mem.set_u32(LOG, n + 1);
    }

    fn logged(e: &Engine) -> Vec<[u32; 3]> {
        (0..e.mem.u32(LOG))
            .map(|i| {
                let entry = LOG + 4 + i * 12;
                [entry, entry + 4, entry + 8].map(|a| e.mem.u32(a))
            })
            .collect()
    }

    /// An engine with the family on as `spec` says and the stand-ins registered.
    fn engine(spec: &str) -> Engine {
        let mut e = Engine::new_untyped_for_test();
        e.typed_apply_for_test(&[&lockfree::LOCKFREE, &leaf::LEAVES], spec);
        e.map(WORLD, 0x1000);
        e.map(VTABLE_PAGE, 0x1000);
        e.map(TREE_VTABLE & !0xfff, 0x1000);
        e.map(LIP_VTABLE & !0xfff, 0x1000);
        e.map(LOG, LOG_BYTES);
        for vt in VTABLES {
            for slot in (0..0x48).step_by(4) {
                e.mem.set_u32(vt + slot, VT_FN + slot);
            }
            e.mem.set_u32(vt + 4, VT_ALLOCATE);
        }
        e.mem.set_u32(TREE_VTABLE + 4, VT_ALLOCATE_TREE);
        e.register(VT_ALLOCATE_TREE, |e, a| {
            ret(e.call(0x0066_5e30, &[a[0], a[1]]).u32())
        });
        e.register(VT_ALLOCATE, |e, a| {
            ret(e.call(0x0090_6400, &[a[0], a[1]]).u32())
        });
        e.register(VT_FN + 0x24, |e, a| {
            let buckets = e.mem.u32(a[0] + 8);
            ret(a[1] % buckets.max(1))
        });
        e.register(VT_FN + 0x2c, |_, a| ret(a[1]));
        e.register(VT_FN + 0x30, |e, a| {
            e.mem.set_u32(a[2], a[1]);
            ret(0)
        });
        e.register(VT_FN + 0x34, |_, a| ret(u32::from(a[1] >= a[2])));
        e.register(VT_FN + 0x38, |_, a| ret(u32::from(a[1] == a[2])));
        e.register(VT_FN + 0x3c, |e, a| {
            let n = e.mem.u32(a[0] + 0x18);
            e.mem.set_u32(a[0] + 0x18, n.wrapping_add(1));
            ret(0)
        });
        e.register(VT_FN + 0x40, |e, a| {
            let n = e.mem.u32(a[0] + 0x18);
            e.mem.set_u32(a[0] + 0x18, n.wrapping_sub(1));
            ret(0)
        });
        e.register(VT_FN + 0x80, |_, a| ret(a[0]));
        e.register(VT_FN + 0x28, |_, _| ret(0));
        e.register(COMPARE_EXCHANGE, |e, a| {
            let old = e.mem.u32(a[0]);
            if old == a[2] {
                e.mem.set_u32(a[0], a[1]);
            }
            ret(old)
        });
        e.register(INCREMENT, |e, a| {
            let n = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], n);
            ret(n)
        });
        e.register(DECREMENT, |e, a| {
            let n = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], n);
            ret(n)
        });
        e.register(TLS_ALLOC, |_, _| ret(7));
        // A freed index takes its values with it: the next manager's slot starts empty.
        e.register(TLS_FREE, |e, _| {
            e.mem.set_u32(W_TLS, 0);
            ret(1)
        });
        e.register(CURRENT_THREAD_ID, |_, _| ret(0x1234));
        e.register(LOCK_ENTER, |_, _| ret(0));
        e.register(LOCK_LEAVE, |_, _| ret(0));
        e.register(TLS_GET_VALUE, |e, _| ret(e.mem.u32(W_TLS)));
        e.register(TLS_SET_VALUE, |e, a| {
            e.mem.set_u32(W_TLS, a[1]);
            ret(1)
        });
        e.register(NEW, |e, a| {
            let p = e.mem.alloc(a[0].max(1));
            log(e, 1, a[0], p);
            ret(p)
        });
        e.register(DELETE, |e, a| {
            if a[0] != 0 {
                log(e, 2, 0, a[0]);
                e.mem.free(a[0]);
            }
            ret(0)
        });
        e
    }

    /// What one life answers and leaves.
    struct Life {
        answers: Vec<u32>,
        references: Vec<u32>,
        heap: Vec<[u32; 3]>,
        /// Whether the moved fields held the poison at each look (moved forms; always in the others).
        poison_held: bool,
        dual: Option<(u64, u64)>,
        slab_after: Vec<(u8, u16, u64, u64)>,
    }

    /// The family's map, its moved fields at each look, and the rest of a life's bookkeeping.
    struct Run {
        e: Engine,
        map: u32,
        moved_form: bool,
        poison_held: bool,
        objects: Vec<u32>,
        answers: Vec<u32>,
    }

    impl Run {
        fn start(spec: &str) -> Run {
            let mut e = engine(spec);
            let objects = (0..8).map(|_| ref_object(&mut e, 1)).collect();
            let map = e.mem.alloc(0x40);
            Run {
                e,
                map,
                moved_form: spec.ends_with(":moved") || spec.ends_with(":freed"),
                poison_held: true,
                objects,
                answers: Vec::new(),
            }
        }

        fn look(&mut self) {
            if self.moved_form {
                let map = self.map;
                let e = &self.e;
                self.poison_held &= MOVED_FIELDS
                    .iter()
                    .all(|&off| e.mem.u32(map + off) == poison(lockfree::FAMILY, off));
            }
        }

        fn call(&mut self, addr: u32, args: &[u32]) -> u32 {
            self.e.call(addr, args).u32()
        }

        /// Calls `addr` and notes the low byte it answers (a bool or a found byte).
        fn ask(&mut self, addr: u32, args: &[u32]) {
            let v = self.call(addr, args) & 0xff;
            self.answers.push(v);
        }

        /// Notes the word at `a`.
        fn note(&mut self, a: u32) {
            let v = self.e.mem.u32(a);
            self.answers.push(v);
        }

        /// Notes which object the holder `h` holds.
        fn note_held(&mut self, h: u32) {
            let v = self.held(h);
            self.answers.push(v);
        }

        /// The index of the object `holder` holds (8 for none).
        fn held(&self, holder: u32) -> u32 {
            let object = self.e.mem.u32(holder);
            self.objects
                .iter()
                .position(|&o| o == object)
                .map_or(8, |i| u32::try_from(i).expect("few"))
        }

        fn holder(&mut self, object: Option<usize>) -> u32 {
            let o = object.map_or(0, |i| self.objects[i]);
            holder_of(&mut self.e, o)
        }

        fn iterator(&mut self) -> u32 {
            let it = self.e.mem.alloc(0x10);
            for off in [0, 4, 8] {
                self.e.mem.set_u32(it + off, 0);
            }
            self.e.mem.set_u8(it + 0xc, 0);
            it
        }

        fn end(self) -> Life {
            let moved = self.e.moved();
            let references = self
                .objects
                .iter()
                .map(|&o| self.e.mem.u32(o + 8))
                .collect();
            let heap = logged(&self.e);
            Life {
                answers: self.answers,
                references,
                heap,
                poison_held: self.poison_held,
                dual: moved.map(|m| m.dual.counts(lockfree::FAMILY)),
                slab_after: moved.map_or(Vec::new(), |m| m.slab.census()),
            }
        }
    }

    /// The queued-reference map's life (counted values): `0044b750` .. `0044d8f0`.
    fn counted_life(spec: &str) -> Life {
        let mut r = Run::start(spec);
        let map = r.map;
        let made = r.call(0x0044_b750, &[map, 2, 4, 3]);
        r.answers.push(u32::from(made == map));
        r.look();
        let face = r.call(0x0044_9f80, &[map]);
        for (i, key) in [1u32, 2, 3, 5, 6, 9].into_iter().enumerate() {
            let h = r.holder(Some(i));
            r.ask(0x0044_c000, &[face, key, h, 0]);
        }
        // A key already there: replaced, and not.
        let h = r.holder(Some(6));
        r.ask(0x0044_c000, &[face, 3, h, 1]);
        r.ask(0x0044_c000, &[face, 5, h, 0]);
        for key in [1, 2, 3, 4, 5, 6, 9, 10] {
            let out = r.holder(None);
            r.ask(0x0044_bd60, &[map, key, out]);
            r.note_held(out);
        }
        r.ask(0x0052_8bb0, &[face, 2]);
        r.ask(0x0052_8bb0, &[face, 4]);
        r.note(map + 0x18);
        r.look();
        // A taking iteration over what is left.
        let it = r.iterator();
        for _ in 0..16 {
            let key_out = r.e.mem.alloc(4);
            let value_out = r.holder(None);
            let took = r.call(0x0044_b8d0, &[map, it, key_out, value_out, 1]) & 0xff;
            let key = r.e.mem.u32(key_out);
            let held = r.held(value_out);
            r.answers.extend([took, key, held]);
            if r.e.mem.u8(it + 0xc) & 2 != 0 {
                break;
            }
        }
        r.note(map + 0x18);
        // Two more, a clear that makes a new interface manager, one more after it.
        for (i, key) in [12u32, 13].into_iter().enumerate() {
            let h = r.holder(Some(i));
            r.ask(0x0044_c000, &[face, key, h, 0]);
        }
        r.call(0x0052_8e40, &[map, 0]);
        r.look();
        let face = r.call(0x0044_9f80, &[map]);
        let h = r.holder(Some(7));
        r.ask(0x0044_c000, &[face, 11, h, 0]);
        let out = r.holder(None);
        r.ask(0x0044_bd60, &[map, 11, out]);
        r.note_held(out);
        r.ask(0x0044_bd60, &[map, 12, out]);
        r.look();
        r.call(0x0044_d8f0, &[map]);
        r.note(map);
        r.end()
    }

    /// The KF model map's life (plain words): `0044c270` .. `0044c3f0`.
    fn words_life(spec: &str) -> Life {
        let mut r = Run::start(spec);
        let map = r.map;
        let made = r.call(0x0044_c270, &[map, 2, 4, 3]);
        r.answers.push(u32::from(made == map));
        r.look();
        let face = r.call(0x0044_9f80, &[map]);
        let word = r.e.mem.alloc(4);
        for key in [1u32, 2, 3, 5, 6, 9] {
            r.e.mem.set_u32(word, 0x100 + key);
            r.ask(0x0044_a130, &[face, key, word, 0]);
        }
        r.e.mem.set_u32(word, 0x333);
        r.ask(0x0044_a130, &[face, 3, word, 1]);
        r.ask(0x0044_a130, &[face, 5, word, 0]);
        let out = r.e.mem.alloc(4);
        for key in [1, 2, 3, 4, 5, 6, 9, 10] {
            r.e.mem.set_u32(out, 0x5a5a_5a5a);
            r.ask(0x0044_9530, &[map, key, out]);
            r.note(out);
        }
        r.ask(0x0066_5f20, &[face, 2]);
        r.ask(0x0066_5f20, &[face, 4]);
        r.look();
        let it = r.iterator();
        for _ in 0..16 {
            let key_out = r.e.mem.alloc(4);
            let value_out = r.e.mem.alloc(4);
            let took = r.call(0x0044_c640, &[map, it, key_out, value_out, 1]) & 0xff;
            let (key, value) = (r.e.mem.u32(key_out), r.e.mem.u32(value_out));
            r.answers.extend([took, key, value]);
            if r.e.mem.u8(it + 0xc) & 2 != 0 {
                break;
            }
        }
        r.call(0x0044_c480, &[map, 0]);
        r.look();
        let face = r.call(0x0044_9f80, &[map]);
        r.e.mem.set_u32(word, 0x111);
        r.ask(0x0044_a130, &[face, 11, word, 0]);
        r.ask(0x0044_9530, &[map, 11, out]);
        r.note(out);
        r.look();
        r.call(0x0044_c3f0, &[map]);
        r.note(map);
        r.end()
    }

    /// A queue's node (the queues stay in the game's memory) deleted through the family's counted
    /// node's deleting destructor (`0044ed50`), as the queue's scan `0044eed0` and its clear
    /// `0044e170` do: the same in every form, its holder released and its block freed by address.
    fn queue_node_life(spec: &str) -> Life {
        let mut r = Run::start(spec);
        let node = r.call(NEW, &[8]);
        let object = r.objects[0];
        r.e.mem.set_u32(node, 0);
        r.e.mem.set_u32(node + 4, object);
        let kept = r.call(0x0044_ed50, &[node, 1]);
        r.answers.push(u32::from(kept == node));
        r.end()
    }

    #[test]
    fn a_queue_node_is_deleted_alike_in_every_form() {
        let stage1 = queue_node_life("lockfree");
        assert_eq!(stage1.heap.len(), 2, "the node made and freed by address");
        for spec in ["lockfree:dual", "lockfree:moved", "lockfree:freed"] {
            let form = queue_node_life(spec);
            assert_eq!(form.answers, stage1.answers, "{spec}");
            assert_eq!(form.references, stage1.references, "{spec}");
            assert_eq!(
                form.heap, stage1.heap,
                "{spec}: a guest block in every form"
            );
        }
    }

    /// The lip task map's life (counted values, its own copies of the bucket walks): `00906160` ..
    /// `009064e0`, with its value find and remove (`00906820`, `009066d0`) and its iteration
    /// (`00906570`, through `00906af0` and `00906c10`).
    fn lip_life(spec: &str) -> Life {
        let mut r = Run::start(spec);
        let map = r.map;
        let made = r.call(0x0090_6160, &[map, 2, 4, 3]);
        r.answers.push(u32::from(made == map));
        r.look();
        let face = r.call(0x0044_9f80, &[map]);
        for (i, key) in [1u32, 2, 3, 5, 6, 9].into_iter().enumerate() {
            let h = r.holder(Some(i));
            r.ask(0x0044_c000, &[face, key, h, 0]);
        }
        // Each object by value in its key's bucket, then one no node holds and none.
        for (i, key) in [1u32, 2, 3, 5, 6, 9].into_iter().enumerate() {
            let wanted = r.holder(Some(i));
            r.ask(0x0090_6820, &[face, key % 4, wanted]);
        }
        let other = r.holder(Some(7));
        r.ask(0x0090_6820, &[face, 1, other]);
        let none = r.holder(None);
        r.ask(0x0090_6820, &[face, 1, none]);
        r.look();
        // The iteration (it takes nothing out).
        let it = r.iterator();
        for _ in 0..16 {
            let key_out = r.e.mem.alloc(4);
            let value_out = r.holder(None);
            let found = r.call(0x0090_6570, &[map, it, key_out, value_out, 1]) & 0xff;
            let key = r.e.mem.u32(key_out);
            let held = r.held(value_out);
            r.answers.extend([found, key, held]);
            if r.e.mem.u8(it + 0xc) & 2 != 0 {
                break;
            }
        }
        // Two removed by value (one of them twice), and the finds after.
        for i in [1usize, 4, 1] {
            let wanted = r.holder(Some(i));
            let key = [1u32, 2, 3, 5, 6, 9][i];
            r.ask(0x0090_66d0, &[face, key % 4, wanted]);
        }
        for (i, key) in [1u32, 2, 3, 5, 6, 9].into_iter().enumerate() {
            let wanted = r.holder(Some(i));
            r.ask(0x0090_6820, &[face, key % 4, wanted]);
        }
        r.look();
        r.call(0x0090_64e0, &[map]);
        r.note(map);
        r.end()
    }

    /// The tree node map's life (plain words; its `AllocateInterface` is `00665e30`): `00665cb0` ..
    /// `006661e0`, with the find and remove by value (`0044e820`, `0044d3f0`).
    fn tree_life(spec: &str) -> Life {
        let mut r = Run::start(spec);
        let map = r.map;
        let made = r.call(0x0066_5cb0, &[map, 2, 4, 3]);
        r.answers.push(u32::from(made == map));
        r.look();
        let face = r.call(0x0044_9f80, &[map]);
        let word = r.e.mem.alloc(4);
        for key in [1u32, 2, 3, 5, 6, 9] {
            r.e.mem.set_u32(word, 0x100 + key);
            r.ask(0x0044_a130, &[face, key, word, 0]);
        }
        let value = r.e.mem.alloc(4);
        for key in [1u32, 2, 3, 5, 6, 9, 10] {
            r.e.mem.set_u32(value, 0x100 + key);
            r.ask(0x0044_e820, &[face, key % 4, value]);
        }
        r.look();
        for key in [2u32, 9, 2] {
            r.e.mem.set_u32(value, 0x100 + key);
            r.ask(0x0044_d3f0, &[face, key % 4, value]);
        }
        let out = r.e.mem.alloc(4);
        for key in [1u32, 2, 3, 5, 6, 9] {
            r.e.mem.set_u32(out, 0x5a5a_5a5a);
            r.ask(0x0044_9530, &[map, key, out]);
            r.note(out);
        }
        r.look();
        r.call(0x0066_61e0, &[map]);
        r.note(map);
        r.end()
    }

    /// `life` in every form against stage 1, which answers more than `floor` times.
    fn every_form(life: fn(&str) -> Life, floor: usize) {
        let stage1 = life("lockfree");
        assert!(
            !stage1.heap.is_empty(),
            "stage 1 allocates in the guest heap"
        );
        assert!(
            stage1.answers.len() > floor,
            "{} answers",
            stage1.answers.len()
        );
        for spec in ["lockfree:dual", "lockfree:moved", "lockfree:freed"] {
            let form = life(spec);
            assert_eq!(form.answers, stage1.answers, "{spec}: the answers");
            assert_eq!(form.references, stage1.references, "{spec}: the references");
            assert!(form.poison_held, "{spec}: the poison held");
            assert!(
                form.slab_after.is_empty(),
                "{spec}: left in the slab: {:?}",
                form.slab_after
            );
            if spec == "lockfree:freed" {
                assert!(
                    form.heap.is_empty(),
                    "K2 makes no guest block: {:?}",
                    form.heap
                );
            } else {
                assert_eq!(form.heap, stage1.heap, "{spec}: the guest heap of stage 1");
            }
            if spec == "lockfree:dual" {
                let (compared, differed) = form.dual.expect("a dual run");
                assert!(compared > 100, "{spec}: {compared} compared");
                assert_eq!(differed, 0, "{spec}");
            }
        }
    }

    #[test]
    fn a_map_of_counted_values_lives_alike_in_every_form() {
        every_form(counted_life, 40);
    }

    #[test]
    fn a_map_of_plain_words_lives_alike_in_every_form() {
        every_form(words_life, 40);
    }

    #[test]
    fn the_lip_task_map_lives_alike_in_every_form() {
        every_form(lip_life, 20);
    }

    #[test]
    fn the_tree_node_map_lives_alike_in_every_form() {
        every_form(tree_life, 20);
    }
}

// The task manager's map (`task_map`): 64-bit keys, 0x10-byte nodes.

/// The task map's stand-ins for its vtable, past `.text` and the 32-bit maps' ones.
const TASK_VT_FN: u32 = 0x00ff_2000;
/// What the class's vtables hold at +0x34 and +0x38: the key compare (typed) and the equality
/// (`0084b950`, translated).
const KEY_NOT_BELOW: u32 = 0x00c3_f6b0;
const KEYS_EQUAL: u32 = 0x0084_b950;
/// `00c41f40`, the retirement of an unlinked node: a stand-in that keeps the node it was given.
const RETIRE_TASK_NODE: u32 = 0x00c4_1f40;
/// A stand-in key compare below `00c3f6b0` (inside `00c3f690`, not a function's start), so a test of
/// the slot that is not exactly `00c3f6b0` shows.
const LOW_COMPARE: u32 = 0x00c3_f6a0;
/// Words the task map's stand-ins keep: the node last retired, what the compare changes when it
/// meets the node with key 5 (0 nothing, 1 the node after it marked deleted, 2 the node after it
/// unlinked; once), and that node's address; the address of bucket 3's first node.
const W_RETIRED: u32 = WORLD + 0x40;
const W_MEANWHILE: u32 = WORLD + 0x44;
const W_FIVE: u32 = WORLD + 0x48;
const W_SEVEN: u32 = WORLD + 0x4c;

/// The world's node keys and those looked for, `(low, high)`: below, at and past each node, low
/// words past 2^31 (compared unsigned), high words negative (compared signed), the smallest and
/// largest keys.
const TASK_KEYS: &[(u32, u32)] = &[
    (0, 0),
    (5, 0),
    (6, 0),
    (0x8000_0000, 0),
    (0x8000_0001, 0),
    (3, 1),
    (4, 1),
    (0x10, 0xffff_ffff),
    (0x0f, 0xffff_ffff),
    (0x11, 0xffff_ffff),
    (0, 0x8000_0000),
    (0xffff_ffff, 0x7fff_ffff),
    (7, 0),
    (11, 0),
    (12, 0),
];
const TASK_KEY_PICKS: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14];

/// A task map node with the 64-bit key and a counted task, linked to `next`.
fn task_node(e: &mut Engine, low: u32, high: u32, next: u32) -> u32 {
    let task = ref_object(e, 3);
    let n = e.mem.alloc(0x10);
    e.mem.set_u32(n, low);
    e.mem.set_u32(n + 4, high);
    e.mem.set_u32(n + 8, task);
    e.mem.set_u32(n + 0xc, next);
    n
}

/// The task map's stand-in key compare: the exe's, answering with junk above the low byte (the exe
/// reads only that byte); the compare at the node with key 5 first does what [`W_MEANWHILE`] says,
/// as another thread's remove would.
fn stand_in_compare(e: &mut Engine, a: &[u32]) -> Ret {
    let meanwhile = e.mem.u32(W_MEANWHILE);
    if meanwhile != 0 && a[1] == 5 && a[2] == 0 {
        e.mem.set_u32(W_MEANWHILE, 0);
        let five = e.mem.u32(W_FIVE);
        let after = e.mem.u32(five + 0xc) & !1;
        let beyond = e.mem.u32(after + 0xc);
        if meanwhile == 1 {
            e.mem.set_u32(after + 0xc, beyond | 1);
        } else {
            e.mem.set_u32(five + 0xc, beyond);
        }
    }
    let node = ((u64::from(a[2]) << 32) | u64::from(a[1])) as i64;
    let key = ((u64::from(a[4]) << 32) | u64::from(a[3])) as i64;
    ret(0x5a00 | u32::from(node >= key))
}

/// The task map's stand-ins: the key compare past `.text` and below `00c3f6b0`, the equality (junk
/// above the low byte too) and the retirement.
fn register_task_map_functions(e: &mut Engine) {
    e.register(TASK_VT_FN + 0x34, stand_in_compare);
    e.register(LOW_COMPARE, stand_in_compare);
    e.register(TASK_VT_FN + 0x38, |_, a| {
        ret(0x5a00 | u32::from(a[1] == a[3] && a[2] == a[4]))
    });
    e.register(RETIRE_TASK_NODE, |e, a| {
        e.mem.set_u32(W_RETIRED, a[1]);
        ret(0)
    });
}

/// The task map world: buckets 0 empty, 1 = [5, 2^31, (3, 1)], 2 = [(0x10, -1), 0], 3 = [7
/// (deleted), 9 (deleted), 11]. Its vtable holds, by `compares`: 0 the exe's compares, 1 the
/// stand-ins past `.text`, 2 the stand-in key compare below `00c3f6b0` and the stand-in equality.
/// Answers the thread's interface.
fn task_world(e: &mut Engine, compares: u32, meanwhile: u32) -> u32 {
    register_map_functions(e);
    register_task_map_functions(e);
    e.map(WORLD, 0x1000);
    let vt = e.mem.alloc(0x48);
    for slot in (0..0x48).step_by(4) {
        e.mem.set_u32(vt + slot, TASK_VT_FN + slot);
    }
    match compares {
        0 => {
            e.mem.set_u32(vt + 0x34, KEY_NOT_BELOW);
            e.mem.set_u32(vt + 0x38, KEYS_EQUAL);
        }
        2 => e.mem.set_u32(vt + 0x34, LOW_COMPARE),
        _ => {}
    }
    let map = e.mem.alloc(0x40);
    e.mem.set_u32(map, vt);
    let refs = e.mem.alloc(3 * 2 * 4);
    e.mem.set_u32(map + 4, refs);
    e.mem.set_u32(map + 8, NUM_BUCKETS);
    let buckets = e.mem.alloc(NUM_BUCKETS * 4);
    e.mem.set_u32(map + 0xc, buckets);
    let last = task_node(e, 3, 1, 0);
    let big = task_node(e, 0x8000_0000, 0, last);
    let five = task_node(e, 5, 0, big);
    e.mem.set_u32(buckets + 4, five);
    let zero = task_node(e, 0, 0, 0);
    let negative = task_node(e, 0x10, 0xffff_ffff, zero);
    e.mem.set_u32(buckets + 8, negative);
    let eleven = task_node(e, 11, 0, 0);
    let nine = task_node(e, 9, 0, eleven | 1);
    let seven = task_node(e, 7, 0, nine | 1);
    e.mem.set_u32(buckets + 12, seven);
    let face = e.mem.alloc(0x24);
    e.mem.set_u32(face, map);
    e.mem.set_u32(face + 4, refs);
    e.mem.set_u32(face + 8, refs + 4);
    e.mem.set_u32(face + 0xc, refs + 8);
    e.mem.set_u32(W_MEANWHILE, meanwhile);
    e.mem.set_u32(W_FIVE, five);
    e.mem.set_u32(W_SEVEN, seven);
    face
}

/// The words a key compare's halves take: zero, one, the largest positive and smallest negative
/// signed words (the largest and next unsigned ones), and all ones.
const KEY_WORDS: &[u32] = &[0, 1, 0x7fff_ffff, 0x8000_0000, 0xffff_ffff];

/// `00c3f6b0`, the task map's key compare: high words that differ signed but not unsigned and the
/// other way, equal high words with low words that differ unsigned but not signed.
#[test]
fn task_map_key_not_below() {
    Diff::new(entry!(
        0x00c3_f6b0,
        task_map::key_not_below(Ptr, u32, u32, u32, u32) -> bool
    ))
    .family(&lockfree::LOCKFREE)
    .inputs(&[
        Input::Of(KEY_WORDS),
        Input::Of(KEY_WORDS),
        Input::Of(KEY_WORDS),
        Input::Of(KEY_WORDS),
    ])
    .max_cases(5 * 5 * 5 * 5)
    .setup(|_, case| {
        let mut words = vec![0x0300_0000];
        words.extend(case.words());
        words
    })
    .run()
    .assert_same();
}

/// `00c416a0`, the task map's search: every bucket and key, with the exe's compares (the typed one
/// called directly) or stand-ins above or below `00c3f6b0` (through the vtable), with the first
/// compare-exchange failing or none.
#[test]
fn task_map_search() {
    let report = Diff::new(entry!(
        0x00c4_16a0,
        task_map::search(Ptr, u32, u32, u32) -> bool
    ))
    .family(&lockfree::LOCKFREE)
    .ignore_calls(INLINED)
    .max_calls(MAX_CALLS)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(TASK_KEY_PICKS),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
    ])
    .max_cases(4 * 15 * 3 * 2)
    .setup(|e, case| {
        let face = task_world(e, case.word(2), 0);
        fail_cas(e, case.word(3));
        let (low, high) = TASK_KEYS[case.word(1) as usize];
        vec![face, case.word(0), low, high]
    })
    .run();
    report.assert_same();
    assert!(
        report.direct_runs == 0 || report.direct_calls > 0,
        "the compare went direct nowhere"
    );
}

/// `00c416a0` in bucket 1 with another thread marking deleted, or unlinking, the node after the one
/// the search compares (the stand-in compare does it once, at the node with key 5): every key, with
/// the first compare-exchange (the unlink of the node marked) failing or not.
#[test]
fn task_map_search_meanwhile() {
    Diff::new(entry!(
        0x00c4_16a0,
        task_map::search(Ptr, u32, u32, u32) -> bool
    ))
    .family(&lockfree::LOCKFREE)
    .ignore_calls(INLINED)
    .max_calls(MAX_CALLS)
    .inputs(&[
        Input::Of(TASK_KEY_PICKS),
        Input::Of(&[1, 2]),
        Input::Of(&[0, 1]),
    ])
    .max_cases(15 * 2 * 2)
    .setup(|e, case| {
        let face = task_world(e, 1, case.word(1));
        fail_cas(e, case.word(2));
        let (low, high) = TASK_KEYS[case.word(0) as usize];
        vec![face, 1, low, high]
    })
    .run()
    .assert_same();
}

/// `00c416a0` in bucket 3 with the interface's next-node slot naming the first node's own link: the
/// next node's publish then clears that link's mark, so the link read again after it differs and
/// the search starts again, as when another thread changes the link between the two reads. Every
/// key, with the exe's compares or stand-ins.
///
/// The other re-read the search makes with nothing in between, of the bucket head after the current
/// node's publish, can't be made to differ here: the publish stores the very value it is compared
/// with, and nothing else runs between the two reads, so only another thread could change the head
/// (a test would need a hook on memory accesses).
#[test]
fn task_map_search_next_link_changed() {
    Diff::new(entry!(
        0x00c4_16a0,
        task_map::search(Ptr, u32, u32, u32) -> bool
    ))
    .family(&lockfree::LOCKFREE)
    .ignore_calls(INLINED)
    .max_calls(MAX_CALLS)
    .inputs(&[Input::Of(TASK_KEY_PICKS), Input::Of(&[0, 1])])
    .max_cases(15 * 2)
    .setup(|e, case| {
        let face = task_world(e, case.word(1), 0);
        let seven = e.mem.u32(W_SEVEN);
        e.mem.set_u32(face + 4, seven + 0xc);
        let (low, high) = TASK_KEYS[case.word(0) as usize];
        vec![face, 3, low, high]
    })
    .run()
    .assert_same();
}

#[test]
fn queued_reference_map_delete() {
    Diff::new(entry!(0x0044_d8c0, queued_maps::queued_reference_map_delete(u32, u32) -> u32))
        .deleting_case()
        .run()
        .assert_same();
}

#[test]
fn anim_idle_map_delete() {
    Diff::new(entry!(0x0044_d980, queued_maps::anim_idle_map_delete(u32, u32) -> u32))
        .deleting_case()
        .run()
        .assert_same();
}

#[test]
fn replacement_kf_list_map_delete() {
    Diff::new(entry!(0x0044_da40, queued_maps::replacement_kf_list_map_delete(u32, u32) -> u32))
        .deleting_case()
        .run()
        .assert_same();
}

#[test]
fn helmet_map_delete() {
    Diff::new(entry!(0x0044_db00, queued_maps::helmet_map_delete(u32, u32) -> u32))
        .deleting_case()
        .run()
        .assert_same();
}

#[test]
fn model_map_delete() {
    Diff::new(entry!(0x0044_dbc0, queued_maps::model_map_delete(u32, u32) -> u32))
        .deleting_case()
        .run()
        .assert_same();
}

#[test]
fn kf_model_map_delete() {
    Diff::new(entry!(0x0044_dbf0, queued_maps::kf_model_map_delete(u32, u32) -> u32))
        .deleting_case()
        .run()
        .assert_same();
}

#[test]
fn texture_map_delete() {
    Diff::new(entry!(0x0044_dc20, queued_maps::texture_map_delete(u32, u32) -> u32))
        .deleting_case()
        .run()
        .assert_same();
}

#[test]
fn loaded_file_map_delete() {
    Diff::new(entry!(0x0044_dce0, queued_maps::loaded_file_map_delete(u32, u32) -> u32))
        .deleting_case()
        .run()
        .assert_same();
}

#[test]
fn iterator_new() {
    Diff::new(entry!(0x006e_c970, map::iterator_new(Ptr<_>) -> Ptr<_>))
        .family(&lockfree::LOCKFREE)
        .inputs(&[])
        .setup(|e, _| {
            let it = e.mem.alloc(16);
            for offset in [0, 4, 8, 12] {
                e.mem.set_u32(it + offset, 0x7654_32ff);
            }
            vec![it]
        })
        .run()
        .assert_same();
}

#[test]
fn iterator_at_end() {
    Diff::new(entry!(0x006e_bde0, map::iterator_at_end(Ptr<_>) -> bool))
        .family(&lockfree::LOCKFREE)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0xfd, 0xfe])])
        .setup(|e, case| {
            let it = e.mem.alloc(16);
            e.mem.set_u32(it + 12, 0xffff_ff00 | case.word(0));
            vec![it]
        })
        .run()
        .assert_same();
}

#[test]
fn delete_tree_node_map() {
    Diff::new(entry!(
        0x0066_61b0,
        map::delete_tree_node_map(Ptr<_>, u32) -> Ptr<_>
    ))
    .deleting_case()
    .run()
    .assert_same();
}

/// The map lock's entry and exit (the dispatch family's): stand-ins here, their bodies in their
/// family's tests.
const LOCK: &[u32] = &[LOCK_ENTER, LOCK_LEAVE];
/// `operator new`'s getter of the memory manager, which the native does in place.
const MANAGER_GETTER: u32 = 0x0040_1020;
/// The scope's entry and exit (the scene family's), by address on both sides.
const SCOPE: &[u32] = &[0x0040_4eb0, 0x0040_4ee0];

/// The locked members of the model loader's maps: the world's map, its interface the thread's or
/// not yet made.
trait LockedCase {
    fn locked_case(self) -> Diff;
}

impl LockedCase for Diff {
    fn locked_case(self) -> Diff {
        self.lockfree_case().goes_by_address(LOCK).scope_local()
    }
}

/// The count read through `009611e0` (the AI family's word at +0x18): 0, a count, one with the
/// high bit.
#[test]
fn map_count() {
    Diff::new(entry!(0x0044_91f0, map::count(Ptr<_>) -> u32))
        .family(&lockfree::LOCKFREE)
        .family(&ai::AI)
        .inputs(&[Input::Of(&[0, 5, 0x8000_0003])])
        .setup(|e, case| {
            let w = world(e, true);
            e.mem.set_u32(w.map + 0x18, case.word(0));
            vec![w.map]
        })
        .run()
        .assert_same();
}

#[test]
fn map_add_word() {
    // Every key (new, present, deleted), replacing or not, the thread's interface made or not.
    Diff::new(entry!(
        0x0044_9580,
        map::add_word(Ptr<_>, u32, u32, u8) -> u8
    ))
    .locked_case()
    .inputs(&[Input::Of(KEYS), Input::Flag, Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(2) != 0);
        let word = e.mem.alloc(4);
        e.mem.set_u32(word, 0x1234_5678);
        vec![w.map, case.word(0), word, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn map_remove_string() {
    Diff::new(entry!(0x0044_95d0, map::remove_string(Ptr<_>, u32) -> u8))
        .locked_case()
        .inputs(&[Input::Of(KEYS), Input::Flag])
        .setup(|e, case| {
            let w = world(e, case.word(1) != 0);
            vec![w.map, case.word(0)]
        })
        .run()
        .assert_same();
}

/// Each bucket, the value of its first, second or third node or none, the thread's interface made
/// or not.
#[test]
fn map_remove_value() {
    Diff::new(entry!(
        0x0044_9700,
        map::remove_value(Ptr<_>, u32, u32) -> u8
    ))
    .locked_case()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
    ])
    .setup(|e, case| {
        let w = world(e, case.word(2) != 0);
        let mut n = e.mem.u32(w.buckets + case.word(0) * 4) & !1;
        for _ in 0..case.word(1) {
            if n != 0 {
                n = e.mem.u32(n + 8) & !1;
            }
        }
        let value = if n == 0 { w.spare } else { e.mem.u32(n + 4) };
        vec![w.map, case.word(0), value]
    })
    .run()
    .assert_same();
}

#[test]
fn map_find_word_unlocked() {
    Diff::new(entry!(
        0x0044_98b0,
        map::find_word_unlocked(Ptr<_>, u32, u32) -> u8
    ))
    .locked_case()
    .translation_calls_plainly(&[0x006e_c9b0])
    .inputs(&[Input::Of(KEYS), Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(1) != 0);
        let out = e.mem.alloc(4);
        e.mem.set_u32(out, 0x5a5a_5a5a);
        vec![w.map, case.word(0), out]
    })
    .run()
    .assert_same();
}

/// The swap of a word that holds the expected value, one that holds another, and the edges of a
/// signed compare.
#[test]
fn node_compare_and_swap() {
    const HELD: &[u32] = &[0, 1, 0x7fff_ffff, 0x8000_0000, u32::MAX];
    Diff::new(entry!(
        0x0044_91c0,
        node::compare_and_swap(Ptr, u32, u32) -> bool
    ))
    .family(&lockfree::LOCKFREE)
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0043_b460])
    .inputs(&[Input::Of(HELD), Input::Of(HELD), Input::Of(HELD)])
    .max_cases(HELD.len().pow(3))
    .setup(|e, case| {
        register_map_functions(e);
        let link = e.mem.alloc(4);
        e.mem.set_u32(link, case.word(0));
        vec![link, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

/// The queue interface's push and pop (`0044cd40`, `0044cec0`; not native yet) as stand-ins: the
/// push keeps the words it was handed, the pop hands out the word at `POPPED` and answers whether
/// it was not 0.
const PUSHED: u32 = WORLD + 0x10;
const POPPED: u32 = WORLD + 0x18;
/// The array of queues' slot 4, counted.
const AFTER_PUSH: u32 = WORLD + 0x1c;

fn queue_interface_stand_ins(e: &mut Engine) {
    e.register(0x0044_cd40, |e, a| {
        e.mem.set_u32(PUSHED, a[0]);
        e.mem.set_u32(PUSHED + 4, a[1]);
        ret(0)
    });
    e.register(0x0044_cec0, |e, a| {
        let popped = e.mem.u32(POPPED);
        e.mem.set_u32(a[1], popped);
        ret(0xab00 | u32::from(popped != 0))
    });
    e.register(VT_FN + 0x44, |e, _| {
        let n = e.mem.u32(AFTER_PUSH);
        e.mem.set_u32(AFTER_PUSH, n + 1);
        ret(0)
    });
}

#[test]
fn queue_push() {
    Diff::new(entry!(0x0044_9240, queue::push(Ptr<_>, u32)))
        .locked_case()
        .inputs(&[Input::Of(&[0, 0x1234_5678]), Input::Flag])
        .setup(|e, case| {
            let w = world(e, case.word(1) != 0);
            queue_interface_stand_ins(e);
            vec![w.map, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn queue_pop() {
    Diff::new(entry!(0x0044_9280, queue::pop(Ptr<_>, u32) -> u8))
        .locked_case()
        .inputs(&[Input::Of(&[0, 0x1234_5678]), Input::Flag])
        .setup(|e, case| {
            let w = world(e, case.word(1) != 0);
            queue_interface_stand_ins(e);
            e.mem.set_u32(POPPED, case.word(0));
            let out = e.mem.alloc(4);
            e.mem.set_u32(out, 0x6b6b_6b6b);
            vec![w.map, out]
        })
        .run()
        .assert_same();
}

/// An array of three queues, the world's map the one at each index; the array's slot 4 after.
#[test]
fn queue_push_at() {
    Diff::new(entry!(0x0044_9210, queue::push_at(u32, u32, u32)))
        .locked_case()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 0x1234_5678])])
        .setup(|e, case| {
            let w = world(e, true);
            queue_interface_stand_ins(e);
            let vt = e.mem.alloc(8);
            e.mem.set_u32(vt + 4, VT_FN + 0x44);
            let other = ref_object(e, 1);
            let queues = e.mem.alloc(12);
            for k in 0..3 {
                let queue = if k == case.word(0) { w.map } else { other };
                e.mem.set_u32(queues + 4 * k, queue);
            }
            let array = e.mem.alloc(8);
            e.mem.set_u32(array, vt);
            e.mem.set_u32(array + 4, queues);
            vec![array, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// Names: empty, all lower case, upper case letters, a character above 0x7f (sign-extended for
/// `tolower`), digits and punctuation.
const NAMES: &[&[u8]] = &[
    b"\0",
    b"meshes\\a.nif\0",
    b"Meshes\\Armor\\HELMET.NIF\0",
    b"caf\xc9 \xff\x80\0",
    b"0123_-./Z@[`{\0",
];
const NAME_INDICES: &[u32] = &[0, 1, 2, 3, 4];

/// The name `k` in a fresh block.
fn name(e: &mut Engine, k: u32) -> u32 {
    let bytes = NAMES[k as usize];
    let at = e.mem.alloc(bytes.len() as u32 + 4);
    for (i, b) in (0u32..).zip(bytes) {
        e.mem.set_u8(at + i, *b);
    }
    at
}

/// Where the string world's key slots stand in (`STRING_VT_FN + slot`).
const STRING_VT_FN: u32 = 0x00ff_3000;
/// The names in the string world's buckets, lower case as the maps keep them: two the test names
/// reach in another case (1, 2) and one no test name reaches.
const STORED_NAMES: &[&[u8]] = &[
    b"meshes\\a.nif\0",
    b"meshes\\armor\\helmet.nif\0",
    b"textures\\b.dds\0",
];

/// The text at `at`, without its terminator.
fn text_at(e: &Engine, at: u32) -> Vec<u8> {
    (at..)
        .map(|a| e.mem.u8(a))
        .take_while(|&b| b != 0)
        .collect()
}

/// The bucket of a text in the string world: its bytes' sum by the bucket count.
fn text_bucket(text: &[u8], buckets: u32) -> u32 {
    text.iter().map(|&b| u32::from(b)).sum::<u32>() % buckets
}

/// The world with text keys: its map's key slots read the texts (the bucket of a text, a new
/// node's own copy of it, the order and equality of two texts), and its buckets hold
/// [`STORED_NAMES`] in order. `hits` counts the keys found equal.
fn string_world(e: &mut Engine, tls_set: bool, hits: &Rc<Cell<u32>>) -> World {
    let w = world(e, tls_set);
    let vt = e.mem.alloc(0x88);
    for slot in (0..0x88).step_by(4) {
        e.mem.set_u32(vt + slot, VT_FN + slot);
    }
    for slot in [0x24, 0x2c, 0x34, 0x38] {
        e.mem.set_u32(vt + slot, STRING_VT_FN + slot);
    }
    e.mem.set_u32(w.map, vt);
    e.register(STRING_VT_FN + 0x24, |e, a| {
        let buckets = e.mem.u32(a[0] + 8);
        ret(text_bucket(&text_at(e, a[1]), buckets))
    });
    e.register(STRING_VT_FN + 0x2c, |e, a| {
        let text = text_at(e, a[1]);
        let copy = e.mem.alloc(text.len() as u32 + 1);
        for (i, b) in (0u32..).zip(&text) {
            e.mem.set_u8(copy + i, *b);
        }
        ret(copy)
    });
    e.register(STRING_VT_FN + 0x34, |e, a| {
        ret(u32::from(text_at(e, a[1]) >= text_at(e, a[2])))
    });
    let hits = hits.clone();
    e.register_double(STRING_VT_FN + 0x38, move |e, a| {
        let equal = text_at(e, a[1]) == text_at(e, a[2]);
        if equal {
            hits.set(hits.get() + 1);
        }
        ret(u32::from(equal))
    });
    for b in 0..NUM_BUCKETS {
        e.mem.set_u32(w.buckets + 4 * b, 0);
    }
    let mut stored: Vec<&[u8]> = STORED_NAMES.to_vec();
    stored.sort();
    for bytes in stored.into_iter().rev() {
        let key = e.mem.alloc(bytes.len() as u32);
        for (i, b) in (0u32..).zip(bytes) {
            e.mem.set_u8(key + i, *b);
        }
        let slot = w.buckets + 4 * text_bucket(&bytes[..bytes.len() - 1], NUM_BUCKETS);
        let head = e.mem.u32(slot);
        let n = node(e, key, head);
        e.mem.set_u32(slot, n);
    }
    w
}

/// The string maps' members: the C runtime's `tolower`, `strcmp` and `strlen` and `operator new`
/// native too, as in play.
trait StringCase {
    fn string_case(self) -> Diff;
    /// A key member (`this` not read) on every pair of names.
    fn on_name_pair(self) -> Diff;
    /// A key iterator's member on a stale block.
    fn on_stale_iterator(self) -> Diff;
}

impl StringCase for Diff {
    fn string_case(self) -> Diff {
        self.locked_case()
            .family(&crt::CRT)
            .family(&FORMS)
            .goes_by_address(SCOPE)
            .ignore_calls(&[MANAGER_GETTER])
    }

    fn on_name_pair(self) -> Diff {
        self.string_case()
            .inputs(&[Input::Of(NAME_INDICES), Input::Of(NAME_INDICES)])
            .setup(|e, case| {
                register_map_functions(e);
                let first = name(e, case.word(0));
                let second = name(e, case.word(1));
                vec![0x6b6b_6b6b, first, second]
            })
    }

    fn on_stale_iterator(self) -> Diff {
        self.string_case()
            .inputs(&[])
            .setup(|e, _| vec![stale_block(e, 0x120)])
    }
}

/// The map iterators' destructors and scalar deleting destructors, on a stale iterator.
trait IteratorCase {
    fn iterator_drop_case(self) -> Diff;
    /// Every flags word.
    fn iterator_delete_case(self) -> Diff;
}

impl IteratorCase for Diff {
    fn iterator_drop_case(self) -> Diff {
        self.family(&lockfree::LOCKFREE)
            .inputs(&[])
            .setup(|e, _| vec![stale_block(e, 0x20)])
    }

    fn iterator_delete_case(self) -> Diff {
        self.family(&lockfree::LOCKFREE)
            .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_fffe])])
            .setup(|e, case| {
                register_map_functions(e);
                vec![stale_block(e, 0x120), case.word(0)]
            })
    }
}

#[test]
fn string_copy_key() {
    Diff::new(entry!(0x0044_92f0, string_map::copy_key(u32, u32) -> u32))
        .string_case()
        .inputs(&[Input::Of(NAME_INDICES)])
        .setup(|e, case| {
            register_map_functions(e);
            let text = name(e, case.word(0));
            vec![0x6b6b_6b6b, text]
        })
        .run()
        .assert_same();
}

/// Each name against the string world: the lower-cased copy finds the stored name whatever the
/// case (1, and 2 written in mixed case), and misses the rest.
#[test]
fn string_find_lowercase() {
    let hits = Rc::new(Cell::new(0));
    let seen = hits.clone();
    Diff::new(entry!(
        0x0044_93d0,
        string_map::find_lowercase(Ptr<_>, u32, u32) -> u8
    ))
    .string_case()
    .translation_calls_plainly(&[0x006e_c9b0])
    .inputs(&[Input::Of(NAME_INDICES), Input::Flag])
    .setup(move |e, case| {
        let w = string_world(e, case.word(1) != 0, &seen);
        let text = name(e, case.word(0));
        let out = e.mem.alloc(4);
        e.mem.set_u32(out, 0x5a5a_5a5a);
        vec![w.map, text, out]
    })
    .run()
    .assert_same();
    assert!(hits.get() > 0, "no name was found");
}

/// Each name added to the string world, replacing or not: a stored name (1, 2) is there already,
/// the rest are new.
#[test]
fn string_add_lowercase() {
    let hits = Rc::new(Cell::new(0));
    let seen = hits.clone();
    Diff::new(entry!(
        0x0044_9460,
        string_map::add_lowercase(Ptr<_>, u32, u32, u8) -> u8
    ))
    .string_case()
    .inputs(&[Input::Of(NAME_INDICES), Input::Flag, Input::Flag])
    .setup(move |e, case| {
        let w = string_world(e, case.word(2) != 0, &seen);
        let text = name(e, case.word(0));
        let word = e.mem.alloc(4);
        e.mem.set_u32(word, 0x1234_5678);
        vec![w.map, text, word, case.word(1)]
    })
    .run()
    .assert_same();
    assert!(hits.get() > 0, "no name was there already");
}

/// Each name removed from the string world: the stored names (1, 2) go, the rest miss.
#[test]
fn string_remove_lowercase() {
    let hits = Rc::new(Cell::new(0));
    let seen = hits.clone();
    Diff::new(entry!(
        0x0044_97f0,
        string_map::remove_lowercase(Ptr<_>, u32) -> u8
    ))
    .string_case()
    .inputs(&[Input::Of(NAME_INDICES), Input::Flag])
    .setup(move |e, case| {
        let w = string_world(e, case.word(1) != 0, &seen);
        vec![w.map, name(e, case.word(0))]
    })
    .run()
    .assert_same();
    assert!(hits.get() > 0, "no name was removed");
}

#[test]
fn string_copy_key_into() {
    Diff::new(entry!(
        0x0044_9500,
        string_map::copy_key_into(u32, u32, u32)
    ))
    .string_case()
    .inputs(&[Input::Of(NAME_INDICES)])
    .setup(|e, case| {
        register_map_functions(e);
        let source = name(e, case.word(0));
        let buffer = stale_block(e, 0x100);
        let destination = e.mem.alloc(4);
        e.mem.set_u32(destination, buffer);
        vec![0x6b6b_6b6b, source, destination]
    })
    .run()
    .assert_same();
}

/// Every pair of names: equal, below and above, and a byte above 0x7f against a lower one.
#[test]
fn string_key_compares() {
    Diff::new(entry!(0x0044_96d0, string_map::key_not_below(u32, u32, u32) -> bool))
        .on_name_pair()
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_9880, string_map::keys_equal(u32, u32, u32) -> bool))
        .on_name_pair()
        .run()
        .assert_same();
}

/// Each name over 1, 4, 7 and 0x8000_0001 buckets: the hash wraps past 32 bits on the long names,
/// so a signed remainder would differ.
#[test]
fn string_hash() {
    Diff::new(entry!(0x0044_9750, string_map::hash(u32, u32) -> u32))
        .string_case()
        .translation_calls_plainly(&[0x0044_ddc0])
        .inputs(&[Input::Of(NAME_INDICES), Input::Of(&[1, 4, 7, 0x8000_0001])])
        .setup(|e, case| {
            let w = world(e, true);
            e.mem.set_u32(w.map + 8, case.word(1));
            vec![w.map, name(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn string_key_iterators() {
    Diff::new(entry!(0x0044_98e0, string_map::model_iterator_new(u32) -> u32))
        .on_stale_iterator()
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_9920, string_map::clear_key(u32)))
        .on_stale_iterator()
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_9960, string_map::kf_iterator_new(u32) -> u32))
        .on_stale_iterator()
        .run()
        .assert_same();
}

#[test]
fn instance_map_constructors() {
    Diff::new(entry!(0x0044_92c0, instances::model_map_new(u32, u32, u32, u32) -> u32))
        .constructor_case()
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_96a0, instances::kf_model_map_new(u32, u32, u32, u32) -> u32))
        .constructor_case()
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_97c0, instances::loaded_file_map_new(u32, u32, u32, u32) -> u32))
        .constructor_case()
        .run()
        .assert_same();
}

#[test]
fn instance_iterator_destructors() {
    Diff::new(entry!(0x0044_9940, instances::model_iterator_drop(u32)))
        .iterator_drop_case()
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_99a0, instances::kf_iterator_drop(u32)))
        .iterator_drop_case()
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_99c0, instances::reference_iterator_drop(u32)))
        .iterator_drop_case()
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_99e0, instances::anim_idle_iterator_drop(u32)))
        .iterator_drop_case()
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_9a00, instances::map_18_iterator_drop(u32)))
        .iterator_drop_case()
        .run()
        .assert_same();
}

/// The iterators' scalar deleting destructors, on a stale iterator, every flags word.
#[test]
fn instance_iterator_deletes() {
    Diff::new(entry!(0x0044_9ae0, instances::model_key_iterator_delete(u32, u32) -> u32))
        .iterator_delete_case()
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_9b10, instances::model_iterator_delete(u32, u32) -> u32))
        .iterator_delete_case()
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_9b40, instances::kf_key_iterator_delete(u32, u32) -> u32))
        .iterator_delete_case()
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_9b70, instances::kf_iterator_delete(u32, u32) -> u32))
        .iterator_delete_case()
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_9ba0, instances::reference_iterator_delete(u32, u32) -> u32))
        .iterator_delete_case()
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_9bd0, instances::anim_idle_iterator_delete(u32, u32) -> u32))
        .iterator_delete_case()
        .run()
        .assert_same();
}

/// The maps' scalar deleting destructors, on the world's map emptied, with an interface manager or
/// none, every flags word.
#[test]
fn instance_map_deletes() {
    Diff::new(entry!(0x0044_9a50, instances::model_map_delete(u32, u32) -> u32))
        .deleting_case()
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_9a80, instances::kf_model_map_delete(u32, u32) -> u32))
        .deleting_case()
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_9ab0, instances::loaded_file_map_delete(u32, u32) -> u32))
        .deleting_case()
        .run()
        .assert_same();
}

/// The word the stale blocks of the batch's tests are filled with.
const STALE: u32 = 0x6b6b_6b6b;

/// A block of `size` bytes, every word [`STALE`].
fn filled(e: &mut Engine, size: u32) -> u32 {
    let b = e.mem.alloc(size);
    for off in (0..size).step_by(4) {
        e.mem.set_u32(b + off, STALE);
    }
    b
}

/// Where the batch's stand-ins read the case's answer word and count their calls.
const ANSWER: u32 = WORLD + 0x40;
const CALLS: u32 = WORLD + 0x44;

/// Counts a stand-in's call at [`CALLS`].
fn count_call(e: &mut Engine) {
    let n = e.mem.u32(CALLS);
    e.mem.set_u32(CALLS, n + 1);
}

/// The map's offer slot (+0x18): takes the bucket whose index is the case's answer word.
fn offer_stand_in(e: &mut Engine) {
    e.register(VT_FN + 0x18, |e, a| {
        count_call(e);
        ret(u32::from(a[1] == e.mem.u32(ANSWER)) | 0x6b6b_6b00)
    });
}

#[test]
fn map_offer() {
    // No bucket, one, four; the bucket that takes it the first, the last, or none; a value or none.
    Diff::new(entry!(0x0044_bdb0, map::offer(Ptr<_>, u32) -> u8))
        .node_case()
        .inputs(&[Input::Of(&[0, 1, 4]), Input::Of(&[0, 3, 9]), Input::Flag])
        .setup(|e, case| {
            let w = world(e, true);
            offer_stand_in(e);
            e.mem.set_u32(w.map + 8, case.word(0));
            e.mem.set_u32(ANSWER, case.word(1));
            let value = if case.word(2) != 0 { w.spare } else { 0 };
            vec![w.map, value]
        })
        .run()
        .assert_same();
}

#[test]
fn map_offer_stops_at_the_bucket_that_takes_it() {
    for (buckets, taker, calls, taken) in [(4, 0, 1, 1), (4, 3, 4, 1), (4, 9, 4, 0), (0, 0, 0, 0)] {
        let mut e = Engine::new();
        let w = world(&mut e, true);
        offer_stand_in(&mut e);
        e.mem.set_u32(w.map + 8, buckets);
        e.mem.set_u32(ANSWER, taker);
        let got = e.call(0x0044_bdb0, &args![w.map, w.spare]).u8();
        assert_eq!((e.mem.u32(CALLS), got), (calls, taken));
    }
}

#[test]
fn map_key_not_below() {
    Diff::new(entry!(
        0x0044_c1c0,
        map::key_not_below(Ptr<_>, u32, u32) -> bool
    ))
    .family(&lockfree::LOCKFREE)
    .inputs(&[Input::Of(&[STALE]), Input::Word, Input::Word])
    .run()
    .assert_same();
}

#[test]
fn map_bucket_of() {
    Diff::new(entry!(0x0044_caa0, map::bucket_of(Ptr<_>, u32) -> u32))
        .family(&lockfree::LOCKFREE)
        .inputs(&[Input::Of(&[1, 3, 0x10, 0xffff_ffff]), Input::Word])
        .setup(|e, case| {
            let map = filled(e, 0x40);
            e.mem.set_u32(map + 8, case.word(0));
            vec![map, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn map_copy_key() {
    Diff::new(entry!(0x0044_cac0, map::copy_key(Ptr<_>, u32, Ptr<_>)))
        .family(&lockfree::LOCKFREE)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let out = filled(e, 8);
            vec![STALE, case.word(0), out]
        })
        .run()
        .assert_same();
}

#[test]
fn map_bucket_head() {
    Diff::new(entry!(0x0044_ee20, map::bucket_head(Ptr<_>, u32) -> Ptr<_>))
        .family(&lockfree::LOCKFREE)
        .inputs(&[Input::Of(&[0, 3, 0x4000_0001, 0xffff_ffff])])
        .setup(|e, case| {
            let map = filled(e, 0x40);
            e.mem.set_u32(map + 0xc, 0x0123_4560);
            vec![map, case.word(0)]
        })
        .run()
        .assert_same();
}

/// A marked pointer word in a stale block, its address.
fn marked_word(e: &mut Engine, word: u32) -> u32 {
    let b = filled(e, 12);
    e.mem.set_u32(b + 4, word);
    b + 4
}

#[test]
fn node_marked_node() {
    Diff::new(entry!(0x0044_dec0, node::marked_node(Ptr<_>) -> Ptr<_>))
        .family(&lockfree::LOCKFREE)
        .inputs(&[Input::Word])
        .setup(|e, case| vec![marked_word(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn node_marked_node_again() {
    Diff::new(entry!(
        0x0044_df00,
        node::marked_node_again(Ptr<_>) -> Ptr<_>
    ))
    .family(&lockfree::LOCKFREE)
    .inputs(&[Input::Word])
    .setup(|e, case| vec![marked_word(e, case.word(0))])
    .run()
    .assert_same();
}

#[test]
fn node_is_marked() {
    Diff::new(entry!(0x0044_dff0, node::is_marked(Ptr<_>) -> bool))
        .family(&lockfree::LOCKFREE)
        .inputs(&[Input::Word])
        .setup(|e, case| vec![marked_word(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn node_is_deleted() {
    Diff::new(entry!(0x0044_df20, node::is_deleted(Ptr<_>) -> bool))
        .family(&lockfree::LOCKFREE)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let n = filled(e, 0xc);
            e.mem.set_u32(n + 8, case.word(0));
            vec![n]
        })
        .run()
        .assert_same();
}

#[test]
fn node_set_mark() {
    // Only the low byte of the flag counts: 0x100 clears.
    Diff::new(entry!(0x0044_e010, node::set_mark(Ptr<_>, bool)))
        .family(&lockfree::LOCKFREE)
        .inputs(&[Input::Word, Input::Of(&[0, 1, 0x100, 0x6b6b_6b01])])
        .setup(|e, case| vec![marked_word(e, case.word(0)), case.word(1)])
        .run()
        .assert_same();
}

#[test]
fn tls_get_value() {
    Diff::new(entry!(0x0044_d5b0, manager::tls_get_value(u32) -> u32))
        .node_case()
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            let _ = world(e, true);
            e.mem.set_u32(W_TLS, case.word(1));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn tls_alloc() {
    Diff::new(entry!(0x0044_e330, manager::tls_alloc() -> u32))
        .node_case()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let _ = world(e, true);
            e.mem.set_u32(ANSWER, case.word(0));
            e.register(TLS_ALLOC, |e, _| ret(e.mem.u32(ANSWER)));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn tls_set_value() {
    Diff::new(entry!(0x0044_e340, manager::tls_set_value(u32, u32) -> u32))
        .node_case()
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            let _ = world(e, true);
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn tls_free() {
    Diff::new(entry!(0x0044_e360, manager::tls_free(u32) -> u32))
        .node_case()
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            let _ = world(e, true);
            e.mem.set_u32(ANSWER, case.word(1));
            e.register(TLS_FREE, |e, a| ret(e.mem.u32(ANSWER) ^ a[0]));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn holder_copy_pointer() {
    Diff::new(entry!(
        0x0044_e370,
        holder::copy_pointer(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .family(&lockfree::LOCKFREE)
    .goes_by_address(OTHER_FAMILIES)
    .ignore_calls(HOLDER_INLINED)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let w = world(e, true);
        let this = filled(e, 4);
        let source = holder_of(e, if case.word(0) != 0 { w.spare } else { 0 });
        vec![this, source]
    })
    .run()
    .assert_same();
}

/// A queue in guest memory: its referenced-node slots (two a thread), its interface manager (its
/// thread count first), its delete batch size, its list of nodes from `pHead`, and a thread's
/// interface whose retired list holds `retired` nodes; `named` of them a slot still names.
#[derive(Clone, Copy)]
struct Queue {
    queue: u32,
    manager: u32,
    face: u32,
}

const QUEUE_THREADS: u32 = 3;

/// A queue node (8 bytes, holder empty) or a retired one's 0xc-byte block, which `0044ed50` frees.
fn queue_node(e: &mut Engine, next: u32) -> u32 {
    let n = filled(e, 0xc);
    e.mem.set_u32(n, next);
    e.mem.set_u32(n + 4, 0);
    n
}

fn queue(e: &mut Engine, listed: u32, retired: u32, named: u32, batch: u32) -> Queue {
    let _ = world(e, true);
    let q = filled(e, 0x30);
    let slots = e.mem.alloc(QUEUE_THREADS * 2 * 4);
    e.mem.set_u32(q + 0x10, slots);
    let manager = filled(e, 0x10);
    e.mem.set_u32(manager, QUEUE_THREADS);
    e.mem.set_u32(manager + 4, 9);
    let entries = e.mem.alloc(QUEUE_THREADS * 8);
    e.mem.set_u32(manager + 8, entries);
    e.mem.set_u32(manager + 0xc, 1);
    e.mem.set_u32(q + 0x14, manager);
    e.mem.set_u32(q + 0xc, batch);
    e.mem.set_u32(q + 0x18, 7);
    e.mem.set_u32(q + 0x20, 0);
    e.mem.set_u32(q + 0x24, 0);
    let mut head = 0;
    for _ in 0..listed {
        head = queue_node(e, head);
    }
    e.mem.set_u32(q + 4, head);
    e.mem.set_u32(q + 8, head);
    let face = filled(e, 0x14);
    e.mem.set_u32(face, q);
    e.mem.set_u32(face + 4, slots);
    e.mem.set_u32(face + 8, slots + 4);
    let mut list = 0;
    for i in 0..retired {
        let n = queue_node(e, 0);
        e.mem.set_u32(n + 4, list);
        list = n;
        if i < named {
            e.mem.set_u32(slots + 4 * (2 * i + 1), n);
        }
    }
    e.mem.set_u32(face + 0xc, retired);
    e.mem.set_u32(face + 0x10, list);
    e.mem.set_u32(entries + 4, face);
    Queue {
        queue: q,
        manager,
        face,
    }
}

/// [`INLINED`] less the queue's thread count (`0044f3e0`) and the leaf getter `00559450`, which the
/// queue's typed code calls as functions.
const QUEUE_INLINED: &[u32] = &[
    0x0040_fbe0,
    0x0044_b4b0,
    0x0044_d7f0,
    0x0044_ddc0,
    0x0044_de20,
    0x0044_de40,
    0x0044_de80,
    0x0044_dec0,
    0x0044_df00,
    0x0044_df20,
    0x0044_dff0,
    0x0044_e010,
    0x0044_edb0,
    0x0044_ee20,
    0x0052_9000,
    0x0053_7e90,
    0x0066_65a0,
    0x006e_bde0,
    0x006e_cba0,
    0x006e_cd40,
    0x0072_6070,
    0x0092_c870,
    0x0096_a2d0,
];

/// [`INLINED`] less the count taken (`0092c870`), which [`holder::copy_pointer`] calls itself.
const HOLDER_INLINED: &[u32] = &[
    0x0040_fbe0,
    0x0044_b4b0,
    0x0044_d7f0,
    0x0044_ddc0,
    0x0044_de20,
    0x0044_de40,
    0x0044_de80,
    0x0044_dec0,
    0x0044_df00,
    0x0044_df20,
    0x0044_dff0,
    0x0044_e010,
    0x0044_edb0,
    0x0044_ee20,
    0x0044_f3e0,
    0x0052_9000,
    0x0053_7e90,
    0x0055_9450,
    0x0066_65a0,
    0x006e_bde0,
    0x006e_cba0,
    0x006e_cd40,
    0x0072_6070,
    0x0096_a2d0,
];
/// The leaf getters the queue's typed code calls: by address on both sides, so the calls compare.
const QUEUE_LEAVES: &[u32] = &[0x0055_9450, 0x0072_6070, 0x0084_e3a0];

trait QueueCases {
    fn queue_case(self) -> Diff;
}

impl QueueCases for Diff {
    fn queue_case(self) -> Diff {
        self.family(&lockfree::LOCKFREE)
            .goes_by_address(OTHER_FAMILIES)
            .goes_by_address(QUEUE_LEAVES)
            .ignore_calls(QUEUE_INLINED)
            .max_calls(MAX_CALLS)
            .scope_local()
    }
}

#[test]
fn queue_construct_interface() {
    Diff::new(entry!(
        0x0044_cd00,
        queue::construct_interface(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .family(&lockfree::LOCKFREE)
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, case| {
        let block = filled(e, 0x14);
        vec![block, case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn queue_construct_node() {
    Diff::new(entry!(0x0044_dfc0, queue::construct_node(Ptr<_>) -> Ptr<_>))
        .queue_case()
        .inputs(&[])
        .setup(|e, _| {
            let _ = world(e, true);
            vec![filled(e, 8)]
        })
        .run()
        .assert_same();
}

#[test]
fn queue_thread_count() {
    Diff::new(entry!(0x0044_f3e0, queue::thread_count(Ptr<_>) -> u32))
        .queue_case()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let q = queue(e, 0, 0, 0, 0);
            e.mem.set_u32(q.manager, case.word(0));
            vec![q.queue]
        })
        .run()
        .assert_same();
}

#[test]
fn queue_scan_retired() {
    // None, one, three retired; none, one, all of them named by a slot.
    Diff::new(entry!(0x0044_eed0, queue::scan_retired(Ptr<_>)))
        .queue_case()
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            let q = queue(e, 0, case.word(0), case.word(1), 100);
            vec![q.face]
        })
        .run()
        .assert_same();
}

#[test]
fn queue_scan_retired_sizes_the_copy_overflow_to_all_ones() {
    // 0x2000_0000 threads: two slots each is 0x4000_0000 words, 2^32 bytes.
    Diff::new(entry!(0x0044_eed0, queue::scan_retired(Ptr<_>)))
        .queue_case()
        .inputs(&[Input::Of(&[0x1fff_ffff, 0x2000_0000])])
        .setup(|e, case| {
            let q = queue(e, 0, 0, 0, 100);
            e.mem.set_u32(q.manager, case.word(0));
            e.register(0x0040_1000, |e, a| {
                e.mem.set_u32(ANSWER, a[0]);
                ret(0)
            });
            e.register(0x0040_1460, |_, _| ret(0));
            e.register(0x0040_1030, |_, _| ret(0));
            vec![q.face]
        })
        .run()
        .assert_same();
}

#[test]
fn queue_retire() {
    // The count one short of the batch or not: the scan runs or not.
    Diff::new(entry!(0x0044_e4f0, queue::retire(Ptr<_>, Ptr<_>)))
        .queue_case()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[3, 4])])
        .setup(|e, case| {
            let q = queue(e, 0, case.word(0), 0, case.word(1));
            let n = queue_node(e, 0);
            vec![q.face, n]
        })
        .run()
        .assert_same();
}

#[test]
fn queue_destroy_interface() {
    Diff::new(entry!(0x0044_f400, queue::destroy_interface(Ptr<_>)))
        .queue_case()
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, case| vec![queue(e, 0, case.word(0), 0, 100).face])
        .run()
        .assert_same();
}

#[test]
fn queue_delete_interface() {
    Diff::new(entry!(
        0x0044_f3b0,
        queue::delete_interface(Ptr<_>, u32) -> Ptr<_>
    ))
    .queue_case()
    .inputs(&[Input::Of(&[0, 2]), Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, case| vec![queue(e, 0, case.word(0), 0, 100).face, case.word(1)])
    .run()
    .assert_same();
}

#[test]
fn queue_destroy_interface_scans_until_nothing_is_retired() {
    let mut e = Engine::new();
    let q = queue(&mut e, 0, 3, 0, 100);
    e.call_log = Some(vec![]);
    e.call(0x0044_f400, &args![q.face]);
    let log = e.call_log.take().unwrap();
    assert_eq!(log.iter().filter(|c| c.0 == 0x0044_ed50).count(), 3);
    assert_eq!(e.mem.u32(q.face + 0xc), 0);
}

#[test]
fn queue_destroy_manager() {
    // No thread, one, three; the interface of thread 1 with nodes retired or not.
    Diff::new(entry!(0x0044_ee40, manager::destroy_queue_manager(Ptr<_>)))
        .queue_case()
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 2])])
        .setup(|e, case| {
            let q = queue(e, 0, case.word(1), 0, 100);
            e.mem.set_u32(q.manager, case.word(0));
            vec![q.manager]
        })
        .run()
        .assert_same();
}

#[test]
fn queue_delete_manager() {
    Diff::new(entry!(
        0x0044_ed20,
        manager::delete_queue_manager(Ptr<_>, u32) -> Ptr<_>
    ))
    .queue_case()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, case| vec![queue(e, 0, 1, 0, 100).manager, case.word(0)])
    .run()
    .assert_same();
}

#[test]
fn queue_clear() {
    // An empty list, one node, three; kept empty or made afresh; the allocations failing or not.
    Diff::new(entry!(0x0044_e170, queue::clear(Ptr<_>, bool)))
        .queue_case()
        .inputs(&[
            Input::Of(&[0, 1, 3]),
            Input::Of(&[0, 1, 0x100]),
            Input::Flag,
        ])
        .setup(|e, case| {
            let q = queue(e, case.word(0), 0, 0, 100);
            if case.word(2) != 0 {
                e.register(0x0040_1000, |_, _| ret(0));
            }
            vec![q.queue, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn queue_clear_deletes_every_node() {
    let mut e = Engine::new();
    let q = queue(&mut e, 3, 0, 0, 100);
    e.call_log = Some(vec![]);
    e.call(0x0044_e170, &args![q.queue, 1u32]);
    let log = e.call_log.take().unwrap();
    assert_eq!(log.iter().filter(|c| c.0 == 0x0044_ed50).count(), 3);
    assert_eq!(e.mem.u32(q.queue + 4), 0);
}

/// Two 0x20-byte buffers, the second holding distinct bytes, and their addresses.
fn buffers(e: &mut Engine) -> (u32, u32) {
    let to = filled(e, 0x20);
    let from = e.mem.alloc(0x20);
    for i in 0..0x20 {
        e.mem.set_u8(from + i, 0x31 + i as u8);
    }
    (to, from)
}

trait LibraryCases {
    fn library_case(self) -> Diff;
}

impl LibraryCases for Diff {
    fn library_case(self) -> Diff {
        // `_Unchecked` (`0065fe40`) is the face-gen family's.
        self.family(&lockfree::LOCKFREE)
            .goes_by_address(&[0x0065_fe40])
            .goes_by_address(OTHER_FAMILIES)
            .family(&leaf::LEAVES)
            .max_calls(MAX_CALLS)
    }
}

#[test]
fn library_traits_copy_s() {
    Diff::new(entry!(0x0044_ccd0, library::traits_copy_s(u32, u32, u32, u32) -> u32))
        .library_case()
        .inputs(&[Input::Of(&[0x10, 0x20]), Input::Of(&[0, 3, 0x10])])
        .setup(|e, case| {
            let (to, from) = buffers(e);
            vec![to, case.word(0), from, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn library_traits_move_s() {
    Diff::new(entry!(0x0044_d580, library::traits_move_s(u32, u32, u32, u32, u32) -> u32))
        .library_case()
        .inputs(&[
            Input::Word,
            Input::Of(&[0x10, 0x20]),
            Input::Of(&[0, 3, 0x10]),
        ])
        .setup(|e, case| {
            let (to, from) = buffers(e);
            vec![case.word(0), to, case.word(1), from, case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn library_copy_range() {
    Diff::new(entry!(0x0044_d600, library::copy_range(u32, u32, u32) -> u32))
        .library_case()
        .inputs(&[Input::Of(&[0, 4, 12, 0x20])])
        .setup(|e, case| {
            let (to, from) = buffers(e);
            vec![from, from + case.word(0), to]
        })
        .run()
        .assert_same();
}

#[test]
fn library_allocate_words() {
    // 0, the largest count that still allocates (0x3fff_ffff) and the smallest that throws.
    Diff::new(entry!(0x0044_d670, library::allocate_words(u32) -> u32))
        .library_case()
        .inputs(&[Input::Of(&[0, 1, 7, 0x3fff_ffff, 0x4000_0000, 0xffff_ffff])])
        .setup(|e, case| {
            let _ = world(e, true);
            e.mem.set_u32(ANSWER, case.word(0).rotate_left(7) ^ STALE);
            e.register(0x0040_1000, |e, a| ret(e.mem.u32(ANSWER) ^ a[0]));
            e.register(0x00ec_7894, |_, _| panic!("bad_alloc thrown"));
            vec![case.word(0)]
        })
        .expect_stops(|case| case.word(0) >= 0x4000_0000)
        .run()
        .assert_same();
}

#[test]
fn library_bad_alloc_construct() {
    Diff::new(entry!(0x0044_d6c0, library::bad_alloc_construct(Ptr, u32) -> Ptr))
        .library_case()
        .inputs(&[])
        .setup(|e, _| {
            // No message: with one the exception copies it on the C runtime's heap.
            vec![filled(e, 0xc), 0]
        })
        .run()
        .assert_same();
}

/// A `bad_alloc` that owns no text.
fn bad_alloc(e: &mut Engine) -> u32 {
    let this = filled(e, 0xc);
    e.mem.set_u32(this + 4, 0);
    e.mem.set_u32(this + 8, 0);
    this
}

#[test]
fn library_bad_alloc_destroy() {
    Diff::new(entry!(0x0044_d6f0, library::bad_alloc_destroy(Ptr)))
        .library_case()
        .inputs(&[])
        .setup(|e, _| vec![bad_alloc(e)])
        .run()
        .assert_same();
}

#[test]
fn library_bad_alloc_delete() {
    Diff::new(entry!(0x0044_d710, library::bad_alloc_delete(Ptr, u32) -> Ptr))
        .library_case()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, case| {
            e.register(0x0040_1030, |e, a| {
                e.mem.set_u32(a[0], 0x0f0f_0f0f);
                ret(0)
            });
            vec![bad_alloc(e), case.word(0)]
        })
        .run()
        .assert_same();
}

/// A counter's virtual functions past `.text`: the index of a key, whether it counts it.
const COUNTER_FN: u32 = 0x00ff_2000;

#[test]
fn library_uncount_item() {
    Diff::new(entry!(0x0044_e050, library::uncount_item(Ptr, Ptr) -> bool))
        .library_case()
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            let _ = world(e, true);
            e.register(COUNTER_FN + 0x24, |_, a| ret(a[1].wrapping_add(a[2]) % 4));
            e.register(COUNTER_FN + 0x14, |_, a| ret((a[1] ^ a[2]) & 0x101));
            let vt = e.mem.alloc(0x28);
            for slot in (0..0x28).step_by(4) {
                e.mem.set_u32(vt + slot, COUNTER_FN + slot);
            }
            let this = filled(e, 0x5c);
            e.mem.set_u32(this, vt);
            let counts = e.mem.alloc(16);
            for i in 0..4 {
                e.mem.set_u32(counts + 4 * i, 10 + i);
            }
            e.mem.set_u32(this + 0x54, counts);
            e.mem.set_u32(this + 0x58, 40);
            let item = filled(e, 0x18);
            e.mem.set_u32(item + 0x10, case.word(0));
            e.mem.set_u32(item + 0x14, case.word(1));
            vec![this, item]
        })
        .run()
        .assert_same();
}

#[test]
fn library_item_key() {
    Diff::new(entry!(0x0044_e0d0, library::item_key(Ptr) -> u64))
        .library_case()
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            let item = filled(e, 0x18);
            e.mem.set_u32(item + 0x10, case.word(0));
            e.mem.set_u32(item + 0x14, case.word(1));
            vec![item]
        })
        .run()
        .assert_same();
}

/// A stream whose write function answers the case's word mixed with its words and records them.
fn stream(e: &mut Engine, answer: u32) -> u32 {
    let _ = world(e, true);
    e.mem.set_u32(ANSWER, answer);
    e.register(COUNTER_FN + 0x80, |e, a| {
        for (i, w) in a.iter().take(5).enumerate() {
            e.mem.set_u32(WORLD + 0x60 + 4 * i as u32, *w);
        }
        ret(e.mem.u32(ANSWER) ^ a[2])
    });
    let s = filled(e, 0x10);
    e.mem.set_u32(s + 0xc, COUNTER_FN + 0x80);
    e.mem.set_u32(s + 4, 0x100);
    s
}

#[test]
fn library_stream_write() {
    Diff::new(entry!(0x0044_e120, library::stream_write(Ptr, u32, u32, u32, u32) -> u32))
        .library_case()
        .inputs(&[Input::Word, Input::Word, Input::Of(&[1, 0x6b6b_6b6b])])
        .setup(|e, case| {
            let s = stream(e, case.word(0));
            vec![s, case.word(1), 8, case.word(2), 2]
        })
        .run()
        .assert_same();
}

#[test]
fn library_write_words() {
    Diff::new(entry!(0x0044_e0f0, library::write_words(Ptr, u32, u32) -> u32))
        .library_case()
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            let s = stream(e, case.word(0));
            vec![s, 0x0123_4567, case.word(1)]
        })
        .run()
        .assert_same();
}

trait CopyCases {
    /// A destination room of 0x10 or 0x20 bytes and a copy of none, 3 or 0x10 of distinct bytes;
    /// with the tag word of the tagged forms, which they don't read.
    fn copy_case(self, tagged: bool) -> Diff;
}

impl CopyCases for Diff {
    fn copy_case(self, tagged: bool) -> Diff {
        let inputs: &[Input] = if tagged {
            &[
                Input::Of(&[0x10, 0x20]),
                Input::Of(&[0, 3, 0x10]),
                Input::Word,
            ]
        } else {
            &[Input::Of(&[0x10, 0x20]), Input::Of(&[0, 3, 0x10])]
        };
        self.library_case().inputs(inputs).setup(move |e, case| {
            let (to, from) = buffers(e);
            let mut words = vec![to, case.word(0), from, case.word(1)];
            if tagged {
                words.push(case.word(2));
            }
            words
        })
    }
}

#[test]
fn library_copy_s_tagged() {
    Diff::new(entry!(0x0044_e420, library::copy_s_tagged(u32, u32, u32, u32, u32) -> u32))
        .copy_case(true)
        .run()
        .assert_same();
}

#[test]
fn library_copy_s() {
    Diff::new(entry!(0x0044_e440, library::copy_s(u32, u32, u32, u32) -> u32))
        .copy_case(false)
        .run()
        .assert_same();
}

#[test]
fn library_move_s_tagged() {
    Diff::new(entry!(0x0044_e460, library::move_s_tagged(u32, u32, u32, u32, u32) -> u32))
        .copy_case(true)
        .run()
        .assert_same();
}

#[test]
fn library_move_s() {
    Diff::new(entry!(0x0044_e480, library::move_s(u32, u32, u32, u32) -> u32))
        .copy_case(false)
        .run()
        .assert_same();
}

#[test]
fn library_move_elements() {
    // A whole number of elements, a part of one (rounded down), none, and `last` before `first`.
    Diff::new(entry!(
        0x0044_e4a0,
        library::move_elements(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .library_case()
    .inputs(&[Input::Of(&[0, 3, 6, 0x10, 0xffff_fff8]), Input::Word])
    .setup(|e, case| {
        let (to, from) = buffers(e);
        vec![
            from,
            from.wrapping_add(case.word(0)),
            to,
            case.word(1),
            1,
            0,
        ]
    })
    .run()
    .assert_same();
}

/// The INI settings' collection and its virtual add, past `.text`.
const COLLECTION_FN: u32 = 0x00ff_3000;

#[test]
fn library_construct_float_ini_setting() {
    Diff::new(entry!(
        0x0044_f440,
        library::construct_float_ini_setting(Ptr, u32, u32) -> Ptr
    ))
    .library_case()
    .inputs(&[Input::Word, Input::F32])
    .setup(|e, case| {
        let _ = world(e, true);
        e.register(COLLECTION_FN + 4, |e, a| {
            e.mem.set_u32(WORLD + 0x80, a[1]);
            ret(0)
        });
        let vt = e.mem.alloc(8);
        e.mem.set_u32(vt + 4, COLLECTION_FN + 4);
        let collection = filled(e, 8);
        e.mem.set_u32(collection, vt);
        e.mem.set_u32(ANSWER, collection);
        e.register(0x0044_f560, |e, _| ret(e.mem.u32(ANSWER)));
        let this = filled(e, 0xc);
        vec![this, case.word(0), case.words()[1]]
    })
    .run()
    .assert_same();
}
