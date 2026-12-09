//! Differential tests for `combat_utilities::facing` (`009a64d0`..`009a6d70`).

use engine as _;
use engine_core::entry;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::ai::combat_utilities::facing;
use engine_typed::ai::AI;
use engine_typed::{cell_refs, draw_f, extra_data, game_update, magic, multibound};

const ROUNDING_BY_THREAD: [u16; 5] = [0x007f, 0x047f, 0x087f, 0x0c7f, 0x027f];

/// Exe globals and constants read by `facing` and its direct callees.
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
const ZERO_POINT: u32 = 0x011f_426c;
const PROJECTILE_NODE_NAME: u32 = 0x0102_cb10;
const TARGET_MAP_OWNER: u32 = 0x011f_1958;
const MIN_PROJECTION_DISTANCE: u32 = 0x011a_5594;
const SECTOR_COUNT: u32 = 0x011a_558c;
const SECTOR_SPREAD: u32 = 0x011a_5590;

const MINIMUM_LENGTH: u32 = 0x0101_7cf8;
const DOUBLE_ZERO: u32 = 0x0101_2060;
const DOUBLE_ONE: u32 = 0x0101_2070;
const DOUBLE_TWO: u32 = 0x0101_1590;
const DOUBLE_HALF: u32 = 0x0101_1588;
const DOUBLE_MINUS_ONE: u32 = 0x0101_a6b0;
const DOUBLE_FLT_MAX: u32 = 0x0102_31b0;
const DOUBLE_DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const DOUBLE_RADIANS_TO_DEGREES: u32 = 0x0102_f248;
const DOUBLE_128: u32 = 0x0102_e430;
const DOUBLE_180: u32 = 0x0104_ed58;
const DOUBLE_360: u32 = 0x0103_c348;
const DOUBLE_3: u32 = 0x0102_1928;
const DOUBLE_PI: u32 = 0x0101_ff40;
const DOUBLE_TWO_PI: u32 = 0x0101_ff48;
const DOUBLE_MINUS_PI: u32 = 0x0101_ff58;
const FLOAT_THREE_HALVES_PI: u32 = 0x0101_ff34;
const FLOAT_HALF_PI: u32 = 0x0101_ff38;
const FLOAT_FLT_MIN: u32 = 0x0102_efc4;

const SETTING_AI_COMBAT_SLOPE_DIFFERENCE: u32 = 0x011c_e4a0;
const SETTING_COMBAT_OVERHEAD_HIT_CONE_ANGLE: u32 = 0x011c_eb80;
const SETTING_COMBAT_SWEEP_HIT_CONE_ANGLE: u32 = 0x011c_fa04;
const SETTING_COMBAT_UPPERCUT_HIT_CONE_ANGLE: u32 = 0x011c_fe44;
const SETTING_COMBAT_HIT_CONE_ANGLE: u32 = 0x011c_fa58;
const SETTING_COMBAT_DEAD_ACTOR_HIT_CONE_MULT: u32 = 0x011c_fda4;
const EMPTY_SETTING_VALUE: u32 = 0x0120_2800;

/// Exe callees reached by `e.call` or `e.vcall` (plus cross-chunk stubs while unpopulated).
const REFR_GET_DISTANCE_FROM_REFERENCE: u32 = 0x0057_23b0;
const ACTOR_GET_FORWARD_LENGTH: u32 = 0x008b_e420;
const PROCESS_ANGLE_8E26A0: u32 = 0x008e_26a0;
const WEAPON_VALUE_6447F0: u32 = 0x0064_47f0;
const CALC_WEAPON_REACH: u32 = 0x0064_63e0;
const ANIMATION_SEQUENCE_DATA: u32 = 0x0048_f7f0;
const FIND_NODE: u32 = 0x004a_ae30;
const GET_UNCLAMPED_Z_ANGLE_FROM_VECTOR: u32 = 0x004b_1550;
const CLAMP_ANGLE: u32 = 0x004b_1480;
const REFR_ANGLE_430830: u32 = 0x0043_0830;
const ANGLE_DIFFERENCE: u32 = 0x004b_15e0;
const MOBILE_GET_ACTUAL_HEADING: u32 = 0x0093_6da0;
const PLAYER_963730: u32 = 0x0096_3730;
const PLAYER_965620: u32 = 0x0096_5620;

/// Extra non-native callees reached inside `009a88e0` / `009a9a20` during cross-chunk tests.
const POINT_UNITIZE_GET_LENGTH: u32 = 0x0045_7910;
const ASIN: u32 = 0x004b_54c0;
const ACTOR_GET_SNEAK_HEIGHT: u32 = 0x0088_54d0;
const ACTOR_FLAG_579670: u32 = 0x0057_9670;
const CONTAINS_ACTION: u32 = 0x0098_1940;
const GET_Z_ANGLE_FROM_VECTOR: u32 = 0x004b_13c0;

/// Scratch page for stand-in vtable callbacks and state.
const STATE: u32 = 0x0300_0000;
const DISTANCE_SLOT: u32 = STATE;
const PROCESS_ANGLE_SLOT: u32 = STATE + 0x10;
const WEAPON_REACH_VAL_SLOT: u32 = STATE + 0x14;
const PLAYER_963730_SLOT: u32 = STATE + 0x18;
const PLAYER_PROJ_ANGLE_SLOT: u32 = STATE + 0x1c;
const HEADING_SLOT: u32 = STATE + 0x20;
const ANIM_ENTRY_SLOT: u32 = STATE + 0x24;
const ACTION_FLAG_SLOT: u32 = STATE + 0x2c;

/// Fake vtable slots (`0xf000_0000..`).
const VT_IS_ACTOR: u32 = 0xf000_0000;
const VT_NOT_ACTOR: u32 = 0xf000_0004;
const VT_POS: u32 = 0xf000_0008;
const VT_BOUND_TOP: u32 = 0xf000_000c;
const VT_BOUND_BOTTOM: u32 = 0xf000_0010;
const VT_UNARMED_REACH: u32 = 0xf000_0014;
const VT_GET_PROCESS: u32 = 0xf000_0018;
const VT_GET_ANIM: u32 = 0xf000_001c;
const VT_IS_DEAD: u32 = 0xf000_0020;
const VT_NOT_DEAD: u32 = 0xf000_0024;
const VT_HEADING: u32 = 0xf000_0028;
const VT_SECTOR_FLAG_1: u32 = 0xf000_002c;
const VT_MAP_HASH: u32 = 0xf000_0030;
const VT_MAP_EQUAL: u32 = 0xf000_0034;
const VT_EQUIPPED_ENTRY: u32 = 0xf000_0038;
const EQUIPPED_ENTRY_SLOT: u32 = STATE + 0x30;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ret_f(value: f32) -> Ret {
    Ret {
        st0: f64::from(value),
        ..Ret::default()
    }
}

fn put_point(e: &mut Engine, addr: u32, p: [f32; 3]) {
    for (i, v) in p.iter().enumerate() {
        e.mem.set_f32(addr + 4 * i as u32, *v);
    }
}

fn setup_world(e: &mut Engine) {
    e.map(STATE, 0x1000);
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_7000,
        0x0101_a000,
        0x0101_f000,
        0x0102_1000,
        0x0102_3000,
        0x0102_c000,
        0x0102_e000,
        0x0102_f000,
        0x0103_c000,
        0x0104_e000,
        0x011a_5000,
        0x011c_e000,
        0x011c_f000,
        0x011d_e000,
        0x011f_1000,
        0x011f_4000,
        0x0120_2000,
    ] {
        e.map(page, 0x1000);
    }

    e.set_global(DOUBLE_ZERO, 0.0f64);
    e.set_global(DOUBLE_ONE, 1.0f64);
    e.set_global(DOUBLE_TWO, 2.0f64);
    e.set_global(DOUBLE_HALF, 0.5f64);
    e.set_global(DOUBLE_MINUS_ONE, -1.0f64);
    e.set_global(DOUBLE_FLT_MAX, f32::MAX as f64);
    e.set_global(DOUBLE_DEGREES_TO_RADIANS, f64::from(0.017453292f32));
    e.set_global(DOUBLE_RADIANS_TO_DEGREES, f64::from(57.295776f32));
    e.set_global(DOUBLE_128, 128.0f64);
    e.set_global(DOUBLE_180, 180.0f64);
    e.set_global(DOUBLE_360, 360.0f64);
    e.set_global(DOUBLE_3, 3.0f64);
    e.set_global(DOUBLE_PI, f64::from(std::f32::consts::PI));
    e.set_global(DOUBLE_TWO_PI, f64::from(std::f32::consts::TAU));
    e.set_global(DOUBLE_MINUS_PI, f64::from(-std::f32::consts::PI));
    e.set_global(FLOAT_THREE_HALVES_PI, 4.712389f32);
    e.set_global(FLOAT_HALF_PI, std::f32::consts::FRAC_PI_2);
    e.set_global(MINIMUM_LENGTH, f64::from(1e-6f32));
    e.set_global(FLOAT_FLT_MIN, f32::MIN_POSITIVE);
    e.set_global(MIN_PROJECTION_DISTANCE, 1024.0f32);
    e.set_global(SECTOR_COUNT, 30i32);
    e.set_global(SECTOR_SPREAD, 2i32);
    put_point(e, ZERO_POINT, [0.0, 0.0, 0.0]);
    e.mem.set_u32(EMPTY_SETTING_VALUE, 0);

    for (i, b) in b"ProjectileNode\0".iter().enumerate() {
        e.mem.set_u8(PROJECTILE_NODE_NAME + i as u32, *b);
    }

    e.mem.set_f32(SETTING_AI_COMBAT_SLOPE_DIFFERENCE + 4, 30.0);
    e.mem
        .set_f32(SETTING_COMBAT_OVERHEAD_HIT_CONE_ANGLE + 4, 25.0);
    e.mem.set_f32(SETTING_COMBAT_SWEEP_HIT_CONE_ANGLE + 4, 55.0);
    e.mem
        .set_f32(SETTING_COMBAT_UPPERCUT_HIT_CONE_ANGLE + 4, 35.0);
    e.mem.set_f32(SETTING_COMBAT_HIT_CONE_ANGLE + 4, 40.0);
    e.mem
        .set_f32(SETTING_COMBAT_DEAD_ACTOR_HIT_CONE_MULT + 4, 2.0);

    // Vtable callback registrations.
    e.register(VT_IS_ACTOR, |_, _| ret(1));
    e.register(VT_NOT_ACTOR, |_, _| ret(0));
    e.register(VT_POS, |_, a| ret(a[0] + 0x30));
    e.register(VT_BOUND_TOP, |e, a| {
        let out = a[1];
        let x = e.mem.u32(a[0] + 0x70);
        let y = e.mem.u32(a[0] + 0x74);
        let z = e.mem.u32(a[0] + 0x78);
        e.mem.set_u32(out, x);
        e.mem.set_u32(out + 4, y);
        e.mem.set_u32(out + 8, z);
        ret(out)
    });
    e.register(VT_BOUND_BOTTOM, |e, a| {
        let out = a[1];
        let x = e.mem.u32(a[0] + 0x80);
        let y = e.mem.u32(a[0] + 0x84);
        let z = e.mem.u32(a[0] + 0x88);
        e.mem.set_u32(out, x);
        e.mem.set_u32(out + 4, y);
        e.mem.set_u32(out + 8, z);
        ret(out)
    });
    e.register(VT_UNARMED_REACH, |e, a| ret_f(e.mem.f32(a[0] + 0x90)));
    e.register(VT_GET_PROCESS, |e, a| ret(e.mem.u32(a[0] + 0x94)));
    e.register(VT_GET_ANIM, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register(VT_IS_DEAD, |_, _| ret(1));
    e.register(VT_NOT_DEAD, |_, _| ret(0));
    e.register(VT_HEADING, |e, _| ret_f(e.mem.f32(HEADING_SLOT)));
    e.register(VT_SECTOR_FLAG_1, |_, _| ret(1));
    e.register(VT_MAP_HASH, |_, _| ret(0));
    e.register(VT_MAP_EQUAL, |_, a| ret(u32::from(a[1] == a[2])));
    e.register(VT_EQUIPPED_ENTRY, |e, _| {
        ret(e.mem.u32(EQUIPPED_ENTRY_SLOT))
    });

    // Non-native callees.
    e.register(REFR_GET_DISTANCE_FROM_REFERENCE, |e, _| {
        ret_f(e.mem.f32(DISTANCE_SLOT))
    });
    e.register(ACTOR_GET_FORWARD_LENGTH, |e, a| {
        ret_f(e.mem.f32(a[0] + 0x98))
    });
    e.register(PROCESS_ANGLE_8E26A0, |e, _| {
        ret_f(e.mem.f32(PROCESS_ANGLE_SLOT))
    });
    e.register(WEAPON_VALUE_6447F0, |e, _| {
        ret_f(e.mem.f32(WEAPON_REACH_VAL_SLOT))
    });
    e.register(CALC_WEAPON_REACH, |_, a| {
        let v = f32::from_bits(a[0]);
        ret_f(v * 1.5 + 32.0)
    });
    e.register(ANIMATION_SEQUENCE_DATA, |e, _| {
        ret(e.mem.u32(ANIM_ENTRY_SLOT))
    });
    e.register(FIND_NODE, |_, a| ret(a[0] + 0x10));
    e.register(GET_UNCLAMPED_Z_ANGLE_FROM_VECTOR, |e, a| {
        use engine_core::x87::{x87_add, x87_div, x87_load32, x87_m32, x87_store32};
        let p = a[0];
        let x_bits = e.mem.u32(p);
        let y_bits = e.mem.u32(p + 4);
        let x = f32::from_bits(x_bits);
        let y = f32::from_bits(y_bits);
        let out = if y != 0.0 {
            let ratio_bits = x87_store32(x87_div(x87_load32(x_bits), x87_m32(y_bits)));
            let atan_bits = x87_store32(f64::from(f32::from_bits(ratio_bits)).atan());
            if y < 0.0 {
                let pi = e.mem.f64(DOUBLE_PI);
                f32::from_bits(x87_store32(x87_add(x87_load32(atan_bits), pi)))
            } else {
                f32::from_bits(atan_bits)
            }
        } else if x > 0.0 {
            e.mem.f32(FLOAT_HALF_PI)
        } else {
            e.mem.f32(FLOAT_THREE_HALVES_PI)
        };
        ret_f(out)
    });
    e.register(CLAMP_ANGLE, |_, a| {
        let mut x = f32::from_bits(a[0]);
        while x > std::f32::consts::PI {
            x -= std::f32::consts::TAU;
        }
        while x < -std::f32::consts::PI {
            x += std::f32::consts::TAU;
        }
        ret_f(x)
    });
    e.register(ANGLE_DIFFERENCE, |e, a| {
        let a1 = f32::from_bits(a[0]);
        let a2 = f32::from_bits(a[1]);
        let out = a[2];
        let mut diff = a1 - a2;
        if diff > std::f32::consts::PI {
            diff -= std::f32::consts::TAU;
        } else if diff < -std::f32::consts::PI {
            diff += std::f32::consts::TAU;
        }
        if out != 0 {
            e.mem.set_f32(out, diff);
        }
        ret_f(diff)
    });
    e.register(MOBILE_GET_ACTUAL_HEADING, |e, _| {
        ret_f(e.mem.f32(HEADING_SLOT))
    });
    e.register(PLAYER_963730, |e, _| ret(e.mem.u32(PLAYER_963730_SLOT)));
    e.register(PLAYER_965620, |e, a| {
        let angle = e.mem.f32(PLAYER_PROJ_ANGLE_SLOT);
        e.mem.set_f32(a[3], angle);
        Ret::default()
    });

    // Cross-chunk helpers used by 009a88e0 and 009a9a20.
    e.register(POINT_UNITIZE_GET_LENGTH, |e, a| {
        let p = a[0];
        let x = f64::from(e.mem.f32(p));
        let y = f64::from(e.mem.f32(p + 4));
        let z = f64::from(e.mem.f32(p + 8));
        let len = (x * x + y * y + z * z).sqrt() as f32;
        if len > 1e-6 {
            e.mem.set_f32(p, (x / f64::from(len)) as f32);
            e.mem.set_f32(p + 4, (y / f64::from(len)) as f32);
            e.mem.set_f32(p + 8, (z / f64::from(len)) as f32);
            ret_f(len)
        } else {
            put_point(e, p, [0.0, 0.0, 0.0]);
            ret_f(0.0)
        }
    });
    e.register(ASIN, |_, a| {
        ret_f(f32::from_bits(a[0]).clamp(-1.0, 1.0).asin())
    });
    e.register(ACTOR_GET_SNEAK_HEIGHT, |_, _| ret_f(96.0));
    e.register(ACTOR_FLAG_579670, |_, _| ret(0));
    e.register(CONTAINS_ACTION, |e, a| {
        ret(u32::from(e.mem.u32(ACTION_FLAG_SLOT) == a[1]))
    });
    e.register(GET_Z_ANGLE_FROM_VECTOR, |e, a| {
        let p = a[0];
        let x = f64::from(e.mem.f32(p));
        let y = f64::from(e.mem.f32(p + 4));
        ret_f(x.atan2(y) as f32)
    });
}

#[derive(Clone, Copy)]
struct RefSpec {
    is_actor: bool,
    byte_14d: u8,
    pos: [f32; 3],
    top_z: f32,
    bot_z: f32,
    bound_y: f32,
    scale: f32,
    forward_len: f32,
    dead: bool,
}

impl Default for RefSpec {
    fn default() -> Self {
        Self {
            is_actor: true,
            byte_14d: 0,
            pos: [0.0, 0.0, 0.0],
            top_z: 64.0,
            bot_z: 0.0,
            bound_y: 16.0,
            scale: 1.0,
            forward_len: 10.0,
            dead: false,
        }
    }
}

fn alloc_ref(e: &mut Engine, spec: RefSpec) -> u32 {
    let vt = e.mem.alloc(0x440);
    e.mem.set_u32(
        vt + 0x100,
        if spec.is_actor {
            VT_IS_ACTOR
        } else {
            VT_NOT_ACTOR
        },
    );
    e.mem.set_u32(vt + 0x1d8, VT_BOUND_BOTTOM);
    e.mem.set_u32(vt + 0x1dc, VT_BOUND_TOP);
    e.mem.set_u32(vt + 0x1f4, VT_POS);
    e.mem
        .set_u32(vt + 0x22c, if spec.dead { VT_IS_DEAD } else { VT_NOT_DEAD });
    e.mem.set_u32(vt + 0x2bc, VT_HEADING);
    e.mem.set_u32(vt + 0x380, VT_UNARMED_REACH);
    e.mem.set_u32(vt + 0x428, VT_GET_PROCESS);

    let r = e.mem.alloc(0x160);
    e.mem.set_u32(r, vt);
    e.mem.set_u32(r + 0x20, 0); // base_form = 0 for TESObjectREFR::GetScale
    e.mem.set_f32(r + 0x24, 0.0); // looking
    put_point(e, r + 0x30, spec.pos);
    e.mem.set_f32(r + 0x3c, spec.scale);
    e.mem.set_u8(r + 0x14d, spec.byte_14d);
    put_point(e, r + 0x70, [0.0, spec.bound_y, spec.top_z]);
    put_point(e, r + 0x80, [0.0, spec.bound_y, spec.bot_z]);
    e.mem.set_f32(r + 0x90, 96.0); // unarmed reach
    e.mem.set_u32(r + 0x94, 0); // process
    e.mem.set_f32(r + 0x98, spec.forward_len);
    r
}

trait FacingDiffExt {
    fn facing_families(self) -> Diff;
}

impl FacingDiffExt for Diff {
    fn facing_families(self) -> Diff {
        self.family(&AI)
            .family(&leaf::LEAVES)
            .family(&cell_refs::CELL_REFS)
            .family(&draw_f::DRAW_F)
            .family(&extra_data::EXTRA_DATA)
            .family(&game_update::GAME_UPDATE)
            .family(&magic::MAGIC)
            .family(&multibound::MULTIBOUND)
            // Run `pathing`, `dispatch`, `animation` and `crt` via their translations so their
            // own rounding/call differences (`047f` `-0.0`, `normalize` `f32`, `005f_2440`,
            // `00ed_27c5`) don't mask `facing` results.
            .goes_by_address(&[
                0x0040_1050,
                0x0040_3d30,
                0x0040_8840,
                0x0043_6aa0,
                0x0043_9180,
                0x0043_9e90,
                0x0043_9ef0,
                0x0043_fcd0,
                0x0044_1110,
                0x0045_7990,
                0x004a_0c10,
                0x005a_2030,
                0x005f_2420,
                0x006a_7ad0,
                0x006d_5320,
                0x0085_3130,
                0x00ec_62c0,
                0x00ec_6cde,
            ])
    }
}

#[test]
fn hit_cone_angle_for_attack_group_covers_all_switch_arms() {
    Diff::new(entry!(
        0x009a_6a40,
        facing::hit_cone_angle_for_attack_group(i32) -> f32
    ))
    .facing_families()
    .inputs(&[Input::Of(&[
        u32::MAX,
        0,
        0x1a,
        0x5b,
        0x5c,
        0x5d,
        0x5e,
        0x5f,
        0x60,
        0x61,
        0x62,
        0x66,
        0x67,
    ])])
    .setup(|e, c| {
        setup_world(e);
        vec![c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn get_attacker_target_extent_sum_branches_and_rounding() {
    Diff::new(entry!(
        0x009a_6770,
        facing::get_attacker_target_extent_sum(Ptr, Ptr) -> f32
    ))
    .facing_families()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1]),    // attacker is_actor
        Input::Of(&[0, 1, 2]), // target: null / non-actor / actor
        Input::Of(
            &const {
                [
                    1.0f32.to_bits(),
                    0x3f80_0001, // 1 + 2^-23
                    0x3eaa_aaab, // 1/3
                ]
            },
        ),
    ])
    .setup(|e, c| {
        setup_world(e);
        let scale = f32::from_bits(c.word(2));
        let attacker = alloc_ref(
            e,
            RefSpec {
                is_actor: c.word(0) != 0,
                bound_y: 17.3,
                scale,
                forward_len: 23.7,
                ..RefSpec::default()
            },
        );
        let target = match c.word(1) {
            0 => 0,
            1 => alloc_ref(
                e,
                RefSpec {
                    is_actor: false,
                    bound_y: 19.1,
                    scale,
                    forward_len: 0.0,
                    ..RefSpec::default()
                },
            ),
            _ => alloc_ref(
                e,
                RefSpec {
                    bound_y: 0.0,
                    forward_len: 31.25,
                    ..RefSpec::default()
                },
            ),
        };
        vec![attacker, target]
    })
    .run()
    .assert_same();
}

#[test]
fn get_weapon_reach_branches_and_rounding() {
    Diff::new(entry!(
        0x009a_69c0,
        facing::get_weapon_reach(Ptr, Ptr) -> f32
    ))
    .facing_families()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1, 2]), // weapon: null / ranged / melee
        Input::Of(
            &const {
                [
                    1.0f32.to_bits(),
                    0x3f80_0001, // 1 + 2^-23
                    0x3eaa_aaab, // 1/3
                ]
            },
        ),
    ])
    .setup(|e, c| {
        setup_world(e);
        let scale = f32::from_bits(c.word(1));
        e.mem.set_f32(WEAPON_REACH_VAL_SLOT, 11.333_333);
        let actor = alloc_ref(
            e,
            RefSpec {
                scale,
                forward_len: 20.0,
                ..RefSpec::default()
            },
        );
        let weapon = match c.word(0) {
            0 => 0,
            kind => {
                let w = e.mem.alloc(0x100);
                // weapon_type at +0xf4: 0..=2 is melee, 3 is ranged.
                e.mem.set_u8(w + 0xf4, if kind == 1 { 3 } else { 1 });
                w
            }
        };
        vec![actor, weapon]
    })
    .run()
    .assert_same();
}

#[test]
fn compute_face_target_distance_branches_and_rounding() {
    Diff::new(entry!(
        0x009a_6830,
        facing::compute_face_target_distance(Ptr, Ptr, f32) -> f32
    ))
    .facing_families()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(
            &const {
                [
                    (-1.0f32).to_bits(),
                    0.0f32.to_bits(),
                    42.333_332f32.to_bits(),
                    (-200.0f32).to_bits(),
                    f32::NAN.to_bits(),
                ]
            },
        ),
        Input::Of(&[0, 1]), // target has melee weapon / unarmed
    ])
    .setup(|e, c| {
        setup_world(e);
        e.mem.set_f32(WEAPON_REACH_VAL_SLOT, 13.7);
        let attacker = alloc_ref(
            e,
            RefSpec {
                scale: 1.1,
                forward_len: 12.3,
                ..RefSpec::default()
            },
        );
        let target = alloc_ref(
            e,
            RefSpec {
                pos: [10.0, 0.0, 0.0],
                forward_len: 15.7,
                ..RefSpec::default()
            },
        );
        if c.word(1) != 0 {
            let weapon = e.mem.alloc(0x100);
            e.mem.set_u8(weapon + 0xf4, 1);
            let equipped = e.mem.alloc(0x10);
            e.mem.set_u32(equipped + 8, weapon);
            e.mem.set_u32(EQUIPPED_ENTRY_SLOT, equipped);
            let proc_vt = e.mem.alloc(0x160);
            e.mem.set_u32(proc_vt + 0x148, VT_EQUIPPED_ENTRY);
            let proc = e.mem.alloc(0x120);
            e.mem.set_u32(proc, proc_vt);
            e.mem.set_u32(attacker + 0x68, proc);
        }
        vec![attacker, target, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn get_distance_between_facing_actors_branches_and_rounding() {
    Diff::new(entry!(
        0x009a_64d0,
        facing::get_distance_between_facing_actors(Ptr, Ptr, bool) -> f32
    ))
    .facing_families()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]), // scenario
        Input::Of(&[0, 1]),                         // level_check
    ])
    .setup(|e, c| {
        setup_world(e);
        let scenario = c.word(0);
        let (dist, a_actor, t_actor, a_14d, t_14d, a_z, t_z, t_bot_off) = match scenario {
            0 => (100.3, true, true, 0, 0, 0.0, 0.0, 0.0), // target null below
            1 => (f32::MAX, true, true, 0, 0, 0.0, 0.0, 0.0), // FLT_MAX early return
            2 => (150.3, false, true, 0, 0, 0.0, 0.0, 0.0), // non-actor
            3 => (200.3, true, true, 1, 1, 10.0, 10.0, 0.0), // both_flagged + overlap
            4 => (200.3, true, true, 0, 0, 10.0, 10.0, 0.0), // level_check slope > diff -> break
            5 => (200.3, true, true, 0, 0, 0.0, 100.0, 0.0), // slope < diff, disjoint -> break
            6 => (200.3, true, true, 1, 1, 0.0, 10.0, 80.0), // disjoint vertical spans
            7 => (200.3, true, true, 1, 1, 40.0, 0.0, 10.0), // overlaps at attacker_bottom
            8 => (200.3, true, true, 0, 0, 0.0, 50.0, 0.0), // level_check slope < diff + overlap
            _ => (200.3, true, true, 0, 0, 10.0, 40.0, 0.0), // level_check |dz| == 30.0 + overlap
        };
        e.mem.set_f32(DISTANCE_SLOT, dist);
        let attacker = alloc_ref(
            e,
            RefSpec {
                is_actor: a_actor,
                byte_14d: a_14d,
                pos: [100.1, 200.2, a_z],
                top_z: 60.0,
                bound_y: 14.3,
                scale: f32::from_bits(0x3f80_0003),
                forward_len: 21.333_334,
                ..RefSpec::default()
            },
        );
        let target = if scenario == 0 {
            0
        } else {
            alloc_ref(
                e,
                RefSpec {
                    is_actor: t_actor,
                    byte_14d: t_14d,
                    pos: [130.7, 240.9, t_z],
                    top_z: 60.0,
                    bot_z: t_bot_off,
                    bound_y: 18.7,
                    scale: f32::from_bits(0x3f80_0005),
                    forward_len: 19.777_779,
                    ..RefSpec::default()
                },
            )
        };
        vec![attacker, target, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn compute_face_target_location_branches() {
    Diff::new(entry!(
        0x009a_68b0,
        facing::compute_face_target_location(Ptr, Ptr, Ptr, Ptr, f32) -> Ptr
    ))
    .facing_families()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]), // 0: no proc, 1: non-actor target, 2: sector false, 3: sector true
        Input::Of(&const { [45.0f32.to_bits(), 123.5f32.to_bits()] }),
    ])
    .setup(|e, c| {
        setup_world(e);
        e.mem.set_f32(PROCESS_ANGLE_SLOT, f32::from_bits(c.word(1)));
        let mode = c.word(0);
        let actor = alloc_ref(
            e,
            RefSpec {
                pos: [10.0, 20.0, 0.0],
                bound_y: 10.0,
                forward_len: 12.0,
                ..RefSpec::default()
            },
        );
        let target = alloc_ref(
            e,
            RefSpec {
                is_actor: mode != 1,
                pos: [50.0, 60.0, 0.0],
                bound_y: 10.0,
                forward_len: 15.0,
                ..RefSpec::default()
            },
        );
        if mode != 0 {
            let proc = e.mem.alloc(0x100);
            e.mem.set_u32(actor + 0x94, proc);
            let owner = e.mem.alloc(0x30);
            e.set_global(TARGET_MAP_OWNER, owner);
            let map_vt = e.mem.alloc(0x10);
            e.mem.set_u32(map_vt + 4, VT_MAP_HASH);
            e.mem.set_u32(map_vt + 8, VT_MAP_EQUAL);
            let buckets = e.mem.alloc(4);
            let map = e.mem.alloc(0x10);
            e.mem.set_u32(map, map_vt);
            e.mem.set_u32(map + 4, 1);
            e.mem.set_u32(map + 8, buckets);
            e.mem.set_u32(owner + 0x1c, map);
            if mode == 3 {
                let proc_vt = e.mem.alloc(0x80);
                e.mem.set_u32(proc_vt + 0x34, VT_SECTOR_FLAG_1);
                let flagged_obj = e.mem.alloc(0x10);
                e.mem.set_u32(flagged_obj, proc_vt);
                let ctrl = e.mem.alloc(0x100);
                // multibound::getters::world_space reads TES::pWorldSpace (+0x88).
                e.mem.set_u32(ctrl + 0x88, flagged_obj);
                e.mem.set_u32(actor + 0x94, ctrl);

                let arr_buf = e.mem.alloc(4);
                e.mem.set_u32(arr_buf, actor);
                let arr = e.mem.alloc(0x10);
                e.mem.set_u32(arr + 4, arr_buf);
                e.mem.set_u32(arr + 8, 1);

                let node = e.mem.alloc(0xc);
                e.mem.set_u32(node + 4, target);
                e.mem.set_u32(node + 8, arr);
                e.mem.set_u32(buckets, node);
                e.mem.set_u32(ACTION_FLAG_SLOT, 7);
            }
        }
        let from = e.mem.alloc(0xc);
        put_point(e, from, [2.0, 3.0, 4.0]);
        let result = e.mem.alloc(0xc);
        vec![result, actor, target, from, 50.0f32.to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn is_target_in_hit_cone_branches_and_rounding() {
    Diff::new(entry!(
        0x009a_6ae0,
        facing::is_target_in_hit_cone(Ptr, Ptr, Ptr) -> bool
    ))
    .facing_families()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]), // scenario
        Input::Of(&[0, 1]),                   // angle_out null / non-null
    ])
    .setup(|e, c| {
        setup_world(e);
        let scenario = c.word(0);
        let is_player = scenario <= 4;
        let actor = alloc_ref(
            e,
            RefSpec {
                bound_y: 10.0,
                ..RefSpec::default()
            },
        );
        e.mem.set_u32(
            PLAYER_CHARACTER,
            if is_player { actor } else { 0xdead_beef },
        );

        // Set player 3d node + projectile angle when scenario == 4.
        let root = e.mem.alloc(0x20);
        e.mem.set_u32(actor + 0x694, root);
        e.mem.set_u8(actor + 0x650, 1); // first_person / 3d lookup
        e.mem.set_u32(PLAYER_963730_SLOT, u32::from(scenario == 4));
        e.mem.set_f32(PLAYER_PROJ_ANGLE_SLOT, 0.35);

        // Set acquire-object / anim group chain for player scenarios 1..=4.
        if is_player && scenario >= 1 {
            let obj = e.mem.alloc(0x20);
            let obj_vt = e.mem.alloc(0x400);
            e.mem.set_u32(obj_vt + 0x3e8, VT_GET_ANIM);
            e.mem.set_u32(obj, obj_vt);
            e.mem.set_u32(actor + 0x68, obj);
            if scenario >= 2 {
                e.mem.set_u32(obj + 4, 0x2000_0100);
                if scenario >= 3 {
                    let entry = e.mem.alloc(0x20);
                    e.mem
                        .set_u16(entry + 0x10, if scenario == 3 { 0x5c } else { 0x5e });
                    e.mem.set_u32(ANIM_ENTRY_SLOT, entry);
                } else {
                    e.mem.set_u32(ANIM_ENTRY_SLOT, 0);
                }
            }
        }

        // Heading and target position / deadness.
        let (heading, tpos, t_actor, t_dead) = match scenario {
            0 => (0.0, [0.0, 100.0, 0.0], true, false), // near (<128) inside cone
            1 => (0.0, [0.0, 200.0, 0.0], true, false), // far (>=128) inside cone
            2 => (-3.0, [-10.0, -200.0, 0.0], true, false), // angle > 180 wrapping (~355° -> ~5°)
            3 => (0.0, [140.0, 200.0, 0.0], true, true), // dead actor retry passes (~35° <= 50°)
            4 => (0.0, [200.0, -200.0, 0.0], true, true), // dead actor retry fails
            5 => (0.0, [0.0, 200.0, 0.0], false, false), // non-player inside
            6 => (0.0, [200.0, 0.0, 0.0], false, false), // non-player non-actor outside
            _ => (0.0, [200.0, 0.0, 0.0], true, false), // non-player alive actor outside
        };
        e.mem.set_f32(HEADING_SLOT, heading);
        let target = alloc_ref(
            e,
            RefSpec {
                is_actor: t_actor,
                pos: tpos,
                bound_y: 10.0,
                dead: t_dead,
                ..RefSpec::default()
            },
        );
        let angle_out = if c.word(1) != 0 { e.mem.alloc(4) } else { 0 };
        vec![actor, target, angle_out]
    })
    .run()
    .assert_same();
}

#[test]
fn is_target_within_firing_arc_branches_and_rounding() {
    Diff::new(entry!(
        0x009a_6d70,
        facing::is_target_within_firing_arc(Ptr, Ptr, f32, f32) -> bool
    ))
    .facing_families()
    // `movement::looking` (`0093_1d70`) inlines `+0x24` directly on the typed side while the
    // translation logs a call to `0043_0830`.
    .ignore_calls(&[REFR_ANGLE_430830])
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(
            &const {
                [
                    1.0f32.to_bits(),                // passes both
                    0.2f32.to_bits(),                // fails horizontal
                    std::f32::consts::TAU.to_bits(), // >= 2pi skips check
                    f32::NAN.to_bits(),              // NaN skips check
                ]
            },
        ),
        Input::Of(
            &const {
                [
                    1.0f32.to_bits(),
                    0.05f32.to_bits(),
                    std::f32::consts::TAU.to_bits(),
                ]
            },
        ),
        Input::Of(&[0, 1]), // target point: near / elevated
    ])
    .setup(|e, c| {
        setup_world(e);
        // Non-actor so get_attacker_firing_location and fn_009a8250 both yield pos + (0,0,0),
        // keeping projection self-contained while testing heading & looking angle checks.
        let actor = alloc_ref(
            e,
            RefSpec {
                is_actor: false,
                bound_y: 10.0,
                ..RefSpec::default()
            },
        );
        e.mem.set_f32(HEADING_SLOT, 0.0);
        e.mem.set_f32(actor + 0x24, 0.0); // looking angle
        let point = e.mem.alloc(0xc);
        if c.word(2) == 0 {
            put_point(e, point, [15.0, 100.0, 5.0]);
        } else {
            put_point(e, point, [5.0, 100.0, 40.0]);
        }
        vec![actor, point, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}
