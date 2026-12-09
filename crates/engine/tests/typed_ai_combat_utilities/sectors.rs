//! Differential tests for `combat_utilities::sectors` (`009a9180`..`009a9f20`).

use engine as _;
use engine_core::entry;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::x87::{x87_add, x87_m32, x87_mul, x87_store32, x87_sub};
use engine_typed::ai::{combat_utilities::sectors, AI};

/// Control words covering 24-bit main-thread modes and 53-bit AI-thread mode.
const ROUNDING_BY_THREAD: [u16; 5] = [0x007f, 0x047f, 0x087f, 0x0c7f, 0x027f];

/// Exe globals and constants used by the `sectors` slice.
const FLOAT_512: u32 = 0x0102_31a0;
const FLOAT_1024: u32 = 0x0102_36e0;
const FLOAT_64: u32 = 0x0101_e6ec;
const FLOAT_128: u32 = 0x0101_e704;
const FLOAT_5: u32 = 0x0101_712c;
const DOUBLE_2: u32 = 0x0101_1590;
const DOUBLE_16: u32 = 0x0102_40b8;
const DOUBLE_256: u32 = 0x0102_31d8;
const DOUBLE_360: u32 = 0x0103_c348;
const DOUBLE_RADIANS_TO_DEGREES: u32 = 0x0102_f248;
const DOUBLE_ZERO: u32 = 0x0101_2060;
const GRAVITY_FACTOR: u32 = 0x011f_1c00;

const UP_VECTOR: u32 = 0x011a_9484;
const SECTOR_COUNT: u32 = 0x011a_558c;
const SECTOR_SPREAD: u32 = 0x011a_5590;
const TARGET_MAP_OWNER: u32 = 0x011f_1958;
const TES_OBJECT: u32 = 0x011d_ea10;

const SETTING_COMBAT_ABSOLUTE_MAX_RANGE_MULT: u32 = 0x011c_e87c;
const SETTING_COMBAT_PROJECTILE_MAX_RANGE_OPTIMAL_MULT: u32 = 0x011c_eab0;
const SETTING_DANGEROUS_PROJECTILE_EXPLOSION_DAMAGE: u32 = 0x011c_f3f0;
const SETTING_DANGEROUS_PROJECTILE_EXPLOSION_RADIUS: u32 = 0x011c_ea74;
const SETTING_DEBUG_COMBAT_PROJECTILE_LOS_TIME: u32 = 0x011f_1c24;

/// External non-native callees and overridable `00525a90`.
const CONTROLLER_SUB_OBJECT: u32 = 0x0098_0070;
const CONTROLLER_FACTOR_508050: u32 = 0x0050_8050;
const WEAPON_MIN_RANGE: u32 = 0x004a_0db0;
const WEAPON_OPTIMAL_RANGE: u32 = 0x0064_6f50;
const WEAPON_IGNORE_RANGE_MULT: u32 = 0x0064_7790;
const CONTROLLER_ACTOR: u32 = 0x0097_ae90;
const WEAPON_PROJECTILE: u32 = 0x0052_5a90;
const PROJECTILE_EXPLOSION: u32 = 0x004f_d3c0;
const EXPLOSION_GET_RADIUS: u32 = 0x0047_7900;
const ACTOR_GET_RADIUS: u32 = 0x008b_e1b0;
const POINT_CROSS: u32 = 0x004b_3800;
const EDGE_WIDE_FLAG: u32 = 0x0098_2be0;
const COMBAT_PLAN_CONTAINS_ACTION: u32 = 0x0098_1940;
const WEAPON_IS_RANGED: u32 = 0x004c_0c30;
const WORLD_LOCATION_IS_LOADED: u32 = 0x0052_7a00;
const EXPLOSION_DAMAGE: u32 = 0x006a_78f0;
const EXPLOSION_DANGER_REACH: u32 = 0x0064_79a0;
const GET_Z_ANGLE_FROM_VECTOR: u32 = 0x004b_13c0;
const MAKE_LINE: u32 = 0x004b_3890;
const TES_ADD_TEMP_DEBUG_OBJECT: u32 = 0x0045_8e20;
const MAKE_TRI_POINT: u32 = 0x004b_29b0;
const PROJECTILE_FLAG_4FD420: u32 = 0x004f_d420;
const PROJECTILE_GRAVITY: u32 = 0x0096_6980;
const PROJECTILE_SPEED: u32 = 0x0069_ef80;

/// Native callees in other families reached by `sectors` via `typed_call!`.
const NATIVES_BY_ADDRESS: &[u32] = &[
    0x0040_1050,
    0x0040_3d30,
    0x0040_3e20,
    0x0040_4010,
    0x0040_ebd0,
    0x0041_4430,
    0x0042_f5a0,
    0x0043_6aa0,
    0x0043_9e90,
    0x0043_9ef0,
    0x0044_0460,
    0x0044_1110,
    0x0044_ddc0,
    0x0045_bb20,
    0x004f_d3e0,
    0x0056_53d0,
    0x0064_50c0,
    0x0069_ef80,
    0x006a_7ad0,
    0x006e_4820,
    0x0070_31c0,
    0x0085_3130,
    0x00a5_a040,
    0x00ec_62c0,
];

fn ret_u(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ret_f(st0: f32) -> Ret {
    Ret {
        st0: f64::from(st0),
        ..Ret::default()
    }
}

fn ret_d(st0: f64) -> Ret {
    Ret {
        st0,
        ..Ret::default()
    }
}

fn map_sector_pages(e: &mut Engine) {
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_7000,
        0x0101_e000,
        0x0102_3000,
        0x0102_4000,
        0x0102_f000,
        0x0103_c000,
        0x011a_5000,
        0x011a_9000,
        0x011c_e000,
        0x011c_f000,
        0x011d_e000,
        0x011f_1000,
        0x0120_2000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global(FLOAT_512, 512.0f32);
    e.set_global(FLOAT_1024, 1024.0f32);
    e.set_global(FLOAT_64, 64.0f32);
    e.set_global(FLOAT_128, 128.0f32);
    e.set_global(FLOAT_5, 5.0f32);
    e.set_global(DOUBLE_2, 2.0f64);
    e.set_global(DOUBLE_16, 16.0f64);
    e.set_global(DOUBLE_256, 256.0f64);
    e.set_global(DOUBLE_360, 360.0f64);
    e.set_global(DOUBLE_RADIANS_TO_DEGREES, 57.295_776_367_187_5f64);
    e.set_global(DOUBLE_ZERO, 0.0f64);
    e.set_global(GRAVITY_FACTOR, 1.0f32);
    e.set_global(SECTOR_COUNT, 30i32);
    e.set_global(SECTOR_SPREAD, 2i32);
    put_vec3(e, UP_VECTOR, [0.0, 0.0, 1.0]);
    // SSE2 flag for `_ftol2_sse` (`00ec62c0`).
    e.map(0x011f_6000, 0x1000);
    e.mem.set_u32(0x011f_622c, 1);
}

fn put_vec3(e: &mut Engine, at: u32, v: [f32; 3]) {
    for (i, val) in (0u32..).zip(v) {
        e.mem.set_f32(at + 4 * i, val);
    }
}

fn set_setting_f32(e: &mut Engine, setting: u32, value: f32) {
    e.mem.set_f32(setting + 4, value);
}

fn make_vtable_object(e: &mut Engine, size: u32) -> (u32, u32) {
    let vtable = e.mem.alloc(0x500);
    let obj = e.mem.alloc(size.max(4));
    e.mem.set_u32(obj, vtable);
    (obj, vtable)
}

fn set_vcall(
    e: &mut Engine,
    vtable: u32,
    slot: u32,
    handler: impl FnMut(&mut Engine, &[u32]) -> Ret + 'static,
) {
    let target = e.mem.alloc(4);
    e.mem.set_u32(vtable + slot, target);
    e.register_double(target, handler);
}

fn install_setting_reader(e: &mut Engine) {
    e.register(0x0040_3e20, |_, a| ret_u(a[0].wrapping_add(4)));
}

fn install_float_helpers(e: &mut Engine) {
    e.register(0x0040_4010, |_, a| {
        let first = f32::from_bits(a[0]);
        let second = f32::from_bits(a[1]);
        ret_f(if second < first { first } else { second })
    });
    e.register(0x0040_ebd0, |_, a| {
        let a_f = f32::from_bits(a[0]);
        let b_f = f32::from_bits(a[1]);
        ret_f(if b_f > a_f { a_f } else { b_f })
    });
}

fn install_point_math(e: &mut Engine) {
    e.register(0x0043_9e90, |e, a| {
        for i in 0..3 {
            let v = x87_store32(x87_add(
                x87_m32(e.mem.u32(a[0] + 4 * i)),
                x87_m32(e.mem.u32(a[2] + 4 * i)),
            ));
            e.mem.set_u32(a[1] + 4 * i, v);
        }
        ret_u(a[1])
    });
    e.register(0x0043_9ef0, |e, a| {
        for i in 0..3 {
            let v = x87_store32(x87_sub(
                x87_m32(e.mem.u32(a[0] + 4 * i)),
                x87_m32(e.mem.u32(a[2] + 4 * i)),
            ));
            e.mem.set_u32(a[1] + 4 * i, v);
        }
        ret_u(a[1])
    });
    e.register(0x0045_bb20, |e, a| {
        for i in 0..3 {
            let v = x87_store32(x87_mul(x87_m32(e.mem.u32(a[0] + 4 * i)), x87_m32(a[2])));
            e.mem.set_u32(a[1] + 4 * i, v);
        }
        ret_u(a[1])
    });
    e.register(POINT_CROSS, |e, a| {
        let ax = e.mem.f32(a[0]);
        let ay = e.mem.f32(a[0] + 4);
        let az = e.mem.f32(a[0] + 8);
        let bx = e.mem.f32(a[2]);
        let by = e.mem.f32(a[2] + 4);
        let bz = e.mem.f32(a[2] + 8);
        put_vec3(
            e,
            a[1],
            [ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx],
        );
        ret_u(a[1])
    });
}

// ---- 009a9180 / 009a9350 -----------------------------------------------------------------------

#[test]
fn compute_optimal_weapon_ranges() {
    let report = Diff::new(entry!(
        0x009a_9180,
        sectors::combat_utilities_compute_optimal_weapon_ranges(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&AI)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        map_sector_pages(e);
        install_setting_reader(e);
        install_float_helpers(e);
        let mode = case.word(0);

        let controller = e.mem.alloc(0x20);
        let object = e.mem.alloc(0x40);
        let actor = e.mem.alloc(0x20);
        let min_out = e.mem.alloc(4);
        let opt_out = e.mem.alloc(4);
        let max_out = e.mem.alloc(4);

        // Include inputs whose product differs between 24-bit and 53-bit x87 precision.
        e.mem
            .set_f32(object + 0x38, if mode == 0 { 1.0 / 3.0 } else { 0.5 });
        let factor_508050 = if mode == 0 { 3.0f64 } else { 1.5f64 };
        set_setting_f32(
            e,
            SETTING_COMBAT_ABSOLUTE_MAX_RANGE_MULT,
            if mode == 0 { 1.0 + 1e-7 } else { 3.0 },
        );
        set_setting_f32(e, SETTING_COMBAT_PROJECTILE_MAX_RANGE_OPTIMAL_MULT, 0.5);

        e.register_double(CONTROLLER_SUB_OBJECT, move |_, _| ret_u(object));
        e.register_double(CONTROLLER_FACTOR_508050, move |_, _| ret_d(factor_508050));
        e.register_double(CONTROLLER_ACTOR, move |_, _| ret_u(actor));

        if mode == 0 {
            return args![controller, 0u32, min_out, opt_out, max_out].to_vec();
        }

        let weapon = e.mem.alloc(0x20);
        let ignore_mult = u32::from(mode == 2 || mode == 4);
        e.register_double(WEAPON_MIN_RANGE, move |_, _| {
            ret_f(if mode == 5 { 20.0 } else { 50.0 })
        });
        e.register_double(WEAPON_OPTIMAL_RANGE, move |_, _| {
            ret_f(if mode == 4 { 200.0 } else { 2000.0 })
        });
        e.register_double(WEAPON_IGNORE_RANGE_MULT, move |_, _| ret_u(ignore_mult));

        if mode == 1 {
            e.register(WEAPON_PROJECTILE, |_, _| ret_u(0));
            return args![controller, weapon, min_out, opt_out, max_out].to_vec();
        }

        let projectile = e.mem.alloc(0x80);
        e.mem.set_f32(projectile + 0x6c, 1500.0);
        e.mem.set_f32(projectile + 0x68, 800.0);
        e.register_double(WEAPON_PROJECTILE, move |_, _| ret_u(projectile));
        e.register_double(PROJECTILE_FLAG_4FD420, move |_, _| {
            ret_u(u32::from(mode != 5))
        });
        e.register(PROJECTILE_GRAVITY, |_, _| ret_f(400.0));
        e.register(PROJECTILE_SPEED, |_, _| ret_f(800.0));

        let explosion = if mode == 2 { 0 } else { e.mem.alloc(0x20) };
        e.register_double(PROJECTILE_EXPLOSION, move |_, _| ret_u(explosion));
        e.register_double(EXPLOSION_GET_RADIUS, move |_, _| {
            ret_f(if mode == 3 { 100.0 } else { 700.0 })
        });

        args![controller, weapon, min_out, opt_out, max_out].to_vec()
    })
    .run();
    report.assert_same();
}

#[test]
fn float_at_38() {
    let report = Diff::new(entry!(0x009a_9350, sectors::float_at_38(Ptr) -> f32))
        .family(&AI)
        .inputs(&[Input::Word])
        .max_cases(8)
        .setup(|e, case| {
            let this = e.mem.alloc(0x40);
            let bits = match case.word(0) % 4 {
                0 => 0.0f32.to_bits(),
                1 => (-3.25f32).to_bits(),
                2 => 0x7f80_0001, // signalling NaN
                _ => 0x7fc0_0042, // quiet NaN
            };
            e.mem.set_u32(this + 0x38, bits);
            args![this].to_vec()
        })
        .run();
    report.assert_same();
}

// ---- 009a9370 / 009a93a0 / 009a93e0 / 009a95f0 -------------------------------------------------

#[test]
fn calculate_cover_positions() {
    let report = Diff::new(entry!(
        0x009a_9370,
        sectors::combat_utilities_calculate_cover_positions(Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&AI)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        map_sector_pages(e);
        install_point_math(e);
        let controller = e.mem.alloc(0x10);
        let cover = e.mem.alloc(0xc0);
        let edge = cover + 0x14;
        put_vec3(e, edge + 0x28, [10.0, 20.0, 0.0]);
        put_vec3(e, edge + 0x34, [110.0, 20.0, 0.0]);
        put_vec3(e, edge + 0x40, [1.0, 0.0, 0.0]);
        let info = cover + 0x70;
        e.mem.set_u8(info, 2);
        e.mem.set_u8(info + 2, 4);
        e.mem.set_u8(info + 3, 1);

        let actor = e.mem.alloc(0x10);
        e.register_double(CONTROLLER_ACTOR, move |_, _| ret_u(actor));
        e.register(ACTOR_GET_RADIUS, |_, _| ret_f(4.0));
        let height_flag = case.word(0) & 1;
        e.register_double(0x006e_4820, move |_, _| ret_u(height_flag));
        e.register(EDGE_WIDE_FLAG, |_, _| ret_u(0));

        let left = e.mem.alloc(12);
        let right = e.mem.alloc(12);
        args![controller, cover, left, right].to_vec()
    })
    .run();
    report.assert_same();
}

#[test]
fn calculate_cover_edge_positions() {
    let report = Diff::new(entry!(
        0x009a_93a0,
        sectors::calculate_cover_edge_positions(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&AI)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        map_sector_pages(e);
        install_point_math(e);
        let controller = e.mem.alloc(0x10);
        let edge = e.mem.alloc(0x60);
        put_vec3(e, edge + 0x28, [0.0, 0.0, 0.0]);
        put_vec3(e, edge + 0x34, [50.0, 0.0, 0.0]);
        put_vec3(e, edge + 0x40, [0.0, 1.0, 0.0]);
        let info = e.mem.alloc(8);
        e.mem.set_u8(info, 3);
        e.mem.set_u8(info + 2, 5);
        e.mem.set_u8(info + 3, 2);

        let actor = e.mem.alloc(0x10);
        e.register_double(CONTROLLER_ACTOR, move |_, _| ret_u(actor));
        e.register(ACTOR_GET_RADIUS, |_, _| ret_f(6.5));
        let height_flag = case.word(0) & 1;
        e.register_double(0x006e_4820, move |_, _| ret_u(height_flag));
        e.register(EDGE_WIDE_FLAG, |_, _| ret_u(1));

        let left = e.mem.alloc(12);
        let right = e.mem.alloc(12);
        args![controller, edge, info, left, right].to_vec()
    })
    .run();
    report.assert_same();
}

#[test]
fn calculate_cover_edge_positions_for_radius() {
    let report = Diff::new(entry!(
        0x009a_93e0,
        sectors::calculate_cover_edge_positions_for_radius(f32, Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&AI)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, case| {
        map_sector_pages(e);
        install_point_math(e);
        let mode = case.word(0);

        let edge = e.mem.alloc(0x60);
        put_vec3(e, edge + 0x28, [0.0, 0.0, 0.0]);
        put_vec3(e, edge + 0x34, [100.0, 0.0, 0.0]);
        put_vec3(e, edge + 0x40, [1.0, 0.0, 0.0]);
        let info = e.mem.alloc(8);
        e.mem.set_u8(info, 2);
        e.mem.set_u8(info + 2, 4);
        e.mem.set_u8(info + 3, 1);

        let left = if mode == 0 || mode == 2 || mode == 7 {
            0
        } else {
            e.mem.alloc(12)
        };
        let right = if mode == 0 || mode == 1 || mode == 6 {
            0
        } else {
            e.mem.alloc(12)
        };

        // `radius + 16.0`: `1e-6` differs between 24-bit and 53-bit before `fstp dword` when directed rounding is active.
        let radius = if mode == 1 { 1e-6f32 } else { 4.0f32 };
        let height_is_2 = u32::from(mode >= 5);
        let edge_wide = u32::from(mode == 3);
        if mode == 4 {
            e.mem.set_u8(info + 4, 1);
            e.mem.set_u8(info + 5, 1);
        } else if mode == 3 {
            e.mem.set_u8(info + 5, 0);
        }

        e.register_double(0x006e_4820, move |_, _| ret_u(height_is_2));
        e.register_double(EDGE_WIDE_FLAG, move |_, _| ret_u(edge_wide));
        args![radius, edge, info, left, right].to_vec()
    })
    .run();
    report.assert_same();
}

#[test]
fn cover_info_width() {
    let report = Diff::new(entry!(0x009a_95f0, sectors::cover_info_width(Ptr) -> f32))
        .family(&AI)
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[Input::Word])
        .max_cases(8)
        .setup(|e, case| {
            map_sector_pages(e);
            let mode = case.word(0) % 4;
            if mode == 3 {
                // Non-power-of-two divisor to exercise 24-bit vs 53-bit `fdiv` + `fiadd` + `fimul`.
                e.set_global(DOUBLE_2, 3.0f64);
            }
            let info = e.mem.alloc(4);
            e.mem.set_u8(
                info,
                match mode {
                    0 => 0,
                    1 => 3,
                    2 => 255,
                    _ => 7,
                },
            );
            e.mem.set_u8(
                info + 2,
                match mode {
                    0 => 0,
                    1 => 5,
                    2 => 255,
                    _ => 1,
                },
            );
            e.mem.set_u8(
                info + 3,
                match mode {
                    0 => 0,
                    1 => 2,
                    2 => 255,
                    _ => 100,
                },
            );
            args![info].to_vec()
        })
        .run();
    report.assert_same();
}

// ---- 009a9630 / 009a96c0 / 009a96f0 / 009a9720 -------------------------------------------------

fn setup_actor_weapon(e: &mut Engine, actor: u32, weapon: u32) {
    let (process, proc_vt) = make_vtable_object(e, 0x10);
    e.mem.set_u32(actor + 0x68, process);
    let entry = if weapon != 0 {
        let slot = e.mem.alloc(0x10);
        e.mem.set_u32(slot + 8, weapon);
        slot
    } else {
        0
    };
    set_vcall(e, proc_vt, 0x148, move |_, _| ret_u(entry));
    e.register(0x0044_ddc0, |e, a| ret_u(e.mem.u32(a[0] + 8)));
}

#[test]
fn is_actor_using_melee() {
    let report = Diff::new(entry!(
        0x009a_9630,
        sectors::combat_utilities_is_actor_using_melee(Ptr) -> bool
    ))
    .family(&AI)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, case| {
        let mode = case.word(0);
        let (actor, vtable) = make_vtable_object(e, 0x80);
        let controller = e.mem.alloc(0x10);
        let weapon = e.mem.alloc(0x10);

        let has_controller = mode >= 3;
        let has_weapon = mode != 0 && mode != 3;
        let is_melee = u32::from(mode == 1 || mode == 4);

        let ctrl_ret = if has_controller { controller } else { 0 };
        let wpn_ret = if has_weapon { weapon } else { 0 };
        set_vcall(e, vtable, 0x428, move |_, _| ret_u(ctrl_ret));
        e.register_double(0x0070_31c0, move |_, _| ret_u(wpn_ret));
        setup_actor_weapon(e, actor, wpn_ret);
        e.register_double(0x0064_50c0, move |_, _| ret_u(is_melee));
        e.register_double(COMBAT_PLAN_CONTAINS_ACTION, move |_, a| {
            ret_u(u32::from(
                (mode == 5 && a[1] == 7) || (mode == 6 && a[1] == 8),
            ))
        });
        args![actor].to_vec()
    })
    .run();
    report.assert_same();
}

#[test]
fn is_actor_using_ranged() {
    let report = Diff::new(entry!(
        0x009a_96c0,
        sectors::combat_utilities_is_actor_using_ranged(Ptr) -> bool
    ))
    .family(&AI)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .inputs(&[Input::Word])
    .max_cases(4)
    .setup(|e, case| {
        let mode = case.word(0) % 3;
        let actor = e.mem.alloc(0x80);
        let weapon = if mode == 0 { 0 } else { e.mem.alloc(0x10) };
        setup_actor_weapon(e, actor, weapon);
        e.register_double(WEAPON_IS_RANGED, move |_, _| ret_u(u32::from(mode == 2)));
        args![actor].to_vec()
    })
    .run();
    report.assert_same();
}

#[test]
fn can_actor_exist_in_space() {
    let report = Diff::new(entry!(
        0x009a_96f0,
        sectors::combat_utilities_can_actor_exist_in_space(Ptr, Ptr) -> bool
    ))
    .family(&AI)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .inputs(&[Input::Word])
    .max_cases(4)
    .setup(|e, case| {
        let mode = case.word(0) % 3;
        let reference = e.mem.alloc(0x10);
        let location = e.mem.alloc(0x10);
        e.register_double(0x0056_53d0, move |_, _| ret_u(u32::from(mode == 2)));
        e.register_double(WORLD_LOCATION_IS_LOADED, move |_, _| {
            ret_u(u32::from(mode == 1))
        });
        args![reference, location].to_vec()
    })
    .run();
    report.assert_same();
}

#[test]
fn is_dangerous_explosion() {
    let report = Diff::new(entry!(
        0x009a_9720,
        sectors::combat_utilities_is_dangerous_explosion(Ptr) -> bool
    ))
    .family(&AI)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        map_sector_pages(e);
        install_setting_reader(e);
        set_setting_f32(e, SETTING_DANGEROUS_PROJECTILE_EXPLOSION_DAMAGE, 20.0);
        set_setting_f32(e, SETTING_DANGEROUS_PROJECTILE_EXPLOSION_RADIUS, 100.0);

        let mode = case.word(0);
        if mode == 0 {
            return args![0u32].to_vec();
        }
        let explosion = e.mem.alloc(0x10);
        let damage = match mode {
            1 => 10.0,
            2 => 20.0,
            3 => f32::NAN,
            _ => 30.0,
        };
        let reach = match mode {
            4 => 80.0,
            5 => f32::NAN,
            _ => 120.0,
        };
        e.register_double(EXPLOSION_DAMAGE, move |_, _| ret_f(damage));
        e.register(EXPLOSION_GET_RADIUS, |_, _| ret_f(300.0));
        e.register_double(EXPLOSION_DANGER_REACH, move |_, _| ret_f(reach));
        args![explosion].to_vec()
    })
    .run();
    report.assert_same();
}

// ---- 009a97b0 .. 009a9f00 ----------------------------------------------------------------------

#[test]
fn wrap_sector() {
    let report = Diff::new(entry!(0x009a_97b0, sectors::wrap_sector(i8, i8) -> i8))
        .family(&AI)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            map_sector_pages(e);
            match case.word(0) {
                0 => args![5i8, 3i8].to_vec(),
                1 => args![1i8, -3i8].to_vec(),
                2 => args![28i8, 3i8].to_vec(),
                3 => args![0x105u32, 0xffff_fffeu32].to_vec(),
                _ => args![127i8, 5i8].to_vec(),
            }
        })
        .run();
    report.assert_same();
}

#[test]
fn is_sector_taken() {
    let report = Diff::new(entry!(
        0x009a_9800,
        sectors::is_sector_taken(u32, i8) -> bool
    ))
    .family(&AI)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        map_sector_pages(e);
        match case.word(0) {
            0 => args![1u32 << 5, 5i8].to_vec(),  // direct hit
            1 => args![1u32 << 29, 0i8].to_vec(), // before neighbour (step 1, wrapped)
            2 => args![1u32 << 28, 0i8].to_vec(), // before neighbour (step 2, wrapped)
            3 => args![1u32 << 1, 29i8].to_vec(), // after neighbour (step 2, wrapped)
            4 => args![1u32 << 3, 0i8].to_vec(),  // outside spread
            _ => args![0u32, 10i8].to_vec(),      // empty mask
        }
    })
    .run();
    report.assert_same();
}

#[test]
fn find_nearest_free_sector() {
    let report = Diff::new(entry!(
        0x009a_98a0,
        sectors::find_nearest_free_sector(u32, i8) -> i8
    ))
    .family(&AI)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        map_sector_pages(e);
        match case.word(0) {
            0 => args![0u32, 7i8].to_vec(), // step 0 free
            1 => args![0b111u32 | (1 << 29) | (1 << 28), 0i8].to_vec(), // step 5 (`after`) free
            2 => args![0xffu32, 3i8].to_vec(), // `before` (`27`) free before `after` (`10`)
            _ => args![u32::MAX, 7i8].to_vec(), // all taken -> -1
        }
    })
    .run();
    report.assert_same();
}

#[test]
fn mark_sector_taken() {
    let report = Diff::new(entry!(
        0x009a_9940,
        sectors::mark_sector_taken(u32, i8) -> u32
    ))
    .family(&AI)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        map_sector_pages(e);
        match case.word(0) {
            0 => args![0u32, 0i8].to_vec(),
            1 => args![1u32 << 10, 29i8].to_vec(),
            _ => args![0x1234_0000u32, 15i8].to_vec(),
        }
    })
    .run();
    report.assert_same();
}

#[test]
fn angle_to_sector() {
    let report = Diff::new(entry!(0x009a_99d0, sectors::angle_to_sector(f32) -> i32))
        .family(&AI)
        .goes_by_address(NATIVES_BY_ADDRESS)
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            map_sector_pages(e);
            let degrees = match case.word(0) {
                0 => 0.0f32,
                1 => 95.0f32,
                2 => -13.0f32,
                // 12.0 / 360.0 = 1/30: rounds up in 24-bit nearest (1), down in 24-bit floor/chop (0).
                3 => 12.0f32,
                _ => 359.5f32,
            };
            args![degrees].to_vec()
        })
        .run();
    report.assert_same();
}

#[test]
fn sector_to_angle() {
    let report = Diff::new(entry!(0x009a_99f0, sectors::sector_to_angle(i8) -> f32))
        .family(&AI)
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[Input::Word])
        .max_cases(6)
        .setup(|e, case| {
            map_sector_pages(e);
            match case.word(0) % 4 {
                0 => args![0i8].to_vec(),
                1 => args![7i8].to_vec(),
                2 => args![-1i8].to_vec(),
                _ => {
                    // Non-divisor count so `sector * 360 / 7` differs between 24-bit and 53-bit.
                    e.set_global(SECTOR_COUNT, 7i32);
                    args![1i8].to_vec()
                }
            }
        })
        .run();
    report.assert_same();
}

#[test]
fn assign_melee_attack_sectors() {
    let report = Diff::new(entry!(
        0x009a_9a20,
        sectors::assign_melee_attack_sectors(Ptr, Ptr) -> bool
    ))
    .family(&AI)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, case| {
        map_sector_pages(e);
        install_point_math(e);
        let mode = case.word(0);

        let owner = e.mem.alloc(0x30);
        e.set_global(TARGET_MAP_OWNER, owner);
        e.register(0x0044_1110, |_, _| ret_u(0x60));

        if mode == 0 {
            return args![0u32, 0x100u32].to_vec();
        }
        let target = e.mem.alloc(0x40);
        let actor_other = e.mem.alloc(0x40);
        if mode == 1 {
            e.register(0x0085_3130, |_, _| ret_u(0));
            return args![target, actor_other].to_vec();
        }

        let target_pos = e.mem.alloc(12);
        put_vec3(e, target_pos, [0.0, 0.0, 0.0]);

        let (a1, a1_vt) = make_vtable_object(e, 0x20);
        let (a2, a2_vt) = make_vtable_object(e, 0x20);
        let (a3, a3_vt) = make_vtable_object(e, 0x20);
        let (a4, a4_vt) = make_vtable_object(e, 0x20);
        let c1 = e.mem.alloc(0x100);
        let c2 = e.mem.alloc(0x100);
        let c3 = e.mem.alloc(0x100);
        let (flagged_obj, flagged_vt) = make_vtable_object(e, 0x20);
        let (unflagged_obj, unflagged_vt) = make_vtable_object(e, 0x20);

        set_vcall(e, a1_vt, 0x428, move |_, _| ret_u(c1));
        set_vcall(e, a2_vt, 0x428, move |_, _| ret_u(c2));
        set_vcall(e, a3_vt, 0x428, move |_, _| ret_u(c3));
        set_vcall(e, a4_vt, 0x428, |_, _| ret_u(0));
        set_vcall(e, flagged_vt, 0x34, |_, _| ret_u(1));
        set_vcall(e, unflagged_vt, 0x34, |_, _| ret_u(0));

        let p1 = e.mem.alloc(12);
        let p2 = e.mem.alloc(12);
        let p3 = e.mem.alloc(12);
        put_vec3(e, p1, [0.0, 100.0, 0.0]);
        put_vec3(e, p2, [0.0, 50.0, 0.0]);
        put_vec3(e, p3, [100.0, 0.0, 0.0]);

        e.register_double(0x0043_6aa0, move |_, a| {
            if a[0] == target {
                ret_u(target_pos)
            } else if a[0] == a1 {
                ret_u(p1)
            } else if a[0] == a2 {
                ret_u(p2)
            } else {
                ret_u(p3)
            }
        });
        e.register_double(0x004f_d3e0, move |_, a| {
            if mode != 6 && a[0] == c1 {
                ret_u(flagged_obj)
            } else if a[0] == c2 {
                ret_u(unflagged_obj)
            } else {
                ret_u(0)
            }
        });
        e.register_double(COMBAT_PLAN_CONTAINS_ACTION, move |_, a| {
            if mode == 2 {
                ret_u(0)
            } else if a[0] == c3 {
                ret_u(u32::from(a[1] == 8))
            } else {
                ret_u(u32::from(a[1] == 7))
            }
        });
        // Pick an angle whose product with `57.2957763671875` distinguishes 24-bit vs 53-bit.
        e.register_double(GET_Z_ANGLE_FROM_VECTOR, move |_, _| {
            ret_f(if mode == 4 { 0.209_439_52f32 } else { 0.0f32 })
        });

        let slots = e.mem.alloc(16);
        e.mem.set_u32(slots, a1);
        e.mem.set_u32(slots + 4, a2);
        e.mem.set_u32(slots + 8, a3);
        e.mem.set_u32(slots + 12, a4);
        let array = e.mem.alloc(0x10);
        e.register_double(0x0085_3130, move |e, a| {
            e.mem.set_u32(a[2], array);
            ret_u(1)
        });
        e.register(0x0044_ddc0, |_, _| ret_u(4));
        e.register(0x0042_f5a0, |_, a| ret_u(a[0].min(a[1])));
        e.register_double(0x006a_7ad0, move |_, a| ret_u(slots + 4 * a[1]));
        e.register(0x0040_1050, |_, _| Ret::default());
        e.register(0x0040_3d30, |e, a| {
            let byte = a[1].to_le_bytes()[0];
            e.mem.write(a[0], &vec![byte; a[2] as usize]);
            ret_u(a[0])
        });

        if mode == 5 {
            // Only 2 sectors with spread 2 -> third attacker gets `-1` (no free sector).
            e.set_global(SECTOR_COUNT, 2i32);
        }
        let query_actor = if mode == 3 { actor_other } else { a2 };
        args![target, query_actor].to_vec()
    })
    .run();
    report.assert_same();
}

#[test]
fn set_combat_sector_angle() {
    let report = Diff::new(entry!(
        0x009a_9f00,
        sectors::set_combat_sector_angle(Ptr, f32)
    ))
    .family(&AI)
    .inputs(&[Input::Word])
    .max_cases(4)
    .setup(|e, case| {
        let this = e.mem.alloc(0x100);
        let value_bits = match case.word(0) % 3 {
            0 => 12.5f32.to_bits(),
            1 => 0x7f80_0001, // signalling NaN
            _ => (-45.0f32).to_bits(),
        };
        args![this, f32::from_bits(value_bits)].to_vec()
    })
    .run();
    report.assert_same();
}

// ---- 009a9f20 ----------------------------------------------------------------------------------

#[test]
fn add_los_debug_geomtry() {
    let report = Diff::new(entry!(
        0x009a_9f20,
        sectors::combat_utilities_add_los_debug_geomtry(Ptr, Ptr, u32, f32, Ptr, Ptr)
    ))
    .family(&AI)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[Input::Word])
    .max_cases(6)
    .setup(|e, case| {
        map_sector_pages(e);
        install_setting_reader(e);
        install_point_math(e);
        set_setting_f32(e, SETTING_DEBUG_COMBAT_PROJECTILE_LOS_TIME, 2.0);
        e.set_global(TES_OBJECT, 0x77u32);

        e.register(0x0041_4430, |e, a| {
            for i in 0..4 {
                e.mem.set_u32(a[0] + 4 * i, a[1 + i as usize]);
            }
            ret_u(a[0])
        });
        let lines = std::cell::Cell::new(0u32);
        e.register_double(MAKE_LINE, move |_, _| {
            let id = lines.get() + 1;
            lines.set(id);
            ret_u(0x100 + id)
        });
        e.register(MAKE_TRI_POINT, |_, _| ret_u(0x200));
        e.register(0x00a5_a040, |_, _| Ret::default());
        e.register(0x0044_0460, |_, _| Ret::default());
        e.register(TES_ADD_TEMP_DEBUG_OBJECT, |_, _| Ret::default());

        let from = e.mem.alloc(12);
        let to = e.mem.alloc(12);
        put_vec3(e, from, [1.0, 2.0, 3.0]);
        put_vec3(e, to, [101.0, 202.0, 3.0]);

        let custom_color = e.mem.alloc(16);
        let custom_hit_color = e.mem.alloc(16);
        for i in 0..4 {
            e.mem.set_f32(custom_color + 4 * i, 0.25 * (i as f32 + 1.0));
            e.mem
                .set_f32(custom_hit_color + 4 * i, 0.1 * (i as f32 + 1.0));
        }

        let mode = case.word(0) % 4;
        let hit = u32::from(mode != 0);
        let fraction = if mode == 3 { 1.0f32 / 3.0f32 } else { 0.25f32 };
        let color = if mode == 2 { custom_color } else { 0 };
        let hit_color = if mode == 2 { custom_hit_color } else { 0 };
        args![from, to, hit, fraction, color, hit_color].to_vec()
    })
    .run();
    report.assert_same();
}
