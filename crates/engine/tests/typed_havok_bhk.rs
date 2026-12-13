//! The differential tests of the havok-001 functions (the `engine_typed::havok` family):
//! `bhkAabbPhantom` and the phantom callbacks, `bhkAction`, `bhkBinaryAction`,
//! `bhkAngularDashpotAction`, `bhkBallAndSocketConstraint`, `bhkBallSocketConstraintChain`
//! and `bhkBlendCollisionObject`, each native version against its translation on the same
//! memory and inputs.
//!
//! The family is [`Threads::Both`], so every comparison runs under the main thread's and the
//! Havok threads' control words. The havok family is named so its members (which the functions
//! under test reach through `typed_call!`) run natively on the direct run, and by address on the
//! run before it.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};

const VT_FN: u32 = 0x00ff_2000;
const VT_SLOTS: u32 = 0x100;
const MAX_CALLS: usize = 2_000;

fn answer(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// A vtable of 0x100 bytes: every slot answers `VT_FN + slot` (the stand-in registered for
/// it), with `real` slots replaced by the given functions.
fn vtable(e: &mut Engine, real: &[(u32, u32)]) -> u32 {
    let vt = e.mem.alloc(VT_SLOTS);
    for slot in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + slot, VT_FN + slot);
    }
    for (slot, f) in real {
        e.mem.set_u32(vt + *slot, *f);
    }
    vt
}

/// An object of `size` bytes (at least 4 + 4 words) with its own [`vtable`] and its words from
/// +4.
fn object(e: &mut Engine, size: u32, real: &[(u32, u32)], words: &[u32]) -> u32 {
    let vt = vtable(e, real);
    let o = e.mem.alloc(size.max(4 + 4 * words.len() as u32));
    e.mem.set_u32(o, vt);
    for (i, w) in (0u32..).zip(words) {
        e.mem.set_u32(o + 4 + 4 * i, *w);
    }
    o
}

/// The thread's memory router, as the game keeps it: the index at `01268108` and the value
/// the platform TLS getter answers for it (the router is a family member, so it is not a
/// double). `router` is what the router lookup must return.
fn route_memory(e: &mut Engine, router: u32) {
    const ROUTER_INDEX: u32 = 0x0126_8108;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    e.map(ROUTER_INDEX, 4);
    e.set_global(ROUTER_INDEX, 7u32);
    e.register_double(TLS_GET_VALUE, move |_, a| {
        answer(if a[0] == 7 { router } else { 0 })
    });
}

/// What every test adds: the family, the call budget.
trait Hk {
    fn hk(self) -> Diff;
}

impl Hk for Diff {
    fn hk(self) -> Diff {
        self.family_with_doubles(&engine_typed::havok::HAVOK)
            .max_calls(MAX_CALLS)
    }
}

mod phantom_area {
    use super::*;
    use engine_typed::havok::phantom;

    const SCOPE_WORD: u32 = 0x2b4;
    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
    const KILL: u32 = 0x00c8_76a0;
    const PHANTOM_DESTRUCTOR: u32 = 0x00c9_f3b0;
    const CLONE_LOCK: u32 = 0x00c8_76f0;
    const CLONE_UNLOCK: u32 = 0x00c8_7700;
    const WORLD_OBJECT_COPY_MEMBERS: u32 = 0x00c8_5900;
    const WORLD_OBJECT_LOAD_BINARY: u32 = 0x00c8_5f20;
    const WORLD_OBJECT_SAVE_BINARY: u32 = 0x00c8_6060;
    const WORLD_OBJECT_COPY_CINFO: u32 = 0x00c8_5880;
    const PHANTOM_GET_VIEWER_STRINGS: u32 = 0x00c9_f480;
    const WRITE_AABB: u32 = 0x0062_88c0;
    const HKP_AABB_PHANTOM_CONSTRUCT: u32 = 0x00cf_2cb0;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const STRINGS_GROW: u32 = 0x0096_ad30;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    const CLASS_NAME_POINTER: u32 = 0x0126_8248;
    const COUNT_SERIALIZABLE: u32 = 0x0126_810c;
    const COUNT_PHANTOM: u32 = 0x0126_8238;
    const COUNT_CLASS: u32 = 0x0126_8244;

    fn counters(e: &mut Engine) {
        for counter in [COUNT_SERIALIZABLE, COUNT_PHANTOM, COUNT_CLASS] {
            e.map(counter, 4);
            e.set_global(counter, 10u32);
        }
    }

    #[test]
    fn aabb_phantom_destructor() {
        Diff::new(entry!(
            0x00c9_f530,
            phantom::bhk_aabb_phantom_destructor(Ptr)
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, _| {
            counters(e);
            e.register(KILL, nothing);
            e.register(PHANTOM_DESTRUCTOR, nothing);
            vec![e.mem.alloc(0x18)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn aabb_phantom_new() {
        Diff::new(entry!(0x00c9_f5a0, phantom::fn_00c9f5a0() -> u32))
            .hk()
            .setup(|e, _| {
                counters(e);
                let block = e.mem.alloc(0x18);
                e.register_double(HEAP_ALLOCATE, move |_, _| answer(block));
                e.register(REF_OBJECT_CONSTRUCT, nothing);
                vec![]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn aabb_phantom_create_clone() {
        Diff::new(entry!(
            0x00c9_f640,
            phantom::bhk_aabb_phantom_create_clone(Ptr, u32) -> u32
        ))
        .hk()
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            counters(e);
            let block = e.mem.alloc(0x18);
            e.register_double(HEAP_ALLOCATE, move |_, _| answer(block));
            e.register(REF_OBJECT_CONSTRUCT, nothing);
            e.register(CLONE_LOCK, nothing);
            e.register(CLONE_UNLOCK, nothing);
            e.register(WORLD_OBJECT_COPY_MEMBERS, nothing);
            let this = e.mem.alloc(0x18);
            vec![this, 0x7700]
        })
        .run()
        .assert_same();
    }

    /// An object whose slot 0xB4 answers `cinfo`, and a stream with `flag` at `+0x1E4` and
    /// `+0x1E5`.
    fn swap_setup(e: &mut Engine, flag: u8) -> (u32, u32, u32) {
        let cinfo = e.mem.alloc(0x50);
        e.register_double(0x0900_00b4, move |_, _| answer(cinfo));
        let this = object(e, 0x18, &[(0xb4, 0x0900_00b4)], &[]);
        for lane in 0..8u32 {
            e.mem.set_u32(cinfo + 0x20 + 4 * lane, 0x0102_0304 + lane);
        }
        let stream = e.mem.alloc(0x200);
        e.mem.set_u8(stream + 0x1e4, flag);
        e.mem.set_u8(stream + 0x1e5, flag);
        (this, stream, cinfo)
    }

    #[test]
    fn aabb_phantom_load_binary_swaps_unless_the_flag_is_one() {
        Diff::new(entry!(
            0x00c9_f700,
            phantom::bhk_aabb_phantom_load_binary(Ptr, Ptr)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let (this, stream, _) = swap_setup(e, c.word(0) as u8);
            e.register(WORLD_OBJECT_LOAD_BINARY, nothing);
            vec![this, stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn aabb_phantom_save_binary_swaps_around_the_base() {
        Diff::new(entry!(
            0x00c9_f770,
            phantom::bhk_aabb_phantom_save_binary(Ptr, Ptr)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let (this, stream, _) = swap_setup(e, c.word(0) as u8);
            e.register(WORLD_OBJECT_SAVE_BINARY, nothing);
            vec![this, stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn aabb_phantom_copy_cinfo() {
        Diff::new(entry!(
            0x00c9_f830,
            phantom::bhk_aabb_phantom_copy_cinfo(Ptr, Ptr)
        ))
        .hk()
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            e.register(WORLD_OBJECT_COPY_CINFO, nothing);
            e.register(WRITE_AABB, |e, a| {
                for lane in 0..8u32 {
                    e.mem.set_u32(a[1] + 4 * lane, 0x100 + lane);
                }
                Ret::default()
            });
            let this = e.mem.alloc(0x18);
            let cinfo = e.mem.alloc(0x50);
            vec![this, cinfo]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn aabb_phantom_init() {
        Diff::new(entry!(
            0x00c9_f890,
            phantom::bhk_aabb_phantom_init(Ptr, Ptr)
        ))
        .hk()
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x55);
            let allocator = object(
                e,
                0x20,
                &[
                    (4, 0x0900_0004),
                    (0xc, 0x0900_000c),
                    (0x10, 0x0900_0010),
                    (0x14, 0x0900_0014),
                ],
                &[],
            );
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            route_memory(e, router);
            let buffer = e.mem.alloc(0x100);
            e.register_double(0x0900_000c, move |_, _| answer(buffer));
            e.register_double(0x0900_0014, move |_, _| answer(buffer));
            let phantom = e.mem.alloc(0xe0);
            e.register_double(0x0900_0004, move |_, _| answer(phantom));
            e.register(HKP_AABB_PHANTOM_CONSTRUCT, |_, a| answer(a[0]));
            e.register(0x0900_008c, nothing);
            e.register(0x0900_00bc, nothing);
            e.register(REMOVE_REFERENCE, nothing);
            let this = object(e, 0x18, &[(0x8c, 0x0900_008c), (0xbc, 0x0900_00bc)], &[]);
            let info = e.mem.alloc(0x60);
            e.mem.set_u32(info, 0x1234);
            vec![this, info]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn aabb_phantom_get_viewer_strings() {
        Diff::new(entry!(
            0x00c9_f970,
            phantom::bhk_aabb_phantom_get_viewer_strings(Ptr, Ptr)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            e.map(CLASS_NAME_POINTER, 4);
            e.set_global(CLASS_NAME_POINTER, 0x5151_0001u32);
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x66);
            e.register(PHANTOM_GET_VIEWER_STRINGS, nothing);
            e.register(NI_GET_VIEWER_STRING, |_, _| answer(0x7777_0001));
            e.register(STRINGS_GROW, nothing);
            e.register(STRINGS_SET_AT, nothing);
            let this = e.mem.alloc(0x18);
            let strings = e.mem.alloc(0x10);
            let (capacity, size) = if c.word(0) == 0 { (4u16, 2u16) } else { (3, 3) };
            e.mem.set_u16(strings + 8, capacity);
            e.mem.set_u16(strings + 0xa, size);
            e.mem.set_u16(strings + 0xe, 5);
            vec![this, strings]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn aabb_phantom_create_cinfo() {
        Diff::new(entry!(
            0x00c9_fa20,
            phantom::bhk_aabb_phantom_create_cinfo(Ptr, Ptr) -> u32
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x66);
            let block = e.mem.alloc(0x80) + 5;
            e.register_double(MEMORY_ALLOCATE, move |_, _| answer(block));
            e.register(WORLD_OBJECT_COPY_CINFO, nothing);
            e.register(WRITE_AABB, nothing);
            let this = e.mem.alloc(0x18);
            match c.word(0) {
                1 => {
                    e.mem.set_u32(this + 8, 0x4444);
                }
                2 => {
                    e.mem.set_u32(this + 0xc, 0x3030);
                }
                _ => {}
            }
            let created = e.mem.alloc(8);
            vec![this, created]
        })
        .run()
        .assert_same();
    }

    /// A second collidable whose owner offset is -0x20 (the owner sits 0x20 bytes before it),
    /// the owner's `+8` word pointing at a Havok world whose `+0x350` is a world object with
    /// an event sink at `+0x28`; the sink answers slots 0x1C and 0x20.
    fn event_setup(e: &mut Engine) -> (u32, u32) {
        let sink = object(e, 0x40, &[(0x1c, 0x0900_001c), (0x20, 0x0900_0020)], &[]);
        e.register(0x0900_001c, nothing);
        e.register(0x0900_0020, nothing);
        let world_object = e.mem.alloc(0x400);
        e.mem.set_u32(world_object + 0x28, sink);
        let havok_world = e.mem.alloc(0x400);
        e.mem.set_u32(havok_world + 0x350, world_object);
        let region = e.mem.alloc(0x40);
        let owner = region;
        let other = region + 0x20;
        e.mem.set_u32(owner + 8, havok_world);
        e.mem.set_i8(other + 0x10, -0x20);
        (other, owner)
    }

    #[test]
    fn acoustic_phantom_enter_event() {
        Diff::new(entry!(
            0x00ca_0b70,
            phantom::bhk_acoustic_space_phantom_callback_shape_phantom_enter_event(
                u32, u32, u32, u32
            )
        ))
        .hk()
        .inputs(&[Input::Word, Input::Word, Input::Word, Input::Word])
        .setup(|e, _| {
            let (other, _) = event_setup(e);
            vec![0x7777_0000, 0x1111, other, 0x9999]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn acoustic_phantom_leave_event_only_with_a_world_object() {
        Diff::new(entry!(
            0x00ca_0bd0,
            phantom::bhk_acoustic_space_phantom_callback_shape_phantom_leave_event(u32, u32, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let (other, owner) = event_setup(e);
            if c.word(0) == 0 {
                e.mem.set_u32(owner + 8, 0);
            }
            vec![0x7777_0000, 0x2222, other]
        })
        .run()
        .assert_same();
    }

    /// A phantom with three listener slots (the middle one null); the listeners answer
    /// slots 0 and 4 (the added one leaves a result word in the event).
    fn listener_setup(e: &mut Engine) -> u32 {
        e.register_double(0x0900_0001, |e, a| {
            e.mem.set_u32(a[1] + 8, 7);
            Ret::default()
        });
        e.register(0x0900_0002, nothing);
        let vtable = e.mem.alloc(8);
        e.mem.set_u32(vtable, 0x0900_0001);
        e.mem.set_u32(vtable + 4, 0x0900_0002);
        let listeners = [e.mem.alloc(4), 0, e.mem.alloc(4)];
        for listener in listeners.iter().filter(|l| **l != 0) {
            e.mem.set_u32(*listener, vtable);
        }
        let data = e.mem.alloc(12);
        for (i, listener) in listeners.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *listener);
        }
        let this = e.mem.alloc(0x100);
        e.mem.set_u32(this + 0x8c, data);
        e.mem.set_i32(this + 0x90, 3);
        this
    }

    #[test]
    fn phantom_fire_collidable_added() {
        Diff::new(entry!(
            0x00ca_94c0,
            phantom::hkp_phantom_fire_collidable_added(Ptr, u32) -> u32
        ))
        .hk()
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            let this = listener_setup(e);
            vec![this, 0x1234]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn phantom_fire_collidable_removed() {
        Diff::new(entry!(
            0x00ca_9520,
            phantom::hkp_phantom_fire_collidable_removed(Ptr, u32, u8)
        ))
        .hk()
        .inputs(&[Input::Word, Input::Word, Input::Flag])
        .setup(|e, c| {
            let this = listener_setup(e);
            vec![this, 0x55, c.word(2)]
        })
        .run()
        .assert_same();
    }
}

mod actions_area {
    use super::*;
    use engine_typed::havok::actions;

    const SCOPE_WORD: u32 = 0x2b4;
    const KILL: u32 = 0x00c8_76a0;
    const SERIALIZABLE_DESTRUCTOR: u32 = 0x00c8_77b0;
    const REF_OBJECT_LINK: u32 = 0x00c8_7c90;
    const WORLD_ADD_ACTION: u32 = 0x00c6_b3c0;
    const WORLD_REMOVE_ACTION: u32 = 0x00c6_9580;
    const COUNT_ACTION: u32 = 0x0126_8154;
    const ACTION_CLASS_NAME_POINTER: u32 = 0x0126_8158;
    const ACTION_PARENT_GET_VIEWER_STRINGS: u32 = 0x00c8_78c0;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const STRINGS_GROW: u32 = 0x0096_ad30;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;

    const SERIALIZABLE_LOAD_BINARY: u32 = 0x00c8_7650;
    const SERIALIZABLE_LINK_OBJECT: u32 = 0x00c8_7670;
    const SERIALIZABLE_COPY_MEMBERS: u32 = 0x00c8_7600;
    const SERIALIZABLE_SAVE_BINARY: u32 = 0x00c8_7850;
    const STREAM_LOAD_LINK_ID: u32 = 0x00a6_45b0;
    const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
    const CLONE_MAP_LOOKUP: u32 = 0x00a5_3c30;
    const BASE_IS_EQUAL: u32 = 0x00ba_87d0;
    const HK_SET_ENTITY_A: u32 = 0x00cf_4ce0;
    const HK_SET_ENTITY_B: u32 = 0x00cf_4d30;
    const BASE_REGISTER_STREAMABLES: u32 = 0x00a8_1fe0;
    const BINARY_ACTION_CLASS_NAME_POINTER: u32 = 0x0126_8198;
    const COUNT_BINARY_ACTION: u32 = 0x0126_8194;

    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
    const BINARY_ACTION_COPY_CINFO: u32 = 0x00c8_a800;
    const CLONE_LOCK: u32 = 0x00c8_76f0;
    const CLONE_UNLOCK: u32 = 0x00c8_7700;
    const SIZED_DELETE: u32 = 0x00aa_1460;
    const HKP_ANGULAR_DASHPOT_CONSTRUCT: u32 = 0x00d4_dbe0;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const DASHPOT_CLASS_NAME_POINTER: u32 = 0x0126_85d4;
    const COUNT_DASHPOT_CLASS: u32 = 0x0126_85d0;
    const DEFAULT_VECTOR: u32 = 0x0126_83b0;
    const DEFAULT_STRENGTH: u32 = 0x0101_e2bc;
    const DEFAULT_DAMPING: u32 = 0x0101_3ea4;

    /// The viewer-string array helpers: a 0x10-byte array with `capacity`, `size` and a growth
    /// step.
    fn viewer_strings(e: &mut Engine, capacity: u16, size: u16) -> (u32, u32) {
        let this = e.mem.alloc(0x20);
        let strings = e.mem.alloc(0x10);
        e.mem.set_u16(strings + 8, capacity);
        e.mem.set_u16(strings + 0xa, size);
        e.mem.set_u16(strings + 0xe, 5);
        (this, strings)
    }

    // ---- bhkAction ----

    #[test]
    fn action_destructor() {
        Diff::new(entry!(0x00c8_7970, actions::bhk_action_destructor(Ptr)))
            .hk()
            .inputs(&[Input::Word])
            .setup(|e, _| {
                e.map(COUNT_ACTION, 4);
                e.set_global(COUNT_ACTION, 3u32);
                e.register(KILL, nothing);
                e.register(SERIALIZABLE_DESTRUCTOR, nothing);
                vec![e.mem.alloc(0x20)]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn action_fn_00c879e0() {
        Diff::new(entry!(0x00c8_79e0, actions::fn_00c879e0(Ptr, Ptr) -> u32))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2]), Input::Word])
            .setup(|e, c| {
                let this = if c.word(0) == 0 { 0 } else { e.mem.alloc(0x20) };
                if c.word(0) == 1 {
                    let action = e.mem.alloc(0x20);
                    e.mem.set_u32(this + 8, action);
                    e.mem.set_u32(action + 0x10, 0xabcd);
                }
                let out = e.mem.alloc(4);
                vec![this, out]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn action_link() {
        Diff::new(entry!(0x00c8_7a10, actions::bhk_action_link(Ptr, u32)))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0x100, 0x101])])
            .setup(|e, c| {
                e.register(REF_OBJECT_LINK, nothing);
                let this = if c.word(0) == 0 { 0 } else { e.mem.alloc(0x20) };
                if c.word(0) == 1 {
                    let action = e.mem.alloc(0x20);
                    e.mem.set_u32(this + 8, action);
                }
                vec![this, c.word(1)]
            })
            .run()
            .assert_same();
    }

    /// An action object whose slots 0x94 and 0xA0 answer `hk_world` and nothing.
    fn action_with_slots(e: &mut Engine, hk_world: u32) -> u32 {
        e.register_double(0x0900_0094, move |_, _| answer(hk_world));
        e.register(0x0900_00a0, nothing);
        object(e, 0x20, &[(0x94, 0x0900_0094), (0xa0, 0x0900_00a0)], &[])
    }

    #[test]
    fn action_add() {
        Diff::new(entry!(0x00c8_7a70, actions::bhk_action_add(Ptr, Ptr) -> bool))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(|e, c| {
                e.register(WORLD_ADD_ACTION, nothing);
                let hk_world = e.mem.alloc(0x20);
                let this = action_with_slots(e, 0x1111);
                let world = e.mem.alloc(0x20);
                match c.word(0) {
                    0 => {}
                    1 => {
                        let block = e.mem.alloc(0x20);
                        e.mem.set_u32(this + 8, block);
                    }
                    2 => {
                        let block = e.mem.alloc(0x20);
                        e.mem.set_u32(this + 8, block);
                        e.mem.set_u32(world + 8, 0x1111);
                    }
                    _ => {
                        let block = e.mem.alloc(0x20);
                        e.mem.set_u32(this + 8, block);
                        e.mem.set_u32(world + 8, 0x2222);
                    }
                }
                let _ = hk_world;
                if c.word(0) == 0 {
                    vec![this, world]
                } else if c.word(0) == 1 {
                    vec![this, 0]
                } else {
                    vec![this, world]
                }
            })
            .run()
            .assert_same();
    }

    #[test]
    fn action_remove() {
        Diff::new(entry!(0x00c8_7b40, actions::bhk_action_remove(Ptr) -> u8))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                e.register(WORLD_REMOVE_ACTION, |_, _| answer(0xffff_ff01));
                let hk_world = e.mem.alloc(0x400);
                let this = action_with_slots(e, hk_world);
                let block = e.mem.alloc(0x20);
                e.mem.set_u32(this + 8, block);
                match c.word(0) {
                    0 => e.mem.set_u32(hk_world + 0x350, 0),
                    1 => e.mem.set_u32(hk_world + 0x350, 0x3333),
                    _ => e.mem.set_u32(hk_world + 0x350, 0x4444),
                }
                vec![this]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn action_get_viewer_strings() {
        Diff::new(entry!(
            0x00c8_7be0,
            actions::bhk_action_get_viewer_strings(Ptr, Ptr)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            e.map(ACTION_CLASS_NAME_POINTER, 4);
            e.set_global(ACTION_CLASS_NAME_POINTER, 0x5151_0001u32);
            e.register(ACTION_PARENT_GET_VIEWER_STRINGS, nothing);
            e.register(NI_GET_VIEWER_STRING, |_, _| answer(0x7777_0001));
            e.register(STRINGS_GROW, nothing);
            e.register(STRINGS_SET_AT, nothing);
            let (this, strings) = viewer_strings(e, if c.word(0) == 0 { 4 } else { 3 }, 2);
            if c.word(0) == 1 {
                e.mem.set_u16(strings + 0xa, 3);
            }
            vec![this, strings]
        })
        .run()
        .assert_same();
    }

    // ---- bhkBinaryAction ----

    /// An action whose Havok action holds entities A and B, each with an owner word; the
    /// cinfo is answered by slot 0xB4.
    fn binary_action(e: &mut Engine, owner_a: u32, owner_b: u32) -> (u32, u32, u32) {
        let cinfo = e.mem.alloc(0x20);
        e.register_double(0x0900_00b4, move |_, _| answer(cinfo));
        let this = object(e, 0x20, &[(0xb4, 0x0900_00b4)], &[]);
        let hk = e.mem.alloc(0x40);
        e.mem.set_u32(this + 8, hk);
        let entity_a = e.mem.alloc(0x20);
        let entity_b = e.mem.alloc(0x20);
        e.mem.set_u32(entity_a + 0xc, owner_a);
        e.mem.set_u32(entity_b + 0xc, owner_b);
        e.mem.set_u32(hk + 0x18, entity_a);
        e.mem.set_u32(hk + 0x1c, entity_b);
        (this, hk, cinfo)
    }

    #[test]
    fn binary_action_destructor() {
        Diff::new(entry!(
            0x00c8_a720,
            actions::bhk_binary_action_destructor(Ptr)
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, _| {
            for counter in [COUNT_ACTION, COUNT_BINARY_ACTION] {
                e.map(counter, 4);
                e.set_global(counter, 5u32);
            }
            e.register(KILL, nothing);
            e.register(SERIALIZABLE_DESTRUCTOR, nothing);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn binary_action_load_binary() {
        Diff::new(entry!(
            0x00c8_a7a0,
            actions::bhk_binary_action_load_binary(Ptr, Ptr)
        ))
        .hk()
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            let (this, _, cinfo) = binary_action(e, 0, 0);
            e.mem.set_u32(cinfo + 4, 7);
            e.mem.set_u32(cinfo + 8, 8);
            e.register(STREAM_LOAD_LINK_ID, nothing);
            e.register(SERIALIZABLE_LOAD_BINARY, nothing);
            let stream = e.mem.alloc(0x40);
            vec![this, stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn binary_action_copy_members() {
        Diff::new(entry!(
            0x00c8_a850,
            actions::bhk_binary_action_copy_members(Ptr, Ptr, Ptr)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let choice = c.word(0);
            let owner_a = if choice == 0 { 0 } else { e.mem.alloc(0x20) };
            let owner_b = if choice < 2 { 0 } else { e.mem.alloc(0x40) };
            if choice >= 2 {
                let owner_b_vtable = vtable(e, &[(0x48, 0x0900_0048)]);
                e.mem.set_u32(owner_b, owner_b_vtable);
            }
            let (this, _, cinfo) = binary_action(e, owner_a, owner_b);
            let hk_a = e.mem.alloc(0x20);
            let hk_b = e.mem.alloc(0x20);
            e.mem.set_u32(cinfo + 4, hk_a);
            e.mem.set_u32(cinfo + 8, hk_b);
            let found_a = e.mem.alloc(0x20);
            let found_b = e.mem.alloc(0x20);
            let answer_word = e.mem.alloc(4);
            let cloned = e.mem.alloc(0x20);
            e.register_double(CLONE_MAP_LOOKUP, move |e, a| {
                let hit = if a[1] == owner_a && choice == 1 {
                    found_a
                } else if a[1] == owner_b && choice == 3 {
                    found_b
                } else {
                    0
                };
                if hit != 0 {
                    e.mem.set_u32(a[2], hit);
                    answer(1)
                } else {
                    Ret::default()
                }
            });
            e.register_double(0x0900_0048, move |_, _| answer(cloned));
            e.register(SERIALIZABLE_COPY_MEMBERS, nothing);
            let _ = answer_word;
            let process = e.mem.alloc(0x10);
            e.mem.set_u32(process, 0x4242);
            vec![this, 0x6000, process]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn binary_action_link_object() {
        Diff::new(entry!(
            0x00c8_a910,
            actions::bhk_binary_action_link_object(Ptr, Ptr)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let first = if c.word(0) == 0 { 0 } else { e.mem.alloc(0x20) };
            let second = if c.word(0) == 2 { e.mem.alloc(0x20) } else { 0 };
            if first != 0 {
                e.mem.set_u32(first + 8, 0x1111);
            }
            if second != 0 {
                e.mem.set_u32(second + 8, 0x2222);
            }
            let queue = std::rc::Rc::new(std::cell::RefCell::new(vec![second, first]));
            e.register_double(STREAM_GET_OBJECT_FROM_LINK_ID, move |_, _| {
                answer(queue.borrow_mut().pop().unwrap())
            });
            e.register(SERIALIZABLE_LINK_OBJECT, nothing);
            let (this, _, _) = binary_action(e, 0, 0);
            let stream = e.mem.alloc(0x40);
            vec![this, stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn binary_action_is_equal() {
        Diff::new(entry!(
            0x00c8_a980,
            actions::bhk_binary_action_is_equal(Ptr, Ptr) -> bool
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let base = c.word(0);
            e.register_double(BASE_IS_EQUAL, move |_, _| answer(base));
            let (this, _, _) = binary_action(e, 0, 0);
            let (other, _, _) = binary_action(e, 0, 0);
            if c.word(0) == 1 {
                let hk = e.mem.u32(this + 8);
                let entity_a = e.mem.u32(hk + 0x18);
                let entity_b = e.mem.u32(hk + 0x1c);
                let other_hk = e.mem.u32(other + 8);
                e.mem.set_u32(other_hk + 0x18, entity_a);
                e.mem.set_u32(other_hk + 0x1c, entity_b);
            }
            vec![this, other]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn binary_action_fn_00c8aa00() {
        Diff::new(entry!(0x00c8_aa00, actions::fn_00c8aa00(Ptr, u32) -> u32))
            .hk()
            .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0x41, 0x61, 0x42, 0])])
            .setup(|e, c| {
                let this = if c.word(0) == 0 { 0 } else { e.mem.alloc(0x20) };
                if c.word(0) == 1 {
                    let hk = e.mem.alloc(0x40);
                    e.mem.set_u32(this + 8, hk);
                    let entity_a = e.mem.alloc(0x20);
                    let entity_b = e.mem.alloc(0x20);
                    e.mem.set_u32(entity_a + 0xc, 0xa0);
                    e.mem.set_u32(entity_b + 0xc, 0xb0);
                    e.mem.set_u32(hk + 0x18, entity_a);
                    e.mem.set_u32(hk + 0x1c, entity_b);
                }
                vec![this, c.word(1)]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn binary_action_set_rigid_body_a_and_b() {
        Diff::new(entry!(
            0x00c8_aa40,
            actions::bhk_binary_action_set_rigid_body_a(Ptr, Ptr)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            e.register(HK_SET_ENTITY_A, nothing);
            let this = if c.word(0) == 0 { 0 } else { e.mem.alloc(0x20) };
            if c.word(0) == 1 {
                let block = e.mem.alloc(0x20);
                e.mem.set_u32(this + 8, block);
            }
            let body = e.mem.alloc(0x20);
            e.mem.set_u32(body + 8, 0x7777);
            vec![this, body]
        })
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00c8_aa60,
            actions::bhk_binary_action_set_rigid_body_b(Ptr, Ptr)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            e.register(HK_SET_ENTITY_B, nothing);
            let this = if c.word(0) == 0 { 0 } else { e.mem.alloc(0x20) };
            if c.word(0) == 1 {
                let block = e.mem.alloc(0x20);
                e.mem.set_u32(this + 8, block);
            }
            let body = e.mem.alloc(0x20);
            e.mem.set_u32(body + 8, 0x7777);
            vec![this, body]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn binary_action_register_streamables() {
        Diff::new(entry!(
            0x00c8_aa80,
            actions::bhk_binary_action_register_streamables(Ptr, Ptr) -> u32
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let owner = e.mem.alloc(0x40);
            let owner_vtable = vtable(e, &[(0x54, 0x0900_0054)]);
            e.mem.set_u32(owner, owner_vtable);
            e.register(0x0900_0054, nothing);
            e.register(BASE_REGISTER_STREAMABLES, |_, _| answer(0x99));
            let (this, _, _) = binary_action(e, 0, if c.word(0) == 0 { 0 } else { owner });
            let stream = e.mem.alloc(0x40);
            vec![this, stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn binary_action_save_binary() {
        Diff::new(entry!(
            0x00c8_aac0,
            actions::bhk_binary_action_save_binary(Ptr, Ptr)
        ))
        .hk()
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            let (this, _, _) = binary_action(e, 0xa0, 0xb0);
            let stream = object(e, 0x40, &[(0x30, 0x0900_0030)], &[]);
            e.register(0x0900_0030, nothing);
            e.register(SERIALIZABLE_SAVE_BINARY, nothing);
            vec![this, stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn binary_action_add() {
        Diff::new(entry!(
            0x00c8_ab30,
            actions::bhk_binary_action_add(Ptr, Ptr) -> u8
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            e.register(WORLD_ADD_ACTION, nothing);
            let hk_world = e.mem.alloc(0x20);
            let this = object(e, 0x30, &[(0x94, 0x0900_0094), (0xa0, 0x0900_00a0)], &[]);
            e.register_double(0x0900_0094, move |_, _| answer(hk_world));
            e.register(0x0900_00a0, nothing);
            let owner = object(e, 0x40, &[(0x9c, 0x0900_009c)], &[]);
            e.register_double(0x0900_009c, |_, _| answer(1));
            let world = e.mem.alloc(0x20);
            match c.word(0) {
                0 => {}
                1 => {
                    let block = e.mem.alloc(0x20);
                    e.mem.set_u32(this + 8, block);
                }
                2 => {
                    let block = e.mem.alloc(0x20);
                    e.mem.set_u32(this + 8, block);
                    e.mem.set_u32(world + 8, hk_world);
                }
                _ => {
                    let block = e.mem.alloc(0x20);
                    e.mem.set_u32(this + 8, block);
                    let hk = e.mem.u32(this + 8);
                    let entity = e.mem.alloc(0x20);
                    e.mem.set_u32(entity + 0xc, owner);
                    e.mem.set_u32(hk + 0x1c, entity);
                    if c.word(0) == 4 {
                        e.register(0x0900_009c, |_, _| Ret::default());
                    }
                }
            }
            if c.word(0) == 1 {
                vec![this, 0]
            } else {
                vec![this, world]
            }
        })
        .run()
        .assert_same();
    }

    #[test]
    fn binary_action_remove() {
        Diff::new(entry!(0x00c8_ac00, actions::bhk_binary_action_remove(Ptr) -> u8))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                e.register(WORLD_REMOVE_ACTION, |_, _| answer(0x102));
                e.register(HK_SET_ENTITY_B, nothing);
                let hk_world = e.mem.alloc(0x400);
                let this = object(e, 0x30, &[(0x94, 0x0900_0094), (0xa0, 0x0900_00a0)], &[]);
                e.register_double(0x0900_0094, move |_, _| answer(hk_world));
                let hk = e.mem.alloc(0x40);
                e.mem.set_u32(this + 8, hk);
                let entity_b = e.mem.alloc(0x20);
                e.mem.set_u32(hk + 0x1c, entity_b);
                let fixed_holder = e.mem.alloc(0x40);
                let bhk_world = object(e, 0x40, &[(0x94, 0x0900_0194)], &[]);
                e.register_double(0x0900_0194, move |_, _| answer(fixed_holder));
                match c.word(0) {
                    0 => e.mem.set_u32(hk_world + 0x350, 0),
                    1 => {
                        e.mem.set_u32(hk_world + 0x350, bhk_world);
                        e.mem.set_u32(fixed_holder + 0x24, 0x1234);
                    }
                    _ => {
                        e.mem.set_u32(hk_world + 0x350, bhk_world);
                        e.mem.set_u32(fixed_holder + 0x24, entity_b);
                    }
                }
                vec![this]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn binary_action_get_viewer_strings() {
        Diff::new(entry!(
            0x00c8_ad40,
            actions::bhk_binary_action_get_viewer_strings(Ptr, Ptr)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            for (address, value) in [
                (ACTION_CLASS_NAME_POINTER, 0x5151_0001u32),
                (BINARY_ACTION_CLASS_NAME_POINTER, 0x5151_0002),
            ] {
                e.map(address, 4);
                e.set_global(address, value);
            }
            e.register(ACTION_PARENT_GET_VIEWER_STRINGS, nothing);
            e.register(NI_GET_VIEWER_STRING, |_, _| answer(0x7777_0001));
            e.register(STRINGS_GROW, nothing);
            e.register(STRINGS_SET_AT, nothing);
            let (this, strings) = viewer_strings(e, if c.word(0) == 0 { 8 } else { 1 }, 1);
            if c.word(0) == 1 {
                e.mem.set_u16(strings + 0xa, 2);
            }
            vec![this, strings]
        })
        .run()
        .assert_same();
    }

    // ---- bhkAngularDashpotAction ----

    /// The base chain of the dashpot's destructor: the counters and the two leaf destructors.
    fn dashpot_chain(e: &mut Engine) {
        for counter in [COUNT_ACTION, COUNT_BINARY_ACTION, COUNT_DASHPOT_CLASS] {
            e.map(counter, 4);
            e.set_global(counter, 10u32);
        }
        e.register(KILL, nothing);
        e.register(SERIALIZABLE_DESTRUCTOR, nothing);
    }

    #[test]
    fn dashpot_q_cinfo_size_and_rtti() {
        Diff::new(entry!(
            0x00cc_32f0,
            actions::bhk_angular_dashpot_action_q_cinfo_size() -> u32
        ))
        .hk()
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00cc_41f0,
            actions::bhk_angular_dashpot_action_get_r_t_t_i() -> u32
        ))
        .hk()
        .run()
        .assert_same();
    }

    #[test]
    fn dashpot_destructor() {
        Diff::new(entry!(
            0x00cc_4180,
            actions::bhk_angular_dashpot_action_destructor(Ptr)
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, _| {
            dashpot_chain(e);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn dashpot_scalar_deleting_destructor() {
        Diff::new(entry!(
            0x00cc_4200,
            actions::bhk_angular_dashpot_action_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ))
        .hk()
        .inputs(&[Input::Word, Input::Flag])
        .setup(|e, c| {
            dashpot_chain(e);
            e.register(SIZED_DELETE, nothing);
            vec![e.mem.alloc(0x20), c.word(1)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn dashpot_copy_cinfo() {
        Diff::new(entry!(
            0x00cc_4220,
            actions::bhk_angular_dashpot_action_copy_cinfo(Ptr, Ptr)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            e.register(BINARY_ACTION_COPY_CINFO, nothing);
            e.map(DEFAULT_VECTOR, 16);
            for lane in 0..4u32 {
                e.mem.set_f32(DEFAULT_VECTOR + 4 * lane, 10.0 + lane as f32);
            }
            let this = if c.word(0) == 0 { 0 } else { e.mem.alloc(0x20) };
            if c.word(0) != 0 {
                let action = e.mem.alloc(0x40);
                if c.word(0) == 1 {
                    e.mem.set_u32(this + 8, action);
                    for lane in 0..4u32 {
                        e.mem.set_f32(action + 0x20 + 4 * lane, 1.0 + lane as f32);
                    }
                    e.mem.set_f32(action + 0x30, 5.5);
                    e.mem.set_u32(action + 0x34, 0x7f80_0001);
                }
            }
            let cinfo = e.mem.alloc(0x30);
            vec![this, cinfo]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn dashpot_new() {
        Diff::new(entry!(0x00cc_42a0, actions::fn_00cc42a0() -> u32))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                for counter in [COUNT_ACTION, COUNT_BINARY_ACTION, COUNT_DASHPOT_CLASS] {
                    e.map(counter, 4);
                    e.set_global(counter, 10u32);
                }
                let block = e.mem.alloc(0x10);
                let answer_block = if c.word(0) == 0 { block } else { 0 };
                e.register_double(HEAP_ALLOCATE, move |_, _| answer(answer_block));
                e.register(REF_OBJECT_CONSTRUCT, nothing);
                vec![]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn dashpot_create_clone() {
        Diff::new(entry!(
            0x00cc_4340,
            actions::bhk_angular_dashpot_action_create_clone(Ptr, u32) -> u32
        ))
        .hk()
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            for counter in [COUNT_ACTION, COUNT_BINARY_ACTION, COUNT_DASHPOT_CLASS] {
                e.map(counter, 4);
                e.set_global(counter, 10u32);
            }
            let block = e.mem.alloc(0x10);
            e.register_double(HEAP_ALLOCATE, move |_, _| answer(block));
            e.register(REF_OBJECT_CONSTRUCT, nothing);
            e.register(CLONE_LOCK, nothing);
            e.register(CLONE_UNLOCK, nothing);
            let this = object(e, 0x20, &[(0xd0, 0x0900_00d0)], &[]);
            e.register(0x0900_00d0, nothing);
            vec![this, 0x7700]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn dashpot_load_binary() {
        Diff::new(entry!(
            0x00cc_4400,
            actions::bhk_angular_dashpot_action_load_binary(Ptr, Ptr)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let cinfo = e.mem.alloc(0x30);
            e.register_double(0x0900_00b4, move |_, _| answer(cinfo));
            for lane in 0..6u32 {
                e.mem.set_u32(cinfo + 0x10 + 4 * lane, 0x0102_0304 + lane);
            }
            let this = object(e, 0x20, &[(0xb4, 0x0900_00b4)], &[]);
            let stream = e.mem.alloc(0x200);
            e.mem.set_u8(stream + 0x1e5, c.word(0) as u8);
            e.register(STREAM_LOAD_LINK_ID, nothing);
            e.register(SERIALIZABLE_LOAD_BINARY, nothing);
            vec![this, stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn dashpot_save_binary() {
        Diff::new(entry!(
            0x00cc_4460,
            actions::bhk_angular_dashpot_action_save_binary(Ptr, Ptr)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let cinfo = e.mem.alloc(0x30);
            e.register_double(0x0900_00b4, move |_, _| answer(cinfo));
            for lane in 0..6u32 {
                e.mem.set_u32(cinfo + 0x10 + 4 * lane, 0x0102_0304 + lane);
            }
            let this = object(e, 0x20, &[(0xb4, 0x0900_00b4)], &[]);
            let stream = object(e, 0x40, &[(0x30, 0x0900_0030)], &[]);
            e.mem.set_u8(stream + 0x1e4, c.word(0) as u8);
            e.register(0x0900_0030, nothing);
            e.register(SERIALIZABLE_SAVE_BINARY, nothing);
            vec![this, stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn dashpot_cinfo_constructor() {
        Diff::new(entry!(0x00cc_4500, actions::fn_00cc4500(Ptr) -> Ptr))
            .hk()
            .inputs(&[Input::Word])
            .setup(|e, _| {
                e.map(DEFAULT_VECTOR, 16);
                e.map(DEFAULT_STRENGTH, 4);
                e.map(DEFAULT_DAMPING, 4);
                e.set_global(DEFAULT_STRENGTH, 2.5f32);
                e.set_global(DEFAULT_DAMPING, 0.25f32);
                for lane in 0..4u32 {
                    e.mem.set_f32(DEFAULT_VECTOR + 4 * lane, 1.0 + lane as f32);
                }
                let cinfo = e.mem.alloc(0x30);
                for offset in 0..12u32 {
                    e.mem.set_u32(cinfo + 4 * offset, 0xdead_beef);
                }
                vec![cinfo]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn dashpot_create_cinfo() {
        Diff::new(entry!(
            0x00cc_4560,
            actions::bhk_angular_dashpot_action_create_cinfo(Ptr, Ptr) -> u32
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x66);
            e.map(DEFAULT_VECTOR, 16);
            e.map(DEFAULT_STRENGTH, 4);
            e.map(DEFAULT_DAMPING, 4);
            let block = e.mem.alloc(0x30);
            let choice = c.word(0);
            e.register_double(MEMORY_ALLOCATE, move |_, _| {
                answer(if choice == 3 { 0 } else { block })
            });
            e.register(BINARY_ACTION_COPY_CINFO, nothing);
            let this = e.mem.alloc(0x20);
            match choice {
                1 => {
                    let block = e.mem.alloc(0x40);
                    e.mem.set_u32(this + 8, block);
                }
                2 => {
                    e.mem.set_u32(this + 0xc, 0x3030);
                }
                _ => {}
            }
            let created = e.mem.alloc(8);
            vec![this, created]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn dashpot_init() {
        Diff::new(entry!(
            0x00cc_4610,
            actions::bhk_angular_dashpot_action_init(Ptr, Ptr)
        ))
        .hk()
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x55);
            let allocator = object(
                e,
                0x20,
                &[
                    (4, 0x0900_0004),
                    (0xc, 0x0900_000c),
                    (0x10, 0x0900_0010),
                    (0x14, 0x0900_0014),
                ],
                &[],
            );
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            route_memory(e, router);
            let buffer = e.mem.alloc(0x100);
            e.register_double(0x0900_000c, move |_, _| answer(buffer));
            e.register_double(0x0900_0014, move |_, _| answer(buffer));
            let action = e.mem.alloc(0x40);
            e.register_double(0x0900_0004, move |_, _| answer(action));
            e.register(HKP_ANGULAR_DASHPOT_CONSTRUCT, |_, a| answer(a[0]));
            e.register(0x0900_008c, nothing);
            e.register(0x0900_00bc, nothing);
            e.register(REMOVE_REFERENCE, nothing);
            let this = object(e, 0x20, &[(0x8c, 0x0900_008c), (0xbc, 0x0900_00bc)], &[]);
            let info = e.mem.alloc(0x40);
            e.mem.set_u32(info + 4, 0xa1);
            e.mem.set_u32(info + 8, 0xb2);
            e.mem.set_f32(info + 0x20, 3.0);
            e.mem.set_u32(info + 0x24, 0x7f80_0001);
            for lane in 0..4u32 {
                e.mem.set_u32(info + 0x10 + 4 * lane, 0x100 + lane);
            }
            vec![this, info]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn dashpot_get_viewer_strings() {
        Diff::new(entry!(
            0x00cc_4740,
            actions::bhk_angular_dashpot_action_get_viewer_strings(Ptr, Ptr)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            for (address, value) in [
                (ACTION_CLASS_NAME_POINTER, 0x5151_0001u32),
                (BINARY_ACTION_CLASS_NAME_POINTER, 0x5151_0002),
                (DASHPOT_CLASS_NAME_POINTER, 0x5151_0003),
            ] {
                e.map(address, 4);
                e.set_global(address, value);
            }
            e.register(ACTION_PARENT_GET_VIEWER_STRINGS, nothing);
            e.register(NI_GET_VIEWER_STRING, |_, _| answer(0x7777_0001));
            e.register(STRINGS_GROW, nothing);
            e.register(STRINGS_SET_AT, nothing);
            let (this, strings) = viewer_strings(e, if c.word(0) == 0 { 8 } else { 1 }, 1);
            if c.word(0) == 1 {
                e.mem.set_u16(strings + 0xa, 2);
            }
            vec![this, strings]
        })
        .run()
        .assert_same();
    }
}

mod constraints_area {
    use super::*;
    use engine_typed::havok::constraints;

    const SCOPE_WORD: u32 = 0x2b4;
    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
    const MEMORY_FREE: u32 = 0x00aa_4060;
    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
    const KILL: u32 = 0x00c8_76a0;
    const CLONE_LOCK: u32 = 0x00c8_76f0;
    const CLONE_UNLOCK: u32 = 0x00c8_7700;

    const SERIALIZABLE_DESTRUCT: u32 = 0x00c8_77b0;
    const ADD_REFERENCE: u32 = 0x00c9_0510;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const STREAM_READ_LINK_IDS: u32 = 0x00a6_4670;
    const NI_COPY_MEMBERS: u32 = 0x00a5_d450;
    /// `bhkBallAndSocketConstraint`'s vtable (written by its constructor).
    const VTABLE_CLASS: u32 = 0x010c_8b0c;
    const BALL_AND_SOCKET_DATA_CONSTRUCT: u32 = 0x00d5_4290;
    const COUNT_CLASS: u32 = 0x0126_8648;
    const COUNT_BASE: u32 = 0x0126_8188;

    const CHAIN_DESTRUCTOR: u32 = 0x00d5_3220;
    const CHAIN_COPY_CINFO: u32 = 0x00d5_3900;
    const CHAIN_COPY_MEMBERS: u32 = 0x00d5_3a80;
    const CHAIN_CINFO_SAVE_BINARY: u32 = 0x00d5_3360;
    const CHAIN_CINFO_LOAD_BINARY: u32 = 0x00d5_3200;
    const CHAIN_DATA_CONSTRUCT: u32 = 0x00d5_3d90;
    const CHAIN_DATA_ADD_PAIR: u32 = 0x00d5_3d30;
    const STREAM_LOAD_VECTORS: u32 = 0x00cf_0f40;
    const STREAM_SAVE_VECTORS: u32 = 0x00cf_0cf0;
    const VIEWER_STRINGS_TARGET: u32 = 0x00cc_5080;
    const COUNT_CHAIN_CLASS: u32 = 0x0126_863c;
    const COUNT_CHAIN: u32 = 0x0126_8f80;

    fn map_counters(e: &mut Engine) {
        for counter in [COUNT_BASE, COUNT_CLASS] {
            e.map(counter, 4);
            e.set_global(counter, 10u32);
        }
    }

    /// Makes the memory router answer an allocator whose slot 4 returns `block` and whose
    /// slot 0x10 is a double.
    fn route_allocation(e: &mut Engine, block: u32) {
        let allocator = object(
            e,
            0x20,
            &[
                (4, 0x0900_0004),
                (0xc, 0x0900_000c),
                (0x10, 0x0900_0010),
                (0x14, 0x0900_0014),
            ],
            &[],
        );
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        route_memory(e, router);
        e.register_double(0x0900_0004, move |_, _| answer(block));
        let buffer = e.mem.alloc(0x100);
        e.register_double(0x0900_000c, move |_, _| answer(buffer));
        e.register_double(0x0900_0014, move |_, _| answer(buffer));
        e.register(0x0900_0010, nothing);
    }

    // ---- bhkBallAndSocketConstraint ----

    #[test]
    fn ball_and_socket_destructor() {
        Diff::new(entry!(
            0x00cc_9640,
            constraints::bhk_ball_and_socket_constraint_destructor(Ptr)
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, _| {
            map_counters(e);
            e.register(KILL, nothing);
            e.register(SERIALIZABLE_DESTRUCT, nothing);
            vec![e.mem.alloc(0x18)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn ball_and_socket_apply_scale() {
        Diff::new(entry!(
            0x00cc_96b0,
            constraints::hk_ball_and_socket_constraint_cinfo_apply_scale(u32, Ptr)
        ))
        .hk()
        .inputs(&[
            Input::Of(&[
                0x3f80_0000,
                0x4020_0000,
                0x7fc0_0000,
                0x7f80_0001,
                0x8000_0000,
            ]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, c| {
            let cinfo = if c.word(1) == 0 { 0 } else { e.mem.alloc(0x50) };
            if cinfo != 0 {
                for lane in 0..8u32 {
                    e.mem.set_f32(cinfo + 0x20 + 4 * lane, 1.0 + lane as f32);
                }
                e.mem.set_f32(cinfo + 0x1c, 7.0);
            }
            vec![c.word(0), cinfo]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn ball_and_socket_new() {
        Diff::new(entry!(0x00cc_9700, constraints::fn_00cc9700() -> u32))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                map_counters(e);
                let block = e.mem.alloc(0x10);
                let answer_block = if c.word(0) == 0 { block } else { 0 };
                e.register_double(HEAP_ALLOCATE, move |_, _| answer(answer_block));
                e.register(REF_OBJECT_CONSTRUCT, nothing);
                vec![]
            })
            .run()
            .assert_same();
    }

    /// A wrapper whose data block (at `+4`) holds the vectors 1..=8 at `+0x20`.
    fn wrapper_with_data(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x20);
        let data = e.mem.alloc(0x50);
        e.mem.set_u32(this + 4, data);
        for lane in 0..8u32 {
            e.mem.set_f32(data + 0x20 + 4 * lane, 1.0 + lane as f32);
        }
        this
    }

    #[test]
    fn ball_and_socket_clone_data() {
        Diff::new(entry!(
            0x00cc_9790,
            constraints::hk_ball_and_socket_constraint_cinfo_clone_data(Ptr, Ptr, Ptr) -> u32
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0x3f80_0000, 0x4040_0000])])
        .setup(|e, c| {
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x55);
            let this = wrapper_with_data(e);
            let block = e.mem.alloc(0x60);
            route_allocation(e, block);
            e.register(BALL_AND_SOCKET_DATA_CONSTRUCT, |_, a| answer(a[0]));
            e.register(ADD_REFERENCE, nothing);
            e.register(REMOVE_REFERENCE, nothing);
            let destination = if c.word(0) == 0 { 0 } else { e.mem.alloc(0x50) };
            let info = e.mem.alloc(0x20);
            e.mem.set_u32(info + 0x10, c.word(1));
            vec![this, destination, info]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn ball_and_socket_create_data() {
        Diff::new(entry!(
            0x00cc_9890,
            constraints::hk_ball_and_socket_constraint_cinfo_create_data(Ptr) -> u32
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x55);
            let block = e.mem.alloc(0x60);
            route_allocation(e, block);
            e.register(BALL_AND_SOCKET_DATA_CONSTRUCT, |_, a| answer(a[0]));
            let this = e.mem.alloc(0x20);
            if c.word(0) == 1 {
                e.mem.set_u32(this + 4, 0x1234);
            }
            vec![this]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn ball_and_socket_create_clone() {
        Diff::new(entry!(
            0x00cc_9940,
            constraints::bhk_ball_and_socket_constraint_create_clone(Ptr, u32) -> u32
        ))
        .hk()
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            map_counters(e);
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x55);
            let block = e.mem.alloc(0x10);
            e.register_double(HEAP_ALLOCATE, move |_, _| answer(block));
            for address in [REF_OBJECT_CONSTRUCT, CLONE_LOCK, CLONE_UNLOCK] {
                e.register(address, nothing);
            }
            // The base copy: `NiObject::CopyMembers` is a leaf, `this`'s CreateCinfo
            // (slot 0xB4) answers a Cinfo and its post-init (slot 0xA4) is a double; the
            // clone's class vtable (written by the constructor) has a double at slot 0xB0.
            e.register(NI_COPY_MEMBERS, nothing);
            let cinfo = e.mem.alloc(0x14);
            let this = e.mem.alloc(0x18);
            let this_vtable = e.mem.alloc(0x100);
            e.mem.set_u32(this_vtable + 0xb4, 0x0900_00b4);
            e.mem.set_u32(this_vtable + 0xa4, 0x0900_00a4);
            e.register(0x0900_00a4, nothing);
            e.register_double(0x0900_00b4, move |e, a| {
                e.mem.set_u8(a[1], 1);
                answer(cinfo + 4)
            });
            e.mem.set_u32(this, this_vtable);
            e.map(VTABLE_CLASS & !0xfff, 0x2000);
            e.mem.set_u32(VTABLE_CLASS + 0xb0, 0x0900_00b0);
            e.register(0x0900_00b0, nothing);
            let process = e.mem.alloc(0x40);
            e.mem.set_f32(process + 0x10, 1.0);
            vec![this, process]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn ball_and_socket_create_cinfo() {
        Diff::new(entry!(
            0x00cc_9a20,
            constraints::bhk_ball_and_socket_constraint_create_cinfo(Ptr, Ptr) -> u32
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x55);
            let block = e.mem.alloc(0x14);
            let choice = c.word(0);
            e.register_double(MEMORY_ALLOCATE, move |_, _| {
                answer(if choice == 3 { 0 } else { block })
            });
            e.register(ADD_REFERENCE, nothing);
            e.register(REMOVE_REFERENCE, nothing);
            let this = e.mem.alloc(0x20);
            match choice {
                1 => {
                    let instance = e.mem.alloc(0x40);
                    let data = e.mem.alloc(0x20);
                    e.mem.set_u32(instance + 0xc, data);
                    e.mem.set_u32(instance + 0x14, 0xa1);
                    e.mem.set_u32(instance + 0x18, 0xb2);
                    e.mem.set_u32(instance + 0x1c, 3);
                    e.mem.set_u32(this + 8, instance);
                }
                2 => {
                    e.mem.set_u32(this + 0xc, 0x3030);
                }
                _ => {}
            }
            let created = e.mem.alloc(4);
            vec![this, created]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn ball_and_socket_fn_00cc9af0() {
        Diff::new(entry!(0x00cc_9af0, constraints::fn_00cc9af0(Ptr, u32)))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0x100, 0x101])])
            .setup(|e, c| {
                let word = e.tls() + SCOPE_WORD;
                e.mem.set_u32(word, 0x55);
                let block = object(e, 0x40, &[(0, 0x0900_0000)], &[]);
                e.register(0x0900_0000, nothing);
                let this = e.mem.alloc(0x20);
                match c.word(0) {
                    0 => e.mem.set_u32(this + 0xc, block + 4),
                    1 => e.mem.set_u32(this + 0xc, 0),
                    2 => e.mem.set_u32(this + 0xc, 4),
                    _ => e.mem.set_u32(this + 0xc, block + 4),
                }
                vec![this, c.word(1)]
            })
            .run()
            .assert_same();
    }

    /// A wrapper with a data block at `+4` and a stream whose file (read at `+0x24C`, write
    /// at `+0x250`) has the read function 0x0900_0040 and the write function 0x0900_0044.
    fn stream_setup(e: &mut Engine) -> (u32, u32, u32, u32) {
        let this = wrapper_with_data(e);
        let data = e.mem.u32(this + 4);
        let file = object(e, 0x40, &[], &[]);
        e.mem.set_u32(file + 8, 0x0900_0040);
        e.mem.set_u32(file + 0xc, 0x0900_0044);
        e.mem.set_u32(file + 4, 100);
        let stream = e.mem.alloc(0x300);
        e.mem.set_u32(stream + 0x24c, file);
        e.mem.set_u32(stream + 0x250, file);
        (this, data, stream, file)
    }

    #[test]
    fn ball_and_socket_load_binary() {
        Diff::new(entry!(
            0x00cc_9b80,
            constraints::hk_ball_and_socket_constraint_cinfo_load_binary(Ptr, Ptr)
        ))
        .hk()
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            let (this, _, stream, _) = stream_setup(e);
            e.register(STREAM_READ_LINK_IDS, nothing);
            // The Cinfo's data builder (slot 0x10).
            let vtable = e.mem.alloc(0x100);
            e.mem.set_u32(vtable + 0x10, 0x0900_0048);
            e.register(0x0900_0048, nothing);
            e.mem.set_u32(this, vtable);
            e.register(0x0900_0040, |_, _| answer(0x10));
            vec![this, stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn ball_and_socket_save_binary() {
        Diff::new(entry!(
            0x00cc_9bf0,
            constraints::hk_ball_and_socket_constraint_cinfo_save_binary(Ptr, Ptr)
        ))
        .hk()
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            let (this, _, stream, _) = stream_setup(e);
            // The stream's writer (slot 0x30) and the Cinfo's data writer (slot 0x10).
            let stream_vtable = e.mem.alloc(0x100);
            e.mem.set_u32(stream_vtable + 0x30, 0x0900_0049);
            e.register(0x0900_0049, nothing);
            e.mem.set_u32(stream, stream_vtable);
            let vtable = e.mem.alloc(0x100);
            e.mem.set_u32(vtable + 0x10, 0x0900_0048);
            e.register(0x0900_0048, nothing);
            e.mem.set_u32(this, vtable);
            e.register(0x0900_0044, |_, _| answer(0x10));
            vec![this, stream]
        })
        .run()
        .assert_same();
    }

    // ---- bhkBallSocketConstraintChain ----

    #[test]
    fn chain_get_viewer_strings() {
        Diff::new(entry!(
            0x00cc_8cd0,
            constraints::hk_ball_socket_chain_cinfo_get_viewer_strings(Ptr, Ptr) -> u32
        ))
        .hk()
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            e.register(VIEWER_STRINGS_TARGET, |_, a| answer(a[0] + a[1]));
            vec![0x100, 0x20]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn chain_destructor() {
        Diff::new(entry!(
            0x00cc_8ce0,
            constraints::bhk_ball_socket_constraint_chain_destructor(Ptr)
        ))
        .goes_by_address(&[0x00d5_3220])
        .inputs(&[Input::Word])
        .setup(|e, _| {
            e.map(COUNT_CHAIN_CLASS, 4);
            e.set_global(COUNT_CHAIN_CLASS, 10u32);
            e.register(KILL, nothing);
            e.register(CHAIN_DESTRUCTOR, nothing);
            vec![e.mem.alloc(0x18)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn chain_rtti_and_cinfo_size() {
        Diff::new(entry!(
            0x00cc_8d50,
            constraints::bhk_ball_socket_constraint_chain_get_r_t_t_i() -> u32
        ))
        .hk()
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00cc_8d60,
            constraints::bhk_ball_socket_constraint_chain_q_cinfo_size() -> u32
        ))
        .hk()
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00cc_8d70,
            constraints::bhk_constraint_chain_get_r_t_t_i() -> u32
        ))
        .hk()
        .run()
        .assert_same();
    }

    #[test]
    fn chain_constraint_chain_scalar_deleting_destructor() {
        Diff::new(entry!(
            0x00cc_8d80,
            constraints::bhk_constraint_chain_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ))
        .goes_by_address(&[0x00d5_3220, 0x00cc_8ce0])
        .inputs(&[Input::Word, Input::Flag])
        .setup(|e, c| {
            e.register(CHAIN_DESTRUCTOR, nothing);
            e.register(0x00aa_1460, nothing);
            vec![e.mem.alloc(0x18), c.word(1)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn chain_ball_socket_scalar_deleting_destructor() {
        Diff::new(entry!(
            0x00cc_8da0,
            constraints::bhk_ball_socket_constraint_chain_scalar_deleting_destructor(
                Ptr, u32
            ) -> Ptr
        ))
        .goes_by_address(&[0x00d5_3220, 0x00cc_8ce0])
        .inputs(&[Input::Word, Input::Flag])
        .setup(|e, c| {
            e.map(COUNT_CHAIN_CLASS, 4);
            e.set_global(COUNT_CHAIN_CLASS, 10u32);
            e.register(KILL, nothing);
            e.register(CHAIN_DESTRUCTOR, nothing);
            e.register(0x00aa_1460, nothing);
            vec![e.mem.alloc(0x18), c.word(1)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn chain_new() {
        Diff::new(entry!(0x00cc_8dc0, constraints::fn_00cc8dc0() -> u32))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                for counter in [COUNT_BASE, COUNT_CHAIN, COUNT_CHAIN_CLASS] {
                    e.map(counter, 4);
                    e.set_global(counter, 10u32);
                }
                let block = e.mem.alloc(0x10);
                let answer_block = if c.word(0) == 0 { block } else { 0 };
                e.register_double(HEAP_ALLOCATE, move |_, _| answer(answer_block));
                e.register(REF_OBJECT_CONSTRUCT, nothing);
                vec![]
            })
            .run()
            .assert_same();
    }

    /// A chain cinfo wrapper with a data block at `+4`, `count` vectors at `+0x20` and a
    /// stream whose file (read at `+0x24C`, write at `+0x250`) has the read function
    /// 0x0900_0040 and the write function 0x0900_0044.
    fn chain_stream_setup(e: &mut Engine, count: u32) -> (u32, u32, u32) {
        let this = object(e, 0x40, &[(0x10, 0x0900_0010)], &[]);
        let data = e.mem.alloc(0x40);
        let vectors = e.mem.alloc(0x100);
        e.mem.set_u32(this + 4, data);
        e.mem.set_u32(this + 0x20, vectors);
        e.mem.set_u32(this + 0x24, count);
        let file = object(e, 0x40, &[], &[]);
        e.mem.set_u32(file + 8, 0x0900_0040);
        e.mem.set_u32(file + 0xc, 0x0900_0044);
        e.mem.set_u32(file + 4, 100);
        let stream = e.mem.alloc(0x300);
        e.mem.set_u32(stream + 0x24c, file);
        e.mem.set_u32(stream + 0x250, file);
        (this, data, stream)
    }

    #[test]
    fn chain_load_binary() {
        Diff::new(entry!(
            0x00cc_8e60,
            constraints::hk_ball_socket_chain_cinfo_load_binary(Ptr, Ptr) -> u32
        ))
        .goes_by_address(&[0x00d5_3200])
        .inputs(&[Input::Of(&[0, 2, 5, 0xffff_ffff])])
        .setup(|e, c| {
            let (this, _, stream) = chain_stream_setup(e, c.word(0));
            e.register(0x0900_0010, nothing);
            e.register(STREAM_LOAD_VECTORS, nothing);
            e.register(CHAIN_DATA_ADD_PAIR, nothing);
            e.register(CHAIN_CINFO_LOAD_BINARY, |_, _| answer(0x77));
            e.register(0x0900_0040, |_, _| answer(4));
            vec![this, stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn chain_save_binary() {
        Diff::new(entry!(
            0x00cc_8f60,
            constraints::hk_ball_socket_chain_cinfo_save_binary(Ptr, Ptr) -> u32
        ))
        .goes_by_address(&[0x00d5_3360])
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            let (this, _, stream) = chain_stream_setup(e, 2);
            e.register(STREAM_SAVE_VECTORS, nothing);
            e.register(CHAIN_CINFO_SAVE_BINARY, |_, _| answer(0x55));
            e.register(0x0900_0044, |_, _| answer(4));
            vec![this, stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn chain_create_data() {
        Diff::new(entry!(
            0x00cc_9020,
            constraints::hk_ball_socket_chain_cinfo_create_data(Ptr) -> u32
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x55);
            let block = e.mem.alloc(0x60);
            route_allocation(e, block);
            e.register(CHAIN_DATA_CONSTRUCT, |_, a| answer(a[0]));
            let this = e.mem.alloc(0x40);
            if c.word(0) == 1 {
                e.mem.set_u32(this + 4, 0x1234);
            }
            vec![this]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn chain_create_clone() {
        Diff::new(entry!(
            0x00cc_90d0,
            constraints::bhk_ball_socket_constraint_chain_create_clone(Ptr, u32) -> u32
        ))
        .goes_by_address(&[0x00d5_3a80])
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            for counter in [COUNT_BASE, COUNT_CHAIN, COUNT_CHAIN_CLASS] {
                e.map(counter, 4);
                e.set_global(counter, 10u32);
            }
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x55);
            let block = e.mem.alloc(0x10);
            e.register_double(HEAP_ALLOCATE, move |_, _| answer(block));
            for address in [
                REF_OBJECT_CONSTRUCT,
                CLONE_LOCK,
                CLONE_UNLOCK,
                CHAIN_COPY_MEMBERS,
            ] {
                e.register(address, nothing);
            }
            vec![e.mem.alloc(0x18), 0x7700]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn chain_copy_cinfo() {
        Diff::new(entry!(
            0x00cc_91c0,
            constraints::bhk_ball_socket_constraint_chain_copy_cinfo(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00d5_3900])
        .inputs(&[Input::Of(&[0, 2, 3]), Input::Of(&[0x8000_0000, 1, 8])])
        .setup(|e, c| {
            let count = c.word(0);
            let allocator = object(
                e,
                0x20,
                &[
                    (4, 0x0900_0004),
                    (0xc, 0x0900_000c),
                    (0x10, 0x0900_0010),
                    (0x14, 0x0900_0014),
                ],
                &[],
            );
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            route_memory(e, router);
            let buffer = e.mem.alloc(0x100);
            e.register_double(0x0900_000c, move |_, _| answer(buffer));
            e.register_double(0x0900_0014, move |_, _| answer(buffer));
            e.register(0x0900_0010, nothing);
            let this = e.mem.alloc(0x20);
            let constraint = e.mem.alloc(0x20);
            let source = e.mem.alloc(0x40);
            let elements = e.mem.alloc(0x20 * count.max(1));
            for index in 0..count {
                for lane in 0..8u32 {
                    e.mem
                        .set_u32(elements + 0x20 * index + 4 * lane, 0x100 * index + lane);
                }
            }
            e.mem.set_u32(this + 8, constraint);
            e.mem.set_u32(constraint + 0xc, source);
            e.mem.set_u32(source + 0x18, elements);
            e.mem.set_u32(source + 0x1c, count);
            let out = e.mem.alloc(0x40);
            e.mem.set_u32(out + 0x24, 0x1234);
            e.mem.set_u32(out + 0x28, c.word(1));
            let buffer = e.mem.alloc(0x20 * count.max(1) + 0x20);
            e.mem.set_u32(out + 0x20, buffer);
            e.register(CHAIN_COPY_CINFO, nothing);
            vec![this, out]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn chain_clone_data() {
        Diff::new(entry!(
            0x00cc_9270,
            constraints::hk_ball_socket_chain_cinfo_clone_data(Ptr, Ptr, Ptr) -> u32
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0x3f80_0000, 0x4040_0000])])
        .setup(|e, c| {
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x55);
            let source = e.mem.alloc(0x40);
            let count = 2u32;
            let elements = e.mem.alloc(0x20 * count);
            for index in 0..count {
                for lane in 0..8u32 {
                    e.mem.set_f32(
                        elements + 0x20 * index + 4 * lane,
                        1.0 + (8 * index + lane) as f32,
                    );
                }
            }
            e.mem.set_u32(source + 0x18, elements);
            e.mem.set_u32(source + 0x1c, count);
            let wrapper = e.mem.alloc(0x20);
            e.mem.set_u32(wrapper + 4, source);
            let block = e.mem.alloc(0x60);
            route_allocation(e, block);
            e.register(CHAIN_DATA_CONSTRUCT, |_, a| answer(a[0]));
            e.register(ADD_REFERENCE, nothing);
            e.register(REMOVE_REFERENCE, nothing);
            let destination = if c.word(0) == 0 { 0 } else { e.mem.alloc(0x40) };
            let info = e.mem.alloc(0x20);
            e.mem.set_u32(info + 0x10, c.word(1));
            vec![wrapper, destination, info]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn chain_fn_00cc9410() {
        Diff::new(entry!(0x00cc_9410, constraints::fn_00cc9410(Ptr)))
            .hk()
            .inputs(&[Input::Of(&[0x0000_0010, 0x4000_0003, 0x8000_0010])])
            .setup(|e, c| {
                route_allocation(e, 0);
                let this = e.mem.alloc(0x40);
                e.mem.set_u32(this + 0x14, 0x7000);
                e.mem.set_u32(this + 0x18, 5);
                e.mem.set_u32(this + 0x1c, c.word(0));
                vec![this]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn chain_fn_00cc94b0() {
        Diff::new(entry!(0x00cc_94b0, constraints::fn_00cc94b0(Ptr)))
            .hk()
            .inputs(&[Input::Of(&[0x0000_0006, 0x8000_0006])])
            .setup(|e, c| {
                route_allocation(e, 0);
                let this = e.mem.alloc(0x40);
                e.mem.set_u32(this + 0x20, 0x7000);
                e.mem.set_u32(this + 0x24, 5);
                e.mem.set_u32(this + 0x28, c.word(0));
                e.mem.set_u32(this + 0x1c, 0x8000_0000);
                vec![this]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn chain_cinfo_scalar_deleting_destructor() {
        Diff::new(entry!(
            0x00cc_9540,
            constraints::hk_ball_socket_chain_cinfo_scalar_deleting_destructor(Ptr, u32)
                -> Ptr
        ))
        .hk()
        .inputs(&[Input::Word, Input::Flag])
        .setup(|e, c| {
            route_allocation(e, 0);
            e.register(MEMORY_FREE, nothing);
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x28, 0x8000_0000);
            e.mem.set_u32(this + 0x1c, 0x8000_0000);
            vec![this, c.word(1)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn chain_create_cinfo() {
        Diff::new(entry!(
            0x00cc_9560,
            constraints::bhk_ball_socket_constraint_chain_create_cinfo(Ptr, Ptr) -> u32
        ))
        .goes_by_address(&[0x00d5_3900, 0x00cc_91c0])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x55);
            let block = e.mem.alloc(0x2c);
            let choice = c.word(0);
            e.register_double(MEMORY_ALLOCATE, move |_, _| {
                answer(if choice == 3 { 0 } else { block })
            });
            // The copy chain CreateCinfo reaches through bhkBallSocketConstraintChain::CopyCinfo.
            let allocator = object(
                e,
                0x20,
                &[
                    (4, 0x0900_0004),
                    (0xc, 0x0900_000c),
                    (0x10, 0x0900_0010),
                    (0x14, 0x0900_0014),
                ],
                &[],
            );
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            route_memory(e, router);
            let buffer = e.mem.alloc(0x100);
            e.register_double(0x0900_000c, move |_, _| answer(buffer));
            e.register_double(0x0900_0014, move |_, _| answer(buffer));
            e.register(0x0900_0010, nothing);
            e.register(CHAIN_COPY_CINFO, nothing);
            let this = e.mem.alloc(0x20);
            match choice {
                1 | 2 => {
                    let constraint = e.mem.alloc(0x20);
                    let source = e.mem.alloc(0x40);
                    e.mem.set_u32(this + 8, constraint);
                    e.mem.set_u32(constraint + 0xc, source);
                    let block = e.mem.alloc(0x40);
                    e.mem.set_u32(source + 0x18, block);
                    e.mem.set_u32(source + 0x1c, 0);
                }
                _ => {}
            }
            if choice == 2 {
                e.mem.set_u32(this + 0xc, 0x5050);
            }
            let created = e.mem.alloc(4);
            vec![this, created]
        })
        .run()
        .assert_same();
    }
}

mod blend_area {
    use super::*;
    use engine_typed::havok::blend;

    const SCOPE_WORD: u32 = 0x2b4;
    const TLS_UPDATE_STATE: u32 = 0x2c0;
    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    const SIZED_DELETE: u32 = 0x00aa_1460;
    const BASE_CONSTRUCT: u32 = 0x00c6_b910;
    const BASE_DESTRUCTOR: u32 = 0x00c6_c290;
    const COLLISION_COPY: u32 = 0x00c6_57f0;
    const COLLISION_IS_EQUAL: u32 = 0x00c8_7fb0;
    const COLLISION_LOAD_BINARY: u32 = 0x00c6_5800;
    const COLLISION_LINK_OBJECT: u32 = 0x00c6_5810;
    const COLLISION_SAVE_BINARY: u32 = 0x00c6_5820;
    const NI_TO_HK_TRANSFORM: u32 = 0x00c6_5b00;
    const REGISTER_STREAMABLES_THUNK: u32 = 0x00c8_7fa0;
    const REFRESH_WORLD_DATA: u32 = 0x00a6_8bf0;
    const RTTI_CAST: u32 = 0x0065_3290;
    const RTTI_CLASS: u32 = 0x0126_7e64;
    const RTTI_CHILD_OWNER: u32 = 0x011f_4428;
    const RTTI_UPDATE_TARGET: u32 = 0x0120_43f8;
    const RTTI_MOTION_OBJECT: u32 = 0x0126_81c0;
    const GET_OBJECT_BY_NAME: u32 = 0x00c4_b470;
    const INTERN_STRING: u32 = 0x00a5_b690;
    const EMPTY_STRING: u32 = 0x0109_b220;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const MODE_PREDICATE: u32 = 0x00c8_cce0;
    const EMPTY_MARKER: u32 = 0x00a2_9680;
    const GET_CONTROLLER: u32 = 0x00a5_c570;
    const FLOAT_PAIR_TABLE: u32 = 0x011b_06d8;
    const COUNT_CLASS: u32 = 0x0126_7e60;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
    const NI_GET_VIEWER_STRING_BOOL: u32 = 0x00a7_d370;
    const NI_GET_VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
    const FORMAT_TEXT: u32 = 0x0040_6d00;
    const COLLISION_ADD_VIEWER_STRINGS: u32 = 0x00c6_6060;
    const STRINGS_GROW: u32 = 0x0096_ad30;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    const RIGID_BODY_GET_POSITION: u32 = 0x0056_0bc0;
    const RIGID_BODY_GET_ROTATION: u32 = 0x0056_0c20;
    const BODY_PREDICATE: u32 = 0x008c_ffa0;
    const QUATERNION_TO_ROTATION: u32 = 0x004f_0180;
    const QUATERNION_FROM_ROTATION: u32 = 0x00a6_df40;
    const POINT_SUBTRACT: u32 = 0x0045_78c0;

    fn set_state(e: &mut Engine, value: u32) {
        let word = e.tls() + TLS_UPDATE_STATE;
        e.mem.set_u32(word, value);
    }

    /// The cast double: succeeds (answering the object) for the `(object, rtti)` pairs given.
    fn cast_double(e: &mut Engine, ok: Vec<(u32, u32)>) {
        e.register_double(RTTI_CAST, move |_, a| {
            answer(if ok.contains(&(a[0], a[1])) { a[0] } else { 0 })
        });
    }

    /// A node with the child array at `+0xA0` (count `+0xA6`, word `+0xA8`), a field at
    /// `+0x1C` and virtual slot 0xC answering `list`.
    fn node(e: &mut Engine, field: u32, children: &[u32], word: u16, list: u32) -> u32 {
        let slot = 0x0900_0000 + list;
        e.register_double(slot, move |_, _| answer(list));
        let node = object(e, 0x100, &[(0xc, slot)], &[]);
        let array = e.mem.alloc(0x40);
        for (index, child) in children.iter().enumerate() {
            e.mem.set_u32(array + 4 * index as u32, *child);
        }
        e.mem.set_u32(node + 0x1c, field);
        e.mem.set_u32(node + 0xa0, array);
        e.mem.set_u16(node + 0xa6, children.len() as u16);
        e.mem.set_u16(node + 0xa8, word);
        node
    }

    fn map_counter(e: &mut Engine) {
        e.map(COUNT_CLASS, 4);
        e.set_global(COUNT_CLASS, 10u32);
    }

    /// The Havok object word table with the pair at index 3 and a Havok object of class
    /// `word` holding it.
    fn havok_object(e: &mut Engine, slots: &[(u32, u32)], word: u32) -> u32 {
        let object = object(e, 0x100, slots, &[]);
        let body = e.mem.alloc(0x100);
        e.mem.set_u32(object + 8, body);
        e.mem.set_u32(body + 0x2c, word);
        object
    }

    fn pair_table(e: &mut Engine, first: f32, second: f32) {
        e.map(FLOAT_PAIR_TABLE, 0x100);
        e.mem.set_f32(FLOAT_PAIR_TABLE + 3 * 8, first);
        e.mem.set_f32(FLOAT_PAIR_TABLE + 3 * 8 + 4, second);
    }

    #[test]
    fn blend_get_rtti() {
        Diff::new(entry!(
            0x00c8_1570,
            blend::bhk_blend_collision_object_get_r_t_t_i() -> u32
        ))
        .hk()
        .run()
        .assert_same();
    }

    #[test]
    fn blend_fn_00c81580() {
        Diff::new(entry!(0x00c8_1580, blend::fn_00c81580(Ptr, Ptr, u32)))
            .hk()
            .inputs(&[Input::Word, Input::Word, Input::Word])
            .setup(|e, _| {
                e.register(COLLISION_COPY, nothing);
                let this = e.mem.alloc(0x40);
                e.mem.set_u32(this + 0x1c, 0x7f80_0001);
                e.mem.set_f32(this + 0x18, 0.25);
                e.mem.set_u32(this + 0x24, 0x1234);
                let destination = e.mem.alloc(0x40);
                vec![this, destination, 0x77]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn blend_is_equal() {
        Diff::new(entry!(
            0x00c8_15b0,
            blend::bhk_blend_collision_object_is_equal(Ptr, Ptr) -> bool
        ))
        .goes_by_address(&[0x00c8_7fb0])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let base = c.word(0) != 0;
            e.register_double(COLLISION_IS_EQUAL, move |_, _| answer(u32::from(base)));
            let this = e.mem.alloc(0x40);
            let other = e.mem.alloc(0x40);
            e.mem.set_f32(this + 0x18, 0.5);
            e.mem.set_f32(other + 0x18, 0.5);
            e.mem.set_f32(this + 0x1c, 2.0);
            e.mem.set_f32(other + 0x1c, 2.0);
            if c.word(0) == 2 {
                e.mem.set_f32(other + 0x18, 0.75);
            }
            vec![this, other]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn blend_constructor() {
        Diff::new(entry!(0x00c8_1600, blend::fn_00c81600(Ptr) -> Ptr))
            .hk()
            .inputs(&[Input::Word])
            .setup(|e, _| {
                map_counter(e);
                e.register(BASE_CONSTRUCT, nothing);
                let this = e.mem.alloc(0x40);
                e.mem.set_u16(this + 0xc, 0xffff);
                e.mem.set_u32(this + 0x24, 5);
                e.mem.set_u32(this + 0x28, 5);
                e.mem.set_u8(this + 0x14, 5);
                vec![this]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn blend_scalar_deleting_destructor() {
        Diff::new(entry!(
            0x00c8_1640,
            blend::bhk_blend_collision_object_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ))
        .hk()
        .inputs(&[Input::Word, Input::Flag])
        .setup(|e, c| {
            map_counter(e);
            e.register(BASE_DESTRUCTOR, nothing);
            e.register(SIZED_DELETE, nothing);
            vec![e.mem.alloc(0x40), c.word(1)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn blend_create_clone() {
        Diff::new(entry!(
            0x00c8_1670,
            blend::bhk_blend_collision_object_create_clone(Ptr, u32) -> u32
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1]), Input::Word])
        .expect_stops(|case| case.word(0) == 1)
        .setup(|e, c| {
            map_counter(e);
            let block = e.mem.alloc(0x40);
            let allocation = if c.word(0) == 0 { block } else { 0 };
            e.register_double(HEAP_ALLOCATE, move |_, _| answer(allocation));
            e.register(BASE_CONSTRUCT, nothing);
            e.register(COLLISION_COPY, nothing);
            let this = e.mem.alloc(0x40);
            e.mem.set_f32(this + 0x18, 0.5);
            e.mem.set_f32(this + 0x1c, 0.75);
            e.mem.set_u32(this + 0x24, 9);
            vec![this, 0x7700]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn blend_new() {
        Diff::new(entry!(0x00c8_1730, blend::fn_00c81730() -> u32))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                map_counter(e);
                let block = e.mem.alloc(0x40);
                let allocation = if c.word(0) == 0 { block } else { 0 };
                e.register_double(HEAP_ALLOCATE, move |_, _| answer(allocation));
                e.register(BASE_CONSTRUCT, nothing);
                vec![]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn blend_force_update_world_data() {
        Diff::new(entry!(
            0x00c8_1890,
            blend::bhk_blend_collision_object_force_update_world_data(Ptr)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let case = c.word(0);
            set_state(
                e,
                if case == 0 {
                    3
                } else if case == 2 {
                    2
                } else {
                    0
                },
            );
            e.register(NI_TO_HK_TRANSFORM, nothing);
            e.register(REFRESH_WORLD_DATA, nothing);
            e.register(0x0900_00a4, nothing);
            let this = object(e, 0x40, &[(0xa4, 0x0900_00a4)], &[]);
            let block = e.mem.alloc(0x40);
            e.mem.set_u32(this + 8, block);
            e.mem.set_u8(
                this + 0xc,
                match case {
                    1 | 2 => 0x40,
                    3 => 0x01,
                    _ => 0,
                },
            );
            vec![this]
        })
        .run()
        .assert_same();
    }

    /// A stream whose file (read at `+0x24C`, write at `+0x250`) has the read function
    /// 0x0900_0040 and the write function 0x0900_0044, position 100.
    fn stream_setup(e: &mut Engine, version: u32) -> u32 {
        let file = object(e, 0x40, &[], &[]);
        e.mem.set_u32(file + 8, 0x0900_0040);
        e.mem.set_u32(file + 0xc, 0x0900_0044);
        e.mem.set_u32(file + 4, 100);
        let stream = e.mem.alloc(0x300);
        e.mem.set_u32(stream + 0x24c, file);
        e.mem.set_u32(stream + 0x250, file);
        e.mem.set_u32(stream + 4, version);
        stream
    }

    #[test]
    fn blend_load_binary() {
        Diff::new(entry!(
            0x00c8_18f0,
            blend::bhk_blend_collision_object_load_binary(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c6_5800])
        .inputs(&[Input::Of(&[8, 7, 0x20])])
        .setup(|e, c| {
            let stream = stream_setup(e, c.word(0));
            e.register(COLLISION_LOAD_BINARY, nothing);
            e.register(0x0900_0040, |e, a| {
                e.mem.set_u32(a[1], 0x3f00_0000);
                answer(4)
            });
            vec![e.mem.alloc(0x40), stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn blend_save_binary() {
        Diff::new(entry!(
            0x00c8_19f0,
            blend::bhk_blend_collision_object_save_binary(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c6_5820])
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            let stream = stream_setup(e, 8);
            e.register(COLLISION_SAVE_BINARY, nothing);
            e.register(0x0900_0044, |_, _| answer(4));
            vec![e.mem.alloc(0x40), stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn blend_link_object() {
        Diff::new(entry!(
            0x00c8_19a0,
            blend::bhk_blend_collision_object_link_object(Ptr, u32)
        ))
        .goes_by_address(&[0x00c6_5810])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            pair_table(e, 0.5, 0.25);
            e.mem.set_u32(FLOAT_PAIR_TABLE + 3 * 8, 0x7f80_0001);
            e.mem.set_f32(FLOAT_PAIR_TABLE, 4.0);
            e.mem.set_f32(FLOAT_PAIR_TABLE + 4, 8.0);
            e.register(COLLISION_LINK_OBJECT, nothing);
            let this = e.mem.alloc(0x40);
            e.mem.set_u16(this + 0xc, 0x0100);
            let hk = match c.word(0) {
                0 => havok_object(e, &[], 0x0000_0308),
                1 => havok_object(e, &[], 0x0000_0000),
                _ => object(e, 0x100, &[], &[]),
            };
            e.mem.set_u32(this + 0x10, hk);
            vec![this, 0x5000]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn blend_synchronize_motion_type() {
        Diff::new(entry!(
            0x00c8_1a50,
            blend::bhk_blend_collision_object_synchronize_motion_type(Ptr)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            e.register(0x0900_00e4, nothing);
            let this = object(e, 0x40, &[], &[]);
            let hk = object(e, 0x100, &[(0xe4, 0x0900_00e4)], &[]);
            let (mode, byte) = match c.word(0) {
                0 => (4u32, Some(5u8)),
                1 => (1, Some(4)),
                _ => (1, Some(3)),
            };
            let body = e.mem.alloc(0x100);
            e.mem.set_u8(body + 0xe8, byte.unwrap());
            e.mem.set_u32(hk + 8, body);
            e.mem.set_u32(this + 0x10, hk);
            e.mem.set_u32(this + 0x20, mode);
            vec![this]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn blend_motion_notification() {
        Diff::new(entry!(0x00c8_1aa0, blend::fn_00c81aa0(Ptr)))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(|e, c| {
                e.register(0x0900_009c, nothing);
                let kind = match c.word(0) {
                    0 => 8u32,
                    1 => 0x1d,
                    2 => 0x88,
                    _ => 1,
                };
                let hk = havok_object(e, &[(0x9c, 0x0900_009c)], kind);
                let this = object(e, 0x40, &[], &[]);
                e.mem.set_u32(this + 0x10, hk);
                e.mem
                    .set_u32(this + 0x24, if c.word(0) == 3 { 0 } else { 0x77 });
                vec![this]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn blend_fn_00c81ae0() {
        Diff::new(entry!(0x00c8_1ae0, blend::fn_00c81ae0(Ptr)))
            .hk()
            .inputs(&[Input::Of(&[0, 5])])
            .setup(|e, c| {
                set_state(e, 0);
                e.register(NI_TO_HK_TRANSFORM, nothing);
                e.register(0x0900_009c, nothing);
                let hk = havok_object(e, &[(0x9c, 0x0900_009c)], 8);
                let this = object(e, 0x40, &[], &[]);
                e.mem.set_u32(this + 0x10, hk);
                e.mem.set_u32(this + 0x24, 0x77);
                e.mem.set_u16(this + 0xc, 0x0040);
                e.mem.set_u32(this + 0x28, c.word(0));
                vec![this]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn blend_fn_00c81b40() {
        Diff::new(entry!(0x00c8_1b40, blend::fn_00c81b40(u32)))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
            .setup(|e, c| {
                let case = c.word(0);
                let this = e.mem.alloc(0x40);
                let owner = e.mem.alloc(0x40);
                let vtable = e.mem.alloc(0xc0);
                let inner = e.mem.alloc(0x40);
                e.mem.set_u32(vtable + 0x9c, 0x0900_0003);
                e.mem.set_u32(owner, vtable);
                e.mem.set_u32(owner + 8, inner);
                e.mem.set_u32(
                    inner + 0x2c,
                    match case {
                        1 | 4 => 8,
                        2 => 0x1d,
                        3 => 0x88,
                        _ => 7,
                    },
                );
                e.mem.set_u32(this + 0x10, owner);
                e.mem.set_u32(this + 0x24, if case == 5 { 0 } else { 0x55 });
                e.mem.set_u32(
                    this + 0x28,
                    match case {
                        0 => 3,
                        4 => 0,
                        _ => 1,
                    },
                );
                e.register(0x0900_0003, nothing);
                vec![this]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn blend_fn_00c81b90() {
        Diff::new(entry!(0x00c8_1b90, blend::fn_00c81b90(Ptr, u32) -> f32))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
            .setup(|e, c| {
                let case = c.word(0);
                e.map(EMPTY_STRING, 4);
                e.set_global(EMPTY_STRING, 0x9999u32);
                let root = e.mem.alloc(0x40);
                let named = e.mem.alloc(0x40);
                let root_field = e.mem.alloc(0x40);
                let named_field = e.mem.alloc(0x40);
                e.mem
                    .set_u32(root + 0x1c, if case == 5 { 0 } else { root_field });
                e.mem.set_u32(named + 0x1c, named_field);
                e.mem.set_f32(root_field + 0x18, 0.5);
                e.mem.set_u32(named_field + 0x18, 0x7f80_0001);
                let handle = e.mem.alloc(0x20) + 8;
                e.mem.set_u32(handle - 8, 5);
                if case == 2 {
                    e.set_global(EMPTY_STRING, handle);
                }
                e.register_double(INTERN_STRING, move |_, _| answer(handle));
                let found = e.mem.alloc(4);
                e.mem.set_u32(found, if case == 1 { 0 } else { named });
                e.register_double(GET_OBJECT_BY_NAME, move |e, a| {
                    assert_eq!(e.mem.u32(a[1]), handle);
                    answer(e.mem.u32(found))
                });
                e.register_double(INTERLOCKED_DECREMENT, |e, a| {
                    let value = e.mem.u32(a[0]).wrapping_sub(1);
                    e.mem.set_u32(a[0], value);
                    answer(value)
                });
                cast_double(
                    e,
                    if case == 3 {
                        vec![]
                    } else {
                        vec![(named_field, RTTI_CLASS), (root_field, RTTI_CLASS)]
                    },
                );
                let root = if case == 4 { 0 } else { root };
                let name = if case == 3 { 0 } else { 0x4040 };
                vec![root, name]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn blend_get_first_collision_object() {
        Diff::new(entry!(
            0x00c8_1c50,
            blend::bhk_blend_collision_object_get_first_collision_object(Ptr) -> u32
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
        .setup(|e, c| {
            let case = c.word(0);
            cast_double(e, vec![]);
            let root = match case {
                0 => 0,
                1 => {
                    let own = e.mem.alloc(0x40);
                    cast_double(e, vec![(own, RTTI_CLASS)]);
                    node(e, own, &[], 0, 0)
                }
                2 => {
                    let field = e.mem.alloc(0x40);
                    let first = node(e, 0x1111, &[], 0, 0);
                    let child = node(e, field, &[], 0, 0);
                    cast_double(e, vec![(child, RTTI_CHILD_OWNER), (field, RTTI_CLASS)]);
                    node(e, 0x2222, &[child, first], 1, 0)
                }
                3 => {
                    let field = e.mem.alloc(0x40);
                    let first = node(e, 0x1111, &[], 0, 0);
                    let second = node(e, field, &[], 0, 0);
                    cast_double(e, vec![(field, RTTI_CLASS)]);
                    node(e, 0x2222, &[first, second], 0, 0)
                }
                4 => {
                    let first = node(e, 0x1111, &[], 0, 0);
                    cast_double(e, vec![]);
                    node(e, 0x2222, &[first], 0, 0)
                }
                5 => {
                    let inner = e.mem.alloc(0x40);
                    let element_a = node(e, 0x3333, &[], 0, 0);
                    let element_b = node(e, inner, &[], 0, 0);
                    let list = node(e, 0, &[element_a, element_b], 0, 0);
                    let candidate = node(e, 0, &[], 0, list);
                    let first = node(e, 0x1111, &[], 0, 0);
                    cast_double(e, vec![(inner, RTTI_CLASS)]);
                    node(e, 0x2222, &[first, candidate], 0, 0)
                }
                6 => {
                    let element_a = node(e, 0x3333, &[], 0, 0);
                    let list = node(e, 0, &[element_a], 0, 0);
                    let candidate = node(e, 0, &[], 0, list);
                    let first = node(e, 0x1111, &[], 0, 0);
                    cast_double(e, vec![]);
                    node(e, 0x2222, &[first, candidate], 0, 0)
                }
                7 => {
                    let empty = node(e, 0, &[], 0, 0);
                    let candidate = node(e, 0, &[], 0, empty);
                    let first = node(e, 0x1111, &[], 0, 0);
                    node(e, 0x2222, &[first, candidate], 0, 0)
                }
                _ => {
                    cast_double(e, vec![]);
                    let candidate = node(e, 0, &[], 0, 0);
                    let first = node(e, 0x1111, &[], 0, 0);
                    node(e, 0x2222, &[first, candidate], 0, 0)
                }
            };
            vec![root]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn blend_fn_00c81db0() {
        Diff::new(entry!(0x00c8_1db0, blend::fn_00c81db0(Ptr, u32)))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                let case = c.word(0);
                if case == 0 {
                    return vec![0, 0x66];
                }
                let target_a = e.mem.alloc(0x40);
                let target_b = e.mem.alloc(0x40);
                e.register_double(0x0900_0a3c, move |_, _| answer(target_a));
                e.register_double(0x0900_0b3c, move |_, _| answer(target_b));
                let cast_a = object(e, 0x40, &[(0x3c, 0x0900_0a3c)], &[]);
                let cast_b = object(e, 0x40, &[(0x3c, 0x0900_0b3c)], &[]);
                let leaf = node(e, cast_b, &[], 0, 0);
                let plain = node(e, 0, &[], 0, 0);
                let list = node(e, 0, &[leaf, plain], 0, 0);
                let root = node(e, cast_a, &[], 0, list);
                if case == 1 {
                    cast_double(
                        e,
                        vec![(cast_a, RTTI_UPDATE_TARGET), (cast_b, RTTI_UPDATE_TARGET)],
                    );
                } else {
                    cast_double(e, vec![(cast_b, RTTI_UPDATE_TARGET)]);
                }
                vec![root, if case == 2 { 0x77 } else { 0x55 }]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn blend_get_bip_blend_value() {
        Diff::new(entry!(
            0x00c8_2580,
            blend::bhk_blend_collision_object_get_bip_blend_value(Ptr) -> f32
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let own = e.mem.alloc(0x40);
            e.mem.set_u32(own + 0x18, 0x7f80_0001);
            let root = node(e, own, &[], 0, 0);
            cast_double(
                e,
                if c.word(0) == 0 {
                    vec![(own, RTTI_CLASS)]
                } else {
                    vec![]
                },
            );
            vec![root]
        })
        .run()
        .assert_same();
    }

    /// The chain of `SetBipTransform`: the node answers `a` through slot 0xC, whose first
    /// child answers `b`, whose first child answers `c`; `00c81c50` finds an object with the
    /// float `blend` at `+0x18` and the Havok body `body` at `+0x10`.
    fn bip_setup(
        e: &mut Engine,
        blend: f32,
        body: u32,
        predicate: bool,
        c_word: u32,
        update: u32,
    ) -> Vec<u32> {
        let a = object(e, 0x100, &[(0xb8, 0x0900_00b8)], &[]);
        let b = e.mem.alloc(0x100);
        let c = e.mem.alloc(0x100);
        let object_blend = e.mem.alloc(0x40);
        e.mem.set_f32(object_blend + 0x18, blend);
        e.mem.set_u32(object_blend + 0x10, body);
        e.mem.set_u32(b + 0x1c, object_blend);
        cast_double(e, vec![(object_blend, RTTI_CLASS)]);
        let child_a = object(e, 0x40, &[(0xc, 0x0900_001c)], &[]);
        let child_b = object(e, 0x40, &[(0xc, 0x0900_002c)], &[]);
        let node = object(e, 0x40, &[(0xc, 0x0900_000c)], &[]);
        for (holder, child) in [(a, child_a), (b, child_b)] {
            let list = e.mem.alloc(8);
            e.mem.set_u32(list, child);
            e.mem.set_u32(holder + 0xa0, list);
            e.mem.set_u16(holder + 0xa6, 1);
        }
        e.register_double(0x0900_000c, move |_, _| answer(a));
        e.register_double(0x0900_001c, move |_, _| answer(b));
        e.register_double(0x0900_002c, move |_, _| answer(c));
        e.register_double(BODY_PREDICATE, move |_, _| answer(u32::from(predicate)));
        e.register(RIGID_BODY_GET_POSITION, |e, a| {
            for (lane, value) in [1.0f32, 2.0, 3.0].into_iter().enumerate() {
                e.mem.set_f32(a[1] + 4 * lane as u32, value);
            }
            Ret::default()
        });
        e.register(RIGID_BODY_GET_ROTATION, nothing);
        e.register(QUATERNION_TO_ROTATION, |e, a| {
            for lane in 0..9u32 {
                e.mem.set_u32(a[1] + 4 * lane, 0x100 + lane);
            }
            Ret::default()
        });
        e.register(QUATERNION_FROM_ROTATION, nothing);
        e.register(POINT_SUBTRACT, nothing);
        e.register(REFRESH_WORLD_DATA, nothing);
        e.register(0x0900_00b8, nothing);
        for lane in 0..9u32 {
            e.mem.set_u32(a + 0x34 + 4 * lane, 0x500 + lane);
        }
        for (lane, value) in [10.0f32, 20.0, 30.0].into_iter().enumerate() {
            e.mem.set_f32(a + 0x58 + 4 * lane as u32, value);
        }
        e.mem.set_u32(c + 0x1c, c_word);
        for lane in 0..13u32 {
            e.mem.set_f32(c + 0x68 + 4 * lane, 1.0 + lane as f32);
        }
        let position = e.mem.alloc(0x10);
        for lane in 0..3u32 {
            e.mem.set_u32(position + 4 * lane, 0xdead_0000);
        }
        vec![node, position, update]
    }

    #[test]
    fn blend_set_bip_transform() {
        // (blend, body, predicate, c word, update)
        let cases: [(u32, u32, u32, u32, u32); 5] = [
            (0, 0, 0, 1, 0),
            (1, 0x7700, 1, 1, 0),
            (2, 0, 0, 1, 1),
            (3, 0, 0, 0, 0),
            (4, 0, 0, 1, 0),
        ];
        let floats = [0.5f32, 0.5, 0.0, 0.5, 0.5];
        for ((blend, body, predicate, c_word, update), value) in cases.into_iter().zip(floats) {
            Diff::new(entry!(
                0x00c8_21b0,
                blend::bhk_blend_collision_object_set_bip_transform(Ptr, Ptr, u32)
            ))
            .hk()
            .inputs(&[Input::Word, Input::Word, Input::Word])
            .setup(move |e, _| {
                if blend == 4 {
                    return vec![0, e.mem.alloc(0x10), 0];
                }
                bip_setup(e, value, body, predicate != 0, c_word, update)
            })
            .run()
            .assert_same();
        }
    }

    #[test]
    fn blend_set_motion_type() {
        // (mode, table first, table second, havok word, flag, given object, old mode)
        let cases: [(u32, f32, f32, u32, bool, u32, u32); 7] = [
            (5, 0.5, 0.25, 0x0308, false, 0, 5),
            (1, 0.5, 0.25, 0x0308, false, 0, 5),
            (5, 2.0, 0.25, 0x0308, false, 0, 5),
            (2, 0.5, 0.25, 0x0308, true, 0, 5),
            (5, 0.5, 0.25, 0x0003, false, 0, 5),
            (5, 0.5, 0.25, 0x0308, false, 0, 1),
            (5, 0.5, 0.25, 0x0308, false, 1, 5),
        ];
        for (mode, first, second, word, _flag, given, old) in cases {
            Diff::new(entry!(
                0x00c8_23b0,
                blend::bhk_blend_collision_object_set_motion_type(Ptr, u32, u32, bool)
            ))
            .hk()
            .inputs(&[Input::Word, Input::Word, Input::Word, Input::Flag])
            .setup(move |e, c| {
                set_state(e, 0);
                e.register(MODE_PREDICATE, |e, a| {
                    let mode = e.mem.u32(a[0]) as i32;
                    answer(u32::from(mode > 0 && (mode < 4 || mode == 6)))
                });
                e.register_double(RTTI_CAST, move |_, a| {
                    answer(if given != 0 && a[1] == RTTI_MOTION_OBJECT {
                        a[0]
                    } else {
                        0
                    })
                });
                e.register(REFRESH_WORLD_DATA, nothing);
                e.register(0x0900_009c, nothing);
                e.register(0x0900_00e4, |_, _| answer(0));
                e.register(EMPTY_MARKER, nothing);
                e.register(GET_CONTROLLER, |_, _| answer(0));
                pair_table(e, first, second);
                let hk = havok_object(e, &[(0x9c, 0x0900_009c), (0xe4, 0x0900_00e4)], word);
                e.mem.set_u32(e.mem.u32(hk + 8) + 8, 0);
                let this = object(e, 0x40, &[], &[]);
                e.mem.set_u32(this + 0x10, hk);
                e.mem.set_u32(this + 0x20, old);
                e.mem.set_u32(this + 0x24, 0x77);
                let block = e.mem.alloc(0x40);
                e.mem.set_u32(this + 8, block);
                let object = if given != 0 {
                    havok_object(e, &[(0xe4, 0x0900_00e4)], 0x0003)
                } else {
                    0
                };
                vec![this, mode, object, c.word(3)]
            })
            .run()
            .assert_same();
        }
    }

    #[test]
    fn blend_register_streamables() {
        Diff::new(entry!(
            0x00cb_7610,
            blend::bhk_s_p_collision_object_register_streamables(Ptr, Ptr) -> u32
        ))
        .goes_by_address(&[0x00c8_7fa0])
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            e.register(REGISTER_STREAMABLES_THUNK, |_, a| answer(a[0] + a[1]));
            vec![0x100, 0x20]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn blend_add_viewer_strings() {
        Diff::new(entry!(
            0x00c8_25b0,
            blend::bhk_blend_collision_object_add_viewer_strings(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c6_6060])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let scope = e.tls() + SCOPE_WORD;
            e.mem.set_u32(scope, 0x66);
            e.map(RTTI_CLASS, 4);
            e.set_global(RTTI_CLASS, 0x5151_0001u32);
            e.register(COLLISION_ADD_VIEWER_STRINGS, nothing);
            e.register(NI_GET_VIEWER_STRING, |_, _| answer(0x1111_1101));
            e.register(NI_GET_VIEWER_STRING_FLOAT, |_, a| {
                answer(0xaaaa_0000 + (a[0] & 0xffff))
            });
            e.register(NI_GET_VIEWER_STRING_BOOL, |_, a| {
                answer(0xbbbb_0000 + (a[0] & 0xffff))
            });
            e.register(FORMAT_TEXT, nothing);
            e.register(NI_GET_VIEWER_STRING_TEXT, |_, _| answer(0xcccc_0001));
            e.register(STRINGS_GROW, nothing);
            e.register_double(STRINGS_SET_AT, |e, a| {
                let size = e.mem.u16(a[0] + 0xa);
                e.mem.set_u16(a[0] + 0xa, size + 1);
                Ret::default()
            });
            let this = e.mem.alloc(0x40);
            e.mem.set_f32(this + 0x18, 1.5);
            e.mem.set_f32(this + 0x1c, -2.0);
            e.mem
                .set_u16(this + 0xc, if c.word(0) == 0 { 0x0200 } else { 0x0100 });
            e.mem.set_u32(this + 0x24, 0x1234);
            let strings = e.mem.alloc(0x10);
            if c.word(0) == 0 {
                e.mem.set_u16(strings + 8, 16);
            } else {
                e.mem.set_u16(strings + 8, 5);
                e.mem.set_u16(strings + 0xa, 4);
                e.mem.set_u16(strings + 0xe, 3);
            }
            vec![this, strings]
        })
        .run()
        .assert_same();
    }
}

mod add_rotation_area {
    use super::*;
    use engine_typed::havok::blend;

    const SCOPE_WORD: u32 = 0x2b4;
    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    const SIZED_DELETE: u32 = 0x00aa_1460;
    const BLEND_DESTRUCTOR: u32 = 0x00c8_1550;
    const BLEND_UPDATE_WORLD_DATA: u32 = 0x00c8_17d0;
    const FLOAT_PAIR_TABLE: u32 = 0x011b_06d8;
    const READER: u32 = 0x7000_0011;
    const WRITER: u32 = 0x7000_0010;
    const BASE_CONSTRUCT: u32 = 0x00c6_b910;
    const COUNT_CLASS: u32 = 0x0126_7e60;
    const RTTI_CLASS: u32 = 0x0126_7e64;
    const COLLISION_COPY: u32 = 0x00c6_57f0;
    const SET_WORLD_OBJECT: u32 = 0x00c6_b980;
    const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
    const MATRIX_GET_VIEWER_STRING: u32 = 0x00a5_98f0;
    const REFRESH_WORLD_DATA: u32 = 0x00a6_8bf0;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const DEFAULT_MATRIX: u32 = 0x011a_9448;
    const CLASS_NAME_POINTER: u32 = 0x0126_81cc;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const STRINGS_GROW: u32 = 0x0096_ad30;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;

    fn default_matrix(e: &mut Engine) {
        e.map(DEFAULT_MATRIX, 0x24);
        for index in 0..9u32 {
            e.mem.set_u32(DEFAULT_MATRIX + 4 * index, 0x100 + index);
        }
    }

    #[test]
    fn get_rtti_returns_the_constant() {
        Diff::new(entry!(
            0x00c8_ff70,
            blend::bhk_blend_collision_object_add_rotation_get_r_t_t_i() -> u32
        ))
        .hk()
        .run()
        .assert_same();
    }

    #[test]
    fn thunks_forward_their_words_and_answers() {
        Diff::new(entry!(
            0x00c8_ff80,
            blend::bhk_blend_collision_object_add_rotation_load_binary(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c6_5800])
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            let stream = e.mem.alloc(0x300);
            let file = e.mem.alloc(0x20);
            e.mem.set_u32(stream + 0x24c, file);
            e.register(0x00c6_5800, nothing);
            e.register(READER, |e, a| {
                e.mem.set_u32(a[1], 0x3f80_0000);
                a[2].into_ret()
            });
            e.mem.set_u32(file + 8, READER);
            vec![e.mem.alloc(0x40), stream]
        })
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00c8_ff90,
            blend::bhk_blend_collision_object_add_rotation_link_object(Ptr, u32)
        ))
        .goes_by_address(&[0x00c6_5810])
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            e.register(0x00c6_5810, nothing);
            e.map(FLOAT_PAIR_TABLE, 0x100);
            let world = e.mem.alloc(0x40);
            e.mem.set_u32(world + 0x2c, 0x300);
            let object = e.mem.alloc(0x20);
            e.mem.set_u32(object + 8, world);
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x10, object);
            vec![this, 0x1234]
        })
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00c8_ffa0,
            blend::bhk_blend_collision_object_add_rotation_register_streamables(Ptr, Ptr) -> u32
        ))
        .goes_by_address(&[0x00c8_7fa0])
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            e.register(0x00c8_7fa0, |_, a| answer(a[0] ^ a[1]));
            vec![0x1000, 0x2000]
        })
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00c8_ffb0,
            blend::bhk_blend_collision_object_add_rotation_save_binary(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c6_5820])
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            let stream = e.mem.alloc(0x300);
            let file = e.mem.alloc(0x20);
            e.mem.set_u32(stream + 0x250, file);
            e.register(0x00c6_5820, nothing);
            e.register(WRITER, |_, a| a[2].into_ret());
            e.mem.set_u32(file + 0xc, WRITER);
            vec![e.mem.alloc(0x40), stream]
        })
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00c8_ffc0,
            blend::bhk_blend_collision_object_add_rotation_is_equal(Ptr, Ptr) -> u8
        ))
        .goes_by_address(&[0x00c8_7fb0])
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            e.register(0x00c8_7fb0, |_, _| true.into_ret());
            let this = e.mem.alloc(0x40);
            let other = e.mem.alloc(0x40);
            e.mem.set_f32(this + 0x18, 1.5);
            e.mem.set_f32(other + 0x18, 1.5);
            e.mem.set_f32(this + 0x1c, -2.0);
            e.mem.set_f32(other + 0x1c, -2.0);
            vec![this, other]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn constructor_stores_the_vtable_and_the_default_matrix() {
        Diff::new(entry!(0x00c8_ffd0, blend::fn_00c8ffd0(Ptr) -> Ptr))
            .hk()
            .inputs(&[Input::Word])
            .setup(|e, _| {
                default_matrix(e);
                e.map(COUNT_CLASS, 4);
                e.set_global(COUNT_CLASS, 10u32);
                e.register(BASE_CONSTRUCT, nothing);
                vec![e.mem.alloc(0x60)]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn scalar_deleting_destructor_deletes_only_on_bit_0() {
        Diff::new(entry!(
            0x00c9_0000,
            blend::bhk_blend_collision_object_add_rotation_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ))
        .hk()
        .inputs(&[Input::Word, Input::Of(&[0, 1])])
        .setup(|e, c| {
            e.register(BLEND_DESTRUCTOR, nothing);
            e.register(SIZED_DELETE, nothing);
            vec![e.mem.alloc(0x60), c.word(1)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn update_world_data_multiplies_the_matrices_into_the_node() {
        Diff::new(entry!(
            0x00c9_0030,
            blend::bhk_blend_collision_object_add_rotation_update_world_data(Ptr, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            e.register(BLEND_UPDATE_WORLD_DATA, nothing);
            e.register(REFRESH_WORLD_DATA, nothing);
            let this = e.mem.alloc(0x60);
            let node = e.mem.alloc(0x100);
            let parent = e.mem.alloc(0x100);
            e.mem.set_u32(this + 8, node);
            e.mem.set_u32(node + 0x18, parent);
            if c.word(0) != 0 {
                let hk = e.mem.alloc(0x40);
                e.mem.set_u32(this + 0x10, hk);
            }
            e.register_double(MATRIX_MULTIPLY, |e, a| {
                for index in 0..9u32 {
                    e.mem.set_u32(a[1] + 4 * index, a[0] ^ a[2] ^ index);
                }
                answer(a[1])
            });
            vec![this, 0x42]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copy_from_moves_the_world_object_reference() {
        // The reference count the held object starts with: still one after the copy, or dropped
        // to zero (the second run takes a reference on a count of 0 and releases it).
        Diff::new(entry!(
            0x00c9_0090,
            blend::bhk_blend_collision_object_add_rotation_copy_from(Ptr, Ptr)
        ))
        .hk()
        .inputs(&[Input::Of(&[1, 0])])
        .setup(|e, c| {
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                answer(value)
            });
            e.register(INTERLOCKED_DECREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                answer(value)
            });
            e.register(SET_WORLD_OBJECT, nothing);
            e.register(0x0900_008c, nothing);
            e.register(0x0900_0004, nothing);
            let held = object(e, 0x40, &[(4, 0x0900_0004)], &[]);
            e.mem.set_u32(held + 4, c.word(0));
            let this = object(e, 0x60, &[(0x8c, 0x0900_008c)], &[]);
            let other = e.mem.alloc(0x100);
            e.mem.set_u32(other + 0x10, held);
            e.mem.set_u32(other + 0x1c, 0x7f80_0001);
            e.mem.set_f32(other + 0x18, 0.25);
            e.mem.set_u32(other + 0x24, 0x99);
            e.mem.set_u32(other + 8, 0x4444);
            vec![this, other]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn create_clone_builds_the_object_and_copies_the_matrix() {
        // The heap's answer: a block, or 0 (the constructor and copy still run).
        Diff::new(entry!(
            0x00c9_0160,
            blend::bhk_blend_collision_object_add_rotation_create_clone(Ptr, u32) -> u32
        ))
        .hk()
        .inputs(&[Input::Of(&[1, 0])])
        .expect_stops(|c| c.word(0) == 0)
        .setup(|e, c| {
            default_matrix(e);
            e.map(COUNT_CLASS, 4);
            e.set_global(COUNT_CLASS, 10u32);
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x55);
            let block = if c.word(0) != 0 { e.mem.alloc(0x60) } else { 0 };
            e.register_double(HEAP_ALLOCATE, move |_, _| answer(block));
            e.register(BASE_CONSTRUCT, nothing);
            e.register(COLLISION_COPY, nothing);
            let this = e.mem.alloc(0x60);
            for index in 0..9u32 {
                e.mem.set_u32(this + 0x2c + 4 * index, 0x500 + index);
            }
            vec![this, 0x7700]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn add_viewer_strings_appends_the_class_name_and_the_matrix_text() {
        // (capacity, size): room left, then a full array.
        Diff::new(entry!(
            0x00c9_0240,
            blend::bhk_blend_collision_object_add_rotation_add_viewer_strings(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c6_6060])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            e.map(CLASS_NAME_POINTER, 4);
            e.set_global(CLASS_NAME_POINTER, 0x5151_0001u32);
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x66);
            e.map(RTTI_CLASS, 4);
            e.set_global(RTTI_CLASS, 0x5151_0002u32);
            e.register(0x00c6_6060, nothing);
            e.register(0x00a7_d550, |_, _| answer(0x7777_0011));
            e.register(0x00a7_d370, |_, _| answer(0x7777_0012));
            e.register(0x00a7_d5e0, |_, _| answer(0x7777_0013));
            e.register(0x0040_6d00, nothing);
            e.register(NI_GET_VIEWER_STRING, |_, _| answer(0x7777_0001));
            e.register(MATRIX_GET_VIEWER_STRING, |_, _| answer(0x7777_0002));
            e.register(STRINGS_GROW, nothing);
            e.register_double(STRINGS_SET_AT, |e, a| {
                let size = e.mem.u16(a[0] + 0xa);
                e.mem.set_u16(a[0] + 0xa, size + 1);
                Ret::default()
            });
            let this = e.mem.alloc(0x60);
            let strings = e.mem.alloc(0x10);
            if c.word(0) == 0 {
                e.mem.set_u16(strings + 8, 4);
                e.mem.set_u16(strings + 0xa, 2);
            } else {
                e.mem.set_u16(strings + 8, 3);
                e.mem.set_u16(strings + 0xa, 3);
            }
            e.mem.set_u16(strings + 0xe, 5);
            vec![this, strings]
        })
        .run()
        .assert_same();
    }
}

mod blend_controller_area {
    use super::*;
    use engine_typed::havok::blend_controller;

    type Ctl = Ptr<blend_controller::BhkBlendController>;
    type Array = Ptr<blend_controller::NiTLargeArray>;

    const SCOPE_WORD: u32 = 0x2b4;
    const MINUS_ONE: u32 = 0x0101_2054;
    const ZERO_DIVISOR: u32 = 0x0101_7a40;
    const FLOAT_MAX: u32 = 0x0102_31b0;
    const NEGATIVE_FLOAT_MAX: u32 = 0x0102_41b0;
    const KEY_EQUAL: u32 = 0x00c9_a620;
    const KEY_NOT_EQUAL: u32 = 0x00c9_a660;
    const LERP: u32 = 0x00a4_2050;
    const HEAP_ALLOCATE: u32 = 0x00aa_1070;
    const HEAP_FREE: u32 = 0x00aa_10f0;
    const OPERATOR_NEW: u32 = 0x00aa_13e0;
    const SIZED_DELETE: u32 = 0x00aa_1460;
    const TIME_CONTROLLER_CONSTRUCT: u32 = 0x00a6_d220;
    const TIME_CONTROLLER_DESTRUCT: u32 = 0x00a6_d290;
    const TIME_CONTROLLER_IS_EQUAL: u32 = 0x00a6_cc80;
    const TIME_CONTROLLER_COPY_MEMBERS: u32 = 0x00a6_cfe0;
    const TIME_CONTROLLER_LOAD_BINARY: u32 = 0x00a6_d5e0;
    const TIME_CONTROLLER_SAVE_BINARY: u32 = 0x00a6_d730;
    const TIME_CONTROLLER_GET_VIEWER_STRINGS: u32 = 0x00a6_d830;
    const GET_CONTROLLER: u32 = 0x00a5_c570;
    const REMOVE_CONTROLLER: u32 = 0x00a5_c480;
    const IS_KIND_OF: u32 = 0x0065_3290;
    const BLEND_CONTROLLER_RTTI: u32 = 0x0126_81f0;
    const BLEND_COLLISION_OBJECT_RTTI: u32 = 0x0126_7e64;
    const FORCE_CONTROLLER_RTTI: u32 = 0x0126_83f4;
    const PHYSICS_OBJECT_RTTI: u32 = 0x0120_43f8;
    const NODE_RTTI: u32 = 0x011f_4428;
    const SET_MOTION_FLAGS: u32 = 0x0062_6cb0;
    const READ_OBJECT_FLAGS: u32 = 0x0043_b4f0;
    const POINT_SCALE: u32 = 0x0045_bb20;
    const VECTOR_FROM_POINT: u32 = 0x004a_3e00;
    const APPLY_FORCE_VECTOR: u32 = 0x00cb_94a0;
    const HIT_GAINS: u32 = 0x011b_0f90;
    const HIT_GAINS_ALTERNATE: u32 = 0x011b_1090;
    const GET_UP_GAINS: u32 = 0x011b_1190;
    const GET_UP_TARGETS: u32 = 0x011b_06d8;
    const KNOCK_DOWN_GAINS: u32 = 0x011b_1210;
    const HIT_KEY_TIME_A: u32 = 0x0103_0ff4;
    const HIT_KEY_TIME_B: u32 = 0x0101_6248;
    const START_TIME: u32 = 0x0101_5f5c;
    const PASS_OUT_FORCE_SCALE: u32 = 0x011b_0f88;
    const PASS_OUT_FORCE_UP: u32 = 0x011b_0f8c;
    const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x0040_1050;

    type Key = [f32; 3];
    const EMPTY: Key = [-1.0, 0.0, 0.0];

    fn constants(e: &mut Engine) {
        for address in [MINUS_ONE, ZERO_DIVISOR, FLOAT_MAX, NEGATIVE_FLOAT_MAX] {
            e.map(address, 8);
        }
        e.set_global(MINUS_ONE, -1.0f32);
        e.set_global(ZERO_DIVISOR, 100.0f64);
        e.set_global(FLOAT_MAX, f64::from(f32::MAX));
        e.set_global(NEGATIVE_FLOAT_MAX, -f64::from(f32::MAX));
    }

    fn key_doubles(e: &mut Engine) {
        fn equal(e: &Engine, a: &[u32]) -> bool {
            (0..3).all(|lane| e.mem.f32(a[0] + 4 * lane) == e.mem.f32(a[1] + 4 * lane))
        }
        e.register(KEY_EQUAL, |e, a| equal(e, a).into_ret());
        e.register(KEY_NOT_EQUAL, |e, a| (!equal(e, a)).into_ret());
    }

    fn heap_doubles(e: &mut Engine) {
        e.register(HEAP_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(HEAP_FREE, |e, a| {
            e.mem.free(a[0]);
            Ret::default()
        });
    }

    fn put_key(e: &mut Engine, address: u32, key: Key) {
        for (lane, value) in key.into_iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, value);
        }
    }

    /// Fills the array at `array`: `keys` from index 0 in a block of `capacity` keys (the rest
    /// empty), size `keys.len()`, used count the number of non-empty keys, grow-by 1.
    fn fill_array(e: &mut Engine, array: u32, keys: &[Key], capacity: u32) {
        let base = if capacity == 0 {
            0
        } else {
            e.mem.alloc(capacity * 12)
        };
        for index in 0..capacity {
            put_key(e, base + 12 * index, EMPTY);
        }
        for (index, key) in keys.iter().enumerate() {
            put_key(e, base + 12 * index as u32, *key);
        }
        e.mem.set_u32(array + 4, base);
        e.mem.set_u32(array + 8, capacity);
        e.mem.set_u32(array + 0xc, keys.len() as u32);
        let used = keys.iter().filter(|key| **key != EMPTY).count() as u32;
        e.mem.set_u32(array + 0x10, used);
        e.mem.set_u32(array + 0x14, 1);
    }

    fn make_array(e: &mut Engine, keys: &[Key], capacity: u32) -> u32 {
        let array = e.mem.alloc(0x18);
        fill_array(e, array, keys, capacity);
        array
    }

    /// A controller whose embedded key array holds `keys` with room for `capacity` keys.
    fn make_controller(e: &mut Engine, keys: &[Key], capacity: u32) -> u32 {
        let controller = e.mem.alloc(0x5c);
        fill_array(e, controller + 0x38, keys, capacity);
        controller
    }

    fn put_floats(e: &mut Engine, address: u32, values: &[f32]) {
        e.map(address, 4 * values.len() as u32);
        for (index, value) in values.iter().enumerate() {
            e.mem.set_f32(address + 4 * index as u32, *value);
        }
    }

    #[test]
    fn key_array_remove_all_resets_every_key_and_the_counts() {
        Diff::new(entry!(
            0x00c9_a6e0,
            blend_controller::blend_key_array_remove_all(Array)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            constants(e);
            let keys: &[Key] = if c.word(0) == 0 {
                &[[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]
            } else {
                &[]
            };
            vec![make_array(e, keys, 4)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn key_array_set_at_counts_the_slots_that_change_between_empty_and_used() {
        Diff::new(entry!(
            0x00c9_a730,
            blend_controller::blend_key_array_set_at(Array, u32, Ptr)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 5])])
        .setup(|e, c| {
            constants(e);
            key_doubles(e);
            let array = make_array(e, &[[1.0, 1.0, 1.0]], 8);
            let value = e.mem.alloc(12);
            let key = if c.word(0) == 3 {
                EMPTY
            } else {
                [2.0, 2.0, 2.0]
            };
            put_key(e, value, key);
            vec![array, c.word(0), value]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn clear_keys_empties_the_array_and_resets_the_gains_and_priority() {
        Diff::new(entry!(
            0x00c9_a820,
            blend_controller::bhk_blend_controller_clear_keys(Ctl)
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, _| {
            constants(e);
            let controller = make_controller(e, &[[1.0, 2.0, 3.0]], 2);
            e.mem.set_f32(controller + 0x50, 0.5);
            e.mem.set_f32(controller + 0x54, 0.25);
            e.mem.set_u32(controller + 0x58, 2);
            vec![controller]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn is_equal_needs_the_base_the_count_and_every_float() {
        Diff::new(entry!(
            0x00c9_a840,
            blend_controller::bhk_blend_controller_is_equal(Ctl, Ctl) -> bool
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let base = c.word(0) != 1;
            e.register_double(TIME_CONTROLLER_IS_EQUAL, move |_, _| base.into_ret());
            let keys = [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]];
            let first = make_controller(e, &keys, 2);
            let second = make_controller(e, &keys, 2);
            match c.word(0) {
                2 => {
                    let base = e.mem.u32(second + 0x3c);
                    e.mem.set_f32(base + 20, 7.0);
                }
                3 => e.mem.set_u32(second + 0x48, 1),
                _ => {}
            }
            vec![first, second]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn key_lookup_interpolates_between_the_keys_around_the_time() {
        Diff::new(entry!(
            0x00c9_a8c0,
            blend_controller::fn_00c9a8c0(Ctl, f32, Ptr, Ptr) -> bool
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            e.register(LERP, |_, a| {
                let (t, from, to) = (
                    f32::from_bits(a[0]),
                    f32::from_bits(a[1]),
                    f32::from_bits(a[2]),
                );
                ((1.0 - t) * from + t * to).into_ret()
            });
            let six = || {
                let keys: Vec<Key> = (0..6)
                    .map(|index| [index as f32, 10.0 * index as f32, 100.0 * index as f32])
                    .collect();
                keys
            };
            let controller = match c.word(0) {
                0 => make_controller(e, &[], 0),
                1 => make_controller(e, &[[5.0, 7.0, 8.0]], 1),
                5 => make_controller(e, &[[1.0, 5.0, 6.0], [1.0, 7.0, 8.0]], 2),
                _ => {
                    let keys = six();
                    make_controller(e, &keys, 6)
                }
            };
            if c.word(0) == 3 {
                e.mem.set_u32(controller + 0x34, 4);
            }
            let time = match c.word(0) {
                2 => 2.5f32,
                3 => 0.5,
                4 => 9.0,
                _ => 1.0,
            };
            let out = e.mem.alloc(8);
            vec![controller, time.to_bits(), out, out + 4]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn key_time_refresh_takes_the_first_and_last_key_times() {
        Diff::new(entry!(0x00c9_ab10, blend_controller::fn_00c9ab10(Ctl)))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
            .setup(|e, c| {
                constants(e);
                let controller = match c.word(0) {
                    0 => make_controller(e, &[], 0),
                    _ => make_controller(e, &[[2.0, 0.0, 0.0], [7.0, 0.0, 0.0]], 2),
                };
                let (low, high) = match c.word(0) {
                    0 => (5.0f32, 6.0f32),
                    1 => (10.0, 20.0),
                    2 => (1.0, 3.0),
                    3 => (f32::MAX, -f32::MAX),
                    _ => (f32::NAN, 3.0),
                };
                e.mem.set_f32(controller + 0x14, low);
                e.mem.set_f32(controller + 0x18, high);
                vec![controller]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn restore_original_gains_needs_the_flag_and_a_saved_gain() {
        Diff::new(entry!(
            0x00c9_abc0,
            blend_controller::bhk_blend_controller_restore_original_gains(Ctl, Ptr)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            constants(e);
            let controller = make_controller(e, &[], 0);
            e.mem.set_u8(controller + 9, u8::from(c.word(0) != 0));
            let gain = match c.word(0) {
                2 => -1.0f32,
                3 => f32::NAN,
                _ => 0.5,
            };
            e.mem.set_f32(controller + 0x50, gain);
            e.mem.set_f32(controller + 0x54, 0.75);
            let collision = e.mem.alloc(0x20);
            e.mem.set_f32(collision + 0x18, 0.125);
            e.mem.set_f32(collision + 0x1c, 0.25);
            vec![controller, collision]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn set_size_grows_shrinks_and_frees() {
        Diff::new(entry!(
            0x00c9_ac00,
            blend_controller::blend_key_array_set_size(Array, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            constants(e);
            heap_doubles(e);
            let keys: &[Key] = if c.word(0) == 4 {
                &[[1.0, 1.0, 1.0], EMPTY, [3.0, 3.0, 3.0]]
            } else {
                &[[1.0, 1.0, 1.0], [2.0, 2.0, 2.0], [3.0, 3.0, 3.0]]
            };
            let array = make_array(e, keys, 3);
            let new_size = match c.word(0) {
                0 => 3,
                1 => 5,
                2 => 1,
                3 => 0,
                _ => 2,
            };
            vec![array, new_size]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn destructor_body_resets_the_vtables_and_frees_the_keys() {
        Diff::new(entry!(0x00c9_ad60, blend_controller::fn_00c9ad60(Ctl)))
            .hk()
            .inputs(&[Input::Word])
            .setup(|e, _| {
                e.register(HEAP_FREE, |_, _| Ret::default());
                e.register(TIME_CONTROLLER_DESTRUCT, nothing);
                let controller = make_controller(e, &[[1.0, 1.0, 1.0]], 1);
                vec![controller]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn get_rtti_returns_the_constant() {
        Diff::new(entry!(
            0x00c9_add0,
            blend_controller::bhk_blend_controller_get_r_t_t_i() -> u32
        ))
        .hk()
        .run()
        .assert_same();
    }

    #[test]
    fn clear_force_controller_removes_a_controller_of_the_force_class() {
        Diff::new(entry!(
            0x00c9_ade0,
            blend_controller::bhk_blend_controller_clear_force_controller(Ctl) -> bool
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let found = if c.word(0) == 2 { 0 } else { 0x7777 };
            e.register_double(GET_CONTROLLER, move |_, a| {
                assert_eq!(a[1], FORCE_CONTROLLER_RTTI);
                found.into_ret()
            });
            e.register(REMOVE_CONTROLLER, nothing);
            let controller = make_controller(e, &[], 0);
            let target = e.mem.alloc(0x40);
            e.mem.set_u32(controller + 0x2c, target);
            e.mem
                .set_u8(controller + 8, if c.word(0) == 0 { 0 } else { 0x80 });
            let scope = e.tls() + SCOPE_WORD;
            e.mem.set_u32(scope, 0x1234);
            vec![controller]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn constructor_sets_the_vtables_and_the_empty_state() {
        Diff::new(entry!(
            0x00c9_aeb0,
            blend_controller::bhk_blend_controller_construct(Ctl) -> Ptr
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, _| {
            constants(e);
            e.register(TIME_CONTROLLER_CONSTRUCT, nothing);
            let controller = e.mem.alloc(0x5c);
            for offset in (0x34..0x5c).step_by(4) {
                e.mem.set_u32(controller + offset, 0xdead_beef);
            }
            vec![controller]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn scalar_deleting_destructor_deletes_only_on_bit_0() {
        Diff::new(entry!(
            0x00c9_af20,
            blend_controller::bhk_blend_controller_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            e.register(HEAP_FREE, |_, _| Ret::default());
            e.register(TIME_CONTROLLER_DESTRUCT, nothing);
            e.register(SIZED_DELETE, nothing);
            let controller = make_controller(e, &[[1.0, 1.0, 1.0]], 1);
            vec![controller, c.word(0)]
        })
        .run()
        .assert_same();
    }

    const WRITER: u32 = 0x7000_0010;
    const READER: u32 = 0x7000_0011;
    const START: u32 = 0x7000_0004;
    const STOP: u32 = 0x7000_0002;
    const COLLISION_SLOT_B0: u32 = 0x7000_0006;
    const BODY_SLOT_E4: u32 = 0x7000_0007;
    const NODE_IS: u32 = 0x7000_0005;
    const NODE_RTTI_GETTER: u32 = 0x7000_0008;
    const BLEND_OBJECT_VTABLE: u32 = 0x7001_0000;
    const NODE_VTABLE: u32 = 0x7001_1000;
    const CONTROLLER_VTABLE: u32 = 0x7001_2000;
    const COLLISION_VTABLE: u32 = 0x7001_3000;
    const PHYSICS_BODY_VTABLE: u32 = 0x7001_4000;
    const PHYSICS_OBJECT: u32 = 0x7200_0000;
    const COLLISION_OBJECT: u32 = 0x7300_0000;

    /// Writes a vtable at `address` whose slots (byte offsets) point at the targets.
    fn put_vtable_at(e: &mut Engine, address: u32, entries: &[(u32, u32)]) {
        let words = entries
            .iter()
            .map(|(offset, _)| offset / 4 + 1)
            .max()
            .unwrap();
        let mut table = vec![0u32; words as usize];
        for (offset, target) in entries {
            table[(*offset / 4) as usize] = *target;
        }
        e.put_vtable(address, &table);
    }

    /// A stream whose output object (`+0x250`) writes through a double that appends the bytes
    /// it is given to a log (`output + 0x10` = the log, `+0x14` = bytes so far).
    fn writer_stream(e: &mut Engine, little_endian: bool) -> u32 {
        let stream = e.mem.alloc(0x300);
        let output = e.mem.alloc(0x20);
        let log = e.mem.alloc(0x100);
        e.mem.set_u32(stream + 0x250, output);
        e.mem.set_u8(stream + 0x1e4, u8::from(little_endian));
        e.mem.set_u32(output + 0xc, WRITER);
        e.mem.set_u32(output + 0x10, log);
        e.register(WRITER, |e, a| {
            let used = e.mem.u32(a[0] + 0x14);
            let log = e.mem.u32(a[0] + 0x10);
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(log + used, &bytes);
            e.mem.set_u32(a[0] + 0x14, used + a[2]);
            a[2].into_ret()
        });
        stream
    }

    /// A stream whose input object (`+0x24c`) reads from `words` through a double.
    fn reader_stream(e: &mut Engine, words: &[u32], little_endian: bool) -> u32 {
        let stream = e.mem.alloc(0x300);
        let input = e.mem.alloc(0x20);
        let source = e.mem.alloc(0x100);
        for (index, word) in words.iter().enumerate() {
            e.mem.set_u32(source + 4 * index as u32, *word);
        }
        e.mem.set_u32(stream + 0x24c, input);
        e.mem.set_u8(stream + 0x1e5, u8::from(little_endian));
        e.mem.set_u32(input + 8, READER);
        e.mem.set_u32(input + 0x10, source);
        e.register(READER, |e, a| {
            let used = e.mem.u32(a[0] + 0x14);
            let source = e.mem.u32(a[0] + 0x10);
            let bytes = e.mem.bytes(source + used, a[2]);
            e.mem.write(a[1], &bytes);
            e.mem.set_u32(a[0] + 0x14, used + a[2]);
            a[2].into_ret()
        });
        stream
    }

    #[test]
    fn save_binary_writes_the_count_then_each_key() {
        Diff::new(entry!(
            0x00c9_af40,
            blend_controller::bhk_blend_controller_save_binary(Ctl, Ptr)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            e.register(TIME_CONTROLLER_SAVE_BINARY, nothing);
            let controller = make_controller(e, &[[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]], 2);
            let stream = writer_stream(e, c.word(0) != 0);
            vec![controller, stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn stream_factory_constructs_in_a_new_block() {
        Diff::new(entry!(
            0x00c9_b020,
            blend_controller::fn_00c9b020() -> Ptr
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            constants(e);
            e.register(TIME_CONTROLLER_CONSTRUCT, nothing);
            let block = if c.word(0) != 0 { e.mem.alloc(0x5c) } else { 0 };
            e.register_double(OPERATOR_NEW, move |_, _| answer(block));
            vec![]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn add_key_grows_the_array_and_resets_the_lookup_index() {
        Diff::new(entry!(0x00c9_b1a0, blend_controller::fn_00c9b1a0(Ctl, Ptr)))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                constants(e);
                key_doubles(e);
                heap_doubles(e);
                let controller = match c.word(0) {
                    0 => make_controller(e, &[], 0),
                    1 => make_controller(e, &[[1.0, 2.0, 3.0]], 2),
                    _ => make_controller(e, &[[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]], 2),
                };
                e.mem.set_u32(controller + 0x34, 7);
                let scope = e.tls() + SCOPE_WORD;
                e.mem.set_u32(scope, 0x55);
                let key = e.mem.alloc(12);
                put_key(e, key, [7.0, 8.0, 9.0]);
                vec![controller, key]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn copy_members_appends_every_key_to_the_clone() {
        Diff::new(entry!(
            0x00c9_b970,
            blend_controller::fn_00c9b970(Ctl, Ctl, Ptr)
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, _| {
            constants(e);
            key_doubles(e);
            heap_doubles(e);
            e.register(TIME_CONTROLLER_COPY_MEMBERS, nothing);
            let source = make_controller(e, &[[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]], 2);
            e.mem.set_u32(source + 0x34, 1);
            let clone = make_controller(e, &[], 0);
            let process = e.mem.alloc(4);
            let scope = e.tls() + SCOPE_WORD;
            e.mem.set_u32(scope, 0x66);
            vec![source, clone, process]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn load_binary_reads_the_count_and_appends_each_key() {
        Diff::new(entry!(
            0x00c9_ba40,
            blend_controller::bhk_blend_controller_load_binary(Ctl, Ptr)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            constants(e);
            key_doubles(e);
            heap_doubles(e);
            e.register(TIME_CONTROLLER_LOAD_BINARY, nothing);
            let words = [
                2u32,
                1.0f32.to_bits(),
                2.0f32.to_bits(),
                3.0f32.to_bits(),
                4.0f32.to_bits(),
                5.0f32.to_bits(),
                6.0f32.to_bits(),
            ];
            let controller = make_controller(e, &[], 0);
            let stream = reader_stream(e, &words, c.word(0) != 0);
            let scope = e.tls() + SCOPE_WORD;
            e.mem.set_u32(scope, 0x77);
            vec![controller, stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn viewer_strings_list_the_class_the_count_and_each_key() {
        Diff::new(entry!(
            0x00c9_bbb0,
            blend_controller::bhk_blend_controller_get_viewer_strings(Ctl, Ptr)
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, _| {
            e.register(TIME_CONTROLLER_GET_VIEWER_STRINGS, nothing);
            e.map(BLEND_CONTROLLER_RTTI, 4);
            e.mem.set_u32(BLEND_CONTROLLER_RTTI, 0x4444);
            e.register(0x00a7_d330, |_, _| answer(0x1111));
            e.register(0x00a7_d510, |_, _| answer(0x2222));
            e.register(0x0096_ad30, nothing);
            e.register(0x0096_ae90, |e, a| {
                let base = e.mem.u32(a[0] + 4);
                let value = e.mem.u32(a[2]);
                e.mem.set_u32(base + a[1] * 4, value);
                e.mem.set_u16(a[0] + 0xa, (a[1] + 1) as u16);
                e.mem.set_u16(a[0] + 0xc, (a[1] + 1) as u16);
                Ret::default()
            });
            e.register(0x0040_6d00, |e, a| {
                e.mem.set_cstr(a[0], b"Key");
                Ret::default()
            });
            e.register(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(0x00ec_65a6, |e, a| {
                let text = e.mem.cstr(a[2]);
                e.mem.set_cstr(a[0], &text);
                Ret::default()
            });
            let controller = make_controller(e, &[[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]], 2);
            let strings = e.mem.alloc(0x10);
            let base = e.mem.alloc(0x40);
            e.mem.set_u32(strings + 4, base);
            e.mem.set_u16(strings + 8, 16);
            e.mem.set_u16(strings + 0xe, 4);
            vec![controller, strings]
        })
        .run()
        .assert_same();
    }

    struct Scene {
        object: u32,
        controller: u32,
    }

    /// An object with a collision object (a blend collision object with a world object and a
    /// rigid body of class `class`) and a blend controller on a vtable that records its start
    /// and stop.
    fn blend_scene(e: &mut Engine, class: u32) -> Scene {
        put_vtable_at(e, BLEND_OBJECT_VTABLE, &[(0xc, 0x7000_0003)]);
        put_vtable_at(e, CONTROLLER_VTABLE, &[(0x8c, START), (0x90, STOP)]);
        put_vtable_at(e, COLLISION_VTABLE, &[(0xb0, COLLISION_SLOT_B0)]);
        e.register(0x7000_0003, nothing);
        e.register(START, nothing);
        e.register(STOP, nothing);
        e.register(COLLISION_SLOT_B0, nothing);
        let object = e.mem.alloc(0x40);
        let collision = e.mem.alloc(0x40);
        let world = e.mem.alloc(0x20);
        let body = e.mem.alloc(0x100);
        e.mem.set_u32(object, BLEND_OBJECT_VTABLE);
        e.mem.set_u32(object + 0x1c, collision);
        e.mem.set_u32(collision, COLLISION_VTABLE);
        e.mem.set_u32(collision + 0x10, world);
        e.mem.set_u32(world + 8, body);
        e.mem.set_u32(body + 0x2c, class << 8);
        e.mem.set_f32(collision + 0x18, 0.5);
        e.mem.set_f32(collision + 0x1c, 0.25);
        let controller = make_controller(e, &[], 0);
        e.mem.set_u32(controller, CONTROLLER_VTABLE);
        let found = controller;
        e.register_double(GET_CONTROLLER, move |_, a| {
            (if a[1] == BLEND_CONTROLLER_RTTI {
                found
            } else {
                0
            })
            .into_ret()
        });
        e.register(IS_KIND_OF, |_, a| {
            (if a[1] == BLEND_COLLISION_OBJECT_RTTI {
                a[0]
            } else {
                0
            })
            .into_ret()
        });
        Scene { object, controller }
    }

    #[test]
    fn do_hit_replaces_the_keys_by_three_and_starts_the_controller() {
        Diff::new(entry!(
            0x00c9_b250,
            blend_controller::bhk_blend_controller_do_hit(Ptr, f32, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            constants(e);
            key_doubles(e);
            heap_doubles(e);
            e.register(VECTOR_CONSTRUCTOR_ITERATOR, nothing);
            let scene = blend_scene(e, 3);
            let mut table = vec![0.0f32; 8];
            table[6] = 0.8;
            table[7] = 0.9;
            put_floats(e, HIT_GAINS, &table);
            table[6] = 0.6;
            table[7] = 0.1;
            put_floats(e, HIT_GAINS_ALTERNATE, &table);
            put_floats(e, HIT_KEY_TIME_A, &[0.125]);
            put_floats(e, HIT_KEY_TIME_B, &[0.5]);
            put_floats(e, START_TIME, &[0.0625]);
            vec![scene.object, 0.0f32.to_bits(), c.word(0)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn get_up_keys_two_gains_and_starts_the_controller() {
        Diff::new(entry!(0x00c9_b470, blend_controller::fn_00c9b470(Ptr, f32)))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                constants(e);
                key_doubles(e);
                heap_doubles(e);
                e.register(VECTOR_CONSTRUCTOR_ITERATOR, nothing);
                let scene = blend_scene(e, 3);
                e.register(SET_MOTION_FLAGS, nothing);
                let mut gains = vec![0.0f32; 8];
                gains[3] = if c.word(0) == 0 { 0.75 } else { -0.5 };
                put_floats(e, GET_UP_GAINS, &gains);
                let mut targets = vec![0.0f32; 8];
                targets[6] = 0.2;
                targets[7] = 0.4;
                put_floats(e, GET_UP_TARGETS, &targets);
                put_floats(e, START_TIME, &[0.0625]);
                e.mem.set_u16(scene.controller + 8, 0xffff);
                vec![scene.object, 2.0f32.to_bits()]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn knock_down_keys_two_gains_and_pushes_the_object() {
        Diff::new(entry!(
            0x00c9_b670,
            blend_controller::bhk_blend_controller_do_knock_down(Ptr, Ptr, u32, f32, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            constants(e);
            key_doubles(e);
            heap_doubles(e);
            e.register(VECTOR_CONSTRUCTOR_ITERATOR, nothing);
            let scene = blend_scene(e, 3);
            e.register(POINT_SCALE, |_, a| a[1].into_ret());
            e.register(VECTOR_FROM_POINT, |_, a| a[0].into_ret());
            e.register(APPLY_FORCE_VECTOR, nothing);
            let mut gains = vec![0.0f32; 8];
            gains[3] = 0.9;
            put_floats(e, KNOCK_DOWN_GAINS, &gains);
            put_floats(e, START_TIME, &[0.0625]);
            put_floats(e, PASS_OUT_FORCE_SCALE, &[2.0]);
            put_floats(e, PASS_OUT_FORCE_UP, &[3.0]);
            e.mem.set_u16(scene.controller + 8, 0);
            let position = e.mem.alloc(12);
            vec![scene.object, position, 0x1234, 3.0f32.to_bits(), c.word(0)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn node_get_up_refreshes_the_body_under_the_first_grandchild() {
        Diff::new(entry!(0x00c9_bdf0, blend_controller::fn_00c9bdf0(Ptr, f32)))
            .hk()
            .goes_by_address(&[0x004a_e750, 0x0044_ddc0])
            .inputs(&[Input::Word])
            .setup(|e, _| {
                e.register(READ_OBJECT_FLAGS, |e, a| {
                    e.mem.set_u32(a[1], 5);
                    a[1].into_ret()
                });
                e.register(SET_MOTION_FLAGS, nothing);
                e.register(NODE_RTTI_GETTER, |_, _| NODE_RTTI.into_ret());
                e.register(NODE_IS, |_, a| a[0].into_ret());
                e.register(BODY_SLOT_E4, nothing);
                e.register(IS_KIND_OF, |_, a| {
                    (if a[1] == PHYSICS_OBJECT_RTTI {
                        PHYSICS_OBJECT
                    } else {
                        0
                    })
                    .into_ret()
                });
                put_vtable_at(e, NODE_VTABLE, &[(0x8, NODE_RTTI_GETTER), (0xc, NODE_IS)]);
                put_vtable_at(e, PHYSICS_BODY_VTABLE, &[(0xe4, BODY_SLOT_E4)]);
                e.map(PHYSICS_OBJECT, 0x20);
                let body = e.mem.alloc(0x40);
                e.mem.set_u32(body, PHYSICS_BODY_VTABLE);
                e.mem.set_u32(PHYSICS_OBJECT + 0x10, body);
                let node = |e: &mut Engine| {
                    let node = e.mem.alloc(0xb0);
                    e.mem.set_u32(node, NODE_VTABLE);
                    node
                };
                let (parent, child, grandchild) = (node(e), node(e), node(e));
                for (owner, member) in [(parent, child), (child, grandchild)] {
                    let children = e.mem.alloc(4);
                    e.mem.set_u32(children, member);
                    e.mem.set_u32(owner + 0xa0, children);
                    e.mem.set_u16(owner + 0xa6, 1);
                }
                e.mem.set_u32(grandchild + 0x1c, COLLISION_OBJECT);
                e.mem.set_u16(grandchild + 0xa6, 0);
                vec![parent, 1.0f32.to_bits()]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn create_clone_constructs_and_copies() {
        Diff::new(entry!(
            0x00c9_bef0,
            blend_controller::bhk_blend_controller_create_clone(Ctl, Ptr) -> Ptr
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .expect_stops(|c| c.word(0) == 0)
        .setup(|e, c| {
            constants(e);
            key_doubles(e);
            heap_doubles(e);
            e.register(TIME_CONTROLLER_CONSTRUCT, nothing);
            e.register(TIME_CONTROLLER_COPY_MEMBERS, nothing);
            let block = if c.word(0) != 0 { e.mem.alloc(0x5c) } else { 0 };
            e.register_double(OPERATOR_NEW, move |_, _| answer(block));
            let source = make_controller(e, &[[1.0, 2.0, 3.0]], 1);
            let process = e.mem.alloc(4);
            vec![source, process]
        })
        .run()
        .assert_same();
    }

    mod box_shape_area {
        use super::*;
        use engine_typed::havok::box_shape;

        const SCOPE_WORD: u32 = 0x2b4;
        const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
        const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
        const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
        const KILL: u32 = 0x00c8_76a0;
        const CLONE_LOCK: u32 = 0x00c8_76f0;
        const CLONE_UNLOCK: u32 = 0x00c8_7700;
        const CONVEX_SPHERE_REP_DESTRUCT: u32 = 0x00ca_0540;
        const CONVEX_SPHERE_REP_STRINGS: u32 = 0x00ca_05b0;
        const SHAPE_COPY_CINFO: u32 = 0x00c8_4e20;
        const SHAPE_LOAD_BINARY: u32 = 0x00c8_4d00;
        const SHAPE_SAVE_BINARY: u32 = 0x00c8_4d50;
        const CONVEX_CLASS_TEXT: u32 = 0x0126_8254;
        const CONVEX_RADIUS_SCALE: u32 = 0x011b_15c0;
        const SHAPE_COPY_MEMBERS: u32 = 0x00c8_4df0;
        const HK_BOX_SHAPE_CONSTRUCT: u32 = 0x00c9_ddb0;
        const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
        const COPY_VECTOR: u32 = 0x004b_4db0;
        const VECTOR_TO_FLOATS: u32 = 0x0045_8620;
        const POINT_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
        const CREATE_BOX: u32 = 0x00c5_5920;
        const INTERN_STRING: u32 = 0x00a5_b690;
        const AT_EXIT: u32 = 0x00ec_658f;
        const SET_NAME: u32 = 0x00a5_b950;
        const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
        const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
        const STRINGS_GROW: u32 = 0x0096_ad30;
        const STRINGS_SET_AT: u32 = 0x0096_ae90;
        const CLASS_NAME_POINTER: u32 = 0x0126_8264;
        const DEFAULT_VECTOR: u32 = 0x0126_7e30;
        const DEFAULT_RADIUS: u32 = 0x010c_72bc;
        const NAME_HANDLE: u32 = 0x0126_826c;
        const NAME_GUARD: u32 = 0x0126_8270;
        const COUNT_CLASS: u32 = 0x0126_825c;
        const BASE_VTABLES: [(u32, u32); 3] = [
            (0x0103_0bf4, 0x0126_80f8),
            (0x0103_0b0c, 0x0126_8274),
            (0x0103_0a24, 0x0126_8250),
        ];
        const SLOT_B4: u32 = 0x0900_00b4;
        const SLOT_C4: u32 = 0x0900_00c4;
        const SLOT_8C: u32 = 0x0900_008c;
        const SLOT_BC: u32 = 0x0900_00bc;
        const SLOT_4: u32 = 0x0900_0004;

        fn map_counters(e: &mut Engine) {
            e.map(COUNT_CLASS, 4);
            e.set_global(COUNT_CLASS, 10u32);
            for (_, counter) in BASE_VTABLES {
                e.map(counter, 4);
                e.set_global(counter, 10u32);
            }
        }

        #[test]
        fn destructor_stores_the_vtable_kills_and_destroys_the_base() {
            Diff::new(entry!(
                0x00c9_fd70,
                box_shape::bhk_box_shape_destructor(Ptr)
            ))
            .hk()
            .inputs(&[Input::Word])
            .setup(|e, _| {
                map_counters(e);
                e.register(KILL, nothing);
                e.register(CONVEX_SPHERE_REP_DESTRUCT, nothing);
                vec![e.mem.alloc(0x14)]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn constructor_counts_every_class_and_keeps_the_last_vtable() {
            Diff::new(entry!(0x00c9_fde0, box_shape::fn_00c9fde0(Ptr) -> Ptr))
                .hk()
                .inputs(&[Input::Word])
                .setup(|e, _| {
                    map_counters(e);
                    e.register(REF_OBJECT_CONSTRUCT, nothing);
                    let this = e.mem.alloc(0x14);
                    e.mem.set_u32(this + 0xc, 0x1111);
                    e.mem.set_u32(this + 0x10, 0x2222);
                    vec![this]
                })
                .run()
                .assert_same();
        }

        #[test]
        fn new_builds_the_object_or_answers_zero() {
            Diff::new(entry!(0x00c9_fe30, box_shape::fn_00c9fe30() -> u32))
                .hk()
                .inputs(&[Input::Of(&[0, 1])])
                .setup(|e, c| {
                    map_counters(e);
                    let block = if c.word(0) != 0 { e.mem.alloc(0x14) } else { 0 };
                    e.register_double(HEAP_ALLOCATE, move |_, _| answer(block));
                    e.register(REF_OBJECT_CONSTRUCT, nothing);
                    vec![]
                })
                .run()
                .assert_same();
        }

        #[test]
        fn copy_members_scales_the_cinfo_vector_and_runs_the_shape_copy() {
            Diff::new(entry!(
                0x00c9_fea0,
                box_shape::bhk_box_shape_copy_members(Ptr, u32, Ptr)
            ))
            .hk()
            .inputs(&[Input::Of(&[0x4020_0000, 0xc040_0000])])
            .setup(|e, c| {
                let cinfo = e.mem.alloc(0x30);
                e.register_double(SLOT_B4, move |_, _| answer(cinfo));
                for lane in 0..4u32 {
                    e.mem.set_f32(cinfo + 0x10 + 4 * lane, 1.0 + lane as f32);
                }
                e.register(SHAPE_COPY_MEMBERS, nothing);
                let this = object(e, 0x40, &[(0xb4, SLOT_B4)], &[]);
                let process = e.mem.alloc(0x20);
                e.mem.set_f32(process + 0x10, f32::from_bits(c.word(0)));
                vec![this, 0x5150, process]
            })
            .run()
            .assert_same();
        }

        /// A box whose slot 0xB4 answers `cinfo` (four floats 1.0 to 4.0 at `+0x10`).
        fn cinfo_setup(e: &mut Engine) -> (u32, u32) {
            let cinfo = e.mem.alloc(0x30);
            e.register_double(SLOT_B4, move |_, _| answer(cinfo));
            let this = object(e, 0x40, &[(0xb4, SLOT_B4)], &[]);
            for lane in 0..4u32 {
                e.mem.set_f32(cinfo + 0x10 + 4 * lane, 1.0 + lane as f32);
            }
            (this, cinfo)
        }

        #[test]
        fn load_binary_swaps_the_cinfo_words_unless_the_flag_is_one() {
            Diff::new(entry!(
                0x00c9_ff00,
                box_shape::bhk_box_shape_load_binary(Ptr, Ptr)
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                let (this, cinfo) = cinfo_setup(e);
                for lane in 0..4u32 {
                    e.mem.set_u32(cinfo + 0x10 + 4 * lane, 0x0102_0304 + lane);
                }
                e.register(SHAPE_LOAD_BINARY, nothing);
                let stream = e.mem.alloc(0x200);
                e.mem.set_u8(stream + 0x1e5, c.word(0) as u8);
                vec![this, stream]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn save_binary_swaps_around_the_base_save_and_restores_the_words() {
            Diff::new(entry!(
                0x00c9_ff50,
                box_shape::bhk_box_shape_save_binary(Ptr, Ptr)
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                let (this, cinfo) = cinfo_setup(e);
                for lane in 0..4u32 {
                    e.mem.set_u32(cinfo + 0x10 + 4 * lane, 0x0102_0304 + lane);
                }
                e.register_double(SHAPE_SAVE_BINARY, move |e, _| {
                    let seen = e.mem.u32(cinfo + 0x10);
                    e.mem.set_u32(cinfo + 0x2c, seen);
                    Ret::default()
                });
                let stream = e.mem.alloc(0x200);
                e.mem.set_u8(stream + 0x1e4, c.word(0) as u8);
                vec![this, stream]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn create_clone_copies_members_between_the_clone_lock_calls() {
            Diff::new(entry!(
                0x00c9_ffd0,
                box_shape::bhk_box_shape_create_clone(Ptr, u32) -> u32
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                map_counters(e);
                let word = e.tls() + SCOPE_WORD;
                e.mem.set_u32(word, 0x66);
                let block = if c.word(0) != 0 { e.mem.alloc(0x14) } else { 0 };
                e.register_double(HEAP_ALLOCATE, move |_, _| answer(block));
                for address in [REF_OBJECT_CONSTRUCT, CLONE_LOCK, CLONE_UNLOCK, SLOT_C4] {
                    e.register(address, nothing);
                }
                let this = object(e, 0x40, &[(0xc4, SLOT_C4)], &[]);
                vec![this, 0x7700]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn create_cinfo_builds_an_aligned_block_once() {
            // The Havok shape exists or not; the block's alignment makes the pad vary.
            Diff::new(entry!(
                0x00ca_0090,
                box_shape::bhk_box_shape_create_cinfo(Ptr, Ptr) -> u32
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                let word = e.tls() + SCOPE_WORD;
                e.mem.set_u32(word, 0x66);
                e.map(DEFAULT_RADIUS, 4);
                e.set_global(DEFAULT_RADIUS, 0.1f32.to_bits());
                let block = e.mem.alloc(0x80) + if c.word(0) == 2 { 8 } else { 0 };
                e.register_double(MEMORY_ALLOCATE, move |_, _| answer(block));
                e.register(SHAPE_COPY_CINFO, nothing);
                e.register(COPY_VECTOR, nothing);
                let this = e.mem.alloc(0x14);
                if c.word(0) != 0 {
                    let shape = e.mem.alloc(0x40);
                    e.mem.set_u32(this + 8, shape);
                }
                let created = e.mem.alloc(8);
                vec![this, created]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn init_builds_the_box_inside_the_scope_word() {
            Diff::new(entry!(0x00ca_0190, box_shape::bhk_box_shape_init(Ptr, Ptr)))
                .hk()
                .inputs(&[Input::Word])
                .setup(|e, _| {
                    let word = e.tls() + SCOPE_WORD;
                    e.mem.set_u32(word, 0x55);
                    e.map(DEFAULT_RADIUS, 4);
                    e.set_global(DEFAULT_RADIUS, 0.1f32.to_bits());
                    let allocator = object(e, 0x40, &[(4, SLOT_4)], &[]);
                    let router = e.mem.alloc(0x20);
                    e.mem.set_u32(router + 0x10, allocator);
                    route_memory(e, router);
                    let shape = e.mem.alloc(0x30);
                    e.register_double(SLOT_4, move |e, a| {
                        let scope = e.tls() + SCOPE_WORD;
                        assert_eq!(e.mem.u32(scope), 0x10);
                        assert_eq!(a[1], 0x30);
                        answer(shape)
                    });
                    e.register(HK_BOX_SHAPE_CONSTRUCT, |_, a| answer(a[0]));
                    e.register(SLOT_8C, nothing);
                    e.register(SLOT_BC, nothing);
                    e.register(REMOVE_REFERENCE, nothing);
                    let this = object(e, 0x40, &[(0x8c, SLOT_8C), (0xbc, SLOT_BC)], &[]);
                    let info = e.mem.alloc(0x40);
                    for lane in 0..4u32 {
                        e.mem.set_f32(info + 0x10 + 4 * lane, 0.5 + lane as f32);
                    }
                    vec![this, info]
                })
                .run()
                .assert_same();
        }

        #[test]
        fn build_display_geometry_doubles_the_extents_and_names_the_geometry_once() {
            // The geometry is built or not, and the name is interned or already there.
            Diff::new(entry!(
                0x00ca_02b0,
                box_shape::bhk_box_shape_build_display_geometry(Ptr, Ptr, u32)
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                e.map(NAME_GUARD, 4);
                e.map(NAME_HANDLE, 4);
                e.map(DEFAULT_VECTOR, 16);
                e.set_global(NAME_GUARD, if c.word(0) == 2 { 1u32 } else { 0 });
                e.register_double(VECTOR_TO_FLOATS, |e, a| {
                    for (lane, value) in [1.5f32, 2.5, -3.0].into_iter().enumerate() {
                        e.mem.set_f32(a[0] + 4 * lane as u32, value);
                    }
                    answer(a[0])
                });
                let geometry = if c.word(0) == 0 {
                    0
                } else if c.word(0) == 2 {
                    0x6602
                } else {
                    0x6600
                };
                e.register_double(CREATE_BOX, move |_, a| {
                    assert_eq!(a[1], 0);
                    answer(geometry)
                });
                e.register(INTERN_STRING, |_, _| answer(0x7ee0));
                for address in [AT_EXIT, SET_NAME, 0x0900_00dc] {
                    e.register(address, nothing);
                }
                let this = e.mem.alloc(0x14);
                let shape = e.mem.alloc(0x40);
                e.mem.set_u32(this + 8, shape);
                let node = object(e, 0x40, &[(0xdc, 0x0900_00dc)], &[]);
                vec![this, node, 0]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn get_viewer_strings_appends_the_class_string_and_the_half_extents() {
            // (capacity, size): room left, then a full array.
            Diff::new(entry!(
                0x00ca_0410,
                box_shape::bhk_box_shape_get_viewer_strings(Ptr, Ptr)
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                e.map(CLASS_NAME_POINTER, 4);
                e.set_global(CLASS_NAME_POINTER, 0x5151_0001u32);
                e.map(CONVEX_CLASS_TEXT, 4);
                e.set_global(CONVEX_CLASS_TEXT, 0x5151_0002u32);
                e.map(CONVEX_RADIUS_SCALE, 4);
                e.mem.set_f32(CONVEX_RADIUS_SCALE, 2.0);
                let word = e.tls() + SCOPE_WORD;
                e.mem.set_u32(word, 0x66);
                e.register(CONVEX_SPHERE_REP_STRINGS, nothing);
                e.register(NI_GET_VIEWER_STRING, |_, _| answer(0x7777_0001));
                e.register(VIEWER_STRING_FLOAT, |_, a| answer(a[1]));
                e.register_double(VECTOR_TO_FLOATS, |e, a| {
                    for lane in 0..3u32 {
                        e.mem.set_u32(a[0] + 4 * lane, 0xa0 + lane);
                    }
                    answer(a[0])
                });
                e.register(POINT_GET_VIEWER_STRING, |_, _| answer(0x7777_0002));
                e.register(STRINGS_GROW, nothing);
                e.register_double(STRINGS_SET_AT, |e, a| {
                    let count = e.mem.u16(a[0] + 0xa);
                    e.mem.set_u16(a[0] + 0xa, count + 1);
                    Ret::default()
                });
                let this = e.mem.alloc(0x14);
                let shape = e.mem.alloc(0x20);
                e.mem.set_u32(shape + 0x10, 0x3f80_0000);
                e.mem.set_u32(this + 8, shape);
                let strings = e.mem.alloc(0x10);
                if c.word(0) == 0 {
                    e.mem.set_u16(strings + 8, 4);
                    e.mem.set_u16(strings + 0xa, 2);
                } else {
                    e.mem.set_u16(strings + 8, 3);
                    e.mem.set_u16(strings + 0xa, 3);
                }
                e.mem.set_u16(strings + 0xe, 5);
                vec![this, strings]
            })
            .run()
            .assert_same();
        }
    }

    mod breakable_area {
        use super::*;
        use engine_typed::havok::breakable_constraint as bc;

        const SCOPE_WORD: u32 = 0x2b4;
        const OPERATOR_NEW: u32 = 0x00aa_13e0;
        const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
        const MEMORY_FREE: u32 = 0x00aa_4060;
        const OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
        const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
        const SERIALIZABLE_LOAD_BINARY: u32 = 0x00c8_7650;
        const SERIALIZABLE_COPY_MEMBERS: u32 = 0x00c8_7600;
        const SERIALIZABLE_LINK_OBJECT: u32 = 0x00c8_7670;
        const SERIALIZABLE_DESTRUCT: u32 = 0x00c8_77b0;
        const CONSTRAINT_TYPE_NAME: u32 = 0x00cf_4790;
        const VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
        const VIEWER_STRING_INT: u32 = 0x00a7_d4d0;
        const FORMAT_TEXT: u32 = 0x0040_6d00;
        const STREAM_READ_LINK_IDS: u32 = 0x00a6_4670;
        const CLONE_LOCK: u32 = 0x00c8_76f0;
        const CLONE_UNLOCK: u32 = 0x00c8_7700;
        const MANAGER_CLONE: u32 = 0x00cf_4a30;
        const MANAGER_GET_INFO: u32 = 0x00cf_4840;
        const MANAGER_LOAD_BINARY: u32 = 0x00cf_4af0;
        const MANAGER_SAVE_BINARY: u32 = 0x00cf_4bc0;
        const ADD_REFERENCE: u32 = 0x00c9_0510;
        const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
        const BRIDGE_ATOM_INIT: u32 = 0x00d2_1ce0;
        const STREAM_STEP_LINK_ARRAY: u32 = 0x00a6_3460;
        const STREAM_GET_LINK_OBJECT: u32 = 0x00a6_3430;
        const GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
        const GET_VIEWER_STRING_BOOL: u32 = 0x00a7_d370;
        const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
        const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
        const DEFAULT_THRESHOLD: u32 = 0x0101_7b78;
        const CINFO_VTABLE: u32 = 0x010c_99e0;
        const SERIALIZABLE_COUNT: u32 = 0x0126_8188;
        const CONSTRAINT_COUNT: u32 = 0x0126_85dc;
        const FREE_SLOT: u32 = 0x0900_0011;
        const CHILD_SLOT_24: u32 = 0x7000_0024;
        const CHILD_SLOT_20: u32 = 0x7000_0020;
        const ALLOC_SLOT: u32 = 0x7000_0004;
        const CREATE_CINFO_SLOT: u32 = 0x7000_00b4;
        const INFO_DESTRUCTOR_SLOT: u32 = 0x7000_0030;
        const INFO_STRINGS_SLOT: u32 = 0x7000_0031;
        const ROUTER_OBJECT: u32 = 0x7100_0000;
        const CHILD_OBJECT: u32 = 0x7200_0000;
        const READER: u32 = 0x7000_0011;
        const WRITER: u32 = 0x7000_0010;

        fn put_vtable_at(e: &mut Engine, address: u32, entries: &[(u32, u32)]) {
            let words = entries
                .iter()
                .map(|(offset, _)| offset / 4 + 1)
                .max()
                .unwrap();
            let mut table = vec![0u32; words as usize];
            for (offset, target) in entries {
                table[(*offset / 4) as usize] = *target;
            }
            e.put_vtable(address, &table);
        }

        /// Counters of the serializable base and of the constraint.
        fn counters(e: &mut Engine) {
            for counter in [SERIALIZABLE_COUNT, CONSTRAINT_COUNT] {
                e.map(counter, 4);
                e.set_global(counter, 10u32);
            }
        }

        /// The doubles most tests need: the reference counting, the bridge atom and the memory
        /// router whose allocator (virtual slot 4) hands out zeroed blocks; the threshold constant.
        fn install_common(e: &mut Engine) {
            e.register(ADD_REFERENCE, nothing);
            e.register(REMOVE_REFERENCE, nothing);
            e.register(BRIDGE_ATOM_INIT, nothing);
            put_vtable_at(e, 0x7001_1000, &[(4, ALLOC_SLOT)]);
            e.map(ROUTER_OBJECT, 0x40);
            e.mem.set_u32(ROUTER_OBJECT + 0x10, ROUTER_OBJECT + 0x20);
            e.mem.set_u32(ROUTER_OBJECT + 0x20, 0x7001_1000);
            route_memory(e, ROUTER_OBJECT);
            e.register(ALLOC_SLOT, |e, a| e.mem.alloc(a[1]).into_ret());
            e.map(DEFAULT_THRESHOLD, 4);
            e.set_global(DEFAULT_THRESHOLD, 10.0f32);
        }

        /// An object whose virtual `+0x24` writes two words to the result it is given, and whose
        /// virtual `+0x20` answers 7.
        fn child_at(e: &mut Engine, address: u32) {
            put_vtable_at(
                e,
                0x7001_2000,
                &[(0x20, CHILD_SLOT_20), (0x24, CHILD_SLOT_24)],
            );
            e.map(address, 0x40);
            e.mem.set_u32(address, 0x7001_2000);
            e.register(CHILD_SLOT_24, |e, a| {
                e.mem.set_u32(a[2], 0x1234_5678);
                e.mem.set_u32(a[2] + 4, 0x9abc_def0);
                Ret::default()
            });
            e.register(CHILD_SLOT_20, |_, _| answer(7));
        }

        fn cinfo_with_data(e: &mut Engine, child: u32, threshold: u32, flag: u8) -> (u32, u32) {
            let cinfo = e.mem.alloc(0x14);
            let data = e.mem.alloc(0x28);
            e.mem.set_u32(cinfo + 4, data);
            e.mem.set_u32(data + 0x18, child);
            e.mem.set_u32(data + 0x20, threshold);
            e.mem.set_u8(data + 0x24, flag);
            (cinfo, data)
        }

        fn writer_stream(e: &mut Engine) -> u32 {
            let stream = e.mem.alloc(0x300);
            let output = e.mem.alloc(0x20);
            let log = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 0x250, output);
            e.mem.set_u32(output + 0xc, WRITER);
            e.mem.set_u32(output + 0x10, log);
            e.register(WRITER, |e, a| {
                let used = e.mem.u32(a[0] + 0x14);
                let log = e.mem.u32(a[0] + 0x10);
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(log + used, &bytes);
                e.mem.set_u32(a[0] + 0x14, used + a[2]);
                a[2].into_ret()
            });
            stream
        }

        fn reader_stream(e: &mut Engine, bytes: &[u8]) -> u32 {
            let stream = e.mem.alloc(0x300);
            let input = e.mem.alloc(0x20);
            let source = e.mem.alloc(0x100);
            e.mem.write(source, bytes);
            e.mem.set_u32(stream + 0x24c, input);
            e.mem.set_u32(input + 8, READER);
            e.mem.set_u32(input + 0x10, source);
            e.register(READER, |e, a| {
                let used = e.mem.u32(a[0] + 0x14);
                let source = e.mem.u32(a[0] + 0x10);
                let bytes = e.mem.bytes(source + used, a[2]);
                e.mem.write(a[1], &bytes);
                e.mem.set_u32(a[0] + 0x14, used + a[2]);
                a[2].into_ret()
            });
            stream
        }

        #[test]
        fn load_binary_jumps_to_the_constraint_load() {
            Diff::new(entry!(
                0x00ca_98d0,
                bc::bhk_breakable_constraint_load_binary(Ptr, Ptr)
            ))
            .hk()
            .inputs(&[Input::Word, Input::Word])
            .setup(|e, _| {
                e.register(SERIALIZABLE_LOAD_BINARY, nothing);
                vec![0x1000, 0x2000]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn destructor_runs_kill_then_the_base_destructor() {
            Diff::new(entry!(
                0x00cc_47f0,
                bc::bhk_breakable_constraint_destructor(Ptr<bc::BhkBreakableConstraint>)
            ))
            .hk()
            .inputs(&[Input::Word])
            .setup(|e, _| {
                counters(e);
                e.register(SERIALIZABLE_KILL, nothing);
                e.register(SERIALIZABLE_DESTRUCT, nothing);
                vec![e.mem.alloc(0x10)]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn get_rtti_returns_the_constant() {
            Diff::new(entry!(
                0x00cc_4860,
                bc::bhk_breakable_constraint_get_r_t_t_i() -> u32
            ))
            .hk()
            .run()
            .assert_same();
        }

        #[test]
        fn link_object_creates_the_cinfo_and_steps_the_stream() {
            Diff::new(entry!(
                0x00cc_4870,
                bc::bhk_breakable_constraint_link_object(Ptr<bc::BhkBreakableConstraint>, Ptr)
            ))
            .hk()
            .inputs(&[Input::Word])
            .setup(|e, _| {
                e.register(CREATE_CINFO_SLOT, |e, a| {
                    e.mem.set_u8(a[1], 1);
                    Ret::default()
                });
                put_vtable_at(e, 0x7001_3000, &[(0xb4, CREATE_CINFO_SLOT)]);
                e.register(SERIALIZABLE_LINK_OBJECT, nothing);
                e.register(STREAM_STEP_LINK_ARRAY, nothing);
                e.register(STREAM_GET_LINK_OBJECT, nothing);
                let this = e.mem.alloc(0x10);
                e.mem.set_u32(this, 0x7001_3000);
                vec![this, 0x2000]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn deleting_destructor_frees_only_when_bit_zero_is_set() {
            Diff::new(entry!(
                0x00cc_48b0,
                bc::ahkp_breakable_constraint_data_deleting_destructor(Ptr, u8) -> Ptr
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                e.register(REMOVE_REFERENCE, nothing);
                let allocator = object(e, 0x40, &[(8, FREE_SLOT)], &[]);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                route_memory(e, router);
                e.register(FREE_SLOT, nothing);
                let this = e.mem.alloc(0x40);
                e.mem.set_u16(this + 4, 0x1234);
                vec![this, c.word(0)]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn scalar_deleting_destructor_deletes_only_on_bit_0() {
            Diff::new(entry!(
                0x00cc_48e0,
                bc::bhk_breakable_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                counters(e);
                e.register(SERIALIZABLE_KILL, nothing);
                e.register(SERIALIZABLE_DESTRUCT, nothing);
                e.register(0x00aa_1460, nothing);
                vec![e.mem.alloc(0x10), c.word(0)]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00cc4900_allocates_and_constructs_a_constraint() {
            Diff::new(entry!(0x00cc_4900, bc::fn_00cc4900() -> Ptr))
                .hk()
                .inputs(&[Input::Of(&[0, 1])])
                .setup(|e, c| {
                    counters(e);
                    let block = if c.word(0) != 0 { e.mem.alloc(0x10) } else { 0 };
                    e.register_double(OPERATOR_NEW, move |_, _| answer(block));
                    e.register(OBJECT_CONSTRUCT, |e, a| {
                        e.mem.set_u32(a[0] + 0xc, 0xdead);
                        Ret::default()
                    });
                    vec![]
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00cc4990_initialises_the_cinfo_block() {
            Diff::new(entry!(0x00cc_4990, bc::fn_00cc4990(Ptr) -> Ptr))
                .hk()
                .inputs(&[Input::Word])
                .setup(|e, _| {
                    let this = e.mem.alloc(0x14);
                    for offset in [4, 8, 0xc, 0x10] {
                        e.mem.set_u32(this + offset, 0xffff_ffff);
                    }
                    vec![this]
                })
                .run()
                .assert_same();
        }

        #[test]
        fn set_child_swaps_the_child_and_reads_its_info() {
            Diff::new(entry!(
                0x00cc_49b0,
                bc::ahkp_breakable_constraint_data_set_child(
                    Ptr<bc::AhkpBreakableConstraintData>,
                    Ptr,
                )
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                install_common(e);
                child_at(e, CHILD_OBJECT);
                let this = e.mem.alloc(0x28);
                if c.word(0) != 0 {
                    e.mem.set_u32(this + 0x18, 0x6000);
                }
                let thread = e.tls();
                e.mem.set_u32(thread + SCOPE_WORD, 0x77);
                vec![this, CHILD_OBJECT]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn clone_data_builds_the_data_and_clones_the_child() {
            // (data given, child present, the manager clones or answers 0).
            Diff::new(entry!(
                0x00cc_4a80,
                bc::hk_breakable_constraint_cinfo_clone_data(
                    Ptr<bc::HkBreakableConstraintCinfo>,
                    Ptr,
                    Ptr,
                )
            ))
            .goes_by_address(&[0x00cf_4a30, 0x00d4_df30, 0x00cc_49b0])
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(|e, c| {
                install_common(e);
                child_at(e, CHILD_OBJECT);
                let cloned = if c.word(0) == 3 { 0 } else { CHILD_OBJECT };
                e.register_double(MANAGER_CLONE, move |_, _| answer(cloned));
                let child = if c.word(0) >= 2 { 0 } else { 0x6000 };
                let (cinfo, _) = cinfo_with_data(e, child, 0x7f80_0001, 1);
                let given = if c.word(0) == 1 || c.word(0) == 3 {
                    e.mem.alloc(0x28)
                } else {
                    0
                };
                let thread = e.tls();
                e.mem.set_u32(thread + SCOPE_WORD, 0x77);
                vec![cinfo, given, 0x3000]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn create_data_builds_the_data_once() {
            Diff::new(entry!(
                0x00cc_4b90,
                bc::hk_breakable_constraint_cinfo_create_data(
                    Ptr<bc::HkBreakableConstraintCinfo>,
                ) -> u32
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                install_common(e);
                let cinfo = e.mem.alloc(0x14);
                if c.word(0) != 0 {
                    let data = e.mem.alloc(0x28);
                    e.mem.set_u32(cinfo + 4, data);
                }
                let thread = e.tls();
                e.mem.set_u32(thread + SCOPE_WORD, 0x77);
                vec![cinfo]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn create_clone_copies_the_members_under_the_clone_lock() {
            Diff::new(entry!(
                0x00cc_4c60,
                bc::bhk_breakable_constraint_create_clone(
                    Ptr<bc::BhkBreakableConstraint>,
                    Ptr,
                ) -> Ptr
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                counters(e);
                e.register(CLONE_LOCK, nothing);
                e.register(CLONE_UNLOCK, nothing);
                let block = if c.word(0) != 0 { e.mem.alloc(0x10) } else { 0 };
                e.register_double(OPERATOR_NEW, move |_, _| answer(block));
                e.register(OBJECT_CONSTRUCT, nothing);
                // The base copy: `this`'s Cinfo getter (slot 0xB4) answers a Cinfo with no
                // data and no entities, the process scale is 1.0 and the base copy is a leaf.
                e.register(SERIALIZABLE_COPY_MEMBERS, nothing);
                let cinfo = e.mem.alloc(0x14);
                let this = e.mem.alloc(0x10);
                let this_vtable = e.mem.alloc(0x100);
                e.mem.set_u32(this_vtable + 0xb4, 0x0900_00b4);
                e.register_double(0x0900_00b4, move |_, _| answer(cinfo + 4));
                e.mem.set_u32(this, this_vtable);
                let process = e.mem.alloc(0x40);
                e.mem.set_f32(process + 0x10, 1.0);
                let thread = e.tls();
                e.mem.set_u32(thread + SCOPE_WORD, 0x77);
                vec![this, process]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn create_cinfo_builds_the_cinfo_block_once() {
            // (the Havok constraint exists, the allocation works).
            Diff::new(entry!(
                0x00cc_4d40,
                bc::bhk_breakable_constraint_create_cinfo(
                    Ptr<bc::BhkBreakableConstraint>,
                    Ptr,
                ) -> Ptr
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                let block = if c.word(0) == 2 { 0 } else { e.mem.alloc(0x20) };
                e.register_double(MEMORY_ALLOCATE, move |_, _| answer(block));
                e.register(ADD_REFERENCE, nothing);
                e.register(REMOVE_REFERENCE, nothing);
                let this = e.mem.alloc(0x10);
                if c.word(0) == 1 {
                    let instance = e.mem.alloc(0x40);
                    let data = e.mem.alloc(0x20);
                    e.mem.set_u32(instance + 0xc, data);
                    e.mem.set_u32(instance + 0x14, 0xa1);
                    e.mem.set_u32(instance + 0x18, 0xb2);
                    e.mem.set_u32(instance + 0x1c, 3);
                    e.mem.set_u32(this + 8, instance);
                }
                let created = e.mem.alloc(4);
                e.mem.set_u8(created, 9);
                let thread = e.tls();
                e.mem.set_u32(thread + SCOPE_WORD, 0x77);
                vec![this, created]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn cinfo_load_binary_reads_the_child_threshold_and_flag() {
            Diff::new(entry!(
                0x00cc_4e10,
                bc::hk_breakable_constraint_cinfo_load_binary(
                    Ptr<bc::HkBreakableConstraintCinfo>,
                    Ptr,
                )
            ))
            .goes_by_address(&[0x00cf_4af0, 0x00cc_49b0])
            .inputs(&[Input::Word])
            .setup(|e, _| {
                install_common(e);
                child_at(e, CHILD_OBJECT);
                e.register(STREAM_READ_LINK_IDS, nothing);
                // The Cinfo's data builder (slot 0x10).
                let cinfo_vtable = e.mem.alloc(0x100);
                e.mem.set_u32(cinfo_vtable + 0x10, 0x0900_0010);
                e.register(0x0900_0010, nothing);
                e.register(MANAGER_LOAD_BINARY, |_, _| answer(CHILD_OBJECT));
                let mut bytes = std::f32::consts::PI.to_le_bytes().to_vec();
                bytes.push(1);
                let stream = reader_stream(e, &bytes);
                let (cinfo, _) = cinfo_with_data(e, 0, 0, 0);
                e.mem.set_u32(cinfo, cinfo_vtable);
                vec![cinfo, stream]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn cinfo_save_binary_writes_the_child_threshold_and_flag() {
            Diff::new(entry!(
                0x00cc_4e90,
                bc::hk_breakable_constraint_cinfo_save_binary(
                    Ptr<bc::HkBreakableConstraintCinfo>,
                    Ptr,
                )
            ))
            .hk()
            .inputs(&[Input::Word])
            .setup(|e, _| {
                e.register(MANAGER_SAVE_BINARY, nothing);
                let stream = writer_stream(e);
                // The stream's entity writer (slot 0x30) and the Cinfo's data writer (slot
                // 0x10).
                let stream_vtable = e.mem.alloc(0x100);
                e.mem.set_u32(stream_vtable + 0x30, 0x0900_0030);
                e.register(0x0900_0030, nothing);
                e.mem.set_u32(stream, stream_vtable);
                let cinfo_vtable = e.mem.alloc(0x100);
                e.mem.set_u32(cinfo_vtable + 0x10, 0x0900_0010);
                e.register(0x0900_0010, nothing);
                let (cinfo, _) = cinfo_with_data(e, 0x6000, 2.5f32.to_bits(), 1);
                e.mem.set_u32(cinfo, cinfo_vtable);
                vec![cinfo, stream]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn cinfo_get_viewer_strings_lists_the_fields_and_the_child() {
            // (the data exists, the child exists, the manager finds info).
            Diff::new(entry!(
                0x00cc_4f00,
                bc::hk_breakable_constraint_cinfo_get_viewer_strings(
                    Ptr<bc::HkBreakableConstraintCinfo>,
                    Ptr,
                )
            ))
            .goes_by_address(&[0x00cf_4790])
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                e.register(GET_VIEWER_STRING_FLOAT, |_, _| answer(0x1111));
                e.register(GET_VIEWER_STRING_BOOL, |_, _| answer(0x2222));
                e.register(CONSTRAINT_TYPE_NAME, |_, a| answer(0x6000 + a[0]));
                e.register(VIEWER_STRING_TEXT, |_, a| answer(a[0] ^ a[1]));
                e.register(VIEWER_STRING_INT, |_, a| answer(a[0] + a[1]));
                e.register(FORMAT_TEXT, nothing);
                let info = if c.word(0) == 2 { 0 } else { ROUTER_OBJECT };
                e.register_double(MANAGER_GET_INFO, move |_, _| answer(info));
                e.register(INFO_STRINGS_SLOT, nothing);
                e.register(INFO_DESTRUCTOR_SLOT, nothing);
                e.register(ADD_REFERENCE, nothing);
                e.register(REMOVE_REFERENCE, nothing);
                put_vtable_at(
                    e,
                    0x7001_4000,
                    &[(0, INFO_DESTRUCTOR_SLOT), (0x14, INFO_STRINGS_SLOT)],
                );
                e.map(ROUTER_OBJECT, 0x40);
                e.mem.set_u32(ROUTER_OBJECT, 0x7001_4000);
                child_at(e, CHILD_OBJECT);
                // The data's type-name slot (0x20).
                let data_vtable = e.mem.alloc(0x100);
                e.mem.set_u32(data_vtable + 0x20, 0x0900_0020);
                e.register(0x0900_0020, |_, _| answer(0x5151));
                let array = e.mem.alloc(0x10);
                let base = e.mem.alloc(0x100);
                e.mem.set_u32(array + 4, base);
                e.mem
                    .set_u16(array + 8, if c.word(0) == 0 { 0 } else { 16 });
                e.mem.set_u16(array + 0xe, 4);
                e.register(STRING_ARRAY_SET_SIZE, nothing);
                e.register(STRING_ARRAY_SET_AT, |e, a| {
                    let base = e.mem.u32(a[0] + 4);
                    let value = e.mem.u32(a[2]);
                    e.mem.set_u32(base + a[1] * 4, value);
                    e.mem.set_u16(a[0] + 0xa, (a[1] + 1) as u16);
                    Ret::default()
                });
                let (cinfo, data) = if c.word(0) == 0 {
                    let cinfo = e.mem.alloc(0x14);
                    (cinfo, 0)
                } else {
                    let child = if c.word(0) == 2 { 0 } else { CHILD_OBJECT };
                    cinfo_with_data(e, child, 0x7f80_0001, 1)
                };
                if data != 0 {
                    e.mem.set_u32(data, data_vtable);
                }
                let thread = e.tls();
                e.mem.set_u32(thread + SCOPE_WORD, 0x77);
                vec![cinfo, array]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn cinfo_scalar_deleting_destructor_frees_only_on_bit_0() {
            Diff::new(entry!(
                0x00cc_8920,
                bc::hk_breakable_constraint_cinfo_scalar_deleting_destructor(Ptr, u32) -> Ptr
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                e.register(MEMORY_FREE, nothing);
                let this = e.mem.alloc(0x14);
                e.mem.set_u32(this, CINFO_VTABLE);
                vec![this, c.word(0)]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn data_constructor_sets_the_defaults_and_reads_the_child() {
            Diff::new(entry!(
                0x00d4_df30,
                bc::ahkp_breakable_constraint_data_constructor(
                    Ptr<bc::AhkpBreakableConstraintData>,
                    Ptr,
                ) -> Ptr
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                install_common(e);
                child_at(e, CHILD_OBJECT);
                e.mem.set_u32(DEFAULT_THRESHOLD, 0x7f80_0001);
                let this = e.mem.alloc(0x28);
                for offset in [4, 8, 0xc, 0x18, 0x1c, 0x20, 0x24] {
                    e.mem.set_u32(this + offset, 0xffff_ffff);
                }
                let child = if c.word(0) == 0 { CHILD_OBJECT } else { 0 };
                vec![this, child]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00d4e000_drops_the_child_and_stores_the_root_vtable() {
            Diff::new(entry!(
                0x00d4_e000,
                bc::fn_00d4e000(Ptr<bc::AhkpBreakableConstraintData>)
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 0x6000])])
            .setup(|e, c| {
                e.register(REMOVE_REFERENCE, nothing);
                let this = e.mem.alloc(0x28);
                e.mem.set_u32(this + 0x18, c.word(0));
                vec![this]
            })
            .run()
            .assert_same();
        }
    }

    mod bv_tree_area {
        use super::*;
        use engine_typed::havok::bv_tree_shape;

        type Bv = Ptr<bv_tree_shape::BhkBvTreeShape>;
        type Cinfo = Ptr<bv_tree_shape::HkBvTreeShapeCinfo>;

        const HAVOK_SLOT_10: u32 = 0x7000_0010;
        const CREATE_CINFO_SLOT: u32 = 0x7000_00b4;
        const STREAM_SLOT: u32 = 0x7000_0030;
        const DELETE_SLOT: u32 = 0x7000_0004;
        const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
        const SHAPE_DESTRUCT: u32 = 0x00c8_4c50;
        const SHAPE_LINK_OBJECT: u32 = 0x00c8_4cc0;
        const SHAPE_LOAD_BINARY: u32 = 0x00c8_4d00;
        const SHAPE_SAVE_BINARY: u32 = 0x00c8_4d50;
        const SHAPE_COPY_MEMBERS: u32 = 0x00c8_4df0;
        const SHAPE_COPY_CINFO: u32 = 0x00c8_4e20;
        const SHAPE_LINK: u32 = 0x00c8_4e50;
        const SHAPE_CAN_SHARE: u32 = 0x00c8_4ec0;
        const SHAPE_GET_VIEWER_STRINGS: u32 = 0x00c8_51c0;
        const BASE_REGISTER_STREAMABLES: u32 = 0x00aa_0ad0;
        const STREAM_READ: u32 = 0x00a6_45b0;
        const STREAM_GET_LINK_OBJECT: u32 = 0x00a6_3430;
        const GET_VIEWER_STRING: u32 = 0x00a7_d330;
        const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
        const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
        const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
        const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
        const BV_TREE_SHAPE_COUNT: u32 = 0x0126_82cc;
        const BV_TREE_SHAPE_RTTI: u32 = 0x0126_82d0;

        fn put_vtable_at(e: &mut Engine, address: u32, entries: &[(u32, u32)]) {
            let words = entries
                .iter()
                .map(|(offset, _)| offset / 4 + 1)
                .max()
                .unwrap_or(0);
            let mut table = vec![0u32; words as usize];
            for (offset, target) in entries {
                table[(*offset / 4) as usize] = *target;
            }
            e.put_vtable(address, &table);
        }

        struct Tree {
            this: u32,
        }

        /// A tree shape whose Havok object answers `collection + 0x10` from its virtual `+0x10`,
        /// where the collection's `+8` is a wrapped shape with the given vtable slots, and whose
        /// virtual `+0xb4` answers a Cinfo at `this + 0x0c`'s target.
        fn tree(e: &mut Engine, wrapped_slots: &[(u32, u32)]) -> Tree {
            put_vtable_at(e, 0x7001_0000, &[(0x10, HAVOK_SLOT_10)]);
            put_vtable_at(e, 0x7001_1000, wrapped_slots);
            put_vtable_at(e, 0x7001_2000, &[(0xb4, CREATE_CINFO_SLOT)]);
            e.register(HAVOK_SLOT_10, |e, a| e.mem.u32(a[0] + 8).into_ret());
            e.register(CREATE_CINFO_SLOT, |e, a| e.mem.u32(a[0] + 0xc).into_ret());
            let this = e.mem.alloc(0x14);
            let havok = e.mem.alloc(0x10);
            let collection = e.mem.alloc(0x20);
            let wrapped = e.mem.alloc(0x20);
            let cinfo = e.mem.alloc(8);
            e.mem.set_u32(this, 0x7001_2000);
            e.mem.set_u32(this + 8, havok);
            e.mem.set_u32(this + 0xc, cinfo);
            e.mem.set_u32(havok, 0x7001_0000);
            e.mem.set_u32(havok + 8, collection + 0x10);
            e.mem.set_u32(collection + 8, wrapped);
            e.mem.set_u32(wrapped, 0x7001_1000);
            Tree { this }
        }

        #[test]
        fn destructor_runs_kill_then_the_shape_destructor() {
            Diff::new(entry!(
                0x00ca_4da0,
                bv_tree_shape::bhk_bv_tree_shape_destructor(Bv)
            ))
            .hk()
            .inputs(&[Input::Word])
            .setup(|e, _| {
                e.map(BV_TREE_SHAPE_COUNT, 4);
                e.set_global(BV_TREE_SHAPE_COUNT, 3u32);
                e.register(SERIALIZABLE_KILL, nothing);
                e.register(SHAPE_DESTRUCT, nothing);
                vec![e.mem.alloc(0x14)]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn copy_cinfo_stores_the_collection_or_zero() {
            Diff::new(entry!(
                0x00ca_4e10,
                bv_tree_shape::bhk_bv_tree_shape_copy_cinfo(Bv, Cinfo)
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                let tree = tree(e, &[]);
                if c.word(0) == 0 {
                    e.mem.set_u32(tree.this + 8, 0);
                }
                e.register(SHAPE_COPY_CINFO, nothing);
                let cinfo = e.mem.alloc(8);
                vec![tree.this, cinfo]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn copy_members_rebinds_the_collection_to_the_clone() {
            // (the wrapped shape may share, the clone exists).
            Diff::new(entry!(
                0x00ca_4e50,
                bv_tree_shape::bhk_bv_tree_shape_copy_members(Bv, Ptr, Ptr)
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(|e, c| {
                let can_share = c.word(0) & 1 != 0;
                let clone_exists = c.word(0) & 2 != 0;
                let tree = tree(e, &[(0xd0, 0x7000_00d0), (0x48, 0x7000_0048)]);
                e.register_double(0x7000_00d0, move |_, _| can_share.into_ret());
                let copy = if clone_exists {
                    let copy = e.mem.alloc(0x20);
                    e.mem.set_u32(copy + 8, 0x1234);
                    copy
                } else {
                    0
                };
                e.register_double(0x7000_0048, move |_, _| answer(copy));
                e.register(SHAPE_COPY_MEMBERS, nothing);
                vec![tree.this, e.mem.alloc(0x10), 0x3000]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn load_binary_reads_then_clears_the_collection() {
            Diff::new(entry!(
                0x00ca_4ec0,
                bv_tree_shape::bhk_bv_tree_shape_load_binary(Bv, Ptr)
            ))
            .hk()
            .inputs(&[Input::Word])
            .setup(|e, _| {
                let tree = tree(e, &[]);
                e.register(STREAM_READ, nothing);
                e.register(SHAPE_LOAD_BINARY, nothing);
                vec![tree.this, e.mem.alloc(0x100)]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn link_object_stores_the_linked_havok_object() {
            Diff::new(entry!(
                0x00ca_4f00,
                bv_tree_shape::bhk_bv_tree_shape_link_object(Bv, Ptr)
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                let tree = tree(e, &[]);
                let linked = if c.word(0) != 0 {
                    let linked = e.mem.alloc(0x20);
                    e.mem.set_u32(linked + 8, 0x4321);
                    linked
                } else {
                    0
                };
                e.register_double(STREAM_GET_LINK_OBJECT, move |_, _| answer(linked));
                e.register(SHAPE_LINK_OBJECT, nothing);
                vec![tree.this, e.mem.alloc(0x100)]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn register_streamables_registers_the_wrapped_shape_then_the_base() {
            Diff::new(entry!(
                0x00ca_4f40,
                bv_tree_shape::bhk_bv_tree_shape_register_streamables(Bv, Ptr) -> u8
            ))
            .hk()
            .inputs(&[Input::Word])
            .setup(|e, _| {
                let tree = tree(e, &[(0x54, 0x7000_0054)]);
                e.register(0x7000_0054, nothing);
                e.register(BASE_REGISTER_STREAMABLES, |_, a| answer(a[0] ^ a[1]));
                vec![tree.this, 0x2000]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn save_binary_writes_the_wrapped_shape_then_the_base() {
            Diff::new(entry!(
                0x00ca_4f80,
                bv_tree_shape::bhk_bv_tree_shape_save_binary(Bv, Ptr)
            ))
            .hk()
            .inputs(&[Input::Word])
            .setup(|e, _| {
                let tree = tree(e, &[]);
                let stream = e.mem.alloc(0x40);
                let vtable = e.mem.alloc(0x40);
                e.mem.set_u32(stream, vtable);
                e.mem.set_u32(vtable + 0x30, STREAM_SLOT);
                e.register(STREAM_SLOT, nothing);
                e.register(SHAPE_SAVE_BINARY, nothing);
                vec![tree.this, stream]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn build_display_geometry_forwards_to_the_wrapped_shape() {
            Diff::new(entry!(
                0x00ca_4fd0,
                bv_tree_shape::bhk_bv_tree_shape_build_display_geometry(Bv, u32, u32)
            ))
            .hk()
            .inputs(&[Input::Word, Input::Word])
            .setup(|e, _| {
                let tree = tree(e, &[(0xd4, 0x7000_00d4)]);
                e.register(0x7000_00d4, nothing);
                vec![tree.this, 0x1111, 0x2222]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn destroy_display_geometry_forwards_to_the_wrapped_shape() {
            Diff::new(entry!(
                0x00ca_5010,
                bv_tree_shape::bhk_bv_tree_shape_destroy_display_geometry(Bv)
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                let tree = tree(e, &[(0xd8, 0x7000_00d8)]);
                e.register(0x7000_00d8, nothing);
                if c.word(0) == 0 {
                    e.mem.set_u32(tree.this + 8, 0);
                }
                vec![tree.this]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn can_share_asks_the_wrapped_shape_or_the_base() {
            Diff::new(entry!(
                0x00ca_5040,
                bv_tree_shape::bhk_bv_tree_shape_can_share(Bv, Ptr) -> u8
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                let tree = tree(e, &[(0xd0, 0x7000_00d0)]);
                e.register(0x7000_00d0, |_, _| 1u32.into_ret());
                e.register(SHAPE_CAN_SHARE, |_, _| 0u32.into_ret());
                if c.word(0) == 0 {
                    e.mem.set_u32(tree.this + 8, 0);
                }
                vec![tree.this, e.mem.alloc(0x10)]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn release_decrements_and_deletes_at_zero() {
            Diff::new(entry!(0x00ca_5080, bv_tree_shape::fn_00ca5080(Bv)))
                .hk()
                .inputs(&[Input::Of(&[0, 1])])
                .setup(|e, c| {
                    let tree = tree(e, &[(4, DELETE_SLOT)]);
                    e.register(DELETE_SLOT, nothing);
                    let left = c.word(0);
                    e.register_double(INTERLOCKED_DECREMENT, move |_, _| answer(left));
                    vec![tree.this]
                })
                .run()
                .assert_same();
        }

        #[test]
        fn link_holds_or_releases_the_wrapped_shape() {
            Diff::new(entry!(
                0x00ca_5130,
                bv_tree_shape::bhk_bv_tree_shape_link(Bv, u32)
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 0x100])])
            .setup(|e, c| {
                let tree = tree(e, &[(4, DELETE_SLOT)]);
                e.register(DELETE_SLOT, nothing);
                e.register(INTERLOCKED_INCREMENT, nothing);
                e.register_double(INTERLOCKED_DECREMENT, |_, _| answer(1));
                e.register(SHAPE_LINK, nothing);
                vec![tree.this, c.word(0)]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn viewer_strings_append_the_class_name_and_ask_the_wrapped_shape() {
            // (capacity, size): room left, then a full array.
            Diff::new(entry!(
                0x00ca_5190,
                bv_tree_shape::bhk_bv_tree_shape_get_viewer_strings(Bv, Ptr)
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                e.map(BV_TREE_SHAPE_RTTI, 4);
                e.mem.set_u32(BV_TREE_SHAPE_RTTI, 0x4444);
                let tree = tree(e, &[(0x60, 0x7000_0060)]);
                e.register(SHAPE_GET_VIEWER_STRINGS, nothing);
                e.register(GET_VIEWER_STRING, |_, _| answer(0x7777_0001));
                e.register(0x7000_0060, nothing);
                e.register(STRING_ARRAY_SET_SIZE, nothing);
                e.register_double(STRING_ARRAY_SET_AT, |e, a| {
                    let count = e.mem.u16(a[0] + 0xa);
                    e.mem.set_u16(a[0] + 0xa, count + 1);
                    Ret::default()
                });
                let strings = e.mem.alloc(0x10);
                if c.word(0) == 0 {
                    e.mem.set_u16(strings + 8, 4);
                    e.mem.set_u16(strings + 0xa, 2);
                } else {
                    e.mem.set_u16(strings + 8, 3);
                    e.mem.set_u16(strings + 0xa, 3);
                }
                e.mem.set_u16(strings + 0xe, 5);
                vec![tree.this, strings]
            })
            .run()
            .assert_same();
        }
    }

    mod caching_phantom_area {
        use super::*;
        use engine_typed::havok::caching_shape_phantom as csp;

        type Bhk = Ptr<csp::BhkCachingShapePhantom>;
        type Hkp = Ptr<csp::HkpCachingShapePhantom>;
        type RayInput = Ptr<csp::HkpWorldRayCastInput>;
        type RayOutput = Ptr<csp::HkpWorldRayCastOutput>;

        const SCOPE_WORD: u32 = 0x2b4;
        const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
        const SHAPE_PHANTOM_DESTRUCT: u32 = 0x00c9_eb30;
        const SHAPE_PHANTOM_GET_VIEWER_STRINGS: u32 = 0x00c9_ed30;
        const WORLD_OBJECT_COPY_MEMBERS: u32 = 0x00c8_5900;
        const OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
        const CLONE_LOCK: u32 = 0x00c8_76f0;
        const CLONE_UNLOCK: u32 = 0x00c8_7700;
        const OPERATOR_NEW: u32 = 0x00aa_13e0;
        const HAVOK_PHANTOM_CONSTRUCT: u32 = 0x00d4_ce10;
        const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
        const GET_VIEWER_STRING: u32 = 0x00a7_d330;
        const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
        const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
        const TLS_GET_VALUE: u32 = 0x00fd_f044;
        const PROFILE_SLOT: u32 = 0x0126_835c;
        const CACHING_SHAPE_PHANTOM_RTTI: u32 = 0x0126_85a4;
        const COUNT_A: u32 = 0x0126_810c;
        const COUNT_B: u32 = 0x0126_8238;
        const COUNT_C: u32 = 0x0126_8208;
        const CACHING_SHAPE_PHANTOM_COUNT: u32 = 0x0126_85a0;
        const HAVOK_SLOT_8C: u32 = 0x7000_008c;
        const HAVOK_SLOT_BC: u32 = 0x7000_00bc;
        const ALLOC_SLOT: u32 = 0x7000_0004;
        const SHAPE_SLOT: u32 = 0x7000_0020;
        const PROFILE_STREAM: u32 = 0x7200_0000;
        const WORLD: u32 = 0x7300_0000;
        const FILTER: u32 = 0x7400_0000;

        fn put_vtable_at(e: &mut Engine, address: u32, entries: &[(u32, u32)]) {
            let words = entries
                .iter()
                .map(|(offset, _)| offset / 4 + 1)
                .max()
                .unwrap();
            let mut table = vec![0u32; words as usize];
            for (offset, target) in entries {
                table[(*offset / 4) as usize] = *target;
            }
            e.put_vtable(address, &table);
        }

        fn map_counters(e: &mut Engine) {
            for counter in [COUNT_A, COUNT_B, COUNT_C, CACHING_SHAPE_PHANTOM_COUNT] {
                e.map(counter, 4);
            }
            for (counter, value) in [
                (COUNT_A, 1u32),
                (COUNT_B, 2),
                (COUNT_C, 3),
                (CACHING_SHAPE_PHANTOM_COUNT, 4),
            ] {
                e.set_global(counter, value);
            }
        }

        #[test]
        fn destructor_runs_kill_then_the_phantom_destructor() {
            Diff::new(entry!(
                0x00cc_2350,
                csp::bhk_caching_shape_phantom_destructor(Bhk)
            ))
            .hk()
            .inputs(&[Input::Word])
            .setup(|e, _| {
                map_counters(e);
                e.register(SERIALIZABLE_KILL, nothing);
                e.register(SHAPE_PHANTOM_DESTRUCT, nothing);
                vec![e.mem.alloc(0x18)]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn constructor_steps_through_the_bases() {
            Diff::new(entry!(
                0x00cc_23c0,
                csp::fn_00cc23c0(Bhk) -> Ptr
            ))
            .hk()
            .inputs(&[Input::Word])
            .setup(|e, _| {
                map_counters(e);
                e.register(OBJECT_CONSTRUCT, nothing);
                let this = e.mem.alloc(0x18);
                for offset in [0xc, 0x10, 0x14] {
                    e.mem.set_u32(this + offset, 0xffff_ffff);
                }
                vec![this]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn new_allocates_0x18_bytes_and_constructs() {
            Diff::new(entry!(0x00cc_2410, csp::fn_00cc2410() -> Ptr))
                .hk()
                .inputs(&[Input::Of(&[0, 1])])
                .setup(|e, c| {
                    map_counters(e);
                    e.register(OBJECT_CONSTRUCT, nothing);
                    let block = if c.word(0) != 0 { e.mem.alloc(0x18) } else { 0 };
                    e.register_double(OPERATOR_NEW, move |_, _| answer(block));
                    vec![]
                })
                .run()
                .assert_same();
        }

        #[test]
        fn create_clone_copies_the_members_under_the_clone_lock() {
            Diff::new(entry!(
                0x00cc_2480,
                csp::bhk_caching_shape_phantom_create_clone(Bhk, Ptr) -> Ptr
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                map_counters(e);
                e.register(CLONE_LOCK, nothing);
                e.register(CLONE_UNLOCK, nothing);
                e.register(OBJECT_CONSTRUCT, nothing);
                e.register(WORLD_OBJECT_COPY_MEMBERS, nothing);
                let block = if c.word(0) != 0 { e.mem.alloc(0x18) } else { 0 };
                e.register_double(OPERATOR_NEW, move |_, _| answer(block));
                let this = e.mem.alloc(0x18);
                let thread = e.tls();
                e.mem.set_u32(thread + SCOPE_WORD, 0x77);
                vec![this, 0x3000]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn init_builds_the_havok_phantom() {
            Diff::new(entry!(
                0x00cc_2530,
                csp::bhk_caching_shape_phantom_init(Bhk, Ptr)
            ))
            .hk()
            .inputs(&[Input::Word])
            .setup(|e, _| {
                put_vtable_at(e, 0x7001_1000, &[(4, ALLOC_SLOT)]);
                let allocator = e.mem.alloc(0x40);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.mem.set_u32(allocator, 0x7001_1000);
                route_memory(e, router);
                e.register(ALLOC_SLOT, |e, a| e.mem.alloc(a[1]).into_ret());
                e.register(HAVOK_PHANTOM_CONSTRUCT, |e, a| {
                    let bytes = e.mem.bytes(a[2], 0x40);
                    e.mem.write(a[0] + 0x10, &bytes);
                    answer(a[0])
                });
                e.register(REMOVE_REFERENCE, nothing);
                e.register(HAVOK_SLOT_8C, nothing);
                e.register(HAVOK_SLOT_BC, nothing);
                put_vtable_at(
                    e,
                    0x7001_2000,
                    &[(0x8c, HAVOK_SLOT_8C), (0xbc, HAVOK_SLOT_BC)],
                );
                let this = e.mem.alloc(0x18);
                e.mem.set_u32(this, 0x7001_2000);
                let cinfo = e.mem.alloc(0x60);
                e.mem.set_u32(cinfo, 0x1111);
                e.mem.set_u32(cinfo + 4, 0x2222);
                for index in 0..16u32 {
                    e.mem.set_u32(cinfo + 0x20 + 4 * index, 0x100 + index);
                }
                let thread = e.tls();
                e.mem.set_u32(thread + SCOPE_WORD, 0x77);
                vec![this, cinfo]
            })
            .run()
            .assert_same();
        }

        struct Scene {
            this: u32,
            input: u32,
            output: u32,
        }

        /// The ray cast scene: a phantom with `shapes` collision details (collidable `k` has a
        /// transform with rows (1..4), (5..8), (9..12) and no translation, the filter info
        /// `[0x100, 0x100, 0x4000][k]` and a shape whose virtual `+0x20` is `SHAPE_SLOT`; the
        /// shape's `+4` holds `k`), a world with a collision filter, a full profile stream (its
        /// records would hold the host clock, so it writes none), and a ray from (1,1,1,1) to
        /// (2,2,2,2) with filter info `0xabcd`.
        fn scene(e: &mut Engine, shapes: usize, enable_filter: bool) -> Scene {
            e.map(PROFILE_STREAM, 0x100);
            e.mem.set_u32(PROFILE_STREAM + 4, PROFILE_STREAM + 0x80);
            e.mem.set_u32(PROFILE_STREAM + 0xc, PROFILE_STREAM + 0x80);
            e.map(PROFILE_SLOT, 4);
            e.set_global(PROFILE_SLOT, 5u32);
            e.register(TLS_GET_VALUE, |_, _| PROFILE_STREAM.into_ret());
            put_vtable_at(e, 0x7001_3000, &[(0x20, SHAPE_SLOT)]);
            e.map(WORLD, 0x100);
            e.mem.set_u32(WORLD + 0x7c, FILTER);
            let this = e.mem.alloc(0x170);
            e.mem.set_u32(this + 8, WORLD);
            let details = e.mem.alloc(8 * shapes.max(1) as u32);
            e.mem.set_u32(this + 0x160, details);
            e.mem.set_u32(this + 0x164, shapes as u32);
            for index in 0..shapes as u32 {
                let collidable = e.mem.alloc(0x50);
                let transform = e.mem.alloc(0x40);
                let shape = e.mem.alloc(0x10);
                e.mem.set_u32(shape, 0x7001_3000);
                e.mem.set_u32(shape + 4, index);
                e.mem.set_u32(collidable, shape);
                e.mem.set_u32(collidable + 8, transform);
                let filter = [0x100u32, 0x100, 0x4000][index.min(2) as usize];
                e.mem.set_u32(collidable + 0x1c, filter);
                e.mem.set_u32(details + 8 * index + 4, collidable);
                for (row, base) in [(0u32, 1.0f32), (1, 5.0), (2, 9.0)] {
                    for lane in 0..4u32 {
                        e.mem
                            .set_f32(transform + 0x10 * row + 4 * lane, base + lane as f32);
                    }
                }
            }
            let input = e.mem.alloc(0x30);
            for lane in 0..4u32 {
                e.mem.set_f32(input + 4 * lane, 1.0);
                e.mem.set_f32(input + 0x10 + 4 * lane, 2.0);
            }
            e.mem.set_u32(input + 0x24, 0xabcd);
            e.mem.set_u8(input + 0x20, u8::from(enable_filter));
            let output = e.mem.alloc(0x60);
            e.mem.set_f32(output + 0x10, 1.0);
            Scene {
                this,
                input,
                output,
            }
        }

        #[test]
        fn ray_cast_keeps_the_nearest_hit_from_the_last_detail_up() {
            // (the filter-enable byte, a shape without a collidable).
            Diff::new(entry!(
                0x00cc_26c0,
                csp::hkp_caching_shape_phantom_ray_cast_ray(Hkp, RayInput, RayOutput)
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                let scene = scene(e, 3, c.word(0) != 0);
                if c.word(0) == 2 {
                    e.mem.set_u32(0x7300_0000 + 0x100, 0);
                }
                e.register(SHAPE_SLOT, |e, a| {
                    let (shape, result, output) = (a[0], a[1], a[3]);
                    let k = e.mem.u32(shape + 4);
                    e.mem.set_u8(result, 1);
                    e.mem.set_f32(output + 0x10, 0.75 - 0.25 * k as f32);
                    for lane in 0..3 {
                        e.mem.set_f32(output + 4 * lane, k as f32);
                    }
                    Ret::default()
                });
                vec![scene.this, scene.input, scene.output]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn get_viewer_strings_stores_the_class_name() {
            // (capacity, size): room left, then a full array.
            Diff::new(entry!(
                0x00cc_2950,
                csp::bhk_caching_shape_phantom_get_viewer_strings(Bhk, Ptr)
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                e.register(SHAPE_PHANTOM_GET_VIEWER_STRINGS, nothing);
                e.register(GET_VIEWER_STRING, |_, _| answer(0x1111));
                e.register(STRING_ARRAY_SET_SIZE, nothing);
                e.register(STRING_ARRAY_SET_AT, |e, a| {
                    let base = e.mem.u32(a[0] + 4);
                    let value = e.mem.u32(a[2]);
                    e.mem.set_u32(base + a[1] * 4, value);
                    e.mem.set_u16(a[0] + 0xa, (a[1] + 1) as u16);
                    Ret::default()
                });
                e.map(CACHING_SHAPE_PHANTOM_RTTI, 4);
                e.mem.set_u32(CACHING_SHAPE_PHANTOM_RTTI, 0x4444);
                let this = e.mem.alloc(0x18);
                let array = e.mem.alloc(0x10);
                let base = e.mem.alloc(0x40);
                e.mem.set_u32(array + 4, base);
                if c.word(0) == 0 {
                    e.mem.set_u16(array + 8, 4);
                } else {
                    e.mem.set_u16(array + 8, 0);
                }
                e.mem.set_u16(array + 0xe, 4);
                let thread = e.tls();
                e.mem.set_u32(thread + SCOPE_WORD, 0x77);
                vec![this, array]
            })
            .run()
            .assert_same();
        }
    }

    /// havok-004: `bhkConstraint`, its Cinfo and the constraint motors.
    mod bhk_constraint_area {
        use super::*;
        use engine_typed::havok::bhk_constraint;

        const SCOPE_WORD: u32 = 0x2b4;
        const CONSTRAINT_COUNT: u32 = 0x0126_8188;
        const ADD_REFERENCE: u32 = 0x00c9_0510;
        const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
        const SERIALIZABLE_LOAD_BINARY: u32 = 0x00c8_7650;
        const SERIALIZABLE_COPY_MEMBERS: u32 = 0x00c8_7600;
        const SERIALIZABLE_LINK_OBJECT: u32 = 0x00c8_7670;
        const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
        const SERIALIZABLE_DESTRUCT: u32 = 0x00c8_77b0;
        const SERIALIZABLE_GET_VIEWER_STRINGS: u32 = 0x00c8_78c0;
        const REF_OBJECT_SET_HK_OBJECT: u32 = 0x00c8_7c50;
        const REF_OBJECT_LINK: u32 = 0x00c8_7c90;
        const NI_OBJECT_IS_EQUAL: u32 = 0x00ba_87d0;
        const NI_OBJECT_REGISTER_STREAMABLES: u32 = 0x00a8_1fe0;
        const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
        const STREAM_BEFORE_LINKS: u32 = 0x00a6_3460;
        const STREAM_READ_LINK_IDS: u32 = 0x00a6_4670;
        const MAP_LOOKUP: u32 = 0x00a5_3c30;
        const CONSTRAINT_INSTANCE_CONSTRUCT: u32 = 0x00cf_3ea0;
        const WORLD_ADD: u32 = 0x00c6_b320;
        const WORLD_REMOVE: u32 = 0x00c6_8d50;
        const PROCESS_ENTITY_GUARD: u32 = 0x00a2_9680;
        const OSTREAM_CONSTRUCT: u32 = 0x00cc_0500;
        const OSTREAM_WRITE_TEXT: u32 = 0x00cc_01c0;
        const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;
        const REPORT_SINK: u32 = 0x0126_8360;
        const MOTOR1_CONSTRUCT: u32 = 0x00cf_4190;
        const MOTOR1_LOAD: u32 = 0x00cf_41c0;
        const MOTOR1_SAVE: u32 = 0x00cf_4260;
        const MOTOR2_CONSTRUCT: u32 = 0x00cf_43b0;
        const MOTOR2_LOAD: u32 = 0x00cf_4400;
        const MOTOR2_SAVE: u32 = 0x00cf_4490;
        const MOTOR3_CONSTRUCT: u32 = 0x00cf_45d0;
        const MOTOR3_LOAD: u32 = 0x00cf_4600;
        const MOTOR3_SAVE: u32 = 0x00cf_4670;
        const CONSTRAINT_TYPE_NAME: u32 = 0x00cf_4790;
        const VIEWER_STRING_INT: u32 = 0x00a7_d4d0;
        const VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
        const FORMAT_TEXT: u32 = 0x0040_6d00;
        const ARRAY_GROW: u32 = 0x0096_ad30;
        const ARRAY_SET_AT: u32 = 0x0096_ae90;

        /// An object with its own vtable of 0x100 bytes, the given `(byte offset, target)`
        /// slots set and the rest zero.
        fn slot_object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
            let vtable = e.mem.alloc(0x100);
            for (slot, target) in slots {
                e.mem.set_u32(vtable + *slot, *target);
            }
            let object = e.mem.alloc(0x400);
            e.mem.set_u32(object, vtable);
            object
        }

        /// Doubles that only answer 0, for every address given.
        fn quiet(e: &mut Engine, addrs: &[u32]) {
            for addr in addrs {
                e.register(*addr, nothing);
            }
        }

        /// The scope word at a recognisable value, and the reference doubles.
        fn reference_doubles(e: &mut Engine) {
            quiet(e, &[ADD_REFERENCE, REMOVE_REFERENCE]);
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
        }

        /// A constraint whose slot 0xB4 answers `cinfo + 4`, read from `this + 0x30`.
        fn constraint_with_cinfo(e: &mut Engine, cinfo: u32, extra: &[(u32, u32)]) -> u32 {
            let mut slots = vec![(0xb4, 0x0900_0001)];
            slots.extend_from_slice(extra);
            let this = slot_object(e, &slots);
            e.mem.set_u32(this + 0x30, cinfo);
            e.register(0x0900_0001, |e, a| answer(e.mem.u32(a[0] + 0x30) + 4));
            this
        }

        /// A stream whose reader (`+0x24C`) and writer (`+0x250`) objects keep a log: their
        /// function pointers at `+8` and `+0xC` are doubles that copy to or from a script.
        fn stream_fixture(e: &mut Engine) -> (u32, u32, u32) {
            let stream = slot_object(e, &[(0x30, 0x0900_0020)]);
            let reader = e.mem.alloc(0x20);
            let writer = e.mem.alloc(0x20);
            e.mem.set_u32(reader + 8, 0x0900_0021);
            e.mem.set_u32(writer + 0xc, 0x0900_0022);
            e.mem.set_u32(stream + 0x24c, reader);
            e.mem.set_u32(stream + 0x250, writer);
            quiet(e, &[0x0900_0020]);
            // Reads fill the destination from the reader's byte at +0x10 repeated; they
            // answer the size.
            e.register(0x0900_0021, |e, a| {
                let value = e.mem.u32(a[0] + 0x10);
                for i in 0..a[2] {
                    e.mem.set_u8(a[1] + i, (value >> (8 * i)) as u8);
                }
                answer(a[2])
            });
            // Writes append the source to the writer's log at +0x100.
            e.register(0x0900_0022, |e, a| {
                let at = e.mem.u32(a[0] + 0x14);
                for i in 0..a[2] {
                    let byte = e.mem.u8(a[1] + i);
                    e.mem.set_u8(a[0] + 0x100 + at + i, byte);
                }
                e.mem.set_u32(a[0] + 0x14, at + a[2]);
                answer(a[2])
            });
            (stream, reader, writer)
        }

        /// The memory router answering an allocator whose slot 4 allocates.
        fn route_allocation(e: &mut Engine) {
            let allocator = slot_object(e, &[(4, 0x0900_0024)]);
            e.register(0x0900_0024, |e, a| answer(e.mem.alloc(a[1])));
            let router = e.mem.alloc(0x40);
            e.mem.set_u32(router + 0x10, allocator);
            route_memory(e, router);
        }

        /// The `ProcessEntityB` fixture: `this` (slots 0xC8, 0xCC, 0xD0), the entity (slot
        /// 0x94 answering a world whose `+0x24` is 0x77), and the guard doubles.
        fn entity_fixture(e: &mut Engine) -> (u32, u32) {
            reference_doubles(e);
            let this = slot_object(
                e,
                &[
                    (0xc8, 0x0900_0011),
                    (0xcc, 0x0900_0012),
                    (0xd0, 0x0900_0013),
                ],
            );
            e.register(0x0900_0012, |e, a| answer(e.mem.u32(a[0] + 0x34)));
            e.register(0x0900_0013, |e, a| answer(e.mem.u32(a[0] + 0x30)));
            let world = e.mem.alloc(0x40);
            e.mem.set_u32(world + 0x24, 0x77);
            let entity = slot_object(e, &[(0x94, 0x0900_0014)]);
            e.register(0x0900_0014, |e, a| answer(e.mem.u32(a[0] + 0x30)));
            e.mem.set_u32(entity + 0x30, world);
            quiet(e, &[0x0900_0011, PROCESS_ENTITY_GUARD]);
            (this, entity)
        }

        #[test]
        fn destructor_sets_the_vtable_kills_counts_down_and_destructs() {
            Diff::new(entry!(
                0x00c8_9640,
                bhk_constraint::bhk_constraint_destructor(Ptr)
            ))
            .hk()
            .inputs(&[Input::Of(&[0])])
            .setup(|e, _| {
                e.map(CONSTRAINT_COUNT, 4);
                e.set_global(CONSTRAINT_COUNT, 3u32);
                quiet(e, &[SERIALIZABLE_KILL, SERIALIZABLE_DESTRUCT]);
                vec![e.mem.alloc(0x20)]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn load_binary_forwards_to_the_serializable_load() {
            Diff::new(entry!(
                0x00c8_96b0,
                bhk_constraint::bhk_constraint_load_binary(Ptr, u32)
            ))
            .hk()
            .inputs(&[Input::Of(&[0])])
            .setup(|e, _| {
                quiet(e, &[SERIALIZABLE_LOAD_BINARY]);
                vec![e.mem.alloc(0x20), 0x2000]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn is_equal_needs_the_base_and_both_virtual_answers() {
            Diff::new(entry!(
                0x00c8_96c0,
                bhk_constraint::bhk_constraint_is_equal(Ptr, Ptr) -> bool
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(|e, c| {
                e.register(NI_OBJECT_IS_EQUAL, |e, a| answer(e.mem.u32(a[0] + 0x40)));
                e.register(0x0900_0010, |e, a| answer(e.mem.u32(a[0] + 0x20)));
                e.register(0x0900_0011, |e, a| answer(e.mem.u32(a[0] + 0x24)));
                let make = |e: &mut Engine, base: u32, first: u32, second: u32| {
                    let o = slot_object(e, &[(0xcc, 0x0900_0010), (0xd0, 0x0900_0011)]);
                    e.mem.set_u32(o + 0x40, base);
                    e.mem.set_u32(o + 0x20, first);
                    e.mem.set_u32(o + 0x24, second);
                    o
                };
                let a = make(e, 1, 5, 6);
                let b = make(e, 1, 5, 6);
                let third = make(e, 1, 5, 7);
                let fourth = make(e, 1, 4, 6);
                let no_base = make(e, 0, 5, 6);
                match c.word(0) {
                    0 => vec![a, b],
                    1 => vec![a, third],
                    2 => vec![a, fourth],
                    _ => vec![no_base, b],
                }
            })
            .run()
            .assert_same();
        }

        #[test]
        fn unmark_read_forwards_the_words_to_slot_0x94() {
            Diff::new((0x00c8_9720, bhk_constraint::unmark_read_entry as AbiFn))
                .hk()
                .inputs(&[Input::Of(&[0]), Input::Word])
                .setup(|e, c| {
                    let this = slot_object(e, &[(0x94, 0x0900_5000)]);
                    e.register(0x0900_5000, |_, a| {
                        answer(a.iter().fold(0u32, |sum, w| sum.wrapping_add(*w)))
                    });
                    vec![this, c.word(1)]
                })
                .run()
                .assert_same();
        }

        #[test]
        fn copy_members_replaces_the_cinfo_entities_with_their_clones() {
            Diff::new(entry!(
                0x00c8_9730,
                bhk_constraint::bhk_constraint_copy_members(Ptr, u32, u32)
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
            .setup(|e, c| {
                let cinfo = slot_object(e, &[(4, 0x0900_0002)]);
                let this = constraint_with_cinfo(e, cinfo, &[]);
                // Entities A and B, each owned by a bhk object; B's owner clones itself on a
                // miss.
                let hk_a = e.mem.alloc(0x20);
                let hk_b = e.mem.alloc(0x20);
                let clone_a = e.mem.alloc(0x20);
                e.mem.set_u32(clone_a + 8, hk_a);
                let clone_b = e.mem.alloc(0x20);
                e.mem.set_u32(clone_b + 8, hk_b);
                let owner_a = e.mem.alloc(0x20);
                let owner_b = slot_object(e, &[(0x48, 0x0900_0003)]);
                e.mem.set_u32(owner_b + 0x30, clone_b);
                let entity_a = e.mem.alloc(0x20);
                e.mem.set_u32(entity_a + 0xc, owner_a);
                let entity_b = e.mem.alloc(0x20);
                e.mem.set_u32(entity_b + 0xc, owner_b);
                let entity_a = if c.word(0) == 3 { 0 } else { entity_a };
                e.mem.set_u32(cinfo + 0xc, entity_a);
                e.mem.set_u32(cinfo + 0x10, entity_b);
                quiet(e, &[0x0900_0002, SERIALIZABLE_COPY_MEMBERS]);
                e.register(0x0900_0003, |e, a| answer(e.mem.u32(a[0] + 0x30)));
                // The map: owner A is found (with a null clone in one case), misses in
                // another; owner B is never in it.
                let map = e.mem.alloc(0x20);
                if c.word(0) != 4 {
                    e.mem.set_u32(map + 4, owner_a);
                    e.mem
                        .set_u32(map + 8, if c.word(0) == 2 { 0 } else { clone_a });
                }
                e.register(MAP_LOOKUP, |e, a| {
                    let found = e.mem.u32(a[0] + 4) == a[1];
                    if found {
                        let clone = e.mem.u32(a[0] + 8);
                        e.mem.set_u32(a[2], clone);
                    }
                    Ret {
                        eax: u32::from(found),
                        ..Ret::default()
                    }
                });
                let process = e.mem.alloc(0x40);
                e.mem.set_u32(process, map);
                e.mem.set_f32(
                    process + 0x10,
                    match c.word(0) {
                        1 => 1.0,
                        2 => f32::NAN,
                        _ => 2.0,
                    },
                );
                vec![this, 0x7777, process]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn load_c_info_loads_clears_and_calls_slot_0xa8() {
            Diff::new(entry!(
                0x00c8_9810,
                bhk_constraint::bhk_constraint_load_c_info(Ptr, u32) -> i32
            ))
            .hk()
            .inputs(&[Input::Of(&[0])])
            .setup(|e, _| {
                let cinfo = slot_object(e, &[(8, 0x0900_0002)]);
                let data = e.mem.alloc(0x20);
                e.mem.set_u32(data + 8, 0x99);
                e.mem.set_u32(cinfo + 4, data);
                let this = constraint_with_cinfo(e, cinfo, &[(0xa8, 0x0900_0004)]);
                quiet(e, &[0x0900_0002]);
                e.register(0x0900_0004, |_, _| 7u32.into_ret());
                vec![this, 0x4242]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn link_object_sets_the_entities_only_when_the_first_exists() {
            Diff::new(entry!(
                0x00c8_9860,
                bhk_constraint::bhk_constraint_link_object(Ptr, u32)
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                let cinfo = e.mem.alloc(0x20);
                let this = constraint_with_cinfo(e, cinfo, &[]);
                let first = e.mem.alloc(0x20);
                e.mem.set_u32(first + 8, 0xaaa);
                let second = e.mem.alloc(0x20);
                e.mem.set_u32(second + 8, 0xbbb);
                quiet(e, &[STREAM_BEFORE_LINKS, SERIALIZABLE_LINK_OBJECT]);
                let mut queue = match c.word(0) {
                    0 => vec![second, first],
                    1 => vec![0, first],
                    _ => vec![second, 0],
                };
                e.register_double(STREAM_GET_OBJECT_FROM_LINK_ID, move |_, _| {
                    answer(queue.pop().unwrap())
                });
                vec![this, 0x5000]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn register_streamables_registers_the_owner_then_the_base() {
            Diff::new(entry!(
                0x00c8_98e0,
                bhk_constraint::bhk_constraint_register_streamables(Ptr, u32) -> u32
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                let owner_target = slot_object(e, &[(0x54, 0x0900_0005)]);
                let first = e.mem.alloc(0x20);
                e.mem
                    .set_u32(first + 0xc, if c.word(0) == 1 { 0 } else { owner_target });
                let this = slot_object(e, &[(0xd0, 0x0900_0006)]);
                e.mem
                    .set_u32(this + 0x30, if c.word(0) == 2 { 0 } else { first });
                e.register(0x0900_0006, |e, a| answer(e.mem.u32(a[0] + 0x30)));
                quiet(e, &[0x0900_0005]);
                e.register(NI_OBJECT_REGISTER_STREAMABLES, |_, _| 1u32.into_ret());
                vec![this, 0x6000]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn save_binary_calls_the_cinfo_slot_3() {
            Diff::new(entry!(
                0x00c8_9920,
                bhk_constraint::bhk_constraint_save_binary(Ptr, u32)
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .expect_stops(|c| c.word(0) == 1)
            .setup(|e, c| {
                let cinfo = slot_object(e, &[(0xc, 0x0900_0002)]);
                let this = constraint_with_cinfo(e, if c.word(0) == 0 { cinfo } else { 0 }, &[]);
                quiet(e, &[0x0900_0002]);
                vec![this, 0x7000]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn get_viewer_strings_runs_base_cinfo_and_slot_0xa4() {
            Diff::new(entry!(
                0x00c8_9960,
                bhk_constraint::bhk_constraint_get_viewer_strings(Ptr, u32)
            ))
            .hk()
            .inputs(&[Input::Of(&[0])])
            .setup(|e, _| {
                let cinfo = slot_object(e, &[(0x14, 0x0900_0002)]);
                let this = constraint_with_cinfo(e, cinfo, &[(0xa4, 0x0900_0004)]);
                quiet(
                    e,
                    &[0x0900_0002, 0x0900_0004, SERIALIZABLE_GET_VIEWER_STRINGS],
                );
                vec![this, 0x8000]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn entity_a_getter_reads_the_havok_constraint() {
            Diff::new(entry!(
                0x00c8_99b0,
                bhk_constraint::bhk_constraint_gethk_entity_a(
                    Ptr<bhk_constraint::BhkConstraint>,
                ) -> u32
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                let this: Ptr<bhk_constraint::BhkConstraint> = e.new_object();
                if c.word(0) == 1 {
                    let instance = e.mem.alloc(0x40);
                    e.mem.set_u32(instance + 0x14, 0xa1);
                    e.set(
                        this,
                        bhk_constraint::BhkConstraint::phkObject,
                        Ptr::new(instance),
                    );
                }
                vec![this.addr()]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn entity_b_getter_reads_the_havok_constraint() {
            Diff::new(entry!(
                0x00c8_99c0,
                bhk_constraint::bhk_constraint_gethk_entity_b(
                    Ptr<bhk_constraint::BhkConstraint>,
                ) -> u32
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                let this: Ptr<bhk_constraint::BhkConstraint> = e.new_object();
                if c.word(0) == 1 {
                    let instance = e.mem.alloc(0x40);
                    e.mem.set_u32(instance + 0x18, 0xb2);
                    e.set(
                        this,
                        bhk_constraint::BhkConstraint::phkObject,
                        Ptr::new(instance),
                    );
                }
                vec![this.addr()]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn link_stores_this_by_the_low_byte_then_jumps_to_the_base() {
            Diff::new(entry!(
                0x00c8_99d0,
                bhk_constraint::bhk_constraint_link(Ptr, u32)
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(|e, c| {
                quiet(e, &[REF_OBJECT_LINK]);
                let this = e.mem.alloc(0x40);
                let instance = e.mem.alloc(0x40);
                if c.word(0) != 3 {
                    e.mem.set_u32(this + 8, instance);
                }
                let flag = match c.word(0) {
                    0 => 0x100,
                    1 => 0x101,
                    _ => 1,
                };
                vec![if c.word(0) == 2 { 0 } else { this }, flag]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn gethk_world_follows_slot_0xcc_to_its_havok_object() {
            Diff::new(entry!(
                0x00c8_9a00,
                bhk_constraint::bhk_constraint_gethk_world(
                    Ptr<bhk_constraint::BhkConstraint>,
                ) -> u32
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(|e, c| {
                let owner = e.mem.alloc(0x20);
                e.mem.set_u32(owner + 8, 0xcafe);
                let this = slot_object(e, &[(0xcc, 0x0900_0007)]);
                e.register(0x0900_0007, |e, a| answer(e.mem.u32(a[0] + 0x30)));
                e.mem
                    .set_u32(this + 0x30, if c.word(0) == 3 { 0 } else { owner });
                let this: Ptr<bhk_constraint::BhkConstraint> = Ptr::new(this);
                match c.word(0) {
                    0 => {}
                    1 => {
                        let instance = e.mem.alloc(0x20);
                        e.set(
                            this,
                            bhk_constraint::BhkConstraint::phkObject,
                            Ptr::new(instance),
                        );
                    }
                    _ => {
                        let instance = e.mem.alloc(0x20);
                        e.mem.set_u32(instance + 8, 1);
                        e.set(
                            this,
                            bhk_constraint::BhkConstraint::phkObject,
                            Ptr::new(instance),
                        );
                    }
                }
                vec![this.addr()]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn add_moves_the_constraint_into_a_different_world() {
            Diff::new(entry!(
                0x00c8_9a30,
                bhk_constraint::bhk_constraint_add(Ptr, Ptr) -> bool
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(|e, c| {
                let vt = [
                    (0x94, 0x0900_0008),
                    (0xa0, 0x0900_0009),
                    (0xd4, 0x0900_000a),
                ];
                let this = slot_object(e, &vt);
                let world = slot_object(e, &vt);
                e.register(0x0900_0008, |e, a| answer(e.mem.u32(a[0] + 0x30)));
                quiet(e, &[0x0900_0009, 0x0900_000a, WORLD_ADD]);
                let instance = e.mem.alloc(0x20);
                if c.word(0) != 3 {
                    e.mem.set_u32(this + 8, instance);
                }
                e.mem
                    .set_u32(this + 0x30, if c.word(0) == 2 { 0x222 } else { 0x111 });
                e.mem.set_u32(
                    world + 0x30,
                    match c.word(0) {
                        1 => 0x111,
                        _ => 0x222,
                    },
                );
                vec![this, if c.word(0) == 1 { 0 } else { world }]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn set_data_swaps_the_data_with_references() {
            Diff::new(entry!(
                0x00c8_9ac0,
                bhk_constraint::hk_constraint_cinfo_set_data(
                    Ptr<bhk_constraint::HkConstraintCinfo>,
                    Ptr,
                )
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(|e, c| {
                reference_doubles(e);
                let cinfo: Ptr<bhk_constraint::HkConstraintCinfo> = e.new_object();
                if c.word(0) & 1 != 0 {
                    let old_data = e.mem.alloc(0x20);
                    e.mem.set_u32(old_data + 8, 0x55);
                    e.set(
                        cinfo,
                        bhk_constraint::HkConstraintCinfo::pData,
                        Ptr::new(old_data),
                    );
                }
                let new_data = if c.word(0) < 2 { e.mem.alloc(0x20) } else { 0 };
                vec![cinfo.addr(), new_data]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn set_entity_a_swaps_the_word_at_0x14() {
            Diff::new(entry!(
                0x00c8_9b60,
                bhk_constraint::ahkp_constraint_instance_set_entity_a(Ptr, Ptr)
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(|e, c| {
                reference_doubles(e);
                let instance = e.mem.alloc(0x40);
                if c.word(0) & 1 != 0 {
                    e.mem.set_u32(instance + 0x14, 0xa0);
                }
                let entity = if c.word(0) < 2 { 0xa1 } else { 0 };
                vec![instance, entity]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn set_entity_b_swaps_the_word_at_0x18() {
            Diff::new(entry!(
                0x00c8_9bf0,
                bhk_constraint::ahkp_constraint_instance_set_entity_b(Ptr, Ptr)
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(|e, c| {
                reference_doubles(e);
                let instance = e.mem.alloc(0x40);
                if c.word(0) & 1 != 0 {
                    e.mem.set_u32(instance + 0x18, 0xb0);
                }
                let entity = if c.word(0) < 2 { 0xb1 } else { 0 };
                vec![instance, entity]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn copy_cinfo_copies_or_clears() {
            Diff::new(entry!(
                0x00c8_9c80,
                bhk_constraint::bhk_constraint_copy_cinfo(
                    Ptr,
                    Ptr<bhk_constraint::HkConstraintCinfo>,
                )
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                reference_doubles(e);
                let this = e.mem.alloc(0x20);
                let cinfo: Ptr<bhk_constraint::HkConstraintCinfo> = e.new_object();
                e.mem.set_u32(cinfo.addr() + 8, 0xffff);
                if c.word(0) == 0 {
                    let instance = e.mem.alloc(0x40);
                    let data = e.mem.alloc(0x20);
                    e.mem.set_u32(this + 8, instance);
                    e.mem.set_u32(instance + 0xc, data);
                    e.mem.set_u32(instance + 0x14, 0xa1);
                    e.mem.set_u32(instance + 0x18, 0xb2);
                    e.mem.set_u32(instance + 0x1c, 0x1234_5603);
                }
                vec![this, cinfo.addr()]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn set_entity_a_forwards_to_the_havok_constraint() {
            Diff::new(entry!(
                0x00c8_9cd0,
                bhk_constraint::bhk_constraint_set_entity_a(Ptr, Ptr)
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                reference_doubles(e);
                let this = e.mem.alloc(0x20);
                if c.word(0) != 1 {
                    let instance = e.mem.alloc(0x40);
                    e.mem.set_u32(this + 8, instance);
                }
                vec![if c.word(0) == 2 { 0 } else { this }, 0x11]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn set_entity_b_forwards_to_the_havok_constraint() {
            Diff::new(entry!(
                0x00c8_9cf0,
                bhk_constraint::bhk_constraint_set_entity_b(Ptr, Ptr)
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                reference_doubles(e);
                let this = e.mem.alloc(0x20);
                if c.word(0) != 1 {
                    let instance = e.mem.alloc(0x40);
                    e.mem.set_u32(this + 8, instance);
                }
                vec![if c.word(0) == 2 { 0 } else { this }, 0x22]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn sethk_object_brackets_the_old_object_with_a_use_count() {
            Diff::new(entry!(
                0x00c8_9d10,
                bhk_constraint::bhk_constraint_sethk_object(Ptr, Ptr)
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                reference_doubles(e);
                quiet(e, &[REF_OBJECT_SET_HK_OBJECT]);
                let holder = e.mem.alloc(0x100);
                e.mem.set_u32(holder + 0x94, 5);
                let entity = e.mem.alloc(0x20);
                e.mem.set_u32(entity + 8, holder);
                let hk = slot_object(e, &[(0x10, 0x0900_000b)]);
                let current = e.mem.alloc(0x40);
                e.mem.set_u32(current + 8, hk);
                e.mem.set_u32(current + 0x14, entity);
                e.register(0x0900_000b, |e, a| {
                    // During the call the use count is one higher.
                    let holder = e.mem.u32(e.mem.u32(a[1] + 0x14) + 8);
                    let count = e.mem.u32(holder + 0x94);
                    e.mem.set_u32(a[1] + 0x38, count);
                    Ret::default()
                });
                let this = e.mem.alloc(0x20);
                if c.word(0) != 2 {
                    e.mem.set_u32(this + 8, current);
                }
                let object = if c.word(0) == 1 { current } else { 0x1234 };
                vec![this, object]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn init_builds_the_constraint_instance_from_the_cinfo() {
            Diff::new(entry!(
                0x00c8_9dd0,
                bhk_constraint::bhk_constraint_init(Ptr, u32)
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .expect_stops(|c| c.word(0) == 1)
            .setup(|e, c| {
                reference_doubles(e);
                route_allocation(e);
                e.register(CONSTRAINT_INSTANCE_CONSTRUCT, |_, a| answer(a[0]));
                let this = slot_object(e, &[(0x8c, 0x0900_000d), (0xbc, 0x0900_000e)]);
                quiet(e, &[0x0900_000d, 0x0900_000e]);
                let cinfo = e.mem.alloc(0x20);
                e.mem.set_u32(cinfo + 4, 0xda7a);
                e.mem.set_u32(cinfo + 8, 3);
                e.mem.set_u32(cinfo + 0xc, 0xe1);
                e.mem.set_u32(cinfo + 0x10, 0xe2);
                vec![this, if c.word(0) == 0 { cinfo + 4 } else { 0 }]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn remove_takes_the_constraint_out_of_the_havok_world() {
            Diff::new(entry!(
                0x00c8_9ec0,
                bhk_constraint::bhk_constraint_remove(Ptr) -> u8
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                reference_doubles(e);
                quiet(e, &[0x0900_0010]);
                let this = slot_object(e, &[(0x94, 0x0900_000f), (0xd4, 0x0900_0010)]);
                e.register(0x0900_000f, |e, a| answer(e.mem.u32(a[0] + 0x30)));
                e.register(WORLD_REMOVE, |_, _| answer(1));
                let world = e.mem.alloc(0x400);
                if c.word(0) == 0 {
                    e.mem.set_u32(world + 0x350, 0xbeef);
                }
                e.mem.set_u32(this + 0x30, world);
                e.mem.set_u32(this + 8, 0x1c1c);
                vec![this]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn process_entity_b_without_the_flag_compares_the_names() {
            Diff::new(entry!(
                0x00c8_9f90,
                bhk_constraint::bhk_constraint_process_entity_b(Ptr, Ptr, bool) -> bool
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                let (this, entity) = entity_fixture(e);
                e.mem
                    .set_u32(this + 0x30, if c.word(0) == 0 { 0x77 } else { 0x78 });
                vec![this, entity, 0]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn process_entity_b_with_the_flag_and_no_linked_object_answers_true() {
            Diff::new(entry!(
                0x00c8_9f90,
                bhk_constraint::bhk_constraint_process_entity_b(Ptr, Ptr, bool) -> bool
            ))
            .hk()
            .inputs(&[Input::Of(&[0])])
            .setup(|e, _| {
                let (this, entity) = entity_fixture(e);
                vec![this, entity, 1]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn process_entity_b_with_the_flag_repairs_flags_and_reports_through_the_sink() {
            Diff::new(entry!(
                0x00c8_9f90,
                bhk_constraint::bhk_constraint_process_entity_b(Ptr, Ptr, bool) -> bool
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                let (this, entity) = entity_fixture(e);
                // current -> linked (slots 0x94, 0x9C and 0xC8 live on linked) -> hk object.
                let linked = slot_object(
                    e,
                    &[
                        (0x94, 0x0900_0015),
                        (0x9c, 0x0900_0016),
                        (0xc8, 0x0900_0017),
                    ],
                );
                quiet(e, &[0x0900_0015, 0x0900_0016, 0x0900_0017]);
                let hk = e.mem.alloc(0x20);
                e.mem.set_u32(linked + 8, hk);
                let current = e.mem.alloc(0x40);
                e.mem.set_u32(current + 0xc, linked);
                e.mem.set_u32(current + 0x2c, 0xabcd_1234);
                e.mem.set_u32(this + 0x30, current);
                let donor = e.mem.alloc(0x40);
                e.mem.set_u32(donor + 0x2c, 0x5678_9abc);
                e.mem.set_u32(this + 0x34, donor);
                // The report machinery.
                quiet(
                    e,
                    &[OSTREAM_CONSTRUCT, OSTREAM_WRITE_TEXT, OSTREAM_DESTRUCT],
                );
                let sink = slot_object(e, &[(0xc, 0x0900_0018)]);
                quiet(e, &[0x0900_0018]);
                e.map(REPORT_SINK, 4);
                e.set_global(REPORT_SINK, sink);
                if c.word(0) == 1 {
                    // The Havok object has a nonzero +8: the flags are kept; entity +0x18
                    // set: stop.
                    e.mem.set_u32(hk + 8, 1);
                    e.mem.set_u32(entity + 0x18, 1);
                }
                vec![this, entity, 1]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn clone_data_sets_the_data_and_releases_it_once() {
            Diff::new(entry!(
                0x00c8_a1b0,
                bhk_constraint::hk_constraint_cinfo_clone_data(
                    Ptr<bhk_constraint::HkConstraintCinfo>,
                    Ptr,
                    u32,
                )
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                reference_doubles(e);
                let cinfo: Ptr<bhk_constraint::HkConstraintCinfo> = e.new_object();
                let data = if c.word(0) == 0 { e.mem.alloc(0x20) } else { 0 };
                vec![cinfo.addr(), data, 0xdead]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn cinfo_load_binary_reads_the_priority_through_the_reader() {
            Diff::new(entry!(
                0x00c8_a230,
                bhk_constraint::hk_constraint_cinfo_load_binary(
                    Ptr<bhk_constraint::HkConstraintCinfo>,
                    u32,
                )
            ))
            .hk()
            .inputs(&[Input::Of(&[0])])
            .setup(|e, _| {
                let (stream, reader, _) = stream_fixture(e);
                quiet(e, &[STREAM_READ_LINK_IDS]);
                let cinfo = slot_object(e, &[(0x10, 0x0900_0023)]);
                quiet(e, &[0x0900_0023]);
                e.mem.set_u32(reader + 0x10, 0x0102_0304);
                vec![cinfo, stream]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn cinfo_save_binary_writes_version_entities_data_and_priority() {
            Diff::new(entry!(
                0x00c8_a280,
                bhk_constraint::hk_constraint_cinfo_save_binary(
                    Ptr<bhk_constraint::HkConstraintCinfo>,
                    u32,
                )
            ))
            .hk()
            .inputs(&[Input::Of(&[0])])
            .setup(|e, _| {
                let (stream, _, _) = stream_fixture(e);
                let cinfo = slot_object(e, &[(0x10, 0x0900_0023)]);
                quiet(e, &[0x0900_0023]);
                let entity_a = e.mem.alloc(0x20);
                e.mem.set_u32(entity_a + 0xc, 0xaa);
                e.mem.set_u32(cinfo + 0xc, entity_a);
                e.mem.set_u32(cinfo + 8, 0x0a0b_0c0d);
                vec![cinfo, stream]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn motor_loader_builds_the_motor_of_the_byte_read() {
            Diff::new(entry!(
                0x00c8_a330,
                bhk_constraint::fn_00c8a330(u32, u32) -> u32
            ))
            .hk()
            .inputs(&[Input::Of(&[1, 2, 3, 4])])
            .setup(|e, c| {
                reference_doubles(e);
                let (stream, reader, _) = stream_fixture(e);
                route_allocation(e);
                for construct in [MOTOR1_CONSTRUCT, MOTOR2_CONSTRUCT, MOTOR3_CONSTRUCT] {
                    e.register(construct, |_, a| answer(a[0]));
                }
                quiet(e, &[MOTOR1_LOAD, MOTOR2_LOAD, MOTOR3_LOAD]);
                e.mem.set_u32(reader + 0x10, c.word(0));
                vec![0, stream]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn save_motor_writes_the_type_byte_and_the_motor() {
            Diff::new(entry!(
                0x00c8_a4b0,
                bhk_constraint::hk_constraint_cinfo_save_motor(Ptr, u32)
            ))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2, 3, 9])])
            .setup(|e, c| {
                let (stream, _, _) = stream_fixture(e);
                quiet(e, &[MOTOR1_SAVE, MOTOR2_SAVE, MOTOR3_SAVE]);
                let motor = if c.word(0) == 0 {
                    0
                } else {
                    let motor = e.mem.alloc(0x40);
                    e.mem.set_u8(motor + 8, c.word(0) as u8);
                    motor
                };
                vec![motor, stream]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn viewer_strings_list_the_type_entities_and_priority() {
            Diff::new(entry!(
                0x00c8_a560,
                bhk_constraint::hk_constraint_cinfo_get_viewer_strings(
                    Ptr<bhk_constraint::HkConstraintCinfo>,
                    u32,
                )
            ))
            .goes_by_address(&[0x00cf_4790])
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                reference_doubles(e);
                let data = slot_object(e, &[(0x20, 0x0900_0025)]);
                e.register(0x0900_0025, |_, _| answer(0x5151));
                e.register(CONSTRAINT_TYPE_NAME, |_, a| answer(0x6000 + a[0]));
                e.register(VIEWER_STRING_TEXT, |_, a| answer(a[0] ^ a[1]));
                e.register(VIEWER_STRING_INT, |_, a| answer(a[0] + a[1]));
                quiet(e, &[FORMAT_TEXT, ARRAY_GROW]);
                e.register(ARRAY_SET_AT, |e, a| {
                    // The list is a log: store the value at the index in the array at +0x100.
                    let value = e.mem.u32(a[2]);
                    e.mem.set_u32(a[0] + 0x100 + 4 * a[1], value);
                    e.mem.set_u16(a[0] + 0xa, a[1] as u16 + 1);
                    Ret::default()
                });
                let list = e.mem.alloc(0x200);
                e.mem.set_u16(list + 8, 2);
                e.mem.set_u16(list + 0xe, 3);
                let cinfo: Ptr<bhk_constraint::HkConstraintCinfo> = e.new_object();
                if c.word(0) == 0 {
                    e.set(
                        cinfo,
                        bhk_constraint::HkConstraintCinfo::pData,
                        Ptr::new(data),
                    );
                }
                e.set(cinfo, bhk_constraint::HkConstraintCinfo::ePriority, 7);
                e.mem.set_u32(cinfo.addr() + 0xc, 0xe1);
                e.mem.set_u32(cinfo.addr() + 0x10, 0xe2);
                vec![cinfo.addr(), list]
            })
            .run()
            .assert_same();
        }
    }
}
