//! The differential tests of the havok-005 functions (the `engine_typed::havok` family) of
//! `bhkCollisionBox`: the destructor, `Add`, `Update`, `Init` and the viewer strings, each
//! native version against its translation on the same memory and inputs.
//!
//! The family is [`Threads::Both`], so every comparison runs under the main thread's and the
//! Havok threads' control words.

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

mod collision_box {
    use super::*;
    use engine_typed::havok::collision_box as cb;

    const SCOPE_WORD: u32 = 0x2b4;
    const SIMPLE_SHAPE_PHANTOM_DESTRUCT: u32 = 0x00c9_eec0;
    const SIMPLE_SHAPE_PHANTOM_INIT: u32 = 0x00c9_f050;
    const SIMPLE_SHAPE_PHANTOM_GET_VIEWER_STRINGS: u32 = 0x00c9_f270;
    const WORLD_OBJECT_ADD: u32 = 0x00c8_5810;
    const WORLD_OBJECT_GET_AV_OBJECT: u32 = 0x00c8_5c80;
    const WORLD_OBJECT_SET_AV_OBJECT: u32 = 0x00c8_5c10;
    const COLOR_FROM_CHARS: u32 = 0x00ca_bb00;
    const WORLD_SET_DEBUG_OBJECT_COLOR: u32 = 0x00c6_8e30;
    const CONTROLLER_GET_POSITION: u32 = 0x0062_1a40;
    const SET_POSITION: u32 = 0x0062_30f0;
    const NO_EFFECT: u32 = 0x00a2_9680;
    const GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
    const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
    const NO_COLLISION: u32 = 0x0126_8440;
    const COLLISION_BOX_RTTI: u32 = 0x0126_8444;
    const DEFAULT_VECTOR: u32 = 0x011f_4288;
    const POSITION_SCALE: u32 = 0x011b_21e8;
    const RADIUS_FACTOR: u32 = 0x0126_844c;

    #[test]
    fn destructor_sets_the_vtable_and_runs_the_phantom_destructor() {
        Diff::new(entry!(
            0x00cb_e880,
            cb::bhk_collision_box_destructor(Ptr<cb::BhkCollisionBox>)
        ))
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            e.register(SIMPLE_SHAPE_PHANTOM_DESTRUCT, nothing);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn add_colors_the_box_in_the_world_when_it_was_added() {
        Diff::new(entry!(
            0x00cb_e890,
            cb::bhk_collision_box_add(Ptr<cb::BhkCollisionBox>, Ptr) -> u8
        ))
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[0u32, 1, 2])])
        .setup(|e, c| {
            let scenario = c.word(0);
            let this = e.mem.alloc(0x20);
            e.mem.set_u8(this + 0x1c, u8::from(scenario == 2));
            e.register_double(WORLD_OBJECT_ADD, move |_, _| {
                answer(if scenario == 1 { 0 } else { 1 })
            });
            e.register(COLOR_FROM_CHARS, |_, _| answer(0xaabb_ccdd));
            e.register(WORLD_SET_DEBUG_OBJECT_COLOR, nothing);
            vec![this, 0x5000]
        })
        .run()
        .assert_same();
    }

    /// The update scene: a box whose Havok object (`+8`) has a shape at its `+0x10` word, and a
    /// controller. Float constants: the position scale 0.5, the radius factor 3.0.
    #[test]
    fn update_follows_the_controller_and_sizes_the_shape() {
        Diff::new(entry!(
            0x00cb_e8d0,
            cb::bhk_collision_box_update(Ptr<cb::BhkCollisionBox>)
        ))
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[0u32, 1, 2, 3, 4])])
        .local_at(SET_POSITION, 1, 16)
        .setup(|e, c| {
            let scenario = c.word(0);
            e.map(NO_COLLISION, 1);
            e.mem.set_u8(NO_COLLISION, u8::from(scenario == 4));
            e.map(POSITION_SCALE, 4);
            e.set_global(POSITION_SCALE, 0.5f32);
            e.map(RADIUS_FACTOR, 4);
            e.set_global(RADIUS_FACTOR, 3.0f32);
            e.map(DEFAULT_VECTOR, 0x10);
            e.mem.set_f32(DEFAULT_VECTOR, 1.5);
            e.mem.set_f32(DEFAULT_VECTOR + 0xc, 4.0);
            e.register(NO_EFFECT, nothing);
            e.register(SET_POSITION, nothing);
            let position = e.mem.alloc(0x10);
            for (lane, value) in [2.0f32, 4.0, 6.0, 8.0].into_iter().enumerate() {
                e.mem.set_f32(position + 4 * lane as u32, value);
            }
            e.register_double(CONTROLLER_GET_POSITION, move |_, _| answer(position));
            let this = e.mem.alloc(0x20);
            let object = e.mem.alloc(0x20);
            let shape = e.mem.alloc(0x20);
            e.mem.set_u32(object + 0x10, shape);
            e.mem.set_u32(this + 8, object);
            let controller = e.mem.alloc(0x600);
            if scenario == 3 {
                e.mem.set_u32(this + 0x18, 0);
            } else {
                e.mem.set_u32(this + 0x18, controller);
            }
            let owner = e.mem.alloc(0x10);
            let av_object = e.mem.alloc(0x30);
            let vector = e.mem.alloc(0x10);
            for (lane, value) in [7.0f32, 8.0, 9.0, 2.0].into_iter().enumerate() {
                e.mem.set_f32(vector + 4 * lane as u32, value);
            }
            if scenario == 2 {
                e.mem.set_f32(vector + 0xc, 0.0);
                e.mem.set_u32(av_object + 0x20, 0);
            } else {
                e.mem.set_u32(av_object + 0x20, vector);
            }
            if scenario != 0 {
                e.mem.set_u32(controller + 0x594, owner);
                e.register_double(WORLD_OBJECT_GET_AV_OBJECT, move |_, _| answer(av_object));
            }
            vec![this]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn init_stores_the_controller_and_the_owner_object() {
        Diff::new(entry!(
            0x00cb_e9f0,
            cb::bhk_collision_box_init(Ptr<cb::BhkCollisionBox>, Ptr, Ptr)
        ))
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[0u32, 1, 2])])
        .setup(|e, c| {
            let scenario = c.word(0);
            e.register(SIMPLE_SHAPE_PHANTOM_INIT, nothing);
            e.register(WORLD_OBJECT_SET_AV_OBJECT, nothing);
            e.register_double(WORLD_OBJECT_GET_AV_OBJECT, |_, _| answer(0x4444));
            let this = e.mem.alloc(0x20);
            e.mem.set_u8(this + 0x1c, 1);
            let controller = e.mem.alloc(0x600);
            let owner = if scenario == 0 { e.mem.alloc(0x10) } else { 0 };
            e.mem.set_u32(controller + 0x594, owner);
            let controller = if scenario == 2 { 0 } else { controller };
            vec![this, 0x3000, controller]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn get_viewer_strings_stores_the_class_name() {
        Diff::new(entry!(
            0x00cb_ea40,
            cb::bhk_collision_box_get_viewer_strings(Ptr<cb::BhkCollisionBox>, Ptr)
        ))
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            let thread = e.tls();
            e.mem.set_u32(thread + SCOPE_WORD, 0x77);
            e.register(SIMPLE_SHAPE_PHANTOM_GET_VIEWER_STRINGS, nothing);
            e.register(GET_VIEWER_STRING, |_, _| answer(0x1111));
            e.register(STRING_ARRAY_SET_SIZE, nothing);
            e.register(STRING_ARRAY_SET_AT, |e, a| {
                let base = e.mem.u32(a[0] + 4);
                let value = e.mem.u32(a[2]);
                e.mem.set_u32(base + a[1] * 4, value);
                e.mem.set_u16(a[0] + 0xa, (a[1] + 1) as u16);
                Ret::default()
            });
            e.map(COLLISION_BOX_RTTI, 4);
            e.mem.set_u32(COLLISION_BOX_RTTI, 0x4444);
            let this = e.mem.alloc(0x20);
            let array = e.mem.alloc(0x10);
            let base = e.mem.alloc(0x40);
            e.mem.set_u32(array + 4, base);
            e.mem.set_u16(array + 8, 0);
            e.mem.set_u16(array + 0xe, 4);
            vec![this, array]
        })
        .run()
        .assert_same();
    }
}
