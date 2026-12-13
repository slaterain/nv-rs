//! Batch 8 of the scene lane: the particle emission path of the scene graph's update
//! (`engine_typed::particles::{emitter_ctlr, emitters, mesh_emitter, data}`), each function against its
//! translation. The worlds are the parent module's (particle data, systems, modifiers, stand-in
//! vtables) with what emission adds: `rand` as a sequence the case sets (`00ecadb8`) and `_ftol2`
//! (`00ec62c0`, chopped), the interpolators' slots and getters, the blend getters, the set's growth,
//! the skinned emissions and the skin partition's maker; the constants and the sine and cosine tables
//! the code reads. The Diffs of the float maths run under both threads' control words bit for bit
//! ([`EMISSION_BY_THREAD`]: on main `Main24` is the exe's arithmetic); the integer-only functions,
//! the getters, the bool controller's update and the skinned refresh run under the other threads'
//! word only. The float maths that keeps sums and products in registers also has fixed checks with no
//! float sweep ([`ROUNDING_BY_THREAD`]) on inputs where rounding each step to 24 bits and rounding
//! once part: the emitted count, the update's life span test, the emission's angles and radius.

use super::*;
use engine_typed::particles::{data, emitter_ctlr, emitters, mesh_emitter};

/// Where this module's stand-ins are registered (past the parent's vtable functions).
const FN: u32 = 0x00ff_3000;
/// The interpolator slots' stand-ins: the float update (writes the object's +0x48 to the out word,
/// answers its byte +0x4c == 0), the bool update (writes its byte +0x50, answers true), "posed" (its
/// byte +0x54), the own interpolator (its +0x58), "active" (its byte +0x5c).
const FLOAT_UPDATE_FN: u32 = FN;
const BOOL_UPDATE_FN: u32 = FN + 0x10;
const POSED_FN: u32 = FN + 0x20;
const OWN_FN: u32 = FN + 0x30;
const ACTIVE_FN: u32 = FN + 0x40;
/// A geometry's "triangle based" slot (answers its byte +0xd0) and a data's triangle count (its
/// word +0x58) and triangle (corners from its word +0x5c's table, three `u16`s a triangle).
const TRIANGLE_BASED_FN: u32 = FN + 0x50;
const TRIANGLE_COUNT_FN: u32 = FN + 0x60;
const TRIANGLE_FN: u32 = FN + 0x70;
/// `rand`'s sequence: the next index, the count, then the values.
const RAND_SEQ: u32 = LOG + 0x3e00;
/// A plain object's `NiRTTI`-like records for the chains.
const PLAIN_RTTI: u32 = 0x0120_0010;

/// The `NiRTTI` records the code tests: `NiBlendBoolInterpolator`'s, `NiBlendFloatInterpolator`'s,
/// `NiFloatInterpolator`'s, the lines geometry's.
const BLEND_BOOL_RTTI: u32 = 0x011f_407c;
const BLEND_FLOAT_RTTI: u32 = 0x011f_3e58;
const FLOAT_INTERP_RTTI: u32 = 0x011f_3738;
const LINES_RTTI: u32 = 0x011f_4a48;

/// The real functions a slot can hold.
const EMIT_PARTICLES: u32 = 0x00c2_20c0;
const ADD_PARTICLE: u32 = 0x00c2_4ea0;
const DATA_REMOVE: u32 = 0x00c2_4cc0;
const VOLUME_PLACE: u32 = 0x00c3_1cf0;
const MESH_PLACE: u32 = 0x00c1_f5f0;
const BOX_PLACE: u32 = 0x00c2_01d0;
const SPHERE_PLACE: u32 = 0x00c1_fe20;
const CYLINDER_PLACE: u32 = 0x00c1_fa50;
const ROTATION_INIT: u32 = 0x00c2_07a0;
const NOTHING: u32 = 0x00d0_70a0;
const STRIP_TRIANGLE: u32 = 0x00a7_5e40;
const SET_TARGET_BOOL: u32 = 0x00c2_9d60;

/// What these functions call by address on both sides (the families they live in are not named
/// here): `rand`, `_ftol2`, the run-time type test, the blend's highest index, the timeline keys,
/// the bool keys (`00a29250`, the animation keys family's, done in place when that is direct), the
/// empty `Initialize`, the triangle counts, the dispatch family's casts (named on the other threads'
/// run, by address on the main thread's), and the animation family's interpolator bodies the
/// update's worlds put in their slots.
const EMISSION_BY_ADDRESS: &[u32] = &[
    0x00ec_adb8,
    0x00ec_62c0,
    0x0043_b300,
    0x00a3_68f0,
    0x00a5_2d20,
    0x00a2_9250,
    0x00d0_70a0,
    0x00a7_5f20,
    0x00a9_23b0,
    0x0065_3290,
    0x0065_3270,
    0x00a3_c6d0,
    0x00a5_33c0,
    0x00a5_30a0,
];

/// [`BY_THREAD`]'s settings with [`EMISSION_BY_ADDRESS`].
trait Emission {
    fn emission(self, base: fn(Diff) -> Diff) -> Diff;
}

impl Emission for Diff {
    fn emission(self, base: fn(Diff) -> Diff) -> Diff {
        base(self).goes_by_address(EMISSION_BY_ADDRESS)
    }
}

/// [`other_threads`] with the dispatch family's functions by address to their translations on
/// both sides, as [`main_thread`] has them: the birth-rate getter's casts (`00653270`) run there, and
/// the typed cast calls the typed `cast` (`00653290`) where the translation calls the type test
/// (`006532c0`): the dispatch family's own Diffs compare that.
fn other_threads_dispatch_translated(d: Diff) -> Diff {
    d.callees_translated()
        .control_words(&[OTHER_THREADS])
        .allow_nan_payloads()
}

/// [`BY_THREAD`] with [`other_threads_dispatch_translated`].
const BY_THREAD_DISPATCH_TRANSLATED: [fn(Diff) -> Diff; 2] =
    [other_threads_dispatch_translated, main_thread_bitwise];

/// The emission's runs by thread: [`other_threads`], and under the main thread's control word bit for
/// bit ([`main_thread_bitwise`]): on main the emission's floats are `Main24`, engine-core's x87
/// steps, the exe's arithmetic there, so no ulp is allowed (the parent's [`BY_THREAD`] allows one for
/// the modifiers' plain `f32`).
const EMISSION_BY_THREAD: [fn(Diff) -> Diff; 2] = [other_threads, main_thread_bitwise];

/// [`EMISSION_BY_THREAD`]'s run under the main thread's control word: the parent's [`main_thread`]
/// without the ulp (the float sweep kept).
fn main_thread_bitwise(d: Diff) -> Diff {
    d.callees_translated().control_words(&[MAIN_THREAD])
}

/// [`ROUNDING_BY_THREAD`] with [`other_threads_dispatch_translated`], no float sweep.
const ROUNDING_DISPATCH_TRANSLATED: [fn(Diff) -> Diff; 2] =
    [other_threads_dispatch_translated_fixed, main_thread_exact];

fn other_threads_dispatch_translated_fixed(d: Diff) -> Diff {
    other_threads_dispatch_translated(d).float_sweep(0)
}

/// The parent's stand-ins and this module's: the constants, the tables, `rand`, `_ftol2`, the
/// interpolators' slots, the getters and the skinned emissions.
fn emission_stand_ins(e: &mut Engine, rands: &[u32]) {
    stand_ins(e);
    for page in [
        0x0101_6000,
        0x0101_f000,
        0x0102_8000,
        0x0102_9000,
        0x0109_6000,
        0x0109_9000,
        0x0109_a000,
        0x011f_3000,
    ] {
        e.map(page, 0x1000);
    }
    // The bool and float interpolators' "no value" (`0109a914`: 2; `0109a918`: -FLT_MAX), which their
    // own bodies read when a world puts them in the slots.
    e.mem.set_u32(0x0109_a914, 2);
    e.mem.set_u32(0x0109_a918, 0xff7f_ffff);
    e.mem.set_u64(0x0102_9790, 32767.0f64.to_bits());
    e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
    e.mem.set_u64(0x0102_8338, 512.0f64.to_bits());
    e.mem.set_u64(0x0101_ff40, std::f64::consts::PI.to_bits());
    e.mem.set_u64(0x0101_6ff0, 1.5f64.to_bits());
    e.mem.set_u64(0x0109_9ee0, (1.0f64 / 3.0).to_bits());
    e.mem.set_u32(0x0101_6248, HALF);
    e.mem.set_u16(0x010b_e248, 0xffff);
    e.mem.set_u16(0x011a_e75c, 5);
    e.mem.set_u32(0x0109_6324, NO_TIME);
    e.mem.set_u8(0x0109_6968, 0xff);
    for at in [0x011a_eae8, 0x011a_ea4c, 0x011a_ea24] {
        e.mem.set_u32(at, std::f32::consts::TAU.to_bits());
    }
    for i in 0..512u32 {
        let angle = f64::from(i) * std::f64::consts::TAU / 512.0;
        e.mem.set_f32(0x011f_52e0 + 4 * i, angle.sin() as f32);
        e.mem.set_f32(0x011f_4ae0 + 4 * i, angle.cos() as f32);
    }
    e.mem.set_u32(RAND_SEQ, 0);
    e.mem.set_u32(RAND_SEQ + 4, rands.len() as u32);
    words(e, RAND_SEQ + 8, rands);
    e.register(0x00ec_adb8, |e, _| {
        let i = e.mem.u32(RAND_SEQ);
        let n = e.mem.u32(RAND_SEQ + 4).max(1);
        e.mem.set_u32(RAND_SEQ, i + 1);
        ret(e.mem.u32(RAND_SEQ + 8 + 4 * (i % n)))
    });
    // `_ftol2`: the double chopped, `EDX:EAX`.
    e.register(0x00ec_62c0, |_, a| {
        let v = engine_core::x87::fistp_chop64(f64_arg(a, 0)) as u64;
        Ret {
            eax: v as u32,
            edx: (v >> 32) as u32,
            ..Ret::default()
        }
    });
    e.register(FLOAT_UPDATE_FN, |e, a| {
        log(e, 0xf100, a[1]);
        let value = e.mem.u32(a[0] + 0x48);
        e.mem.set_u32(a[3], value);
        ret(u32::from(e.mem.u8(a[0] + 0x4c) == 0))
    });
    e.register(BOOL_UPDATE_FN, |e, a| {
        log(e, 0xb100, a[1]);
        let value = e.mem.u8(a[0] + 0x50);
        e.mem.set_u8(a[3], value);
        ret(1)
    });
    e.register(POSED_FN, |e, a| {
        log(e, 0xf400, a[1]);
        ret(u32::from(e.mem.u8(a[0] + 0x54)))
    });
    e.register(OWN_FN, |e, a| ret(e.mem.u32(a[0] + 0x58)));
    e.register(ACTIVE_FN, |e, a| ret(u32::from(e.mem.u8(a[0] + 0x5c))));
    e.register(TRIANGLE_BASED_FN, |e, a| {
        ret(u32::from(e.mem.u8(a[0] + 0xd0)))
    });
    e.register(TRIANGLE_COUNT_FN, |e, a| ret(e.mem.u32(a[0] + 0x58)));
    e.register(TRIANGLE_FN, |e, a| {
        let table = e.mem.u32(a[0] + 0x5c);
        for k in 0..3 {
            let corner = e.mem.u16(table + 6 * a[1] + 2 * k);
            e.mem.set_u16(a[2 + k as usize], corner);
        }
        ret(0)
    });
    // The blend's weights (logged) and highest index (its byte +0x60).
    e.register(0x00a3_7260, logged::<0x7260>);
    e.register(0x00a3_68f0, |e, a| ret(u32::from(e.mem.u8(a[0] + 0x60))));
    // `NiBlendInterpolator::GetInterpolator` (its word +0x64).
    e.register(0x0049_5d50, |e, a| {
        log(e, 0x5d50, a[1]);
        ret(e.mem.u32(a[0] + 0x64))
    });
    // The timeline's and the birth rate's keys: the count (+0x68), type (+0x6c) and key size byte
    // (+0x70) stored, the keys (+0x74) answered.
    for addr in [0x00a5_2d20, 0x0053_3000] {
        e.register(addr, |e, a| {
            let (count, kind, size) = (
                e.mem.u32(a[0] + 0x68),
                e.mem.u32(a[0] + 0x6c),
                e.mem.u8(a[0] + 0x70),
            );
            e.mem.set_u32(a[1], count);
            e.mem.set_u32(a[2], kind);
            e.mem.set_u8(a[3], size);
            ret(e.mem.u32(a[0] + 0x74))
        });
    }
    // `NiBoolKey::GenInterp` as a step: the last key at or before the time (the first otherwise).
    e.register(0x00a2_9250, |e, a| {
        let time = f32::from_bits(a[0]);
        let (keys, count, size) = (a[1], a[3], a[5] & 0xff);
        let mut found = 0;
        for i in 0..count {
            if e.mem.f32(keys + i * size) <= time {
                found = i;
            }
        }
        e.mem.set_u32(a[4], found);
        ret(u32::from(e.mem.u8(keys + found * size + 4)))
    });
    // Exercise the real age-set resize. Only the backing allocator and release are doubled.
    e.register(0x00aa_1070, |e, a| {
        log(e, 0xbeb0, a[0] / 4);
        ret(e.mem.alloc(a[0]))
    });
    e.register(0x00aa_10f0, |e, a| {
        if a[0] != 0 {
            e.mem.free(a[0]);
        }
        ret(0)
    });
    // `NiNew` (`00aa13e0`: a block, logged) and the interlocked count changes the `NiPointer`
    // assignment makes (`00fdf1c0`, `00fdf1c4`: the word changed, the new count answered).
    e.register(0x00aa_13e0, |e, a| {
        log(e, 0x13e0, a[0]);
        ret(e.mem.alloc(a[0].clamp(4, 0x400)))
    });
    e.register(0x00fd_f1c0, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(0x00fd_f1c4, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    // The skinned emissions and the skin partition's constructor and maker.
    e.register(0x00c1_e080, logged::<0xe080>);
    e.register(0x00c1_e4e0, logged::<0xe4e0>);
    e.register(0x00c1_dec0, logged::<0xdec0>);
    e.register(0x00a8_1f90, |e, a| {
        log(e, 0x1f90, a[0]);
        ret(a[0])
    });
    e.register(0x00a8_4980, |e, a| {
        log(e, 0x4980, a[3]);
        ret(e.mem.u32(HANDOFF_OBJECT_WORD))
    });
    // The table normalization of a point (`00525340`): the point halved (a stand-in in place of
    // its table-driven root).
    e.register(0x0052_5340, |e, a| {
        log(e, 0x5340, a[0]);
        for k in 0..3 {
            let v = e.mem.f32(a[0] + 4 * k);
            e.mem.set_f32(a[0] + 4 * k, v * 0.5);
        }
        ret(0)
    });
}

/// An object of `size` bytes whose `GetRTTI` (slot 8, the stand-in's answer) answers a record whose
/// base is `rtti` (0: a plain record with no base).
fn object_of(e: &mut Engine, size: u32, rtti: u32) -> u32 {
    let o = object(e, size);
    let record = block(e, 8, &[PLAIN_RTTI, rtti]);
    set_answer(e, o, record);
    o
}

/// An interpolator (0x80 bytes) of class `rtti` with the slot stand-ins in place.
fn interpolator(e: &mut Engine, rtti: u32) -> u32 {
    let i = object_of(e, 0x80, rtti);
    set_slot(e, i, 0x9c, FLOAT_UPDATE_FN);
    set_slot(e, i, 0xa0, BOOL_UPDATE_FN);
    set_slot(e, i, 0xf4, POSED_FN);
    set_slot(e, i, 0xd8, OWN_FN);
    set_slot(e, i, 0xd4, ACTIVE_FN);
    i
}

/// Bool keys: (time, on) pairs of 8 bytes.
fn bool_keys(e: &mut Engine, keys: &[(u32, u8)]) -> u32 {
    let k = e.mem.alloc(8 * keys.len().max(1) as u32);
    for (i, (time, on)) in (0u32..).zip(keys) {
        e.mem.set_u32(k + 8 * i, *time);
        e.mem.set_u8(k + 8 * i + 4, *on);
    }
    k
}

// ---- The particle data ----

#[test]
fn particles_add_particle() {
    // The added count; the base; the active count; the capacity.
    Diff::new(entry!(0x00c2_4ea0, data::add_particle(Ptr<_>) -> u16))
        .emission(other_threads)
        .inputs(&[
            Input::Of(&[0, 1, 2, 0xffff]),
            Input::Of(&[0, 1, 3]),
            Input::Of(&[0, 2, 3]),
            Input::Of(&[0, 3, 4]),
        ])
        .setup(|e, case| {
            emission_stand_ins(e, &[]);
            let d = object(e, 0x7c);
            e.mem.set_u16(d + 0x78, case.word(0) as u16);
            e.mem.set_u16(d + 0x7a, case.word(1) as u16);
            e.mem.set_u16(d + 0x50, case.word(2) as u16);
            e.mem.set_u16(d + 0x08, case.word(3) as u16);
            vec![d]
        })
        .run()
        .assert_same();
}

#[test]
fn particles_resolve_added() {
    // The active count; the base; the added count; the removal a stand-in (the count stays) or the
    // data's own (it goes down, so the walk can stop before the base).
    Diff::new(entry!(0x00c2_4d20, data::resolve_added(Ptr<_>)))
        .emission(other_threads)
        .inputs(&inputs(&[
            &[
                Input::Of(&[0, 1, 3]),
                Input::Of(&[0, 2, 4]),
                Input::Of(&[0, 1, 2]),
                Input::Flag,
            ],
            &P3,
        ]))
        .max_cases(160)
        .setup(|e, case| {
            emission_stand_ins(e, &[]);
            let d = particle_data(e, case, case.word(0), 6, 4);
            e.mem.set_u16(d + 0x7a, case.word(1) as u16);
            e.mem.set_u16(d + 0x78, case.word(2) as u16);
            if case.word(3) != 0 {
                set_slot(e, d, 0xa4, DATA_REMOVE);
            }
            vec![d]
        })
        .run()
        .assert_same();
}

#[test]
fn particles_data_rtti() {
    Diff::new(entry!(0x00c2_4e90, data::data_rtti(Ptr<_>) -> Ptr<_>))
        .emission(other_threads)
        .setup(|e, _| {
            emission_stand_ins(e, &[]);
            vec![0x55]
        })
        .run()
        .assert_same();
}

#[test]
fn particles_remove_particle_data() {
    // The count; the index word (the last or not, its high half set); which arrays are there (the
    // normals, rotations, axes and texture indices added, the colours, radii, sizes and angles taken
    // away); the arrays' floats (signalling NaNs among them come out quiet from the float arrays).
    for base in EMISSION_BY_THREAD {
        Diff::new(entry!(
            0x00a9_64c0,
            data::particles_remove_particle(Ptr<_>, u32)
        ))
        .emission(base)
        .inputs(&inputs(&[
            &[
                Input::Of(&[1, 2, 3]),
                Input::Of(&[0, 1, 2, 0x0001_0000, 0x0001_0002]),
                Input::Of(&[0, 1, 2]),
            ],
            &[
                Input::F32,
                Input::F32Swept(0x7f80_0001),
                Input::F32Swept(MINUS_ONE),
            ],
        ]))
        .max_cases(192)
        .setup(|e, case| {
            emission_stand_ins(e, &[]);
            let d = particle_data(e, case, case.word(0), 4, 3);
            match case.word(2) {
                1 => {
                    for (field, size) in [(0x24, 12), (0x58, 16), (0x60, 12)] {
                        let a = e.mem.alloc(size * 4);
                        for k in 0..size {
                            e.mem.set_u32(a + 4 * k, bits(case, 3 + (k as usize % 3)));
                        }
                        e.mem.set_u32(d + field, a);
                    }
                    let t = block(e, 4, &[0x0403_0201]);
                    e.mem.set_u32(d + 0x64, t);
                }
                2 => {
                    for field in [0x28, 0x4c, 0x54, 0x5c] {
                        e.mem.set_u32(d + field, 0);
                    }
                }
                _ => {}
            }
            vec![d, case.word(1)]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn particles_mark_as_changed() {
    // The additional data: none, its buffers not ready, ready; the flags (bits above 12 set).
    Diff::new(entry!(0x00a6_7090, data::mark_as_changed(Ptr<_>, u32)))
        .emission(other_threads)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 7, 0xffff_f001])])
        .setup(|e, case| {
            emission_stand_ins(e, &[]);
            let d = object(e, 0x40);
            e.mem.set_u16(d + 0x0e, 0x8010);
            if case.word(0) != 0 {
                let extra = object(e, 0x10);
                set_answer(e, extra, case.word(0) - 1);
                e.mem.set_u32(d + 0x30, extra);
            }
            vec![d, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn particles_strips_triangle_indices() {
    // The strips (one of 3, or 4 and 5 and 3); the triangle word (in the first strip, the second, the
    // third; odd or even; its high half set); the first corner's word inside the strip list (its
    // entry 1, which triangle 1 reads after storing there: the exe's read and store order shows).
    Diff::new(entry!(
        0x00a7_5e40,
        data::strips_triangle_indices(Ptr<_>, u32, Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .emission(other_threads)
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 2, 3, 4, 5, 0x0001_0003]),
        Input::Flag,
    ])
    .setup(|e, case| {
        emission_stand_ins(e, &[]);
        let d = object(e, 0x50);
        let lengths: &[u16] = if case.word(0) != 0 {
            &[4, 5, 3]
        } else {
            &[3, 0, 0]
        };
        let l = e.mem.alloc(8);
        for (i, n) in (0u32..).zip(lengths) {
            e.mem.set_u16(l + 2 * i, *n);
        }
        let list = e.mem.alloc(0x40);
        for i in 0..16u32 {
            e.mem.set_u16(list + 2 * i, (100 + i * 7) as u16);
        }
        e.mem.set_u32(d + 0x48, l);
        e.mem.set_u32(d + 0x4c, list);
        let out = e.mem.alloc(8);
        let first = if case.word(2) != 0 { list + 2 } else { out };
        vec![d, case.word(1), first, out + 2, out + 4]
    })
    .run()
    .assert_same();
}

#[test]
fn particles_answer_false() {
    Diff::new(entry!(0x00ee_8990, data::answer_false(Ptr<_>) -> bool))
        .emission(other_threads)
        .setup(|e, _| {
            emission_stand_ins(e, &[]);
            vec![0x55]
        })
        .run()
        .assert_same();
}

// ---- The emitter controller's getters ----

#[test]
fn particles_controller_rttis() {
    Diff::new(entry!(
        0x00c1_c2f0,
        emitter_ctlr::emitter_ctlr_rtti(Ptr<_>) -> Ptr<_>
    ))
    .emission(other_threads)
    .setup(|e, _| {
        emission_stand_ins(e, &[]);
        vec![0x55]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_9d40,
        emitter_ctlr::active_ctlr_rtti(Ptr<_>) -> u32
    ))
    .emission(other_threads)
    .setup(|e, _| {
        emission_stand_ins(e, &[]);
        vec![0x55]
    })
    .run()
    .assert_same();
}

#[test]
fn particles_blend_item_time() {
    // The count (1 or 2); the index (the single one or not); the times (a signalling NaN comes out
    // quiet through the x87).
    for base in EMISSION_BY_THREAD {
        Diff::new(entry!(
            0x00c1_bb90,
            emitter_ctlr::blend_item_time(Ptr<_>, u8) -> f32
        ))
        .emission(base)
        .inputs(&[
            Input::Of(&[1, 2]),
            Input::Of(&[0, 1, 0x101]),
            Input::F32,
            Input::F32Swept(0x7f80_0001),
        ])
        .setup(|e, case| {
            emission_stand_ins(e, &[]);
            let b = object(e, 0x40);
            e.mem.set_u8(b + 0x0e, case.word(0) as u8);
            e.mem.set_u8(b + 0x0f, 1);
            e.mem.set_u32(b + 0x20, bits(case, 2));
            let items = e.mem.alloc(0x30);
            e.mem.set_u32(items + 0x14, bits(case, 3));
            e.mem.set_u32(items + 0x18 + 0x14, bits(case, 2));
            e.mem.set_u32(b + 0x14, items);
            vec![b, case.word(1)]
        })
        .run()
        .assert_same();
    }
}

/// A blend interpolator (0x80 bytes) of class `rtti`: one or two items, the single index 1, the
/// highest index `index`; the single interpolator and the items' interpolators distinct objects.
fn blend(e: &mut Engine, rtti: u32, count: u32, index: u32) -> u32 {
    let b = interpolator(e, rtti);
    e.mem.set_u8(b + 0x0e, count as u8);
    e.mem.set_u8(b + 0x0f, 1);
    e.mem.set_u32(b + 0x18, 0x5_1000);
    let items = e.mem.alloc(0x30);
    e.mem.set_u32(items, 0x5_2000);
    e.mem.set_u32(items + 0x18, 0x5_3000);
    e.mem.set_u32(b + 0x14, items);
    e.mem.set_u8(b + 0x60, index as u8);
    e.mem.set_u32(b + 0x64, 0x5_4000);
    b
}

#[test]
fn particles_emitter_active_interpolator() {
    // The own interpolator (some or none); the emitter-active interpolator (none, a plain one, a blend
    // bool one with one or two items); its highest index (0, 1, the invalid 0xff).
    Diff::new(entry!(
        0x00c1_bf90,
        emitter_ctlr::emitter_active_interpolator(Ptr<_>) -> Ptr<_>
    ))
    .emission(other_threads)
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 0xff]),
    ])
    .setup(|e, case| {
        emission_stand_ins(e, &[]);
        let c = object(e, 0x5c);
        let active = match case.word(1) {
            0 => 0,
            1 => interpolator(e, 0),
            n => blend(e, BLEND_BOOL_RTTI, n - 1, case.word(2)),
        };
        if active != 0 {
            e.mem
                .set_u32(active + 0x58, if case.word(0) != 0 { 0x5_5000 } else { 0 });
        }
        e.mem.set_u32(c + 0x40, active);
        vec![c]
    })
    .expect_stops(|case| case.word(1) == 0)
    .run()
    .assert_same();
}

#[test]
fn particles_birth_rate_interpolator() {
    // The birth-rate interpolator: none, a float one, a blend float one (one or two items), another
    // class; the blend's highest index (0, 1, the invalid 0xff).
    Diff::new(entry!(
        0x0063_9b60,
        emitter_ctlr::birth_rate_interpolator(Ptr<_>) -> u32
    ))
    .emission(other_threads_dispatch_translated)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1, 0xff])])
    .setup(|e, case| {
        emission_stand_ins(e, &[]);
        let c = object(e, 0x5c);
        let birth = match case.word(0) {
            0 => 0,
            1 => interpolator(e, FLOAT_INTERP_RTTI),
            2 | 3 => blend(e, BLEND_FLOAT_RTTI, case.word(0) - 1, case.word(1)),
            _ => interpolator(e, BLEND_BOOL_RTTI),
        };
        e.mem.set_u32(c + 0x34, birth);
        vec![c]
    })
    .run()
    .assert_same();
}

// ---- The emitter controller ----

/// The emitter controller's `EmitParticles` words: the emit time, the current and last times, the
/// window's start and stop, the rate.
const EMIT_WORDS: [Input; 6] = [
    Input::F32Swept(HALF),
    Input::F32,
    Input::F32Swept(QUARTER),
    Input::F32Swept(0),
    Input::F32Swept(TEN),
    Input::F32Swept(0x4120_0000),
];

/// An emitter controller (0x5c bytes) for `EmitParticles`: its emitter (a stand-in, or `emitter`),
/// the age set full at `capacity` (with `capacity` ages in it) so that the first age grows it.
fn emit_controller(e: &mut Engine, emitter: u32, capacity: u32) -> u32 {
    let c = object(e, 0x5c);
    let emitter = if emitter == 0 {
        object(e, 0x54)
    } else {
        emitter
    };
    e.mem.set_u32(c + 0x3c, emitter);
    let ages = e.mem.alloc(4 * capacity.max(1));
    e.mem.set_u32(c + 0x50, ages);
    e.mem.set_u32(c + 0x54, capacity);
    e.mem.set_u32(c + 0x58, capacity);
    c
}

#[test]
fn particles_emit() {
    // The set's capacity (0, 1: grown at once; 8); the most a step emits (1, 5, 1000); the six words,
    // swept (the window and the frame: a NaN, a zero rate, a stop before the start each return early).
    // The emitter a stand-in or a real one whose `EmitParticles` (slot +0xa4) the controller
    // answers in place.
    for base in EMISSION_BY_THREAD {
        Diff::new(entry!(
            0x00c1_c3c0,
            emitter_ctlr::emit(Ptr<_>, f32, f32, f32, f32, f32, f32)
        ))
        .emission(base)
        .inputs(&inputs(&[
            &[Input::Of(&[0, 1, 8]), Input::Of(&[1, 5, 1000])],
            &EMIT_WORDS,
            &[Input::Flag],
        ]))
        .max_cases(256)
        .setup(|e, case| {
            emission_stand_ins(e, &[]);
            e.mem.set_u16(0x011a_e75c, case.word(1) as u16);
            let em = if case.word(8) != 0 {
                let em = emitter(e, case, 0, 0, false, 2);
                set_slot(e, em, 0xa4, EMIT_PARTICLES);
                em
            } else {
                0
            };
            let c = emit_controller(e, em, case.word(0));
            let mut args = vec![c];
            args.extend((2..8).map(|i| bits(case, i)));
            args
        })
        .run()
        .assert_same();
    }
    // Rounding: the span 2 - 2^-22 times the rate 1 + 2^-23 is 2 rounded to 24 bits and just below 2
    // at 53: two particles on the main thread's word, one on the others'.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x00c1_c3c0,
            emitter_ctlr::emit(Ptr<_>, f32, f32, f32, f32, f32, f32)
        ))
        .emission(base)
        .inputs(&FIXED)
        .setup(|e, _| {
            emission_stand_ins(e, &[]);
            let c = emit_controller(e, 0, 8);
            vec![c, HALF, 0x3fff_fffe, 0, 0, TEN, 0x3f80_0001]
        })
        .run()
        .assert_same();
    }
}

/// The emitter controller [`particles_emitter_update`] drives: its flags, last time and scaled time,
/// its target a particle system (time +0xd4 the case's), its emitter (life span +0x48), its birth-rate
/// and emitter-active interpolators by `kind`, the last birth rate seen, the last scaled time and
/// active state; the interpolators' keys.
#[allow(clippy::too_many_arguments)]
fn emitter_controller(
    e: &mut Engine,
    case: &Case,
    flags: u32,
    last_time: u32,
    kind: u32,
    keys: u32,
    last_scaled: u32,
    last_active: u32,
) -> u32 {
    let d = particle_data(e, case, 1, 4, 8);
    let s = particle_system(e, case, d, &[], 8);
    e.mem.set_u32(s + 0xd4, bits(case, 7));
    let c = object(e, 0x5c);
    // DontDoUpdate's scaled time is the controller's slot +0xa4's answer: the case's time.
    set_answer(e, c, bits(case, 6));
    e.mem.set_u16(c + 8, flags as u16);
    e.mem.set_u32(c + 0x14, 0);
    e.mem.set_u32(c + 0x18, TWO);
    e.mem.set_u32(c + 0x20, last_time);
    e.mem.set_u32(c + 0x28, bits(case, 6));
    e.mem.set_u32(c + 0x2c, s);
    let emitter = object(e, 0x54);
    e.mem.set_u32(emitter + 0x48, HALF);
    e.mem.set_u32(c + 0x3c, emitter);
    let ages = e.mem.alloc(0x40);
    words(e, c + 0x50, &[ages, 16, 0]);
    // The birth rate: a float interpolator posed (kind bit 0) or keyed, rate 10; a blend float one
    // with its time (kind 4).
    let birth = if kind & 4 != 0 {
        let b = blend(e, BLEND_FLOAT_RTTI, 2, 1);
        let inner = interpolator(e, FLOAT_INTERP_RTTI);
        e.mem.set_u32(b + 0x64, inner);
        let items = e.mem.u32(b + 0x14);
        e.mem.set_u32(items + 0x18 + 0x14, bits(case, 6));
        b
    } else {
        interpolator(e, FLOAT_INTERP_RTTI)
    };
    let rate_source = if kind & 4 != 0 {
        e.mem.u32(birth + 0x64)
    } else {
        birth
    };
    e.mem.set_u32(rate_source + 0x48, TEN);
    e.mem.set_u8(rate_source + 0x54, (kind & 1) as u8);
    let birth_keys = block(e, 0x18, &[0, TEN, HALF, TWO, ONE, TEN]);
    words(e, rate_source + 0x68, &[3, 1, 8, birth_keys]);
    e.mem.set_u32(c + 0x34, birth);
    // The emitter-active one: posed (kind bit 1, on at time 0 by the case) or keyed by `keys`; a blend
    // bool interpolator with two items (kind bit 5: the blend's time and the highest index).
    let active = if kind & 32 != 0 {
        blend(e, BLEND_BOOL_RTTI, 2, 1)
    } else {
        interpolator(e, 0)
    };
    // Its slot +0xd8 (the stand-in) answers the interpolator itself, so the update gets past
    // `GetEmitterActiveInterpolator` (a null answer ends it before the walk).
    e.mem.set_u32(active + 0x58, active);
    e.mem.set_u8(active + 0x54, ((kind >> 1) & 1) as u8);
    e.mem.set_u8(active + 0x50, (keys & 1) as u8);
    let patterns: [&[(u32, u8)]; 4] = [
        &[(0, 0), (QUARTER, 1), (HALF, 0), (0x3f40_0000, 1)],
        &[(0, 1), (HALF, 0), (ONE, 1)],
        &[(0, 0), (QUARTER, 1), (0x3f40_0000, 0)],
        &[(0, 1)],
    ];
    let pattern = patterns[(keys >> 1) as usize % 4];
    let k = bool_keys(e, pattern);
    words(e, active + 0x68, &[pattern.len() as u32, 0, 8, k]);
    e.mem.set_u32(c + 0x40, active);
    e.mem
        .set_u32(c + 0x44, if kind & 8 != 0 { birth } else { 0 });
    // Kind bit 4: the classes' own bodies in the slots the update answers in place (the float
    // interpolator's update 00a3c6d0, the bool interpolator's update 00a533c0 and channel posed
    // 00a530a0), with no keys and set values (the float +0xc, the bool +0xc).
    if kind & 16 != 0 && kind & 4 == 0 {
        set_slot(e, birth, 0x9c, 0x00a3_c6d0);
        e.mem.set_u32(birth + 0xc, TEN);
        if kind & 32 == 0 {
            set_slot(e, active, 0xa0, 0x00a5_33c0);
            set_slot(e, active, 0xf4, 0x00a5_30a0);
            e.mem.set_u32(active + 0xc, 1);
        }
    }
    e.mem.set_u32(c + 0x48, last_scaled);
    e.mem.set_u8(c + 0x4c, last_active as u8);
    c
}

#[test]
fn particles_emitter_update() {
    // The flags (active, inactive, active with 0x20, with the cycle bits); the last time ("no time",
    // one, above the time: both of those reset the last scaled time); the interpolators' kind (bit 0 the birth rate posed, bit 1 the active one
    // posed, bit 2 the birth rate a blend, bit 3 the last birth rate the same, bit 4 the classes' own
    // bodies, bit 5 the active one a blend); the keys (bit 0 the
    // posed value, the rest the pattern); the last scaled time (0.9: wrapped past the time, "no time",
    // 0.1); the last active state; the time and the target's time. The plain case is a keyed walk that
    // wrapped, so each input varies from there.
    for base in BY_THREAD_DISPATCH_TRANSLATED {
        Diff::new(entry!(0x00c1_c630, emitter_ctlr::update(Ptr<_>, Ptr<_>)))
            .emission(base)
            .inputs(&inputs(&[
                &[
                    Input::Of(&[0x08, 0, 0x28, 0x0e]),
                    Input::Of(&[NO_TIME, ONE, TEN]),
                    Input::Of(&[0, 1, 2, 3, 4, 6, 8, 10, 16, 19, 32, 34]),
                    Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
                    Input::Of(&[0x3f66_6666, NO_TIME, 0x3dcc_cccd]),
                    Input::Flag,
                ],
                &[Input::F32Swept(0x3f00_0000), Input::F32Swept(TWO)],
                &P3,
            ]))
            .max_cases(320)
            .setup(|e, case| {
                emission_stand_ins(e, &[3, 16000, 32767]);
                let c = emitter_controller(
                    e,
                    case,
                    case.word(0),
                    case.word(1),
                    case.word(2),
                    case.word(3),
                    case.word(4),
                    case.word(5),
                );
                let time = block(e, 0xc, &[bits(case, 6), 1, 0]);
                vec![c, time]
            })
            .run()
            .assert_same();
    }
    // Rounding: the emitter's life span 1 against the time 1.5 less a last time just below 0.5 (the
    // difference rounded to a float is 1, at 53 bits just above): only on the other threads' word does
    // the last time jump to the time.
    for base in ROUNDING_DISPATCH_TRANSLATED {
        Diff::new(entry!(0x00c1_c630, emitter_ctlr::update(Ptr<_>, Ptr<_>)))
            .emission(base)
            .inputs(&inputs(&[
                &FIXED,
                &FIXED,
                &[Input::F32Swept(0x3fc0_0000), Input::F32Swept(TWO)],
                &FIXED,
            ]))
            .setup(|e, case| {
                emission_stand_ins(e, &[3]);
                let c = emitter_controller(e, case, 0x08, 0x3eff_ffff, 3, 1, NO_TIME, 0);
                let emitter = e.mem.u32(c + 0x3c);
                e.mem.set_u32(emitter + 0x48, ONE);
                let time = block(e, 0xc, &[0x3fc0_0000, 1, 0]);
                vec![c, time]
            })
            .run()
            .assert_same();
    }
}

/// The keyed walk over the emitter-active keys, every pattern from a last scaled time before the time
/// (0.1) and after it (0.9: wrapped, the key range added to the emit time), the last state on or
/// off, the birth rate keyed, posed or a blend: each active stretch emitted.
#[test]
fn particles_emitter_update_keyed_walk() {
    for base in BY_THREAD_DISPATCH_TRANSLATED {
        Diff::new(entry!(0x00c1_c630, emitter_ctlr::update(Ptr<_>, Ptr<_>)))
            .emission(base)
            .inputs(&inputs(&[
                &[
                    Input::Of(&[0, 2, 4, 6]),
                    Input::Of(&[0x3dcc_cccd, 0x3f66_6666]),
                    Input::Flag,
                    Input::Of(&[0, 1, 4]),
                ],
                // Two floats the world does not read (the controller's times are at 6 and 7).
                &[Input::F32Swept(ONE), Input::F32Swept(ONE)],
                &[Input::F32Swept(0x3f00_0000), Input::F32Swept(TWO)],
                &P3,
            ]))
            .max_cases(96)
            .setup(|e, case| {
                emission_stand_ins(e, &[3]);
                let c = emitter_controller(
                    e,
                    case,
                    0x08,
                    NO_TIME,
                    case.word(3),
                    case.word(0),
                    case.word(1),
                    case.word(2),
                );
                let time = block(e, 0xc, &[bits(case, 6), 1, 0]);
                vec![c, time]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn particles_bool_ctlr_update() {
    // The flags (inactive, active, 0x20); the interpolator (none, its "active" answer 0 or 1); its value
    // (off, on); the target setter the native one or a stand-in; the modifier's active byte.
    Diff::new(entry!(
        0x00c3_2cb0,
        emitter_ctlr::bool_ctlr_update(Ptr<_>, Ptr<_>)
    ))
    .emission(other_threads)
    .inputs(&[
        Input::Of(&[0, 0x08, 0x28]),
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        emission_stand_ins(e, &[]);
        let c = object(e, 0x40);
        set_answer(e, c, ONE);
        e.mem.set_u16(c + 8, case.word(0) as u16);
        e.mem.set_u32(c + 0x20, ONE);
        e.mem.set_u32(c + 0x28, HALF);
        e.mem.set_u32(c + 0x2c, 0x77);
        if case.word(1) != 0 {
            let i = interpolator(e, 0);
            e.mem.set_u8(i + 0x5c, (case.word(1) - 1) as u8);
            e.mem.set_u8(i + 0x50, case.word(2) as u8);
            e.mem.set_u32(c + 0x34, i);
        }
        if case.word(3) != 0 {
            set_slot(e, c, 0xf4, SET_TARGET_BOOL);
        }
        let m = modifier(e, 0x40, 0);
        e.mem.set_u8(m + 0x14, case.word(4) as u8);
        e.mem.set_u32(c + 0x3c, m);
        let time = block(e, 0xc, &[ONE, 1, 0]);
        vec![c, time]
    })
    .run()
    .assert_same();
}

#[test]
fn particles_set_target_bool() {
    // The modifier's active byte; the value word (its low byte 0 or 1, the rest set or not).
    Diff::new(entry!(
        0x00c2_9d60,
        emitter_ctlr::set_target_bool(Ptr<_>, u32)
    ))
    .emission(other_threads)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 0x1234_5600, 0x1234_5601])])
    .setup(|e, case| {
        emission_stand_ins(e, &[]);
        let c = object(e, 0x40);
        let m = modifier(e, 0x40, 0);
        e.mem.set_u8(m + 0x14, case.word(0) as u8);
        e.mem.set_u32(c + 0x3c, m);
        vec![c, case.word(1)]
    })
    .run()
    .assert_same();
}

// ---- The emitters ----

/// An emitter (0x88 bytes) on a particle system with `count` live particles of 4: its speed, angles,
/// colour, radius, life span and scale from the case's floats at `f`; its placement slot (+0xa8)
/// `place` (0: a stand-in); the system's modifiers: a rotation modifier (when `rotation`) and a plain
/// one with the empty `Initialize`.
fn emitter(e: &mut Engine, case: &Case, count: u32, place: u32, rotation: bool, f: usize) -> u32 {
    let d = particle_data(e, case, count, 4, f);
    e.mem.set_u8(d + 0x6c, 3);
    let t = e.mem.alloc(4);
    e.mem.set_u32(d + 0x64, t);
    set_slot(e, d, 0xa8, ADD_PARTICLE);
    let plain = modifier(e, 0x40, 0);
    set_slot(e, plain, 0x90, NOTHING);
    let mut modifiers = vec![plain];
    if rotation {
        let r = modifier(e, 0x38, 0);
        set_slot(e, r, 0x90, ROTATION_INIT);
        words(e, r + 0x18, &[ONE, HALF, QUARTER, TWO, ONE, 0, 0]);
        e.mem.set_u8(r + 0x34, 1);
        e.mem.set_u8(r + 0x35, 1);
        modifiers.push(r);
    }
    let s = particle_system(e, case, d, &modifiers, f);
    for m in modifiers {
        e.mem.set_u32(m + 0x10, s);
    }
    let em = object(e, 0x88);
    e.mem.set_u32(em + 0x10, s);
    words(
        e,
        em + 0x18,
        &[
            bits(case, f),
            HALF,
            bits(case, f + 1),
            QUARTER,
            bits(case, f + 2),
            HALF,
            0x1001,
            0x1002,
            0x1003,
            0x1004,
            ONE,
            QUARTER,
            TWO,
            HALF,
            ONE,
        ],
    );
    if place != 0 {
        set_slot(e, em, 0xa8, place);
    }
    em
}

#[test]
fn particles_emit_particles() {
    // The count asked for (0, 1, 3); the live particles (0, 3: the data fills at 4); the ages (one
    // above every life span, one below); the placement a stand-in, a box (the volume emitter's) or
    // the mesh emitter's (one geometry); a rotation modifier or not; `rand`'s values; the emitter's
    // floats.
    for base in EMISSION_BY_THREAD {
        Diff::new(entry!(
            0x00c2_20c0,
            emitters::emit_particles(Ptr<_>, f32, u32, Ptr<_>)
        ))
        .emission(base)
        .inputs(&inputs(&[
            &[
                Input::Of(&[0, 1, 3]),
                Input::Of(&[0, 3]),
                Input::Of(&[0, TEN]),
                Input::Of(&[0, 1, 2]),
                Input::Flag,
                Input::Of(&[0, 1, 2]),
            ],
            &P3,
        ]))
        .max_cases(256)
        .setup(|e, case| {
            let rands: &[u32] = match case.word(5) {
                0 => &[0, 32767, 16383, 7, 100],
                1 => &[32767],
                _ => &[12345, 1, 30000, 2],
            };
            emission_stand_ins(e, rands);
            let place = [0, VOLUME_PLACE, MESH_PLACE][case.word(3) as usize];
            let em = emitter(e, case, case.word(1), place, case.word(4) != 0, 6);
            if place == VOLUME_PLACE {
                set_slot(e, em, 0xb0, BOX_PLACE);
                words(e, em + 0x58, &[ONE, TWO, HALF]);
            } else if place == MESH_PLACE {
                // One geometry, no skinned data, the face emission (1), velocity along the normal.
                let g = geometry(e, case, true, false, 0, 6);
                let geometries = block(e, 8, &[g, 0]);
                e.mem.set_u32(em + 0x58, geometries);
                e.mem.set_u16(em + 0x60, 1);
                e.mem.set_u32(em + 0x68, 0);
                e.mem.set_u16(em + 0x70, 0);
                e.mem.set_u32(em + 0x74, 0);
                e.mem.set_u32(em + 0x78, 1);
                words(e, em + 0x7c, &[0, ONE, 0]);
            }
            let ages = block(e, 0xc, &[QUARTER, case.word(2), HALF]);
            vec![em, ONE, case.word(0), ages]
        })
        .run()
        .assert_same();
    }
    // Fixed cases bit for bit on both words (no float sweep): the life span, the radius and the
    // direction from fractions and variations that carry low bits (a variation of 1 + 2^-23, `rand`
    // 16384 for every draw: 2 * 16384 / 32767 - 1 is 2^-15 at 24 bits and about 3.0518509e-5 at 53,
    // so the declination, planar angle and radius part between the words), the age 0.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x00c2_20c0,
            emitters::emit_particles(Ptr<_>, f32, u32, Ptr<_>)
        ))
        .emission(base)
        .inputs(&FIXED)
        .setup(|e, case| {
            emission_stand_ins(e, &[16384; 16]);
            let em = emitter(e, case, 0, 0, false, 0);
            e.mem.set_u32(em + 0x4c, 0x3f80_0001);
            e.mem.set_u32(em + 0x48, 0x3dcc_cccd);
            let ages = block(e, 4, &[0]);
            vec![em, ONE, 1, ages]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn particles_initialize_new_particle() {
    // The modifiers (none, the empty one, the rotation one, a stand-in, all three); the index word.
    for base in EMISSION_BY_THREAD {
        Diff::new(entry!(
            0x00c1_aee0,
            emitters::initialize_new_particle(Ptr<_>, u32)
        ))
        .emission(base)
        .inputs(&inputs(&[
            &[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 2])],
            &P3,
        ]))
        .max_cases(96)
        .setup(|e, case| {
            emission_stand_ins(e, &[100, 20000]);
            let d = particle_data(e, case, 3, 3, 2);
            let axes = e.mem.alloc(0x30);
            e.mem.set_u32(d + 0x60, axes);
            let s = particle_system(e, case, d, &[], 2);
            let mut list = Vec::new();
            let make = |e: &mut Engine, slot: u32| {
                let m = modifier(e, 0x38, s);
                if slot != 0 {
                    set_slot(e, m, 0x90, slot);
                }
                m
            };
            match case.word(0) {
                1 => list.push(make(e, NOTHING)),
                2 => list.push(make(e, ROTATION_INIT)),
                3 => list.push(make(e, 0)),
                4 => {
                    list.push(make(e, NOTHING));
                    list.push(make(e, ROTATION_INIT));
                    list.push(make(e, 0));
                }
                _ => {}
            }
            set_modifiers(e, s, &list);
            vec![s, case.word(1)]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn particles_rotation_initialize() {
    // Rotation axes or none; a random initial axis or the given one; rotation angles or none; the
    // random speed sign; `rand`'s values (0.5 itself, above it, below it); the index word (its high
    // half set); the modifier's floats.
    for base in EMISSION_BY_THREAD {
        Diff::new(entry!(
            0x00c2_07a0,
            emitters::rotation_initialize(Ptr<_>, Ptr<_>, u32)
        ))
        .emission(base)
        .inputs(&inputs(&[
            &[
                Input::Flag,
                Input::Flag,
                Input::Flag,
                Input::Flag,
                Input::Of(&[0, 1, 2]),
                Input::Of(&[1, 0x0001_0002]),
            ],
            &P3,
        ]))
        .max_cases(256)
        .setup(|e, case| {
            let rands: &[u32] = match case.word(4) {
                0 => &[16383, 32767, 0, 16384, 16383],
                1 => &[30000, 5, 32767, 1, 20000],
                _ => &[1, 2, 3, 4, 5],
            };
            emission_stand_ins(e, rands);
            let d = particle_data(e, case, 3, 3, 6);
            if case.word(0) != 0 {
                let axes = e.mem.alloc(0x30);
                e.mem.set_u32(d + 0x60, axes);
            }
            if case.word(2) == 0 {
                e.mem.set_u32(d + 0x5c, 0);
            }
            let m = modifier(e, 0x38, 0);
            words(
                e,
                m + 0x18,
                &[bits(case, 6), HALF, bits(case, 7), bits(case, 8)],
            );
            words(e, m + 0x28, &[ONE, 0x7f80_0001, HALF]);
            e.mem.set_u8(m + 0x34, case.word(1) as u8);
            e.mem.set_u8(m + 0x35, case.word(3) as u8);
            vec![m, d, case.word(5)]
        })
        .run()
        .assert_same();
    }
    // Fixed cases bit for bit on both words (no float sweep): θ = fraction * π (the double π) with a
    // fraction near 1/3 (`rand` 10923), and the angle's and speed's variation products (1 + 2^-23) *
    // (2 * 16384 / 32767 - 1) added to 1.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x00c2_07a0,
            emitters::rotation_initialize(Ptr<_>, Ptr<_>, u32)
        ))
        .emission(base)
        .inputs(&FIXED)
        .setup(|e, case| {
            emission_stand_ins(e, &[10923, 16384, 16384, 16384, 1]);
            let d = particle_data(e, case, 1, 1, 0);
            let axes = e.mem.alloc(0xc);
            e.mem.set_u32(d + 0x60, axes);
            let m = modifier(e, 0x38, 0);
            words(e, m + 0x18, &[ONE, 0x3f80_0001, ONE, 0x3f80_0001]);
            e.mem.set_u8(m + 0x34, 1);
            vec![m, d, 0]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn particles_volume_position_velocity() {
    // The emitter object (none, one); the shape's slot (a stand-in, the box, the sphere, the cylinder);
    // the system's and the object's transforms from the case's floats.
    for base in EMISSION_BY_THREAD {
        Diff::new(entry!(
            0x00c3_1cf0,
            emitters::volume_position_velocity(Ptr<_>, Ptr<_>, Ptr<_>)
        ))
        .emission(base)
        .inputs(&inputs(&[&[Input::Flag, Input::Of(&[0, 1, 2, 3])], &P3]))
        .max_cases(96)
        .setup(|e, case| {
            emission_stand_ins(e, &[100, 20000, 32767, 0]);
            let d = particle_data(e, case, 1, 1, 2);
            let s = particle_system(e, case, d, &[], 2);
            let v = object(e, 0x64);
            e.mem.set_u32(v + 0x10, s);
            if case.word(0) != 0 {
                let o = object(e, 0xc0);
                transform_at(e, o + 0x68, case, 3);
                e.mem.set_u32(v + 0x54, o);
            }
            match case.word(1) {
                1 => set_slot(e, v, 0xb0, BOX_PLACE),
                2 => set_slot(e, v, 0xb0, SPHERE_PLACE),
                3 => set_slot(e, v, 0xb0, CYLINDER_PLACE),
                _ => {}
            }
            words(e, v + 0x58, &[ONE, TWO, HALF]);
            let position = block(e, 0xc, &[ONE, TWO, HALF]);
            let info = block(e, 0x1c, &[HALF, ONE, MINUS_ONE, 0, 0, 0, 0]);
            vec![v, position, info]
        })
        .run()
        .assert_same();
    }
}

/// The shapes' common world: a shape emitter with its sizes from the case at 0 and 1, a transform
/// from the case at 2, a position and a velocity from the case.
fn shape_words(e: &mut Engine, case: &Case, rands: &[u32]) -> Vec<u32> {
    emission_stand_ins(e, rands);
    let v = object(e, 0x64);
    words(e, v + 0x58, &[bits(case, 0), bits(case, 1), HALF]);
    let t = e.mem.alloc(0x34);
    transform_at(e, t, case, 2);
    let position = block(e, 0xc, &[ONE, TWO, HALF]);
    let velocity = block(e, 0xc, &[bits(case, 3), ONE, MINUS_ONE]);
    vec![v, t, position, velocity]
}

/// The shapes' inputs: the sizes, the transform's scale and entry, the velocity's x; `rand`'s set.
fn shape_inputs() -> Vec<Input> {
    vec![
        Input::F32,
        Input::F32Swept(TWO),
        Input::F32Swept(ONE),
        Input::F32Swept(HALF),
        Input::Of(&[0, 1, 2]),
    ]
}

/// `rand`'s values for a shape case.
fn shape_rands(case: &Case) -> &'static [u32] {
    match case.word(4) {
        0 => &[0, 32767, 16383],
        1 => &[12345, 30001, 7],
        _ => &[16384, 1, 32766],
    }
}

#[test]
fn particles_box_position_velocity() {
    for base in EMISSION_BY_THREAD {
        Diff::new(entry!(
            0x00c2_01d0,
            emitters::box_position_velocity(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>)
        ))
        .emission(base)
        .inputs(&shape_inputs())
        .max_cases(96)
        .setup(|e, case| shape_words(e, case, shape_rands(case)))
        .run()
        .assert_same();
    }
}

#[test]
fn particles_sphere_position_velocity() {
    for base in EMISSION_BY_THREAD {
        Diff::new(entry!(
            0x00c1_fe20,
            emitters::sphere_position_velocity(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>)
        ))
        .emission(base)
        .inputs(&shape_inputs())
        .max_cases(96)
        .setup(|e, case| shape_words(e, case, shape_rands(case)))
        .run()
        .assert_same();
    }
}

#[test]
fn particles_cylinder_position_velocity() {
    for base in EMISSION_BY_THREAD {
        Diff::new(entry!(
            0x00c1_fa50,
            emitters::cylinder_position_velocity(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>)
        ))
        .emission(base)
        .inputs(&shape_inputs())
        .max_cases(96)
        .setup(|e, case| shape_words(e, case, shape_rands(case)))
        .run()
        .assert_same();
    }
}

// ---- The mesh emitter ----

/// A geometry (0xe0 bytes) with model data: four vertices and normals from the case's floats at
/// `f`, the triangles (each three corners) the data's stand-in slots answer, a world transform;
/// triangle based by `based`; its `GetRTTI` the lines record when `lines`. The data's triangle count
/// and corners slots the stand-ins or the strips data's own (`strips` 1, or 2 with the dynamic data's
/// count).
fn geometry(e: &mut Engine, case: &Case, based: bool, lines: bool, strips: u32, f: usize) -> u32 {
    let g = object_of(e, 0xe0, if lines { LINES_RTTI } else { 0 });
    set_slot(e, g, 0x1c, TRIANGLE_BASED_FN);
    e.mem.set_u8(g + 0xd0, u8::from(based));
    transform_at(e, g + 0x68, case, f);
    let d = object(e, 0x80);
    e.mem.set_u16(d + 8, 4);
    let vertices = e.mem.alloc(0x30);
    let normals = e.mem.alloc(0x30);
    let table = [
        ONE,
        HALF,
        MINUS_ONE,
        TWO,
        THIRD,
        0,
        TEN,
        QUARTER,
        0x3fc0_0000,
    ];
    for i in 0..12u32 {
        let pick = |k: u32| {
            if k % 4 == 0 {
                bits(case, f + (k as usize / 4) % 3)
            } else {
                table[(k as usize * 5) % table.len()]
            }
        };
        e.mem.set_u32(vertices + 4 * i, pick(i));
        e.mem.set_u32(normals + 4 * i, pick(i + 3));
    }
    e.mem.set_u32(d + 0x20, vertices);
    e.mem.set_u32(d + 0x24, normals);
    // Triangles: (1, 1, 2) repeats a corner, (0, 1, 2), (1, 2, 3), (3, 3, 3).
    let corners = e.mem.alloc(0x20);
    for (i, c) in (0u32..).zip([1u16, 1, 2, 0, 1, 2, 1, 2, 3, 3, 3, 3]) {
        e.mem.set_u16(corners + 2 * i, c);
    }
    e.mem.set_u32(d + 0x58, 4);
    e.mem.set_u32(d + 0x5c, corners);
    if strips != 0 {
        // The triangle count: the strips data's (00a75f20), or the dynamic data's (00a923b0, its active
        // count +0x52).
        let count = if strips == 2 {
            0x00a9_23b0
        } else {
            0x00a7_5f20
        };
        set_slot(e, d, 0xa8, count);
        e.mem.set_u16(d + 0x40, 3);
        e.mem.set_u16(d + 0x52, 2);
        set_slot(e, d, 0xac, STRIP_TRIANGLE);
        let lengths = block(e, 4, &[0x0000_0005]);
        let list = e.mem.alloc(0x10);
        for (i, c) in (0u32..).zip([0u16, 1, 2, 3, 3]) {
            e.mem.set_u16(list + 2 * i, c);
        }
        e.mem.set_u32(d + 0x48, lengths);
        e.mem.set_u32(d + 0x4c, list);
    } else {
        set_slot(e, d, 0xa8, TRIANGLE_COUNT_FN);
        set_slot(e, d, 0xac, TRIANGLE_FN);
    }
    e.mem.set_u32(g + 0xb8, d);
    g
}

/// A mesh emitter (0x88 bytes) on a particle system: its speed, initial velocity type, emission
/// type, emit axis; its geometries and skinned data set by the callers.
fn mesh_emitter(e: &mut Engine, case: &Case, velocity_type: u32, emission: u32, f: usize) -> u32 {
    let d = particle_data(e, case, 1, 1, f);
    let s = particle_system(e, case, d, &[], f);
    let m = object(e, 0x88);
    e.mem.set_u32(m + 0x10, s);
    e.mem.set_u32(m + 0x18, TWO);
    e.mem.set_u32(m + 0x1c, HALF);
    e.mem.set_u32(m + 0x74, velocity_type);
    e.mem.set_u32(m + 0x78, emission);
    words(e, m + 0x7c, &[0, ONE, 0]);
    m
}

/// A position and a velocity block.
fn position_velocity(e: &mut Engine, case: &Case, f: usize) -> (u32, u32) {
    let position = block(e, 0xc, &[ONE, TWO, HALF]);
    let velocity = block(e, 0xc, &[bits(case, f), 0x4040_0000, 0x4080_0000]);
    (position, velocity)
}

#[test]
fn particles_mesh_position_velocity() {
    // The geometries (none, one, two with the second null); the emission type (vertex, face, edge,
    // area face, area edge); skinned (a skin instance with skinned data, its partition set or not);
    // `rand`'s pick.
    for base in EMISSION_BY_THREAD {
        Diff::new(entry!(
            0x00c1_f5f0,
            mesh_emitter::position_velocity(Ptr<_>, Ptr<_>, Ptr<_>)
        ))
        .emission(base)
        .inputs(&inputs(&[
            &[
                Input::Of(&[0, 1, 2]),
                Input::Of(&[0, 1, 2, 3, 4]),
                Input::Of(&[0, 1, 2]),
                Input::Of(&[0, 32767, 20000]),
            ],
            &P3,
        ]))
        .max_cases(256)
        .setup(|e, case| {
            emission_stand_ins(e, &[case.word(3), 1, 2, 3, 4, 5, 6, 7]);
            let m = mesh_emitter(e, case, 0, case.word(1), 4);
            let g = geometry(e, case, true, false, 0, 4);
            let count = case.word(0);
            let geometries = block(e, 8, &[g, 0]);
            e.mem.set_u32(m + 0x58, geometries);
            e.mem.set_u16(m + 0x60, count as u16);
            if case.word(2) != 0 {
                let skin = object(e, 0x40);
                e.mem.set_u32(g + 0xbc, skin);
                let skin_data = block(e, 0x48, &[0; 18]);
                e.mem.set_u32(skin_data + 0x44, 2);
                e.mem.set_u32(skin + 8, skin_data);
                let skinned = object(e, 0x10);
                if case.word(2) == 2 {
                    e.mem.set_u32(skinned + 8, 0x77);
                }
                let skinned_items = block(e, 8, &[skinned, 0]);
                e.mem.set_u32(m + 0x68, skinned_items);
                e.mem.set_u16(m + 0x70, 1);
            }
            let (p, v) = position_velocity(e, case, 4);
            vec![m, p, v]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
    }
}

#[test]
fn particles_face_emit() {
    // The geometry (none, triangle based, lines, another class); the data's triangle slots stand-ins
    // or the strips data's (its count the strips data's or the dynamic data's); vertices or none;
    // normals or none; the initial velocity type (0, 1); the emission type (1, 3); `rand`'s first
    // value (the triangle).
    for base in EMISSION_BY_THREAD {
        Diff::new(entry!(
            0x00c1_eb20,
            mesh_emitter::face_emit(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> bool
        ))
        .emission(base)
        .inputs(&inputs(&[
            &[
                Input::Of(&[0, 1, 2, 3]),
                Input::Of(&[1, 0, 2]),
                Input::Of(&[0, 1, 2]),
                Input::Of(&[0, 1, 2]),
                Input::Of(&[1, 3]),
                Input::Of(&[0, 1, 2, 3]),
            ],
            &P3,
        ]))
        .max_cases(256)
        .setup(|e, case| {
            emission_stand_ins(e, &[case.word(5), 16384, 9000, 3, 5, 7, 11, 13]);
            let m = mesh_emitter(e, case, case.word(3) & 1, case.word(4), 6);
            let g = match case.word(0) {
                0 => 0,
                1 => geometry(e, case, true, false, case.word(1), 6),
                2 => geometry(e, case, false, true, 0, 6),
                _ => geometry(e, case, false, false, 0, 6),
            };
            if g != 0 {
                let d = e.mem.u32(g + 0xb8);
                match case.word(2) {
                    1 => e.mem.set_u32(d + 0x24, 0),
                    2 => e.mem.set_u32(d + 0x20, 0),
                    _ => {}
                }
            }
            let (p, v) = position_velocity(e, case, 6);
            vec![m, g, p, v]
        })
        .run()
        .assert_same();
    }
    // Rounding: the corners' centroid times the double 1/3, and the area point's steps: the corners
    // 1 + 2^-23 carry low bits.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(
            0x00c1_eb20,
            mesh_emitter::face_emit(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> bool
        ))
        .emission(base)
        .inputs(&FIXED)
        .setup(|e, case| {
            emission_stand_ins(e, &[1, 10923, 21845]);
            let m = mesh_emitter(e, case, 0, 3, 0);
            let g = geometry(e, case, true, false, 0, 0);
            let d = e.mem.u32(g + 0xb8);
            let vertices = e.mem.u32(d + 0x20);
            words(
                e,
                vertices,
                &[
                    0x3f80_0001,
                    0x4000_0001,
                    0x3f80_0003,
                    0x4040_0001,
                    0x3f80_0001,
                    0x3fc0_0001,
                    0x3f80_0005,
                    0x4000_0003,
                    0x4080_0001,
                    0x3f80_0007,
                    0x3f00_0001,
                    0x3e80_0001,
                ],
            );
            let (p, v) = position_velocity(e, case, 0);
            vec![m, g, p, v]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn particles_vertex_emit() {
    // `rand`'s value (the vertex); vertices or none; normals or none; the initial velocity type.
    for base in EMISSION_BY_THREAD {
        Diff::new(entry!(
            0x00c1_d9e0,
            mesh_emitter::vertex_emit(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> bool
        ))
        .emission(base)
        .inputs(&inputs(&[
            &[
                Input::Of(&[0, 5, 32767]),
                Input::Of(&[0, 1, 2]),
                Input::Flag,
            ],
            &P3,
        ]))
        .max_cases(128)
        .setup(|e, case| {
            emission_stand_ins(e, &[case.word(0), 3, 7, 9]);
            let m = mesh_emitter(e, case, case.word(2), 0, 3);
            let g = geometry(e, case, true, false, 0, 3);
            let d = e.mem.u32(g + 0xb8);
            match case.word(1) {
                1 => e.mem.set_u32(d + 0x20, 0),
                // Without normals the exe still reads the normal at the vertex's offset from 0: a
                // mapped page there.
                2 => {
                    e.map(0, 0x1000);
                    e.mem.set_u32(d + 0x24, 0);
                }
                _ => {}
            }
            let (p, v) = position_velocity(e, case, 3);
            vec![m, g, p, v]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn particles_edge_emit() {
    // The geometry (none, triangle based, lines, another class); the data's slots stand-ins or the
    // strips data's; vertices or none; normals or none; the initial velocity type; the emission type
    // (2, 4); `rand`'s values (the triangle, the edge, the fraction).
    for base in EMISSION_BY_THREAD {
        Diff::new(entry!(
            0x00c1_dae0,
            mesh_emitter::edge_emit(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> bool
        ))
        .emission(base)
        .inputs(&inputs(&[
            &[
                Input::Of(&[0, 1, 2, 3]),
                Input::Flag,
                Input::Of(&[0, 1, 2]),
                Input::Flag,
                Input::Of(&[2, 4]),
                Input::Of(&[0, 1, 2]),
            ],
            &P3,
        ]))
        .max_cases(256)
        .setup(|e, case| {
            let rands: &[u32] = match case.word(5) {
                0 => &[0, 0, 16384, 5],
                1 => &[1, 1, 32767, 9],
                _ => &[3, 2, 100, 30000],
            };
            emission_stand_ins(e, rands);
            let m = mesh_emitter(e, case, case.word(3), case.word(4), 6);
            let g = match case.word(0) {
                0 => 0,
                1 => geometry(e, case, true, false, case.word(1), 6),
                2 => geometry(e, case, false, true, 0, 6),
                _ => geometry(e, case, false, false, 0, 6),
            };
            if g != 0 {
                let d = e.mem.u32(g + 0xb8);
                match case.word(2) {
                    1 => e.mem.set_u32(d + 0x24, 0),
                    2 => e.mem.set_u32(d + 0x20, 0),
                    _ => {}
                }
            }
            let (p, v) = position_velocity(e, case, 6);
            vec![m, g, p, v]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn particles_into_system() {
    // A geometry or none; the initial velocity type (0 turned, 1 random, 2 the axis, 3 left); the
    // transforms from the case's floats; `rand`'s values.
    for base in EMISSION_BY_THREAD {
        Diff::new(entry!(
            0x00c1_cf50,
            mesh_emitter::into_system(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>)
        ))
        .emission(base)
        .inputs(&inputs(&[&[Input::Flag, Input::Of(&[0, 1, 2, 3])], &P3]))
        .max_cases(128)
        .setup(|e, case| {
            emission_stand_ins(e, &[0, 32767, 16383, 100, 20000]);
            let m = mesh_emitter(e, case, case.word(1), 0, 2);
            let g = if case.word(0) != 0 {
                geometry(e, case, true, false, 0, 2)
            } else {
                0
            };
            let (p, v) = position_velocity(e, case, 4);
            vec![m, g, p, v]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn particles_fast_sqrt() {
    // Every operand class, and swept floats.
    for base in EMISSION_BY_THREAD {
        Diff::new(entry!(0x00c1_ced0, mesh_emitter::fast_sqrt(f32) -> f32))
            .emission(base)
            .inputs(&[Input::F32])
            .setup(|e, case| {
                emission_stand_ins(e, &[]);
                vec![bits(case, 0)]
            })
            .run()
            .assert_same();
    }
    // Rounding: 0.5 * x * y * y held in a register, for x a float with low bits.
    for base in ROUNDING_BY_THREAD {
        Diff::new(entry!(0x00c1_ced0, mesh_emitter::fast_sqrt(f32) -> f32))
            .emission(base)
            .inputs(&[Input::Of(&[
                0x3f80_0001,
                0x4049_0fdb,
                0x3eaa_aaab,
                0x4120_0003,
            ])])
            .setup(|e, case| {
                emission_stand_ins(e, &[]);
                vec![case.word(0)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn particles_skinned_refresh() {
    // A geometry or none; triangle based; a skin instance; its partition set; skin data; its bones
    // (2, 6); the allocation and the maker's answer.
    Diff::new(entry!(
        0x00c1_d170,
        mesh_emitter::skinned_refresh(Ptr<_>, Ptr<_>) -> bool
    ))
    .emission(other_threads)
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Of(&[2, 6]),
        Input::Flag,
    ])
    .setup(|e, case| {
        emission_stand_ins(e, &[]);
        e.mem.set_u32(HANDOFF_OBJECT_WORD, case.word(6));
        let this = object(e, 0x10);
        let g = if case.word(0) != 0 {
            let g = object(e, 0xc0);
            set_slot(e, g, 0x1c, TRIANGLE_BASED_FN);
            e.mem.set_u8(g + 0xd0, case.word(1) as u8);
            if case.word(2) != 0 {
                let skin = object(e, 0x20);
                if case.word(3) != 0 {
                    let partition = object(e, 0x10);
                    e.mem.set_u32(skin + 0xc, partition);
                }
                if case.word(4) != 0 {
                    let sd = e.mem.alloc(0x48);
                    e.mem.set_u32(sd + 0x44, case.word(5));
                    e.mem.set_u32(skin + 8, sd);
                }
                e.mem.set_u32(g + 0xbc, skin);
            }
            g
        } else {
            0
        };
        vec![this, g]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

// ---- The guard ----

/// The bodies the emission answers in place when a slot holds them, with their sizes in bytes
/// (Ghidra's): this family's, the empty `Initialize` (`00d070a0`) and the triangle counts.
const DIRECT_BODIES: [(u32, u32); 28] = [
    (0x00c2_4d20, 0x78),
    (0x00ee_8990, 0x3),
    (0x00c2_4e90, 0x6),
    (0x00c1_c2f0, 0x6),
    (0x00c2_9d40, 0x6),
    (0x00c2_71c0, 0xcf),
    (0x00c1_c630, 0x839),
    (0x00c3_2cb0, 0x7c),
    (0x00c2_9d60, 0x1f),
    (0x00c2_20c0, 0x2e1),
    (0x00c3_1cf0, 0xb9),
    (0x00c1_f5f0, 0x182),
    (0x00c2_01d0, 0x11e),
    (0x00c1_fe20, 0x179),
    (0x00c1_fa50, 0x141),
    (0x00c2_4ea0, 0x4d),
    (0x00a7_5e40, 0x7a),
    (0x00c2_07a0, 0x1d6),
    (0x00d0_70a0, 0x3),
    (0x00a7_5f20, 0x5),
    // Other families' bodies the emission answers or runs in place: the dynamic strips' triangle
    // count, the interpolators' updates and channel posed, the bool keys (`anim_keys`).
    (0x00a9_23b0, 0x5),
    (0x00a3_c6d0, 0xa6),
    (0x00a4_0810, 0x60),
    (0x00a5_33c0, 0xb6),
    (0x00a5_2d80, 0x17e),
    (0x00a5_6880, 0x60),
    (0x00a5_30a0, 0x1a),
    (0x00a2_9250, 0x212),
];

/// Every member of the family with its size in bytes (Ghidra): a wrap or a site inside any of them
/// shows.
const MEMBER_BODIES: [(u32, u32); 231] = [
    (0x00639b60, 0x81),
    (0x00a2f8b0, 0x5),
    (0x00a67090, 0x29),
    (0x00a75e40, 0x7a),
    (0x00a964c0, 0x140),
    (0x00c1ae40, 0x9b),
    (0x00c1aee0, 0x35),
    (0x00c1b260, 0x13d),
    (0x00c1bb90, 0x25),
    (0x00c1beb0, 0x56),
    (0x00c1bf90, 0x5c),
    (0x00c1c2f0, 0x6),
    (0x00c1c3c0, 0x1ae),
    (0x00c1c630, 0x839),
    (0x00c1ced0, 0x50),
    (0x00c1cf50, 0x21e),
    (0x00c1d170, 0xb5),
    (0x00c1d9e0, 0xfe),
    (0x00c1dae0, 0x3db),
    (0x00c1eb20, 0x529),
    (0x00c1f5f0, 0x182),
    (0x00c1fa50, 0x141),
    (0x00c1fde0, 0x2f),
    (0x00c1fe10, 0x6),
    (0x00c1fe20, 0x179),
    (0x00c1ffa0, 0x44),
    (0x00c1fff0, 0x2b),
    (0x00c20020, 0x20),
    (0x00c20040, 0x3a),
    (0x00c20080, 0x3a),
    (0x00c200c0, 0x8d),
    (0x00c201d0, 0x11e),
    (0x00c205e0, 0x52),
    (0x00c20640, 0x56),
    (0x00c206a0, 0x6),
    (0x00c206b0, 0xe6),
    (0x00c207a0, 0x1d6),
    (0x00c20980, 0x7b),
    (0x00c20a00, 0x52),
    (0x00c20a60, 0x7c),
    (0x00c20ae0, 0x120),
    (0x00c20c00, 0xfa),
    (0x00c20d00, 0x1fc),
    (0x00c21910, 0x2f),
    (0x00c21f00, 0x59),
    (0x00c21f60, 0x6c),
    (0x00c220c0, 0x2e1),
    (0x00c23b20, 0x4e),
    (0x00c23b70, 0x89),
    (0x00c23c00, 0x68),
    (0x00c23c70, 0x68),
    (0x00c23ce0, 0x6),
    (0x00c23d10, 0x97),
    (0x00c23db0, 0x123),
    (0x00c23ee0, 0x90b),
    (0x00c247f0, 0x129),
    (0x00c24920, 0x129),
    (0x00c24a50, 0x240),
    (0x00c24c90, 0x24),
    (0x00c24cc0, 0x5a),
    (0x00c24d20, 0x78),
    (0x00c24e90, 0x6),
    (0x00c24ea0, 0x4d),
    (0x00c25820, 0x29),
    (0x00c25850, 0x1f),
    (0x00c25870, 0x6),
    (0x00c25880, 0x5c),
    (0x00c258e0, 0x49),
    (0x00c25930, 0x58),
    (0x00c25990, 0x5f),
    (0x00c259f0, 0xc7),
    (0x00c25ac0, 0x6d),
    (0x00c25b30, 0xa6),
    (0x00c25be0, 0x59),
    (0x00c25c40, 0x5c),
    (0x00c25ca0, 0x30),
    (0x00c26790, 0x40),
    (0x00c267d0, 0x1c),
    (0x00c26810, 0x6),
    (0x00c26820, 0xf8),
    (0x00c26920, 0x20),
    (0x00c26940, 0x68),
    (0x00c269b0, 0x24b),
    (0x00c26c00, 0x1af),
    (0x00c26de0, 0x277),
    (0x00c27060, 0x86),
    (0x00c270f0, 0x2e),
    (0x00c27120, 0x5),
    (0x00c27130, 0x6),
    (0x00c27140, 0x20),
    (0x00c27160, 0x53),
    (0x00c271c0, 0xcf),
    (0x00c27290, 0x6a),
    (0x00c27300, 0x4a),
    (0x00c27390, 0x2f),
    (0x00c273c0, 0x6),
    (0x00c273d0, 0xe4),
    (0x00c274c0, 0x1b0),
    (0x00c27670, 0x82),
    (0x00c27700, 0x63),
    (0x00c277b0, 0x271),
    (0x00c27a30, 0x8d),
    (0x00c27ae0, 0x60),
    (0x00c27b40, 0x2d5),
    (0x00c27e20, 0x13c),
    (0x00c27f60, 0x102),
    (0x00c28070, 0x4d),
    (0x00c280c0, 0x47),
    (0x00c28110, 0xd7),
    (0x00c281f0, 0x6),
    (0x00c28200, 0x45),
    (0x00c28250, 0x4e),
    (0x00c282a0, 0x2e),
    (0x00c282d0, 0xd7),
    (0x00c283e0, 0x5),
    (0x00c283f0, 0x5),
    (0x00c28400, 0x6),
    (0x00c28410, 0x20),
    (0x00c28430, 0x54),
    (0x00c28490, 0x60),
    (0x00c284f0, 0x26),
    (0x00c28520, 0x4a),
    (0x00c28bc0, 0x99),
    (0x00c29d40, 0x6),
    (0x00c29d60, 0x1f),
    (0x00c2a390, 0x11d),
    (0x00c2d720, 0x158),
    (0x00c2df20, 0x44a),
    (0x00c2e670, 0x474),
    (0x00c2f010, 0x13d),
    (0x00c31b20, 0x16),
    (0x00c31b40, 0x1d),
    (0x00c31b60, 0x20),
    (0x00c31b80, 0x37),
    (0x00c31bc0, 0x6),
    (0x00c31bd0, 0x99),
    (0x00c31c70, 0x20),
    (0x00c31c90, 0x59),
    (0x00c31cf0, 0xb9),
    (0x00c31db0, 0x91),
    (0x00c32cb0, 0x7c),
    (0x00c5c400, 0x32),
    (0x00c5c440, 0x28),
    (0x00c5c470, 0x307),
    (0x00c5c790, 0x2fa),
    (0x00c5ca90, 0x8d),
    (0x00c5cb20, 0x2b),
    (0x00c5cb50, 0x5e),
    (0x00c5cbb0, 0x78),
    (0x00c5cc30, 0x52),
    (0x00c5cc90, 0x19),
    (0x00c5ccb0, 0x26),
    (0x00c5cce0, 0x40),
    (0x00c5cd20, 0x52),
    (0x00c5cd80, 0x86),
    (0x00c5ce10, 0x2e),
    (0x00c5ce40, 0x5e),
    (0x00c5cea0, 0x10),
    (0x00c5e4d0, 0x90),
    (0x00c5e560, 0x31),
    (0x00c5e5a0, 0x7b),
    (0x00c5e620, 0x40),
    (0x00c5e660, 0x84),
    (0x00c5e6f0, 0x2a),
    (0x00c5e720, 0x74),
    (0x00c5e7a0, 0x8d),
    (0x00c5e830, 0x1be),
    (0x00c5e9f0, 0x121),
    (0x00c5ec90, 0x10),
    (0x00c5fd30, 0x1f),
    (0x00c5fd50, 0x1c),
    (0x00c5fd70, 0x22),
    (0x00c5fda0, 0x8d),
    (0x00c5fe30, 0x8d),
    (0x00c5fec0, 0x1d),
    (0x00c5fee0, 0x78),
    (0x00c5ff60, 0x2c),
    (0x00c5ff90, 0x19),
    (0x00c5ffb0, 0x19),
    (0x00c5ffd0, 0x2c),
    (0x00c60000, 0x47),
    (0x00c60050, 0x65),
    (0x00c600c0, 0x2e),
    (0x00c600f0, 0x10),
    (0x00c60240, 0x99),
    (0x00c602e0, 0x388),
    (0x00c60670, 0x8d),
    (0x00c60700, 0xcb),
    (0x00c607d0, 0x78),
    (0x00c60850, 0xb8),
    (0x00c60910, 0x19),
    (0x00c60930, 0x19),
    (0x00c60950, 0xb8),
    (0x00c60a10, 0x10a),
    (0x00c60b20, 0x1e9),
    (0x00c60d10, 0x2e),
    (0x00c60d40, 0x10),
    (0x00c61b10, 0x81),
    (0x00c61ba0, 0x1d),
    (0x00c61bc0, 0x8d),
    (0x00c61c50, 0x6c),
    (0x00c61cc0, 0x1a5),
    (0x00c61e70, 0x72),
    (0x00c61ef0, 0x19),
    (0x00c61f10, 0x19),
    (0x00c61f30, 0x21),
    (0x00c61f60, 0x19),
    (0x00c61f80, 0x19),
    (0x00c61fa0, 0x19),
    (0x00c61fc0, 0xca),
    (0x00c62090, 0xa4),
    (0x00c62140, 0xb6),
    (0x00c62200, 0x182),
    (0x00c62390, 0xdc),
    (0x00c62470, 0x180),
    (0x00c625f0, 0x1e8),
    (0x00c627e0, 0x1e),
    (0x00c62800, 0x8f),
    (0x00c62890, 0x2b),
    (0x00c628c0, 0x2c7),
    (0x00c62b90, 0x130),
    (0x00c62cc0, 0x4b),
    (0x00c62d10, 0x22b),
    (0x00c62f40, 0xe5),
    (0x00c63030, 0x1d6),
    (0x00c63210, 0x46),
    (0x00c63260, 0x79),
    (0x00c632e0, 0x10),
    (0x00c632f0, 0x2e),
    (0x00c63320, 0x10),
    (0x00ee8990, 0x3),
];

/// None of those bodies, nor any function this family has, is one an extender wraps or patches
/// (`all_wraps`, `all_sites`) or one a fix or plugin registers over (`overridable.tsv`): a direct
/// call would skip what the game expects to run.
#[test]
fn particles_direct_bodies_are_not_wrapped() {
    use engine_core::extend::{all_sites, all_wraps};
    let wrapped: Vec<u32> = all_wraps().map(|w| w.addr).collect();
    let sites: Vec<u32> = all_sites().map(|s| s.addr).collect();
    let overridable: Vec<u32> = include_str!("../../../engine-core/data/overridable.tsv")
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .filter_map(|l| u32::from_str_radix(l.split('\t').next().unwrap_or_default(), 16).ok())
        .collect();
    for (a, _) in (particles::PARTICLES.funcs)() {
        assert!(
            MEMBER_BODIES.iter().any(|(b, _)| *b == a),
            "{a:08x} has no size in MEMBER_BODIES"
        );
    }
    for (body, size) in DIRECT_BODIES.into_iter().chain(MEMBER_BODIES) {
        let inside = |x: u32| (body..body + size).contains(&x);
        assert!(!wrapped.iter().any(|&w| inside(w)), "{body:08x} is wrapped");
        assert!(!sites.iter().any(|&s| inside(s)), "{body:08x} holds a site");
        assert!(
            !overridable.iter().any(|&o| inside(o)),
            "{body:08x} is overridable"
        );
    }
}
