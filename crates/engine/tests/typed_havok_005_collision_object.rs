//! The differential tests of the havok-005 functions (the `engine_typed::havok` family) of
//! `bhkCollisionObject`: the binary jumps, the object factory, the velocity clearing, the
//! clone, the Havok-to-scene transform, the velocity getter, the motion type setter and the
//! viewer strings, each native version against its translation on the same memory and inputs.
//!
//! Where a test names the family, family callees run for real; where it does not, every callee
//! is doubled and the addresses the native code reaches with `typed_call!` are listed in
//! `goes_by_address`.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};

fn answer(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

mod collision_object {
    use super::*;
    use engine_typed::havok::collision_object as co;

    const BASE_CONSTRUCT: u32 = 0x00c6_b910;
    const COPY_MEMBERS: u32 = 0x00c6_ba30;
    const BASE_ADD_VIEWER_STRINGS: u32 = 0x00c6_c430;
    const OPERATOR_NEW: u32 = 0x00aa_13e0;
    const NO_EFFECT: u32 = 0x00a2_9680;
    const NODE_UPDATE: u32 = 0x00a6_8bf0;
    const SET_LINEAR_VELOCITY_OBJECT: u32 = 0x0056_16d0;
    const SET_ANGULAR_VELOCITY_OBJECT: u32 = 0x0056_1800;
    const GET_LINEAR_VELOCITY: u32 = 0x0056_0d80;
    const GET_ANGULAR_VELOCITY: u32 = 0x0056_0e10;
    const SET_LINEAR_VELOCITY: u32 = 0x0056_1690;
    const SET_ANGULAR_VELOCITY: u32 = 0x0056_17c0;
    const BODY_GET_ROTATION: u32 = 0x0056_0c20;
    const BODY_GET_TRANSLATION: u32 = 0x0056_0bc0;
    const QUATERNION_TO_MATRIX: u32 = 0x004f_0180;
    const QUATERNION_FROM_ROTATION: u32 = 0x00a6_df40;
    const POSITION_TO_VECTOR: u32 = 0x004a_3e00;
    const VECTOR_TO_POINT: u32 = 0x0045_8620;
    const NORMALIZE_QUATERNION: u32 = 0x0056_11c0;
    const OBJECT_TEST: u32 = 0x0047_b470;
    const MOTION_TYPE_TEST: u32 = 0x00c8_cce0;
    const BODY_WORD: u32 = 0x0051_7630;
    const ACTIVATE: u32 = 0x00c9_c1d0;
    const DYNAMIC_CAST: u32 = 0x0065_3290;
    const LOCK: u32 = 0x0126_7b80;
    const LOCK_ACQUIRE: u32 = 0x0040_fbf0;
    const ZERO_VECTOR: u32 = 0x0126_7e30;
    const VELOCITY_EPSILON: u32 = 0x0101_7d00;
    const ABS_MASK: u32 = 0x0101_7d10;
    const DEFAULT_VELOCITY: u32 = 0x011f_426c;
    const GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const GET_VIEWER_STRING_OF_BOOL: u32 = 0x00a7_d370;
    const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
    const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
    const COLLISION_OBJECT_RTTI: u32 = 0x0120_43f8;
    const SCOPE_WORD: u32 = 0x2b4;

    fn object_with_slots(e: &mut Engine, vtable: u32, size: u32, slots: &[(u32, u32)]) -> u32 {
        let mut table = vec![0u32; 0x100];
        for (offset, target) in slots {
            table[(*offset / 4) as usize] = *target;
        }
        e.put_vtable(vtable, &table);
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, vtable);
        object
    }

    #[test]
    fn load_binary_jumps_forward() {
        Diff::new(entry!(
            0x00c6_5800,
            co::bhk_collision_object_load_binary(Ptr, Ptr)
        ))
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            e.register(0x00c6_c330, nothing);
            vec![e.mem.alloc(0x14), e.mem.alloc(0x300)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn link_object_jumps_forward() {
        Diff::new(entry!(
            0x00c6_5810,
            co::bhk_collision_object_link_object(Ptr, Ptr)
        ))
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            e.register(0x00c6_bb70, nothing);
            vec![e.mem.alloc(0x14), e.mem.alloc(0x300)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn save_binary_jumps_forward() {
        Diff::new(entry!(
            0x00c6_5820,
            co::bhk_collision_object_save_binary(Ptr, Ptr)
        ))
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            e.register(0x00c6_c380, nothing);
            vec![e.mem.alloc(0x14), e.mem.alloc(0x300)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn register_streamables_and_is_equal_forward_to_their_targets() {
        Diff::new(entry!(
            0x00c8_7fa0,
            co::bhk_collision_object_register_streamables(Ptr, Ptr) -> u8
        ))
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            e.register(0x00c6_b730, |_, _| answer(1));
            vec![e.mem.alloc(0x14), e.mem.alloc(0x300)]
        })
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00c8_7fb0,
            co::bhk_collision_object_is_equal(Ptr, Ptr) -> u8
        ))
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            e.register(0x00c6_b760, |_, _| answer(1));
            vec![e.mem.alloc(0x14), e.mem.alloc(0x14)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn factory_allocates_and_constructs_or_answers_zero() {
        Diff::new(entry!(0x00c6_5830, co::fn_00c65830() -> Ptr))
            .family_with_doubles(&engine_typed::havok::HAVOK)
            .inputs(&[Input::Of(&[0u32, 1])])
            .setup(|e, c| {
                let block = e.mem.alloc(0x14);
                let succeeds = c.word(0) != 0;
                e.register_double(OPERATOR_NEW, move |_, _| {
                    answer(if succeeds { block } else { 0 })
                });
                e.register(BASE_CONSTRUCT, nothing);
                vec![]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn clear_velocities_zeroes_what_is_not_within_the_epsilon() {
        Diff::new(entry!(
            0x00c6_58c0,
            co::bhk_collision_object_clear_velocities(Ptr<co::BhkCollisionObject>)
        ))
        .inputs(&[Input::Of(&[0u32, 1, 2, 3, 4])])
        .goes_by_address(&[SET_LINEAR_VELOCITY_OBJECT, SET_ANGULAR_VELOCITY_OBJECT])
        .setup(|e, c| {
            let scenario = c.word(0);
            e.map(ZERO_VECTOR, 0x10);
            e.map(VELOCITY_EPSILON, 4);
            e.mem.set_f32(VELOCITY_EPSILON, 0.01);
            e.map(ABS_MASK, 0x10);
            for lane in 0..4u32 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            e.register(NO_EFFECT, nothing);
            e.register(SET_LINEAR_VELOCITY_OBJECT, nothing);
            e.register(SET_ANGULAR_VELOCITY_OBJECT, nothing);
            let this = e.mem.alloc(0x14);
            if scenario == 4 {
                vec![this]
            } else {
                let body = e.mem.alloc(0x20);
                e.mem.set_u32(this + 0x10, body);
                let hk = e.mem.alloc(0x220);
                e.mem.set_u32(body + 8, hk);
                if scenario == 1 || scenario == 3 {
                    e.mem.set_f32(hk + 0x1b0, 5.0);
                }
                if scenario == 2 || scenario == 3 {
                    e.mem.set_f32(hk + 0x1c0, f32::NAN);
                }
                vec![this]
            }
        })
        .run()
        .assert_same();
    }

    #[test]
    fn create_clone_copies_members_into_a_new_object() {
        Diff::new(entry!(
            0x00c6_59d0,
            co::bhk_collision_object_create_clone(Ptr<co::BhkCollisionObject>, Ptr) -> Ptr
        ))
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[0u32, 1]), Input::Word])
        .setup(|e, c| {
            let block = e.mem.alloc(0x14);
            let succeeds = c.word(0) != 0;
            e.register_double(OPERATOR_NEW, move |_, _| {
                answer(if succeeds { block } else { 0 })
            });
            e.register(BASE_CONSTRUCT, nothing);
            e.register(COPY_MEMBERS, nothing);
            vec![e.mem.alloc(0x14), c.word(1)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_to_ni_transform_builds_the_transform_or_updates_the_node() {
        Diff::new(entry!(
            0x00c6_5a80,
            co::bhk_collision_object_hk_to_ni_transform(Ptr<co::BhkCollisionObject>)
        ))
        .inputs(&[Input::Of(&[0u32, 1, 2])])
        .local_at(0x0900_00b8, 1, 0x34)
        .setup(|e, c| {
            let scenario = c.word(0);
            e.register(NODE_UPDATE, nothing);
            e.register(BODY_GET_ROTATION, nothing);
            e.register(QUATERNION_TO_MATRIX, nothing);
            e.register(BODY_GET_TRANSLATION, nothing);
            let this = object_with_slots(e, 0x0200_0000, 0x14, &[(0xb8, 0x0900_00b8)]);
            e.register(0x0900_00b8, nothing);
            if scenario != 2 {
                let body = e.mem.alloc(0x20);
                e.mem.set_u32(this + 0x10, body);
                if scenario != 1 {
                    let hk = e.mem.alloc(0x220);
                    e.mem.set_u32(body + 8, hk);
                    e.mem.set_u8(hk + 0xe8, if scenario == 0 { 5 } else { 2 });
                    e.mem.set_u32(hk + 8, 0x7777);
                }
                let node = e.mem.alloc(0x120);
                e.mem.set_u32(this + 8, node);
            }
            vec![this]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn get_velocity_answers_the_havok_object_velocity_or_the_default() {
        Diff::new(entry!(
            0x00c6_5ef0,
            co::bhk_collision_object_get_velocity(Ptr<co::BhkCollisionObject>, Ptr) -> Ptr
        ))
        .inputs(&[Input::Of(&[0u32, 1, 2])])
        .setup(|e, c| {
            let scenario = c.word(0);
            e.map(ZERO_VECTOR, 0x10);
            e.map(DEFAULT_VELOCITY, 0x10);
            for word in 0..3 {
                e.mem.set_u32(DEFAULT_VELOCITY + 4 * word, 0x7000 + word);
            }
            e.register(VECTOR_TO_POINT, nothing);
            let this = e.mem.alloc(0x14);
            if scenario != 2 {
                let body = e.mem.alloc(0x20);
                e.mem.set_u32(this + 0x10, body);
                if scenario == 1 {
                    let hk = e.mem.alloc(0x1d0);
                    e.mem.set_u32(body + 8, hk);
                }
            }
            let out = e.mem.alloc(0x10);
            vec![this, out]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn set_motion_type_changes_the_type_and_updates_the_flags() {
        Diff::new(entry!(
            0x00c6_5f40,
            co::bhk_collision_object_set_motion_type(Ptr<co::BhkCollisionObject>, u32, Ptr, bool)
        ))
        .inputs(&[
            Input::Of(&[0u32, 1, 2, 3]),
            Input::Of(&[4u32, 1, 5]),
            Input::Word,
            Input::Flag,
        ])
        .goes_by_address(&[ACTIVATE])
        .setup(|e, c| {
            let scenario = c.word(0);
            e.map(LOCK, 8);
            e.mem.set_u32(LOCK, 0);
            e.mem.set_u32(LOCK + 4, 0);
            e.register_double(LOCK_ACQUIRE, |e, _| {
                e.mem.set_u32(LOCK, 1);
                let count = e.mem.u32(LOCK + 4);
                e.mem.set_u32(LOCK + 4, count + 1);
                answer(e.mem.u32(LOCK))
            });
            e.register(DYNAMIC_CAST, |_, _| answer(0));
            e.register(MOTION_TYPE_TEST, |e, a| {
                answer(u32::from(e.mem.u32(a[0]) == 0x7777))
            });
            e.register(BODY_WORD, |_, _| answer(0x7777));
            e.register(NO_EFFECT, nothing);
            e.register(ACTIVATE, nothing);
            let body = object_with_slots(e, 0x0200_0000, 0x20, &[(0xe4, 0x0900_00e4)]);
            let this = e.mem.alloc(0x14);
            e.register_double(0x0900_00e4, move |e, a| {
                let hk = e.mem.u32(a[0] + 8);
                e.mem.set_u8(hk + 0xe8, 4);
                answer(1)
            });
            let hk = e.mem.alloc(0x220);
            e.mem.set_u32(hk + 0xe8, 2);
            e.mem.set_u32(body + 8, hk);
            e.mem.set_u32(this + 0x10, body);
            vec![this, c.word(1), 0, c.word(3)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn add_viewer_strings_appends_the_class_and_the_flag() {
        Diff::new(entry!(
            0x00c6_6060,
            co::bhk_collision_object_add_viewer_strings(Ptr<co::BhkCollisionObject>, Ptr)
        ))
        .inputs(&[Input::Of(&[0u32, 0x20, 0x60, 0x40])])
        .setup(|e, c| {
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77);
            e.register(BASE_ADD_VIEWER_STRINGS, nothing);
            e.map(COLLISION_OBJECT_RTTI, 4);
            e.mem.set_u32(COLLISION_OBJECT_RTTI, 0x4444);
            e.register(GET_VIEWER_STRING, |_, a| answer(a[0] + 1));
            e.register(GET_VIEWER_STRING_OF_BOOL, |_, a| answer(a[0] + 2));
            e.register(STRING_ARRAY_SET_SIZE, nothing);
            e.register(STRING_ARRAY_SET_AT, |e, a| {
                let base = e.mem.u32(a[0] + 4);
                let value = e.mem.u32(a[2]);
                e.mem.set_u32(base + a[1] * 4, value);
                let size = e.mem.u16(a[0] + 0xa);
                e.mem.set_u16(a[0] + 0xa, size + 1);
                Ret::default()
            });
            let this = e.mem.alloc(0x14);
            e.mem.set_u16(this + 0xc, c.word(0) as u16);
            let strings = e.mem.alloc(0x10);
            let base = e.mem.alloc(0x100);
            e.mem.set_u32(strings + 4, base);
            e.mem.set_u16(strings + 8, 8);
            e.mem.set_u16(strings + 0xe, 4);
            vec![this, strings]
        })
        .run()
        .assert_same();
    }
}
