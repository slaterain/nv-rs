//! The effect classes' constructors, factories, shared destructors and forwarders
//! (`magic::effect_classes`) against their translations.
//!
//! One world serves the group: a fixed allocation block, and a stand-in for every constructor
//! and destructor body the group calls by address. The stand-in constructors write a mark at
//! `this + 0x100` and answer `this`, so a wrong `this` or a missing call shows in memory or in
//! the call log; the destructor bodies do nothing. The save-size getters answer a known
//! 32-bit value whose low half matters. A `typed_call!` to a base constructor or destructor
//! body is listed in `goes_by_address`: this world doubles them on purpose to keep each class
//! isolated, and their own tests run them direct.

use super::ret;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::magic::effect_classes;

/// The answers the getters give, the allocation block and a scratch page.
const ANSWERS: u32 = 0x0300_0000;
const BLOCK: u32 = 0x0300_1000;

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// The world: the allocation block, the base and class constructors, the destructor bodies
/// and the getters. The function under test keeps its own translation.
fn world(e: &mut Engine, under_test: u32) {
    e.mem.map(ANSWERS, 0x1000);
    e.mem.map(BLOCK, 0x1000);
    e.register_double(0x0040_1000, |_, _| ret(BLOCK));
    e.register_double(0x0040_1030, nothing);
    // The base and class constructors, each a mark at this+0x100 and this back.
    for (addr, mark) in [
        (0x0082_ba60, 0xba60u32),
        (0x0080_3d30, 0x3d30),
        (0x0080_b560, 0xb560),
        (0x0080_b370, 0xb370),
        (0x0080_ba90, 0xba90),
        (0x0080_bc70, 0xbc70),
        (0x0080_c070, 0xc070),
        (0x0080_c0b0, 0xc0b0),
        (0x0080_c890, 0xc890),
        (0x0080_cd30, 0xcd30),
        (0x0080_d1a0, 0xd1a0),
        (0x0080_d6b0, 0xd6b0),
        (0x0080_d900, 0xd900),
        (0x0080_f390, 0xf390),
        (0x00c7_41e0, 0x41e0),
    ] {
        if addr == under_test {
            continue;
        }
        e.register_double(addr, move |e, a| {
            e.mem.set_u32(a[0] + 0x100, mark);
            ret(a[0])
        });
    }
    for addr in [
        0x0082_5740, // the shared destructor body
        0x0080_d930, // the ActiveEffect destructor forwarder
        0x0081_de70, // MagicProjectile::~MagicProjectile
        0x0080_fb30, // MagicBallProjectile::~MagicBallProjectile
        0x0081_96e0, // MagicFogProjectile::~MagicFogProjectile
        0x0086_46f0, // BGSLoadGameBuffer destructor body
        0x0096_a2d0, // the list constructor
        0x0080_3ed0, // the ActiveEffect destructor body
    ] {
        if addr == under_test {
            continue;
        }
        e.register_double(addr, nothing);
    }
    e.register_double(0x0080_4f80, |_, _| ret(0x1234_0005));
    e.register_double(0x0080_2d90, |_, _| ret(0x1234_0007));
    e.register_double(0x0082_5c00, |_, _| ret(ANSWERS));
    e.register_double(0x005f_5f80, |_, _| ret(ANSWERS + 4));
}

#[test]
fn associated_item_effect_construct() {
    Diff::new(entry!(
        0x0080_6c20,
        effect_classes::associated_item_effect_construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .inputs(&[Input::Flag, Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e, 0x0080_6c20);
        let this = BLOCK + c.word(0) * 0x200;
        vec![this, c.word(1), c.word(2), c.word(3)]
    })
    .goes_by_address(&[0x0080_3d30])
    .run()
    .assert_same();
}

#[test]
fn calm_effect_construct() {
    Diff::new(entry!(
        0x0080_a900,
        effect_classes::calm_effect_construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .inputs(&[Input::Flag, Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e, 0x0080_a900);
        let this = BLOCK + c.word(0) * 0x200;
        vec![this, c.word(1), c.word(2), c.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn command_creature_effect_construct() {
    Diff::new(entry!(
        0x0080_b370,
        effect_classes::command_creature_effect_construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .inputs(&[Input::Flag, Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e, 0x0080_b370);
        let this = BLOCK + c.word(0) * 0x200;
        vec![this, c.word(1), c.word(2), c.word(3)]
    })
    .goes_by_address(&[0x0080_b560])
    .run()
    .assert_same();
}

#[test]
fn command_effect_construct() {
    Diff::new(entry!(
        0x0080_b560,
        effect_classes::command_effect_construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .inputs(&[Input::Flag, Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e, 0x0080_b560);
        let this = BLOCK + c.word(0) * 0x200;
        vec![this, c.word(1), c.word(2), c.word(3)]
    })
    .goes_by_address(&[0x0080_3d30])
    .run()
    .assert_same();
}

#[test]
fn command_humanoid_effect_construct() {
    Diff::new(entry!(
        0x0080_ba90,
        effect_classes::command_humanoid_effect_construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .inputs(&[Input::Flag, Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e, 0x0080_ba90);
        let this = BLOCK + c.word(0) * 0x200;
        vec![this, c.word(1), c.word(2), c.word(3)]
    })
    .goes_by_address(&[0x0080_b560])
    .run()
    .assert_same();
}

#[test]
fn concussion_effect_construct() {
    Diff::new(entry!(
        0x0080_bc70,
        effect_classes::concussion_effect_construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .inputs(&[Input::Flag, Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e, 0x0080_bc70);
        let this = BLOCK + c.word(0) * 0x200;
        vec![this, c.word(1), c.word(2), c.word(3)]
    })
    .goes_by_address(&[0x0080_3d30])
    .run()
    .assert_same();
}

#[test]
fn demoralize_effect_construct() {
    Diff::new(entry!(
        0x0080_c890,
        effect_classes::demoralize_effect_construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .inputs(&[Input::Flag, Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e, 0x0080_c890);
        let this = BLOCK + c.word(0) * 0x200;
        vec![this, c.word(1), c.word(2), c.word(3)]
    })
    .goes_by_address(&[0x0080_3d30])
    .run()
    .assert_same();
}

#[test]
fn detect_life_effect_construct() {
    Diff::new(entry!(
        0x0080_cd30,
        effect_classes::detect_life_effect_construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .inputs(&[Input::Flag, Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e, 0x0080_cd30);
        let this = BLOCK + c.word(0) * 0x200;
        vec![this, c.word(1), c.word(2), c.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn disintegrate_armor_effect_construct() {
    Diff::new(entry!(
        0x0080_d1a0,
        effect_classes::disintegrate_armor_effect_construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .inputs(&[Input::Flag, Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e, 0x0080_d1a0);
        let this = BLOCK + c.word(0) * 0x200;
        vec![this, c.word(1), c.word(2), c.word(3)]
    })
    .goes_by_address(&[0x0080_3d30])
    .run()
    .assert_same();
}

#[test]
fn disintegrate_weapon_effect_construct() {
    Diff::new(entry!(
        0x0080_d6b0,
        effect_classes::disintegrate_weapon_effect_construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .inputs(&[Input::Flag, Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e, 0x0080_d6b0);
        let this = BLOCK + c.word(0) * 0x200;
        vec![this, c.word(1), c.word(2), c.word(3)]
    })
    .goes_by_address(&[0x0080_3d30])
    .run()
    .assert_same();
}

#[test]
fn dispel_effect_construct() {
    Diff::new(entry!(
        0x0080_d900,
        effect_classes::dispel_effect_construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .inputs(&[Input::Flag, Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e, 0x0080_d900);
        let this = BLOCK + c.word(0) * 0x200;
        vec![this, c.word(1), c.word(2), c.word(3)]
    })
    .goes_by_address(&[0x0080_3d30])
    .run()
    .assert_same();
}

#[test]
fn lock_effect_construct() {
    Diff::new(entry!(
        0x0080_f390,
        effect_classes::lock_effect_construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .inputs(&[Input::Flag, Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e, 0x0080_f390);
        let this = BLOCK + c.word(0) * 0x200;
        vec![this, c.word(1), c.word(2), c.word(3)]
    })
    .goes_by_address(&[0x0080_3d30])
    .run()
    .assert_same();
}

#[test]
fn cure_effect_construct_spell_type() {
    Diff::new(entry!(
        0x0080_c070,
        effect_classes::cure_effect_construct_spell_type(Ptr, u32, u32, u32, u32) -> Ptr
    ))
    .inputs(&[
        Input::Flag,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
    ])
    .setup(|e, c| {
        world(e, 0x0080_c070);
        let this = BLOCK + c.word(0) * 0x200;
        vec![this, c.word(1), c.word(2), c.word(3), c.word(4)]
    })
    .goes_by_address(&[0x0080_3d30])
    .run()
    .assert_same();
}

#[test]
fn cure_effect_construct_archetype() {
    Diff::new(entry!(
        0x0080_c0b0,
        effect_classes::cure_effect_construct_archetype(Ptr, u32, u32, u32, u32) -> Ptr
    ))
    .inputs(&[
        Input::Flag,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
    ])
    .setup(|e, c| {
        world(e, 0x0080_c0b0);
        let this = BLOCK + c.word(0) * 0x200;
        vec![this, c.word(1), c.word(2), c.word(3), c.word(4)]
    })
    .goes_by_address(&[0x0080_3d30])
    .run()
    .assert_same();
}

#[test]
fn calm_effect_new() {
    Diff::new(entry!(0x0080_ac70, effect_classes::calm_effect_new(u32, u32, u32) -> u32))
        .inputs(&[Input::Word, Input::Word, Input::Word])
        .setup(|e, c| {
            world(e, 0x0080_ac70);
            vec![c.word(0), c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn command_creature_effect_new() {
    Diff::new(
        entry!(0x0080_b4e0, effect_classes::command_creature_effect_new(u32, u32, u32) -> u32),
    )
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e, 0x0080_b4e0);
        vec![c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn command_humanoid_effect_new() {
    Diff::new(
        entry!(0x0080_bbf0, effect_classes::command_humanoid_effect_new(u32, u32, u32) -> u32),
    )
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e, 0x0080_bbf0);
        vec![c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn concussion_effect_new() {
    Diff::new(entry!(0x0080_bff0, effect_classes::concussion_effect_new(u32, u32, u32) -> u32))
        .inputs(&[Input::Word, Input::Word, Input::Word])
        .setup(|e, c| {
            world(e, 0x0080_bff0);
            vec![c.word(0), c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn cure_effect_new_spell_type_1() {
    Diff::new(
        entry!(0x0080_c260, effect_classes::cure_effect_new_spell_type_1(u32, u32, u32) -> u32),
    )
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e, 0x0080_c260);
        vec![c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn cure_effect_new_archetype_18() {
    Diff::new(
        entry!(0x0080_c2e0, effect_classes::cure_effect_new_archetype_18(u32, u32, u32) -> u32),
    )
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e, 0x0080_c2e0);
        vec![c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn cure_effect_new_spell_type_a() {
    Diff::new(
        entry!(0x0080_c360, effect_classes::cure_effect_new_spell_type_a(u32, u32, u32) -> u32),
    )
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e, 0x0080_c360);
        vec![c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn cure_effect_new_spell_type_5() {
    Diff::new(
        entry!(0x0080_c3e0, effect_classes::cure_effect_new_spell_type_5(u32, u32, u32) -> u32),
    )
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e, 0x0080_c3e0);
        vec![c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn demoralize_effect_new() {
    Diff::new(entry!(0x0080_cc70, effect_classes::demoralize_effect_new(u32, u32, u32) -> u32))
        .inputs(&[Input::Word, Input::Word, Input::Word])
        .setup(|e, c| {
            world(e, 0x0080_cc70);
            vec![c.word(0), c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn detect_life_effect_new() {
    Diff::new(entry!(0x0080_d120, effect_classes::detect_life_effect_new(u32, u32, u32) -> u32))
        .inputs(&[Input::Word, Input::Word, Input::Word])
        .setup(|e, c| {
            world(e, 0x0080_d120);
            vec![c.word(0), c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn disintegrate_armor_effect_new() {
    Diff::new(
        entry!(0x0080_d430, effect_classes::disintegrate_armor_effect_new(u32, u32, u32) -> u32),
    )
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e, 0x0080_d430);
        vec![c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn disintegrate_weapon_effect_new() {
    Diff::new(
        entry!(0x0080_d880, effect_classes::disintegrate_weapon_effect_new(u32, u32, u32) -> u32),
    )
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e, 0x0080_d880);
        vec![c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn dispel_effect_new() {
    Diff::new(entry!(0x0080_db30, effect_classes::dispel_effect_new(u32, u32, u32) -> u32))
        .inputs(&[Input::Word, Input::Word, Input::Word])
        .setup(|e, c| {
            world(e, 0x0080_db30);
            vec![c.word(0), c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn lock_effect_new() {
    Diff::new(entry!(0x0080_f660, effect_classes::lock_effect_new(u32, u32, u32) -> u32))
        .inputs(&[Input::Word, Input::Word, Input::Word])
        .setup(|e, c| {
            world(e, 0x0080_f660);
            vec![c.word(0), c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn character_listener_spell_constructs() {
    Diff::new(entry!(
        0x0080_6eb0,
        effect_classes::character_listener_spell_construct(Ptr, u32, u32) -> Ptr
    ))
    .inputs(&[Input::Flag, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e, 0x0080_6eb0);
        let this = BLOCK + c.word(0) * 0x200;
        vec![this, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn shared_effect_delete() {
    Diff::new(entry!(
        0x0080_c490,
        effect_classes::shared_effect_delete(Ptr, u32) -> Ptr
    ))
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        world(e, 0x0080_c490);
        vec![BLOCK + c.word(0) * 0x200, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn get_save_size_plus_1() {
    Diff::new(entry!(
        0x0080_ccf0,
        effect_classes::get_save_size_plus_1(Ptr, u32) -> u16
    ))
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        world(e, 0x0080_ccf0);
        vec![c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn active_effect_destruct_forward() {
    Diff::new(entry!(
        0x0080_d930,
        effect_classes::active_effect_destruct_forward(Ptr)
    ))
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e, 0x0080_d930);
        vec![c.word(0)]
    })
    .goes_by_address(&[0x0080_3ed0])
    .run()
    .assert_same();
}

#[test]
fn shared_effect_delete_second() {
    Diff::new(entry!(
        0x0080_d6e0,
        effect_classes::shared_effect_delete_second(Ptr, u32) -> Ptr
    ))
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        world(e, 0x0080_d6e0);
        vec![BLOCK + c.word(0) * 0x200, c.word(1)]
    })
    .goes_by_address(&[0x0080_d930])
    .run()
    .assert_same();
}

#[test]
fn get_save_size_plus_4() {
    Diff::new(entry!(
        0x0080_f2b0,
        effect_classes::get_save_size_plus_4(Ptr, u32) -> u16
    ))
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        world(e, 0x0080_f2b0);
        vec![c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn active_effect_destruct_forward_second() {
    Diff::new(entry!(
        0x0082_5740,
        effect_classes::active_effect_destruct_forward_second(Ptr)
    ))
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e, 0x0082_5740);
        vec![c.word(0)]
    })
    .goes_by_address(&[0x0080_d930])
    .run()
    .assert_same();
}
