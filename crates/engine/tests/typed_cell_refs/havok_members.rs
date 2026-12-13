//! The Havok members of `bhkWorldObject`, `bhkEntity`, `bhkRigidBody` and `bhkCollisionObject`
//! (`0056d250` to `0056d5c0`) against their translations.
//!
//! The world: objects and creation infos filled with `0x6b6b6b6b`, the exe's instance counters and
//! the identity quaternion's page mapped and set from a seed (the counters up to `u32::MAX`, the
//! quaternion the exe's own words or distinct ones), and the memory router's thread slot pointing
//! at a router whose allocator's slot 4 hands out a patterned block. What stands in: `TlsGetValue`,
//! the allocator's slot, the world objects' slot 0x9c (answering a word from a seed), the base
//! classes' constructors (each writes its own mark over the vtable word, as theirs do, so the
//! derived vtable's store shows its order) and destructors, the rigid body's member constructor
//! (its mark at +0x14) and `Init`, the vector copy and the byte store (doing their work) and the
//! sized free.

use super::{nothing, ret, CELL_REFS};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::cell_refs::havok_members;
use engine_typed::{facegen, havok, scene};

/// The exe's globals: the instance counters, the identity quaternion and the memory router's TLS
/// index.
const WORLD_OBJECT_COUNT: u32 = 0x0126_810c;
const RIGID_BODY_COUNT: u32 = 0x0126_81bc;
const ENTITY_COUNT: u32 = 0x0126_81fc;
const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
const ROUTER_INDEX_GLOBAL: u32 = 0x0126_8108;
/// The identity quaternion as the exe's `.rdata` holds it (0, 0, 0, 1.0).
const EXE_QUATERNION: [u32; 4] = [0, 0, 0, 0x3f80_0000];

/// The callees that stand in.
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const COPY_VECTOR4: u32 = 0x004a_3f10;
const STORE_BYTE: u32 = 0x0054_07b0;
const WORLD_OBJECT_BASE_NEW: u32 = 0x004b_5120;
const RIGID_BODY_MEMBER_NEW: u32 = 0x004e_e810;
const RIGID_BODY_INIT: u32 = 0x00c8_d650;
const COLLISION_OBJECT_BASE_NEW: u32 = 0x00c6_b950;
const WORLD_OBJECT_DESTRUCT: u32 = 0x00c8_5790;
const ENTITY_DESTRUCT: u32 = 0x00c9_d620;
const RIGID_BODY_DESTRUCT: u32 = 0x00c8_e9c0;
const NI_COLLISION_OBJECT_DESTRUCT: u32 = 0x00c6_c290;
const FREE_SIZED: u32 = 0x00aa_1460;
/// Where the stand-in slots are registered: `SLOT_FN + slot`.
const SLOT_FN: u32 = 0x00ff_8000;
/// The world objects' slot 0x9c and the allocator's slot 4.
const SLOT_ADD_TO_WORLD: u32 = 0x9c;
const SLOT_ALLOCATE: u32 = 4;
/// A stand-in object's word its slot 0x9c answers.
const ANSWER: u32 = 0x40;
/// A page of the test's own: the router `TlsGetValue` answers.
const ROUTER: u32 = 0x0302_0000;

/// The seeds, and the words a slot answers (0, 1, a high word whose low byte is 0, one whose low
/// byte is 1).
const SEEDS: &[u32] = &[0, 1, 2, 3];
const ANSWERS: &[u32] = &[0, 1, 0x1234_5600, 0x0000_0101, 0xffff_ffff];
/// The scalar deleting destructors' flags: bit 0 clear and set, with other bits around it.
const FLAGS: &[u32] = &[0, 1, 2, 3, 0xffff_fffe, 0xffff_ffff];

/// A block of `n` bytes of `0x6b6b6b6b`.
fn patterned(e: &mut Engine, n: u32) -> u32 {
    let at = e.mem.alloc(n);
    for i in (0..n).step_by(4) {
        e.mem.set_u32(at + i, 0x6b6b_6b6b);
    }
    at
}

/// A base class's constructor or destructor: its mark over the vtable word.
fn marks<const MARK: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0], MARK);
    ret(a[0])
}

/// The world of a seed: the stand-ins, the counters (the last seed at `u32::MAX`, so they wrap) and
/// the identity quaternion (the exe's words on seed 0, distinct ones on the others).
fn world(e: &mut Engine, seed: u32) {
    e.map(0x0126_8000, 0x1000);
    e.map(0x010c_7000, 0x1000);
    e.map(ROUTER, 0x1000);
    for (counter, step) in [
        (WORLD_OBJECT_COUNT, 0),
        (ENTITY_COUNT, 1),
        (RIGID_BODY_COUNT, 2),
    ] {
        let count = if seed == 3 {
            u32::MAX
        } else {
            0x100 * seed + 0x11 + step
        };
        e.mem.set_u32(counter, count);
    }
    for (i, word) in (0..).step_by(4).zip(EXE_QUATERNION) {
        let value = if seed == 0 {
            word
        } else {
            0x5100_0000 + 0x1000 * seed + i
        };
        e.mem.set_u32(IDENTITY_QUATERNION + i, value);
    }
    for addr in [
        RIGID_BODY_INIT,
        WORLD_OBJECT_DESTRUCT,
        ENTITY_DESTRUCT,
        RIGID_BODY_DESTRUCT,
        NI_COLLISION_OBJECT_DESTRUCT,
        FREE_SIZED,
    ] {
        e.register(addr, nothing);
    }
    e.register(WORLD_OBJECT_BASE_NEW, marks::<0x004b_5120>);
    e.register(COLLISION_OBJECT_BASE_NEW, marks::<0x00c6_b950>);
    // The member at +0x14: its own word set.
    e.register(RIGID_BODY_MEMBER_NEW, marks::<0x004e_e810>);
    e.register(COPY_VECTOR4, |e, a| {
        for i in (0..16).step_by(4) {
            let word = e.mem.u32(a[1] + i);
            e.mem.set_u32(a[0] + i, word);
        }
        ret(a[0])
    });
    e.register(STORE_BYTE, |e, a| {
        e.mem.set_u8(a[0], a[1].to_le_bytes()[0]);
        Ret::default()
    });
    e.register(SLOT_FN + SLOT_ADD_TO_WORLD, |e, a| {
        ret(e.mem.u32(a[0] + ANSWER))
    });
}

/// A world object whose slot 0x9c is a stand-in answering `answer`.
fn world_object(e: &mut Engine, answer: u32) -> u32 {
    let vtable = patterned(e, 0x100);
    e.mem
        .set_u32(vtable + SLOT_ADD_TO_WORLD, SLOT_FN + SLOT_ADD_TO_WORLD);
    let object = patterned(e, 0x50);
    e.mem.set_u32(object, vtable);
    e.mem.set_u32(object + ANSWER, answer);
    object
}

#[test]
fn havok_set_identity_quaternion() {
    Diff::new(entry!(
        0x0056_d250,
        havok_members::set_identity_quaternion(Ptr)
    ))
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| {
        world(e, case.word(0));
        vec![patterned(e, 0x20)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_allocate() {
    // Sizes: below 0x10000, at the half-word's top, one past it, and with high bits that the
    // half-word drops.
    Diff::new(entry!(0x0056_d280, havok_members::havok_allocate(u32) -> u32))
        .family(&CELL_REFS)
        .family(&havok::HAVOK)
        .family(&facegen::FACEGEN)
        .inputs(&[
            Input::Of(SEEDS),
            Input::Of(&[0xe0, 0xffff, 0x1_0000, 0x1234_5678]),
        ])
        .setup(|e, case| {
            world(e, case.word(0));
            let index = 5 + case.word(0);
            e.mem.set_u32(ROUTER_INDEX_GLOBAL, index);
            let vtable = patterned(e, 0x10);
            e.mem
                .set_u32(vtable + SLOT_ALLOCATE, SLOT_FN + SLOT_ALLOCATE);
            let allocator = patterned(e, 0x10);
            e.mem.set_u32(allocator, vtable);
            let router = patterned(e, 0x20);
            e.mem.set_u32(router + 0x10, allocator);
            // The block the allocator hands out: a different one each seed.
            let block = patterned(e, 0x10 * (case.word(0) + 1));
            e.mem.set_u32(router + 0x14, block);
            e.mem.set_u32(router + 0x18, index);
            e.mem.set_u32(ROUTER, router);
            // The router for its index only, and the block it keeps.
            e.register(TLS_GET_VALUE, |e, a| {
                let router = e.mem.u32(ROUTER);
                ret(if e.mem.u32(router + 0x18) == a[0] {
                    router
                } else {
                    0
                })
            });
            e.register(SLOT_FN + SLOT_ALLOCATE, |e, _| {
                let router = e.mem.u32(ROUTER);
                ret(e.mem.u32(router + 0x14))
            });
            vec![case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_world_add() {
    Diff::new(entry!(0x0056_d2c0, havok_members::world_add(Ptr, Ptr) -> u8))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(SEEDS), Input::Flag, Input::Of(ANSWERS)])
        .setup(|e, case| {
            world(e, case.word(0));
            let world = patterned(e, 0x20);
            let object = if case.word(1) == 0 {
                0
            } else {
                world_object(e, case.word(2))
            };
            vec![world, object]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_world_object_force_add() {
    Diff::new(entry!(
        0x0056_d490,
        havok_members::world_object_force_add(Ptr, u32) -> u32
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Of(SEEDS), Input::Of(ANSWERS)])
    .setup(|e, case| {
        world(e, case.word(0));
        let object = world_object(e, case.word(1));
        vec![object, 0x0700_0000 + case.word(0)]
    })
    .run()
    .assert_same();
}

/// A creation info's setter of a vector: the info and a source vector of distinct words.
fn cinfo_and_vector(e: &mut Engine, seed: u32) -> Vec<u32> {
    world(e, seed);
    let cinfo = patterned(e, 0xe0);
    let vector = e.mem.alloc(0x10);
    for i in (0..16).step_by(4) {
        e.mem.set_u32(vector + i, 0x7100_0000 + 0x100 * seed + i);
    }
    vec![cinfo, vector]
}

#[test]
fn havok_cinfo_set_position() {
    Diff::new(entry!(
        0x0056_d300,
        havok_members::cinfo_set_position(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| cinfo_and_vector(e, case.word(0)))
    .run()
    .assert_same();
}

#[test]
fn havok_cinfo_set_rotation() {
    Diff::new(entry!(
        0x0056_d320,
        havok_members::cinfo_set_rotation(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| cinfo_and_vector(e, case.word(0)))
    .run()
    .assert_same();
}

#[test]
fn havok_copy_vector4() {
    Diff::new(entry!(0x0056_d340, havok_members::copy_vector4(Ptr, Ptr)))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| cinfo_and_vector(e, case.word(0)))
        .run()
        .assert_same();
}

#[test]
fn havok_cinfo_set_byte_d4() {
    // The callers' 5 and 2, and a word whose high bytes the store drops.
    Diff::new(entry!(
        0x0056_d360,
        havok_members::cinfo_set_byte_d4(Ptr, u32)
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Of(SEEDS), Input::Of(&[5, 2, 0x1234_5603])])
    .setup(|e, case| {
        world(e, case.word(0));
        vec![patterned(e, 0xe0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_rigid_body_new() {
    Diff::new(entry!(
        0x0056_d380,
        havok_members::rigid_body_new(Ptr, Ptr) -> Ptr
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| {
        world(e, case.word(0));
        vec![patterned(e, 0x1c), patterned(e, 0xe0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_entity_new() {
    Diff::new(entry!(0x0056_d410, havok_members::entity_new(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| {
            world(e, case.word(0));
            vec![patterned(e, 0x14)]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_world_object_new() {
    Diff::new(entry!(
        0x0056_d440,
        havok_members::world_object_new(Ptr) -> Ptr
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, case| {
        world(e, case.word(0));
        vec![patterned(e, 0x14)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_collision_object_new() {
    Diff::new(entry!(
        0x0056_d580,
        havok_members::collision_object_new(Ptr, Ptr) -> Ptr
    ))
    .family(&CELL_REFS)
    .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 0x0712_3450])])
    .setup(|e, case| {
        world(e, case.word(0));
        vec![patterned(e, 0x14), case.word(1)]
    })
    .run()
    .assert_same();
}

/// A scalar deleting destructor's Diff: an object of junk and every flag.
trait Deleted {
    fn deleted(self) -> Diff;
}

impl Deleted for Diff {
    fn deleted(self) -> Diff {
        self.family_with_doubles(&CELL_REFS)
            .inputs(&[Input::Of(SEEDS), Input::Of(FLAGS)])
            .setup(|e, case| {
                world(e, case.word(0));
                vec![patterned(e, 0x1c), case.word(1)]
            })
    }
}

#[test]
fn havok_world_object_delete() {
    Diff::new(entry!(
        0x0056_d4c0,
        havok_members::world_object_delete(Ptr, u32) -> Ptr
    ))
    .deleted()
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn havok_entity_delete() {
    Diff::new(entry!(
        0x0056_d500,
        havok_members::entity_delete(Ptr, u32) -> Ptr
    ))
    .deleted()
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn havok_rigid_body_delete() {
    Diff::new(entry!(
        0x0056_d550,
        havok_members::rigid_body_delete(Ptr, u32) -> Ptr
    ))
    .deleted()
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn havok_collision_object_delete() {
    Diff::new(entry!(
        0x0056_d5c0,
        havok_members::collision_object_delete(Ptr, u32) -> Ptr
    ))
    .deleted()
    .family(&scene::SCENE)
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

/// A constant answer, against its translation.
trait ConstantCase {
    fn constant_case(self) -> Diff;
}

impl ConstantCase for Diff {
    fn constant_case(self) -> Diff {
        self.family_with_doubles(&CELL_REFS)
            .setup(|e, _| vec![patterned(e, 0x14)])
    }
}

#[test]
fn havok_world_object_rtti() {
    Diff::new(entry!(0x0056_d480, havok_members::world_object_rtti(Ptr) -> u32))
        .constant_case()
        .run()
        .assert_same();
}

#[test]
fn havok_entity_rtti() {
    Diff::new(entry!(0x0056_d4f0, havok_members::entity_rtti(Ptr) -> u32))
        .constant_case()
        .run()
        .assert_same();
}

#[test]
fn havok_rigid_body_rtti() {
    Diff::new(entry!(0x0056_d530, havok_members::rigid_body_rtti(Ptr) -> u32))
        .constant_case()
        .run()
        .assert_same();
}

#[test]
fn havok_rigid_body_cinfo_size() {
    Diff::new(entry!(0x0056_d540, havok_members::rigid_body_cinfo_size(Ptr) -> u32))
        .constant_case()
        .run()
        .assert_same();
}

#[test]
fn havok_collision_object_rtti() {
    Diff::new(entry!(0x0056_d5b0, havok_members::collision_object_rtti(Ptr) -> u32))
        .constant_case()
        .run()
        .assert_same();
}

/// The `NiRTTI` records and the creation info's size as the exe's `MOV EAX, imm32` has them
/// (`0056d487`, `0056d4f7`, `0056d537`, `0056d547`, `0056d5b7`): the Diff above holds the native
/// side to the translation, this to the exe.
#[test]
fn havok_constant_answers_are_the_exes() {
    let mut e = Engine::new_untyped_for_test();
    let this = Ptr::new(0x6b6b_6b6b);
    assert_eq!(havok_members::world_object_rtti(&mut e, this), 0x0126_8110);
    assert_eq!(havok_members::entity_rtti(&mut e, this), 0x0126_8200);
    assert_eq!(havok_members::rigid_body_rtti(&mut e, this), 0x0126_81c0);
    assert_eq!(havok_members::rigid_body_cinfo_size(&mut e, this), 0xe0);
    assert_eq!(
        havok_members::collision_object_rtti(&mut e, this),
        0x0120_43f8
    );
}

/// The seeds reach both sides of the scalar deleting destructors' flag, and the counters wrap:
/// counted on the Diff's own seeds and flags.
#[test]
fn the_havok_seeds_reach_every_branch() {
    let mut freed = [0u32; 2];
    for &seed in SEEDS {
        for &flags in FLAGS {
            let mut e = Engine::new_untyped_for_test();
            world(&mut e, seed);
            let this = patterned(&mut e, 0x1c);
            e.call_log = Some(Vec::new());
            e.call(0x0056_d550, &args![this, flags]);
            let log = e.call_log.take().unwrap_or_default();
            let frees = log.iter().filter(|(a, _)| *a == FREE_SIZED).count();
            freed[frees] += 1;
        }
    }
    assert!(freed.iter().all(|&n| n > 0), "kept and freed: {freed:?}");
    let mut e = Engine::new_untyped_for_test();
    world(&mut e, 3);
    let object = patterned(&mut e, 0x1c);
    let cinfo = patterned(&mut e, 0xe0);
    e.call(0x0056_d380, &args![object, cinfo]);
    for counter in [WORLD_OBJECT_COUNT, ENTITY_COUNT, RIGID_BODY_COUNT] {
        assert!(e.mem.u32(counter) < 2, "counter {counter:#x} wrapped");
    }
}
