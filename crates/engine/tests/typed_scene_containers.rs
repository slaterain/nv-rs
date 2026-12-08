//! The differential test of the scene family's container templates (`engine_typed::scene::containers`)
//! against their translations.
//!
//! The world: objects and blocks filled with `0x6b6b6b6b`, a chained list of none to three nodes
//! from a seed, word arrays with empty and used slots from a seed, `NiTArray`s whose sizes sit at
//! the index boundaries, counted objects behind `NiPointer`s, and a character proxy or none. What
//! stands in: the memory manager's allocate and free, the `NiTMallocInterface` and `NiTNewInterface`
//! allocators and release, the large array's `SetAtGrow`, the list's head insert, the destructor
//! bodies with no native version, the simple array's set-up and its element clean-up and free, the
//! proxy's lock, `004a3a40`, `NiTArray::SetSize` and the `NiPointer` compare `00631820`. The C
//! runtime's exit table runs as itself ([`exit_fixture`]).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::scene::{containers, SCENE};
use engine_typed::{ai, animation, crt, dispatch, draw_f, save};

#[path = "speedtree/exit_fixture.rs"]
mod exit_fixture;

/// The seeds, and the scalar deleting destructors' flags (bit 0 clear and set, other bits around).
const SEEDS: &[u32] = &[0, 1, 2, 3];
const FLAGS: &[u32] = &[0, 1, 2, 0xffff_ffff];
/// The fill of every object and block.
const FILL: u32 = 0x6b6b_6b6b;

/// The callees that stand in.
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_FREE: u32 = 0x00aa_4060;
const MALLOC_ALLOCATE: u32 = 0x0096_afc0;
const NEW_ALLOCATE: u32 = 0x005e_0ba0;
const MALLOC_DEALLOCATE: u32 = 0x004e_de70;
const LARGE_ARRAY_SET_AT_GROW: u32 = 0x0086_4240;
const ADD_NODE_HEAD: u32 = 0x0049_fa20;
const BODIES: [u32; 3] = [0x0045_d930, 0x0045_d950, 0x0046_4f40];
const SIMPLE_ARRAY_SET_UP: u32 = 0x0049_f990;
const DESTROY_ELEMENTS: u32 = 0x0072_ba80;
const FREE_BUFFER: u32 = 0x006a_8500;
const PROXY_LOCK: u32 = 0x00a2_9680;
const LIST_COUNT_OR_ZERO: u32 = 0x004a_3a40;
const SET_SIZE: u32 = 0x0060_bef0;
const ELEMENT_DIFFERS: u32 = 0x0063_1820;
/// `InterlockedIncrement` and `InterlockedDecrement`, under the counted objects' add and release.
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// `SetAt`'s empty `NiPointer` and its guard word.
const EMPTY_ELEMENT: u32 = 0x011c_5f38;
const EMPTY_ELEMENT_GUARD: u32 = 0x011c_5f3c;
/// The deleting destructor of a counted object whose count reaches 0: its vtable's slot 4.
const OBJECT_DELETE: u32 = 0x00ff_6004;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// A block of `n` bytes of [`FILL`].
fn patterned(e: &mut Engine, n: u32) -> u32 {
    let at = e.mem.alloc(n);
    for i in (0..n).step_by(4) {
        e.mem.set_u32(at + i, FILL);
    }
    at
}

/// An allocator: a patterned block of the size in word `SIZE` of its call, four bytes a unit.
fn allocates<const SIZE: usize>(e: &mut Engine, a: &[u32]) -> Ret {
    let size = (a[SIZE] & 0xffff).max(1) * 4;
    ret(patterned(e, size))
}

/// The stand-ins every test has.
fn stand_ins(e: &mut Engine) {
    for addr in [
        MEMORY_FREE,
        MALLOC_DEALLOCATE,
        ADD_NODE_HEAD,
        SIMPLE_ARRAY_SET_UP,
        DESTROY_ELEMENTS,
        FREE_BUFFER,
        PROXY_LOCK,
        SET_SIZE,
        OBJECT_DELETE,
    ] {
        e.register(addr, nothing);
    }
    for addr in BODIES {
        e.register(addr, nothing);
    }
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(MEMORY_ALLOCATE, allocates::<1>);
    e.register(MALLOC_ALLOCATE, allocates::<0>);
    e.register(NEW_ALLOCATE, allocates::<0>);
    e.register(LARGE_ARRAY_SET_AT_GROW, |_, a| ret(a[1] ^ 0x5000));
    e.register(LIST_COUNT_OR_ZERO, |_, a| ret(a[0].rotate_left(8) ^ 0x77));
    e.register(ELEMENT_DIFFERS, |e, a| {
        ret(u32::from(e.mem.u32(a[0]) != e.mem.u32(a[1])) | 0x1234_5600)
    });
}

/// The settings the tests share: the families the code reaches, and the worlds of a kind of
/// function.
trait World {
    fn families(self) -> Diff;
    fn destructor(self) -> Diff;
    fn deleting(self) -> Diff;
    fn constructor(self) -> Diff;
    fn proxy(self) -> Diff;
}

impl World for Diff {
    /// The comparison of a container function, with every family its calls reach.
    fn families(self) -> Diff {
        self.family(&SCENE)
            .family(&draw_f::DRAW_F)
            .family(&save::SAVE)
            .family(&crt::CRT)
            .family(&dispatch::DISPATCH)
            .family(&animation::ANIMATION)
            .family(&ai::AI)
            .family(&leaf::LEAVES)
    }

    fn destructor(self) -> Diff {
        self.families().inputs(&[Input::Of(SEEDS)]).setup(|e, _| {
            stand_ins(e);
            vec![array_object(e)]
        })
    }

    fn deleting(self) -> Diff {
        self.families()
            .inputs(&[Input::Of(FLAGS)])
            .setup(|e, case| {
                stand_ins(e);
                vec![array_object(e), case.word(0)]
            })
    }

    fn constructor(self) -> Diff {
        self.families()
            .inputs(&[Input::Of(MAX_SIZES), Input::Of(GROW_BY)])
            .setup(|e, case| {
                stand_ins(e);
                vec![patterned(e, 0x18), case.word(0), case.word(1)]
            })
    }

    fn proxy(self) -> Diff {
        self.families()
            .inputs(&[Input::Of(SEEDS)])
            .setup(|e, case| {
                stand_ins(e);
                vec![proxy_owner(e, case.word(0))]
            })
    }
}

/// A chained list of `nodes` nodes, each value distinct; its head value too.
fn chained_list(e: &mut Engine, nodes: u32) -> u32 {
    let list = patterned(e, 8);
    e.mem.set_u32(list, 0x7100_0000 + nodes);
    let mut link = list + 4;
    for i in 0..nodes {
        let node = patterned(e, 8);
        e.mem.set_u32(node, 0x7200_0000 + i);
        e.mem.set_u32(link, node);
        link = node + 4;
    }
    e.mem.set_u32(link, 0);
    list
}

#[test]
fn list_destruct() {
    Diff::new(entry!(0x0046_ffb0, containers::list_destruct(Ptr)))
        .families()
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| {
            stand_ins(e);
            vec![chained_list(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn list_clear() {
    Diff::new(entry!(0x0047_0470, containers::list_clear(Ptr)))
        .families()
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| {
            stand_ins(e);
            vec![chained_list(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn list_delete() {
    Diff::new(entry!(0x0047_02f0, containers::list_delete(Ptr, u32) -> Ptr))
        .families()
        .inputs(&[Input::Of(SEEDS), Input::Of(FLAGS)])
        .setup(|e, case| {
            stand_ins(e);
            vec![chained_list(e, case.word(0)), case.word(1)]
        })
        .run()
        .assert_same();
}

/// Each node of three is deleted once, in order, and the memory manager frees the three.
#[test]
fn list_clear_deletes_every_node() {
    let mut e = Engine::new_untyped_for_test();
    stand_ins(&mut e);
    let list = chained_list(&mut e, 3);
    let mut nodes = vec![];
    let mut node = e.mem.u32(list + 4);
    while node != 0 {
        nodes.push(node);
        node = e.mem.u32(node + 4);
    }
    e.call_log = Some(vec![]);
    e.call(0x0047_0470, &args![list]);
    let log = e.call_log.take().unwrap();
    let deleted: Vec<u32> = log
        .iter()
        .filter(|(at, _)| *at == 0x0047_02f0)
        .map(|(_, w)| w[0])
        .collect();
    assert_eq!(deleted, nodes);
    assert_eq!(log.iter().filter(|(at, _)| *at == MEMORY_FREE).count(), 3);
}

#[test]
fn node_new() {
    // 0: a separate source; 1: the source is the node's own next word.
    Diff::new(entry!(0x0047_0440, containers::node_new(Ptr, Ptr) -> Ptr))
        .families()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let node = patterned(e, 0x10);
            let source = if case.word(0) == 0 {
                patterned(e, 4)
            } else {
                node + 4
            };
            e.mem.set_u32(source, 0x7300_0000 + case.word(0));
            vec![node, source]
        })
        .run()
        .assert_same();
}

/// An `NiTArray`-shaped object: [`FILL`] with a block at +4 of its own.
fn array_object(e: &mut Engine) -> u32 {
    let array = patterned(e, 0x18);
    let block = patterned(e, 0x10);
    e.mem.set_u32(array + 4, block);
    array
}

#[test]
fn cell_array_destruct() {
    Diff::new(entry!(0x0046_ffd0, containers::cell_array_destruct(Ptr)))
        .destructor()
        .run()
        .assert_same();
}

#[test]
fn addon_node_array_destruct() {
    Diff::new(entry!(
        0x0047_0070,
        containers::addon_node_array_destruct(Ptr)
    ))
    .destructor()
    .run()
    .assert_same();
}

#[test]
fn form_large_array_destruct() {
    Diff::new(entry!(
        0x0047_0110,
        containers::form_large_array_destruct(Ptr)
    ))
    .destructor()
    .run()
    .assert_same();
}

#[test]
fn cell_array_delete() {
    Diff::new(entry!(0x0047_0320, containers::cell_array_delete(Ptr, u32) -> Ptr))
        .deleting()
        .run()
        .assert_same();
}

#[test]
fn cell_primitive_array_delete() {
    Diff::new(entry!(0x0047_0350, containers::cell_primitive_array_delete(Ptr, u32) -> Ptr))
        .deleting()
        .run()
        .assert_same();
}

#[test]
fn addon_node_array_delete() {
    Diff::new(entry!(0x0047_0380, containers::addon_node_array_delete(Ptr, u32) -> Ptr))
        .deleting()
        .run()
        .assert_same();
}

#[test]
fn addon_node_primitive_array_delete() {
    Diff::new(entry!(0x0047_03b0, containers::addon_node_primitive_array_delete(Ptr, u32) -> Ptr))
        .deleting()
        .run()
        .assert_same();
}

#[test]
fn form_large_array_delete() {
    Diff::new(entry!(0x0047_03e0, containers::form_large_array_delete(Ptr, u32) -> Ptr))
        .deleting()
        .run()
        .assert_same();
}

#[test]
fn form_large_primitive_array_delete() {
    Diff::new(entry!(0x0047_0410, containers::form_large_primitive_array_delete(Ptr, u32) -> Ptr))
        .deleting()
        .run()
        .assert_same();
}

/// The maximum sizes: none, one, the half-word's sign bit and top, and high bits the half-word
/// drops; the grow-by sizes, the same way.
const MAX_SIZES: &[u32] = &[0, 1, 0x8000, 0xffff, 0xabcd_0000, 0x1234_0007];
const GROW_BY: &[u32] = &[0, 0x10, 0xdead_0003];

#[test]
fn cell_array_new() {
    Diff::new(entry!(0x0047_04e0, containers::cell_array_new(Ptr, u16, u16) -> Ptr))
        .constructor()
        .run()
        .assert_same();
}

#[test]
fn addon_node_array_new() {
    Diff::new(entry!(0x0047_0550, containers::addon_node_array_new(Ptr, u16, u16) -> Ptr))
        .constructor()
        .run()
        .assert_same();
}

#[test]
fn object_array_new() {
    Diff::new(entry!(0x004b_0260, containers::object_array_new(Ptr, u16, u16) -> Ptr))
        .constructor()
        .run()
        .assert_same();
}

#[test]
fn cell_primitive_array_new() {
    Diff::new(entry!(
        0x0047_0040,
        containers::cell_primitive_array_new(Ptr, u16, u16) -> Ptr
    ))
    .constructor()
    .run()
    .assert_same();
}

#[test]
fn addon_node_primitive_array_new() {
    Diff::new(entry!(
        0x0047_00a0,
        containers::addon_node_primitive_array_new(Ptr, u16, u16) -> Ptr
    ))
    .constructor()
    .run()
    .assert_same();
}

/// The large array of words of a seed: size and used count at +0xc and +0x10, a block whose
/// slots are used, but for slot `seed - 1` (seed 0: no slot empty; seed 3: the size is 0).
fn words(e: &mut Engine, seed: u32) -> u32 {
    let size = if seed == 3 { 0 } else { 3 };
    let array = patterned(e, 0x18);
    let block = patterned(e, 0x10);
    for i in 0..4 {
        let word = if seed != 0 && i == seed - 1 {
            0
        } else {
            0x7400_0000 + i
        };
        e.mem.set_u32(block + 4 * i, word);
    }
    e.mem.set_u32(array + 4, block);
    e.mem.set_u32(array + 0xc, size);
    e.mem.set_u32(array + 0x10, 0x20 + seed);
    array
}

#[test]
fn words_add() {
    Diff::new(entry!(0x0047_0140, containers::words_add(Ptr, Ptr) -> u32))
        .families()
        .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 0x7500_0001])])
        .setup(|e, case| {
            let array = words(e, case.word(0));
            let item = patterned(e, 4);
            e.mem.set_u32(item, case.word(1));
            stand_ins(e);
            vec![array, item]
        })
        .run()
        .assert_same();
}

/// The seeds reach each way out of `00470140`: a null word, the first empty slot (each of the
/// three, so the loop runs one to three times) and the grow with a full or empty array.
#[test]
fn words_add_reaches_every_way_out() {
    let mut answers = vec![];
    for seed in SEEDS.iter().copied() {
        let mut e = Engine::new_untyped_for_test();
        stand_ins(&mut e);
        let array = words(&mut e, seed);
        let item = patterned(&mut e, 4);
        e.mem.set_u32(item, 0x7500_0001);
        e.call_log = Some(vec![]);
        answers.push(e.call(0x0047_0140, &args![array, item]).u32());
        let grows = e
            .call_log
            .take()
            .unwrap()
            .iter()
            .filter(|(at, _)| *at == LARGE_ARRAY_SET_AT_GROW)
            .count();
        assert_eq!(grows, usize::from(seed == 0 || seed == 3), "seed {seed}");
    }
    assert_eq!(answers, [3 ^ 0x5000, 0, 1, 0x5000]);
}

#[test]
fn words_remove_at() {
    // Indexes: each slot, the last (size - 1), the size and past it, and -1.
    Diff::new(entry!(0x0048_6b80, containers::words_remove_at(Ptr, u32) -> u32))
        .families()
        .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 1, 2, 3, 4, u32::MAX])])
        .setup(|e, case| {
            stand_ins(e);
            vec![words(e, case.word(0)), case.word(1)]
        })
        .run()
        .assert_same();
}

/// A list whose allocator sits at +8, [`FILL`] around it.
fn list_with_allocator(e: &mut Engine) -> u32 {
    patterned(e, 0x14)
}

#[test]
fn list_new_node() {
    Diff::new(entry!(0x0047_05c0, containers::list_new_node(Ptr) -> u32))
        .families()
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, _| {
            stand_ins(e);
            vec![list_with_allocator(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn list_add_head() {
    Diff::new(entry!(0x0047_00d0, containers::list_add_head(Ptr, Ptr)))
        .families()
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| {
            stand_ins(e);
            let list = list_with_allocator(e);
            let item = patterned(e, 4);
            e.mem.set_u32(item, 0x7600_0000 + case.word(0));
            vec![list, item]
        })
        .run()
        .assert_same();
}

/// A `BSSimpleArray`: [`FILL`], with a buffer (seeds 1 and 3) or none, and a count.
fn simple_array(e: &mut Engine, seed: u32) -> u32 {
    let array = patterned(e, 0x10);
    let buffer = if seed & 1 != 0 { patterned(e, 0x20) } else { 0 };
    e.mem.set_u32(array + 4, buffer);
    e.mem.set_u32(array + 8, 2 + seed);
    array
}

#[test]
fn point_array_new() {
    Diff::new(entry!(0x0049_f1c0, containers::point_array_new(Ptr) -> Ptr))
        .families()
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| {
            stand_ins(e);
            vec![simple_array(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn point_array_destruct() {
    Diff::new(entry!(0x0049_f1f0, containers::point_array_destruct(Ptr)))
        .families()
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| {
            stand_ins(e);
            vec![simple_array(e, case.word(0))]
        })
        .run()
        .assert_same();
}

/// The object of a seed for the proxy functions: null (seed 0), one whose holder at +8 is null
/// (seed 1), or one whose proxy's field at +0x10 holds 0 (seed 2) or a word (seed 3).
fn proxy_owner(e: &mut Engine, seed: u32) -> u32 {
    if seed == 0 {
        return 0;
    }
    let owner = patterned(e, 0x10);
    let proxy = if seed == 1 { 0 } else { patterned(e, 0x20) };
    e.mem.set_u32(owner + 8, proxy);
    if proxy != 0 {
        e.mem
            .set_u32(proxy + 0x10, if seed == 2 { 0 } else { 0x7700_0003 });
    }
    owner
}

#[test]
fn proxy_field() {
    Diff::new(entry!(0x004a_e700, containers::proxy_field(Ptr) -> u32))
        .proxy()
        .run()
        .assert_same();
}

#[test]
fn proxy_word() {
    Diff::new(entry!(0x004a_e6c0, containers::proxy_word(Ptr) -> u32))
        .proxy()
        .run()
        .assert_same();
}

#[test]
fn proxy_list_count() {
    Diff::new(entry!(0x004a_e6a0, containers::proxy_list_count(Ptr) -> u32))
        .proxy()
        .run()
        .assert_same();
}

#[test]
fn pointer_equals() {
    Diff::new(entry!(0x004b_0460, containers::pointer_equals(Ptr, Ptr) -> bool))
        .families()
        .inputs(&[Input::Of(&[0, 1, 0x8000_0000, u32::MAX])])
        .setup(|e, case| {
            let a = patterned(e, 8);
            let b = patterned(e, 8);
            e.mem.set_u32(a, 1);
            e.mem.set_u32(b, case.word(0));
            vec![a, b]
        })
        .run()
        .assert_same();
}

/// A counted object (count at +4, its vtable's slot 4 a stand-in).
fn counted_object(e: &mut Engine, count: u32) -> u32 {
    let vtable = patterned(e, 0x10);
    e.mem.set_u32(vtable + 4, OBJECT_DELETE);
    let object = patterned(e, 0x10);
    e.mem.set_u32(object, vtable);
    e.mem.set_u32(object + 4, count);
    object
}

/// The `NiTArray<NiPointer<NiAVObject>>` of a seed: maximum 4, used size 2, its slots holding an
/// object, nothing, and two more past the size; the empty pointer made (odd seeds) or not, holding
/// null; the exit table ready.
fn object_array(e: &mut Engine, seed: u32) -> u32 {
    exit_fixture::install_exit_table(e);
    e.map(0x011c_5000, 0x1000);
    e.mem.set_u32(EMPTY_ELEMENT, 0);
    e.mem.set_u32(EMPTY_ELEMENT_GUARD, 0x6b6b_6b6a | (seed & 1));
    let array = patterned(e, 0x10);
    let base = patterned(e, 0x10);
    let held = counted_object(e, 3 + seed);
    for (i, word) in [held, 0, counted_object(e, 1), 0].into_iter().enumerate() {
        e.mem.set_u32(base + 4 * i as u32, word);
    }
    e.mem.set_u32(array + 4, base);
    e.mem.set_u32(array + 8, 0x0002_0004);
    e.mem.set_u32(array + 0xc, 0x0005_0001 + seed);
    array
}

/// The element of a case: an `NiPointer` holding nothing (0), the object in slot 0 (1) or a new
/// counted object (2).
fn element(e: &mut Engine, array: u32, which: u32) -> u32 {
    let element = patterned(e, 4);
    let held = match which {
        0 => 0,
        1 => e.mem.u32(e.mem.u32(array + 4)),
        _ => counted_object(e, 2),
    };
    e.mem.set_u32(element, held);
    element
}

/// Indexes: each used slot, the used size, the last below the maximum, the maximum and past it.
const INDEXES: &[u32] = &[0, 1, 2, 3, 4, 0xffff];

#[test]
fn object_array_set_at() {
    Diff::new(entry!(
        0x004b_0310,
        containers::object_array_set_at(Ptr, u32, Ptr)
    ))
    .families()
    .inputs(&[
        Input::Of(SEEDS),
        Input::Of(&INDEXES[..4]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        let array = object_array(e, case.word(0));
        let element = element(e, array, case.word(2));
        vec![array, case.word(1), element]
    })
    .run()
    .assert_same();
}

#[test]
fn object_array_set_at_grow() {
    Diff::new(entry!(
        0x004b_02d0,
        containers::object_array_set_at_grow(Ptr, u32, Ptr) -> u32
    ))
    .families()
    .inputs(&[Input::Of(SEEDS), Input::Of(INDEXES), Input::Of(&[0, 2])])
    .setup(|e, case| {
        stand_ins(e);
        // `SetSize` gives the array a block big enough for the index: the old four slots, then
        // empty ones.
        e.register(SET_SIZE, |e, a| {
            let base = e.mem.alloc(4 * (a[1] + 1));
            let old = e.mem.u32(a[0] + 4);
            for i in (0..16).step_by(4) {
                let word = e.mem.u32(old + i);
                e.mem.set_u32(base + i, word);
            }
            e.mem.set_u32(a[0] + 4, base);
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        let array = object_array(e, case.word(0));
        let element = element(e, array, case.word(2));
        vec![array, case.word(1), element]
    })
    .run()
    .assert_same();
}

/// `SetAt`'s count of non-empty elements moves each way: up past the size, up over an empty
/// slot, down for an empty element over a full one, and not at all for a full one over a full one.
#[test]
fn object_array_set_at_counts_each_way() {
    let mut moves = vec![];
    for (index, which) in [(2, 2), (1, 2), (0, 0), (0, 2)] {
        let mut e = Engine::new_untyped_for_test();
        stand_ins(&mut e);
        let array = object_array(&mut e, 1);
        let element = element(&mut e, array, which);
        let before = e.mem.u16(array + 0xc);
        e.call(0x004b_0310, &args![array, index, element]);
        moves.push(i32::from(e.mem.u16(array + 0xc)) - i32::from(before));
    }
    assert_eq!(moves, [1, 1, -1, 0]);
}
