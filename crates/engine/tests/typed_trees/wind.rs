//! The trees' per-frame update and its wind.

use super::manager::*;
use super::*;
use engine_core::typed::diff::{MAIN_THREAD, OTHER_THREADS};
use engine_core::units::crt::set_x87_control_word;
use engine_typed::scene::tree_wind;

const ROUNDING_BY_THREAD: [u16; 2] = [MAIN_THREAD, OTHER_THREADS];

const ELAPSED: u32 = 0x011f_6394 + 0xc;
const CLOCK: u32 = 0x011d_5dd4;
const PHASES: u32 = 0x011d_5dd8;
const LAST_WIND_SPEED: u32 = 0x011d_5de8;
const LAST_WIND_SPEED_SET: u32 = 0x011d_5dec;
/// The values of the settings that mix the sway into the leaves' movement, and of its two time scales.
const INFLUENCES: [u32; 4] = [0x011d_5dc8, 0x011d_5d40, 0x011d_5c6c, 0x011d_5c78];
const TIME_SCALES: [u32; 2] = [0x011d_5c60, 0x011d_5ce0];
/// SpeedTree's vector of unique trees.
const TREE_LIST: u32 = 0x011f_8bdc;
const GRASS: u32 = 0x011d_5d50;

const SWAY_FIRST: u32 = 0x0063_c600;
const SWAY_SECOND: u32 = 0x0057_e960;
const SET_WIND_MATRIX: u32 = 0x00bb_2fc0;
const SET_LEAF_MOVEMENT: u32 = 0x00bb_1390;
const SKY_WIND_SPEED: u32 = 0x0045_36e0;
const SKY_FOG: u32 = 0x0045_0570;
const SET_EMITTANCE: u32 = 0x004b_c450;

/// The exe's constants and its table of frequencies.
fn wind_constants(e: &mut Engine) {
    for page in [0x0101_1000, 0x0101_2000, 0x0102_f000, 0x0119_b000] {
        e.map(page, 0x1000);
    }
    for (at, value) in [
        (0x0101_2060, 0.0),
        (0x0101_2070, 1.0),
        (0x0101_1590, 2.0),
        (0x0102_fc70, 20.0),
        (0x0106_6428, f64::from(0.61f32)),
    ] {
        e.mem.set_f64(at, value);
    }
    e.mem.set_f32(0x0101_2054, -1.0);
    let frequencies = [0.15, 0.17, 0.25, 0.15, 0.19, 0.05, 0.15, 0.22];
    for (at, value) in (0x0119_b8cc..).step_by(4).zip(frequencies) {
        e.mem.set_f32(at, value);
    }
}

/// What the wind is updated from.
#[derive(Clone, Copy)]
struct Wind {
    speed: f32,
    last: f32,
    time: f32,
    phase: f32,
    influence: f32,
    sway: f32,
    set: u32,
    /// Whether every callee changes the wind speed.
    moves: bool,
}

/// Rounds differently at 24 and at 53 bits in every step.
const ROUNDING: Wind = Wind {
    speed: 1.1,
    last: 0.7,
    time: 0.1,
    phase: 1.68,
    influence: 0.002,
    sway: 7.7,
    set: 1,
    moves: false,
};

/// The C runtime's per-thread data, for the errno of a NaN's `fabs`.
fn thread_data(e: &mut Engine) {
    let data = dirty(e, 0x40);
    stand_in(e, 0x00ed_1165, 0, move |_, _| data.into_ret());
}

fn wind_callees(e: &mut Engine, speed_at: u32, sway: f32, moves: bool) {
    let moved = move |e: &mut Engine| {
        if moves {
            let speed = e.mem.u32(speed_at);
            e.mem.set_u32(speed_at, speed.wrapping_add(0x1234));
        }
    };
    for (at, factor) in [(SWAY_FIRST, 1.0), (SWAY_SECOND, -0.3)] {
        stand_in(e, at, 1, move |e, _| {
            moved(e);
            let calls = f64::from(calls(e, at, 1));
            (f64::from(sway) * factor / calls).into_ret()
        });
    }
    for (at, words) in [(SET_WIND_MATRIX, 3), (SET_LEAF_MOVEMENT, 4)] {
        stand_in(e, at, words, move |e, _| {
            moved(e);
            Ret::default()
        });
    }
}

fn wind_world(e: &mut Engine, wind: Wind) -> Vec<u32> {
    manager_world(e);
    wind_constants(e);
    thread_data(e);
    let manager = manager(e);
    e.set_global(manager + 0x14, wind.speed);
    e.set_global(ELAPSED, wind.time);
    e.set_global(LAST_WIND_SPEED, wind.last);
    e.set_global(LAST_WIND_SPEED_SET, wind.set);
    for matrix in 0..4u32 {
        let phase = f64::from(wind.phase) * [1.0, -0.7, 2.3, 5.1][matrix as usize];
        e.set_global(PHASES + 4 * matrix, phase as f32);
    }
    let influences = [1.0f32, 3.5, 5.5, 10.0];
    for (at, factor) in INFLUENCES.into_iter().zip(influences) {
        e.set_global(at, wind.influence * factor);
    }
    for (at, scale) in TIME_SCALES.into_iter().zip([0.1f32, 0.2]) {
        e.set_global(at, scale);
    }
    wind_callees(e, manager + 0x14, wind.sway, wind.moves);
    vec![manager]
}

#[test]
fn wind_update_wind() {
    Diff::new(entry!(0x0066_58b0, tree_wind::update_wind(Ptr<_>)))
        .manager()
        .inputs(&[
            Input::F32,
            Input::F32Swept(0x3f33_3333),
            Input::F32Swept(0x3dcc_cccd),
            Input::F32Swept(0x3fb4_7ae1),
            Input::F32Swept(0x3b03_126f),
            Input::F32Swept(0x40e9_999a),
            Input::Of(&[0, 1, 0x100, 0xffff_ffff]),
            Input::Flag,
        ])
        .float_sweep(4 * FLOAT_SWEEP)
        .setup(|e, case| {
            let [speed, last, time, phase, influence, sway] =
                [0, 1, 2, 3, 4, 5].map(|i| case.f32(i));
            let wind = Wind {
                speed,
                last,
                time,
                phase,
                influence,
                sway,
                set: case.word(6),
                moves: case.word(7) != 0,
            };
            wind_world(e, wind)
        })
        .run()
        .assert_same();
}

#[test]
fn wind_update_wind_rounding_by_thread() {
    for control in ROUNDING_BY_THREAD {
        Diff::new(entry!(0x0066_58b0, tree_wind::update_wind(Ptr<_>)))
            .manager()
            .control_words(&[control])
            .setup(|e, _| wind_world(e, ROUNDING))
            .run()
            .assert_same();
    }
    let [main, other] = ROUNDING_BY_THREAD.map(|control| {
        let (mut e, _, _) = translated(0x0066_58b0, |e| {
            let words = wind_world(e, ROUNDING);
            set_x87_control_word(e, control);
            words
        });
        set_x87_control_word(&mut e, MAIN_THREAD);
        let logged = [SWAY_FIRST, SWAY_SECOND, SET_LEAF_MOVEMENT].map(|at| logged_words(&e, at));
        (e.global::<u32>(PHASES), logged)
    });
    assert_ne!(main.0, other.0);
    for (main, other) in main.1.iter().zip(&other.1) {
        assert_ne!(main, other);
    }
}

#[test]
fn wind_update_wind_reaches() {
    let run = |wind| translated(0x0066_58b0, |e| wind_world(e, wind)).0;
    // A still wind leaves the phases unscaled, and the first update sets the last wind speed.
    let still = run(Wind {
        speed: 0.0,
        ..ROUNDING
    });
    assert_eq!(still.global::<f32>(PHASES), ROUNDING.time + ROUNDING.phase);
    let first = run(Wind { set: 0, ..ROUNDING });
    assert_eq!(first.global::<u32>(LAST_WIND_SPEED_SET), 1);
    assert_ne!(
        first.global::<f32>(PHASES),
        run(ROUNDING).global::<f32>(PHASES)
    );
    assert_eq!(calls(&first, SET_WIND_MATRIX, 3), 4);
    assert_eq!(calls(&first, SET_LEAF_MOVEMENT, 4), 1);
}

#[test]
fn wind_set_canopy_shadow_scale() {
    Diff::new(entry!(0x0066_4720, tree_wind::set_canopy_shadow_scale(u32)))
        .manager()
        .inputs(&[Input::Of(&[
            0,
            1,
            9,
            0x0100_0001,
            0x0100_0003,
            0x7fff_ffff,
            0x8000_0000,
            0x8000_0081,
            0xffff_ff7f,
            0xffff_ffff,
        ])])
        .setup(|e, case| {
            manager_world(e);
            e.mem.set_u32(0x011f_d890, 0x1234_5678);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn wind_set_canopy_shadow_grass() {
    Diff::new(entry!(0x0066_5520, tree_wind::set_canopy_shadow_grass(f32)))
        .manager()
        .inputs(&[Input::F32])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            manager_world(e);
            wind_constants(e);
            e.mem.set_u32(0x011a_dce0, 0x1234_5678);
            vec![case.f32(0).to_bits()]
        })
        .run()
        .assert_same();
}

/// What the sky gives: no `TES`, no `Sky`, an interior, no fog the first time, no billboard material,
/// or everything.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Skies {
    NoTes,
    NoSky,
    Interior,
    NoFog,
    NoMaterial,
    All,
}
const SKIES: [Skies; 6] = [
    Skies::NoTes,
    Skies::NoSky,
    Skies::Interior,
    Skies::NoFog,
    Skies::NoMaterial,
    Skies::All,
];

/// A `TES` with a sky of its own whose fog colour starts with `colour`.
fn tes(e: &mut Engine, skies: Skies, colour: f32) -> u32 {
    let fog = dirty(e, 0x30);
    for (word, factor) in [(0x20, 1.0), (0x24, -0.5), (0x28, 0.25)] {
        e.set_global(fog + word, colour * factor);
    }
    let sky = dirty(e, 0x10);
    e.mem
        .set_u32(sky + 4, if skies == Skies::NoFog { 0 } else { fog });
    let tes = dirty(e, 0x80);
    let sky = if skies == Skies::NoSky { 0 } else { sky };
    e.mem.set_u32(tes + 0x68, sky);
    let interior = if skies == Skies::Interior {
        0x0777_0000
    } else {
        0
    };
    e.mem.set_u32(tes + 0x34, interior);
    tes
}

/// Each call of the sky's functions makes the other of two `TES` the current one.
fn update_world(e: &mut Engine, skies: Skies, floats: [f32; 5]) -> u32 {
    let [time, clock, speed, colour, position] = floats;
    let wind = Wind { time, ..ROUNDING };
    rt_fixture::world(e);
    wind_world(e, wind);
    speed_tree_callees(e);
    let manager = e.mem.u32(MANAGER);
    e.set_global(CLOCK, clock);
    e.set_global(GRASS, 0.3f32);
    let material = if skies == Skies::NoMaterial {
        0
    } else {
        counted(e, 4)
    };
    e.mem.set_u32(manager + 8, material);

    let both = [tes(e, skies, colour), tes(e, skies, colour * 3.0)];
    e.mem
        .set_u32(TES, if skies == Skies::NoTes { 0 } else { both[0] });
    let swap = move |e: &mut Engine| {
        let other = both[usize::from(e.mem.u32(TES) == both[0])];
        e.mem.set_u32(TES, other);
    };
    stand_in(e, SKY_WIND_SPEED, 1, move |e, _| {
        swap(e);
        (f64::from(speed) * 1.000_000_1).into_ret()
    });
    stand_in(e, SKY_FOG, 1, move |e, a| {
        swap(e);
        e.mem.u32(a[0] + 4).into_ret()
    });
    stand_in(e, SET_EMITTANCE, 1, |e, a| {
        for word in 0..3 {
            let bits = e.mem.u32(a[1] + 4 * word);
            log(e, SET_EMITTANCE + 1, bits);
        }
        Ret::default()
    });

    let camera = dirty(e, 0xa0);
    for (word, at) in (0x68..0x98).step_by(4).enumerate() {
        e.set_global(camera + at, position * (word as f32 - 4.5));
    }
    camera
}

/// What SpeedTree's clock and camera call, and no tree to notify.
fn speed_tree_callees(e: &mut Engine) {
    stand_ins(e, &[(0x00fd_f05c, 1), (0x00fd_f100, 1)]);
    rt_fixture::vector(e, TREE_LIST, 0, 0);
    atan2_tables(e);
    let first = |a: &[u32]| f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
    stand_in(e, 0x00ec_9f30, 2, move |_, a| first(a).cos().into_ret());
    stand_in(e, 0x00ec_a060, 2, move |_, a| first(a).sin().into_ret());
    stand_in(e, 0x00ec_9610, 2, move |_, a| first(a).asin().into_ret());
}

/// `atan2`'s descriptor with its handlers, and the table of `FXAM`'s classes.
fn atan2_tables(e: &mut Engine) {
    const DESCRIPTOR: u32 = 0x011c_26a0;
    e.map(0x011c_1000, 0x2000);
    e.mem.write(DESCRIPTOR, b"\x05atan2");
    e.mem.write(DESCRIPTOR + 0xd, &[2, 0x10]);
    let handlers: [u32; 16] = [
        0x00ed_7cbc,
        0x00ed_7d38,
        0x00ed_268f,
        0x00ed_7d15,
        0x00ed_7d15,
        0x00ed_7d15,
        0x00ed_268f,
        0x00ed_7d15,
        0x00ed_268d,
        0x00ed_268d,
        0x00ed_26b7,
        0x00ed_268d,
        0x00ed_7d38,
        0x00ed_7d38,
        0x00ed_268f,
        0x00ed_26f6,
    ];
    rt_fixture::words(e, DESCRIPTOR + 0x10, &handlers);
    let classes = [8, 4, 8, 8, 8, 4, 8, 8, 0, 4, 0xc, 8, 0, 4, 0xc, 8];
    e.mem.write(0x011c_1d1c, &classes);
}

#[test]
fn wind_update() {
    Diff::new(entry!(0x0066_52e0, tree_wind::update(u32, u8)))
        .manager()
        .local_at(SET_EMITTANCE, 1, 0xc)
        .local_at(0x0045_34f0, 1, 0xc)
        .local_at(0x0045_bba0, 1, 0xc)
        .local_at(0x0041_6870, 0, 0xc)
        .local_at(0x004a_3760, 0, 0xc)
        .local_at(0x004a_3760, 2, 0xc)
        .local_at(0x00b0_6c10, 0, 0xc)
        .local_at(0x00b0_6c10, 1, 0xc)
        // The translated `atan2` runs `__ctrandisp2` in place.
        .translation_calls_plainly(&[0x00ed_60eb])
        // The empty constructor of a point.
        .ignore_calls(&[0x0068_15c0])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::Of(&[0, 1, 0xff00, 0x8000_0080]),
            Input::Flag,
            Input::F32Swept(0x3dcc_cccd),
            Input::F32Swept(0x3fb4_7ae1),
            Input::F32Swept(0x40e9_999a),
            Input::F32Swept(0x3eaa_aaab),
            Input::F32Swept(0x42f6_e979),
        ])
        .float_sweep(4 * FLOAT_SWEEP)
        .setup(|e, case| {
            let skies = SKIES[case.word(0) as usize];
            let camera = update_world(e, skies, [3, 4, 5, 6, 7].map(|i| case.f32(i)));
            vec![if case.word(2) == 0 { 0 } else { camera }, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn wind_update_reaches() {
    for skies in SKIES {
        for paused in [0, 1] {
            let (e, _, _) = translated(0x0066_52e0, |e| {
                vec![update_world(e, skies, [0.1, 1.41, 7.3, 0.3, 123.4]), paused]
            });
            let runs = u32::from(paused == 0);
            let outside = !matches!(skies, Skies::NoTes | Skies::NoSky | Skies::Interior);
            assert_eq!(calls(&e, SKY_WIND_SPEED, 1), runs * u32::from(outside));
            let fogs = match skies {
                Skies::Interior | Skies::All => 2,
                Skies::NoFog => 1,
                _ => 0,
            };
            assert_eq!(calls(&e, SKY_FOG, 1), runs * fogs, "{skies:?}");
            let coloured = matches!(skies, Skies::Interior | Skies::All);
            assert_eq!(calls(&e, SET_EMITTANCE, 1), runs * u32::from(coloured));
            assert_eq!(calls(&e, SET_LEAF_MOVEMENT, 4), runs);
        }
    }
}
