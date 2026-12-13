//! The light effects (`magic::light_effect`) against their translations.
//!
//! What stands in: the light pointer helpers, the node and renderer calls, the settings, the
//! player's node, the effect list and the allocator. Where the function reaches this family's
//! own functions the test names the magic family and they run natively; the leaf family's
//! getters and point builder are named where they are reached; a function whose typed callees
//! are doubled instead lists them in `goes_by_address`.

use engine_core::extend::{jip_patches, Owner, SiteSlot};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::magic::{self, light_effect as effect};

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

fn ok(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

const ACTIVE_EFFECT_CONSTRUCTOR: u32 = 0x0080_3d30;
const ACTIVE_EFFECT_DESTRUCTOR: u32 = 0x0080_3ed0;
const POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
const POINTER_ASSIGN_POINTER: u32 = 0x006e_5cc0;
const POINTER_DESTRUCT: u32 = 0x0045_cec0;
const GET_MAGIC_TARGET: u32 = 0x0059_bb30;
const GET_TARGET_AS_ACTOR: u32 = 0x0082_2b40;
const SHADOW_SCENE_NODE: u32 = 0x0045_0b80;
const SHADOW_SCENE_NODE_GET_LIGHT: u32 = 0x00b5_b4a0;
const SHADOW_SCENE_NODE_ADD_LIGHT: u32 = 0x00b5_c940;
const SHADOW_SCENE_NODE_REMOVE_LIGHT: u32 = 0x00b5_eed0;
const PARENT_NODE: u32 = 0x0096_11e0;
const KILL_LIGHT: u32 = 0x0057_2a50;
const GET_SPELL_EFFECT_LIGHT: u32 = 0x0057_2750;
const SET_SPELL_EFFECT_LIGHT: u32 = 0x0057_2770;
const LIGHT_COUNT: u32 = 0x011d_c304;
const SETTING_INT_VALUE: u32 = 0x0043_d4d0;
const SETTING_VALUE: u32 = 0x0040_3e20;
const RADIUS_ADD_SETTING: u32 = 0x011d_1980;
const RADIUS_SCALE_SETTING: u32 = 0x011d_15e0;
const OFFSET_X_SETTING: u32 = 0x011d_1a30;
const OFFSET_Y_SETTING: u32 = 0x011d_1a84;
const EFFECT_SETTING: u32 = 0x007d_f1d0;
const SETTING_LIGHT: u32 = 0x004f_d380;
const EDITOR_WARNING: u32 = 0x005b_5e40;
const ALLOCATE_OBJECT: u32 = 0x00aa_13e0;
const POINT_LIGHT_CONSTRUCTOR: u32 = 0x00a7_d670;
const LIGHT_COLOR: u32 = 0x005e_3fc0;
const COLOR_SCALE: u32 = 0x0102_3cd8;
const LIGHT_SET_DIFFUSE: u32 = 0x004b_c2e0;
const LIGHT_SET_RADIUS: u32 = 0x0050_dd50;
const LIGHT_SET_FLOAT: u32 = 0x0050_dd20;
const LIGHT_SET_TRANSLATE: u32 = 0x004b_c1f0;
const LIGHT_FORM_FLOAT: u32 = 0x006d_2c40;
const MAGNITUDE: u32 = 0x0049_5460;
const GET_SCALE: u32 = 0x0056_7400;
const GET_HEIGHT: u32 = 0x0088_53a0;
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_NODE: u32 = 0x0095_0bb0;
const SETTING_ARCHETYPE: u32 = 0x0081_0fd0;
const EFFECT_SKIPPED: u32 = 0x0070_5cf0;

#[test]
fn constructor_runs_the_base_and_makes_the_light_pointer() {
    Diff::new(entry!(
        0x0080_e610,
        effect::fn_0080e610(Ptr, u32, u32, u32) -> Ptr
    ))
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .max_cases(16)
    .setup(|e, case| {
        e.register(ACTIVE_EFFECT_CONSTRUCTOR, ok);
        e.register(POINTER_CONSTRUCT, ok);
        e.register(POINTER_ASSIGN, ok);
        vec![e.mem.alloc(0x4c), case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn destructor_destroys_the_light_pointer() {
    Diff::new(entry!(0x0080_e6d0, effect::fn_0080e6d0(Ptr)))
        .setup(|e, _| {
            e.register(POINTER_DESTRUCT, ok);
            e.register(ACTIVE_EFFECT_DESTRUCTOR, ok);
            vec![e.mem.alloc(0x4c)]
        })
        .run()
        .assert_same();
}

#[test]
fn deleting_destructor_frees_the_block_when_asked() {
    Diff::new(entry!(
        0x0080_e6a0,
        effect::light_effect_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family_with_doubles(&magic::MAGIC)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        e.register(POINTER_DESTRUCT, ok);
        e.register(ACTIVE_EFFECT_DESTRUCTOR, ok);
        e.register(0x0040_1030, ok);
        vec![e.mem.alloc(0x4c), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn copy_constructs_in_a_new_block() {
    Diff::new(entry!(0x0080_e730, effect::light_effect_copy(Ptr) -> u32))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let made = case.word(0) != 0;
            let this = e.mem.alloc(0x4c);
            let vtable = e.mem.alloc(0x600);
            e.mem.set_u32(this, vtable);
            e.mem.set_u32(vtable + 0x44, vtable + 0x44);
            e.register(vtable + 0x44, ok);
            e.mem.set_u32(this + 8, 0x08);
            e.mem.set_u32(this + 0xc, 0x0c);
            e.mem.set_u32(this + 0x28, 0x28);
            let block = e.mem.alloc(0x4c);
            e.register_double(0x0040_1000, move |_, _| ret(if made { block } else { 0 }));
            e.register(ACTIVE_EFFECT_CONSTRUCTOR, ok);
            e.register(POINTER_CONSTRUCT, ok);
            e.register(POINTER_ASSIGN, ok);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_data_assigns_the_light_pointer_of_light_effects() {
    Diff::new(entry!(
        0x0080_e7e0,
        effect::light_effect_copy_data(Ptr, u32)
    ))
    .goes_by_address(&[0x0080_4090])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let cast = case.word(0) != 0;
        let target = e.mem.alloc(0x4c);
        e.register(0x0080_4090, ok);
        e.register(POINTER_ASSIGN_POINTER, ok);
        e.register_double(0x00ec_43fb, move |_, _| ret(if cast { target } else { 0 }));
        vec![e.mem.alloc(0x4c), target]
    })
    .run()
    .assert_same();
}

#[test]
fn start_hands_the_actors_magic_target_to_the_walk() {
    Diff::new(entry!(0x0080_e830, effect::light_effect_start(Ptr)))
        .goes_by_address(&[0x0080_ee50])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let has_actor = case.word(0) != 0;
            e.register_double(GET_MAGIC_TARGET, |_, _| ret(0x6000));
            e.register_double(GET_TARGET_AS_ACTOR, move |_, _| {
                ret(if has_actor { 0x7000 } else { 0 })
            });
            e.register(0x0080_ee50, ok);
            vec![e.mem.alloc(0x4c)]
        })
        .run()
        .assert_same();
}

#[test]
fn update_adds_the_light_only_when_missing() {
    Diff::new(entry!(0x0080_e8a0, effect::light_effect_update(Ptr, f32)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            let has_light = case.word(0) != 0;
            let has_node = case.word(1) != 0;
            let found = case.word(2) != 0;
            let this = e.mem.alloc(0x4c);
            e.mem
                .set_u32(this + 0x48, if has_light { 0x5555 } else { 0 });
            e.register_double(SHADOW_SCENE_NODE, move |_, _| {
                ret(if has_node { 0x9000 } else { 0 })
            });
            e.register_double(SHADOW_SCENE_NODE_GET_LIGHT, move |_, _| {
                ret(if found { 1 } else { 0 })
            });
            e.register(SHADOW_SCENE_NODE_ADD_LIGHT, ok);
            vec![this, 1.0f32.to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn finish_detaches_and_hands_the_light_on() {
    Diff::new(entry!(0x0080_e900, effect::light_effect_finish(Ptr)))
        .goes_by_address(&[0x0080_ed60, 0x0080_ee50])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let has_actor = case.word(0) != 0;
            e.register(0x0080_ed60, ok);
            e.register(0x0080_ee50, ok);
            e.register_double(GET_MAGIC_TARGET, |_, _| ret(0x6000));
            e.register_double(GET_TARGET_AS_ACTOR, move |_, _| {
                ret(if has_actor { 0x7000 } else { 0 })
            });
            vec![e.mem.alloc(0x4c)]
        })
        .run()
        .assert_same();
}

/// A detach rig: the effect with or without a light, whose parent is a node with a slot
/// +0xE8, and the actor (when `has_actor`).
fn detach_rig(
    e: &mut Engine,
    has_light: bool,
    has_node: bool,
    has_parent: bool,
    has_actor: bool,
    count: u32,
) -> u32 {
    e.map(0x011d_c000, 0x1000);
    e.mem.set_u32(LIGHT_COUNT, count);
    let this = e.mem.alloc(0x4c);
    e.mem
        .set_u32(this + 0x48, if has_light { 0x5555 } else { 0 });
    e.register_double(GET_MAGIC_TARGET, |_, _| ret(0x6000));
    e.register_double(GET_TARGET_AS_ACTOR, move |_, _| {
        ret(if has_actor { 0x7000 } else { 0 })
    });
    e.register_double(SHADOW_SCENE_NODE, move |_, _| {
        ret(if has_node { 0x9000 } else { 0 })
    });
    let parent = e.mem.alloc(0x100);
    let parent_vtable = e.mem.alloc(0x600);
    e.mem.set_u32(parent, parent_vtable);
    e.mem.set_u32(parent_vtable + 0xe8, parent_vtable + 0xe8);
    e.register(parent_vtable + 0xe8, ok);
    e.register_double(PARENT_NODE, move |_, _| {
        ret(if has_parent { parent } else { 0 })
    });
    e.register(KILL_LIGHT, ok);
    e.register(SHADOW_SCENE_NODE_REMOVE_LIGHT, ok);
    e.register(POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    this
}

#[test]
fn detach_light_removes_it_everywhere_and_counts_down() {
    Diff::new(entry!(0x0080_ed60, effect::light_effect_detach_light(Ptr)))
        .family(&leaf::LEAVES)
        .inputs(&[
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, 1, 2]),
        ])
        .max_cases(48)
        .setup(|e, case| {
            let this = detach_rig(
                e,
                case.word(0) != 0,
                case.word(1) != 0,
                case.word(2) != 0,
                case.word(3) != 0,
                case.word(4),
            );
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn point_divide_divides_each_float() {
    Diff::new(entry!(0x0080_ed20, effect::fn_0080ed20(Ptr, f32) -> Ptr))
        .inputs(&[Input::F32])
        .setup(|e, case| {
            let point = e.mem.alloc(0x10);
            e.mem.set_f32(point, 255.0);
            e.mem.set_f32(point + 4, 51.0);
            e.mem.set_f32(point + 8, 0.0);
            e.mem.set_f32(point + 12, 9.0);
            vec![point, case.f32(0).to_bits()]
        })
        .run()
        .assert_same();
}

/// The best-light walk: a target whose list holds the effects, each with a magnitude at
/// +0x1c. The detach and attach are doubled.
fn walk_rig(e: &mut Engine, magnitudes: &[f32], archetype: u32, skipped: bool) -> u32 {
    e.map(0x011d_c000, 0x1000);
    let target = e.mem.alloc(0x100);
    let target_vtable = e.mem.alloc(0x600);
    e.mem.set_u32(target, target_vtable);
    let mut effects = vec![];
    let mut nodes = vec![];
    for &magnitude in magnitudes {
        let effect = e.mem.alloc(0x4c);
        e.mem.set_f32(effect + 0x1c, magnitude);
        effects.push(effect);
        nodes.push(e.mem.alloc(8));
    }
    for (i, &node) in nodes.iter().enumerate() {
        e.mem.set_u32(node, effects[i]);
        e.mem
            .set_u32(node + 4, nodes.get(i + 1).copied().unwrap_or(0));
    }
    let head = nodes[0];
    e.mem.set_u32(target_vtable + 8, target_vtable + 8);
    e.register_double(target_vtable + 8, move |_, _| ret(head));
    e.register(EFFECT_SETTING, |_, _| ret(0x4000));
    e.register_double(SETTING_ARCHETYPE, move |_, _| ret(archetype));
    e.register_double(EFFECT_SKIPPED, move |_, _| u8::from(skipped).into_ret());
    e.register_double(0x00ec_43fb, |_, a| ret(a[0]));
    e.register_double(MAGNITUDE, |e, a| st0(f64::from(e.mem.f32(a[0] + 0x1c))));
    e.register(0x0080_ed60, ok);
    e.register(0x0080_e970, ok);
    target
}

#[test]
fn attach_best_keeps_the_strictly_greatest_magnitude() {
    Diff::new(entry!(
        0x0080_ee50,
        effect::light_effect_attach_best_light_effect(u32)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0080_ed60, 0x0080_e970])
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        let light_effects = case.word(0) != 0;
        let skipped = case.word(1) != 0;
        let has_target = case.word(2) != 0;
        let target = walk_rig(
            e,
            &[2.0, 5.0, 5.0, 1.0],
            if light_effects { 0xd } else { 0xc },
            skipped,
        );
        vec![if has_target { target } else { 0 }]
    })
    .run()
    .assert_same();
}

#[test]
fn create_constructs_or_answers_null() {
    Diff::new(entry!(0x0080_ef50, effect::fn_0080ef50(u32, u32, u32) -> u32))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Flag, Input::Word, Input::Word, Input::Word])
        .max_cases(16)
        .setup(|e, case| {
            let made = case.word(0) != 0;
            let block = e.mem.alloc(0x4c);
            e.register_double(0x0040_1000, move |_, _| ret(if made { block } else { 0 }));
            e.register(ACTIVE_EFFECT_CONSTRUCTOR, ok);
            e.register(POINTER_CONSTRUCT, ok);
            e.register(POINTER_ASSIGN, ok);
            vec![case.word(1), case.word(2), case.word(3)]
        })
        .run()
        .assert_same();
}

#[test]
fn finish_init_load_game_runs_the_base_then_slot_0x50() {
    Diff::new(entry!(
        0x0080_efd0,
        effect::light_effect_finish_init_load_game(Ptr, u32)
    ))
    .goes_by_address(&[0x0080_5760])
    .inputs(&[Input::Word])
    .setup(|e, case| {
        let this = e.mem.alloc(0x4c);
        let vtable = e.mem.alloc(0x600);
        e.mem.set_u32(this, vtable);
        e.mem.set_u32(vtable + 0x50, vtable + 0x50);
        e.register(vtable + 0x50, ok);
        e.register(0x0080_5760, ok);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn finish_load_game_runs_the_base_then_slot_0x50() {
    Diff::new(entry!(
        0x0080_f000,
        effect::light_effect_finish_load_game(Ptr, u32)
    ))
    .goes_by_address(&[0x0080_67b0])
    .inputs(&[Input::Word])
    .setup(|e, case| {
        let this = e.mem.alloc(0x4c);
        let vtable = e.mem.alloc(0x600);
        e.mem.set_u32(this, vtable);
        e.mem.set_u32(vtable + 0x50, vtable + 0x50);
        e.register(vtable + 0x50, ok);
        e.register(0x0080_67b0, ok);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn revert_runs_the_base_then_detaches() {
    Diff::new(entry!(0x0080_f030, effect::light_effect_revert(Ptr, u32)))
        .goes_by_address(&[0x0080_ed60])
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.register(0x0045_34f0, ok);
            e.register(0x0080_ed60, ok);
            vec![e.mem.alloc(0x4c), case.word(0)]
        })
        .run()
        .assert_same();
}

/// The seams of the attach: G66 skips the node's attach call, H03 sizes the light.
fn take(_: &mut Engine, _: &[u32]) -> Option<u32> {
    Some(1)
}

fn size(_: &mut Engine, _: &[u32]) -> Option<u32> {
    Some(0x110)
}

/// An attach rig: the effect, its actor, the light's making and the settings. Returns the
/// effect.
fn attach_rig(e: &mut Engine, scenario: u32, is_player: bool) -> u32 {
    e.map(0x011d_c000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    e.map(0x0102_3000, 0x1000);
    e.map(0x0120_0000, 0x1000);
    e.mem.set_f32(COLOR_SCALE, 255.0);
    e.mem
        .set_u32(LIGHT_COUNT, if scenario == 2 { 5 } else { 3 });
    let this = e.mem.alloc(0x4c);
    if scenario == 1 {
        e.mem.set_u32(this + 0x48, 0x77);
    }
    let actor = e.mem.alloc(0x100);
    let actor_vtable = e.mem.alloc(0x600);
    e.mem.set_u32(actor, actor_vtable);
    e.mem.set_u32(actor_vtable + 0x1d0, actor_vtable + 0x1d0);
    e.mem.set_u32(actor_vtable + 0x1dc, actor_vtable + 0x1dc);
    let node = e.mem.alloc(4);
    let node_vtable = e.mem.alloc(0x600);
    e.mem.set_u32(node, node_vtable);
    e.mem.set_u32(node_vtable + 0xdc, node_vtable + 0xdc);
    e.register_double(actor_vtable + 0x1d0, move |_, _| ret(node));
    e.register(actor_vtable + 0x1dc, |e, a| {
        e.mem.set_f32(a[1] + 4, 3.0);
        ret(a[1])
    });
    e.register(node_vtable + 0xdc, ok);
    e.mem.set_u32(PLAYER, if is_player { actor } else { 1 });
    e.register_double(PLAYER_NODE, move |_, _| ret(node));
    e.register_double(GET_MAGIC_TARGET, |_, _| ret(0x6000));
    e.register_double(GET_TARGET_AS_ACTOR, move |_, _| ret(actor));
    e.register_double(GET_SPELL_EFFECT_LIGHT, move |_, _| {
        ret(if scenario == 4 { 1 } else { 0 })
    });
    e.register_double(SETTING_INT_VALUE, |e, _| {
        e.mem.set_u32(0x0120_0000, 4);
        ret(0x0120_0000)
    });
    e.register(EFFECT_SETTING, |_, _| ret(0x4000));
    e.register_double(SETTING_LIGHT, move |_, _| {
        ret(if scenario == 3 { 0 } else { 0x4400 })
    });
    e.register_double(ALLOCATE_OBJECT, |_, _| ret(0x0aa0));
    e.register_double(POINT_LIGHT_CONSTRUCTOR, |_, a| ret(a[0] + 1));
    e.register_double(LIGHT_COLOR, |_, _| ret(0x00ff_3300));
    e.register(LIGHT_SET_DIFFUSE, ok);
    e.register(LIGHT_SET_RADIUS, ok);
    e.register(LIGHT_SET_FLOAT, ok);
    e.register(LIGHT_SET_TRANSLATE, ok);
    e.register(SETTING_VALUE, |e, a| {
        let value = match a[0] {
            RADIUS_ADD_SETTING => 1.0f32,
            RADIUS_SCALE_SETTING => 2.0,
            OFFSET_X_SETTING => 4.0,
            OFFSET_Y_SETTING => 5.0,
            _ => 6.0,
        };
        let p = e.mem.alloc(4);
        e.mem.set_f32(p, value);
        ret(p)
    });
    e.register_double(MAGNITUDE, |_, _| st0(5.0));
    e.register_double(LIGHT_FORM_FLOAT, |_, _| st0(0.75));
    e.register_double(GET_SCALE, |_, _| st0(2.0));
    e.register_double(GET_HEIGHT, |_, _| st0(100.0));
    e.register_double(SHADOW_SCENE_NODE, |_, _| ret(0x9000));
    e.register(POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register(POINTER_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register(POINTER_DESTRUCT, ok);
    e.register(SET_SPELL_EFFECT_LIGHT, ok);
    e.register(SHADOW_SCENE_NODE_ADD_LIGHT, ok);
    e.register(EDITOR_WARNING, ok);
    this
}

#[test]
fn attach_light_builds_places_and_attaches_the_light() {
    Diff::new(entry!(0x0080_e970, effect::light_effect_attach_light(Ptr)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, jip_patches::FIXES | jip_patches::INSTALLED]),
            Input::Flag,
            Input::Flag,
        ])
        .max_cases(80)
        .setup(|e, case| {
            let scenario = case.word(0);
            let jip = case.word(1);
            let answers = case.word(2) != 0;
            let is_player = case.word(3) != 0;
            e.set_jip_patches(jip);
            if answers {
                e.on_site(SiteSlot::new(Owner::Jip, 0x0080_eca8), take);
                e.on_site(SiteSlot::new(Owner::Jip, 0x0080_ea39), size);
            }
            let this = attach_rig(e, scenario, is_player);
            vec![this]
        })
        .run()
        .assert_same();
}
