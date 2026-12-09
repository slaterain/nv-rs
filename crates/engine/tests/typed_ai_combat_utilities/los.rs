//! Differential tests for `combat_utilities::los` (`009a6e90`..`009a7f80`).

use engine_core::entry;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_core::x87::{control_word, set_control_word, X87Ext};
use engine_typed::ai::combat_utilities::{los, PointArg};
use engine_typed::ai::AI;

/// Control words covering 24-bit main-thread modes and 53-bit AI-thread mode.
const ROUNDING_BY_THREAD: [u16; 5] = [0x007f, 0x047f, 0x087f, 0x0c7f, 0x027f];

/// Non-AI native `typed_call!` targets reached by `los`; run by address in these tests.
const EXTERNAL_NATIVES: &[u32] = &[
    0x0040_3e20,
    0x0040_4010,
    0x0040_8d60,
    0x0040_ebd0,
    0x0041_4430,
    0x0041_81e0,
    0x0043_6aa0,
    0x0043_9e90,
    0x0043_9ef0,
    0x0043_d4d0,
    0x0044_0460,
    0x0045_7990,
    0x0045_79e0,
    0x0045_bb20,
    0x0048_3710,
    0x0056_7400,
    0x0056_f930,
    0x0058_9850,
    0x0069_ef80,
    0x008c_71b0,
    0x008d_6f30,
    0x00a5_a040,
];

/// Callee addresses used in `e.register(...)` stubs.
const COLOR_NEW: u32 = 0x0041_4430;
const SET_TRANSLATE: u32 = 0x0044_0460;
const TES_ADD_TEMP_DEBUG_OBJECT: u32 = 0x0045_8e20;
const FILTER_SET_LAYER: u32 = 0x004a_39f0;
const FILTER_HIGH_HALF: u32 = 0x004a_3a20;
const RAY_COLLECTOR_CONSTRUCT: u32 = 0x004a_3a70;
const RAY_COLLECTOR_DESTRUCT: u32 = 0x004a_3bc0;
const PICK_DATA_CONSTRUCT: u32 = 0x004a_3c20;
const PICK_DATA_SET_START: u32 = 0x004a_3da0;
const PICK_DATA_SET_END: u32 = 0x004a_3eb0;
const PICK_DATA_SET_FILTER: u32 = 0x004a_3f70;
const PICK_DATA_SET_COLLECTOR: u32 = 0x004a_3fb0;
const GET_UNCLAMPED_Z_ANGLE_FROM_VECTOR: u32 = 0x004b_1550;
const MAKE_TRI_POINT: u32 = 0x004b_29b0;
const MAKE_LINE: u32 = 0x004b_3890;
const ASIN: u32 = 0x004b_54c0;
const COS_4E4470: u32 = 0x004e_4470;
const SIN_4E44B0: u32 = 0x004e_44b0;
const FLAG_TEST_4FD420: u32 = 0x004f_d420;
const CELL_PICK: u32 = 0x0055_3ee0;
const REFERENCE_FOR_3D: u32 = 0x0056_f930;
const TAN_57DD70: u32 = 0x0057_dd70;
const FILTER_SET_HIGH_HALF: u32 = 0x0059_ce80;
const PICK_DATA_SET_RAY_COLLECTOR: u32 = 0x0059_ceb0;
const LOS_COLLECTOR_DESTRUCT: u32 = 0x0059_cee0;
const COS_5B9E80: u32 = 0x005b_9e80;
const COLLECTOR_BASE_CONSTRUCT: u32 = 0x0062_a220;
const COLLECTOR_INIT: u32 = 0x0062_a3b0;
const PROJECTILE_SPEED: u32 = 0x0069_ef80;
const PROJECTILE_FILTER_COPY: u32 = 0x0070_c440;
const ATAN_755660: u32 = 0x0075_5660;
const PROJECTILE_GRAVITY: u32 = 0x0096_6980;
const PROJECTILE_VALUE_9669C0: u32 = 0x0096_69c0;
const PROJECTILE_PICK: u32 = 0x009c_0d80;
const UPDATE_PROPERTIES: u32 = 0x00a5_a040;

/// Global constants and settings in static memory.
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
const TES_OBJECT: u32 = 0x011d_ea10;
const DEBUG_REFERENCE: u32 = 0x011d_ea24;
const GRAVITY_FACTOR: u32 = 0x011f_1c00;
const MIN_PROJECTION_DISTANCE: u32 = 0x011a_5594;
const ZERO_POINT: u32 = 0x011f_426c;
const FLOAT_5: u32 = 0x0101_712c;

const DOUBLE_ZERO: u32 = 0x0101_2060;
const DOUBLE_ONE: u32 = 0x0101_2070;
const DOUBLE_TWO: u32 = 0x0101_1590;
const DOUBLE_MINUS_ONE: u32 = 0x0101_a6b0;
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
const FLOAT_FLT_MAX: u32 = 0x0101_6970;
const FLOAT_PI: u32 = 0x0108_e374;

const SETTING_GRENADE_THROW_HIT_FRACTION_THRESHOLD: u32 = 0x011c_f95c;
const SETTING_GRENADE_HIGH_ARC_SPEED_PERCENTAGE: u32 = 0x011c_fb78;
const SETTING_BALLISTIC_PROJECTILE_PATH_PICK_SEGMENTS: u32 = 0x011c_fd7c;
const SETTING_AIMING_NUM_ITERATIONS: u32 = 0x011c_fc08;
const SETTING_DEBUG_COMBAT_PROJECTILE_LOS: u32 = 0x011f_1c4c;
const SETTING_DEBUG_COMBAT_PROJECTILE_LOS_TIME: u32 = 0x011f_1c24;

/// Page holding call logs and test state slots.
const LOG: u32 = 0x0300_0000;
const GRAVITY_SLOT: u32 = 0x0300_3f00;
const DEFAULT_SPEED_SLOT: u32 = 0x0300_3f04;
const LOBBED_SLOT: u32 = 0x0300_3f08;
const PICK_COUNT_SLOT: u32 = 0x0300_3f0c;
const HIT_MODE_SLOT: u32 = 0x0300_3f10;
const HIT_NODE_SLOT: u32 = 0x0300_3f14;
const HIT_REF_SLOT: u32 = 0x0300_3f18;
const HIT_FRACTION_SLOT: u32 = 0x0300_3f1c;
const TARGET_FILTER_FLAG_SLOT: u32 = 0x0300_3f20;
const CELL_HIT_SLOT: u32 = 0x0300_3f24;

/// Fake vtable callback addresses for test references.
const VT_IS_ACTOR: u32 = 0xf020_0000;
const VT_FILTER_FLAG: u32 = 0xf020_0004;
const VT_BOUND_MIN: u32 = 0xf020_0008;
const VT_BOUND_MAX: u32 = 0xf020_000c;
const VT_POSITION: u32 = 0xf020_0010;
const VT_CHAR_CTRL: u32 = 0xf020_0014;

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

fn ret_f64(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

fn round_trig_f32(value: f64) -> f64 {
    f64::from(f32::from_bits(X87Ext::load64(value).store32()))
}

fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG);
    if n >= 0x7c0 {
        return;
    }
    e.mem.set_u32(LOG + 4 + 8 * n, tag);
    e.mem.set_u32(LOG + 8 + 8 * n, word);
    e.mem.set_u32(LOG, n + 1);
}

fn put_vec3(e: &mut Engine, at: u32, v: [f32; 3]) {
    for (i, val) in (0u32..).zip(v) {
        e.mem.set_f32(at + 4 * i, val);
    }
}

trait LosDiffExt {
    fn los_families(self) -> Diff;
}

impl LosDiffExt for Diff {
    fn los_families(self) -> Diff {
        self.family(&AI)
            .family(&leaf::LEAVES)
            .goes_by_address(EXTERNAL_NATIVES)
    }
}

fn map_globals_and_math(e: &mut Engine) {
    e.map(LOG, 0x4000);
    for page in [
        0x0101_1000u32,
        0x0101_2000,
        0x0101_6000,
        0x0101_7000,
        0x0101_a000,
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
    e.set_global(DOUBLE_MINUS_ONE, -1.0f64);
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
    e.set_global(FLOAT_FLT_MAX, f32::MAX);
    e.set_global(FLOAT_5, 5.0f32);
    e.set_global(FLOAT_PI, pi);
    e.set_global(MIN_PROJECTION_DISTANCE, 1024.0f32);
    e.set_global(GRAVITY_FACTOR, 1.0f32);
    put_vec3(e, ZERO_POINT, [0.0, 0.0, 0.0]);
    e.mem.set_u32(PLAYER_CHARACTER, 0);
    e.mem.set_u32(TES_OBJECT, 0x1000_0000);
    e.mem.set_u32(DEBUG_REFERENCE, 0);
    e.mem
        .set_f32(SETTING_DEBUG_COMBAT_PROJECTILE_LOS_TIME + 4, 1.0f32);

    // Transcendental math helpers that otherwise touch CRT data tables in `.rdata`.
    e.register(
        GET_UNCLAMPED_Z_ANGLE_FROM_VECTOR,
        super::unclamped_z_angle_from_vector_stand_in,
    );
    e.register(ASIN, |_, a| {
        ret_f(f64::from(f32::from_bits(a[0])).asin() as f32)
    });
    e.register(COS_4E4470, |_, a| {
        ret_f64(round_trig_f32(f64::from(f32::from_bits(a[0])).cos()))
    });
    e.register(SIN_4E44B0, |_, a| {
        ret_f64(round_trig_f32(f64::from(f32::from_bits(a[0])).sin()))
    });
    e.register(TAN_57DD70, |_, a| {
        ret_f64(round_trig_f32(f64::from(f32::from_bits(a[0])).tan()))
    });
    e.register(COS_5B9E80, |_, a| {
        ret_f64(round_trig_f32(f64::from(f32::from_bits(a[0])).cos()))
    });
    e.register(ATAN_755660, |_, a| {
        ret_f(f64::from(f32::from_bits(a[0])).atan() as f32)
    });
}

fn install_filter_and_pick_stubs(e: &mut Engine) {
    map_globals_and_math(e);
    e.register(PROJECTILE_FILTER_COPY, |e, a| {
        e.mem.set_u32(a[1], e.mem.u32(a[0]));
        ret(a[1])
    });
    e.register(FILTER_SET_LAYER, |e, a| {
        e.mem
            .set_u32(a[0], (e.mem.u32(a[0]) & !0x7f) | (a[1] & 0x7f));
        Ret::default()
    });
    e.register(FILTER_HIGH_HALF, |e, a| ret(e.mem.u32(a[0]) >> 16));
    e.register(FILTER_SET_HIGH_HALF, |e, a| {
        e.mem
            .set_u32(a[0], (e.mem.u32(a[0]) & 0xffff) | (a[1] << 16));
        Ret::default()
    });
    e.register(RAY_COLLECTOR_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], 0xaaaa_0001);
        Ret::default()
    });
    e.register(RAY_COLLECTOR_DESTRUCT, |e, a| {
        log(e, RAY_COLLECTOR_DESTRUCT, a[0]);
        Ret::default()
    });
    e.register(PICK_DATA_CONSTRUCT, |e, a| {
        for off in (0..0xb0).step_by(4) {
            e.mem.set_u32(a[0] + off, 0);
        }
        Ret::default()
    });
    e.register(PICK_DATA_SET_START, |e, a| {
        for i in 0..3 {
            e.mem.set_u32(a[0] + 4 + 4 * i, e.mem.u32(a[1] + 4 * i));
        }
        Ret::default()
    });
    e.register(PICK_DATA_SET_END, |e, a| {
        for i in 0..3 {
            e.mem.set_u32(a[0] + 0x10 + 4 * i, e.mem.u32(a[1] + 4 * i));
        }
        Ret::default()
    });
    e.register(PICK_DATA_SET_FILTER, |e, a| {
        e.mem.set_u32(a[0] + 0x20, a[1]);
        Ret::default()
    });
    e.register(PICK_DATA_SET_COLLECTOR, |e, a| {
        e.mem.set_u32(a[0] + 0x24, a[1]);
        Ret::default()
    });
    e.register(PICK_DATA_SET_RAY_COLLECTOR, |e, a| {
        e.mem.set_u32(a[0] + 0x24, a[1]);
        Ret::default()
    });
    e.register(LOS_COLLECTOR_DESTRUCT, |e, a| {
        log(e, LOS_COLLECTOR_DESTRUCT, a[0]);
        Ret::default()
    });
    e.register(COLLECTOR_BASE_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], 0xbbbb_0001);
        ret(a[0])
    });
    e.register(COLLECTOR_INIT, |e, a| {
        e.mem.set_u32(a[0] + 0x60, a[1]);
        e.mem.set_u32(a[0] + 0x64, e.mem.u32(a[2]));
        Ret::default()
    });
}

fn install_projectile_stubs(e: &mut Engine, gravity: f32, default_speed: f32, lobbed: bool) {
    e.mem.set_f32(GRAVITY_SLOT, gravity);
    e.mem.set_f32(DEFAULT_SPEED_SLOT, default_speed);
    e.mem.set_u32(LOBBED_SLOT, u32::from(lobbed));
    e.register(PROJECTILE_GRAVITY, |e, _| ret_f(e.mem.f32(GRAVITY_SLOT)));
    e.register(PROJECTILE_VALUE_9669C0, |e, _| {
        ret_f(e.mem.f32(DEFAULT_SPEED_SLOT))
    });
    e.register(PROJECTILE_SPEED, |e, _| {
        ret_f64(f64::from(e.mem.f32(DEFAULT_SPEED_SLOT)))
    });
    e.register(FLAG_TEST_4FD420, |e, a| {
        ret(u32::from(e.mem.u32(LOBBED_SLOT) != 0 && a[1] == 1))
    });
}

fn attach_controller(e: &mut Engine, actor: u32, filter_word: u32) {
    let process = e.mem.alloc(0x20);
    let p_vt = e.mem.alloc(0x2a0);
    let ctrl = e.mem.alloc(4);
    e.mem.set_u32(ctrl, filter_word);
    e.mem.set_u32(process, p_vt);
    e.mem.set_u32(process + 0x10, ctrl);
    e.mem.set_u32(p_vt + 0x28c, VT_CHAR_CTRL);
    e.mem.set_u32(actor + 0x68, process);
    e.register(VT_CHAR_CTRL, |e, a| ret(e.mem.u32(a[0] + 0x10)));
}

fn make_flat_ref(e: &mut Engine, pos: [f32; 3], z_min: f32, z_max: f32) -> u32 {
    let r = e.mem.alloc(0x100);
    let vt = e.mem.alloc(0x240);
    let min_pt = e.mem.alloc(12);
    let max_pt = e.mem.alloc(12);
    put_vec3(e, r + 0x30, pos);
    put_vec3(e, min_pt, [0.0, 0.0, z_min]);
    put_vec3(e, max_pt, [0.0, 0.0, z_max]);
    e.mem.set_u32(r, vt);
    e.mem.set_u32(r + 0x60, min_pt);
    e.mem.set_u32(r + 0x64, max_pt);
    e.mem.set_u32(vt + 0xfc, VT_FILTER_FLAG);
    e.mem.set_u32(vt + 0x100, VT_IS_ACTOR);
    e.mem.set_u32(vt + 0x1d8, VT_BOUND_MIN);
    e.mem.set_u32(vt + 0x1dc, VT_BOUND_MAX);
    e.mem.set_u32(vt + 0x1f4, VT_POSITION);
    e.register(VT_IS_ACTOR, |_, _| ret(0));
    e.register(VT_FILTER_FLAG, |e, _| {
        ret(e.mem.u32(TARGET_FILTER_FLAG_SLOT))
    });
    e.register(VT_BOUND_MIN, |e, a| {
        let src = e.mem.u32(a[0] + 0x60);
        for i in 0..3 {
            e.mem.set_u32(a[1] + 4 * i, e.mem.u32(src + 4 * i));
        }
        ret(a[1])
    });
    e.register(VT_BOUND_MAX, |e, a| {
        let src = e.mem.u32(a[0] + 0x64);
        for i in 0..3 {
            e.mem.set_u32(a[1] + 4 * i, e.mem.u32(src + 4 * i));
        }
        ret(a[1])
    });
    e.register(VT_POSITION, |_, a| ret(a[0] + 0x30));
    r
}

#[test]
fn is_projectile_lobbed_checks_flag_one() {
    Diff::new(entry!(0x009a_7f80, los::is_projectile_lobbed(Ptr) -> bool))
        .los_families()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            map_globals_and_math(e);
            let obj = e.mem.alloc(0x80);
            e.mem.set_u32(LOBBED_SLOT, c.word(0));
            e.register(FLAG_TEST_4FD420, |e, a| {
                ret(u32::from(e.mem.u32(LOBBED_SLOT) != 0 && a[1] == 1))
            });
            vec![obj]
        })
        .run()
        .assert_same();
}

#[test]
fn float_at_6c_reads_and_quiets() {
    Diff::new(entry!(0x009a_7c40, los::float_at_6c(Ptr) -> f32))
        .los_families()
        .inputs(&[Input::Of(
            const {
                &[
                    0.0f32.to_bits(),
                    (-0.0f32).to_bits(),
                    12.345_678f32.to_bits(),
                    0x7f80_0001,
                    0x7fc0_1234,
                ]
            },
        )])
        .setup(|e, c| {
            let obj = e.mem.alloc(0x80);
            e.mem.set_u32(obj + 0x6c, c.word(0));
            vec![obj]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_los_collector_initializes_vtable_and_fields() {
    Diff::new(entry!(
        0x009a_7bc0,
        los::construct_los_collector(Ptr, u32, Ptr) -> Ptr
    ))
    .los_families()
    .inputs(&[Input::Of(&[0x25, 0x06]), Input::Of(&[0x1234_5678, 0])])
    .setup(|e, c| {
        install_filter_and_pick_stubs(e);
        let collector = e.mem.alloc(0x90);
        let filter = e.mem.alloc(4);
        e.mem.set_u32(filter, c.word(1));
        vec![collector, c.word(0), filter]
    })
    .run()
    .assert_same();
}

#[test]
fn compute_ballistic_angle_low_high_and_fallback_with_rounding() {
    Diff::new(entry!(
        0x009a_7c60,
        los::compute_ballistic_angle(f32, f32, f32, f32, bool) -> f32
    ))
    .los_families()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(const { &[100.3f32.to_bits(), 1000.0f32.to_bits(), 55.55f32.to_bits()] }),
        Input::Of(const { &[0.0f32.to_bits(), 5.7f32.to_bits(), (-12.3f32).to_bits()] }),
        Input::Of(const { &[100.1f32.to_bits(), 10.0f32.to_bits(), 77.77f32.to_bits()] }),
        Input::Of(const { &[9.81f32.to_bits(), 32.17f32.to_bits()] }),
        Input::Flag,
    ])
    .setup(|e, c| {
        map_globals_and_math(e);
        vec![c.word(0), c.word(1), c.word(2), c.word(3), c.word(4)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009a_7c60,
        los::compute_ballistic_angle(f32, f32, f32, f32, bool) -> f32
    ))
    .los_families()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1]), // 0: discriminant == 0; 1: NaN discriminant
        Input::Flag,
    ])
    .setup(|e, c| {
        map_globals_and_math(e);
        if c.word(0) == 0 {
            vec![
                1.0f32.to_bits(),
                0.0f32.to_bits(),
                1.0f32.to_bits(),
                1.0f32.to_bits(),
                c.word(1),
            ]
        } else {
            vec![
                100.0f32.to_bits(),
                f32::NAN.to_bits(),
                100.0f32.to_bits(),
                9.81f32.to_bits(),
                c.word(1),
            ]
        }
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009a_7c60,
        los::compute_ballistic_angle(f32, f32, f32, f32, bool) -> f32
    ))
    .los_families()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::F32Swept(100.3f32.to_bits()),
        Input::F32Swept(5.7f32.to_bits()),
        Input::F32Swept(100.1f32.to_bits()),
        Input::F32Swept(9.81f32.to_bits()),
        Input::Flag,
    ])
    .setup(|e, c| {
        map_globals_and_math(e);
        vec![
            c.f32(0).to_bits(),
            c.f32(1).to_bits(),
            c.f32(2).to_bits(),
            c.f32(3).to_bits(),
            c.word(4),
        ]
    })
    .float_sweep(64)
    .run()
    .assert_same();
}

#[test]
fn compute_flight_time_with_rounding() {
    Diff::new(entry!(
        0x009a_7dd0,
        los::compute_flight_time(f32, f32, f32) -> f32
    ))
    .los_families()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(const { &[123.456_7f32.to_bits(), 0.0f32.to_bits(), 999.9f32.to_bits()] }),
        Input::Of(
            const {
                &[
                    0.0f32.to_bits(),
                    std::f32::consts::FRAC_PI_4.to_bits(),
                    0.333_333_3f32.to_bits(),
                ]
            },
        ),
        Input::Of(const { &[33.333_33f32.to_bits(), 500.0f32.to_bits(), 0.1f32.to_bits()] }),
    ])
    .setup(|e, c| {
        map_globals_and_math(e);
        vec![c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009a_7dd0,
        los::compute_flight_time(f32, f32, f32) -> f32
    ))
    .los_families()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::F32Swept(123.456_7f32.to_bits()),
        Input::F32Swept(0.333_333_3f32.to_bits()),
        Input::F32Swept(33.333_33f32.to_bits()),
    ])
    .setup(|e, c| {
        map_globals_and_math(e);
        vec![c.f32(0).to_bits(), c.f32(1).to_bits(), c.f32(2).to_bits()]
    })
    .float_sweep(64)
    .run()
    .assert_same();
}

#[test]
fn compute_flight_time_subnormal_round_up_is_bit_exact() {
    let mut e = Engine::new();
    map_globals_and_math(&mut e);
    let saved_cw = control_word();
    set_control_word(0x087f);
    let result = los::compute_flight_time(&mut e, f32::from_bits(0x0000_0001), 0.0, 2.0);
    set_control_word(saved_cw);
    assert_eq!(result.to_bits(), 0x0000_0001);

    e.register(COS_5B9E80, |_, _| {
        ret_f64(f64::from(f32::from_bits(0x3f00_0002)))
    });
    set_control_word(0x0a7f);
    let extended = los::compute_flight_time(
        &mut e,
        f32::from_bits(0x3f00_0003),
        0.0,
        f32::from_bits(0x3f80_0002),
    );
    set_control_word(saved_cw);
    assert_eq!(extended.to_bits(), 0x3f7f_ffff);
}

#[test]
fn compute_projectile_angle_for_offset_branches() {
    Diff::new(entry!(
        0x009a_7d50,
        los::compute_projectile_angle_for_offset(Ptr, PointArg, f32, bool) -> f32
    ))
    .los_families()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Flag,
        Input::Of(const { &[0.0f32.to_bits(), 100.3f32.to_bits(), 55.55f32.to_bits()] }),
        Input::Flag,
    ])
    .setup(|e, c| {
        map_globals_and_math(e);
        let proj = e.mem.alloc(0x80);
        let base = e.mem.alloc(0x80);
        e.mem.set_u32(proj + 0x20, base);
        e.set_global(GRAVITY_FACTOR, 1.0f32);
        let grav = if c.word(0) == 0 { 9.81f32 } else { 32.17f32 };
        install_projectile_stubs(e, grav, 100.1f32, false);
        let offset = PointArg::from_floats(60.3f32, 80.7f32, 5.7f32);
        let mut words = vec![proj];
        words.extend_from_slice(&offset.0);
        words.push(c.word(1));
        words.push(c.word(2));
        words
    })
    .run()
    .assert_same();
}

#[test]
fn compute_projectile_time_branches_with_rounding() {
    Diff::new(entry!(
        0x009a_7e00,
        los::compute_projectile_time(Ptr, PointArg, PointArg, bool, f32) -> f32
    ))
    .los_families()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(const { &[0.0f32.to_bits(), 9.81f32.to_bits()] }),
        Input::Flag,
        Input::Of(const { &[0.0f32.to_bits(), 50.3f32.to_bits(), 123.45f32.to_bits()] }),
    ])
    .setup(|e, c| {
        map_globals_and_math(e);
        let proj = e.mem.alloc(0x80);
        e.set_global(GRAVITY_FACTOR, 1.25f32);
        e.mem
            .set_f32(SETTING_GRENADE_HIGH_ARC_SPEED_PERCENTAGE + 4, 0.75f32);
        let grav = f32::from_bits(c.word(0));
        install_projectile_stubs(e, grav, 210.5f32, false);
        let from = PointArg::from_floats(10.5f32, 120.3f32, 15.7f32);
        let to = PointArg::from_floats(-5.2f32, 19.8f32, 2.1f32);
        let mut words = vec![proj];
        words.extend_from_slice(&from.0);
        words.extend_from_slice(&to.0);
        words.push(c.word(1));
        words.push(c.word(2));
        words
    })
    .run()
    .assert_same();
}

#[test]
fn compute_projectile_max_range_branches_with_rounding() {
    Diff::new(entry!(
        0x009a_7f00,
        los::compute_projectile_max_range(Ptr, f32) -> f32
    ))
    .los_families()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Flag,
        Input::Of(const { &[0.0f32.to_bits(), (-1.0f32).to_bits(), 9.81f32.to_bits()] }),
        Input::Of(
            const {
                &[
                    0.0f32.to_bits(),
                    33.333_33f32.to_bits(),
                    123.456_7f32.to_bits(),
                ]
            },
        ),
    ])
    .setup(|e, c| {
        map_globals_and_math(e);
        let proj = e.mem.alloc(0x80);
        e.mem.set_f32(proj + 0x6c, 900.5f32);
        e.set_global(GRAVITY_FACTOR, 1.333_333f32);
        let lobbed = c.word(0) != 0;
        let grav = f32::from_bits(c.word(1));
        install_projectile_stubs(e, grav, 100.1f32, lobbed);
        vec![proj, c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn calculate_los_branches_and_target_hit() {
    Diff::new(entry!(
        0x009a_7940,
        los::calculate_los(Ptr, Ptr, Ptr, Ptr, u32, u32) -> bool
    ))
    .los_families()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[u32::MAX, 0x06]),
    ])
    .setup(|e, c| {
        install_filter_and_pick_stubs(e);
        let attacker = make_flat_ref(e, [0.0, 0.0, 0.0], 0.0, 20.0);
        let target = make_flat_ref(e, [100.0, 200.0, 0.0], 0.0, 30.0);
        let other = e.mem.alloc(0x100);
        let cell = e.mem.alloc(0x20);
        e.mem.set_u32(attacker + 0x40, cell);
        attach_controller(e, attacker, 0x0003_0000);
        attach_controller(e, target, 0x0009_0000);
        e.mem
            .set_u32(TARGET_FILTER_FLAG_SLOT, u32::from(c.word(0) == 2));

        let hit_mode = c.word(1);
        let hit_node = e.mem.alloc(0x20);
        e.mem.set_u32(HIT_NODE_SLOT, hit_node);
        e.mem
            .set_u32(CELL_HIT_SLOT, if hit_mode == 0 { 0 } else { hit_node });
        e.mem
            .set_u32(HIT_REF_SLOT, if hit_mode == 1 { target } else { other });
        e.register(CELL_PICK, |e, _| ret(e.mem.u32(CELL_HIT_SLOT)));
        e.register(REFERENCE_FOR_3D, |e, _| ret(e.mem.u32(HIT_REF_SLOT)));

        let from = e.mem.alloc(12);
        let to = e.mem.alloc(12);
        put_vec3(e, from, [1.0, 2.0, 3.0]);
        put_vec3(e, to, [100.0, 200.0, 30.0]);
        let target_arg = if c.word(0) == 0 { 0 } else { target };
        vec![attacker, target_arg, from, to, 0, c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn calculate_projectile_los_straight_and_arc_segments() {
    Diff::new(entry!(
        0x009a_6e90,
        los::calculate_projectile_los(Ptr, Ptr, f32, PointArg, PointArg, Ptr, Ptr, Ptr) -> bool
    ))
    .los_families()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&[0, 1, 2]),
        Input::Of(const { &[0.0f32.to_bits(), 120.3f32.to_bits()] }),
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 1, 2, 4, 7]),
    ])
    .setup(|e, c| {
        install_filter_and_pick_stubs(e);
        let attacker = make_flat_ref(e, [0.0, 0.0, 0.0], 0.0, 20.0);
        let player = make_flat_ref(e, [0.0, 0.0, 0.0], 0.0, 20.0);
        attach_controller(e, attacker, 0x0007_0000);
        let proj = e.mem.alloc(0x80);
        let cell = e.mem.alloc(0x20);
        let hit_node = e.mem.alloc(0x20);
        let hit_ref = e.mem.alloc(0x40);
        e.mem.set_u32(attacker + 0x40, cell);
        e.set_global(PLAYER_CHARACTER, player);
        e.set_global(GRAVITY_FACTOR, 1.5f32);
        let segments = match c.word(0) {
            4 => 0u32,
            5 => 1u32,
            _ => 3u32,
        };
        e.mem.set_u32(
            SETTING_BALLISTIC_PROJECTILE_PATH_PICK_SEGMENTS + 4,
            segments,
        );

        let debug_mode = c.word(3);
        e.mem.set_u8(
            SETTING_DEBUG_COMBAT_PROJECTILE_LOS + 4,
            u8::from(debug_mode > 0),
        );
        let debug_ref = match debug_mode {
            1 => 0,
            2 => attacker,
            3 => player,
            4 => player + 0x40,
            _ => 0,
        };
        e.set_global(DEBUG_REFERENCE, debug_ref);
        e.register(COLOR_NEW, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            e.mem.set_u32(a[0] + 4, a[2]);
            e.mem.set_u32(a[0] + 8, a[3]);
            e.mem.set_u32(a[0] + 0xc, a[4]);
            ret(a[0])
        });
        e.register(MAKE_LINE, |e, a| {
            log(e, MAKE_LINE, a[0]);
            ret(0xdead_1000)
        });
        e.register(MAKE_TRI_POINT, |e, a| {
            log(e, MAKE_TRI_POINT, a[0]);
            ret(0xdead_2000)
        });
        e.register(TES_ADD_TEMP_DEBUG_OBJECT, |e, a| {
            log(e, TES_ADD_TEMP_DEBUG_OBJECT, a[1]);
            Ret::default()
        });
        e.register(UPDATE_PROPERTIES, |_, _| Ret::default());
        e.register(SET_TRANSLATE, |e, a| {
            log(e, SET_TRANSLATE, a[0]);
            Ret::default()
        });

        let grav = match c.word(0) {
            0 | 1 => 0.0f32,
            3 => f32::NAN,
            _ => 9.81f32,
        };
        install_projectile_stubs(e, grav, 250.3f32, false);

        e.mem.set_u32(PICK_COUNT_SLOT, 0);
        e.mem.set_u32(HIT_MODE_SLOT, c.word(1));
        e.mem.set_u32(HIT_NODE_SLOT, hit_node);
        e.mem.set_u32(HIT_REF_SLOT, hit_ref);
        e.mem.set_f32(HIT_FRACTION_SLOT, 0.375f32);
        e.register(CELL_PICK, |_, _| ret(0));
        e.register(PROJECTILE_PICK, |e, a| {
            let count = e.mem.u32(PICK_COUNT_SLOT) + 1;
            e.mem.set_u32(PICK_COUNT_SLOT, count);
            let hit_at = e.mem.u32(HIT_MODE_SLOT);
            if hit_at != 0 && count == hit_at {
                e.mem.set_u32(a[3], e.mem.u32(HIT_FRACTION_SLOT));
                ret(e.mem.u32(HIT_NODE_SLOT))
            } else {
                ret(0)
            }
        });
        e.register(REFERENCE_FOR_3D, |e, _| ret(e.mem.u32(HIT_REF_SLOT)));

        let proj_arg = if c.word(0) == 0 { 0 } else { proj };
        let from = PointArg::from_floats(10.25f32, 20.5f32, 30.75f32);
        let to = PointArg::from_floats(110.75f32, 170.25f32, 45.5f32);
        let out_mask = c.word(4);
        let hp_out = if out_mask & 1 != 0 {
            e.mem.alloc(12)
        } else {
            0
        };
        let ref_out = if out_mask & 2 != 0 { e.mem.alloc(4) } else { 0 };
        let frac_out = if out_mask & 4 != 0 { e.mem.alloc(4) } else { 0 };

        let mut words = vec![attacker, proj_arg, c.word(2)];
        words.extend_from_slice(&from.0);
        words.extend_from_slice(&to.0);
        words.push(hp_out);
        words.push(ref_out);
        words.push(frac_out);
        words
    })
    .run()
    .assert_same();
}

#[test]
fn check_projectile_arc_null_and_valid_paths() {
    Diff::new(entry!(
        0x009a_7580,
        los::check_projectile_arc(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, f32) -> bool
    ))
    .los_families()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Of(const { &[(-1.0f32).to_bits(), 0.5f32.to_bits()] }),
    ])
    .setup(|e, c| {
        install_filter_and_pick_stubs(e);
        let attacker = make_flat_ref(e, [0.0, 0.0, 10.0], 0.0, 20.0);
        let target = make_flat_ref(e, [100.0, 50.0, 10.0], 0.0, 20.0);
        let cell = e.mem.alloc(0x20);
        e.mem.set_u32(attacker + 0x40, cell);
        let proj = e.mem.alloc(0x80);
        let from_ptr = e.mem.alloc(12);
        put_vec3(e, from_ptr, [1.0, 2.0, 3.0]);
        let high_arc = e.mem.alloc(1);
        e.mem.set_u8(high_arc, 0);
        let out = e.mem.alloc(12);
        e.set_global(GRAVITY_FACTOR, 1.0f32);
        e.mem.set_u32(SETTING_AIMING_NUM_ITERATIONS + 4, 1);
        e.mem
            .set_f32(SETTING_GRENADE_THROW_HIT_FRACTION_THRESHOLD + 4, 0.8f32);
        install_projectile_stubs(e, 0.0f32, 300.0f32, false);
        e.register(CELL_PICK, |_, _| ret(0));
        e.register(PROJECTILE_PICK, |_, _| ret(0));

        let (a_arg, t_arg) = match c.word(0) {
            0 => (0, target),
            1 => (attacker, 0),
            _ => (attacker, target),
        };
        let from_arg = if c.word(1) != 0 { from_ptr } else { 0 };
        vec![a_arg, t_arg, proj, from_arg, high_arc, out, c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn check_projectile_arc_ov2_straight_and_arc_attempts() {
    Diff::new(entry!(
        0x009a_7670,
        los::check_projectile_arc_ov2(
            Ptr, Ptr, Ptr, PointArg, PointArg, PointArg, Ptr, Ptr, f32
        ) -> bool
    ))
    .los_families()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Flag,
        Input::Of(
            const {
                &[
                    (-1.0f32).to_bits(),
                    0.5f32.to_bits(),
                    0.25f32.to_bits(),
                    0.1f32.to_bits(),
                ]
            },
        ),
    ])
    .setup(|e, c| {
        install_filter_and_pick_stubs(e);
        let attacker = make_flat_ref(e, [0.0, 0.0, 0.0], 0.0, 20.0);
        let target = make_flat_ref(e, [100.0, 50.0, 0.0], 0.0, 20.0);
        let other = e.mem.alloc(0x100);
        let proj = e.mem.alloc(0x80);
        let cell = e.mem.alloc(0x20);
        let hit_node = e.mem.alloc(0x20);
        e.mem.set_u32(attacker + 0x40, cell);
        e.set_global(GRAVITY_FACTOR, 1.0f32);
        e.mem.set_u32(SETTING_AIMING_NUM_ITERATIONS + 4, 1);
        e.mem
            .set_f32(SETTING_GRENADE_THROW_HIT_FRACTION_THRESHOLD + 4, 0.5f32);
        e.mem
            .set_f32(SETTING_GRENADE_HIGH_ARC_SPEED_PERCENTAGE + 4, 0.8f32);
        e.mem
            .set_u32(SETTING_BALLISTIC_PROJECTILE_PATH_PICK_SEGMENTS + 4, 2);

        let grav = if c.word(0) == 1 { 0.0f32 } else { 9.81f32 };
        install_projectile_stubs(e, grav, 400.0f32, false);

        e.mem.set_u32(PICK_COUNT_SLOT, 0);
        e.mem.set_u32(HIT_MODE_SLOT, c.word(1));
        e.mem.set_u32(HIT_NODE_SLOT, hit_node);
        let target_hit = c.word(1) == 3;
        e.mem
            .set_u32(HIT_REF_SLOT, if target_hit { target } else { other });
        e.register(CELL_PICK, |_, _| ret(0));
        e.register(PROJECTILE_PICK, |e, a| {
            let count = e.mem.u32(PICK_COUNT_SLOT) + 1;
            e.mem.set_u32(PICK_COUNT_SLOT, count);
            let mode = e.mem.u32(HIT_MODE_SLOT);
            let hit_node = e.mem.u32(HIT_NODE_SLOT);
            match mode {
                1 if count == 1 => {
                    e.mem.set_f32(a[3], 0.25f32);
                    ret(hit_node)
                }
                2 | 3 => {
                    e.mem.set_f32(a[3], 0.25f32);
                    ret(hit_node)
                }
                4 if count <= 2 => {
                    e.mem.set_f32(a[3], 0.25f32);
                    ret(hit_node)
                }
                _ => ret(0),
            }
        });
        e.register(REFERENCE_FOR_3D, |e, _| ret(e.mem.u32(HIT_REF_SLOT)));

        let high_arc = e.mem.alloc(1);
        e.mem.set_u8(high_arc, u8::from(c.word(2) != 0));
        let out = e.mem.alloc(12);
        let from = PointArg::from_floats(0.0, 0.0, 10.0);
        let target_loc = PointArg::from_floats(100.0, 50.0, 12.0);
        let velocity = PointArg::from_floats(5.0, -2.0, 0.0);

        let a_arg = if c.word(0) == 0 { 0 } else { attacker };
        let mut words = vec![a_arg, target, proj];
        words.extend_from_slice(&from.0);
        words.extend_from_slice(&target_loc.0);
        words.extend_from_slice(&velocity.0);
        words.push(high_arc);
        words.push(out);
        words.push(c.word(3));
        words
    })
    .run()
    .assert_same();
}
