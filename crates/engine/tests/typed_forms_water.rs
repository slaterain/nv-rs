//! The differential test of `TESWaterForm`'s unit (`engine_typed::forms::water_form`) against its
//! translation (`teswaterform.rs`).
//!
//! The natives the unit calls run as themselves: `TESForm`'s (the constructor and destructor,
//! `LoadForm`, flag 8, the components' data size and load, the file, the compile index, the form
//! map lookup, the record writer, the components' copy and compare, `SetTemporary`), the
//! allocator, the free, `__RTDynamicCast` (over RTTI records the world builds), `memcpy`, `memcmp`
//! and the other families' `NiPointer`, colour and frame functions. The forms are blocks of `0x6b`
//! with the fields each test sets and a vtable per class; the form map is a real map whose hash and
//! key test are stand-ins. The globals the unit reads (the default floats, the alpha's divisor,
//! the placeable waters' names, `TESForm`'s registries, the record writer's buffer and byte order)
//! are written in each world, some cases with a signalling NaN.
//!
//! What stands in: the memory manager's allocate (failing on the call a case names) and free, the
//! record writer's resize, the form map's hash, key test and removal, the files' chunk calls (a
//! script of chunks per case), the components' constructors, destructors, loads, saves, copy and
//! compare, the strings, the log, the placeable water's functions, the effect items' getters and
//! the vtable slots. Each stand-in answers from the memory the case built, so the comparison sees
//! every word handed out.

#[path = "rtti/records.rs"]
mod rtti_records;

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf::LEAVES;
use engine_typed::ai::AI;
use engine_typed::animation::ANIMATION;
use engine_typed::crt::CRT;
use engine_typed::dispatch::DISPATCH;
use engine_typed::draw_f::DRAW_F;
use engine_typed::extra_data::EXTRA_DATA;
use engine_typed::forms::{water_form, FORMS};
use engine_typed::save::SAVE;
use engine_typed::scene::SCENE;
use rtti_records::Rtti;

/// The one-line bodies `TESForm`'s natives and this unit do in place (as `typed_forms.rs` lists
/// them): their translations run, and they are left out of the translation's calls. The word swap
/// (`00401080`) is not here: the unit calls it itself, so only the save, which reaches it below its
/// own level, leaves it out.
const IN_PLACE: &[u32] = &[
    0x0040_1170, // the form type
    0x0040_77c0, // temporary
    0x0046_0340, // flag 2
    0x0046_0140, // the list's first node
    0x0040_1500, // the big-endian byte
    0x0040_7a90, // the half swap
    0x0041_41e0, // the chunk header's swap
    0x0047_0650, // FORM::Endian
    0x0047_0bb0, // the record version
    0x0047_3070, // the record writer's buffer
    0x0047_3080, // and its size
    0x0047_c850, // the save/load stub
    0x0047_3250, // the file's compile index
    0x0040_1660, // the file's chunk size
    0x0040_1680, // the file's big-endian byte
    0x0040_2d30, // the base component's constructor
    0x0096_a2d0, // the empty list's
    0x0040_1020, // the memory manager (the reallocation's)
    0x0047_c050, // the component collection's
    0x0044_0e30, // the form type's name
];
const SWAP_WORD: u32 = 0x0040_1080;

/// Where the stand-ins find their answers and keep what they were handed.
const CONTROL: u32 = 0x0350_0000;
/// Answer words, by index.
const A_FORM_TYPE: u32 = 0;
const A_CHUNK_INDEX: u32 = 1;
const A_ENDS_BY_NEXT: u32 = 2;
const A_FLAG_8: u32 = 3;
const A_COMPONENTS_DIFFER: u32 = 4;
const A_TEXTURE_DIFFERS: u32 = 5;
const A_NEW_COUNT: u32 = 6;
const A_NEW_FAILS_AT: u32 = 7;
const A_LOG_END: u32 = 8;
/// The chunk script (type and size by turn, ending with a 0 type).
const SCRIPT: u32 = CONTROL + 0x100;
/// The log of what the stand-ins were handed through pointers.
const LOG: u32 = CONTROL + 0x400;
/// The vtables, one per class (`VTABLES + 0x200 * class`, the locator in the word before).
const VTABLES: u32 = CONTROL + 0x1004;
/// The form map, its vtable (hash, key test) and its 8 buckets.
const MAP: u32 = CONTROL + 0x2000;
const MAP_VTABLE: u32 = CONTROL + 0x2100;
const MAP_TABLE: u32 = CONTROL + 0x2200;
/// The reference-counted objects' vtable (slot 4 deletes).
const REF_VTABLE: u32 = CONTROL + 0x2400;
const RTTI_AREA: u32 = 0x0351_0000;

/// Stand-in function addresses: the vtable slot at `s` holds `VT_FN + s`.
const VT_FN: u32 = 0x00ff_4000;
const SLOTS: &[u32] = &[0x8, 0xc, 0xdc, 0xe0, 0x130, 0x134];
const MAP_FN: u32 = 0x00ff_5000;
const REF_DELETE: u32 = 0x00ff_6004;
/// What the name slot (0x130) answers.
const NAME: u32 = 0x0123_4567;

/// The classes the RTTI records give.
const PLAIN: u32 = 0;
const WATER: u32 = 1;
const SOUND_FORM: u32 = 2;
const SPELL_FORM: u32 = 3;

// The exe's globals.
const FLOAT_HALF: u32 = 0x0101_6248;
const FLOAT_TWO: u32 = 0x0101_62c0;
const FLOAT_HUNDRED: u32 = 0x0101_6410;
const FLOAT_QUARTER: u32 = 0x0101_622c;
const ALPHA_DIVISOR: u32 = 0x0101_7a40;
const LOD_NAME: u32 = 0x0103_1630;
const AUTO_NAME: u32 = 0x0103_161c;
const EMPTY_TEXT: u32 = 0x0101_1584;
/// `TESForm`'s globals: the form-type table checked, the form count, the form map, the record
/// writer's byte order; the form-type table's `WATR` entry (its tag at +8).
const FORM_TABLE_CHECKED: u32 = 0x011c_54b8;
const BIG_ENDIAN: u32 = 0x011c_54ba;
const FORM_COUNT: u32 = 0x011c_54bc;
const FORM_MAP: u32 = 0x011c_54c0;
const WATR_ENTRY: u32 = 0x0118_7000 + 0x4e * 12;

// The type descriptors the casts name: the unit's, then the components' `TESForm` casts to.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_SOUND: u32 = 0x0118_32fc;
const TYPE_SPELL_ITEM: u32 = 0x0118_3060;
const TYPE_TES_WATER_FORM: u32 = 0x0118_4118;
const CAST_TYPES: &[u32] = &[
    TYPE_TES_FORM,
    TYPE_TES_SOUND,
    TYPE_SPELL_ITEM,
    TYPE_TES_WATER_FORM,
    0x0118_6b88,
    0x0118_6b6c,
    0x0118_6c3c,
    0x0118_3274,
    0x0118_6bdc,
    0x0118_6c90,
    0x0118_6c74,
    0x0118_68d4,
];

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

// A file's fields: the current chunk's size, the byte-swapped byte, the compile index.
const FILE_CHUNK_SIZE_AT: u32 = 0x25c;
const FILE_SWAPPED_AT: u32 = 0x299;
const FILE_COMPILE_INDEX_AT: u32 = 0x40c;

// The water form's fields.
const FLAGS_WORD: u32 = 0x8;
const FORM_ID: u32 = 0xc;
const FILE_LIST: u32 = 0x10;
const POINTER_30: u32 = 0x30;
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

/// A heap block with its size in the word before it, for the resize.
fn heap_block(e: &mut Engine, size: u32) -> u32 {
    let b = e.mem.alloc(size.max(1) + 4);
    e.mem.set_u32(b, size);
    b + 4
}

fn text_length(e: &Engine, text: u32) -> u32 {
    let mut n = 0;
    while e.mem.u8(text + n) != 0 {
        n += 1;
    }
    n
}

/// A text of up to seven drawn letters.
fn drawn_text(e: &mut Engine, d: &mut Draw) -> u32 {
    let n = d.next(8);
    let text = e.mem.alloc(n + 1);
    for i in 0..n {
        let letter = b'a' + d.next(26) as u8;
        e.mem.set_u8(text + i, letter);
    }
    e.mem.set_u8(text + n, 0);
    text
}

fn vtable(class: u32) -> u32 {
    VTABLES + 0x200 * class
}

/// The globals, the vtables and their RTTI records, the form map and the stand-ins.
fn world(e: &mut Engine) {
    e.map(CONTROL, 0x3000);
    for page in [
        0x0101_1000,
        0x0101_6000,
        0x0101_7000,
        0x0103_1000,
        0x0118_7000,
        0x011c_3000,
        0x011c_5000,
        0x011d_d000,
        0x011d_e000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f32(FLOAT_HALF, 1.5);
    e.mem.set_f32(FLOAT_TWO, 0.25);
    e.mem.set_f32(FLOAT_HUNDRED, 2.0);
    e.mem.set_f32(FLOAT_QUARTER, -0.5);
    e.mem.set_f64(ALPHA_DIVISOR, 255.0);
    e.mem.set_cstr(LOD_NAME, b"PlaceableLODWater");
    e.mem.set_cstr(AUTO_NAME, b"PlaceableAutoWater");
    e.mem.set_cstr(EMPTY_TEXT, b"");
    e.mem.set_u32(FORM_COUNT, 5);
    e.mem.set_u8(FORM_TABLE_CHECKED, 1);
    e.mem.set_u32(WATR_ENTRY + 8, 0x5254_4157);

    // The vtables and their RTTI records: each class finds its own type only.
    Rtti::name_types(e, CAST_TYPES);
    let mut rtti = Rtti::new(e, RTTI_AREA, 0x1000);
    for (class, finds) in [
        (PLAIN, 0),
        (WATER, TYPE_TES_WATER_FORM),
        (SOUND_FORM, TYPE_TES_SOUND),
        (SPELL_FORM, TYPE_SPELL_ITEM),
    ] {
        let found: &[(u32, u32)] = if finds == 0 { &[] } else { &[(finds, 0)] };
        let locator = rtti.class(e, found, &[TYPE_TES_FORM]);
        Rtti::give(e, vtable(class), locator);
        for slot in SLOTS {
            e.mem.set_u32(vtable(class) + slot, VT_FN + slot);
        }
    }
    for slot in SLOTS {
        e.register(VT_FN + slot, none);
    }
    e.register(VT_FN + 0xc, |e, _| ret(answer(e, A_TEXTURE_DIFFERS)));
    e.register(VT_FN + 0x130, |_, _| ret(NAME));
    e.mem.set_u32(REF_VTABLE + 4, REF_DELETE);
    e.register(REF_DELETE, |e, a| {
        log(e, a[0]);
        Ret::default()
    });
    // The reference counts' interlocked imports.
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

    // The form map: `this`, then the key; 8 buckets by the key's low bits. Its removal logs the id.
    e.mem.set_u32(MAP, MAP_VTABLE);
    e.mem.set_u32(MAP + 4, 8);
    e.mem.set_u32(MAP + 8, MAP_TABLE);
    e.mem.set_u32(MAP_VTABLE + 4, MAP_FN + 4);
    e.mem.set_u32(MAP_VTABLE + 8, MAP_FN + 8);
    e.register(MAP_FN + 4, |_, a| ret(a[1] & 7));
    e.register(MAP_FN + 8, |_, a| ret(u32::from(a[1] == a[2])));
    e.mem.set_u32(FORM_MAP, MAP);
    e.register(0x0040_5430, |e, a| {
        log(e, a[1]);
        ret(0)
    });

    // The memory manager's allocate (failing on the call the case names), free and reallocate
    // (the record writer's resize).
    e.register(0x00aa_3e40, |e, a| {
        let count = answer(e, A_NEW_COUNT) + 1;
        set_answer(e, A_NEW_COUNT, count);
        if count == answer(e, A_NEW_FAILS_AT) {
            return ret(0);
        }
        ret(heap_block(e, a[1]))
    });
    e.register(0x00aa_4060, |e, a| {
        log(e, a[1]);
        ret(0)
    });
    e.register(0x00aa_4150, |e, a| {
        let grown = heap_block(e, a[2]);
        if a[1] != 0 {
            let old = e.mem.u32(a[1] - 4).min(a[2]);
            for i in 0..old {
                let b = e.mem.u8(a[1] + i);
                e.mem.set_u8(grown + i, b);
            }
        }
        ret(grown)
    });

    // The components' constructors, destructors and loads, the strings, the log; the file's form
    // load; the component collections' fill and copy, and their compare (answering the case's word).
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
        0x0047_2f60,
        0x0047_c070,
        0x0047_c600,
    ] {
        e.register(addr, none);
    }
    e.register(0x0047_c670, |e, _| ret(answer(e, A_COMPONENTS_DIFFER)));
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
    // The texture's name (the text at its +4) and its length; the string's length.
    e.register(0x0048_cee0, |e, a| {
        let text = e.mem.u32(a[0] + 4);
        ret(if text == 0 { 0 } else { text_length(e, text) })
    });
    e.register(0x0040_8da0, |e, a| {
        let text = e.mem.u32(a[0] + 4);
        ret(if text == 0 { EMPTY_TEXT } else { text })
    });
    e.register(0x0040_48e0, |e, a| {
        let text = e.mem.u32(a[0]);
        ret(if text == 0 { 0 } else { text_length(e, text) })
    });
}

/// A water form: `0x6b` bytes, the water vtable at +0 and at the noise texture's +0x64, type 0x4E,
/// no flags, an id, no files, no `NiPointer`s held.
fn water(e: &mut Engine) -> u32 {
    let this = block(e, SIZE);
    e.mem.set_u32(this, vtable(WATER));
    e.mem.set_u8(this + 4, 0x4e);
    e.mem.set_u32(this + FLAGS_WORD, 0);
    e.mem.set_u32(this + FORM_ID, 0x0000_0a01);
    e.mem.set_u32(this + FILE_LIST, 0);
    e.mem.set_u32(this + FILE_LIST + 4, 0);
    e.mem.set_u32(this + POINTER_30, 0);
    e.mem.set_u32(this + NOISE_TEXTURE, vtable(WATER));
    e.mem.set_u32(this + POINTER_17C, 0);
    this
}

/// A form of `class` with its type and id, in the form map.
fn form(e: &mut Engine, class: u32, form_type: u8, id: u32) -> u32 {
    let f = block(e, 0x30);
    e.mem.set_u32(f, vtable(class));
    e.mem.set_u8(f + 4, form_type);
    e.mem.set_u32(f + FORM_ID, id);
    let node = e.mem.alloc(0xc);
    let bucket = MAP_TABLE + 4 * (id & 7);
    let first = e.mem.u32(bucket);
    e.mem.set_u32(node, first);
    e.mem.set_u32(node + 4, id);
    e.mem.set_u32(node + 8, f);
    e.mem.set_u32(bucket, node);
    f
}

/// A form with its id at +0xc.
fn form_with_id(e: &mut Engine, id: u32) -> u32 {
    let form = block(e, 0x10);
    e.mem.set_u32(form + FORM_ID, id);
    form
}

/// A reference-counted object holding `count` references.
fn ref_object(e: &mut Engine, count: u32) -> u32 {
    let object = e.mem.alloc(8);
    e.mem.set_u32(object, REF_VTABLE);
    e.mem.set_u32(object + 4, count);
    object
}

/// What every Diff here shares: the families the unit's calls reach, the in-place bodies left out.
trait Water {
    fn water(self) -> Diff;
    fn flag_setter(self) -> Diff;
}

impl Water for Diff {
    fn water(self) -> Diff {
        self.family(&FORMS)
            .family(&LEAVES)
            .family(&CRT)
            .family(&DRAW_F)
            .family(&SCENE)
            .family(&DISPATCH)
            .family(&EXTRA_DATA)
            .family(&ANIMATION)
            .family(&AI)
            .family(&SAVE)
            .ignore_calls(IN_PLACE)
    }

    /// A placeable water flag setter: any object, a byte on, off or all set.
    fn flag_setter(self) -> Diff {
        self.water()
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
            if case.word(0) == 1 {
                e.mem.set_u32(FLOAT_HALF, 0x7f80_0001);
                e.mem.set_u32(FLOAT_TWO, 0xff80_0000);
            }
            vec![block(e, SIZE)]
        })
        .run()
        .assert_same();
}

/// A water form for the destructors: temporary or not; the `NiPointer`s at +0x17C and +0x30
/// holding nothing, the last reference or one of two; its source file list empty or of two files.
fn destructed_water(e: &mut Engine, case: &Case) -> u32 {
    world(e);
    let this = water(e);
    e.mem.set_u32(this + FLAGS_WORD, case.word(0) * 0x4000);
    for (field, k) in [(POINTER_17C, 1), (POINTER_30, 2)] {
        let held = match case.word(k) {
            0 => 0,
            count => ref_object(e, count),
        };
        e.mem.set_u32(this + field, held);
    }
    if case.word(3) != 0 {
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, 0x0444_0002);
        e.mem.set_u32(node + 4, 0);
        e.mem.set_u32(this + FILE_LIST, 0x0444_0001);
        e.mem.set_u32(this + FILE_LIST + 4, node);
    }
    this
}

const DESTRUCTED: [Input; 4] = [
    Input::Of(&[0, 1]),
    Input::Of(&[0, 1, 2]),
    Input::Of(&[0, 1, 2]),
    Input::Of(&[0, 1]),
];

#[test]
fn scalar_deleting_destructor() {
    Diff::new(entry!(0x0057_ede0, water_form::scalar_deleting_destructor(u32, u32) -> u32))
        .water()
        .inputs(&[
            DESTRUCTED[0],
            Input::Of(&[0, 1]),
            Input::Of(&[0]),
            DESTRUCTED[3],
            Input::Of(&[0, 1, 2, 3, 0xffff_ffff]),
        ])
        .setup(|e, case| {
            let this = destructed_water(e, case);
            vec![this, case.word(4)]
        })
        .run()
        .assert_same();
}

#[test]
fn destructor() {
    Diff::new(entry!(0x0057_ee10, water_form::destructor(u32)))
        .water()
        .inputs(&DESTRUCTED)
        .setup(|e, case| vec![destructed_water(e, case)])
        .run()
        .assert_same();
}

#[test]
fn shader_data() {
    Diff::new(entry!(0x0057_eef0, water_form::shader_data(u32) -> u32))
        .water()
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

#[test]
fn init_values() {
    Diff::new(entry!(0x0057_ef10, water_form::init_values(u32)))
        .water()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            vec![water(e)]
        })
        .run()
        .assert_same();
}

/// The `Load` scenarios: 0 not a `WATR`; 1 and 2 every chunk (the `DATA` chunk the size the
/// components take, none here, then another); 3 a null form with only a `FULL` chunk; 4 no chunk.
const LOAD_SCENARIOS: &[u32] = &[0, 1, 2, 3, 4];

/// The chunks of scenarios 1 and 2 with their sizes (scenario 1's `DATA` empty).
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

/// The file's chunk calls, from the script: the record's type, the chunk's type, the next chunk
/// (its size into the file's +0x25C), the chunk's bytes and word.
fn load_stand_ins(e: &mut Engine) {
    e.register(0x0047_2660, |e, _| ret(answer(e, A_FORM_TYPE)));
    e.register(0x0047_26b0, |e, _| {
        let i = answer(e, A_CHUNK_INDEX);
        ret(e.mem.u32(SCRIPT + 8 * i))
    });
    e.register(0x0047_26f0, |e, a| {
        let i = answer(e, A_CHUNK_INDEX) + 1;
        set_answer(e, A_CHUNK_INDEX, i);
        let size = e.mem.u32(SCRIPT + 8 * i + 4);
        e.mem.set_u32(a[0] + FILE_CHUNK_SIZE_AT, size);
        let more = e.mem.u32(SCRIPT + 8 * i) != 0 || answer(e, A_ENDS_BY_NEXT) == 0;
        ret(u32::from(more))
    });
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
            load_stand_ins(e);
            let scenario = case.word(0);
            set_answer(e, A_ENDS_BY_NEXT, case.word(2));
            if case.word(3) == 1 {
                e.mem.set_u32(FLOAT_HUNDRED, 0x7f80_0001);
                e.mem.set_u32(FLOAT_QUARTER, 0x7fc0_1234);
            }
            set_answer(e, A_FORM_TYPE, if scenario == 0 { 0x0b4d } else { 0x0c4e });
            let chunks: &[(u32, u32)] = match scenario {
                1 | 2 => ALL_CHUNKS,
                3 => &[(SIG_FULL, 8)],
                _ => &[],
            };
            for (i, (chunk, size)) in chunks.iter().chain(&[(0, 0)]).enumerate() {
                let size = if scenario == 1 && *chunk == SIG_DATA {
                    0
                } else {
                    *size
                };
                e.mem.set_u32(SCRIPT + 8 * i as u32, *chunk);
                e.mem.set_u32(SCRIPT + 8 * i as u32 + 4, size);
            }
            let this = if scenario == 3 {
                // `LoadForm`'s flag 8 is cleared on the null form's page.
                e.map(0, 0x1000);
                0
            } else {
                water(e)
            };
            let file = block(e, 0x300);
            e.mem
                .set_u32(file + FILE_CHUNK_SIZE_AT, e.mem.u32(SCRIPT + 4));
            e.mem.set_u8(file + FILE_SWAPPED_AT, case.word(1) as u8);
            vec![this, file]
        })
        .run()
        .assert_same();
}

#[test]
fn shader_data_swap() {
    Diff::new(entry!(0x0057_f3a0, water_form::shader_data_swap(u32)))
        .water()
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

/// A spell in the form map under `id` whose effect list (its node at +0x24: the item at +0x28,
/// the next at +0x2c) holds none to five effects, now and then a null one.
fn spell(e: &mut Engine, d: &mut Draw, id: u32) -> u32 {
    let spell = form(e, SPELL_FORM, 0x0b, id);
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

/// The raw ids `InitItem` resolves (the file's compile index 7 replaces the top byte): the
/// sound, the spell, the three weather forms, a plain form; and one nothing answers.
const SOUND_ID: u32 = 0x0100_0a10;
const SPELL_ID: u32 = 0x0100_0a11;
const WEATHER_IDS: [u32; 3] = [0x0100_0a12, 0x0100_0a13, 0x0100_0a14];
const PLAIN_ID: u32 = 0x0100_0a20;
const MISSING_ID: u32 = 0x0100_0a30;
const COMPILE_INDEX: u32 = 7;

/// The id a field holds: none, the one of its type, a plain form's or a missing one.
fn drawn_id(d: &mut Draw, own: u32) -> u32 {
    [0, own, PLAIN_ID, MISSING_ID][d.next(4) as usize]
}

fn indexed(id: u32) -> u32 {
    COMPILE_INDEX << 24 | id & 0x00ff_ffff
}

#[test]
fn init_item() {
    Diff::new(entry!(0x0057_f8b0, water_form::init_item(u32)))
        .water()
        .inputs(&[Input::Of(&INIT_ITEM_SEEDS)])
        .setup(|e, case| {
            world(e);
            e.register(0x0047_1a10, |_, _| ret(0));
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
            form(e, SOUND_FORM, 0x0d, indexed(SOUND_ID));
            spell(e, &mut d, indexed(SPELL_ID));
            for id in WEATHER_IDS {
                form(e, WATER, 0x4e, indexed(id));
            }
            form(e, PLAIN, 0x20, indexed(PLAIN_ID));
            let this = water(e);
            // The form's file (none in one case of 8: the ids stay raw).
            if d.next(8) != 0 {
                let file = block(e, 0x410);
                e.mem
                    .set_u8(file + FILE_COMPILE_INDEX_AT, COMPILE_INDEX as u8);
                e.mem.set_u32(this + FILE_LIST, file);
            }
            let sound = drawn_id(&mut d, SOUND_ID);
            e.mem.set_u32(this + SOUND, sound);
            let spell = drawn_id(&mut d, SPELL_ID);
            e.mem.set_u32(this + SPELL, spell);
            for (i, own) in WEATHER_IDS.into_iter().enumerate() {
                let id = drawn_id(&mut d, own);
                e.mem.set_u32(this + WEATHER + 4 * i as u32, id);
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
        .ignore_calls(&[SWAP_WORD])
        .inputs(&[Input::Of(&SAVE_SEEDS)])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(case.word(0) + 7);
            e.mem.set_u8(BIG_ENDIAN, d.next(2) as u8);
            let this = water(e);
            let flags = d.next(0x1_0000) << 16 | d.next(0x1_0000);
            let temporary = if d.next(4) == 0 { 0x4000 } else { 0 };
            e.mem
                .set_u32(this + FLAGS_WORD, flags & !0x4000 | temporary);
            e.mem.set_u8(this + ALPHA, d.next(0x100) as u8);
            e.mem.set_u8(this + FLAGS, d.next(0x100) as u8);
            let noise = if d.next(3) == 0 {
                0
            } else {
                drawn_text(e, &mut d)
            };
            e.mem.set_u32(this + NOISE_TEXTURE + 4, noise);
            let material = if d.next(3) == 0 {
                0
            } else {
                drawn_text(e, &mut d)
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
    // 0: the source no water form; 1: its material text empty.
    Diff::new(entry!(0x0057_fde0, water_form::copy(u32, u32)))
        .water()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(case.word(0) + 3);
            let this = drawn_water(e, &mut d);
            let other = drawn_water(e, &mut d);
            match case.word(0) {
                0 => e.mem.set_u32(other, vtable(PLAIN)),
                1 => e.mem.set_u32(other + MATERIAL, 0),
                _ => {}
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
        .inputs(&[Input::Of(&[0]), Input::Word])
        .setup(|e, case| {
            world(e);
            vec![water(e), case.word(1)]
        })
        .run()
        .assert_same();
}

/// What `compare` cases change in the other form: 0 nothing; then one difference each, in the
/// order the compare tests them (no water form, the components, flags, alpha, the shader data's
/// last byte, the texture, the `SNAM` word, the material text, the spell, the last weather form);
/// 11 the components' answer with only its high byte set (equal).
const COMPARE_CASES: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];

#[test]
fn compare() {
    Diff::new(entry!(0x0057_ff10, water_form::compare(u32, u32) -> bool))
        .water()
        .inputs(&[Input::Of(COMPARE_CASES), Input::Of(&[1, 2])])
        .setup(|e, case| {
            world(e);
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
                1 => e.mem.set_u32(other, vtable(PLAIN)),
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
                11 => set_answer(e, A_COMPONENTS_DIFFER, 0x100),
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
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            let this = water(e);
            let text = if case.word(0) == 0 { 0 } else { AUTO_NAME };
            e.mem.set_u32(this + NOISE_TEXTURE + 4, text);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn noise_name() {
    Diff::new(entry!(0x0058_00a0, water_form::noise_name(u32) -> u32))
        .water()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            let this = water(e);
            let text = if case.word(0) == 0 { 0 } else { AUTO_NAME };
            e.mem.set_u32(this + NOISE_TEXTURE + 4, text);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn set_pointer_17c() {
    // What +0x17C holds (nothing, one of two references, the last one); the object given (none,
    // the one held, another).
    Diff::new(entry!(0x0058_00c0, water_form::set_pointer_17c(u32, u32) -> u32))
        .water()
        .inputs(&[Input::Of(&[0, 2, 1]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            world(e);
            let this = water(e);
            let held = match case.word(0) {
                0 => 0,
                count => ref_object(e, count),
            };
            e.mem.set_u32(this + POINTER_17C, held);
            let object = match case.word(1) {
                0 => 0,
                1 => held,
                _ => ref_object(e, 1),
            };
            vec![this, object]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_pointer_17c() {
    // What the target holds (nothing, one of two references, the last one); what +0x17C holds
    // (nothing, the same object, another).
    Diff::new(entry!(0x0058_00e0, water_form::copy_pointer_17c(u32, u32) -> u32))
        .water()
        .inputs(&[Input::Of(&[0, 2, 1]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            world(e);
            let this = water(e);
            let held = match case.word(0) {
                0 => 0,
                count => ref_object(e, count),
            };
            let target = e.mem.alloc(4);
            e.mem.set_u32(target, held);
            let own = match case.word(1) {
                0 => 0,
                1 => held,
                _ => ref_object(e, 1),
            };
            e.mem.set_u32(this + POINTER_17C, own);
            vec![this, target]
        })
        .run()
        .assert_same();
}

#[test]
fn alpha_fraction() {
    Diff::new(entry!(0x0058_0100, water_form::alpha_fraction(u32) -> f32))
        .water()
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

/// The placeable water stand-ins: the constructor (the plain vtable stored, no flags, no id), the
/// flag setters, the string copy.
fn placeable_stand_ins(e: &mut Engine) {
    e.register(0x004f_c1b0, |e, a| {
        e.mem.set_u32(a[0], vtable(PLAIN));
        e.mem.set_u32(a[0] + FLAGS_WORD, 0);
        e.mem.set_u32(a[0] + FORM_ID, 0);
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
/// vtable and flags the null page holds).
fn placeable_case(e: &mut Engine, case: u32, slot: u32) -> u32 {
    world(e);
    placeable_stand_ins(e);
    let this = water(e);
    e.mem
        .set_u32(this + slot, if case == 0 { 0x0444_0000 } else { 0 });
    if case == 2 {
        set_answer(e, A_NEW_FAILS_AT, 1);
        e.map(0, 0x1000);
        e.mem.set_u32(0, vtable(PLAIN));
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
