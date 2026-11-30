//! The differential test of the AI family's movement and getters (`engine_typed::ai::movement`)
//! against their translations: `Actor::Move` (`008a62b0`), `MobileObject`'s location set
//! (`00931620`), looking angle (`00931d70`, `00931d90`), heading (`00931b60`), controller word
//! (`00931ed0`) and process vectors (`00933630`, `00933700`), the combat target map's attacker
//! array (`009a4250`), `NiPointer`'s assignment (`006e5cc0`) and the one-load getters.
//!
//! The world of a seed: an actor (its own vtable of stand-in slots that log and answer a word each,
//! its process or none, its loaded data and node, its angles and base form), its process (a vtable
//! of stand-ins), and the globals the bodies read (the fall settings, the looking bounds, the
//! heading's bounds). Every callee is a stand-in that logs its words and answers the seed's word;
//! the translations' one-load callees (the base form, a setting's value, the angles, the node, the
//! empty sound handle destructor) run as translations and the typed side does them in place.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::ai::{movement, AI};

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The log (a count, then tag and word pairs) and the stand-ins' answers (one word a tag).
const LOG: u32 = 0x0300_0000;
const ANSWERS: u32 = LOG + 0x3f00;
/// The world's seeds.
const SEEDS: [u32; 128] = seeds();

const fn seeds() -> [u32; 128] {
    let mut s = [0u32; 128];
    let mut i = 0;
    while i < 128 {
        s[i] = i as u32 + 1;
        i += 1;
    }
    s
}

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

fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG);
    if n >= 0x7c0 {
        return;
    }
    e.mem.set_u32(LOG + 4 + 8 * n, tag);
    e.mem.set_u32(LOG + 8 + 8 * n, word);
    e.mem.set_u32(LOG, n + 1);
}

fn log_words(e: &mut Engine, tag: u32, a: &[u32]) {
    for (i, w) in (0u32..).zip(a) {
        log(e, tag | (i << 16), *w);
    }
}

fn answer_of(e: &Engine, tag: u32) -> u32 {
    e.mem.u32(ANSWERS + 4 * (tag & 0x3f))
}

/// A stand-in that logs its words under `TAG` and answers the tag's word.
fn logged<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    ret(answer_of(e, TAG))
}

/// A stand-in that logs its words under `TAG` and answers the tag's word as a float in `ST0`.
fn logged_float<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    ret_f(f32::from_bits(answer_of(e, TAG)))
}

/// A stand-in that logs its words under `TAG` and answers its first word (a `this` it returns).
fn logged_this<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    ret(a[0])
}

/// A stand-in that logs its words under `TAG` and writes three words (the tag's word and the next
/// two) through its second word.
fn writes_vector<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    let w = answer_of(e, TAG);
    for i in 0..3 {
        e.mem.set_u32(a[1] + 4 * i, w.wrapping_add(i));
    }
    ret(a[1])
}

/// The stand-in for a slot: logs the slot and its words, answers the object's word for it.
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, 0x8000 | SLOT, a);
    let vt = e.mem.u32(a[0]);
    ret(e.mem.u32(vt + VT_SLOTS + SLOT))
}

/// The seed's word stream.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as u32
    }
    fn pick(&mut self, from: &[u32]) -> u32 {
        from[(self.next() as usize) % from.len()]
    }
}

/// An object of `size` bytes with its own vtable of stand-in slots answering 0.
fn object(e: &mut Engine, size: u32) -> u32 {
    let vt = e.mem.alloc(2 * VT_SLOTS);
    for at in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + at, VT_FN + at);
    }
    let o = e.mem.alloc(size);
    e.mem.set_u32(o, vt);
    o
}

fn answer(e: &mut Engine, object: u32, slot: u32, word: u32) {
    let vt = e.mem.u32(object);
    e.mem.set_u32(vt + VT_SLOTS + slot, word);
}

/// The stand-ins (tags 0x01-0x3f answer their word; slots log 0x8000 | slot) and the exe's pages.
fn stand_ins(e: &mut Engine) {
    e.map(LOG, 0x4000);
    for page in [
        0x0101_2000,
        0x0101_f000,
        0x0102_3000,
        0x0108_4000,
        0x0108_a000,
        0x011c_f000,
        0x011c_d000,
        0x011d_0000,
        0x011d_1000,
        0x011d_f000,
        0x011e_0000,
    ] {
        e.map(page, 0x1000);
    }
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x100 0x214 0x218 0x230 0x28c 0x2d8 0x338 0x360 0x3ac 0x4c8 0x5f0);
    // The location set's callees.
    e.register(0x0057_5830, logged::<0x01>);
    e.register(0x0056_20e0, logged::<0x02>);
    e.register(0x0045_8b20, logged::<0x03>);
    e.register(0x0080_fb00, logged::<0x04>);
    e.register(0x005d_10f0, logged::<0x05>);
    e.register(0x0087_cee0, logged::<0x06>);
    e.register(0x00c6_e030, logged::<0x07>);
    e.register(0x0044_0460, logged::<0x08>);
    // The looking angle's set, the controller's value, the stored word (the dispatch family's).
    e.register(0x0057_5770, logged::<0x09>);
    e.register(0x0070_c440, |e, a| {
        log_words(e, 0x0a, a);
        let w = answer_of(e, 0x0a);
        e.mem.set_u32(a[1], w);
        ret(a[1])
    });
    e.register(0x008c_71b0, |e, a| {
        log_words(e, 0x0b, a);
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    // The heading: its normalization (the angle back, less 0.5 for a tag answer of 1), the
    // character test, the two setters.
    e.register(0x004b_1480, |e, a| {
        log_words(e, 0x0c, a);
        let angle = f32::from_bits(a[0]);
        ret_f(if answer_of(e, 0x0c) == 1 {
            angle - 0.5
        } else {
            angle
        })
    });
    e.register(0x0087_eeb0, logged::<0x0d>);
    e.register(0x0057_57a0, logged::<0x0e>);
    e.register(0x0057_57d0, logged::<0x0f>);
    // The process vectors: the forms family's difference and sum, the reference's own.
    e.register(0x0050_ea10, writes_vector::<0x10>);
    e.register(0x0050_ea50, writes_vector::<0x11>);
    e.register(0x0056_fb10, writes_vector::<0x12>);
    e.register(0x0056_fba0, writes_vector::<0x13>);
    // `Actor::Move`'s callees.
    e.register(0x0093_3840, logged::<0x14>);
    e.register(0x0093_06d0, logged::<0x15>);
    e.register(0x0092_f260, logged::<0x16>);
    e.register(0x00c7_0550, logged_float::<0x17>);
    e.register(0x004d_d130, logged_float::<0x18>);
    e.register(0x005f_0c40, logged::<0x19>);
    e.register(0x0057_5d70, logged::<0x1a>);
    e.register(0x0058_6320, logged::<0x1b>);
    e.register(0x0056_6950, logged::<0x1c>);
    e.register(0x0041_a250, logged_this::<0x1d>);
    e.register(0x0045_3a70, logged::<0x1e>);
    e.register(0x00ad_7550, logged::<0x1f>);
    e.register(0x0041_8900, logged_this::<0x20>);
    e.register(0x00ad_8830, logged::<0x21>);
    e.register(0x0062_96b0, logged::<0x22>);
    e.register(0x0048_7f50, logged::<0x23>);
    e.register(0x008a_7d50, logged::<0x24>);
    // The map lookup (the dispatch family's): the value 0x26's word through `out` on a hit.
    e.register(0x0085_3130, |e, a| {
        log_words(e, 0x25, a);
        let hit = answer_of(e, 0x25);
        if hit != 0 {
            let value = answer_of(e, 0x26);
            e.mem.set_u32(a[2], value);
        }
        ret(hit)
    });
    // The reference counts (the dispatch family's).
    e.register(0x0040_1970, logged::<0x27>);
    e.register(0x0040_f6e0, logged::<0x28>);
}

/// The objects of a seed's world.
struct World {
    actor: u32,
    process: u32,
}

/// Floats from the seed's picks.
const FLOATS: [u32; 8] = [
    0xbf80_0000,
    0,
    0x3f00_0000,
    0x4120_0000,
    0x7fc0_0000,
    0x7f80_0001,
    0x4049_0fdb,
    0xc0c0_0000,
];

/// The world of seed `seed` (see the file's comment).
fn world(e: &mut Engine, seed: u32) -> World {
    stand_ins(e);
    let mut r = Rng(0x9e37_79b9_7f4a_7c15 ^ ((u64::from(seed) << 20) | u64::from(seed)));
    let actor = object(e, 0x400);
    let process = object(e, 0x200);
    e.mem.set_u32(
        actor + 0x68,
        if r.pick(&[0, 1, 1]) == 0 { 0 } else { process },
    );
    // The loaded data and its node (+0x14).
    let loaded = match r.pick(&[0, 1, 1, 1]) {
        0 => 0,
        _ => {
            let l = e.mem.alloc(0x20);
            e.mem.set_u32(l + 0x14, r.pick(&[0, 0x0bad_0014]));
            l
        }
    };
    e.mem.set_u32(actor + 0x64, loaded);
    // The angles (+0x24, the looking angle first) and the heading base (+0x2c).
    for at in [0x24, 0x28, 0x2c] {
        e.mem.set_u32(actor + at, r.pick(&FLOATS));
    }
    // The base form: none for a third of the seeds.
    let base = match r.pick(&[0, 1, 1]) {
        0 => 0,
        _ => e.mem.alloc(0x40),
    };
    e.mem.set_u32(actor + 0x20, base);
    // The actor's slots: a character, its state, the world test, knocked, the loaded state.
    answer(e, actor, 0x100, r.pick(&[0, 1, 1]));
    answer(e, actor, 0x214, r.pick(&[0, 1, 3, 4, 5, 6, 9, 10]));
    answer(e, actor, 0x218, r.pick(&[0, 1]));
    answer(e, actor, 0x230, r.pick(&[0, 0, 1]));
    answer(e, actor, 0x360, r.pick(&[0, 1]));
    // The process's slots: the attack test, the vector object.
    answer(e, process, 0x4c8, r.pick(&[0, 1]));
    let vector = e.mem.alloc(0x20);
    answer(e, process, 0x5f0, r.pick(&[0, vector, vector]));
    // The globals: the fall settings (their values at +4), the landing threshold, the legs'
    // share and chance, the double 0.0, the looking bounds and the heading's bounds.
    e.mem
        .set_u32(0x011c_ff94 + 4, r.pick(&[0x4120_0000, 0x4040_0000]));
    e.mem.set_u32(
        0x011d_1410 + 4,
        r.pick(&[0x3f80_0000, 0x3f80_0000, 0x3f00_0000, 0]),
    );
    e.mem
        .set_u32(0x011d_0d20 + 4, r.pick(&[0x3f80_0000, 0x4000_0000]));
    e.mem
        .set_u32(0x011d_f6ec + 4, r.pick(&[0x4000_0000, 0x4120_0000]));
    e.mem
        .set_u32(0x011d_108c + 4, r.pick(&[0x3f00_0000, 0x3e80_0000]));
    e.mem.set_u32(0x011d_10c8 + 4, r.pick(&[0, 50, 100]));
    e.mem.set_u64(0x0101_2060, 0);
    e.mem
        .set_u32(0x0108_a7f8, r.pick(&[0x3fc9_0fdb, 0x3f80_0000]));
    e.mem
        .set_u32(0x011c_d8cc + 4, r.pick(&[0x4000_0000, 0x7fc0_0000]));
    e.mem.set_u64(0x0102_3128, 0.5f64.to_bits());
    e.mem.set_u64(0x0108_a7f0, (-1.5f64).to_bits());
    e.mem.set_u32(0x0108_a7ec, 0xbfc0_0000);
    e.mem
        .set_u64(0x0101_ff58, (-std::f64::consts::PI).to_bits());
    e.mem
        .set_u64(0x0101_ff48, (2.0 * std::f64::consts::PI).to_bits());
    e.mem.set_u64(0x0101_ff40, std::f64::consts::PI.to_bits());
    // The stand-ins' answers.
    for tag in 1u32..0x29 {
        e.mem.set_u32(ANSWERS + 4 * tag, r.pick(&[0, 1]));
    }
    let controller = e.mem.alloc(0x500);
    e.mem.set_u32(ANSWERS + 4 * 0x14, r.pick(&[0, 0, 0, 1]));
    e.mem.set_u32(ANSWERS + 4 * 0x15, r.pick(&[0, controller]));
    e.mem.set_u32(
        ANSWERS + 4 * 0x16,
        r.pick(&[controller, controller, controller, 0]),
    );
    e.mem.set_u32(ANSWERS + 4 * 0x06, r.pick(&[1, 1, 1, 0]));
    e.mem.set_u32(
        ANSWERS + 4 * 0x17,
        r.pick(&[0x41a0_0000, 0x41a0_0000, 0x40a0_0000, 0x7fc0_0000]),
    );
    e.mem.set_u32(
        ANSWERS + 4 * 0x18,
        r.pick(&[
            0x4000_0000,
            0x4000_0000,
            0xbf80_0000,
            0x7fc0_0000,
            0x3eaa_aaab,
        ]),
    );
    e.mem.set_u32(ANSWERS + 4 * 0x19, r.pick(&[0, 0, 1]));
    e.mem.set_u32(ANSWERS + 4 * 0x1a, r.pick(&[0, 0x0bad_001a]));
    e.mem.set_u32(ANSWERS + 4 * 0x1f, 0x0bad_001f);
    e.mem.set_u32(ANSWERS + 4 * 0x23, r.pick(&[0, 37, 99, 150]));
    e.mem.set_u32(ANSWERS + 4 * 0x0a, 0x0bad_000a);
    e.mem.set_u32(ANSWERS + 4 * 0x26, r.pick(&[0, 0x0bad_0026]));
    for tag in [0x10, 0x11, 0x12, 0x13] {
        e.mem.set_u32(ANSWERS + 4 * tag, 0x4000_0000 + tag);
    }
    World { actor, process }
}

/// The callees the translations call and the typed bodies do in place: the base form, a
/// setting's value (two getters), the angles, the loaded 3D's node word and the empty sound
/// handle destructor.
const IN_PLACE: &[u32] = &[
    0x0041_81e0,
    0x0040_3e20,
    0x0043_d4d0,
    0x0043_0830,
    0x0055_9450,
    0x0048_3710,
];

/// The other families' typed callees, by address in these tests.
const BY_ADDRESS: &[u32] = &[
    0x0050_ea10,
    0x0050_ea50,
    0x005f_0c40,
    0x0041_a250,
    0x0041_8900,
    0x008c_71b0,
    0x0085_3130,
    0x0040_1970,
    0x0040_f6e0,
];

/// The common part of every test here.
trait Common {
    fn common(self) -> Diff;
    /// Every seed's actor (`this`) and the words after it.
    fn on_actor(self, rest: &'static [u32]) -> Diff;
    /// Every seed's actor alone.
    fn on_this(self) -> Diff;
    /// The first 32 seeds' object of random bytes.
    fn on_bytes(self) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family(&AI)
            .family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            .ignore_calls(IN_PLACE)
            .max_calls(4000)
    }
    fn on_actor(self, rest: &'static [u32]) -> Diff {
        self.inputs(&[Input::Of(&SEEDS), Input::Of(rest)])
            .setup(|e, case| {
                let w = world(e, case.word(0));
                vec![w.actor, case.word(1)]
            })
    }
    fn on_this(self) -> Diff {
        self.inputs(&[Input::Of(&SEEDS)])
            .setup(|e, case| vec![world(e, case.word(0)).actor])
    }
    fn on_bytes(self) -> Diff {
        self.inputs(&[Input::Of(&SEEDS[..32])])
            .setup(|e, case| vec![bytes(e, case.word(0))])
    }
}

/// An object of 0x500 random bytes from the seed's stream.
fn bytes(e: &mut Engine, seed: u32) -> u32 {
    stand_ins(e);
    let mut r = Rng(0x2545_f491_4f6c_dd1d ^ u64::from(seed));
    let o = e.mem.alloc(0x500);
    for at in (0..0x500).step_by(4) {
        let w = r.next();
        e.mem.set_u32(o + at, w);
    }
    o
}

/// The steps `Actor::Move` gets.
const TIMES: [u32; 2] = [0x3c88_8889, 0];
/// The flags `Actor::Move` gets: none of the low six bits, some, and a high one alone.
const MOVE_FLAGS: [u32; 3] = [0, 0x21, 0x40];

#[test]
fn movement_actor_move() {
    Diff::new(entry!(
        0x008a_62b0,
        movement::actor_move(Ptr<_>, f32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Of(&TIMES), Input::Of(&MOVE_FLAGS)])
    .max_cases(768)
    .setup(|e, case| {
        let w = world(e, case.word(0));
        vec![w.actor, case.word(1), 0x0bad_0010, case.word(2)]
    })
    .run()
    .assert_same();
}

/// The angles `SetLooking` and `SetHeading` get: inside and beyond the bounds, beyond pi, NaNs.
const ANGLES: [u32; 8] = [
    0,
    0x3f80_0000,
    0xbfe0_0000,
    0x4000_0000,
    0x4096_cbe4,
    0xc096_cbe4,
    0x7fc0_0000,
    0x7f80_0001,
];

#[test]
fn movement_location_looking_and_heading() {
    Diff::new(entry!(0x0093_1620, movement::set_location(Ptr<_>, u32)))
        .common()
        .on_actor(&[0x0bad_0c00])
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_1d70, movement::looking(Ptr<_>) -> f64))
        .common()
        .on_this()
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_1d90, movement::set_looking(Ptr<_>, f32)))
        .common()
        .on_actor(&ANGLES)
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_1b60, movement::set_heading(Ptr<_>, f32)))
        .common()
        .on_actor(&ANGLES)
        .run()
        .assert_same();
}

#[test]
fn movement_controller_word_and_process_vectors() {
    Diff::new(entry!(
        0x0093_1ed0,
        movement::controller_word(Ptr<_>, u32) -> u32
    ))
    .common()
    .on_actor(&[0x0bad_0000])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let output = e.mem.alloc(4);
        vec![w.actor, output]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_3630,
        movement::first_process_vector(Ptr<_>, u32) -> u32
    ))
    .common()
    .on_actor(&[0])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let output = e.mem.alloc(12);
        vec![w.actor, output]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_3700,
        movement::second_process_vector(Ptr<_>, u32) -> u32
    ))
    .common()
    .on_actor(&[0])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let output = e.mem.alloc(12);
        vec![w.actor, output]
    })
    .run()
    .assert_same();
}

#[test]
fn movement_target_map_and_pointer_assign() {
    Diff::new(entry!(
        0x009a_4250,
        movement::target_attacker_array(Ptr<_>, u32) -> u32
    ))
    .common()
    .on_actor(&[0x0bad_00a1])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        vec![w.process, case.word(1)]
    })
    .run()
    .assert_same();
    // `this` and the source hold none, the first or the second object (the seed picks).
    Diff::new(entry!(
        0x006e_5cc0,
        movement::ni_pointer_assign(Ptr<_>, Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&SEEDS[..32]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let objects = [0, w.actor, w.process];
        let this = e.mem.alloc(4);
        let source = e.mem.alloc(4);
        e.mem.set_u32(this, objects[case.word(1) as usize]);
        e.mem.set_u32(source, objects[case.word(2) as usize]);
        vec![this, source]
    })
    .run()
    .assert_same();
}

#[test]
fn movement_getters() {
    Diff::new(entry!(0x005f_36f0, movement::word_at_34(Ptr<_>) -> u32))
        .common()
        .on_bytes()
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_73f0, movement::byte_at_0(Ptr<_>) -> u8))
        .common()
        .on_bytes()
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_4d90, movement::byte_at_28(Ptr<_>) -> u8))
        .common()
        .on_bytes()
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_a230, movement::anim_action(Ptr<_>) -> i32))
        .common()
        .on_bytes()
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_81e0, movement::current_weapon(Ptr<_>) -> u32))
        .common()
        .on_bytes()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0047_27d0,
        movement::post_animation_actions(Ptr<_>) -> u32
    ))
    .common()
    .on_bytes()
    .run()
    .assert_same();
    Diff::new(entry!(0x0091_5d40, movement::weapon_drawn(Ptr<_>) -> u8))
        .common()
        .on_bytes()
        .run()
        .assert_same();
    Diff::new(entry!(0x0088_4920, movement::word_2c_set(Ptr<_>) -> bool))
        .common()
        .inputs(&[Input::Of(&SEEDS[..32]), Input::Flag])
        .setup(|e, case| {
            let o = bytes(e, case.word(0));
            if case.word(1) == 0 {
                e.mem.set_u32(o + 0x2c, 0);
            }
            vec![o]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0088_4e90,
        movement::flags_clear(Ptr<_>, u32) -> bool
    ))
    .common()
    .inputs(&[
        Input::Of(&SEEDS[..32]),
        Input::Of(&[0, 1, 0x1000, 0x8000_0000, 0xffff_ffff]),
    ])
    .setup(|e, case| vec![bytes(e, case.word(0)), case.word(1)])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_0140,
        movement::set_vis_flags(Ptr<_>, u8, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(&SEEDS[..16]),
        Input::Of(&[0, 1, 0x100, 0xff]),
        Input::Of(&[0, 1, 0x1000, 0xffff_ffff]),
    ])
    .setup(|e, case| vec![bytes(e, case.word(0)), case.word(1), case.word(2)])
    .run()
    .assert_same();
}

/// How many log entries carry `tag` (word 0 of a call).
fn count(e: &Engine, tag: u32) -> u32 {
    let n = e.mem.u32(LOG);
    (0..n).filter(|i| e.mem.u32(LOG + 4 + 8 * i) == tag).count() as u32
}

/// Every branch of `Actor::Move`, `SetLooking`, `SetHeading` and the vectors is taken by some
/// seed of the Diffs' worlds (on the translations).
#[test]
fn movement_bodies_reach_their_branches() {
    // (row, function, its words after `this`, the tag that shows the branch, taken or not)
    let rows: [(&str, u32, &[u32], u32, bool); 16] = [
        (
            "008a62b0: in dialogue, stays",
            0x008a_62b0,
            &[0, 0, 0],
            0x16,
            false,
        ),
        ("008a62b0: moved", 0x008a_62b0, &[0, 0, 0x21], 0x16, true),
        (
            "008a62b0: on the ground",
            0x008a_62b0,
            &[0, 0, 0x21],
            0x17,
            true,
        ),
        (
            "008a62b0: the fall's power",
            0x008a_62b0,
            &[0, 0, 0x21],
            0x18,
            true,
        ),
        (
            "008a62b0: a creature asked",
            0x008a_62b0,
            &[0, 0, 0x21],
            0x19,
            true,
        ),
        (
            "008a62b0: the world space asked",
            0x008a_62b0,
            &[0, 0, 0x21],
            0x1b,
            true,
        ),
        (
            "008a62b0: the damage slot",
            0x008a_62b0,
            &[0, 0, 0x21],
            0x8000 | 0x338,
            true,
        ),
        (
            "008a62b0: the landing",
            0x008a_62b0,
            &[0, 0, 0x21],
            0x21,
            true,
        ),
        (
            "008a62b0: a leg hurt",
            0x008a_62b0,
            &[0, 0, 0x21],
            0x8000 | 0x3ac,
            true,
        ),
        ("008a62b0: the pain", 0x008a_62b0, &[0, 0, 0x21], 0x24, true),
        ("00931d90: set", 0x0093_1d90, &[0x4096_cbe4], 0x09, true),
        (
            "00931b60: relative",
            0x0093_1b60,
            &[0x4096_cbe4],
            0x0e,
            true,
        ),
        (
            "00931b60: absolute",
            0x0093_1b60,
            &[0x4096_cbe4],
            0x0f,
            true,
        ),
        ("00931b60: knocked, stays", 0x0093_1b60, &[0], 0x0c, false),
        (
            "00933630: the process's object",
            0x0093_3630,
            &[0x0bad_0000],
            0x10,
            true,
        ),
        (
            "00933630: the reference's own",
            0x0093_3630,
            &[0x0bad_0000],
            0x12,
            true,
        ),
    ];
    let mut taken = [0u32; 16];
    let mut missed = [0u32; 16];
    for &seed in &SEEDS {
        for ((row, t), m) in rows.iter().zip(taken.iter_mut()).zip(missed.iter_mut()) {
            let mut e = Engine::new_untyped_for_test();
            let w = world(&mut e, seed);
            let mut words = vec![w.actor];
            words.extend_from_slice(row.2);
            if row.1 == 0x0093_3630 {
                words[1] = e.mem.alloc(12);
            }
            if row.1 == 0x008a_62b0 {
                words[1] = 0x3c88_8889;
            }
            e.call(row.1, &words);
            if count(&e, row.3) > 0 {
                *t += 1;
            } else {
                *m += 1;
            }
        }
    }
    for ((row, t), m) in rows.iter().zip(taken).zip(missed) {
        if row.4 {
            assert!(t > 0, "{}: no seed of {}", row.0, SEEDS.len());
        } else {
            assert!(m > 0, "{}: every seed of {} goes on", row.0, SEEDS.len());
        }
    }
}
