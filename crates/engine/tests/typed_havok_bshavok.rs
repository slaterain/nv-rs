//! The differential tests of the havok-005 functions (the `engine_typed::havok` family):
//! the character controller's states, and the BSHavok classes of
//! `crates/engine-havok/src/units/bshavok/`, each native version against its translation on
//! the same memory and inputs.
//!
//! The family is [`Threads::Both`], so where a test names it a comparison runs under the main
//! thread's and the Havok threads' control words. A test that does not name it doubles every
//! callee and lists its `typed_call!` addresses in `goes_by_address`, so the function under
//! test is compared alone.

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

fn set_lanes(e: &mut Engine, at: u32, value: [f32; 4]) {
    for (i, lane) in value.into_iter().enumerate() {
        e.mem.set_f32(at + 4 * i as u32, lane);
    }
}

/// An object of `size` bytes with a vtable: every slot answers `0x00ff_2000 + slot` (which a
/// test registers a double at only for the slots the code calls), except `real` slots.
fn object(e: &mut Engine, size: u32, real: &[(u32, u32)]) -> u32 {
    const VT: u32 = 0x00ff_2000;
    let vt = e.mem.alloc(0x100);
    for slot in (0..0x100u32).step_by(4) {
        e.mem.set_u32(vt + slot, VT + slot);
    }
    for (slot, f) in real {
        e.mem.set_u32(vt + *slot, *f);
    }
    let o = e.mem.alloc(size);
    e.mem.set_u32(o, vt);
    o
}

/// The character controller's states.
mod states {
    use super::*;
    use engine_typed::havok::character_states as states;

    const UPDATE_STATE: u32 = 0x00c6_cba0;
    const ADD_FALL_TIME: u32 = 0x00c6_e2e0;
    const GET_POSITION: u32 = 0x00c6_e300;
    const GET_FALL_DISTANCE: u32 = 0x00c7_0550;
    const APPLY_VELOCITY_MOD: u32 = 0x00c6_d5c0;
    const CALCULATE_MOVEMENT: u32 = 0x00d6_aef0;
    const FALL_START: u32 = 0x0081_2b00;
    const EXTRACT_ANGLES: u32 = 0x0045_8620;
    const GET_LINEAR_VELOCITY: u32 = 0x00ca_c950;
    const UN_MARK_READ: u32 = 0x00c8_9720;
    const GET_PROXY_POSITION: u32 = 0x00ca_c910;
    const GET_CURRENT_STATE: u32 = 0x00cb_c510;
    const X87_SQRT: u32 = 0x00ec_6040;
    const SLOT_94: u32 = 0x0900_0094;

    /// A controller of 0x660 bytes whose virtual slot 0x94 answers `block`.
    fn controller(e: &mut Engine, block: u32) -> u32 {
        let c = object(e, 0x660, &[(0x94, SLOT_94)]);
        e.register_double(SLOT_94, move |_, _| answer(block));
        c
    }

    /// A block of 0x40 bytes whose `+0x10` vector is `value`.
    fn block(e: &mut Engine, value: [f32; 4]) -> u32 {
        let b = e.mem.alloc(0x40);
        set_lanes(e, b + 0x10, value);
        b
    }

    #[test]
    fn climbing_update_sets_the_velocity_or_applies_the_state() {
        Diff::new(entry!(
            0x00cd_3c20,
            states::bhk_character_state_climbing_update(Ptr, Ptr)
        ))
        .family(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[0xb, 5])])
        .setup(|e, c| {
            e.map(0x0101_1d78, 4);
            e.set_global(0x0101_1d78, 0u32);
            let ctl = e.mem.alloc(0x660);
            e.mem.set_u32(ctl + 0x520, c.word(0));
            e.mem.set_u32(ctl + 0x414, 0x81);
            e.mem.set_u32(ctl + 0x514, 0x3fc0_0000);
            for lane in 0..4u32 {
                e.mem.set_u32(ctl + 0x4f0 + 4 * lane, 0xdead_0000 + lane);
            }
            vec![0x1234, ctl]
        })
        .run()
        .assert_same();
    }

    /// The controller of the in-air state, set up for `scenario`.
    fn air(e: &mut Engine, scenario: u32) -> u32 {
        for addr in [0x011b_0140, 0x0126_7bbc, 0x010c_7160] {
            e.map(addr, 4);
        }
        e.map(0x0101_ffa0, 8);
        e.set_global(0x011b_0140, 2.0f32.to_bits());
        e.set_global(0x0126_7bbc, 1.0f32.to_bits());
        e.set_global(0x010c_7160, 0.0f32.to_bits());
        e.mem.set_f64(0x0101_ffa0, 100.0);
        let b = block(e, [0.0, 0.0, -1.0, 0.0]);
        let c = controller(e, b);
        let (state, flags, fall_time, acrobatics) = match scenario {
            0 => (5, 0x100, 0.0, 0.0),
            1 => (1, 0, 0.0, 0.0),
            2 => (0xb, 0, 2.0, 0.0),
            3 => (0xb, 0x1800, 0.5, 2.0),
            4 => (0xb, 0x100, 0.0, 0.0),
            5 => (0xb, 0x100, 0.0, 0.0),
            _ => unreachable!(),
        };
        e.mem.set_u32(c + 0x520, state);
        e.mem.set_u32(c + 0x414, flags);
        e.mem.set_f32(c + 0x548, fall_time);
        e.mem.set_f32(c + 0x534, acrobatics);
        e.mem.set_f32(c + 0x544, 0.0);
        e.mem.set_f32(c + 0x54c, 2.0);
        e.mem.set_f32(c + 0x4e8, 0.5);
        set_lanes(e, c + 0x4c0, [0.0, 1.0, 0.0, 0.0]);
        set_lanes(e, c + 0x4d0, [0.0, 0.0, 1.0, 0.0]);
        set_lanes(e, c + 0x4f0, [1.0, 2.0, 3.0, 0.0]);
        set_lanes(e, c + 0x510, [0.25, 0.5, 0.75, 0.0]);
        set_lanes(e, c + 0x4a0, [0.5, 0.25, 0.125, 0.0]);
        e.register_double(CALCULATE_MOVEMENT, |e, a| {
            set_lanes(e, a[1], [10.0, 20.0, 30.0, 0.0]);
            Ret::default()
        });
        e.register_double(GET_POSITION, |e, a| {
            set_lanes(e, a[1], [7.0, 8.0, 9.0, 1.0]);
            Ret::default()
        });
        e.register_double(GET_FALL_DISTANCE, |_, _| Ret {
            st0: 10.0,
            ..Ret::default()
        });
        e.register(UPDATE_STATE, nothing);
        e.register(ADD_FALL_TIME, nothing);
        let jip = if scenario >= 4 {
            engine_core::extend::jip_patches::FIXES
        } else {
            0
        };
        e.set_jip_patches(jip);
        let slot = engine_core::extend::SiteSlot::new(engine_core::extend::Owner::Jip, 0x00cd_3fdd);
        match scenario {
            4 => e.on_site(slot, |_, a| Some((a[1] >> 8) & 1)),
            5 => e.on_site(slot, |_, _| None),
            _ => {}
        }
        c
    }

    #[test]
    fn in_air_update_lands_moves_or_applies_the_state() {
        Diff::new(entry!(
            0x00cd_3fb0,
            states::bhk_character_state_in_air_update(Ptr, Ptr)
        ))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .goes_by_address(&[UPDATE_STATE, ADD_FALL_TIME])
        .setup(|e, c| vec![e.mem.alloc(0x20), air(e, c.word(0))])
        .run()
        .assert_same();
    }

    /// The controller of the jumping state, set up for `scenario`.
    fn jump(e: &mut Engine, scenario: u32) -> u32 {
        for addr in [0x0101_1d78, 0x0101_7718, 0x0101_6248, 0x0126_7e30] {
            e.map(addr, 16);
        }
        e.set_global(0x0101_1d78, 0.0f32.to_bits());
        e.set_global(0x0101_7718, 3.0f32.to_bits());
        e.set_global(0x0101_6248, 0.5f32.to_bits());
        set_lanes(e, 0x0126_7e30, [0.0; 4]);
        let b = block(e, [0.0, 0.0, 1.0, 0.0]);
        let c = controller(e, b);
        let state = object(e, 0x10, &[(0x20, 0x0a00_0020)]);
        e.register(0x0a00_0020, nothing);
        e.register_double(GET_CURRENT_STATE, move |_, _| answer(state));
        e.register(UN_MARK_READ, nothing);
        e.register_double(GET_LINEAR_VELOCITY, |_, a| answer(a[0] + 0x10));
        e.register(GET_POSITION, nothing);
        e.register_double(EXTRACT_ANGLES, |e, a| {
            e.mem.set_f32(a[0] + 8, 52.25);
            Ret::default()
        });
        e.register_double(X87_SQRT, |_, _| Ret {
            st0: 2.0,
            ..Ret::default()
        });
        e.register(UPDATE_STATE, nothing);
        let proxy = e.mem.alloc(0x40);
        set_lanes(e, proxy + 0x10, [1.0, 2.0, 3.0, 4.0]);
        e.mem.set_u32(c + 8, if scenario == 2 { 0 } else { proxy });
        e.mem.set_u32(
            c + 0x520,
            match scenario {
                0 => 0,
                1 => 3,
                _ => 1,
            },
        );
        e.mem.set_u32(c + 0x414, 0xffff_ffff);
        e.mem.set_f32(c + 0x54c, 2.0);
        e.mem.set_f32(c + 0x540, -8.0);
        e.mem.set_u32(c + 0x3ec, 0x7000);
        e.mem.set_u32(c + 0x3f0, 5);
        let jip = if scenario >= 3 {
            engine_core::extend::jip_patches::FIXES
        } else {
            0
        };
        e.set_jip_patches(jip);
        let slot = engine_core::extend::SiteSlot::new(engine_core::extend::Owner::Jip, 0x00cd_4468);
        match scenario {
            3 => e.on_site(slot, |_, _| Some(0)),
            4 => e.on_site(slot, |_, _| None),
            _ => {}
        }
        c
    }

    #[test]
    fn jumping_update_launches_or_applies_the_state() {
        Diff::new(entry!(
            0x00cd_4280,
            states::bhk_character_state_jumping_update(Ptr, Ptr)
        ))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .goes_by_address(&[UPDATE_STATE])
        .setup(|e, c| vec![e.mem.alloc(0x20), jump(e, c.word(0))])
        .run()
        .assert_same();
    }

    /// The controller of the on-ground state, set up for `scenario`.
    fn ground(e: &mut Engine, this: u32, scenario: u32) -> u32 {
        for (addr, bits) in [
            (0x0101_3d84, 2.0f32.to_bits()),
            (0x0126_86e4, 4.0f32.to_bits()),
        ] {
            e.map(addr, 8);
            e.set_global(addr, bits);
        }
        e.map(0x0101_1588, 8);
        e.mem.set_f64(0x0101_1588, 0.5);
        e.map(0x0102_40c0, 8);
        e.mem.set_f64(0x0102_40c0, 0.5);
        let b = block(e, [0.0, 0.0, 1.0, 0.0]);
        let c = controller(e, b);
        e.register(FALL_START, |e, a| {
            e.mem.set_f32(a[1] + 8, 42.0);
            Ret::default()
        });
        e.register(GET_POSITION, |e, a| {
            set_lanes(e, a[1], [3.0, 4.0, 0.0, 1.0]);
            Ret::default()
        });
        e.register_double(CALCULATE_MOVEMENT, |e, a| {
            set_lanes(e, a[1], [9.0, 9.0, 9.0, 0.0]);
            Ret::default()
        });
        e.register(APPLY_VELOCITY_MOD, nothing);
        e.register(UPDATE_STATE, nothing);
        let state = object(e, 0x10, &[(0x20, 0x0a00_0020)]);
        e.register(0x0a00_0020, nothing);
        e.register_double(GET_CURRENT_STATE, move |_, _| answer(state));
        e.mem.set_f32(c + 0x54c, 8.0);
        e.mem.set_f32(c + 0x568, 0.5);
        e.mem.set_f32(c + 0x4e8, 0.25);
        set_lanes(e, c + 0x4f0, [1.0, 2.0, 3.0, 0.0]);
        set_lanes(e, c + 0x510, [0.1, 0.2, 0.3, 0.0]);
        set_lanes(e, c + 0x620, [0.0; 4]);
        match scenario {
            0 => {
                e.mem.set_u32(c + 0x414, 0);
                e.mem.set_u8(c + 0x610, 0);
                e.mem.set_u8(this + 8, 1);
            }
            1 => {
                e.mem.set_u32(c + 0x414, 0x100);
                e.mem.set_u8(c + 0x610, 1);
                e.mem.set_u32(c + 0x520, 0xb);
            }
            2 => {
                e.mem.set_u32(c + 0x414, 0x100);
                e.mem.set_u8(c + 0x610, 1);
                e.mem.set_u32(c + 0x520, 0xb);
                e.set_global(0x0126_86e4, 100.0f32.to_bits());
            }
            3 => {
                e.mem.set_u32(c + 0x414, 0x100 | 0x400);
                e.mem.set_u32(c + 0x520, 1);
            }
            4 => {
                e.mem.set_u32(c + 0x414, 0x100 | 0x800);
                e.mem.set_u32(c + 0x520, 0xb);
            }
            _ => {
                e.mem.set_u32(c + 0x414, 0x100);
                e.mem.set_u32(c + 0x520, 5);
            }
        }
        c
    }

    #[test]
    fn on_ground_update_walks_leaves_or_clears_the_marker() {
        Diff::new(entry!(
            0x00cd_4800,
            states::bhk_character_state_on_ground_update(Ptr, Ptr)
        ))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .goes_by_address(&[UPDATE_STATE, APPLY_VELOCITY_MOD])
        .setup(|e, c| {
            let this = e.mem.alloc(0x20);
            let ctl = ground(e, this, c.word(0));
            vec![this, ctl]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn projectile_get_type_answers_six() {
        Diff::new(entry!(
            0x00cd_3c80,
            states::bhk_character_state_projectile_get_type() -> u32
        ))
        .family(&engine_typed::havok::HAVOK)
        .run()
        .assert_same();
    }

    #[test]
    fn projectile_constructor_stores_the_type_and_the_vtable() {
        Diff::new(entry!(
            0x00cd_3c90,
            states::fn_00cd3c90(Ptr) -> Ptr
        ))
        .family(&engine_typed::havok::HAVOK)
        .setup(|e, _| {
            let this = e.mem.alloc(0x10);
            e.mem.set_u16(this + 6, 9);
            vec![this]
        })
        .run()
        .assert_same();
    }

    /// The controller of the projectile state, set up for `scenario`.
    fn projectile(e: &mut Engine, scenario: u32) -> u32 {
        for addr in [0x0107_0218, 0x0101_7130, 0x0101_1d78, 0x010c_7160] {
            e.map(addr, 16);
        }
        e.set_global(0x0107_0218, (-1.0e8f32).to_bits());
        e.set_global(0x0101_7130, 50000.0f32.to_bits());
        e.set_global(0x0101_1d78, 0u32);
        e.set_global(0x010c_7160, 0u32);
        let b = block(e, [1.0, 2.0, 3.0, 4.0]);
        let c = controller(e, b);
        e.register_double(CALCULATE_MOVEMENT, |e, a| {
            let first = e.mem.f32(a[1]);
            e.mem.set_f32(a[1], first + 100.0);
            Ret::default()
        });
        e.register_double(GET_POSITION, |e, a| {
            set_lanes(e, a[1], [10.0, 20.0, 30.0, 0.0]);
            Ret::default()
        });
        e.register(UPDATE_STATE, nothing);
        for (offset, value) in [
            (0x4a0, [0.5, 0.25, 0.125, 0.0]),
            (0x4c0, [0.0, 1.0, 0.0, 0.0]),
            (0x4d0, [0.0, 0.0, 1.0, 0.0]),
            (0x4f0, [3.0, 4.0, 5.0, 6.0]),
            (0x510, [7.0, 8.0, 9.0, 10.0]),
        ] {
            set_lanes(e, c + offset, value);
        }
        e.mem.set_f32(c + 0x534, 2.5);
        e.mem
            .set_f32(c + 0x54c, if scenario == 2 { 0.0 } else { 2.0 });
        e.mem
            .set_f32(c + 0x53c, if scenario == 1 { 25.0 } else { 35.0 });
        e.mem.set_f32(c + 0x4e8, 0.5);
        match scenario {
            0 => {
                e.mem.set_f32(c + 0x4f0, -2.0e8);
                e.mem.set_u32(c + 0x520, 0xb);
            }
            1 => e.mem.set_u32(c + 0x520, 0xb),
            2 => e.mem.set_u32(c + 0x520, 5),
            _ => e.mem.set_u32(c + 0x520, 0xb),
        }
        c
    }

    #[test]
    fn projectile_update_moves_and_lifts_or_applies_the_state() {
        Diff::new(entry!(
            0x00cd_3cb0,
            states::bhk_character_state_projectile_update(Ptr, Ptr)
        ))
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .goes_by_address(&[UPDATE_STATE])
        .setup(|e, c| vec![e.mem.alloc(0x20), projectile(e, c.word(0))])
        .run()
        .assert_same();
    }

    /// The controller of the swimming state, set up for `scenario`.
    fn swim(e: &mut Engine, scenario: u32) -> u32 {
        for (addr, bits) in [
            (0x0101_6410, 3.0f32.to_bits()),
            (0x0101_6248, 0.5f32.to_bits()),
            (0x0126_86e0, 4.0f32.to_bits()),
            (0x0126_7e30, 0u32),
        ] {
            e.map(addr, 8);
            e.set_global(addr, bits);
        }
        e.map(0x0101_1588, 8);
        e.mem.set_f64(0x0101_1588, 0.5);
        e.map(0x0102_0758, 8);
        e.mem.set_f64(0x0102_0758, 0.5);
        set_lanes(e, 0x0126_7e30, [0.0; 4]);
        let b = block(e, [0.0, 0.0, -1.0, 0.0]);
        let c = controller(e, b);
        e.register_double(CALCULATE_MOVEMENT, |e, a| {
            set_lanes(e, a[1], [1.0, 2.0, 3.0, 0.0]);
            Ret::default()
        });
        e.register(APPLY_VELOCITY_MOD, nothing);
        e.register(UPDATE_STATE, nothing);
        e.register(UN_MARK_READ, nothing);
        e.register_double(GET_PROXY_POSITION, |_, a| answer(a[0] + 0x30));
        set_lanes(e, c + 0x4f0, [1.0, 2.0, 3.0, 0.0]);
        set_lanes(e, c + 0x510, [0.25, 0.5, 0.75, 0.0]);
        set_lanes(e, c + 0x4c0, [0.0, 1.0, 0.0, 0.0]);
        set_lanes(e, c + 0x4d0, [0.0, 0.0, 1.0, 0.0]);
        set_lanes(e, c + 0x4a0, [0.5, 0.25, 0.125, 0.0]);
        set_lanes(e, c + 0x450, [0.0, 0.0, 1.0, 0.0]);
        e.mem.set_f32(c + 0x54c, 10.0);
        e.mem.set_f32(c + 0x4e8, 0.5);
        e.mem.set_f32(c + 0x578, -2.0);
        e.mem.set_f32(c + 0x560, 0.0);
        e.mem.set_f32(c + 0x564, 2.0);
        match scenario {
            0 => {
                e.mem.set_f32(c + 0x53c, 1.0);
                e.mem.set_u32(c + 0x520, 5);
                e.mem.set_u32(c + 0x414, 0x100);
            }
            1 => {
                e.mem.set_f32(c + 0x53c, 1.0);
                e.mem.set_u32(c + 0x520, 1);
            }
            2 => {
                e.mem.set_f32(c + 0x53c, 1.0);
                e.mem.set_f32(c + 0x560, 1.0);
                e.mem.set_u32(c + 0x520, 5);
            }
            3 => {
                e.mem.set_f32(c + 0x53c, 1.0);
                e.mem.set_f32(c + 0x560, 1.0);
                e.mem.set_f32(c + 0x54c, 1.0);
                e.mem.set_u32(c + 0x520, 5);
            }
            4 => {
                e.mem.set_f32(c + 0x53c, 1.0);
                e.mem.set_u32(c + 0x520, 1);
                e.mem.set_u32(c + 0x414, 0x400);
            }
            5 => {
                e.mem.set_f32(c + 0x53c, 100.0);
                e.mem.set_u32(c + 0x520, 5);
            }
            _ => {
                e.mem.set_f32(c + 0x53c, 100.0);
                e.mem.set_u32(c + 0x520, 0);
            }
        }
        c
    }

    #[test]
    fn swimming_update_handles_the_water_depth() {
        Diff::new(entry!(
            0x00cd_44e0,
            states::bhk_character_state_swimming_update(Ptr, Ptr)
        ))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .goes_by_address(&[UPDATE_STATE, APPLY_VELOCITY_MOD])
        .setup(|e, c| vec![e.mem.alloc(0x20), swim(e, c.word(0))])
        .run()
        .assert_same();
    }
}

/// `bhkCharacterPointCollector` and the arrays it manages.
mod point_collector {
    use super::*;
    use engine_typed::havok::character_point_collector as pc;
    use engine_typed::havok::character_point_collector::BhkCharacterPointCollector;

    const SCRATCH: u32 = 0x0600_0000;
    const ROUTER: u32 = 0x0610_0000;
    const ALLOCATOR: u32 = ROUTER + 0x100;
    const ALLOCATOR_TABLE: u32 = ROUTER + 0x200;
    const ALLOCATOR_FREE_SIZED: u32 = 0x0700_0008;
    const ALLOCATOR_FREE: u32 = 0x0700_0010;
    const LISTENER: u32 = 0x0620_0000;
    const LISTENER_TABLE: u32 = 0x0620_0100;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const RESERVE_MORE: u32 = 0x00c9_0940;
    const REFERENCE_ADD: u32 = 0x00c9_0510;
    const REFERENCE_REMOVE: u32 = 0x00c9_05b0;
    const SET_ROTATED_DIR: u32 = 0x00c7_f700;
    const ALL_COLLECTOR_DESTRUCT: u32 = 0x0062_11b0;
    const CRT_00EC9F70: u32 = 0x00ec_9f70;
    const EARLY_OUT: u32 = 0x0104_da48;
    const SLOPE_CONSTANT: u32 = 0x010c_b310;
    const SIGN_MASK: u32 = 0x010c_44d0;
    const ZERO: u32 = 0x0101_1d78;
    const THREE: u32 = 0x0101_7718;
    const HALF: u32 = 0x0101_6248;

    const POINT_SIZE: u32 = 0x70;
    const HITS: u32 = 0x10;
    const OBJECTS: u32 = 0x3a4;
    const STATES: u32 = 0x3b0;
    const POINTS: u32 = 0x3bc;

    /// The collector's world, as the translation's own tests build it: doubles for its callees,
    /// the allocator, the listener and the exe image's constants.
    fn world(e: &mut Engine) -> Ptr<BhkCharacterPointCollector> {
        for a in [
            RESERVE_MORE,
            REFERENCE_ADD,
            REFERENCE_REMOVE,
            SET_ROTATED_DIR,
            ALL_COLLECTOR_DESTRUCT,
            CRT_00EC9F70,
            ALLOCATOR_FREE_SIZED,
            ALLOCATOR_FREE,
            0x0700_001c,
            0x0700_0020,
        ] {
            e.register(a, nothing);
        }
        for page in [
            0x0104_d000,
            0x010c_b000,
            0x010c_4000,
            0x0101_1000,
            0x0101_7000,
            0x0101_6000,
        ] {
            e.map(page, 0x1000);
        }
        e.map(SCRATCH, 0x10000);
        e.map(ROUTER, 0x1000);
        e.map(LISTENER, 0x1000);
        e.mem.set_u32(EARLY_OUT, 0x7f7f_ffee);
        e.set_global(SLOPE_CONSTANT, 0.25f64);
        for i in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * i, 0x8000_0000);
        }
        e.set_global(THREE, 3.0f32);
        e.set_global(HALF, 0.5f32);
        e.register(MEMORY_ROUTER, |_, _| ROUTER.into_ret());
        e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_TABLE);
        for slot in 0..0x10 {
            e.mem
                .set_u32(ALLOCATOR_TABLE + 4 * slot, 0x0700_0000 + 4 * slot);
            e.mem
                .set_u32(LISTENER_TABLE + 4 * slot, 0x0700_0000 + 4 * slot);
        }
        e.mem.set_u32(LISTENER, LISTENER_TABLE);
        e.new_object::<BhkCharacterPointCollector>()
    }

    /// An `hkArray` at `array` with its own storage of `capacity` elements.
    fn array(e: &mut Engine, array: u32, element: u32, capacity: u32, size: u32) -> u32 {
        let data = e.mem.alloc(element * capacity);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, size);
        e.mem.set_u32(array + 8, capacity);
        data
    }

    /// A hit with a state, an x position and the normal (1, 0, 0).
    fn hit(e: &mut Engine, at: u32, state: u32, x: f32) {
        e.mem.set_f32(at, x);
        e.mem.set_f32(at + 0x10, 1.0);
        e.mem.set_u32(at + 0x24, state);
        e.mem.set_u32(at + 0x30, 0xabc0 + state);
    }

    #[test]
    fn reset_empties_the_hits() {
        Diff::new(entry!(
            0x00cd_3290,
            pc::bhk_character_point_collector_reset(Ptr<BhkCharacterPointCollector>)
        ))
        .family(&engine_typed::havok::HAVOK)
        .setup(|e, _| {
            e.map(EARLY_OUT, 4);
            e.mem.set_u32(EARLY_OUT, 0x7f7f_ffee);
            let c = e.new_object::<BhkCharacterPointCollector>();
            e.set(c, BhkCharacterPointCollector::m_hitsSize, 5);
            vec![c.addr()]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn constructor_sets_up_empty_arrays() {
        Diff::new(entry!(
            0x00cd_3410,
            pc::bhk_character_point_collector_ctor(
                Ptr<BhkCharacterPointCollector>,
                Ptr<BhkCharacterPointCollector>,
            ) -> Ptr<BhkCharacterPointCollector>
        ))
        .family(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[0, 0x1234])])
        .setup(|e, c| {
            e.map(EARLY_OUT, 4);
            e.mem.set_u32(EARLY_OUT, 0x7f7f_ffee);
            let collector = e.new_object::<BhkCharacterPointCollector>();
            vec![collector.addr(), c.word(0)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn filter_removes_hits_behind_others() {
        Diff::new(entry!(
            0x00cd_3080,
            pc::fn_00cd3080(Ptr<BhkCharacterPointCollector>)
        ))
        .family(&engine_typed::havok::HAVOK)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let collector = e.new_object::<BhkCharacterPointCollector>();
            let t = collector.addr();
            let data = array(e, t + HITS, POINT_SIZE, 8, 4);
            hit(e, data, 1, 0.0);
            hit(
                e,
                data + 0x70,
                0,
                if c.word(0) == 1 { f32::NAN } else { -1.0 },
            );
            hit(e, data + 0xe0, 0, -5.0);
            hit(e, data + 0x150, 0, 9.0);
            let start = e.new_object::<BhkCharacterPointCollector>();
            let theirs = array(e, start.addr() + HITS, POINT_SIZE, 1, 1);
            hit(e, theirs, 1, 10.0);
            e.set(
                collector,
                BhkCharacterPointCollector::pStartCollector,
                start,
            );
            vec![t]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn handle_collisions_reports_and_drops_departed_objects() {
        Diff::new(entry!(
            0x00cd_32b0,
            pc::bhk_character_point_collector_handle_collisions(Ptr<BhkCharacterPointCollector>)
        ))
        .goes_by_address(&[0x00cd_3290])
        .translation_calls_plainly(&[0x00cd_3290])
        .setup(|e, _| {
            let collector = world(e);
            let t = collector.addr();
            e.set(collector, BhkCharacterPointCollector::m_hitsSize, 3);
            let objects = array(e, t + OBJECTS, 4, 2, 2);
            let states = array(e, t + STATES, 4, 2, 2);
            let points = array(e, t + POINTS, POINT_SIZE, 2, 2);
            let (first, second) = (SCRATCH + 0x100, SCRATCH + 0x200);
            e.mem.set_u32(objects, first);
            e.mem.set_u32(objects + 4, second);
            e.mem.set_u32(first + 0x2c, 0x0e);
            e.mem.set_u32(second + 0x2c, 0x90);
            e.mem.set_u32(states, 1);
            e.mem.set_u32(states + 4, 0);
            let collidable = SCRATCH + 0x300;
            e.mem.set_u8(collidable + 0x10, 0x20);
            e.mem.set_u32(collidable + 0x28, SCRATCH + 0x400);
            e.mem.set_u32(SCRATCH + 0x750, SCRATCH + 0x800);
            e.mem.set_u32(SCRATCH + 0x820, LISTENER);
            for i in 0..2 {
                e.mem.set_u32(points + POINT_SIZE * i + 0x48, collidable);
                e.mem.set_u32(points + POINT_SIZE * i + 0x60, 0x100 + i);
            }
            vec![t]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn destructor_releases_and_frees_the_arrays() {
        Diff::new(entry!(
            0x00cd_3490,
            pc::bhk_character_point_collector_dtor(Ptr<BhkCharacterPointCollector>)
        ))
        .setup(|e, _| {
            let collector = world(e);
            let t = collector.addr();
            let objects = array(e, t + OBJECTS, 4, 2, 2);
            e.mem.set_u32(objects, 0x11);
            e.mem.set_u32(objects + 4, 0x22);
            let points = array(e, t + POINTS, POINT_SIZE, 3, 1);
            e.mem.set_u32(t + STATES + 8, 0x8000_0004);
            vec![t]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn deleting_destructor_frees_with_bit_0() {
        Diff::new(entry!(
            0x00cd_3ad0,
            pc::bhk_character_point_collector_scalar_deleting_destructor(
                Ptr<BhkCharacterPointCollector>,
                u8,
            ) -> Ptr<
                BhkCharacterPointCollector,
            >
        ))
        .inputs(&[Input::Of(&[0, 1])])
        .goes_by_address(&[0x00cd_3490])
        .translation_calls_plainly(&[0x00cd_3490])
        .setup(|e, c| {
            let collector = world(e);
            let t = collector.addr();
            array(e, t + OBJECTS, 4, 2, 0);
            array(e, t + POINTS, POINT_SIZE, 2, 0);
            array(e, t + STATES, 4, 2, 0);
            vec![t, c.word(0)]
        })
        .run()
        .assert_same();
    }

    const EVENT: u32 = SCRATCH + 0x1000;
    const BODY_A: u32 = SCRATCH + 0x1100;
    const BODY_B: u32 = SCRATCH + 0x1200;
    const ROOT_B: u32 = SCRATCH + 0x1300;
    const OBJECT: u32 = ROOT_B + 0x40;
    const SHAPE: u32 = SCRATCH + 0x1400;

    /// An `addCdPoint` world: body A (no parent, key 0x11), body B (key 0x22) under a root whose
    /// owner offset is 0x40, on a triangle shape; `scenario` changes the object's flags, its
    /// state and the arrays.
    fn add_engine(e: &mut Engine, scenario: u32) -> u32 {
        let collector = world(e);
        let t = collector.addr();
        for (i, v) in [1.0f32, 2.0, 3.0, 0.0, 0.0, 0.0, 1.0, 0.0]
            .into_iter()
            .enumerate()
        {
            e.mem.set_f32(EVENT + 4 * i as u32, v);
        }
        e.mem.set_u32(EVENT + 0x20, BODY_A);
        e.mem.set_u32(EVENT + 0x24, BODY_B);
        e.mem.set_u32(BODY_A + 4, 0x11);
        e.mem.set_u32(BODY_B, SHAPE);
        e.mem.set_u32(BODY_B + 4, 0x22);
        e.mem.set_u32(BODY_B + 8, 0x5150);
        e.mem.set_u32(BODY_B + 0xc, ROOT_B);
        e.mem.set_u8(ROOT_B + 0x10, 0x40);
        e.mem.set_u8(OBJECT + 0x28, 1);
        e.mem.set_u32(SHAPE + 0xc, 3);
        e.mem.set_f32(SHAPE + 0x30, 1.0);
        e.mem.set_f32(SHAPE + 0x40, 1.0);
        e.mem.set_f32(SHAPE + 0x44, 1.0);
        array(e, t + OBJECTS, 4, 4, 0);
        array(e, t + STATES, 4, 4, 0);
        array(e, t + POINTS, POINT_SIZE, 4, 0);
        e.mem.set_u32(t + HITS, t + 0x20);
        e.mem.set_u32(t + HITS + 8, 0x8000_0008);
        e.register(CRT_00EC9F70, |_, _| 0.5f64.into_ret());
        match scenario {
            1 => {
                e.mem.set_u32(t + OBJECTS + 4, 1);
                e.mem.set_u32(e.mem.u32(t + OBJECTS), OBJECT);
                e.mem.set_u32(t + STATES + 4, 1);
                e.mem.set_u32(e.mem.u32(t + STATES), 1);
                e.register(CRT_00EC9F70, |_, _| 2.0f64.into_ret());
                e.register(SET_ROTATED_DIR, |e, a| {
                    let z = e.mem.f32(a[0] + 8);
                    e.mem.set_f32(a[0] + 8, -z);
                    Ret::default()
                });
            }
            2 => {
                e.mem.set_u8(OBJECT + 0x28, 0);
                e.mem.set_u32(OBJECT + 0x2c, 0x1f);
                e.mem.set_u32(SHAPE + 0xc, 2);
            }
            3 => {
                e.mem.set_u32(t + OBJECTS + 8, 0);
                e.register(RESERVE_MORE, |e, a| {
                    let data = e.mem.alloc(0x400);
                    e.mem.set_u32(a[1], data);
                    e.mem.set_u32(a[1] + 8, 4);
                    Ret::default()
                });
            }
            _ => {}
        }
        t
    }

    #[test]
    fn add_cd_point_records_objects_and_hits() {
        Diff::new(entry!(
            0x00cd_36a0,
            pc::bhk_character_point_collector_add_cd_point(Ptr<BhkCharacterPointCollector>, u32)
        ))
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .goes_by_address(&[0x00cd_3080])
        .translation_calls_plainly(&[0x00cd_3080])
        .setup(|e, c| vec![add_engine(e, c.word(0)), EVENT])
        .run()
        .assert_same();
    }
}

/// `bhkCapsuleShape` and its Cinfo.
mod capsule_shape {
    use super::*;
    use engine_typed::havok::capsule_shape as cs;

    const ALLOC_SLOT: u32 = 0x7000_0004;
    const COPY_MEMBERS_SLOT: u32 = 0x7000_00c4;
    const CREATE_CINFO_SLOT: u32 = 0x7000_00b4;
    const SET_HK_OBJECT_SLOT: u32 = 0x7000_008c;
    const POST_INIT_SLOT: u32 = 0x7000_00bc;
    const BUILD_DISPLAY_SLOT: u32 = 0x7000_00dc;
    const DISPLAY_SLOT: u32 = 0x7000_0010;
    const SHAPE_VTABLE: u32 = 0x7001_1000;
    const ALLOCATOR_VTABLE: u32 = 0x7001_2000;
    const DISPLAY_VTABLE: u32 = 0x7001_3000;
    const ROUTER_OBJECT: u32 = 0x7100_0000;

    const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
    const OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
    const CONVEX_DESTRUCT: u32 = 0x00c9_fb00;
    const CONVEX_COPY_CINFO: u32 = 0x00c9_fb70;
    const CONVEX_LOAD_BINARY: u32 = 0x00c9_fbc0;
    const CONVEX_GET_VIEWER_STRINGS: u32 = 0x00c9_fc50;
    const SHAPE_COPY_MEMBERS: u32 = 0x00c8_4df0;
    const CLONE_LOCK: u32 = 0x00c8_76f0;
    const CLONE_UNLOCK: u32 = 0x00c8_7700;
    const OPERATOR_NEW: u32 = 0x00aa_13e0;
    const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const HAVOK_CAPSULE_CONSTRUCT: u32 = 0x00d2_2590;
    const DISPLAY_CAPSULE_CONSTRUCT: u32 = 0x00d2_2dc0;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const COPY_VECTOR: u32 = 0x004b_4db0;
    const ZERO_VECTOR: u32 = 0x0126_7e30;
    const CLOSEST_POINT_ON_SEGMENT: u32 = 0x00d2_30e0;
    const X87_SQRT: u32 = 0x00ec_6040;
    const GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
    const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;

    const BASE_VTABLE_A: u32 = 0x0103_0bf4;
    const BASE_VTABLE_B: u32 = 0x0103_0b0c;
    const BASE_VTABLE_C: u32 = 0x0103_0a24;
    const CAPSULE_SHAPE_VTABLE: u32 = 0x0106_6e2c;
    const BASE_COUNT_A: u32 = 0x0126_80f8;
    const BASE_COUNT_B: u32 = 0x0126_8274;
    const BASE_COUNT_C: u32 = 0x0126_8250;
    const CAPSULE_SHAPE_COUNT: u32 = 0x0126_8324;
    const CAPSULE_SHAPE_RTTI: u32 = 0x0126_832c;
    const HAVOK_SCALE: u32 = 0x0126_8328;
    const DEFAULT_RADIUS: u32 = 0x010c_72bc;
    const ZERO: u32 = 0x0101_1d78;
    const THREE: u32 = 0x0101_7718;
    const HALF: u32 = 0x0101_6248;
    const DISPLAY_NAME: u32 = 0x010c_3f3c;

    /// The exe image's data range (constants and vtables) and the test's scratch range: the
    /// slots at `0x7000_xxxx` and the vtables up to `0x7001_3000`.
    fn data(e: &mut Engine) {
        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x7000_0000, 0x20000);
        e.map(ROUTER_OBJECT, 0x100);
    }

    fn set_vec(e: &mut Engine, address: u32, lanes: [f32; 4]) {
        set_lanes(e, address, lanes);
    }

    fn load_vec(e: &Engine, address: u32) -> [f32; 4] {
        [0, 1, 2, 3].map(|lane| e.mem.f32(address + 4 * lane))
    }

    /// Writes a vtable at `address` with the given slot targets (the rest zero).
    fn put_vtable_at(e: &mut Engine, address: u32, entries: &[(u32, u32)]) {
        for slot in (0..0x100u32).step_by(4) {
            e.mem.set_u32(address + slot, 0);
        }
        for (offset, target) in entries {
            e.mem.set_u32(address + offset, *target);
        }
    }

    /// A capsule shape with the vtable that has the slots the unit calls.
    fn shape(e: &mut Engine) -> u32 {
        for address in [SHAPE_VTABLE, CAPSULE_SHAPE_VTABLE] {
            put_vtable_at(
                e,
                address,
                &[
                    (0x8c, SET_HK_OBJECT_SLOT),
                    (0xb4, CREATE_CINFO_SLOT),
                    (0xbc, POST_INIT_SLOT),
                    (0xc4, COPY_MEMBERS_SLOT),
                    (0xdc, BUILD_DISPLAY_SLOT),
                ],
            );
        }
        let this = e.mem.alloc(0x14);
        e.mem.set_u32(this, SHAPE_VTABLE);
        this
    }

    /// The memory router whose allocator (virtual slot 4) hands out zeroed blocks.
    fn install_allocator(e: &mut Engine) {
        put_vtable_at(e, ALLOCATOR_VTABLE, &[(4, ALLOC_SLOT)]);
        e.mem.set_u32(ROUTER_OBJECT + 0x10, ROUTER_OBJECT + 0x20);
        e.mem.set_u32(ROUTER_OBJECT + 0x20, ALLOCATOR_VTABLE);
        e.register(MEMORY_ROUTER, |_, _| ROUTER_OBJECT.into_ret());
        e.register(ALLOC_SLOT, |e, a| e.mem.alloc(a[1]).into_ret());
    }

    #[test]
    fn destructor_runs_kill_then_the_convex_destructor() {
        Diff::new(entry!(
            0x00ca_acf0,
            cs::bhk_capsule_shape_destructor(Ptr<cs::BhkCapsuleShape>)
        ))
        .setup(|e, _| {
            data(e);
            e.register(SERIALIZABLE_KILL, nothing);
            e.register(CONVEX_DESTRUCT, nothing);
            let this = e.mem.alloc(0x14);
            e.mem.set_u32(CAPSULE_SHAPE_COUNT, 3);
            vec![this]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn three_lanes_are_replaced_and_the_fourth_kept() {
        Diff::new(entry!(0x00ca_ad60, cs::fn_00caad60(Ptr, Ptr)))
            .setup(|e, _| {
                data(e);
                let this = e.mem.alloc(0x20);
                let vector = e.mem.alloc(0x10);
                set_vec(e, this + 0x10, [1.0, 2.0, 3.0, 4.0]);
                set_vec(e, vector, [5.0, 6.0, 7.0, 8.0]);
                vec![this, vector]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn constructor_steps_through_the_base_classes() {
        Diff::new(entry!(
            0x00ca_ad90,
            cs::bhk_capsule_shape_constructor(Ptr<cs::BhkCapsuleShape>) -> Ptr
        ))
        .setup(|e, _| {
            data(e);
            e.register(OBJECT_CONSTRUCT, nothing);
            let this = e.mem.alloc(0x14);
            e.mem.set_u32(this + 0xc, 0xffff_ffff);
            e.mem.set_u32(this + 0x10, 0xffff_ffff);
            for (address, value) in [
                (BASE_COUNT_A, 1),
                (BASE_COUNT_B, 2),
                (BASE_COUNT_C, 3),
                (CAPSULE_SHAPE_COUNT, 4),
            ] {
                e.mem.set_u32(address, value);
            }
            vec![this]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copy_cinfo_copies_the_end_points_or_the_zero_vector() {
        Diff::new(entry!(
            0x00ca_ade0,
            cs::bhk_capsule_shape_copy_cinfo(
                Ptr<cs::BhkCapsuleShape>,
                Ptr<cs::HkCapsuleShapeCinfo>,
            )
        ))
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            data(e);
            e.register(CONVEX_COPY_CINFO, nothing);
            e.register(COPY_VECTOR, nothing);
            let this = e.mem.alloc(0x14);
            let capsule = e.mem.alloc(0x40);
            e.mem.set_u32(this + 8, capsule);
            let cinfo = e.mem.alloc(0x30);
            let this_arg = match c.word(0) {
                0 => this,
                1 => {
                    e.mem.set_u32(this + 8, 0);
                    this
                }
                _ => 0,
            };
            vec![this_arg, cinfo]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn create_object_allocates_and_constructs() {
        Diff::new(entry!(
            0x00ca_ae30,
            cs::bhk_capsule_shape_create_object() -> Ptr
        ))
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            data(e);
            e.register(OBJECT_CONSTRUCT, nothing);
            let block = e.mem.alloc(0x14);
            let succeeds = c.word(0) == 0;
            e.register_double(OPERATOR_NEW, move |_, _| {
                if succeeds {
                    answer(block)
                } else {
                    Ret::default()
                }
            });
            vec![]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copy_members_scales_the_cinfo_unless_the_scale_is_one() {
        Diff::new(entry!(
            0x00ca_aea0,
            cs::bhk_capsule_shape_copy_members(Ptr<cs::BhkCapsuleShape>, Ptr, Ptr)
        ))
        .inputs(&[Input::F32])
        .setup(|e, c| {
            data(e);
            e.register(SHAPE_COPY_MEMBERS, nothing);
            let this = shape(e);
            let cinfo = e.mem.alloc(0x30);
            e.register_double(CREATE_CINFO_SLOT, move |_, _| answer(cinfo));
            let process = e.mem.alloc(0x20);
            e.mem.set_f32(process + 0x10, c.f32(0));
            e.mem.set_f32(cinfo + 4, 0.5);
            for index in 0..8u32 {
                e.mem.set_f32(cinfo + 0x10 + 4 * index, index as f32 + 1.0);
            }
            vec![this, 0x5000, process]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn create_clone_copies_the_members_under_the_clone_lock() {
        Diff::new(entry!(
            0x00ca_af40,
            cs::bhk_capsule_shape_create_clone(Ptr<cs::BhkCapsuleShape>, Ptr) -> Ptr
        ))
        .goes_by_address(&[0x00ca_ae30])
        .translation_calls_plainly(&[0x00ca_ae30])
        .setup(|e, _| {
            data(e);
            e.register(CLONE_LOCK, nothing);
            e.register(CLONE_UNLOCK, nothing);
            e.register(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(OBJECT_CONSTRUCT, nothing);
            e.register(COPY_MEMBERS_SLOT, nothing);
            let this = shape(e);
            vec![this, 0x3000]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn create_cinfo_builds_the_cinfo_block_once() {
        Diff::new(entry!(
            0x00ca_b000,
            cs::bhk_capsule_shape_create_cinfo(Ptr<cs::BhkCapsuleShape>, Ptr) -> Ptr
        ))
        .inputs(&[Input::Of(&[0, 1])])
        .goes_by_address(&[0x00ca_ade0])
        .translation_calls_plainly(&[0x00ca_ade0])
        .setup(|e, c| {
            data(e);
            e.register_double(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(CONVEX_COPY_CINFO, nothing);
            e.register(COPY_VECTOR, nothing);
            e.set_global(DEFAULT_RADIUS, 0.25f32);
            let this = shape(e);
            if c.word(0) == 0 {
                e.mem.set_u32(this + 8, 0x5000);
            }
            let created = e.mem.alloc(4);
            e.mem.set_u8(created, 9);
            vec![this, created]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn init_builds_the_havok_capsule() {
        Diff::new(entry!(
            0x00ca_b0e0,
            cs::bhk_capsule_shape_init(Ptr<cs::BhkCapsuleShape>, Ptr, Ptr, f32)
        ))
        .inputs(&[Input::F32])
        .setup(|e, c| {
            data(e);
            install_allocator(e);
            e.register(HAVOK_CAPSULE_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(REMOVE_REFERENCE, nothing);
            e.register(SET_HK_OBJECT_SLOT, nothing);
            let this = shape(e);
            vec![this, 0x6000, 0x6010, c.f32(0).to_bits()]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn build_display_geometry_builds_the_display_capsule() {
        Diff::new(entry!(
            0x00ca_b1b0,
            cs::bhk_capsule_shape_build_display_geometry(Ptr<cs::BhkCapsuleShape>, Ptr, Ptr)
        ))
        .setup(|e, _| {
            data(e);
            install_allocator(e);
            e.set_global(DEFAULT_RADIUS, 0.25f32);
            e.register(CONVEX_COPY_CINFO, |e, a| {
                e.mem.set_f32(a[1] + 4, 2.5);
                Ret::default()
            });
            e.register(COPY_VECTOR, |e, a| {
                for i in 0..3 {
                    let w = e.mem.u32(a[1] + 4 * i);
                    e.mem.set_u32(a[0] + 4 * i, w);
                }
                Ret::default()
            });
            e.register(DISPLAY_CAPSULE_CONSTRUCT, |e, a| {
                let first = e.mem.bytes(a[1], 16);
                let second = e.mem.bytes(a[2], 16);
                e.mem.write(a[0] + 0x10, &first);
                e.mem.write(a[0] + 0x20, &second);
                e.mem.set_u32(a[0], DISPLAY_VTABLE);
                e.mem.set_u32(a[0] + 8, 0x5555);
                a[0].into_ret()
            });
            put_vtable_at(e, DISPLAY_VTABLE, &[(0x10, DISPLAY_SLOT)]);
            e.register(DISPLAY_SLOT, nothing);
            e.register(BUILD_DISPLAY_SLOT, nothing);
            let this = shape(e);
            let capsule = e.mem.alloc(0x40);
            e.mem.set_u32(this + 8, capsule);
            set_vec(e, capsule + 0x20, [1.0, 2.0, 3.0, 9.0]);
            set_vec(e, capsule + 0x30, [4.0, 5.0, 6.0, 9.0]);
            vec![this, 0x7000, 0x7010]
        })
        .run()
        .assert_same();
    }

    /// The closest-point setup: the transform, the contact and the sphere are built from
    /// `scenario`; the closest point is `(10, 0, 1, 1)`.
    fn closest_setup(e: &mut Engine, scenario: u32) -> Vec<u32> {
        data(e);
        e.register(CLOSEST_POINT_ON_SEGMENT, |e, a| {
            set_vec(e, a[3], [10.0, 0.0, 1.0, 1.0]);
            Ret::default()
        });
        e.register(X87_SQRT, |_, a| {
            let value = f64::from_bits((u64::from(a[1]) << 32) | u64::from(a[0]));
            Ret {
                st0: value.sqrt(),
                ..Ret::default()
            }
        });
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(HALF, 0.5f32);
        let this = shape(e);
        let capsule = e.mem.alloc(0x40);
        e.mem.set_u32(this + 8, capsule);
        e.mem.set_f32(capsule + 0x10, 0.5);
        set_vec(e, capsule + 0x20, [0.0, 0.0, 0.0, 0.0]);
        set_vec(e, capsule + 0x30, [0.0, 0.0, 2.0, 0.0]);
        let transform = e.mem.alloc(0x40);
        set_vec(e, transform, [1.0, 0.0, 0.0, 0.0]);
        set_vec(e, transform + 0x10, [0.0, 1.0, 0.0, 0.0]);
        set_vec(e, transform + 0x20, [0.0, 0.0, 1.0, 0.0]);
        set_vec(e, transform + 0x30, [10.0, 0.0, 0.0, 1.0]);
        let contact = e.mem.alloc(0x20);
        set_vec(e, contact + 0x10, [7.0, 7.0, 7.0, 7.0]);
        let sphere = e.mem.alloc(0x10);
        match scenario {
            0 => set_vec(e, sphere, [11.0, 0.0, 1.0, 0.75]),
            1 => set_vec(e, sphere, [10.0, 0.0, 1.0, 0.75]),
            _ => {
                set_vec(e, sphere, [1000.0, 0.0, 1.0, 0.75]);
                e.mem.set_f32(sphere + 0xc, 0.0);
            }
        }
        vec![this, sphere, transform, contact]
    }

    #[test]
    fn get_closest_points_writes_the_contact_or_answers_false() {
        Diff::new(entry!(
            0x00ca_b3c0,
            cs::bhk_capsule_shape_get_closest_points(
                Ptr<cs::BhkCapsuleShape>,
                Ptr,
                Ptr,
                Ptr,
            ) -> bool
        ))
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| closest_setup(e, c.word(0)))
        .run()
        .assert_same();
    }

    #[test]
    fn constructor_with_points_scales_and_inits() {
        Diff::new(entry!(
            0x00ca_b710,
            cs::bhk_capsule_shape_constructor_with_points(
                Ptr<cs::BhkCapsuleShape>,
                Ptr,
                Ptr,
                f32,
            ) -> Ptr
        ))
        .inputs(&[Input::F32])
        .goes_by_address(&[0x00ca_b0e0])
        .translation_calls_plainly(&[0x00ca_b0e0])
        .setup(|e, c| {
            data(e);
            e.register(OBJECT_CONSTRUCT, nothing);
            install_allocator(e);
            e.register(HAVOK_CAPSULE_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(REMOVE_REFERENCE, nothing);
            e.register(SET_HK_OBJECT_SLOT, nothing);
            e.set_global(HAVOK_SCALE, 2.0f32);
            let this = shape(e);
            let point_a = e.mem.alloc(0x10);
            let point_b = e.mem.alloc(0x10);
            set_vec(e, point_a, [1.0, 2.0, 3.0, 4.0]);
            set_vec(e, point_b, [5.0, 6.0, 7.0, 8.0]);
            vec![this, point_a, point_b, c.f32(0).to_bits()]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn init_from_cinfo_copies_and_posts() {
        Diff::new(entry!(
            0x00ca_b820,
            cs::bhk_capsule_shape_init_from_cinfo(
                Ptr<cs::BhkCapsuleShape>,
                Ptr<cs::HkCapsuleShapeCinfo>,
            )
        ))
        .goes_by_address(&[0x00ca_b0e0])
        .translation_calls_plainly(&[0x00ca_b0e0])
        .setup(|e, _| {
            data(e);
            install_allocator(e);
            e.register(HAVOK_CAPSULE_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(REMOVE_REFERENCE, nothing);
            e.register(SET_HK_OBJECT_SLOT, nothing);
            e.register(POST_INIT_SLOT, nothing);
            let this = shape(e);
            let cinfo = e.mem.alloc(0x30);
            e.mem.set_f32(cinfo + 4, 0.75);
            set_vec(e, cinfo + 0x10, [1.0, 2.0, 3.0, 4.0]);
            set_vec(e, cinfo + 0x20, [5.0, 6.0, 7.0, 8.0]);
            vec![this, cinfo]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn viewer_strings_append_the_class_name() {
        Diff::new(entry!(
            0x00ca_b8c0,
            cs::bhk_capsule_shape_get_viewer_strings(Ptr<cs::BhkCapsuleShape>, Ptr)
        ))
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            data(e);
            e.register(CONVEX_GET_VIEWER_STRINGS, nothing);
            e.register_double(GET_VIEWER_STRING, |_, _| answer(0x1234));
            e.register(STRING_ARRAY_SET_SIZE, nothing);
            e.register(STRING_ARRAY_SET_AT, nothing);
            e.mem.set_u32(CAPSULE_SHAPE_RTTI, 0x5678);
            let this = shape(e);
            let strings = e.mem.alloc(0x40);
            if c.word(0) == 0 {
                e.mem.set_u16(strings + 8, 1);
                e.mem.set_u16(strings + 0xa, 1);
                e.mem.set_u16(strings + 0xe, 2);
            } else {
                e.mem.set_u16(strings + 8, 4);
                e.mem.set_u16(strings + 0xa, 1);
                e.mem.set_u16(strings + 0xe, 2);
            }
            vec![this, strings]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn load_binary_swaps_the_end_points_unless_the_flag_is_one() {
        Diff::new(entry!(
            0x00cc_d330,
            cs::bhk_capsule_shape_load_binary(Ptr<cs::BhkCapsuleShape>, Ptr)
        ))
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            data(e);
            e.register(CONVEX_LOAD_BINARY, nothing);
            let this = shape(e);
            let cinfo = e.mem.alloc(0x30);
            for offset in (0x10..=0x2c).step_by(4) {
                e.mem.set_u32(cinfo + offset, 0x0102_0304 + offset);
            }
            e.register_double(CREATE_CINFO_SLOT, move |_, _| answer(cinfo));
            let stream = e.mem.alloc(0x200);
            e.mem.set_u8(stream + 0x1e5, c.word(0) as u8);
            vec![this, stream]
        })
        .run()
        .assert_same();
    }
}
