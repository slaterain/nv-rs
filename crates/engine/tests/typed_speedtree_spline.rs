//! SpeedTree splines, their cache and the generators they use, against their translations.

use engine as _;

#[path = "speedtree/crt_fixture.rs"]
mod crt_fixture;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input, MAIN_THREAD, OTHER_THREADS};
use engine_core::typed::leaf;
use engine_core::x87;
use engine_typed::speedtree::{idv_random, random, spline, SPEEDTREE};
use engine_typed::{crt::CRT, forms::FORMS};

/// The lock-free family's helpers this file's typed code reaches with `typed_call!`; their own
/// differential tests are in `typed_lockfree.rs`.
const LOCKFREE_HELPERS: &[u32] = &[
    0x0044_ccd0,
    0x0044_cd00,
    0x0044_d580,
    0x0044_d600,
    0x0044_d670,
    0x0044_e010,
    0x0044_e360,
];

const STATE: u32 = 0x011f_9120;
const TABLE: u32 = 0x011f_8f20;
const SEEDED: u32 = 0x011f_8eb8;
const NORMAL_COUNT: u32 = 0x011f_912c;
const NORMAL_VTABLE: u32 = 0x010a_5a2c;
const DENSITY_VTABLE: u32 = 0x0301_0100;
const DENSITY_SLOT: u32 = 0x0301_0200;
const DENSITY_CALLS: u32 = 0x0301_0000;
const DENSITY_LIMIT: u32 = DENSITY_CALLS + 4;
const DENSITY_VALUE: u32 = DENSITY_CALLS + 8;
const CLOCK: u32 = DENSITY_CALLS + 12;
/// The thread data the FLS getter hands back.
const THREAD_DATA: u32 = DENSITY_CALLS + 0x800;
/// The FLS getter `TlsGetValue` answers.
const FLS_GETTER: u32 = 0x0e7f_0000;
const ONEXIT: u32 = 0x00ec_6553;

const ROUNDING_BY_THREAD: [u32; 4] = [
    0x3eaa_aaab, // 1/3 rounded to a float.
    0x3f80_0001, // The first float above 1.
    0x3f59_999a, // 0.85 rounded to a float.
    0x3f99_999a, // 1.2 rounded to a float.
];

const VECTOR_CVEC_CONSTRUCT: u32 = 0x00b3_1270;

const VECTOR_FLOAT_CONSTRUCT: u32 = 0x0044_9fd0;

trait SpeedtreeCases {
    fn speedtree(self) -> Diff;
}

impl SpeedtreeCases for Diff {
    fn speedtree(self) -> Diff {
        // `atof` and `atol` stand in (`spline_world`), so the C runtime's members go by address.
        self.family(&SPEEDTREE)
            .goes_by_address(&(CRT.funcs)().iter().map(|f| f.0).collect::<Vec<_>>())
            .family(&FORMS)
            .family(&leaf::LEAVES)
            // The Forms natives inline these string and allocator members.
            .ignore_calls(&[
                0x0044_a7b0,
                0x0044_a7d0,
                0x0044_a880,
                0x0044_a8c0,
                0x0044_a970,
                0x0044_a9d0,
                0x0044_ab90,
                0x0065_de30,
                0x0065_f7f0,
                0x0068_15c0,
                0x0082_5c00,
                // The CRT sqrt's dispatcher and body, which its native answers in place.
                0x00ed_27c5,
                0x00ec_605d,
            ])
    }
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ret_f(st0: f64) -> Ret {
    Ret {
        st0,
        ..Ret::default()
    }
}

/// `MemoryManager::allocate` (`00aa3e40`), which `operator new` calls: `operator new` itself is
/// native in the CRT family. The size is its second word, after the manager.
fn allocate(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.alloc(a[1].max(4)))
}

fn delete(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.free(a[0]);
    Ret::default()
}

fn density(e: &mut Engine, _: &[u32]) -> Ret {
    let n = e.mem.u32(DENSITY_CALLS);
    e.mem.set_u32(DENSITY_CALLS, n + 1);
    if n < e.mem.u32(DENSITY_LIMIT) {
        ret_f(f64::from(e.mem.f32(DENSITY_VALUE)))
    } else {
        ret_f(0.0)
    }
}

/// What the C runtime's `exp` (a CRT native) reads on its x87 path, `__use_sse2_mathfcns` being
/// clear: the math-error switch, set so a NaN's error is not reported, the Pentium flag (0), the
/// `FXAM` class table, `exp`'s descriptor with its handlers, its range bound and the extended
/// +infinity, as the CRT's own test writes them.
fn exp_world(e: &mut Engine) {
    for page in [0x0126_f000, 0x011c_1000, 0x011c_2000] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(0x0126_fd90, 1);
    e.mem.write(
        0x011c_1d1c,
        &[8, 4, 8, 8, 8, 4, 8, 8, 0, 4, 0xc, 8, 0, 4, 0xc, 8],
    );
    e.mem.set_u64(0x011c_1d14, 1.0f64.to_bits());
    e.mem.set_u64(0x011c_274e, 0xffff_0000_0000_0000);
    e.mem.set_u16(0x011c_2756, 0x400d);
    e.mem.set_u64(0x011c_2730, 0x8000_0000_0000_0000);
    e.mem.set_u16(0x011c_2738, 0x7fff);
    e.mem.write(0x011c_276a, b"\x03exp");
    e.mem.write(0x011c_276a + 0xd, &[1, 0x14]);
    for (k, target) in (0u32..).zip([0x00ed_9301u32, 0x00ed_265d, 0x00ed_2662, 0x00ed_9441]) {
        e.mem.set_u32(0x011c_276a + 0x10 + 4 * k, target);
    }
}

fn random_world(e: &mut Engine) {
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_3000,
        0x0101_6000,
        0x0101_7000,
        0x0102_2000,
        0x0102_4000,
        0x0102_d000,
        0x0102_e000,
        0x0107_d000,
        0x010a_5000,
        0x011c_1000,
        0x011f_8000,
        0x011f_9000,
        0x0127_0000,
        0x0301_0000,
    ] {
        e.map(page, 0x1000);
    }
    for (address, value) in [
        (0x0101_1588, 0.5f64),
        (0x0101_1590, 2.0),
        (0x0101_2060, 0.0),
        (0x0101_2070, 1.0),
        (0x0102_29b8, 1.0 / 2147483648.0),
        (0x0102_40b0, 8.0),
        (0x0102_e430, 128.0),
        (0x010a_5990, 2147483648.0),
        (0x010a_5a78, f64::from_bits(0x3fd9_8845_4000_0000)),
    ] {
        e.set_global(address, value);
    }
    for (address, value) in [
        (0x0101_2054, -1.0f32),
        (0x0101_3ea4, 0.01),
        (0x0101_6248, 0.5),
        (0x0102_d934, 0.02),
        (0x0107_dd24, 2147483648.0),
        (0x010a_58ec, f32::from_bits(0x3daa_aaab)),
    ] {
        e.set_global(address, value);
    }
    e.set_global(0x0127_0a6c, 1u32);
    e.set_global(0x0101_73f0, u32::MAX);
    e.set_global(STATE, 1.0f64);
    e.set_global(CLOCK, 1000i32);
    e.set_global(DENSITY_LIMIT, 55u32);
    e.set_global(DENSITY_VALUE, f32::from_bits(ROUNDING_BY_THREAD[2]));
    e.put_vtable(DENSITY_VTABLE, &[0, 0, 0, DENSITY_SLOT]);
    e.put_vtable(NORMAL_VTABLE, &[0, 0, 0, DENSITY_SLOT]);
    e.register(DENSITY_SLOT, density);
    e.register(0x00aa_3e40, allocate);
    e.register(0x0040_1030, delete);
    crt_fixture::install_clock(e, |e| e.mem.u32(CLOCK));
    exp_world(e);
    // The thread data the C runtime's `fabs` sets `errno` in on a NaN, as `__getptd_noexit` (the
    // crt family's) finds it: the FLS getter in the TLS slot (`TlsGetValue`) hands it back, and
    // `GetLastError` and `SetLastError` keep the last error.
    e.register(0x00fd_f094, |_, _| ret(0));
    e.register(0x00fd_f1dc, |_, _| ret(0));
    e.register(0x00fd_f044, |_, _| ret(FLS_GETTER));
    e.register_double(FLS_GETTER, |_, _| ret(THREAD_DATA));
    for (address, message) in [
        (0x010a_5968, "Random number generator not initialised"),
        (0x010a_5998, "Newran: illegal combination"),
        (0x010a_59b4, "Newran: seed out of range"),
        (0x010a_59f8, "Newran: area too small"),
        (0x010a_5a10, "Newran: area too large"),
    ] {
        e.mem.set_cstr(address, message.as_bytes());
    }
    e.register(0x00ec_78e0, |_, a| ret(a[0]));
    e.register(0x0065_f7a0, |e, a| ret(e.mem.alloc(a[1])));
    e.register(0x0064_df10, |e, a| delete(e, &a[1..]));
    e.register(0x0044_ccd0, |e, a| {
        let bytes = e.mem.bytes(a[2], a[3]);
        e.mem.write(a[0], &bytes);
        ret(a[0])
    });
    e.register(0x00ec_7894, |_, a| panic!("SpeedTree threw {:08x}", a[1]));
}

fn scripted_samples(e: &mut Engine, samples: [f32; 6]) {
    e.set_global(STATE, 1.0f64);
    // Park–Miller's first six shuffle indices from seed 1.
    for (slot, sample) in [0, 96, 68, 6, 86, 49].into_iter().zip(samples) {
        e.set_global(TABLE + 4 * slot, sample);
    }
}

fn generator(e: &mut Engine, ready: bool, densities: [f32; 5]) -> u32 {
    let this: Ptr<random::PosGen> = e.new_object();
    e.set(this, random::PosGen::vtable, DENSITY_VTABLE);
    e.set(this, random::PosGen::NotReady, !ready);
    e.set(this, random::PosGen::xi, 4.0);
    let bounds = e.mem.alloc(20);
    let heights = e.mem.alloc(20);
    for (i, density) in (0u32..).zip(densities) {
        e.mem.set_f32(bounds + 4 * i, i as f32);
        e.mem.set_f32(heights + 4 * i, density);
    }
    e.set(this, random::PosGen::sx, Ptr::new(bounds));
    e.set(this, random::PosGen::sfx, Ptr::new(heights));
    this.addr()
}

#[test]
fn raw_steps_and_wraps_the_integer_state() {
    Diff::new(entry!(0x00b4_3310, random::random_raw() -> f32))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Of(&[0, 1, 127_773, 2_147_483_646])])
        .setup(|e, c| {
            random_world(e);
            e.set_global(STATE, f64::from(c.word(0)));
            args![].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn next_replaces_the_selected_slot_or_throws_without_a_seed() {
    Diff::new(entry!(0x00b4_33a0, random::random_next(Ptr) -> f32))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Of(&[0, 1, 282_475_249])])
        .setup(|e, c| {
            random_world(e);
            scripted_samples(e, [0.25, 0.75, 0.5, 0.0, 0.0, 0.0]);
            e.set_global(STATE, f64::from(c.word(0)));
            args![0u32].to_vec()
        })
        .expect_stops(|c| c.word(0) == 0)
        .run()
        .assert_same();
}

#[test]
fn seed_fills_every_shuffle_slot_and_rejects_out_of_range_values() {
    Diff::new(entry!(0x00b4_3510, random::random_set(f64)))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::F64])
        .setup(|e, c| {
            random_world(e);
            c.words()
        })
        .expect_stops(|c| c.f64(0) <= 0.0 || c.f64(0) >= 1.0)
        .max_calls(600)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_35f0, random::random_set_long(i32)))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Of(&[0, 1, 127_773, i32::MAX as u32, u32::MAX])])
        .setup(|e, c| {
            random_world(e);
            c.words()
        })
        .max_calls(600)
        .run()
        .assert_same();
}

#[test]
fn distribution_build_walks_the_density_at_the_threads_precision() {
    Diff::new(entry!(
        0x00b4_3710,
        random::pos_gen_build(Ptr<random::PosGen>, u8)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[
        Input::Of(&[0, 49, 50, 55, 59, 60]),
        Input::Flag,
        Input::Of(&ROUNDING_BY_THREAD),
    ])
    .setup(|e, c| {
        random_world(e);
        e.set_global(DENSITY_LIMIT, c.word(0));
        e.set_global(DENSITY_VALUE, c.word(2));
        args![generator(e, false, [0.0; 5]), c.word(1)].to_vec()
    })
    .expect_stops(|c| !(50..60).contains(&c.word(0)))
    .max_cases(48)
    .run()
    .assert_same();
}

fn sampling_world(e: &mut Engine, case: &Case) -> Vec<u32> {
    random_world(e);
    if case.word(0) == 6 {
        return args![rounding_generator(e)].to_vec();
    }
    let (ready, samples, boundary, limit, value) = match case.word(0) {
        0 => (true, [0.5, 0.25, 0.5, 0.0, 0.0, 0.0], 1.0, 0, 0.0),
        1 => (true, [0.75, 0.25, 0.5, 0.0, 0.0, 0.0], 0.0, 1, 1.0),
        2 => (true, [0.75, 0.25, 0.5, 0.0, 0.0, 0.0], 0.0, 1, 0.0),
        3 => (true, [0.5, 0.25, 0.5, 0.0, 0.0, 0.0], f32::NAN, 1, 0.0),
        4 => (true, [0.5, 0.25, 0.5, 0.0, 0.0, 0.0], 0.0, 1, f32::NAN),
        _ => (false, [0.0, 0.25, 0.5, 0.0, 0.0, 0.0], 0.0, 55, 1.0),
    };
    scripted_samples(e, samples);
    e.set_global(DENSITY_LIMIT, limit as u32);
    e.set_global(DENSITY_VALUE, value);
    args![generator(e, ready, [1.0, 1.0, 1.0, boundary, boundary])].to_vec()
}

fn rounding_generator(e: &mut Engine) -> u32 {
    let across = f32::from_bits(ROUNDING_BY_THREAD[2]);
    scripted_samples(e, [0.25, across, 0.5, 0.0, 0.0, 0.0]);
    let this = generator(e, true, [1.0; 5]);
    let bounds = e.mem.u32(this + 8);
    e.mem.set_f32(bounds + 4, -1000.0);
    e.mem.set_f32(bounds + 8, 1000.0);
    this
}

#[test]
fn distribution_interpolation_uses_the_threads_precision() {
    for address in [0x00b4_3910, 0x00b4_39e0] {
        for (word, expected) in [(MAIN_THREAD, 0x442f_0000), (OTHER_THREADS, 0x442f_0001)] {
            let mut e = Engine::new_untyped_for_test();
            random_world(&mut e);
            let this = rounding_generator(&mut e);
            let result = call_at_precision(&mut e, word, address, &args![this]);
            assert_eq!(
                result.f32().to_bits(),
                expected,
                "address {address:08x}, CW {word:#06x}"
            );
        }
    }
}

#[test]
fn positive_distribution_builds_and_rejects_at_the_threads_precision() {
    Diff::new(entry!(
        0x00b4_3910,
        random::pos_gen_next(Ptr<random::PosGen>) -> f32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(sampling_world)
    .run()
    .assert_same();
}

#[test]
fn symmetric_distribution_builds_reflects_and_rejects_at_the_threads_precision() {
    Diff::new(entry!(
        0x00b4_39e0,
        random::sym_gen_next(Ptr<random::PosGen>) -> f32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(sampling_world)
    .run()
    .assert_same();
}

#[test]
fn generator_objects_build_share_and_free_tables() {
    Diff::new(entry!(
        0x00b4_3ae0,
        random::fn_00b43ae0(Ptr<random::PosGen>) -> Ptr<random::PosGen>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        random_world(e);
        if c.word(0) != 0 {
            let first = e.mem.alloc(20);
            e.call(0x00b4_3ae0, &args![first]);
        }
        args![e.mem.alloc(20)].to_vec()
    })
    .run()
    .assert_same();
    let inputs = &[Input::Flag, Input::Flag, Input::Flag];
    let setup = |e: &mut Engine, c: &Case| {
        random_world(e);
        e.set_global(NORMAL_COUNT, c.word(1) + 1);
        args![generator(e, c.word(0) != 0, [0.0; 5]), c.word(2)].to_vec()
    };
    Diff::new(entry!(
        0x00b4_36b0,
        random::fn_00b436b0(Ptr<random::PosGen>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(inputs)
    .setup(setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b4_3c20,
        random::normal_scalar_deleting_destructor(Ptr<random::PosGen>, u32) -> Ptr<random::PosGen>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(inputs)
    .setup(setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b4_3c50,
        random::fn_00b43c50(Ptr<random::PosGen>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(inputs)
    .setup(setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b4_3c70,
        random::pos_gen_scalar_deleting_destructor(Ptr<random::PosGen>, u32) -> Ptr<random::PosGen>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(inputs)
    .setup(setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b4_3ca0,
        random::fn_00b43ca0(Ptr<random::PosGen>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(inputs)
    .setup(setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b4_3630,
        random::fn_00b43630(Ptr<random::PosGen>) -> Ptr<random::PosGen>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .setup(|e, _| args![e.mem.alloc(20)].to_vec())
    .run()
    .assert_same();
}

#[test]
fn idv_constructor_and_reseed_use_the_clock_or_the_integer_seed() {
    let inputs = &[Input::Flag, Input::Flag, Input::Of(&[u32::MAX, 0, 1, 256])];
    let setup = |e: &mut Engine, c: &Case| {
        random_world(e);
        scripted_samples(e, [0.25, 0.0, 0.0, 0.0, 0.0, 0.0]);
        e.set_global(SEEDED, c.word(0) as u8);
        e.set_global(
            CLOCK,
            if c.word(1) == 0 {
                1000i32
            } else {
                2_000_000_000
            },
        );
        args![0u32, c.word(2)].to_vec()
    };
    Diff::new(entry!(0x00b3_f100, idv_random::cidv_random_constructor(Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(inputs)
        .setup(setup)
        .max_calls(600)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b3_f160,
        idv_random::cidv_random_reseed(Ptr, i32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(inputs)
    .setup(setup)
    .max_calls(600)
    .run()
    .assert_same();
}

#[test]
fn idv_uniform_rounds_each_operation_at_the_threads_precision() {
    Diff::new(entry!(0x00b3_f130, idv_random::cidv_random_get_uniform(Ptr, f32, f32) -> f32))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[
            Input::Of(&ROUNDING_BY_THREAD),
            Input::Of(&ROUNDING_BY_THREAD),
        ])
        .setup(|e, c| {
            random_world(e);
            scripted_samples(e, [0.1, 0.0, 0.0, 0.0, 0.0, 0.0]);
            args![0u32, c.word(0), c.word(1)].to_vec()
        })
        .max_cases(16)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_f280, idv_random::uniform_next(Ptr) -> f64))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .setup(|e, _| {
            random_world(e);
            scripted_samples(e, [0.375, 0.0, 0.0, 0.0, 0.0, 0.0]);
            args![0u32].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn densities_include_the_endpoints_and_follow_unordered_branches() {
    let inputs = &[Input::Of(&[
        0,
        0xbf80_0000,
        0x3f80_0000,
        0x3f80_0001,
        0x4100_0000,
        0xc100_0001,
        0x7fc0_0000,
        ROUNDING_BY_THREAD[0],
        ROUNDING_BY_THREAD[2],
    ])];
    let setup = |e: &mut Engine, c: &Case| {
        random_world(e);
        args![0u32, c.word(0)].to_vec()
    };
    Diff::new(entry!(0x00b3_f2a0, idv_random::uniform_density(Ptr, f32) -> f32))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(inputs)
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b4_3ce0,
        random::normal_density(Ptr<random::PosGen>, f32) -> f32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(inputs)
    .setup(setup)
    .run()
    .assert_same();
    Diff::new(entry!(0x00b4_3390, random::random_density(Ptr, u32) -> f32))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(inputs)
        .setup(setup)
        .run()
        .assert_same();
}

#[test]
fn generators_report_their_class_names_and_moments() {
    let setup = |_: &mut Engine, _: &Case| args![0u32].to_vec();
    Diff::new(entry!(0x00b3_f270, idv_random::fn_00b3f270(Ptr) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_3d60, random::random_name(Ptr) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_3d70, random::uniform_name(Ptr) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_3d80, random::normal_name(Ptr) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_3d90, random::pos_gen_name(Ptr) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_3da0, random::sym_gen_name(Ptr) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .setup(setup)
        .run()
        .assert_same();

    let setup = |e: &mut Engine, _: &Case| {
        random_world(e);
        let out = e.mem.alloc(8);
        e.mem.set_u32(out, u32::MAX);
        e.mem.set_u32(out + 4, u32::MAX);
        args![0u32, out].to_vec()
    };
    Diff::new(entry!(0x00b3_f210, idv_random::random_mean(Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_f240, idv_random::random_variance(Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b4_3680,
        random::pos_gen_mean(Ptr<random::PosGen>, Ptr) -> Ptr
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .setup(setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b4_3bc0,
        random::normal_mean(Ptr<random::PosGen>, Ptr) -> Ptr
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .setup(setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b4_3bf0,
        random::normal_variance(Ptr<random::PosGen>, Ptr) -> Ptr
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .setup(setup)
    .run()
    .assert_same();
}

#[test]
fn random_destructor_load_and_empty_index_check() {
    Diff::new(entry!(0x00b3_f2e0, idv_random::random_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            random_world(e);
            args![e.mem.alloc(4), c.word(0)].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_3490, random::random_load(Ptr, u32, u32, u32)))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .setup(|e, _| {
            random_world(e);
            args![0u32, 1u32, 2u32, 3u32].to_vec()
        })
        .expect_stops(|_| true)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_3480, random::fn_00b43480(u32)))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

fn construct_vector(e: &mut Engine, a: &[u32]) -> Ret {
    let this = a[0];
    for i in 0..6 {
        e.mem.set_u32(this + 4 * i, 0);
    }
    let proxy = e.mem.alloc(8);
    e.mem.set_u32(proxy, this);
    e.mem.set_u32(this, proxy);
    ret(this)
}

fn tidy_float_vector(e: &mut Engine, a: &[u32]) -> Ret {
    let first = e.mem.u32(a[0] + 0x0c);
    e.mem.free(first);
    for i in 3..6 {
        e.mem.set_u32(a[0] + 4 * i, 0);
    }
    Ret::default()
}

fn push_back_float(e: &mut Engine, a: &[u32]) -> Ret {
    let this = a[0];
    let value = e.mem.u32(a[1]);
    let first = e.mem.u32(this + 0x0c);
    let count = (e.mem.u32(this + 0x10) - first) / 4;
    let buffer = e.mem.alloc((count + 1) * 4);
    for i in 0..count {
        let word = e.mem.u32(first + 4 * i);
        e.mem.set_u32(buffer + 4 * i, word);
    }
    e.mem.set_u32(buffer + 4 * count, value);
    e.mem.free(first);
    e.mem.set_u32(this + 0x0c, buffer);
    e.mem.set_u32(this + 0x10, buffer + 4 * (count + 1));
    e.mem.set_u32(this + 0x14, buffer + 4 * (count + 1));
    Ret::default()
}

fn put_string(e: &mut Engine, text: &str) -> u32 {
    let string = e.mem.alloc(0x1c);
    write_string(e, string, text);
    string
}

fn write_string(e: &mut Engine, string: u32, text: &str) {
    e.mem.set_u32(string + 0x14, text.len() as u32);
    if text.len() < 0x10 {
        e.mem.set_cstr(string + 4, text.as_bytes());
        e.mem.set_u32(string + 0x18, 0x0f);
    } else {
        let data = e.mem.alloc(text.len() as u32 + 1);
        e.mem.set_cstr(data, text.as_bytes());
        e.mem.set_u32(string + 4, data);
        e.mem.set_u32(string + 0x18, text.len() as u32);
    }
}

fn string_text(e: &Engine, string: u32) -> String {
    String::from_utf8(e.mem.cstr(fixture_string_data(e, string))).unwrap()
}

fn cvec(e: &mut Engine, values: &[f32]) -> u32 {
    let block = e.mem.alloc(0x18);
    for (i, value) in values.iter().enumerate() {
        e.mem.set_f32(block + 4 * i as u32, *value);
    }
    e.mem.set_i32(block + 0x14, values.len() as i32);
    block
}

fn cvec_vector(e: &mut Engine, markers: &[f32], capacity: u32) -> u32 {
    let vector = e.mem.alloc(0x18);
    e.call(VECTOR_CVEC_CONSTRUCT, &args![vector]);
    if capacity > 0 {
        let buffer = e.mem.alloc(capacity * 0x18);
        for (i, marker) in markers.iter().enumerate() {
            let element = buffer + 0x18 * i as u32;
            e.mem.set_f32(element, *marker);
            e.mem.set_i32(element + 0x14, 2);
        }
        e.mem.set_u32(vector + 0x0c, buffer);
        e.mem
            .set_u32(vector + 0x10, buffer + 0x18 * markers.len() as u32);
        e.mem.set_u32(vector + 0x14, buffer + 0x18 * capacity);
    }
    vector
}

fn new_map(e: &mut Engine) -> u32 {
    let map = e.mem.alloc(0x20);
    let comparator = e.mem.alloc(4);
    let returned = e.call(0x00b3_b770, &args![map, comparator, 0u32]).u32();
    assert_eq!(returned, map);
    map
}

fn put_pair(e: &mut Engine, name: &str, value: u32) -> u32 {
    let pair = e.mem.alloc(0x20);
    write_string(e, pair, name);
    e.mem.set_u32(pair + 0x1c, value);
    pair
}

fn new_spline(e: &mut Engine) -> u32 {
    let spline = e.mem.alloc(0x84);
    for offset in [0x0c, 0x24, 0x54, 0x6c] {
        e.call(VECTOR_CVEC_CONSTRUCT, &args![spline + offset]);
    }
    e.call(VECTOR_FLOAT_CONSTRUCT, &args![spline + 0x3c]);
    spline
}

fn set_samples(e: &mut Engine, spline: u32, count: u32, f: impl Fn(u32) -> f32) {
    let table = spline + 0x54;
    let buffer = e.mem.alloc(count * 0x18);
    for k in 0..count {
        e.mem.set_f32(buffer + 0x18 * k, k as f32 / count as f32);
        e.mem.set_f32(buffer + 0x18 * k + 4, f(k));
        e.mem.set_i32(buffer + 0x18 * k + 0x14, 2);
    }
    e.mem.set_u32(table + 0x0c, buffer);
    e.mem.set_u32(table + 0x10, buffer + 0x18 * count);
    e.mem.set_u32(table + 0x14, buffer + 0x18 * count);
}

const CACHE: u32 = 0x011f_8e2c;
const ALLOCATE_FAIL_SIZE: u32 = CLOCK + 4;
const INVALID_COUNT: u32 = CLOCK + 8;
const SPLINE_TEXT: &str = "BezierSpline 0.1 3.75 0.125 { 2 0 0 1 0 0.25 1 1 0 1 0.5 }";

fn fixture_string_data(e: &Engine, string: u32) -> u32 {
    if e.mem.u32(string + 0x18) < 0x10 {
        string + 4
    } else {
        e.mem.u32(string + 4)
    }
}

/// The C locale that `isspace` and `sscanf` (natives of the CRT family) read: `_pctype`
/// (`011c23e8`) and the locale info's ctype table, one table with the C locale's white space,
/// digits, letters and hex digits and no lead bytes; `__locale_changed` 0; and the thread's locale
/// and multibyte infos, which are the global ones (`011c23f8`, `011c2218`), so `_LocaleUpdate`
/// updates neither.
fn c_locale(e: &mut Engine) {
    e.map(0x011c_2000, 0x1000);
    e.map(0x0126_f000, 0x1000);
    let table = e.mem.alloc(0x200);
    for c in 0..=255u8 {
        let mut bits = 0u16;
        if c.is_ascii_uppercase() {
            bits |= 1;
        }
        if c.is_ascii_lowercase() {
            bits |= 2;
        }
        if c.is_ascii_digit() {
            bits |= 4;
        }
        if c == b' ' || (9..=13).contains(&c) {
            bits |= 8;
        }
        if c.is_ascii_hexdigit() {
            bits |= 0x80;
        }
        e.mem.set_u16(table + 2 * u32::from(c), bits);
    }
    e.mem.set_u32(0x011c_23e8, table);
    e.mem.set_u32(0x0126_fdf4, 0);
    let info = e.mem.alloc(0x100);
    e.mem.set_u32(info + 0xac, 1);
    e.mem.set_u32(info + 0xc8, table);
    e.mem.set_u32(THREAD_DATA + 0x6c, info);
    e.mem.set_u32(0x011c_23f8, info);
    e.mem.set_u32(THREAD_DATA + 0x68, 0);
    e.mem.set_u32(0x011c_2218, 0);
}

fn spline_world(e: &mut Engine) {
    random_world(e);
    for page in [0x0101_9000, 0x010a_3000] {
        e.map(page, 0x1000);
    }
    e.set_global(SEEDED, 1u8);
    e.set_global(0x010a_57e0, 499.0f64);
    e.set_global(0x010a_57dc, 1.0f32 / 499.0);
    e.mem.set_cstr(0x010a_57e8, b"BezierSpline");
    e.mem.set_cstr(0x0101_9f08, b"%s");
    e.mem.set_cstr(0x0101_73c4, b"vector length error");
    e.register(0x00aa_3e40, |e, a| {
        if a[1] != 0 && a[1] == e.mem.u32(ALLOCATE_FAIL_SIZE) {
            ret(0)
        } else {
            allocate(e, a)
        }
    });
    e.register(0x0044_d670, |e, _| {
        if e.mem.u32(ALLOCATE_FAIL_SIZE) == 8 {
            ret(0)
        } else {
            ret(e.mem.alloc(8))
        }
    });
    e.register(0x00ec_7c56, |e, _| {
        e.mem.set_u32(INVALID_COUNT, e.mem.u32(INVALID_COUNT) + 1);
        Ret::default()
    });
    e.register(0x0065_d3a0, construct_vector);
    e.register(0x0065_f240, tidy_float_vector);
    e.register(0x0065_78e0, push_back_float);
    e.register(0x00aa_7830, |_, _| Ret::default());
    e.register(ONEXIT, |_, a| ret(a[0]));
    c_locale(e);
    e.register(0x00ec_a573, |e, a| {
        let text = e.mem.cstr(a[0]);
        ret_f(String::from_utf8_lossy(&text).parse().unwrap_or(0.0))
    });
    e.register(0x00ec_a6d3, |e, a| {
        let text = e.mem.cstr(a[0]);
        ret(String::from_utf8_lossy(&text).parse::<i32>().unwrap_or(0) as u32)
    });
    e.register(0x00ac_9da0, |e, a| {
        ret(string_text(e, a[0]).cmp(&string_text(e, a[1])) as i32 as u32)
    });
}

fn add_control_points(e: &mut Engine, this: u32, count: u32) {
    let point = cvec(e, &[0.0, 0.0]);
    let tangent = cvec(e, &[0.85, 0.125]);
    for i in 0..count {
        let x = i as f32 * 0.5;
        e.mem.set_f32(point, x);
        e.mem.set_f32(point + 4, x * x + 0.1);
        e.call(0x00b3_80e0, &args![this, point, tangent, 0.24f32]);
    }
}

#[test]
fn spline_reads_tokens_and_parses_only_the_spline_tag_and_open_brace() {
    Diff::new(entry!(0x00b3_7f50, spline::next_token(u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            spline_world(e);
            let text = e.mem.alloc(32);
            let bytes: &[u8] = if c.word(0) == 0 {
                b"word next"
            } else {
                b"\t \r\nword next"
            };
            e.mem.set_cstr(text, bytes);
            args![text, e.mem.alloc(32)].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b3_7cc0,
        spline::cidv_bezier_spline_parse(Ptr<spline::CIdvBezierSpline>, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        spline_world(e);
        let text = match c.word(0) {
            0 => "not a spline",
            1 => "BezierSpline 0 1 0 !",
            2 => "BezierSpline 0 1 0 { 0 }",
            _ => SPLINE_TEXT,
        };
        args![new_spline(e), put_string(e, text)].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn spline_builds_handles_samples_and_endpoint_values() {
    Diff::new(entry!(
        0x00b3_80e0,
        spline::fn_00b380e0(Ptr<spline::CIdvBezierSpline>, Ptr, Ptr, f32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, c| {
        spline_world(e);
        let this = new_spline(e);
        add_control_points(e, this, c.word(0));
        let tangent = if c.word(1) == 0 {
            cvec(e, &[0.0, 0.0])
        } else {
            cvec(e, &[0.3, 0.6])
        };
        args![this, cvec(e, &[2.3, -1.7]), tangent, 0.71f32].to_vec()
    })
    .max_calls(1000)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b3_8430,
        spline::fn_00b38430(Ptr<spline::CIdvBezierSpline>, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2, 4, 17]), Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        spline_world(e);
        let this = new_spline(e);
        if c.word(1) != 0 {
            add_control_points(e, this, 3);
        }
        if c.word(1) == 2 {
            let first = e.mem.u32(this + 0x6c + 0xc);
            let last = e.mem.u32(this + 0x6c + 0x10);
            for point in (first..last).step_by(0x18) {
                e.mem.set_f32(point, e.mem.f32(point) + 2.0);
            }
        }
        e.register(0x00ec_7c56, |_, _| panic!("invalid spline sample"));
        args![this, c.word(0)].to_vec()
    })
    .expect_stops(|c| c.word(0) == 0 || c.word(1) == 0)
    .max_calls(6000)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b3_8b50,
        spline::fn_00b38b50(Ptr<spline::CIdvBezierSpline>, Ptr, f32) -> Ptr
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[
            0,
            0x3eaa_aaab,
            0x3f59_999a,
            0x3f80_0000,
            0x3f99_999a,
            0xbf80_0000,
            0x7fc0_0000,
        ]),
    ])
    .setup(|e, c| {
        spline_world(e);
        let this = new_spline(e);
        add_control_points(e, this, c.word(0));
        args![this, e.mem.alloc(0x18), c.word(1)].to_vec()
    })
    .max_cases(28)
    .run()
    .assert_same();
    Diff::new(entry!(0x00b3_8f40, spline::fn_00b38f40(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, f32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Of(&[0, 0x3eaa_aaab, 0x3f59_999a, 0x3f80_0000])])
        .setup(|e, c| {
            spline_world(e);
            args![
                0u32,
                e.mem.alloc(0x18),
                cvec(e, &[0.1, 2.0]),
                cvec(e, &[0.2, 1.3]),
                cvec(e, &[0.4, -0.75]),
                cvec(e, &[0.8, 0.3]),
                c.word(0)
            ]
            .to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn spline_evaluation_and_variance_round_between_samples() {
    let inputs = &[
        Input::Flag,
        Input::Of(&[
            0,
            0x3eaa_aaab,
            0x3f00_0000,
            0x3f59_999a,
            0x3f80_0000,
            0x3fc0_0000,
        ]),
        Input::Flag,
    ];
    let setup = |e: &mut Engine, c: &Case| {
        spline_world(e);
        scripted_samples(e, [0.85, 0.0, 0.0, 0.0, 0.0, 0.0]);
        let this = new_spline(e);
        if c.word(0) != 0 {
            set_samples(e, this, 500, |k| k as f32 * 0.024 - 2.9);
        }
        e.mem.set_f32(this, 0.85);
        e.mem.set_f32(this + 4, 6.05);
        e.mem.set_f32(this + 8, 0.72);
        if c.word(2) != 0 {
            e.set_global(0x011f_8e14, 1u32);
            e.set_global(0x011f_8e1c, 1u32);
        }
        e.register(0x00ec_7c56, |_, _| panic!("sample index outside the table"));
        args![this, c.word(1)].to_vec()
    };
    Diff::new(entry!(
        0x00b3_7ad0,
        spline::cidv_bezier_spline_evaluate(Ptr<spline::CIdvBezierSpline>, f32) -> f32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(inputs)
    .setup(setup)
    .expect_stops(|c| c.word(0) != 0 && c.word(1) == 0x3fc0_0000)
    .max_cases(24)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b3_7fa0,
        spline::cidv_bezier_spline_scaled_variance(Ptr<spline::CIdvBezierSpline>, f32) -> f32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(inputs)
    .setup(setup)
    .expect_stops(|c| c.word(0) != 0 && c.word(1) == 0x3fc0_0000)
    .max_cases(24)
    .run()
    .assert_same();
}

fn prepare_cache(e: &mut Engine) {
    let comparator = e.mem.alloc(4);
    e.call(0x00b3_b770, &args![CACHE, comparator, 0u32]);
}

#[test]
fn spline_cache_constructs_copies_and_drops_objects() {
    // The native spline assignment reaches Forms' inline word-vector capacity checks.
    const WORD_VECTOR_CAPACITY_CHECKS: &[u32] = &[0x0044_a2c0, 0x0044_abf0];
    Diff::new(entry!(
        0x00b3_7660,
        spline::cidv_bezier_spline_constructor(
            Ptr<spline::CIdvBezierSpline>,
            Ptr,
        ) -> Ptr<spline::CIdvBezierSpline>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .ignore_calls(WORD_VECTOR_CAPACITY_CHECKS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        spline_world(e);
        prepare_cache(e);
        let text = put_string(e, SPLINE_TEXT);
        match c.word(0) {
            1 => {
                let slot = e.call(0x00b3_9210, &args![CACHE, text]).u32();
                let cached = new_spline(e);
                add_control_points(e, cached, 2);
                e.mem.set_u32(slot, cached);
            }
            2 => e.set_global(ALLOCATE_FAIL_SIZE, 0x84u32),
            _ => {}
        }
        args![e.mem.alloc(0x84), text].to_vec()
    })
    .max_calls(20000)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b3_77c0,
        spline::fn_00b377c0(
            Ptr<spline::CIdvBezierSpline>,
            Ptr<spline::CIdvBezierSpline>,
        ) -> Ptr<spline::CIdvBezierSpline>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .ignore_calls(WORD_VECTOR_CAPACITY_CHECKS)
    .setup(|e, _| {
        spline_world(e);
        let from = new_spline(e);
        add_control_points(e, from, 3);
        args![e.mem.alloc(0x84), from].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b3_7880,
        spline::cidv_bezier_spline_destructor(Ptr<spline::CIdvBezierSpline>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        spline_world(e);
        let this = new_spline(e);
        add_control_points(e, this, c.word(0));
        args![this].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00b3_7a00, spline::fn_00b37a00()))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            spline_world(e);
            prepare_cache(e);
            if c.word(0) != 0 {
                for key in ["spline1", "spline2", "spline3"] {
                    let name = put_string(e, key);
                    let slot = e.call(0x00b3_9210, &args![CACHE, name]).u32();
                    if key != "spline2" {
                        let this = new_spline(e);
                        add_control_points(e, this, 2);
                        e.mem.set_u32(slot, this);
                    }
                }
            }
            args![].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn vectors_copy_and_combine_the_executable_components() {
    Diff::new(entry!(
        0x00b3_c500,
        spline::cvec_from_two(Ptr<spline::CVec>, f32, f32) -> Ptr<spline::CVec>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::F32, Input::F32])
    .setup(|e, c| args![e.mem.alloc(0x18), c.f32(0), c.f32(1)].to_vec())
    .max_cases(24)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b3_c550,
        spline::cvec_from_five(Ptr<spline::CVec>, f32, f32, f32, f32, f32) -> Ptr<spline::CVec>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::F32])
    .setup(|e, c| args![e.mem.alloc(0x18), 1.0f32, 2.0f32, c.f32(0), -0.0f32, 3.0f32].to_vec())
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b3_c600,
        spline::cvec_normalize(Ptr<spline::CVec>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        spline_world(e);
        let this = match c.word(0) {
            0 => cvec(e, &[]),
            1 => cvec(e, &[0.0, -0.0]),
            2 => cvec(e, &[3.0f32, 4.0, 0.1]),
            _ => cvec(e, &[0.12, -0.021, 0.04, 0.0, 0.4]),
        };
        args![this].to_vec()
    })
    .run()
    .assert_same();
    let inputs = &[
        Input::Of(&[0, 1, 2, 3, 5]),
        Input::Of(&[0, 1, 2, 3, 5]),
        Input::Flag,
    ];
    let setup = |e: &mut Engine, c: &Case| {
        spline_world(e);
        let a = cvec(e, &[1.0, -0.1, 3.2, 0.1, 0.6][..c.word(0) as usize]);
        let b = cvec(e, &[-1.0, 2.34, 3.01, 0.1, 0.12][..c.word(1) as usize]);
        let out = if c.word(2) == 0 { e.mem.alloc(0x18) } else { a };
        args![a, out, b].to_vec()
    };
    Diff::new(entry!(
        0x00b3_c660,
        spline::cvec_add(
            Ptr<spline::CVec>,
            Ptr<spline::CVec>,
            Ptr<spline::CVec>,
        ) -> Ptr<spline::CVec>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(inputs)
    .setup(setup)
    .max_cases(50)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b3_c750,
        spline::cvec_subtract(
            Ptr<spline::CVec>,
            Ptr<spline::CVec>,
            Ptr<spline::CVec>,
        ) -> Ptr<spline::CVec>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(inputs)
    .setup(setup)
    .max_cases(50)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b3_c840,
        spline::cvec_scale(Ptr<spline::CVec>, Ptr<spline::CVec>, f32) -> Ptr<spline::CVec>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[
        Input::Of(&[0, 2, 5]),
        Input::Of(&[0, 0xbf80_0000, 0x3eaa_aaab]),
    ])
    .setup(|e, c| {
        spline_world(e);
        let a = cvec(e, &[0.1, 1.2, 2.3, 3.4, 4.5][..c.word(0) as usize]);
        args![a, e.mem.alloc(0x18), c.word(1)].to_vec()
    })
    .run()
    .assert_same();
}

const SMALL_QUIET_NAN: u32 = 0x7fc0_0001;
const LARGE_QUIET_NAN: u32 = 0xffc0_0100;
const SIGNALING_NAN: u32 = 0x7f80_2000;

fn cvec_nan_operands(e: &mut Engine) -> [u32; 3] {
    spline_world(e);
    let this = cvec(
        e,
        &[
            SMALL_QUIET_NAN,
            LARGE_QUIET_NAN,
            SMALL_QUIET_NAN,
            SIGNALING_NAN,
        ]
        .map(f32::from_bits),
    );
    let other = cvec(
        e,
        &[
            LARGE_QUIET_NAN,
            SMALL_QUIET_NAN,
            SIGNALING_NAN,
            SMALL_QUIET_NAN,
        ]
        .map(f32::from_bits),
    );
    [this, e.mem.alloc(0x18), other]
}

#[test]
fn cvec_add_and_subtract_match_x87_nan_payloads() {
    for entry in [
        entry!(
            0x00b3_c660,
            spline::cvec_add(
                Ptr<spline::CVec>,
                Ptr<spline::CVec>,
                Ptr<spline::CVec>,
            ) -> Ptr<spline::CVec>
        ),
        entry!(
            0x00b3_c750,
            spline::cvec_subtract(
                Ptr<spline::CVec>,
                Ptr<spline::CVec>,
                Ptr<spline::CVec>,
            ) -> Ptr<spline::CVec>
        ),
    ] {
        Diff::new(entry)
            .goes_by_address(LOCKFREE_HELPERS)
            .speedtree()
            .setup(|e, _| cvec_nan_operands(e).to_vec())
            .run()
            .assert_same();
    }
}

#[test]
fn cvec_operators_skip_writes_past_the_six_word_local() {
    fn setup(e: &mut Engine) -> (u32, u32, u32) {
        const SENTINEL: u32 = 0xcafe_babe;
        spline_world(e);
        // The guest frame starts zeroed. The seventh word must stay untouched.
        e.register(0x00aa_7830, |e, a| {
            assert_eq!(e.mem.u32(a[0] + 0x18), 0);
            Ret::default()
        });
        let lhs = e.mem.alloc(7 * 4);
        let rhs = e.mem.alloc(7 * 4);
        for at in [lhs, rhs] {
            e.mem.set_f32(at, 2.0);
            e.mem.set_u32(at + 0x14, 7);
        }
        e.mem.set_f32(lhs + 0x18, 123.0);
        e.mem.set_f32(rhs + 0x18, 17.0);
        let out = e.mem.alloc(7 * 4);
        e.mem.set_u32(out + 0x18, SENTINEL);
        (lhs, rhs, out)
    }

    for (entry, expected) in [
        (
            entry!(
                0x00b3_c660,
                spline::cvec_add(
                    Ptr<spline::CVec>,
                    Ptr<spline::CVec>,
                    Ptr<spline::CVec>,
                ) -> Ptr<spline::CVec>
            ),
            4.0,
        ),
        (
            entry!(
                0x00b3_c750,
                spline::cvec_subtract(
                    Ptr<spline::CVec>,
                    Ptr<spline::CVec>,
                    Ptr<spline::CVec>,
                ) -> Ptr<spline::CVec>
            ),
            0.0,
        ),
        (
            entry!(
                0x00b3_c840,
                spline::cvec_scale(Ptr<spline::CVec>, Ptr<spline::CVec>, f32) -> Ptr<spline::CVec>
            ),
            4.0,
        ),
    ] {
        let words = move |e: &mut Engine| {
            let (lhs, rhs, out) = setup(e);
            let operand = if entry.0 == 0x00b3_c840 {
                2.0f32.to_bits()
            } else {
                rhs
            };
            args![lhs, out, operand].to_vec()
        };
        Diff::new(entry)
            .goes_by_address(LOCKFREE_HELPERS)
            .speedtree()
            .setup(move |e, _| words(e))
            .run()
            .assert_same();
        let mut e = Engine::new_untyped_for_test();
        let words = words(&mut e);
        let out = words[1];
        e.call(entry.0, &words);
        assert_eq!(e.mem.f32(out), expected);
        assert_eq!(e.mem.u32(out + 0x18), 0xcafe_babe);
    }
}

#[test]
fn vector_insert_moves_the_tail_or_reallocates_using_the_growth_rule() {
    Diff::new(entry!(
        0x00b3_a0d0,
        spline::cvec_vector_insert_n(Ptr<spline::StdVector>, u32, u32, u32, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, c| {
        spline_world(e);
        let (markers, capacity, at, count, alias) = match c.word(0) {
            0 => (&[][..], 0, 0, 0, false),
            1 => (&[][..], 0, 0, 4, false),
            2 => (&[1.0, 2.0][..], 2, 1, 3, false),
            3 => (&[1.0, 2.0, 3.0, 4.0, 5.0][..], 6, 2, 2, false),
            4 => (&[1.0, 2.0, 3.0][..], 9, 0, 2, true),
            5 => (&[1.0, 2.0, 3.0][..], 9, 2, 4, true),
            6 => (&[1.0, 2.0, 3.0][..], 9, 3, 3, false),
            _ => (&[1.0][..], 1, 1, u32::MAX, false),
        };
        let vector = cvec_vector(e, markers, capacity);
        let first = e.mem.u32(vector + 0x0c);
        let value = if alias {
            first + 0x18
        } else {
            cvec(e, &[0.25, 0.75])
        };
        args![vector, e.mem.u32(vector), first + at * 0x18, count, value].to_vec()
    })
    .expect_stops(|c| c.word(0) == 7)
    .run()
    .assert_same();
}

#[test]
fn vector_resize_insert_and_push_reuse_capacity_and_iterators() {
    Diff::new(entry!(
        0x00b3_9490,
        spline::cvec_vector_resize(Ptr<spline::StdVector>, u32, spline::CVecArg)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 3, 4, 8])])
    .setup(|e, c| {
        spline_world(e);
        let vector = cvec_vector(e, &[1.0, 2.0, 3.0], 5);
        args![
            vector,
            c.word(0),
            spline::CVecArg([0x3f80_0000, 0x3f00_0000, 0, 0, 0, 2])
        ]
        .to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b3_96c0,
        spline::cvec_vector_insert_one(Ptr<spline::StdVector>, Ptr, u32, u32, Ptr) -> Ptr
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        spline_world(e);
        let count = c.word(0);
        let vector = cvec_vector(e, &[1.0, 2.0, 3.0][..count as usize], count);
        let proxy = match c.word(1) {
            0 => e.mem.u32(vector),
            1 => 0,
            _ => e.mem.u32(vector) + 4,
        };
        let position = e.mem.u32(vector + 0x0c) + 0x18 * count.saturating_sub(1);
        args![
            vector,
            e.mem.alloc(8),
            proxy,
            position,
            cvec(e, &[9.0, -0.4])
        ]
        .to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b3_9100,
        spline::cvec_vector_push_back(Ptr<spline::StdVector>, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        spline_world(e);
        let capacity = c.word(0);
        let values: &[f32] = if capacity == 0 { &[] } else { &[1.0] };
        args![cvec_vector(e, values, capacity), cvec(e, &[0.3, 0.4])].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn vector_insert_checks_inconsistent_iterator_bounds() {
    let setup = |e: &mut Engine, _: &Case| {
        spline_world(e);
        let vector = cvec_vector(e, &[1.0, 2.0], 2);
        // Fabricate a past-the-end word below first to reach the debug check.
        let first = e.mem.u32(vector + 0x0c);
        e.mem.set_u32(vector + 0x10, first - 0x18);
        e.register(0x00ec_7c56, |_, _| panic!("inconsistent vector bounds"));
        args![vector, first - 0x18, cvec(e, &[0.3, 0.4])].to_vec()
    };

    Diff::new(entry!(
        0x00b3_9100,
        spline::cvec_vector_push_back(Ptr<spline::StdVector>, Ptr)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .setup(move |e, c| {
        let args = setup(e, c);
        vec![args[0], args[2]]
    })
    .expect_stops(|_| true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b3_96c0,
        spline::cvec_vector_insert_one(Ptr<spline::StdVector>, Ptr, u32, u32, Ptr) -> Ptr
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .setup(move |e, c| {
        let args = setup(e, c);
        args![
            args[0],
            e.mem.alloc(8),
            e.mem.u32(args[0]),
            args[1],
            args[2]
        ]
        .to_vec()
    })
    .expect_stops(|_| true)
    .run()
    .assert_same();
}

#[test]
fn vector_fill_copy_and_tidy_cover_empty_and_populated_buffers() {
    let inputs = &[Input::Of(&[0, 1, 3])];
    let setup = |e: &mut Engine, c: &Case| {
        spline_world(e);
        let count = c.word(0);
        args![cvec_vector(e, &[1.0, 2.0, 3.0][..count as usize], count)].to_vec()
    };
    Diff::new(entry!(
        0x00b3_9090,
        spline::cvec_vector_destructor(Ptr<spline::StdVector>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(inputs)
    .setup(setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b3_97f0,
        spline::cvec_vector_tidy(Ptr<spline::StdVector>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(inputs)
    .setup(setup)
    .run()
    .assert_same();
    Diff::new(entry!(0x00b3_9460, spline::fn_00b39460(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(inputs)
        .setup(setup)
        .run()
        .assert_same();
    let inputs = &[Input::Of(&[0, 1, 3])];
    let setup = |e: &mut Engine, c: &Case| {
        spline_world(e);
        let vector = cvec_vector(e, &[1.0, 2.0, 3.0], 3);
        let first = e.mem.u32(vector + 0x0c);
        args![
            first,
            first + 0x18 * c.word(0),
            e.mem.alloc(0x48),
            vector + 8
        ]
        .to_vec()
    };
    Diff::new(entry!(0x00b3_b5a0, spline::fn_00b3b5a0(u32, u32, u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(inputs)
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_b6f0, spline::fn_00b3b6f0(u32, u32, u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(inputs)
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b3_b5f0,
        spline::cvec_uninit_fill_n(u32, u32, Ptr, u32, u32, u32)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .inputs(&[Input::Of(&[0, 1, 3, 4])])
    .setup(|e, c| {
        spline_world(e);
        let (dest, count) = if c.word(0) == 4 {
            (0, 1)
        } else {
            (e.mem.alloc(0x48), c.word(0))
        };
        args![dest, count, cvec(e, &[0.2, 9.0]), 0u32, 0u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
}

fn map_at_null(e: &mut Engine) -> u32 {
    e.map(0, 0x1000);
    let comparator = e.mem.alloc(4);
    e.call(0x00b3_b770, &args![0u32, comparator, 0u32]);
    0
}

fn insert_map_key(e: &mut Engine, map: u32, key: &str, value: u32) {
    let name = put_string(e, key);
    let slot = e.call(0x00b3_9210, &args![map, name]).u32();
    e.mem.set_u32(slot, value);
}

fn map_with_keys(e: &mut Engine, keys: &[&str]) -> u32 {
    let map = new_map(e);
    for (i, key) in (1u32..).zip(keys) {
        insert_map_key(e, map, key, i);
    }
    map
}

fn find_node(e: &mut Engine, map: u32, key: &str) -> u32 {
    let name = put_string(e, key);
    e.call(0x00b3_afe0, &args![map, name]).u32()
}

fn map_iterator(e: &mut Engine, map: u32, node: u32, valid: bool) -> u32 {
    let iterator = e.mem.alloc(8);
    let proxy = if valid { e.mem.u32(map) } else { 0 };
    e.mem.set_u32(iterator, proxy);
    e.mem.set_u32(iterator + 4, node);
    iterator
}

const MAP_KEYS: [&str; 15] = [
    "h", "d", "l", "b", "f", "j", "n", "a", "c", "e", "g", "i", "k", "m", "o",
];

#[test]
fn map_allocation_initializes_nodes_and_proxies() {
    let inputs = &[Input::Flag];
    let setup = |e: &mut Engine, c: &Case| {
        spline_world(e);
        e.set_global(ALLOCATE_FAIL_SIZE, if c.word(0) != 0 { 8u32 } else { 0 });
        args![e.mem.alloc(0x20), e.mem.alloc(4), 0u32].to_vec()
    };
    Diff::new(entry!(0x00b3_b770, spline::fn_00b3b770(Ptr, Ptr, u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(inputs)
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_b9f0, spline::fn_00b3b9f0(Ptr, u32, u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(inputs)
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_b810, spline::fn_00b3b810(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .setup(|e, _| {
            spline_world(e);
            args![e.mem.alloc(0x20)].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_b880, spline::fn_00b3b880(Ptr) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            spline_world(e);
            if c.word(0) != 0 {
                e.map(0, 0x1000);
                e.set_global(ALLOCATE_FAIL_SIZE, 0x30u32);
            }
            args![e.mem.alloc(0x20)].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_b330, spline::fn_00b3b330(Ptr, u32, u32, u32, Ptr, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            spline_world(e);
            let map = new_map(e);
            e.set_global(ALLOCATE_FAIL_SIZE, if c.word(0) != 0 { 0x30u32 } else { 0 });
            args![
                map,
                7u32,
                9u32,
                11u32,
                put_pair(e, "key", 0x1234),
                c.word(1)
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    let inputs = &[Input::Of(&[0, 1, 3, u32::MAX])];
    let setup = |has_this| {
        move |e: &mut Engine, c: &Case| {
            spline_world(e);
            if has_this {
                args![e.mem.alloc(0x20), c.word(0)].to_vec()
            } else {
                args![c.word(0), 0u32].to_vec()
            }
        }
    };
    Diff::new(entry!(0x00b3_b540, spline::fn_00b3b540(u32, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(inputs)
        .setup(setup(false))
        .expect_stops(|c| c.word(0) == u32::MAX)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_b9d0, spline::fn_00b3b9d0(Ptr, u32) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(inputs)
        .setup(setup(true))
        .expect_stops(|c| c.word(0) == u32::MAX)
        .run()
        .assert_same();
}

#[test]
fn map_lookup_and_insertion_cover_duplicate_keys_and_hints() {
    const LOOKUP: [&str; 9] = ["", "a", "d", "h", "l", "l2", "z", "g2", "o2"];
    let inputs = &[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
    ];
    let setup = |addr| {
        move |e: &mut Engine, c: &Case| {
            spline_world(e);
            let map = match c.word(1) {
                0 => new_map(e),
                6 => map_at_null(e),
                _ => map_with_keys(e, &MAP_KEYS),
            };
            let pair = put_pair(e, LOOKUP[c.word(0) as usize], 87);
            let out = e.mem.alloc(12);
            match addr {
                0x00b3_9210 | 0x00b3_afe0 => args![map, pair].to_vec(),
                0x00b3_a9b0 => args![map, out, pair].to_vec(),
                _ => {
                    let head = e.mem.u32(map + 0x18);
                    let proxy = e.mem.u32(map);
                    let hint = match c.word(1) {
                        1 => e.mem.u32(head),
                        2 => find_node(e, map, "h"),
                        3 => find_node(e, map, "l"),
                        7 => find_node(e, map, "o"),
                        8 => find_node(e, map, "g"),
                        _ => head,
                    };
                    let proxy = if c.word(1) == 5 { proxy + 4 } else { proxy };
                    args![map, out, proxy, hint, pair].to_vec()
                }
            }
        }
    };
    Diff::new(entry!(0x00b3_9210, spline::fn_00b39210(Ptr, Ptr) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(inputs)
        .setup(setup(0x00b3_9210))
        .max_cases(81)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_afe0, spline::fn_00b3afe0(Ptr, Ptr) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(inputs)
        .setup(setup(0x00b3_afe0))
        .max_cases(81)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_a9b0, spline::fn_00b3a9b0(Ptr, Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(inputs)
        .setup(setup(0x00b3_a9b0))
        .max_cases(81)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_98c0, spline::fn_00b398c0(Ptr, Ptr, u32, u32, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(inputs)
        .setup(setup(0x00b3_98c0))
        .max_cases(81)
        .run()
        .assert_same();
}

#[test]
fn map_insert_rebalances_left_right_and_double_rotations() {
    Diff::new(entry!(0x00b3_ac00, spline::fn_00b3ac00(Ptr, Ptr, u32, u32, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c| {
            spline_world(e);
            let (keys, parent_key, child_key, left) = match c.word(0) {
                0 | 7 => (&[][..], "", "k", 1u32),
                1 => (&["h", "d"][..], "d", "a", 1),
                2 => (&["h", "d"][..], "d", "f", 0),
                3 => (&["h", "l"][..], "l", "k", 1),
                4 => (&["h", "l"][..], "l", "z", 0),
                5 => (&["h", "d", "l"][..], "d", "a", 1),
                _ => (&["h", "d", "l"][..], "l", "z", 0),
            };
            let map = map_with_keys(e, keys);
            let parent = find_node(e, map, parent_key);
            if c.word(0) == 7 {
                e.mem.set_u32(map + 0x1c, 0x07ff_fffe);
            }
            args![
                map,
                e.mem.alloc(8),
                left,
                parent,
                put_pair(e, child_key, 91)
            ]
            .to_vec()
        })
        .expect_stops(|c| c.word(0) == 7)
        .run()
        .assert_same();

    let inputs = &[Input::Of(&[0, 1, 2, 3])];
    let setup = |e: &mut Engine, c: &Case| {
        spline_world(e);
        let keys = if c.word(0) == 3 {
            &["h", "d", "l"][..]
        } else {
            &MAP_KEYS
        };
        let map = map_with_keys(e, keys);
        let pivot = ["h", "d", "l", "h"][c.word(0) as usize];
        args![map, find_node(e, map, pivot)].to_vec()
    };
    Diff::new(entry!(0x00b3_b1d0, spline::fn_00b3b1d0(Ptr, u32)))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(inputs)
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_b280, spline::fn_00b3b280(Ptr, u32)))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(inputs)
        .setup(setup)
        .run()
        .assert_same();
}

#[test]
fn map_iterators_walk_children_ancestors_and_the_head() {
    const ITERATOR_CASES: [u32; 19] = [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18,
    ];
    let inputs = &[Input::Of(&ITERATOR_CASES)];
    let setup = |e: &mut Engine, c: &Case| {
        spline_world(e);
        let which = c.word(0) as usize;
        let map = if which == 18 {
            new_map(e)
        } else {
            map_with_keys(e, &MAP_KEYS)
        };
        let node = find_node(e, map, MAP_KEYS.get(which).copied().unwrap_or("z"));
        let iterator = map_iterator(e, map, node, which != 17);
        if which == 17 {
            e.register(0x00ec_7c56, |_, _| panic!("unbound iterator"));
        }
        args![iterator].to_vec()
    };
    Diff::new(entry!(0x00b3_b090, spline::fn_00b3b090(Ptr) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(inputs)
        .setup(setup)
        .expect_stops(|c| c.word(0) == 17)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_b100, spline::fn_00b3b100(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(inputs)
        .setup(setup)
        .expect_stops(|c| c.word(0) == 17)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_b440, spline::fn_00b3b440(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(inputs)
        .setup(setup)
        .expect_stops(|c| c.word(0) == 17)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_b050, spline::fn_00b3b050(Ptr, u32, u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            spline_world(e);
            let map = map_with_keys(e, &MAP_KEYS);
            let node = find_node(e, map, "h");
            let container = if c.word(0) == 0 { map } else { 0 };
            e.register(0x00ec_7c56, |_, _| panic!("unbound iterator"));
            args![e.mem.alloc(8), node, container].to_vec()
        })
        .expect_stops(|c| c.word(0) != 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_93b0, spline::fn_00b393b0(Ptr, Ptr) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            spline_world(e);
            let map = match c.word(0) {
                0 => new_map(e),
                1 => map_with_keys(e, &MAP_KEYS),
                _ => map_at_null(e),
            };
            args![map, e.mem.alloc(8)].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn map_erase_covers_sentinel_interior_leaf_and_range_paths() {
    Diff::new(entry!(0x00b3_bd80, spline::fn_00b3bd80(Ptr, Ptr, u32, u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
        ])
        .setup(|e, c| {
            spline_world(e);
            let mut keys = MAP_KEYS;
            match c.word(1) {
                1 => keys.sort_unstable(),
                2 => keys.sort_unstable_by(|a, b| b.cmp(a)),
                mode @ 7..=11 => {
                    let mut state = mode;
                    for i in (1..keys.len()).rev() {
                        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        keys.swap(i, (state as usize) % (i + 1));
                    }
                }
                _ => {}
            }
            let key = MAP_KEYS.get(c.word(0) as usize).copied().unwrap_or("z");
            let map = match c.word(1) {
                3 if key != "z" => map_with_keys(e, &[key]),
                4 if key != "z" => map_with_keys(e, &[key, ""]),
                5 if key != "z" => map_with_keys(e, &[key, "z"]),
                6 if key != "z" => {
                    let map = map_at_null(e);
                    insert_map_key(e, map, key, 1);
                    e.mem.set_u32(map + 0x1c, 0);
                    map
                }
                _ => map_with_keys(e, &keys),
            };
            let node = find_node(e, map, key);
            args![map, e.mem.alloc(8), e.mem.u32(map), node].to_vec()
        })
        .expect_stops(|c| c.word(0) == 15)
        .max_cases(192)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_bb90, spline::fn_00b3bb90(Ptr, Ptr, u32, u32, u32, u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            spline_world(e);
            let keys = if c.word(0) == 0 { &[][..] } else { &MAP_KEYS };
            let map = if c.word(0) == 5 {
                map_at_null(e)
            } else {
                map_with_keys(e, keys)
            };
            let proxy = e.mem.u32(map);
            let (first, last) = [
                ("a", "z"),
                ("a", "z"),
                ("a", "h"),
                ("e", "m"),
                ("e", "e"),
                ("a", "z"),
            ][c.word(0) as usize];
            let first = find_node(e, map, first);
            let last = find_node(e, map, last);
            let (first_proxy, last_proxy) = match c.word(1) {
                1 => (proxy, proxy + 4),
                2 => (proxy + 4, proxy),
                3 => (0, 0),
                _ => (proxy, proxy),
            };
            args![map, e.mem.alloc(8), first_proxy, first, last_proxy, last].to_vec()
        })
        .run()
        .assert_same();
    let inputs = &[Input::Of(&[0, 1, 2])];
    let setup = |e: &mut Engine, c: &Case| {
        spline_world(e);
        let map = match c.word(0) {
            0 => new_map(e),
            1 => map_with_keys(e, &MAP_KEYS),
            _ => map_at_null(e),
        };
        args![map].to_vec()
    };
    Diff::new(entry!(0x00b3_9400, spline::fn_00b39400(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(inputs)
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_ba90, spline::fn_00b3ba90(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(inputs)
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b3_a050, spline::fn_00b3a050(Ptr, u32)))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            spline_world(e);
            let map = map_with_keys(e, &MAP_KEYS);
            let node = find_node(e, map, ["z", "a", "d"][c.word(0) as usize]);
            args![map, node].to_vec()
        })
        .run()
        .assert_same();
}

fn call_at_precision(e: &mut Engine, word: u16, address: u32, words: &[u32]) -> Ret {
    let saved = x87::control_word();
    engine_core::units::crt::set_x87_control_word(e, word);
    let answer = e.call(address, words);
    x87::set_control_word(saved);
    answer
}

fn main_thread_call(e: &mut Engine, address: u32, words: &[u32]) -> Ret {
    call_at_precision(e, MAIN_THREAD, address, words)
}

fn assert_translated_cvec_nan_payloads(address: u32) {
    for word in [MAIN_THREAD, OTHER_THREADS] {
        let mut e = Engine::new_untyped_for_test();
        let args = cvec_nan_operands(&mut e);
        let out = args[1];
        call_at_precision(&mut e, word, address, &args);
        let actual = [0, 4, 8, 12].map(|offset| e.mem.u32(out + offset));
        // FLD quiets the fourth left component. The third right component is
        // still signalling at FADD or FSUB, so its quiet counterpart wins.
        let expected = [
            LARGE_QUIET_NAN,
            LARGE_QUIET_NAN,
            SMALL_QUIET_NAN,
            0x7fc0_2000,
        ];
        assert_eq!(actual, expected, "CW {word:#06x}, payloads {actual:08x?}");
    }
}

#[test]
fn translation_cvec_add_selects_x87_nan_payloads() {
    assert_translated_cvec_nan_payloads(0x00b3_c660);
}

#[test]
fn translation_cvec_subtract_selects_x87_nan_payloads() {
    assert_translated_cvec_nan_payloads(0x00b3_c750);
}

#[test]
fn translation_uniform_rounds_the_product_before_adding_the_lower_bound() {
    let mut e = Engine::new_untyped_for_test();
    random_world(&mut e);
    scripted_samples(&mut e, [0.85, 0.0, 0.0, 0.0, 0.0, 0.0]);
    let result = main_thread_call(&mut e, 0x00b3_f130, &args![0u32, -1000.0f32, 1000.0f32]);
    assert_eq!(result.f32().to_bits(), 0x442f_0000);
}

#[test]
fn translation_clock_ratio_is_rounded_before_calling_random_set() {
    let mut e = Engine::new_untyped_for_test();
    random_world(&mut e);
    e.call_log = Some(Vec::new());
    main_thread_call(&mut e, 0x00b3_f160, &args![0u32, -1i32]);
    let calls = e.call_log.take().unwrap();
    let (_, seed) = calls
        .iter()
        .find(|(address, _)| *address == 0x00b4_3510)
        .unwrap();
    assert_eq!(f64::take(seed, &mut 0).to_bits(), 0x3fb4_bcb5_4000_0000);
}

#[test]
fn translation_density_build_rounds_the_step_before_advancing() {
    let mut e = Engine::new_untyped_for_test();
    random_world(&mut e);
    e.set_global(DENSITY_VALUE, ROUNDING_BY_THREAD[1]);
    let this = generator(&mut e, false, [0.0; 5]);
    main_thread_call(&mut e, 0x00b4_3710, &args![this, 0u8]);
    let bounds = e.mem.u32(this + 8);
    assert_eq!(e.mem.u32(bounds + 3 * 4), 0x3d75_c28e);
}

#[test]
fn translation_normal_density_preserves_the_x87_exponent_through_the_divide() {
    let mut e = Engine::new_untyped_for_test();
    random_world(&mut e);
    e.call_log = Some(Vec::new());
    main_thread_call(&mut e, 0x00b4_3ce0, &args![0u32, 0x1aca_62c2u32]);
    let calls = e.call_log.take().unwrap();
    let (_, exponent) = calls
        .iter()
        .find(|(address, _)| *address == 0x00ec_ae30)
        .unwrap();
    assert_eq!(
        f64::take(exponent, &mut 0),
        f64::from(f32::from_bits(0x8000_0002))
    );
}

#[test]
fn translation_spline_evaluation_rounds_the_sample_index_before_truncation() {
    let mut e = Engine::new_untyped_for_test();
    spline_world(&mut e);
    let this = new_spline(&mut e);
    set_samples(&mut e, this, 500, |k| k as f32);
    e.call_log = Some(Vec::new());
    main_thread_call(&mut e, 0x00b3_7ad0, &args![this, 0x3bc5_0083u32]);
    let calls = e.call_log.take().unwrap();
    let (_, index) = calls
        .iter()
        .find(|(address, _)| *address == 0x00ec_62c0)
        .unwrap();
    assert_eq!(f64::take(index, &mut 0), 3.0);
}

#[test]
fn translation_scaled_variance_rounds_the_sample_index_before_truncation() {
    let mut e = Engine::new_untyped_for_test();
    spline_world(&mut e);
    let this = new_spline(&mut e);
    set_samples(&mut e, this, 500, |k| k as f32);
    e.call_log = Some(Vec::new());
    main_thread_call(&mut e, 0x00b3_7fa0, &args![this, 0x3b45_0083u32]);
    let calls = e.call_log.take().unwrap();
    let (_, index) = calls
        .iter()
        .find(|(address, _)| *address == 0x00ec_62c0)
        .unwrap();
    assert_eq!(f64::take(index, &mut 0), 2.0);
}

const SUBNORMAL_COMPONENT: u32 = 0x3aca_3fc0;
const SUBNORMAL_FACTOR: u32 = 0x04cb_f953;
const SUBNORMAL_PRODUCT: u32 = 0x0050_92c4;

fn scale_subnormal_world(e: &mut Engine) -> Vec<u32> {
    spline_world(e);
    let this = cvec(e, &[f32::from_bits(SUBNORMAL_COMPONENT)]);
    args![this, e.mem.alloc(0x18), SUBNORMAL_FACTOR].to_vec()
}

fn normalize_subnormal_world(e: &mut Engine) -> Vec<u32> {
    spline_world(e);
    // The tiny component does not change the stored sum of squares. The second component
    // supplies the previous divisor through the real length computation.
    let this = cvec(
        e,
        &[f32::from_bits(0x0091_e064), f32::from_bits(0x3ff0_f737)],
    );
    args![this].to_vec()
}

fn variance_subnormal_world(e: &mut Engine) -> Vec<u32> {
    spline_world(e);
    let this = new_spline(e);
    set_samples(e, this, 500, |_| f32::from_bits(SUBNORMAL_COMPONENT));
    e.mem.set_u32(this + 8, SUBNORMAL_FACTOR);
    args![this, 0.0f32].to_vec()
}

#[test]
fn subnormal_spline_cases_match_at_both_precisions() {
    Diff::new(entry!(
        0x00b3_c840,
        spline::cvec_scale(Ptr<spline::CVec>, Ptr<spline::CVec>, f32) -> Ptr<spline::CVec>
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .setup(|e, _| scale_subnormal_world(e))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b3_c600,
        spline::cvec_normalize(Ptr<spline::CVec>)
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .setup(|e, _| normalize_subnormal_world(e))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b3_7fa0,
        spline::cidv_bezier_spline_scaled_variance(Ptr<spline::CIdvBezierSpline>, f32) -> f32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .setup(|e, _| variance_subnormal_world(e))
    .run()
    .assert_same();
}

#[test]
fn translation_scale_rounds_before_storing_a_subnormal() {
    let mut e = Engine::new_untyped_for_test();
    let words = scale_subnormal_world(&mut e);
    main_thread_call(&mut e, 0x00b3_c840, &words);
    assert_eq!(e.mem.u32(words[1]), SUBNORMAL_PRODUCT);
}

#[test]
fn translation_normalize_rounds_before_storing_a_subnormal() {
    let mut e = Engine::new_untyped_for_test();
    let words = normalize_subnormal_world(&mut e);
    main_thread_call(&mut e, 0x00b3_c600, &words);
    assert_eq!(e.mem.u32(words[0]), 0x004d_7d30);
}

#[test]
fn translation_scaled_variance_rounds_both_subnormal_bounds() {
    let mut e = Engine::new_untyped_for_test();
    let words = variance_subnormal_world(&mut e);
    e.call_log = Some(Vec::new());
    main_thread_call(&mut e, 0x00b3_7fa0, &words);
    let calls = e.call_log.take().unwrap();
    let (_, bounds) = calls.iter().find(|(addr, _)| *addr == 0x00b3_f130).unwrap();
    assert_eq!(
        bounds[1..],
        [0x8000_0000 | SUBNORMAL_PRODUCT, SUBNORMAL_PRODUCT]
    );
}

#[test]
fn translation_cubic_stores_each_casteljau_stage_at_the_threads_precision() {
    let mut e = Engine::new_untyped_for_test();
    spline_world(&mut e);
    let out = e.mem.alloc(0x18);
    let points = [
        cvec(&mut e, &[0.1, 2.0]),
        cvec(&mut e, &[0.2, 1.3]),
        cvec(&mut e, &[0.4, -0.75]),
        cvec(&mut e, &[0.8, 0.3]),
    ];
    main_thread_call(
        &mut e,
        0x00b3_8f40,
        &args![
            0u32,
            out,
            points[0],
            points[1],
            points[2],
            points[3],
            0x3eaa_aaabu32
        ],
    );
    assert_eq!(e.mem.u32(out), 0x3e72_b9d8);
    assert_eq!(e.mem.u32(out + 4), 0x3f81_e572);
}

#[test]
fn translation_normal_constructor_rereads_the_count_after_the_density_calls() {
    for spec in ["speedtree:off", "speedtree"] {
        let mut e = Engine::new_untyped_for_test();
        e.typed_apply_for_test(&[&SPEEDTREE], spec);
        random_world(&mut e);
        e.register(DENSITY_SLOT, |e, a| {
            e.set_global(NORMAL_COUNT, 7u32);
            density(e, a)
        });
        let this = e.mem.alloc(20);
        e.call(0x00b4_3ae0, &args![this]);
        assert_eq!(e.global::<u32>(NORMAL_COUNT), 8, "{spec}");
    }
}

#[test]
fn translation_resample_rounds_the_interpolation_product_before_the_add() {
    let mut e = Engine::new_untyped_for_test();
    spline_world(&mut e);
    let this = new_spline(&mut e);
    let controls = [(0.0, 0.0), (1.0, 0.75)];
    // Dyadic points keep every cubic stage exact at the sample parameters.
    let points = [(0.0, 0.0), (0.25, 0.25), (0.5, -0.5), (1.0, 0.75)];
    for (offset, vertices) in [(0x0c, &controls[..]), (0x6c, &points[..])] {
        let vector = this + offset;
        let size = vertices.len() as u32 * 0x18;
        let buffer = e.mem.alloc(size);
        for (i, (x, y)) in (0u32..).zip(vertices) {
            let at = buffer + 0x18 * i;
            e.mem.set_f32(at, *x);
            e.mem.set_f32(at + 4, *y);
            e.mem.set_i32(at + 0x14, 2);
        }
        e.mem.set_u32(vector + 0x0c, buffer);
        e.mem.set_u32(vector + 0x10, buffer + size);
        e.mem.set_u32(vector + 0x14, buffer + size);
    }
    main_thread_call(&mut e, 0x00b3_8430, &args![this, 4u32]);
    let samples = e.mem.u32(this + 0x54 + 0x0c);
    assert_eq!(e.mem.u32(samples + 0x18 + 4), 0x3d0b_a2e8);
}

#[test]
fn map_index_checks_a_missing_or_mismatched_iterator_proxy() {
    Diff::new(entry!(0x00b3_9210, spline::fn_00b39210(Ptr, Ptr) -> u32))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            spline_world(e);
            let map = map_at_null(e);
            if c.word(0) == 0 {
                e.mem.set_u32(map, 0);
            } else {
                // Both null-container checks run before the iterator comparison.
                e.register(0x00ec_7c56, |e, _| {
                    let visits = e.mem.u32(INVALID_COUNT) + 1;
                    e.mem.set_u32(INVALID_COUNT, visits);
                    if visits == 2 {
                        e.mem.set_u32(0, e.mem.u32(0) + 4);
                    }
                    Ret::default()
                });
            }
            args![map, put_string(e, "new key")].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn null_containers_reach_the_vector_and_range_iterator_checks() {
    Diff::new(entry!(
        0x00b3_96c0,
        spline::cvec_vector_insert_one(Ptr<spline::StdVector>, Ptr, u32, u32, Ptr) -> Ptr
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .speedtree()
    .setup(|e, _| {
        spline_world(e);
        let vector = cvec_vector(e, &[1.0], 1);
        let words = e.mem.bytes(vector, 0x18);
        e.map(0, 0x1000);
        e.mem.write(0, &words);
        e.register(0x00ec_7c56, |_, _| panic!("null vector"));
        args![
            0u32,
            e.mem.alloc(8),
            e.mem.u32(0),
            e.mem.u32(0x0c),
            cvec(e, &[2.0])
        ]
        .to_vec()
    })
    .expect_stops(|_| true)
    .run()
    .assert_same();

    Diff::new(entry!(0x00b3_bb90, spline::fn_00b3bb90(Ptr, Ptr, u32, u32, u32, u32) -> Ptr))
        .goes_by_address(LOCKFREE_HELPERS)
        .speedtree()
        .setup(|e, _| {
            spline_world(e);
            let map = map_at_null(e);
            insert_map_key(e, map, "m", 1);
            let node = find_node(e, map, "m");
            let proxy = e.mem.u32(map);
            args![map, e.mem.alloc(8), proxy, node, proxy, node].to_vec()
        })
        .run()
        .assert_same();
}
