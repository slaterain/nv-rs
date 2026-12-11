//! The differential test of `TESWaterForm`'s unit (`engine_typed::forms::water_form`) against its
//! translation (`teswaterform.rs`).
//!
//! The forms run on blocks of `0x6b` with the fields each test sets: a vtable whose slots are
//! stand-ins (the editor id's set, the bound's load, the name, and the noise texture's copy and
//! compare at +0x64), the shader data, the material string's text word, the sound, spell, weather
//! forms and placeable waters. The globals the unit reads (the default floats, the alpha's divisor,
//! the placeable waters' names) are written in each world, some cases with a signalling NaN.
//!
//! What stands in: `TESForm`'s functions (the constructor, destructor, `LoadForm`, flag 8, the
//! components' data size and load, the file and compile index, the form look-up, the record writer,
//! the components' copy and compare, `SetTemporary`), the RTTI cast, the files' chunk calls (a
//! script of chunks per case), the components' constructors, destructors, loads and saves, the
//! strings, the allocator, the placeable water's functions and the effect items' getters. Each
//! stand-in answers from the memory the case built, so the comparison sees every word handed out.
//! The `TESForm` members stood in are the forms family's, so those Diffs don't name it and its
//! `typed_call!`s go by address there; the Diffs without a stand-in over a member name it.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf::LEAVES;
use engine_typed::forms::{water_form, FORMS};

/// The `typed_call!`s these Diffs may reach by address: the forms family's (where a Diff stands one
/// of them in), the C runtime's `memcpy` and `memcmp`, and the animation, extra data, scene,
/// dispatch and AI families' `NiPointer` and colour functions. Each has its own test.
const BY_ADDRESS: &[u32] = &[
    0x0048_3370,
    0x0048_3630,
    0x0048_5110,
    0x0048_4ab0,
    0x0048_6620,
    0x0048_61f0,
    0x0048_4e60,
    0x0048_5d50,
    0x0048_39c0,
    0x0048_55a0,
    0x0048_56f0,
    0x0048_58f0,
    0x0048_5910,
    0x0048_5e00,
    0x0048_5990,
    0x0048_5710,
    0x0048_5680,
    0x0048_51b0,
    0x0048_5270,
    0x0048_4490,
    0x0057_e9a0,
    0x0057_ee10,
    0x0057_eef0,
    0x0057_ef10,
    0x0057_f3a0,
    0x0057_f890,
    0x0057_fda0,
    0x0057_fed0,
    0x0057_fef0,
    0x0058_0310,
    0x0058_02d0,
    0x0058_02f0,
    0x0058_0540,
    0x0058_0560,
    0x0058_0580,
    0x0058_05a0,
    0x0063_3c90,
    0x0041_4430,
    0x0066_b0d0,
    0x0045_cec0,
    0x0082_5c00,
    0x006e_5cc0,
    0x0040_1460,
    0x00ec_4835,
];

/// Where the stand-ins find their answers and keep what they were handed.
const CONTROL: u32 = 0x0350_0000;
/// Answer words, by index.
const A_FORM_TYPE: u32 = 0;
const A_SWAPS: u32 = 1;
const A_EXPECTED_SIZE: u32 = 2;
const A_CHUNK_INDEX: u32 = 3;
const A_ENDS_BY_NEXT: u32 = 4;
const A_FLAG_8: u32 = 5;
const A_CAST_FAILS: u32 = 6;
const A_SPELL: u32 = 7;
const A_SPELL_ID: u32 = 8;
const A_NOT_FOUND: u32 = 9;
const A_BIG_ENDIAN: u32 = 10;
const A_COMPONENTS_DIFFER: u32 = 11;
const A_TEXTURE_DIFFERS: u32 = 12;
const A_ALLOC_FAILS: u32 = 13;
const A_LOG_END: u32 = 14;
/// The chunk script (type and size by turn, ending with a 0 type).
const SCRIPT: u32 = CONTROL + 0x100;
/// The log of what the stand-ins were handed through pointers.
const LOG: u32 = CONTROL + 0x400;

/// Stand-in function addresses: the vtable slot at `s` holds `VT_FN + s`.
const VT_FN: u32 = 0x00ff_4000;
const SLOTS: &[u32] = &[0x8, 0xc, 0xe0, 0x130, 0x134];
/// What the name slot (0x130) answers.
const NAME: u32 = 0x0123_4567;

// The exe's globals.
const FLOAT_HALF: u32 = 0x0101_6248;
const FLOAT_TWO: u32 = 0x0101_62c0;
const FLOAT_HUNDRED: u32 = 0x0101_6410;
const FLOAT_QUARTER: u32 = 0x0101_622c;
const ALPHA_DIVISOR: u32 = 0x0101_7a40;
const LOD_NAME: u32 = 0x0103_1630;
const AUTO_NAME: u32 = 0x0103_161c;

// The type descriptors the casts name.
const TYPE_TES_SOUND: u32 = 0x0118_32fc;
const TYPE_SPELL_ITEM: u32 = 0x0118_3060;
const TYPE_TES_WATER_FORM: u32 = 0x0118_4118;

const SIG_EDID: u32 = 0x4449_4445;
const SIG_OBND: u32 = 0x444e_424f;
const SIG_FULL: u32 = 0x4c4c_5546;
const SIG_DATA: u32 = 0x4154_4144;
const SIG_DNAM: u32 = 0x4d41_4e44;
const SIG_ANAM: u32 = 0x4d41_4e41;
const SIG_FNAM: u32 = 0x4d41_4e46;
const SIG_GNAM: u32 = 0x4d41_4e47;
const SIG_MNAM: u32 = 0x4d41_4e4d;
const SIG_NNAM: u32 = 0x4d41_4e4e;
const SIG_SNAM: u32 = 0x4d41_4e53;
const SIG_XNAM: u32 = 0x4d41_4e58;
const SIG_OTHER: u32 = 0x5858_5858;

// The water form's fields.
const ALPHA: u32 = 0x70;
const FLAGS: u32 = 0x71;
const MATERIAL: u32 = 0x74;
const SOUND: u32 = 0x7c;
const SNAM_WORD: u32 = 0x80;
const SHADER_DATA: u32 = 0x84;
const NOISE_TEXTURE: u32 = 0x64;
const WEATHER: u32 = 0x148;
const SPELL: u32 = 0x178;
const POINTER_17C: u32 = 0x17c;
const PLACEABLE_AUTO: u32 = 0x180;
const PLACEABLE_LOD: u32 = 0x184;
const SIZE: u32 = 0x194;

struct Draw(u32);

impl Draw {
    fn next(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (self.0 >> 16) % n
    }
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn none(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn answer(e: &Engine, k: u32) -> u32 {
    e.mem.u32(CONTROL + 4 * k)
}

fn set_answer(e: &mut Engine, k: u32, value: u32) {
    e.mem.set_u32(CONTROL + 4 * k, value);
}

/// Appends a word to the log.
fn log(e: &mut Engine, word: u32) {
    let end = answer(e, A_LOG_END);
    e.mem.set_u32(LOG + end, word);
    set_answer(e, A_LOG_END, end + 4);
}

/// `n` bytes of `0x6b`.
fn block(e: &mut Engine, n: u32) -> u32 {
    let b = e.mem.alloc(n);
    for i in 0..n {
        e.mem.set_u8(b + i, 0x6b);
    }
    b
}

fn c_string(e: &mut Engine, at: u32, text: &[u8]) {
    for (i, b) in text.iter().chain(&[0]).enumerate() {
        e.mem.set_u8(at + i as u32, *b);
    }
}

/// The globals and the stand-ins no family holds.
fn world(e: &mut Engine) {
    e.map(CONTROL, 0x1000);
    e.map(0x0101_6000, 0x2000);
    e.map(0x0103_1000, 0x1000);
    e.mem.set_f32(FLOAT_HALF, 1.5);
    e.mem.set_f32(FLOAT_TWO, 0.25);
    e.mem.set_f32(FLOAT_HUNDRED, 2.0);
    e.mem.set_f32(FLOAT_QUARTER, -0.5);
    e.mem.set_f64(ALPHA_DIVISOR, 255.0);
    c_string(e, LOD_NAME, b"PlaceableLODWater");
    c_string(e, AUTO_NAME, b"PlaceableAutoWater");
    for slot in SLOTS {
        e.register(VT_FN + slot, none);
    }
    e.register(VT_FN + 0xc, |e, _| ret(answer(e, A_TEXTURE_DIFFERS)));
    e.register(VT_FN + 0x130, |_, _| ret(NAME));
    // The components' constructors, destructors and loads, the strings.
    for addr in [
        0x0040_2d00,
        0x0047_fdc0,
        0x0048_e270,
        0x0040_37b0,
        0x0057_e9c0,
        0x004f_15a0,
        0x0040_37d0,
        0x0048_e2e0,
        0x0047_fdf0,
        0x0059_1300,
        0x0048_7050,
        0x0048_e3d0,
        0x0048_7010,
        0x005b_5e40,
        0x0040_1030,
    ] {
        e.register(addr, none);
    }
    // The string set keeps the text in the string's word; the `SNAM` store and getter use +0x80.
    e.register(0x0040_37f0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0] ^ a[1])
    });
    e.register(0x004f_ebd0, |e, a| {
        e.mem.set_u32(a[0] + SNAM_WORD, a[1]);
        Ret::default()
    });
    e.register(0x0040_7840, |e, a| ret(e.mem.u32(a[0] + SNAM_WORD)));
    e.register(0x0048_cee0, |e, a| ret(e.mem.u32(a[0] + 4) & 0xff));
    e.register(0x0040_8da0, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register(0x0040_48e0, |e, a| ret(e.mem.u32(a[0]) & 0x3f));
    // The cast: the object, unless the case makes casts to its type fail.
    e.register(0x00ec_43fb, |e, a| {
        let bit = match a[3] {
            TYPE_TES_SOUND => 1,
            TYPE_SPELL_ITEM => 2,
            TYPE_TES_WATER_FORM => 4,
            _ => 8,
        };
        ret(if answer(e, A_CAST_FAILS) & bit != 0 {
            0
        } else {
            a[0]
        })
    });
}

/// The forms family's members the record functions call, stood in (so the Diff can't name it).
fn form_stand_ins(e: &mut Engine) {
    for addr in [
        0x0048_3370,
        0x0048_3630,
        0x0048_5110,
        0x0048_4ab0,
        0x0048_55a0,
        0x0048_56f0,
        0x0048_58f0,
        0x0048_5910,
        0x0048_5e00,
        0x0048_5990,
        0x0048_5680,
        0x0048_51b0,
        0x0048_4490,
    ] {
        e.register(addr, none);
    }
    e.register(0x0048_6620, |e, _| ret(answer(e, A_EXPECTED_SIZE)));
    e.register(0x0048_4e60, |_, a| ret(a[1] & 0x7));
    e.register(0x0048_5d50, |e, a| {
        let id = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], id | (a[1] << 24));
        Ret::default()
    });
    e.register(0x0048_39c0, |e, a| {
        ret(if a[0] & answer(e, A_NOT_FOUND) != 0 {
            0
        } else if a[0] == answer(e, A_SPELL_ID) {
            answer(e, A_SPELL)
        } else {
            a[0] ^ 0x5000_0000
        })
    });
    e.register(0x0048_5270, |e, _| ret(answer(e, A_COMPONENTS_DIFFER)));
    // The id array's words, logged.
    e.register(0x0048_5710, |e, a| {
        log(e, a[0]);
        for i in 0..a[2] {
            let id = e.mem.u32(a[1] + 4 * i);
            log(e, id);
        }
        Ret::default()
    });
}

/// A water form: `0x6b` bytes, the vtable at +0 and at the noise texture's +0x64.
fn water(e: &mut Engine) -> u32 {
    let vtable = vtable(e);
    let this = block(e, SIZE);
    e.mem.set_u32(this, vtable);
    e.mem.set_u32(this + NOISE_TEXTURE, vtable);
    this
}

fn vtable(e: &mut Engine) -> u32 {
    let vtable = e.mem.alloc(0x140);
    for slot in SLOTS {
        e.mem.set_u32(vtable + slot, VT_FN + slot);
    }
    vtable
}

/// A form with its id at +0xc.
fn form_with_id(e: &mut Engine, id: u32) -> u32 {
    let form = block(e, 0x10);
    e.mem.set_u32(form + 0xc, id);
    form
}

/// What every Diff here shares: the leaves named, the calls that go by address listed.
trait Water {
    fn water(self) -> Diff;
    fn flag_setter(self) -> Diff;
}

impl Water for Diff {
    fn water(self) -> Diff {
        self.family(&LEAVES).goes_by_address(BY_ADDRESS)
    }

    /// A placeable water flag setter: any object, a byte on, off or all set.
    fn flag_setter(self) -> Diff {
        self.water()
            .family(&FORMS)
            .inputs(&[Input::Word, Input::Of(&[0, 1, 0xff])])
            .setup(|e, case| {
                world(e);
                placeable_stand_ins(e);
                vec![case.word(0), case.word(1)]
            })
    }
}

#[test]
fn shader_data_construct() {
    Diff::new(entry!(0x0057_e9a0, water_form::shader_data_construct(u32) -> u32))
        .water()
        .family(&FORMS)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            vec![block(e, 0xc4)]
        })
        .run()
        .assert_same();
}

#[test]
fn construct() {
    Diff::new(entry!(0x0057_eba0, water_form::construct(u32) -> u32))
        .water()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            form_stand_ins(e);
            if case.word(0) == 1 {
                e.mem.set_u32(FLOAT_HALF, 0x7f80_0001);
                e.mem.set_u32(FLOAT_TWO, 0xff80_0000);
            }
            vec![block(e, SIZE)]
        })
        .run()
        .assert_same();
}

#[test]
fn scalar_deleting_destructor() {
    Diff::new(entry!(0x0057_ede0, water_form::scalar_deleting_destructor(u32, u32) -> u32))
        .water()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_ffff])])
        .setup(|e, case| {
            world(e);
            e.register(0x0057_ee10, none);
            vec![water(e), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn destructor() {
    Diff::new(entry!(0x0057_ee10, water_form::destructor(u32)))
        .water()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            form_stand_ins(e);
            e.register(0x0066_b0d0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                ret(a[0])
            });
            e.register(0x0045_cec0, none);
            let this = water(e);
            e.mem
                .set_u32(this + POINTER_17C, case.word(0) * 0x0200_0000);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn shader_data() {
    Diff::new(entry!(0x0057_eef0, water_form::shader_data(u32) -> u32))
        .water()
        .family(&FORMS)
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

#[test]
fn init_values() {
    Diff::new(entry!(0x0057_ef10, water_form::init_values(u32)))
        .water()
        .family(&FORMS)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            vec![water(e)]
        })
        .run()
        .assert_same();
}

/// The `Load` scenarios: 0 not a `WATR`; 1 and 2 every chunk (the `DATA` chunk the size the
/// components take, then another); 3 a null form with only a `FULL` chunk; 4 no chunk.
const LOAD_SCENARIOS: &[u32] = &[0, 1, 2, 3, 4];

/// The chunks of scenarios 1 and 2 with their sizes.
const ALL_CHUNKS: &[(u32, u32)] = &[
    (SIG_EDID, 0x21),
    (SIG_OBND, 0xc),
    (SIG_FULL, 0x8),
    (SIG_DATA, 0x10),
    (SIG_DNAM, 0xc4),
    (SIG_ANAM, 1),
    (SIG_FNAM, 1),
    (SIG_GNAM, 0xc),
    (SIG_MNAM, 0x13),
    (SIG_NNAM, 0x9),
    (SIG_SNAM, 4),
    (SIG_XNAM, 4),
    (SIG_OTHER, 4),
];

fn load_stand_ins(e: &mut Engine) {
    e.register(0x0047_2660, |e, _| ret(answer(e, A_FORM_TYPE)));
    e.register(0x0047_26b0, |e, _| {
        let i = answer(e, A_CHUNK_INDEX);
        ret(e.mem.u32(SCRIPT + 8 * i))
    });
    e.register(0x0047_26f0, |e, _| {
        let i = answer(e, A_CHUNK_INDEX) + 1;
        set_answer(e, A_CHUNK_INDEX, i);
        let more = e.mem.u32(SCRIPT + 8 * i) != 0 || answer(e, A_ENDS_BY_NEXT) == 0;
        ret(u32::from(more))
    });
    e.register(0x0040_1660, |e, _| {
        let i = answer(e, A_CHUNK_INDEX);
        ret(e.mem.u32(SCRIPT + 8 * i + 4))
    });
    e.register(0x0040_1680, |e, _| ret(answer(e, A_SWAPS)));
    // The chunk's bytes: as many as asked, or the whole chunk for 0, each from its turn.
    e.register(0x0047_2890, |e, a| {
        let i = answer(e, A_CHUNK_INDEX);
        let size = e.mem.u32(SCRIPT + 8 * i + 4);
        let n = if a[2] == 0 { size } else { a[2].min(size) };
        for k in 0..n {
            e.mem.set_u8(a[1] + k, (0x31 + 7 * i + 13 * k) as u8);
        }
        if n > 0 && a[2] == 0 {
            e.mem.set_u8(a[1] + n - 1, 0);
        }
        Ret::default()
    });
    e.register(0x0047_27f0, |e, a| {
        let i = answer(e, A_CHUNK_INDEX);
        e.mem.set_u32(a[1], 0x0102_0300 + i);
        Ret::default()
    });
    e.register(0x0048_61f0, |e, a| {
        for k in 0..a[3] {
            e.mem.set_u8(a[2] + k, (0x80 + 3 * k) as u8);
        }
        Ret::default()
    });
}

#[test]
fn load() {
    Diff::new(entry!(0x0057_ef80, water_form::load(u32, u32) -> bool))
        .water()
        .inputs(&[
            Input::Of(LOAD_SCENARIOS),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            world(e);
            form_stand_ins(e);
            load_stand_ins(e);
            let scenario = case.word(0);
            set_answer(e, A_SWAPS, case.word(1));
            set_answer(e, A_ENDS_BY_NEXT, case.word(2));
            if case.word(3) == 1 {
                e.mem.set_u32(FLOAT_HUNDRED, 0x7f80_0001);
                e.mem.set_u32(FLOAT_QUARTER, 0x7fc0_1234);
            }
            set_answer(e, A_FORM_TYPE, if scenario == 0 { 0x0b4d } else { 0x0c4e });
            set_answer(e, A_EXPECTED_SIZE, if scenario == 1 { 0x10 } else { 0x30 });
            let chunks: &[(u32, u32)] = match scenario {
                1 | 2 => ALL_CHUNKS,
                3 => &[(SIG_FULL, 8)],
                _ => &[],
            };
            for (i, (chunk, size)) in chunks.iter().chain(&[(0, 0)]).enumerate() {
                e.mem.set_u32(SCRIPT + 8 * i as u32, *chunk);
                e.mem.set_u32(SCRIPT + 8 * i as u32 + 4, *size);
            }
            let this = if scenario == 3 { 0 } else { water(e) };
            let file = block(e, 0x300);
            vec![this, file]
        })
        .run()
        .assert_same();
}

#[test]
fn shader_data_swap() {
    Diff::new(entry!(0x0057_f3a0, water_form::shader_data_swap(u32)))
        .water()
        .family(&FORMS)
        .inputs(&[Input::Of(&[1, 2, 3])])
        .setup(|e, case| {
            world(e);
            let data = e.mem.alloc(0xc8);
            let mut d = Draw(case.word(0));
            for k in 0..0xc8 {
                let byte = d.next(0x100) as u8;
                e.mem.set_u8(data + k, byte);
            }
            vec![data]
        })
        .run()
        .assert_same();
}

#[test]
fn set_spell() {
    Diff::new(entry!(0x0057_f890, water_form::set_spell(u32, u32)))
        .water()
        .family(&FORMS)
        .inputs(&[Input::Of(&[0]), Input::Word])
        .setup(|e, case| {
            world(e);
            vec![water(e), case.word(1)]
        })
        .run()
        .assert_same();
}

/// An effect: its code at +0, its magnitude at +8 and its setting (flags at +0) at +0x14.
fn effect(e: &mut Engine, d: &mut Draw) -> u32 {
    let effect = block(e, 0x18);
    let code = [0x36, 0x10, 0x11][d.next(3) as usize];
    e.mem.set_u32(effect, code);
    e.mem.set_u32(effect + 8, 0x100 + d.next(0x100));
    let setting = block(e, 4);
    e.mem.set_u32(setting, (d.next(2) * 4) | d.next(2));
    e.mem.set_u32(effect + 0x14, setting);
    effect
}

/// A spell whose effect list (its node at +0x24: the item at +0x28, the next at +0x2c) holds
/// none to five effects, now and then a null one.
fn spell(e: &mut Engine, d: &mut Draw) -> u32 {
    let spell = block(e, 0x30);
    let count = d.next(6);
    let mut item_at = spell + 0x28;
    e.mem.set_u32(item_at, 0);
    e.mem.set_u32(item_at + 4, 0);
    for k in 0..count {
        let item = if d.next(6) == 0 { 0 } else { effect(e, d) };
        e.mem.set_u32(item_at, item);
        if k + 1 < count {
            let next = block(e, 8);
            e.mem.set_u32(item_at + 4, next);
            item_at = next;
        } else {
            e.mem.set_u32(item_at + 4, 0);
        }
    }
    spell
}

/// The seeds `0..N` of the drawn cases.
const fn seeds<const N: usize>() -> [u32; N] {
    let mut out = [0; N];
    let mut i = 0;
    while i < N {
        out[i] = i as u32;
        i += 1;
    }
    out
}

const INIT_ITEM_SEEDS: [u32; 96] = seeds();
const SAVE_SEEDS: [u32; 32] = seeds();

#[test]
fn init_item() {
    Diff::new(entry!(0x0057_f8b0, water_form::init_item(u32)))
        .water()
        .inputs(&[Input::Of(&INIT_ITEM_SEEDS)])
        .setup(|e, case| {
            world(e);
            form_stand_ins(e);
            e.register(0x0040_13e0, |e, _| ret(answer(e, A_FLAG_8)));
            e.register(0x0040_3ea0, |e, a| {
                ret(if a[0] == 0 { 0xff } else { e.mem.u32(a[0]) })
            });
            e.register(0x0040_3e60, |e, a| {
                ret(u32::from(e.mem.u32(a[0]) & a[1] != 0))
            });
            e.register(0x0040_4390, |e, a| ret(e.mem.u32(a[0] + 8)));
            let mut d = Draw(case.word(0) + 1);
            set_answer(e, A_FLAG_8, u32::from(d.next(8) == 0));
            set_answer(e, A_CAST_FAILS, d.next(16));
            set_answer(e, A_NOT_FOUND, [0, 0, 0x10, 0x20][d.next(4) as usize]);
            let this = water(e);
            e.mem.set_u32(this + 0xc, 0x0000_0a01);
            let spell_form = spell(e, &mut d);
            let spell_id = 0x0001_2340 + d.next(0x10);
            e.mem.set_u32(this + SOUND, d.next(2) * 0x0002_2210);
            let spell_field = if d.next(4) == 0 { 0 } else { spell_id };
            e.mem.set_u32(this + SPELL, spell_field);
            set_answer(e, A_SPELL, spell_form);
            // The id the look-up sees: the file index (`GetFile(-1)`'s stand-in answers 7) in
            // the top byte.
            set_answer(e, A_SPELL_ID, spell_id | 0x0700_0000);
            for i in 0..3 {
                let id = if d.next(3) == 0 { 0 } else { 0x0003_3300 + i };
                e.mem.set_u32(this + WEATHER + 4 * i, id);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn save() {
    Diff::new(entry!(0x0057_fbf0, water_form::save(u32)))
        .water()
        .inputs(&[Input::Of(&SAVE_SEEDS)])
        .setup(|e, case| {
            world(e);
            form_stand_ins(e);
            e.register(0x0040_1500, |e, _| ret(answer(e, A_BIG_ENDIAN)));
            let mut d = Draw(case.word(0) + 7);
            set_answer(e, A_BIG_ENDIAN, d.next(2));
            let this = water(e);
            e.mem.set_u8(this + ALPHA, d.next(0x100) as u8);
            e.mem.set_u8(this + FLAGS, d.next(0x100) as u8);
            let material = if d.next(3) == 0 {
                0
            } else {
                0x0100_0000 + d.next(0x1000)
            };
            e.mem.set_u32(this + MATERIAL, material);
            for k in 0..0xc4 {
                let byte = d.next(0x100) as u8;
                e.mem.set_u8(this + SHADER_DATA + k, byte);
            }
            for field in [SOUND, SPELL, WEATHER, WEATHER + 4, WEATHER + 8] {
                let form = if d.next(2) == 0 {
                    0
                } else {
                    form_with_id(e, 0x0700_0000 + field)
                };
                e.mem.set_u32(this + field, form);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn material_text() {
    Diff::new(entry!(0x0057_fda0, water_form::material_text(u32) -> u32))
        .water()
        .family(&FORMS)
        .inputs(&[Input::Of(&[0, 0x0100_0010])])
        .setup(|e, case| {
            world(e);
            let this = water(e);
            e.mem.set_u32(this + MATERIAL, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

/// A water form with drawn bytes everywhere but its vtables, its material text word and its
/// pointers to forms.
fn drawn_water(e: &mut Engine, d: &mut Draw) -> u32 {
    let this = water(e);
    for k in 4..SIZE {
        if !(NOISE_TEXTURE..NOISE_TEXTURE + 4).contains(&k) {
            let byte = d.next(0x100) as u8;
            e.mem.set_u8(this + k, byte);
        }
    }
    this
}

#[test]
fn copy() {
    Diff::new(entry!(0x0057_fde0, water_form::copy(u32, u32)))
        .water()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            world(e);
            form_stand_ins(e);
            let mut d = Draw(case.word(0) + 3);
            set_answer(e, A_CAST_FAILS, u32::from(case.word(0) == 0) * 4);
            let this = drawn_water(e, &mut d);
            let other = drawn_water(e, &mut d);
            if case.word(0) == 1 {
                e.mem.set_u32(other + MATERIAL, 0);
            }
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn spell_getter() {
    Diff::new(entry!(0x0057_fed0, water_form::spell(u32) -> u32))
        .water()
        .family(&FORMS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            let this = water(e);
            e.mem.set_u32(this + SPELL, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn set_material() {
    Diff::new(entry!(0x0057_fef0, water_form::set_material(u32, u32) -> u32))
        .water()
        .family(&FORMS)
        .inputs(&[Input::Of(&[0]), Input::Word])
        .setup(|e, case| {
            world(e);
            vec![water(e), case.word(1)]
        })
        .run()
        .assert_same();
}

/// What `compare` cases change in the other form: 0 nothing; then one difference each, in the
/// order the compare tests them (the cast, the components, flags, alpha, the shader data's last
/// byte, the texture, the `SNAM` word, the material text, the spell, the last weather form).
const COMPARE_CASES: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

#[test]
fn compare() {
    Diff::new(entry!(0x0057_ff10, water_form::compare(u32, u32) -> bool))
        .water()
        .inputs(&[Input::Of(COMPARE_CASES), Input::Of(&[1, 2])])
        .setup(|e, case| {
            world(e);
            form_stand_ins(e);
            let mut d = Draw(case.word(1));
            let this = drawn_water(e, &mut d);
            let other = water(e);
            for k in 4..SIZE {
                let byte = e.mem.u8(this + k);
                e.mem.set_u8(other + k, byte);
            }
            e.mem
                .set_u32(other + NOISE_TEXTURE, e.mem.u32(this + NOISE_TEXTURE));
            match case.word(0) {
                1 => set_answer(e, A_CAST_FAILS, 4),
                2 => set_answer(e, A_COMPONENTS_DIFFER, 0x100 | 1),
                3 => e.mem.set_u8(other + FLAGS, e.mem.u8(this + FLAGS) ^ 1),
                4 => e.mem.set_u8(other + ALPHA, e.mem.u8(this + ALPHA) ^ 0x80),
                5 => {
                    let at = other + SHADER_DATA + 0xc3;
                    e.mem.set_u8(at, e.mem.u8(at) ^ 1);
                }
                6 => set_answer(e, A_TEXTURE_DIFFERS, 0x100 | 1),
                7 => e
                    .mem
                    .set_u32(other + SNAM_WORD, e.mem.u32(this + SNAM_WORD) ^ 1),
                8 => e.mem.set_u32(other + MATERIAL, 0),
                9 => e.mem.set_u32(other + SPELL, e.mem.u32(this + SPELL) ^ 4),
                10 => {
                    let at = other + WEATHER + 0xb;
                    e.mem.set_u8(at, e.mem.u8(at) ^ 0x40);
                }
                _ => {}
            }
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn dangerous() {
    Diff::new(entry!(0x0058_0060, water_form::dangerous(u32) -> bool))
        .water()
        .family(&FORMS)
        .inputs(&[Input::Of(&[0, 1, 2, 0xfe, 0xff])])
        .setup(|e, case| {
            world(e);
            let this = water(e);
            e.mem.set_u8(this + FLAGS, case.word(0) as u8);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn noise_name_length() {
    Diff::new(entry!(0x0058_0080, water_form::noise_name_length(u32) -> u32))
        .water()
        .family(&FORMS)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            vec![water(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn noise_name() {
    Diff::new(entry!(0x0058_00a0, water_form::noise_name(u32) -> u32))
        .water()
        .family(&FORMS)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            vec![water(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn set_pointer_17c() {
    Diff::new(entry!(0x0058_00c0, water_form::set_pointer_17c(u32, u32) -> u32))
        .water()
        .family(&FORMS)
        .inputs(&[Input::Of(&[0]), Input::Word])
        .setup(|e, case| {
            world(e);
            e.register(0x0066_b0d0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                ret(a[0] ^ 0x10)
            });
            vec![water(e), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_pointer_17c() {
    Diff::new(entry!(0x0058_00e0, water_form::copy_pointer_17c(u32, u32) -> u32))
        .water()
        .family(&FORMS)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            e.register(0x006e_5cc0, |e, a| {
                let word = e.mem.u32(a[1]);
                e.mem.set_u32(a[0], word);
                ret(a[0] ^ 0x20)
            });
            let target = block(e, 4);
            vec![water(e), target]
        })
        .run()
        .assert_same();
}

#[test]
fn alpha_fraction() {
    Diff::new(entry!(0x0058_0100, water_form::alpha_fraction(u32) -> f32))
        .water()
        .family(&FORMS)
        .inputs(&[
            Input::Of(&[0, 1, 0x4b, 0x80, 0xff]),
            Input::Of(&[0, 1, 2, 3, 4, 5]),
        ])
        .setup(|e, case| {
            world(e);
            let divisor = match case.word(1) {
                1 => 3.0,
                2 => 0.0,
                3 => f64::from_bits(0x0000_0000_0000_0001),
                4 => f64::NAN,
                5 => 1e-40,
                _ => 255.0,
            };
            e.mem.set_f64(ALPHA_DIVISOR, divisor);
            let this = water(e);
            e.mem.set_u8(this + ALPHA, case.word(0) as u8);
            vec![this]
        })
        .run()
        .assert_same();
}

/// The placeable water stand-ins: the allocator (failing when the case says), the constructor (the
/// vtable stored), the flag setters, the string copy.
fn placeable_stand_ins(e: &mut Engine) {
    e.register(0x0040_1000, |e, a| {
        if answer(e, A_ALLOC_FAILS) != 0 {
            return ret(0);
        }
        ret(block(e, a[0]))
    });
    e.register(0x004f_c1b0, |e, a| {
        let vtable = vtable(e);
        e.mem.set_u32(a[0], vtable);
        ret(a[0])
    });
    e.register(0x004f_c990, |_, a| ret(a[1] ^ a[2]));
    for addr in [
        0x004f_c360,
        0x004f_c380,
        0x004f_c3a0,
        0x004f_c3c0,
        0x004f_c3e0,
        0x004f_c450,
        0x0058_9f50,
    ] {
        e.register(addr, none);
    }
    e.register(0x0040_6d00, |e, a| {
        for k in 0..a[1] {
            let b = e.mem.u8(a[2] + k);
            e.mem.set_u8(a[0] + k, b);
            if b == 0 {
                break;
            }
        }
        Ret::default()
    });
}

/// 0: made already; 1: made now; 2: made now, the allocation failing (a null placeable, whose
/// vtable the null page holds).
fn placeable_case(e: &mut Engine, case: u32, slot: u32) -> u32 {
    world(e);
    form_stand_ins(e);
    placeable_stand_ins(e);
    let this = water(e);
    e.mem
        .set_u32(this + slot, if case == 0 { 0x0444_0000 } else { 0 });
    if case == 2 {
        set_answer(e, A_ALLOC_FAILS, 1);
        e.map(0, 0x1000);
        let vtable = vtable(e);
        e.mem.set_u32(0, vtable);
    }
    this
}

#[test]
fn placeable_auto_water() {
    Diff::new(entry!(0x0058_0130, water_form::placeable_auto_water(u32) -> u32))
        .water()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| vec![placeable_case(e, case.word(0), PLACEABLE_AUTO)])
        .run()
        .assert_same();
}

#[test]
fn placeable_lod_water() {
    Diff::new(entry!(0x0058_0330, water_form::placeable_lod_water(u32) -> u32))
        .water()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| vec![placeable_case(e, case.word(0), PLACEABLE_LOD)])
        .run()
        .assert_same();
}

#[test]
fn placeable_flag_10() {
    Diff::new(entry!(0x0058_02d0, water_form::placeable_flag_10(u32, u8)))
        .flag_setter()
        .run()
        .assert_same();
}

#[test]
fn placeable_flag_20() {
    Diff::new(entry!(0x0058_02f0, water_form::placeable_flag_20(u32, u8)))
        .flag_setter()
        .run()
        .assert_same();
}

#[test]
fn placeable_flag_400() {
    Diff::new(entry!(0x0058_0310, water_form::placeable_flag_400(u32, u8) -> u32))
        .flag_setter()
        .run()
        .assert_same();
}

#[test]
fn placeable_flag_2() {
    Diff::new(entry!(0x0058_0540, water_form::placeable_flag_2(u32, u8)))
        .flag_setter()
        .run()
        .assert_same();
}

#[test]
fn placeable_flag_80() {
    Diff::new(entry!(0x0058_0560, water_form::placeable_flag_80(u32, u8)))
        .flag_setter()
        .run()
        .assert_same();
}

#[test]
fn placeable_flag_100() {
    Diff::new(entry!(0x0058_0580, water_form::placeable_flag_100(u32, u8)))
        .flag_setter()
        .run()
        .assert_same();
}

#[test]
fn placeable_flag_8000000() {
    Diff::new(entry!(
        0x0058_05a0,
        water_form::placeable_flag_8000000(u32, u8)
    ))
    .flag_setter()
    .run()
    .assert_same();
}
