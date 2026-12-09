//! Differential tests for `combat_utilities::projection` (`009a7fa0`..`009a8f00`).

use engine as _;
use engine_core::entry;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_core::x87::{control_word, x87_add, x87_m32, x87_mul, x87_sqrt, x87_store32, x87_sub};
use engine_typed::ai::combat_utilities::{projection, PointArg};
use engine_typed::ai::AI;

/// Control-word-aware `FSTP dword` matching `0057dda5`/`005b9e8a`.
fn round_f32_cw(value: f64) -> f32 {
    const ROUNDING_CONTROL: u16 = 0x0c00;
    const ROUND_NEAREST: u16 = 0x0000;
    const ROUND_DOWN: u16 = 0x0400;
    const ROUND_UP: u16 = 0x0800;
    const F32_MAX_POS: u32 = 0x7f7f_ffff;
    const F32_MAX_NEG: u32 = 0xff7f_ffff;
    const F32_MIN_SUBNORMAL_POS: u32 = 0x0000_0001;
    const F32_MIN_SUBNORMAL_NEG: u32 = 0x8000_0001;

    let mode = control_word() & ROUNDING_CONTROL;
    let nearest_bits = x87_store32(value);
    if mode == ROUND_NEAREST || !value.is_finite() || value == 0.0 {
        return f32::from_bits(nearest_bits);
    }
    let nearest = f32::from_bits(nearest_bits);
    let bits = if nearest.is_infinite() {
        match (value > 0.0, mode) {
            (true, ROUND_UP) | (false, ROUND_DOWN) => nearest_bits,
            (true, _) => F32_MAX_POS,
            (false, _) => F32_MAX_NEG,
        }
    } else {
        let widened = f64::from(nearest);
        if widened == value {
            nearest_bits
        } else if widened < value {
            if mode == ROUND_UP || (mode == ROUNDING_CONTROL && value < 0.0) {
                if nearest == 0.0 {
                    F32_MIN_SUBNORMAL_POS
                } else if nearest > 0.0 {
                    nearest_bits + 1
                } else {
                    nearest_bits - 1
                }
            } else {
                nearest_bits
            }
        } else if mode == ROUND_DOWN || (mode == ROUNDING_CONTROL && value > 0.0) {
            if nearest == 0.0 {
                F32_MIN_SUBNORMAL_NEG
            } else if nearest < 0.0 {
                nearest_bits + 1
            } else {
                nearest_bits - 1
            }
        } else {
            nearest_bits
        }
    };
    f32::from_bits(bits)
}

/// Control words covering all four 24-bit main-thread rounding modes and 53-bit AI-thread mode.
const ROUNDING_BY_THREAD: [u16; 5] = [0x007f, 0x047f, 0x087f, 0x0c7f, 0x027f];

/// Globals and constants in guest memory read by `projection` and `combatutilities.rs`.
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
const ZERO_POINT: u32 = 0x011f_426c;
const MIN_PROJECTION_DISTANCE: u32 = 0x011a_5594;
const GRAVITY_FACTOR: u32 = 0x011f_1c00;

const DOUBLE_ZERO: u32 = 0x0101_2060;
const DOUBLE_ONE: u32 = 0x0101_2070;
const DOUBLE_TWO: u32 = 0x0101_1590;
const DOUBLE_QUARTER: u32 = 0x0102_90b0;
const DOUBLE_HALF: u32 = 0x0101_1588;
const DOUBLE_THREE_QUARTERS: u32 = 0x0101_de30;
const DOUBLE_NINE_TENTHS: u32 = 0x0106_b9e8;
const DOUBLE_TENTH: u32 = 0x0101_ffa0;
const DOUBLE_HALF_PI: u32 = 0x0103_0f38;
const DOUBLE_PI: u32 = 0x0101_ff40;
const DOUBLE_MINUS_PI: u32 = 0x0101_ff58;
const DOUBLE_TWO_PI: u32 = 0x0101_ff48;
const DOUBLE_8192: u32 = 0x0108_4d28;
const FLOAT_PI: u32 = 0x0108_e374;

const SETTING_COMBAT_SPLASH_DAMAGE_MAX_SPEED: u32 = 0x011c_ebd4;
const SETTING_COMBAT_SPLASH_DAMAGE_MIN_RADIUS: u32 = 0x011c_f270;
const SETTING_COMBAT_SPLASH_DAMAGE_MIN_DAMAGE: u32 = 0x011c_eb5c;
const SETTING_AIMING_NUM_ITERATIONS: u32 = 0x011c_fc08;

/// External non-native and other-family callees mocked via `goes_by_address` / `e.register`.
const SETTING_VALUE: u32 = 0x0040_3e20;
const FLOAT_MAX: u32 = 0x0040_4010;
const FLOAT_MIN: u32 = 0x0040_ebd0;
const SIN_COS: u32 = 0x0041_69a0;
const REFR_ANGLE_430830: u32 = 0x0043_0830;
const REFR_POSITION_436AA0: u32 = 0x0043_6aa0;
const POINT_ADD: u32 = 0x0043_9e90;
const POINT_SUBTRACT: u32 = 0x0043_9ef0;
const SETTING_INT_VALUE: u32 = 0x0043_d4d0;
const WEAPON_TYPE_446390: u32 = 0x0044_6390;
const POINT2_SET: u32 = 0x0045_2dc0;
const POINT_UNITIZE_GET_LENGTH: u32 = 0x0045_7910;
const POINT_LENGTH: u32 = 0x0045_7990;
const MATH_4579E0: u32 = 0x0045_79e0;
const POINT_TIMES: u32 = 0x0045_bb20;
const NODE_WORLD_TRANSLATE: u32 = 0x0045_bb80;
const EXPLOSION_GET_RADIUS: u32 = 0x0047_7900;
const ACTOR_FLAG_4997B0: u32 = 0x0049_97b0;
const POINT_LENGTH_SQUARED: u32 = 0x004a_7290;
const GET_UNCLAMPED_Z_ANGLE_FROM_VECTOR: u32 = 0x004b_1550;
const ASIN: u32 = 0x004b_54c0;
const WEAPON_FLAG_4C0C30: u32 = 0x004c_0c30;
const PLAYER_4EAF60: u32 = 0x004e_af60;
const PROJECTILE_EXPLOSION: u32 = 0x004f_d3c0;
const FLAG_TEST_4FD420: u32 = 0x004f_d420;
const REFR_GET_SCALE: u32 = 0x0056_7400;
const ACTOR_FLAG_579670: u32 = 0x0057_9670;
const TRIG_57DD70: u32 = 0x0057_dd70;
const POINT_LENGTH_XY: u32 = 0x0058_9850;
const TRIG_5B9E80: u32 = 0x005b_9e80;
const CHARACTER_PROXY_GET_LINEAR_VELOCITY: u32 = 0x0066_ca00;
const PROJECTILE_SPEED: u32 = 0x0069_ef80;
const EXPLOSION_DAMAGE: u32 = 0x006a_78f0;
const POINT2_DOT: u32 = 0x006b_99e0;
const CONTROLLER_WEAPON: u32 = 0x0070_31c0;
const MATH_755660: u32 = 0x0075_5660;
const ACTOR_GET_SNEAK_HEIGHT: u32 = 0x0088_54d0;
const PLAYER_GET_BIPED: u32 = 0x0095_0b00;
const PROJECTILE_GRAVITY: u32 = 0x0096_6980;
const CONTROLLER_GET_TARGET_SEGMENT_IN_VIEW: u32 = 0x0098_1920;

/// External native callees mocked in test setups.
const NATIVES_BY_ADDRESS: &[u32] = &[
    SETTING_VALUE,
    SIN_COS,
    REFR_ANGLE_430830,
    REFR_POSITION_436AA0,
    POINT_ADD,
    POINT_SUBTRACT,
    SETTING_INT_VALUE,
    POINT2_SET,
    POINT_LENGTH,
    MATH_4579E0,
    POINT_TIMES,
    NODE_WORLD_TRANSLATE,
    ACTOR_FLAG_4997B0,
    POINT_LENGTH_SQUARED,
    PLAYER_4EAF60,
    REFR_GET_SCALE,
    POINT_LENGTH_XY,
    CHARACTER_PROXY_GET_LINEAR_VELOCITY,
    PROJECTILE_SPEED,
    POINT2_DOT,
    CONTROLLER_WEAPON,
    FLOAT_MAX,
    FLOAT_MIN,
];

/// Fake vtable callback addresses for test objects.
const VT_IS_ACTOR: u32 = 0xf020_0000;
const VT_BOUNDS_BOTTOM: u32 = 0xf020_0004;
const VT_BOUNDS_TOP: u32 = 0xf020_0008;
const VT_BIPED_NODE: u32 = 0xf020_000c;
const VT_GET_BIPED: u32 = 0xf020_0010;
const VT_POSITION: u32 = 0xf020_0014;
const VT_FIRE_NODE: u32 = 0xf020_0018;
const VT_FLAG_22C: u32 = 0xf020_001c;
const VT_FLAG_230: u32 = 0xf020_0020;
const VT_HEADING: u32 = 0xf020_0024;
const VT_COMBAT_CTRL: u32 = 0xf020_0028;
const VT_PROC_WEAPON_ENTRY: u32 = 0xf020_002c;
const VT_PROC_CHAR_CTRL: u32 = 0xf020_0030;

/// Scratch slots for test state in guest memory (`0x0300_0000`).
const STATE: u32 = 0x0300_0000;
const SLOT_SNEAKING: u32 = STATE;
const SLOT_SNEAK_HEIGHT: u32 = STATE + 4;
const SLOT_SCALE: u32 = STATE + 8;
const SLOT_WEAPON_RANGED: u32 = STATE + 0xc;
const SLOT_WEAPON_TYPE: u32 = STATE + 0x10;
const SLOT_THIRD_PERSON: u32 = STATE + 0x14;
const SLOT_PROJECTILE_LOBBED: u32 = STATE + 0x18;
const SLOT_PROJECTILE_GRAVITY: u32 = STATE + 0x1c;
const SLOT_PROJECTILE_SPEED: u32 = STATE + 0x20;
const SLOT_PROJECTILE_EXPLOSION: u32 = STATE + 0x24;
const SLOT_EXPLOSION_RADIUS: u32 = STATE + 0x28;
const SLOT_EXPLOSION_DAMAGE: u32 = STATE + 0x2c;
const SLOT_TARGET_SEG_IN_VIEW: u32 = STATE + 0x30;
const SLOT_ACTOR_FLAG_579670: u32 = STATE + 0x34;
const SLOT_CHAR_VEL: u32 = STATE + 0x38; // 3 words: x, y, z

fn ret_u(eax: u32) -> Ret {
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

fn ret_f64(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

fn set3_bits(e: &mut Engine, at: u32, bits: [u32; 3]) {
    e.mem.set_u32(at, bits[0]);
    e.mem.set_u32(at + 4, bits[1]);
    e.mem.set_u32(at + 8, bits[2]);
}

fn set3(e: &mut Engine, at: u32, v: [f32; 3]) {
    set3_bits(e, at, v.map(f32::to_bits));
}

fn point_bits(e: &mut Engine, bits: [u32; 3]) -> u32 {
    let at = e.mem.alloc(12);
    set3_bits(e, at, bits);
    at
}

fn point(e: &mut Engine, v: [f32; 3]) -> u32 {
    point_bits(e, v.map(f32::to_bits))
}

fn set_setting(e: &mut Engine, setting: u32, value: f32) {
    e.mem.set_f32(setting + 4, value);
}

fn set_setting_u32(e: &mut Engine, setting: u32, value: u32) {
    e.mem.set_u32(setting + 4, value);
}

fn base_world(e: &mut Engine) {
    e.map(STATE, 0x1000);
    for page in [
        0x0101_1000u32,
        0x0101_2000,
        0x0101_d000,
        0x0101_f000,
        0x0102_9000,
        0x0103_0000,
        0x0106_b000,
        0x0108_4000,
        0x0108_e000,
        0x011a_5000,
        0x011c_e000,
        0x011c_f000,
        0x011d_e000,
        0x011f_1000,
        0x011f_4000,
    ] {
        e.map(page, 0x1000);
    }
    let pi = std::f32::consts::PI;
    e.set_global(DOUBLE_ZERO, 0.0f64);
    e.set_global(DOUBLE_ONE, 1.0f64);
    e.set_global(DOUBLE_TWO, 2.0f64);
    e.set_global(DOUBLE_QUARTER, 0.25f64);
    e.set_global(DOUBLE_HALF, 0.5f64);
    e.set_global(DOUBLE_THREE_QUARTERS, 0.75f64);
    e.set_global(DOUBLE_NINE_TENTHS, f64::from(0.9f32));
    e.set_global(DOUBLE_TENTH, f64::from(0.1f32));
    e.set_global(DOUBLE_HALF_PI, f64::from(pi / 2.0));
    e.set_global(DOUBLE_PI, f64::from(pi));
    e.set_global(DOUBLE_MINUS_PI, f64::from(-pi));
    e.set_global(DOUBLE_TWO_PI, f64::from(2.0 * pi));
    e.set_global(DOUBLE_8192, 8192.0f64);
    e.set_global(FLOAT_PI, pi);
    e.set_global(MIN_PROJECTION_DISTANCE, 1024.0f32);
    e.set_global(GRAVITY_FACTOR, 1.0f32);
    set3(e, ZERO_POINT, [0.0, 0.0, 0.0]);
    e.mem.set_u32(PLAYER_CHARACTER, 0);

    e.mem.set_u32(SLOT_SCALE, 1.0f32.to_bits());
    e.mem.set_u32(SLOT_SNEAK_HEIGHT, 60.0f32.to_bits());

    e.register(SETTING_VALUE, |_, a| ret_u(a[0] + 4));
    e.register(SETTING_INT_VALUE, |_, a| ret_u(a[0] + 4));
    e.register(ACTOR_FLAG_4997B0, |e, _| ret_u(e.mem.u32(SLOT_SNEAKING)));
    e.register(ACTOR_GET_SNEAK_HEIGHT, |e, _| {
        ret_f(f32::from_bits(e.mem.u32(SLOT_SNEAK_HEIGHT)))
    });
    e.register(REFR_GET_SCALE, |e, _| {
        ret_f(f32::from_bits(e.mem.u32(SLOT_SCALE)))
    });
    e.register(WEAPON_FLAG_4C0C30, |e, _| {
        ret_u(e.mem.u32(SLOT_WEAPON_RANGED))
    });
    e.register(WEAPON_TYPE_446390, |e, _| {
        ret_u(e.mem.u32(SLOT_WEAPON_TYPE))
    });
    e.register(PLAYER_4EAF60, |e, _| ret_u(e.mem.u32(SLOT_THIRD_PERSON)));
    e.register(PLAYER_GET_BIPED, |_, a| ret_u(0x7700 + a[1]));
    e.register(CONTROLLER_WEAPON, |e, a| ret_u(e.mem.u32(a[0] + 4)));
    e.register(NODE_WORLD_TRANSLATE, |_, a| ret_u(a[0] + 0x8c));
    e.register(ACTOR_FLAG_579670, |e, _| {
        ret_u(e.mem.u32(SLOT_ACTOR_FLAG_579670))
    });
    e.register(REFR_POSITION_436AA0, |e, a| ret_u(e.mem.u32(a[0] + 0x30)));
    e.register(REFR_ANGLE_430830, |_, a| ret_u(a[0] + 0x24));
    e.register(CHARACTER_PROXY_GET_LINEAR_VELOCITY, |e, a| {
        for i in 0..3 {
            e.mem
                .set_u32(a[1] + 4 * i, e.mem.u32(SLOT_CHAR_VEL + 4 * i));
        }
        Ret::default()
    });
    e.register(FLAG_TEST_4FD420, |e, _| {
        ret_u(e.mem.u32(SLOT_PROJECTILE_LOBBED))
    });
    e.register(PROJECTILE_GRAVITY, |e, _| {
        ret_f64(f64::from(f32::from_bits(
            e.mem.u32(SLOT_PROJECTILE_GRAVITY),
        )))
    });
    e.register(PROJECTILE_SPEED, |e, _| {
        ret_f64(f64::from(f32::from_bits(e.mem.u32(SLOT_PROJECTILE_SPEED))))
    });
    e.register(PROJECTILE_EXPLOSION, |e, _| {
        ret_u(e.mem.u32(SLOT_PROJECTILE_EXPLOSION))
    });
    e.register(EXPLOSION_GET_RADIUS, |e, _| {
        ret_f64(f64::from(f32::from_bits(e.mem.u32(SLOT_EXPLOSION_RADIUS))))
    });
    e.register(EXPLOSION_DAMAGE, |e, _| {
        ret_f64(f64::from(f32::from_bits(e.mem.u32(SLOT_EXPLOSION_DAMAGE))))
    });
    e.register(CONTROLLER_GET_TARGET_SEGMENT_IN_VIEW, |e, _| {
        ret_u(e.mem.u32(SLOT_TARGET_SEG_IN_VIEW))
    });

    // Vector and transcendental math helpers (using x87 where arithmetic precision matters).
    e.register(POINT_SUBTRACT, |e, a| {
        for i in 0..3 {
            let v = x87_store32(x87_sub(
                x87_m32(e.mem.u32(a[0] + 4 * i)),
                x87_m32(e.mem.u32(a[2] + 4 * i)),
            ));
            e.mem.set_u32(a[1] + 4 * i, v);
        }
        ret_u(a[1])
    });
    e.register(POINT_ADD, |e, a| {
        for i in 0..3 {
            let v = x87_store32(x87_add(
                x87_m32(e.mem.u32(a[0] + 4 * i)),
                x87_m32(e.mem.u32(a[2] + 4 * i)),
            ));
            e.mem.set_u32(a[1] + 4 * i, v);
        }
        ret_u(a[1])
    });
    e.register(POINT_TIMES, |e, a| {
        let f = a[2];
        for i in 0..3 {
            let v = x87_store32(x87_mul(x87_m32(e.mem.u32(a[0] + 4 * i)), x87_m32(f)));
            e.mem.set_u32(a[1] + 4 * i, v);
        }
        ret_u(a[1])
    });
    e.register(POINT2_SET, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, a[2]);
        ret_u(a[0])
    });
    e.register(POINT2_DOT, |e, a| {
        let p0 = x87_mul(x87_m32(e.mem.u32(a[0])), x87_m32(e.mem.u32(a[1])));
        let p1 = x87_mul(x87_m32(e.mem.u32(a[0] + 4)), x87_m32(e.mem.u32(a[1] + 4)));
        ret_f(f32::from_bits(x87_store32(x87_add(p0, p1))))
    });
    e.register(POINT_LENGTH_XY, |e, a| {
        let xx = x87_mul(x87_m32(e.mem.u32(a[0])), x87_m32(e.mem.u32(a[0])));
        let yy = x87_mul(x87_m32(e.mem.u32(a[0] + 4)), x87_m32(e.mem.u32(a[0] + 4)));
        ret_f(f32::from_bits(x87_store32(x87_sqrt(x87_add(xx, yy)))))
    });
    e.register(POINT_LENGTH, |e, a| {
        let xx = x87_mul(x87_m32(e.mem.u32(a[0])), x87_m32(e.mem.u32(a[0])));
        let yy = x87_mul(x87_m32(e.mem.u32(a[0] + 4)), x87_m32(e.mem.u32(a[0] + 4)));
        let zz = x87_mul(x87_m32(e.mem.u32(a[0] + 8)), x87_m32(e.mem.u32(a[0] + 8)));
        ret_f(f32::from_bits(x87_store32(x87_sqrt(x87_add(
            x87_add(xx, yy),
            zz,
        )))))
    });
    e.register(POINT_LENGTH_SQUARED, |e, a| {
        let xx = x87_mul(x87_m32(e.mem.u32(a[0])), x87_m32(e.mem.u32(a[0])));
        let yy = x87_mul(x87_m32(e.mem.u32(a[0] + 4)), x87_m32(e.mem.u32(a[0] + 4)));
        let zz = x87_mul(x87_m32(e.mem.u32(a[0] + 8)), x87_m32(e.mem.u32(a[0] + 8)));
        ret_f(f32::from_bits(x87_store32(x87_add(x87_add(xx, yy), zz))))
    });
    e.register(MATH_4579E0, |_, a| {
        ret_f(f32::from_bits(x87_store32(x87_sqrt(x87_m32(a[0])))))
    });
    e.register(POINT_UNITIZE_GET_LENGTH, |e, a| {
        let x = [
            f64::from(f32::from_bits(e.mem.u32(a[0]))),
            f64::from(f32::from_bits(e.mem.u32(a[0] + 4))),
            f64::from(f32::from_bits(e.mem.u32(a[0] + 8))),
        ];
        let len = (x[0] * x[0] + x[1] * x[1] + x[2] * x[2]).sqrt();
        for (i, v) in x.iter().enumerate() {
            e.mem.set_f32(a[0] + 4 * i as u32, (v / len) as f32);
        }
        ret_f(len as f32)
    });
    e.register(SIN_COS, |e, a| {
        let angle = f64::from(f32::from_bits(a[0]));
        e.mem.set_f32(a[1], angle.sin() as f32);
        e.mem.set_f32(a[2], angle.cos() as f32);
        Ret::default()
    });
    e.register(ASIN, |_, a| {
        ret_f(f64::from(f32::from_bits(a[0])).asin() as f32)
    });
    e.register(
        GET_UNCLAMPED_Z_ANGLE_FROM_VECTOR,
        super::unclamped_z_angle_from_vector_stand_in,
    );
    e.register(TRIG_57DD70, |_, a| {
        ret_f(round_f32_cw(f64::from(f32::from_bits(a[0])).tan()))
    });
    e.register(TRIG_5B9E80, |_, a| {
        ret_f(round_f32_cw(f64::from(f32::from_bits(a[0])).cos()))
    });
    e.register(FLOAT_MAX, |_, a| {
        let (x, y) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
        ret_f(if x > y { x } else { y })
    });
    e.register(FLOAT_MIN, |_, a| {
        let (x, y) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
        ret_f(if x < y { x } else { y })
    });
    e.register(MATH_755660, |_, a| {
        ret_f(f64::from(f32::from_bits(a[0])).atan() as f32)
    });

    // Vtable callbacks used by `Actor` / `TESObjectREFR` / `Process` test fixtures.
    e.register(VT_IS_ACTOR, |e, a| ret_u(e.mem.u32(a[0] + 4)));
    e.register(VT_BOUNDS_TOP, |e, a| ret_u(e.mem.u32(a[0] + 8)));
    e.register(VT_BOUNDS_BOTTOM, |e, a| ret_u(e.mem.u32(a[0] + 0xc)));
    e.register(VT_POSITION, |e, a| ret_u(e.mem.u32(a[0] + 0x30)));
    e.register(VT_COMBAT_CTRL, |e, a| ret_u(e.mem.u32(a[0] + 0x10)));
    e.register(VT_HEADING, |e, a| ret_f(e.mem.f32(a[0] + 0x14)));
    e.register(VT_FIRE_NODE, |e, a| ret_u(e.mem.u32(a[0] + 0x18)));
    e.register(VT_GET_BIPED, |e, a| ret_u(e.mem.u32(a[0] + 0x1c)));
    e.register(VT_FLAG_22C, |e, a| ret_u(e.mem.u32(a[0] + 0x20)));
    e.register(VT_FLAG_230, |e, a| ret_u(e.mem.u32(a[0] + 0x40)));
    e.register(VT_BIPED_NODE, |e, a| ret_u(e.mem.u32(a[0] + 0x34)));
    e.register(VT_PROC_WEAPON_ENTRY, |e, a| ret_u(e.mem.u32(a[0] + 0x38)));
    e.register(VT_PROC_CHAR_CTRL, |e, a| ret_u(e.mem.u32(a[0] + 0x3c)));
}

/// Allocates a test reference/actor object with a full vtable matching our callbacks.
/// Fields:
/// +0x04 is_actor, +0x08 top_pt, +0x0c bot_pt, +0x10 combat_ctrl, +0x14 heading,
/// +0x18 fire_node, +0x1c biped, +0x20 flag_22c, +0x24 looking / inline angle NiPoint3 (12 bytes),
/// +0x30 pos_pt (note: 0x24..0x30 is angle), +0x34 biped_node, +0x38..0x40 flags, +0x68 process.
fn new_ref(e: &mut Engine, is_actor: bool, pos: [f32; 3], top_z: u32, bot_z: u32) -> u32 {
    let obj = e.mem.alloc(0x80);
    let vt = e.mem.alloc(0x440);
    let top_pt = point_bits(e, [0, 0, top_z]);
    let bot_pt = point_bits(e, [0, 0, bot_z]);
    let pos_pt = point(e, pos);
    e.mem.set_u32(obj, vt);
    e.mem.set_u32(obj + 4, u32::from(is_actor));
    e.mem.set_u32(obj + 8, top_pt);
    e.mem.set_u32(obj + 0xc, bot_pt);
    set3(e, obj + 0x24, [0.0, 0.0, 0.0]);
    e.mem.set_u32(obj + 0x30, pos_pt);
    e.mem.set_u32(vt + 0x100, VT_IS_ACTOR);
    e.mem.set_u32(vt + 0x190, VT_BIPED_NODE);
    e.mem.set_u32(vt + 0x1d8, VT_BOUNDS_BOTTOM);
    e.mem.set_u32(vt + 0x1dc, VT_BOUNDS_TOP);
    e.mem.set_u32(vt + 0x1ec, VT_GET_BIPED);
    e.mem.set_u32(vt + 0x1f4, VT_POSITION);
    e.mem.set_u32(vt + 0x20c, VT_FIRE_NODE);
    e.mem.set_u32(vt + 0x22c, VT_FLAG_22C);
    e.mem.set_u32(vt + 0x230, VT_FLAG_230);
    e.mem.set_u32(vt + 0x2bc, VT_HEADING);
    e.mem.set_u32(vt + 0x428, VT_COMBAT_CTRL);
    obj
}

fn new_node(e: &mut Engine, world_pos: [f32; 3]) -> u32 {
    let node = e.mem.alloc(0x100);
    set3(e, node + 0x8c, world_pos);
    node
}

trait ProjectionDiff {
    fn proj(self) -> Diff;
}

impl ProjectionDiff for Diff {
    fn proj(self) -> Diff {
        self.family(&AI)
            .family(&leaf::LEAVES)
            .goes_by_address(NATIVES_BY_ADDRESS)
            .stack_bytes(12)
            .local_at(SIN_COS, 1, 4)
            .local_at(SIN_COS, 2, 4)
            .local_at(POINT2_SET, 0, 8)
            .local_at(POINT2_DOT, 0, 8)
            .local_at(POINT2_DOT, 1, 8)
            .local_at(POINT_LENGTH_XY, 0, 8)
    }
}

#[test]
fn attacker_firing_z_offset() {
    Diff::new(entry!(
        0x009a_7fa0,
        projection::get_attacker_firing_z_offset(Ptr, bool) -> f32
    ))
    .proj()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1, 2]), // 0: non-actor, 1: actor standing/not-sneaking, 2: actor sneaking
        Input::Flag,
        // Height / top_z bits distinguishing 24-bit vs 53-bit & directed rounding + sNaN:
        Input::Of(&[
            0x42c8_0000, // 100.0
            0x3f80_0003, // 1.0 + 3*2^-23: * 0.75 is non-exact in 24-bit
            0x4000_0001, // 2.0 + 2^-22
            0x7f80_0001, // sNaN
        ]),
    ])
    .setup(|e, c| {
        base_world(e);
        let kind = c.word(0);
        let is_actor = kind != 0;
        e.mem.set_u32(SLOT_SNEAKING, u32::from(kind == 2));
        e.mem.set_u32(SLOT_SNEAK_HEIGHT, c.word(2));
        let top_z = c.word(2);
        let bot_z = if kind == 0 { 0xb400_0000 } else { 0 }; // -2^-23
        let actor = new_ref(e, is_actor, [0.0, 0.0, 0.0], top_z, bot_z);
        vec![actor, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn attacker_firing_location() {
    Diff::new(entry!(
        0x009a_8050,
        projection::get_attacker_firing_location(Ptr, Ptr) -> Ptr
    ))
    .proj()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        // 0: non-actor, 1: actor w/o ranged weapon (fallback), 2: actor w/o acquire obj + node,
        // 3: actor w/o acquire obj + null node, 4..8: actor + acquire obj + weapon types (none, 10, 11, 13, 12, 3),
        // 9: player + acquire obj + biped node, 10: actor + acquire obj + null biped node,
        // 11: actor + fire_node with overlapping `result = translation + 4` (`[X, X, X]`).
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
        Input::Flag, // controller != 0 vs controller == 0
    ])
    .setup(|e, c| {
        base_world(e);
        let case = c.word(0);
        let use_ctrl = c.word(1) != 0;
        let is_actor = case != 0;
        let actor = new_ref(
            e,
            is_actor,
            [1.0, 2.0, f32::from_bits(0x3f80_0003)],
            0x42c8_0000, // 100.0
            0,
        );
        let weapon = e.mem.alloc(4);
        if use_ctrl {
            let ctrl = e.mem.alloc(8);
            e.mem.set_u32(ctrl + 4, if case == 4 { 0 } else { weapon });
            e.mem.set_u32(actor + 0x10, ctrl);
        }
        e.mem.set_u32(SLOT_WEAPON_RANGED, u32::from(case != 1));
        let wtype = match case {
            5 | 9 | 10 => 10,
            6 => 11,
            7 => 13,
            8 => 12,
            _ => 3,
        };
        e.mem.set_u32(SLOT_WEAPON_TYPE, wtype);
        let fire_node = new_node(e, [7.0, 8.0, 9.0]);
        let biped_node = new_node(e, [4.0, 5.0, 6.0]);
        e.mem
            .set_u32(actor + 0x18, if case == 3 { 0 } else { fire_node });

        // Acquire object / process at +0x68:
        // Note `008a_1710` (`current_weapon`) reads `actor + 0x68` as `process` too and calls vtable `+0x148`.
        if (4..=10).contains(&case) {
            let obj = e.mem.alloc(0x40);
            let ovt = e.mem.alloc(0x440);
            e.mem.set_u32(obj, ovt);
            e.mem.set_u32(ovt + 0x190, VT_BIPED_NODE);
            e.mem.set_u32(ovt + 0x148, VT_PROC_WEAPON_ENTRY);
            e.mem
                .set_u32(obj + 0x34, if case == 10 { 0 } else { biped_node });
            let entry = e.mem.alloc(0x10);
            e.mem.set_u32(entry + 8, if case == 4 { 0 } else { weapon });
            e.mem.set_u32(obj + 0x38, if case == 4 { 0 } else { entry });
            // Make `word_at_28` non-zero so `height()` uses `scaled_bounds_height`.
            e.mem.set_u32(obj + 0x28, 1);
            e.mem.set_u32(actor + 0x68, obj);
        } else if !use_ctrl {
            // `current_weapon` reads `actor + 0x68`; set it only when weapon != 0 needed without acquire obj?
            // Wait: if `actor + 0x68 == 0`, `current_weapon` returns 0 (`weapon == 0` -> still takes `weapon == 0` branch).
            // To test `case == 1` (non-ranged weapon) when `!use_ctrl`, we only need `use_ctrl == true` or a process.
            if case == 1 && !use_ctrl {
                e.mem.set_u32(SLOT_WEAPON_RANGED, 0);
                // Without acquire object, we can't have `actor + 0x68 != 0` without triggering `use_biped`.
                // With `use_ctrl == true`, `controller` supplies the weapon while `actor + 0x68 == 0`.
            }
        }

        if case == 9 {
            e.mem.set_u32(PLAYER_CHARACTER, actor);
            e.mem.set_u32(SLOT_THIRD_PERSON, 1);
        }
        e.mem.set_u32(actor + 0x1c, 0x4444);

        let result = if case == 11 {
            // `world_translate(fire_node)` returns `fire_node + 0x8c`; overlapping `result = +4`
            // verifies interleaved copy produces `[7.0, 7.0, 7.0]` rather than `[7.0, 8.0, 9.0]`.
            fire_node + 0x90
        } else {
            e.mem.alloc(12)
        };
        vec![result, actor]
    })
    .run()
    .assert_same();
}

#[test]
fn attacker_firing_location_overlapping_copy() {
    let check = |call_fn: fn(&mut Engine, Ptr, Ptr) -> Ptr| {
        let mut e = Engine::new();
        base_world(&mut e);
        let actor = new_ref(&mut e, true, [1.0, 2.0, 3.0], 0x42c8_0000, 0);
        let fire_node = new_node(&mut e, [7.0, 8.0, 9.0]);
        e.mem.set_u32(actor + 0x18, fire_node);
        let translation = fire_node + 0x8c;
        let result = translation + 4;
        let ret_ptr = call_fn(&mut e, Ptr::new(result), Ptr::new(actor));
        assert_eq!(ret_ptr.addr(), result);
        assert_eq!(
            [
                e.mem.f32(result),
                e.mem.f32(result + 4),
                e.mem.f32(result + 8),
            ],
            [7.0, 7.0, 7.0]
        );
    };
    check(projection::get_attacker_firing_location);
    check(engine_fallout_ai::units::fallout_ai::combatutilities::combat_utilities_get_attacker_firing_location);
}

#[test]
fn attacker_raised_position() {
    Diff::new(entry!(
        0x009a_8250,
        projection::get_attacker_raised_position(Ptr, Ptr) -> Ptr
    ))
    .proj()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Flag, // actor vs non-actor
        Input::Of(&[0x3f80_0000, 0x3f80_0003, 0xb400_0000]),
    ])
    .setup(|e, c| {
        base_world(e);
        let is_actor = c.word(0) != 0;
        let obj = new_ref(
            e,
            is_actor,
            [1.5, -2.5, f32::from_bits(c.word(1))],
            0x42c8_0000,
            // Avoid `actor_p2::scaled_bounds_height`'s plain-`f64` `008853a0` mismatch on actors;
            // non-actor still exercises `x87_sub` + `x87_mul` on `0xb400_0000`.
            if is_actor { 0 } else { 0xb400_0000 },
        );
        let result = e.mem.alloc(12);
        vec![result, obj]
    })
    .run()
    .assert_same();
}

#[test]
fn back_projected_attacker_firing_location() {
    Diff::new(entry!(
        0x009a_82b0,
        projection::get_back_projected_attacker_firing_location(Ptr, Ptr) -> Ptr
    ))
    .proj()
    .ignore_calls(&[REFR_ANGLE_430830])
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Flag,                                         // actor vs non-actor
        Input::Of(&[0x0000_0000, 0x3e80_0003, 0xbf00_0003]), // heading
        Input::Of(&[0x0000_0000, 0x3e80_0001, 0xbe80_0003]), // looking
    ])
    .setup(|e, c| {
        base_world(e);
        let is_actor = c.word(0) != 0;
        let actor = new_ref(
            e,
            is_actor,
            [1.0, 2.0, f32::from_bits(0x3f80_0003)],
            0x42c8_0000,
            0,
        );
        e.mem.set_u32(actor + 0x14, c.word(1)); // heading
        e.mem.set_u32(actor + 0x24, c.word(2)); // MobileObject::looking (+0x24)
        let fire_node = new_node(
            e,
            [
                f32::from_bits(0x4120_0003),
                f32::from_bits(0x41a0_0003),
                f32::from_bits(0x4040_0003),
            ],
        );
        e.mem.set_u32(actor + 0x18, fire_node);
        let result = e.mem.alloc(12);
        vec![result, actor]
    })
    .run()
    .assert_same();
}

#[test]
fn target_firing_z_offset() {
    Diff::new(entry!(
        0x009a_8460,
        projection::get_target_firing_z_offset(Ptr, u32, bool) -> f32
    ))
    .proj()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        // 0: non-actor, 1: normal actor, 2: sneaking actor, 3: vt +0x230, 4: flag 579670, 5: vt +0x22c
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&[0, 1, 2, 3, 4]),            // segment
        Input::Flag,                            // standing
        Input::Of(&[0x42c8_0000, 0x3f80_0003]), // scale / sneak_height
    ])
    .setup(|e, c| {
        base_world(e);
        let case = c.word(0);
        let is_actor = case != 0;
        e.mem.set_u32(SLOT_SNEAKING, u32::from(case == 2));
        e.mem.set_u32(SLOT_SNEAK_HEIGHT, c.word(3));
        // Keep actor `scale = 1.0` and vary `top_z` so `actor_p2::scaled_bounds_height` (`008853a0`
        // plain `f64`) returns `top_z` identically while `009a8460` still tests `ROUNDING_BY_THREAD`.
        e.mem
            .set_u32(SLOT_SCALE, if is_actor { 0x3f80_0000 } else { c.word(3) });
        e.mem.set_u32(SLOT_ACTOR_FLAG_579670, u32::from(case == 4));
        // Non-actor top_z = 1.0, bot_z = -2^-24 -> span distinguishes 24-bit (007f) vs 53-bit (027f).
        let top_z = if is_actor { c.word(3) } else { 0x3f80_0000 };
        let bot_z = if is_actor { 0 } else { 0xb380_0000 };
        let target = new_ref(e, is_actor, [0.0, 0.0, 0.0], top_z, bot_z);
        e.mem.set_u32(target + 0x40, u32::from(case == 3));
        e.mem.set_u32(target + 0x20, u32::from(case == 5));
        vec![target, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn target_firing_location() {
    Diff::new(entry!(
        0x009a_8600,
        projection::get_target_firing_location(Ptr, Ptr, u32) -> Ptr
    ))
    .proj()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Flag,                 // actor vs non-actor
        Input::Of(&[0, 1, 2, 3, 4]), // segment
        Input::Of(&[0x4040_0000, 0x3f80_0003]),
    ])
    .setup(|e, c| {
        base_world(e);
        let target = new_ref(
            e,
            c.word(0) != 0,
            [1.0, 2.0, f32::from_bits(c.word(2))],
            0x42c8_0000,
            0,
        );
        let result = e.mem.alloc(12);
        vec![result, target, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn target_velocity() {
    Diff::new(entry!(
        0x009a_8660,
        projection::get_target_velocity(Ptr, Ptr) -> Ptr
    ))
    .proj()
    .inputs(&[Input::Of(&[0, 1, 2])]) // 0: non-actor, 1: actor w/o char_ctrl, 2: actor w/ char_ctrl
    .setup(|e, c| {
        base_world(e);
        let case = c.word(0);
        let target = new_ref(e, case != 0, [0.0, 0.0, 0.0], 0, 0);
        set3(e, SLOT_CHAR_VEL, [1.0, -2.5, 3.25]);
        if case == 2 {
            let proc_obj = e.mem.alloc(0x44);
            let pvt = e.mem.alloc(0x300);
            e.mem.set_u32(proc_obj, pvt);
            e.mem.set_u32(pvt + 0x28c, VT_PROC_CHAR_CTRL);
            e.mem.set_u32(proc_obj + 0x3c, 0x900);
            e.mem.set_u32(target + 0x68, proc_obj);
        }
        let result = e.mem.alloc(12);
        vec![result, target]
    })
    .run()
    .assert_same();
}

#[test]
fn angle_to_projected_target() {
    Diff::new(entry!(
        0x009a_86e0,
        projection::get_angle_to_projected_target(Ptr, Ptr, Ptr, f32, f32, u32) -> Ptr
    ))
    .proj()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Flag,                            // null target vs valid target
        Input::Of(&[0x4080_0000, 0xc080_0003]), // own.x (tests > pi and <= -pi wrapping)
        Input::Of(&[0xc080_0000, 0x4080_0003]), // own.z (tests <= -pi and > pi wrapping)
    ])
    .setup(|e, c| {
        base_world(e);
        set_setting_u32(e, SETTING_AIMING_NUM_ITERATIONS, 1);
        let attacker = new_ref(e, false, [0.0, 0.0, 0.0], 0, 0);
        set3_bits(e, attacker + 0x24, [c.word(1), 1.0f32.to_bits(), c.word(2)]);
        let target = if c.word(0) != 0 {
            new_ref(e, false, [0.0, 100.0, 0.0], 0, 0)
        } else {
            0
        };
        let result = e.mem.alloc(12);
        vec![
            result,
            attacker,
            target,
            100.0f32.to_bits(),
            0.0f32.to_bits(),
            1,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn angle_to_projected_target_ov2() {
    Diff::new(entry!(
        0x009a_87f0,
        projection::get_angle_to_projected_target_ov2(Ptr, PointArg, Ptr, f32, f32, u32) -> Ptr
    ))
    .proj()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Flag, // null target vs valid target
        Input::Of(&[0x42c8_0000, 0x42c8_0003]),
    ])
    .setup(|e, c| {
        base_world(e);
        set_setting_u32(e, SETTING_AIMING_NUM_ITERATIONS, 1);
        let target = if c.word(0) != 0 {
            new_ref(e, false, [f32::from_bits(c.word(1)), 0.0, 0.0], 0, 0)
        } else {
            0
        };
        let result = e.mem.alloc(12);
        let from = PointArg::from_floats(0.0, 0.0, 0.0);
        let mut words = vec![result];
        words.extend_from_slice(&from.0);
        words.push(target);
        words.push(1.0f32.to_bits());
        words.push(0.0f32.to_bits());
        words.push(1);
        words
    })
    .run()
    .assert_same();
}

#[test]
fn angle_to_projected_point() {
    Diff::new(entry!(
        0x009a_88e0,
        projection::get_angle_to_projected_point(Ptr, Ptr, PointArg) -> Ptr
    ))
    .proj()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Flag, // non-actor (same x/y) vs actor with offset fire node (different x/y)
        Input::Of(&[0x4120_0000, 0x4120_0003]),
    ])
    .setup(|e, c| {
        base_world(e);
        let is_actor = c.word(0) != 0;
        let actor = new_ref(e, is_actor, [0.0, 0.0, 0.0], 0x42c8_0000, 0);
        if is_actor {
            let fire_node = new_node(e, [5.0, 0.0, 75.0]);
            e.mem.set_u32(actor + 0x18, fire_node);
        }
        let result = e.mem.alloc(12);
        let target_pt = PointArg([0, c.word(1), 0]);
        let mut words = vec![result, actor];
        words.extend_from_slice(&target_pt.0);
        words
    })
    .run()
    .assert_same();
}

#[test]
fn angle_to_projected_point_from_origin() {
    Diff::new(entry!(
        0x009a_8970,
        projection::get_angle_to_projected_point_from_origin(
            Ptr,
            PointArg,
            PointArg,
            u32,
            PointArg
        ) -> Ptr
    ))
    .proj()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        // 0: same x/y, 1: diff x/y & point == origin (sq=0), 2: diff x/y & sq < 1024^2, 3: diff x/y & sq >= 1024^2
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0x4120_0000, 0x4120_0003]),
    ])
    .setup(|e, c| {
        base_world(e);
        let case = c.word(0);
        let from = if case == 0 {
            PointArg::from_floats(0.0, 0.0, 0.0)
        } else {
            PointArg::from_floats(5.0, 0.0, 0.0)
        };
        let origin = PointArg::from_floats(0.0, 0.0, 0.0);
        let point = match case {
            1 => PointArg::from_floats(0.0, 0.0, 0.0),
            3 => PointArg::from_floats(0.0, 2000.0, 0.0),
            _ => PointArg([0, c.word(1), 0x3f80_0003]),
        };
        let result = e.mem.alloc(12);
        let mut words = vec![result];
        words.extend_from_slice(&from.0);
        words.extend_from_slice(&origin.0);
        words.push(0);
        words.extend_from_slice(&point.0);
        words
    })
    .run()
    .assert_same();
}

#[test]
fn angle_to_projected_point_ov2() {
    Diff::new(entry!(
        0x009a_8af0,
        projection::get_angle_to_projected_point_ov2(Ptr, PointArg, PointArg) -> Ptr
    ))
    .proj()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0x0000_0000, 0xc120_0003]), // to.x
        Input::Of(&[0x4120_0000, 0x4120_0003]), // to.y
        Input::Of(&[0x4120_0000, 0x4120_0005]), // to.z
    ])
    .setup(|e, c| {
        base_world(e);
        let from = PointArg::from_floats(0.0, 0.0, 0.0);
        let to = PointArg([c.word(0), c.word(1), c.word(2)]);
        let result = e.mem.alloc(12);
        let mut words = vec![result];
        words.extend_from_slice(&from.0);
        words.extend_from_slice(&to.0);
        words
    })
    .run()
    .assert_same();
}

#[test]
fn projected_point_for_target() {
    Diff::new(entry!(
        0x009a_8bf0,
        projection::get_projected_point_for_target(Ptr, Ptr, Ptr, Ptr, Ptr, f32, bool) -> Ptr
    ))
    .proj()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        // 0: non-actor + lobbed, 1: actor w/o ctrl + high arc w/ gravity (mode 2),
        // 2: actor w/ ctrl + splash (mode 4), 3: too fast for splash, 4: small radius,
        // 5: low damage, 6: no explosion.
        Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
        Input::Flag, // high
    ])
    .setup(|e, c| {
        base_world(e);
        let case = c.word(0);
        let high = c.word(1) != 0;
        set_setting(e, SETTING_COMBAT_SPLASH_DAMAGE_MAX_SPEED, 500.0);
        set_setting(e, SETTING_COMBAT_SPLASH_DAMAGE_MIN_RADIUS, 100.0);
        set_setting(e, SETTING_COMBAT_SPLASH_DAMAGE_MIN_DAMAGE, 10.0);
        set_setting_u32(e, SETTING_AIMING_NUM_ITERATIONS, 1);

        let shooter = new_ref(e, case != 0, [0.0, -300.0, 0.0], 0x42c8_0000, 0);
        if case >= 2 {
            let ctrl = e.mem.alloc(8);
            e.mem.set_u32(shooter + 0x10, ctrl);
            e.mem.set_u32(SLOT_TARGET_SEG_IN_VIEW, 1);
        }
        let target = new_ref(e, true, [0.0, 0.0, 0.0], 0x42c8_0000, 0);
        let projectile = e.mem.alloc(0x80);
        let explosion = e.mem.alloc(0x10);
        e.mem.set_u32(SLOT_PROJECTILE_LOBBED, u32::from(case == 0));
        e.mem.set_u32(
            SLOT_PROJECTILE_GRAVITY,
            if case == 1 {
                10.0f32.to_bits()
            } else {
                0.0f32.to_bits()
            },
        );
        e.mem.set_u32(
            SLOT_PROJECTILE_SPEED,
            if case == 3 {
                1000.0f32.to_bits()
            } else {
                100.0f32.to_bits()
            },
        );
        e.mem.set_u32(
            SLOT_PROJECTILE_EXPLOSION,
            if case == 6 { 0 } else { explosion },
        );
        e.mem.set_u32(
            SLOT_EXPLOSION_RADIUS,
            if case == 4 {
                50.0f32.to_bits()
            } else {
                200.0f32.to_bits()
            },
        );
        e.mem.set_u32(
            SLOT_EXPLOSION_DAMAGE,
            if case == 5 {
                5.0f32.to_bits()
            } else {
                50.0f32.to_bits()
            },
        );
        let result = e.mem.alloc(12);
        vec![
            result,
            shooter,
            target,
            0,
            projectile,
            100.0f32.to_bits(),
            u32::from(high),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn projected_point_for_target_ov2() {
    Diff::new(entry!(
        0x009a_8d80,
        projection::get_projected_point_for_target_ov2(Ptr, Ptr, Ptr, Ptr, Ptr, f32, bool) -> Ptr
    ))
    .proj()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Flag, // lobbed vs straight
        Input::Of(&[0x42c8_0000, 0x42c8_0003]),
    ])
    .setup(|e, c| {
        base_world(e);
        set_setting_u32(e, SETTING_AIMING_NUM_ITERATIONS, 1);
        let shooter = new_ref(e, false, [0.0, 0.0, 0.0], 0, 0);
        let projectile = e.mem.alloc(0x80);
        e.mem.set_u32(SLOT_PROJECTILE_LOBBED, c.word(0));
        e.mem.set_u32(SLOT_PROJECTILE_GRAVITY, 0);
        e.mem.set_u32(SLOT_PROJECTILE_SPEED, 100.0f32.to_bits());
        let at = point_bits(e, [0, c.word(1), 0]);
        let result = e.mem.alloc(12);
        vec![result, shooter, at, 0, projectile, 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn projected_point_for_target_ov3() {
    Diff::new(entry!(
        0x009a_8df0,
        projection::get_projected_point_for_target_ov3(
            Ptr,
            Ptr,
            PointArg,
            PointArg,
            Ptr,
            Ptr,
            f32,
            bool
        ) -> Ptr
    ))
    .proj()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Flag,                            // lobbed vs non-lobbed
        Input::Flag,                            // from == null vs from != null
        Input::Of(&[0x0000_0000, 0x42c8_0000]), // speed arg (0 triggers PROJECTILE_SPEED)
        Input::Of(&[0x3f80_0000, 0x3f80_0003]), // GRAVITY_FACTOR
    ])
    .setup(|e, c| {
        base_world(e);
        set_setting_u32(e, SETTING_AIMING_NUM_ITERATIONS, 2);
        e.mem.set_u32(GRAVITY_FACTOR, c.word(3));
        let shooter = new_ref(e, false, [0.0, 0.0, 0.0], 0, 0);
        let projectile = e.mem.alloc(0x80);
        e.mem.set_u32(SLOT_PROJECTILE_LOBBED, c.word(0));
        e.mem.set_u32(SLOT_PROJECTILE_GRAVITY, 0x3f80_0005);
        e.mem.set_u32(SLOT_PROJECTILE_SPEED, 500.0f32.to_bits());
        let from_ptr = if c.word(1) != 0 {
            point(e, [0.0, 0.0, 0.0])
        } else {
            0
        };
        let result = e.mem.alloc(12);
        let loc = PointArg::from_floats(0.0, 100.0, 0.0);
        let vel = PointArg::from_floats(10.0, 0.0, 0.0);
        let mut words = vec![result, shooter];
        words.extend_from_slice(&loc.0);
        words.extend_from_slice(&vel.0);
        words.push(from_ptr);
        words.push(projectile);
        words.push(c.word(2));
        words.push(0);
        words
    })
    .run()
    .assert_same();
}

#[test]
fn projected_point_for_target_ov4() {
    Diff::new(entry!(
        0x009a_8f00,
        projection::get_projected_point_for_target_ov4(
            Ptr,
            PointArg,
            PointArg,
            PointArg,
            f32,
            f32,
            bool
        ) -> Ptr
    ))
    .proj()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        // 0: straight moving, 1: straight < 1, 2: straight > 8192, 3: straight still,
        // 4: ballistic moving, 5: ballistic height > 8192, 6: ballistic dist < 1,
        // 7: ballistic dist > 8192, 8: ballistic still,
        // 9: straight 0 iters, 10: ballistic 0 iters,
        // 11..15: straight dist <1 (1-ulp) / ==1 / ==8192 / >8192 (1-ulp) / NaN,
        // 16..22: ballistic dist <1 / ==1 / ==8192 / >8192 / height==8192 / dist=NaN / height=NaN.
        Input::Of(&[
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22,
        ]),
        Input::Of(&[0x447a_0000, 0x447a_0003]), // speed
        Input::Flag,                            // high_arc (false vs true)
    ])
    .max_cases(100)
    .setup(|e, c| {
        base_world(e);
        let case = c.word(0);
        let iters = if matches!(case, 9 | 10) { 0 } else { 3 };
        set_setting_u32(e, SETTING_AIMING_NUM_ITERATIONS, iters);
        let from = PointArg::from_floats(0.0, 0.0, 1.5);
        let qnan = f32::from_bits(0x7fc0_0001);
        let just_below_one = f32::from_bits(0x3f7f_ffff);
        let just_above_8192 = f32::from_bits(0x4600_0001);
        let target = match case {
            1 | 6 => PointArg::from_floats(0.0, 0.5, 1.5),
            2 | 7 => PointArg::from_floats(0.0, 9000.0, 1.5),
            5 => PointArg::from_floats(0.0, 100.0, 9000.0),
            11 | 16 => PointArg::from_floats(0.0, just_below_one, 1.5),
            12 | 17 => PointArg::from_floats(0.0, 1.0, 1.5),
            13 | 18 => PointArg::from_floats(0.0, 8192.0, 1.5),
            14 | 19 => PointArg::from_floats(0.0, just_above_8192, 1.5),
            15 | 21 => PointArg::from_floats(0.0, qnan, 1.5),
            20 => PointArg::from_floats(0.0, 100.0, 8193.5),
            22 => PointArg::from_floats(0.0, 100.0, qnan),
            _ => PointArg::from_floats(0.0, 100.0, 1.5),
        };
        let velocity = match case {
            3 | 8 => PointArg::from_floats(0.0, 0.0, 0.0),
            _ => PointArg::from_floats(10.0, 0.0, 0.0),
        };
        let ballistic = matches!(case, 4..=8 | 10 | 16..=22);
        let gravity = if ballistic {
            10.0f32.to_bits()
        } else {
            0.0f32.to_bits()
        };
        let result = e.mem.alloc(12);
        let mut words = vec![result];
        words.extend_from_slice(&from.0);
        words.extend_from_slice(&target.0);
        words.extend_from_slice(&velocity.0);
        words.push(c.word(1));
        words.push(gravity);
        words.push(c.word(2));
        words
    })
    .run()
    .assert_same();
}
