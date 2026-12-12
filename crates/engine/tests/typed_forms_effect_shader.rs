//! The differential test of `TESEffectShader`'s unit (`engine_typed::forms::effect_shader`)
//! against its translation (`teseffectshader.rs`).
//!
//! The natives the unit calls run as themselves: `TESForm`'s (the constructor, `LoadForm`, flag 8,
//! `LoadData`, the record writer, the components' copy and compare), the allocator,
//! `__RTDynamicCast` (over RTTI records the world builds), `memcpy`, `memcmp`, the leaves and the
//! other families' `NiPointer`, colour, scene graph, property and setter functions. The forms are
//! blocks of `0x6b` with the fields each test sets and a vtable per class. The globals the unit
//! reads (the default floats, 255, the doubles the scales are compared with, -1.0, `"skin"`) are
//! written in each world, some cases with a signalling NaN.
//!
//! What stands in: the memory manager's allocate, free and resize, the Gamebryo allocator's
//! allocate, the interlocked imports, the form map's hash and key test, the files' chunk calls (a
//! script of chunks per case), the textures' constructor, load, save and name, the scale's count,
//! `ParticleShader::Start`, `Stop` and `InitParticleData`, the components' calls `TESForm`'s natives
//! make, and the vtable slots. Each stand-in answers from the memory the case built, so the
//! comparison sees every word handed out.

#[path = "rtti/records.rs"]
mod rtti_records;

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf::LEAVES;
use engine_typed::ai::AI;
use engine_typed::cell_refs::CELL_REFS;
use engine_typed::crt::CRT;
use engine_typed::dispatch::DISPATCH;
use engine_typed::draw_f::DRAW_F;
use engine_typed::extra_data::EXTRA_DATA;
use engine_typed::forms::{effect_shader, FORMS};
use engine_typed::pathing::PATHING;
use engine_typed::save::SAVE;
use engine_typed::scene::SCENE;
use engine_typed::scripts::SCRIPTS;
use rtti_records::Rtti;

/// The one-line bodies `TESForm`'s natives and this unit do in place (as `typed_forms.rs` lists
/// them): their translations run, and they are left out of the translation's calls. The word swap
/// (`00401080`) is not here: the shader data's swap calls it itself, so only `Load` and the save,
/// which reach it below their own level, leave it out.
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
const A_COMPONENTS_DIFFER: u32 = 3;
const A_TEXTURE_DIFFERS: u32 = 4;
const A_NEW_COUNT: u32 = 5;
const A_NEW_FAILS_AT: u32 = 6;
const A_LOG_END: u32 = 7;
const A_COUNT: u32 = 8;
const A_PARTICLE_SHADER: u32 = 9;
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
/// The Gamebryo allocator: the word the reference points at, the allocator, its vtable.
const ALLOCATOR_WORD: u32 = CONTROL + 0x2800;
const ALLOCATOR: u32 = CONTROL + 0x2810;
const ALLOCATOR_VTABLE: u32 = CONTROL + 0x2820;
const RTTI_AREA: u32 = 0x0351_0000;

/// Stand-in function addresses: the vtable slot at `s` holds `VT_FN + s` (`NODE_FN + s` for a
/// node's).
const VT_FN: u32 = 0x00ff_4000;
const SLOTS: &[u32] = &[0x8, 0xc, 0x18, 0x8c, 0xdc, 0xe0, 0x130, 0x134];
const NODE_FN: u32 = 0x00ff_7000;
const MAP_FN: u32 = 0x00ff_5000;
const REF_DELETE: u32 = 0x00ff_6004;
const ALLOCATE_FN: u32 = 0x00ff_6104;

/// The classes the RTTI records give.
const PLAIN: u32 = 0;
const SHADER: u32 = 1;
const NODE: u32 = 2;
const PROPERTY: u32 = 3;

// The exe's globals.
const FLOAT_D8: u32 = 0x0101_6248;
const FLOAT_FC: u32 = 0x0101_7b78;
const FLOAT_255: u32 = 0x0102_3cd8;
const DOUBLE_ZERO: u32 = 0x0101_2060;
const DOUBLE_ONE: u32 = 0x0101_2070;
const DOUBLE_MINUS_ONE: u32 = 0x0101_a6b0;
const TEXT_SKIN: u32 = 0x0102_0490;
const EMPTY_TEXT: u32 = 0x0101_1584;
const EMPTY_BOUND: u32 = 0x011f_4288;
const ALLOCATOR_REFERENCE: u32 = 0x011f_6080;
/// `TESForm`'s globals: the form-type table checked, the form count, the form map, the record
/// writer's byte order; the form-type table's `EFSH` entry (its tag at +8).
const FORM_TABLE_CHECKED: u32 = 0x011c_54b8;
const BIG_ENDIAN: u32 = 0x011c_54ba;
const FORM_COUNT: u32 = 0x011c_54bc;
const FORM_MAP: u32 = 0x011c_54c0;
const EFSH_ENTRY: u32 = 0x0118_7000 + 0x4f * 12;

// The type descriptors the casts name: the unit's, then the components' `TESForm` casts to.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_EFFECT_SHADER: u32 = 0x0118_3918;
const CAST_TYPES: &[u32] = &[
    TYPE_TES_FORM,
    TYPE_TES_EFFECT_SHADER,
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
const SIG_ICON: u32 = 0x4e4f_4349;
const SIG_ICO2: u32 = 0x324f_4349;
const SIG_NAM7: u32 = 0x374d_414e;
const SIG_DATA: u32 = 0x4154_4144;
const SIG_OTHER: u32 = 0x5858_5858;

// A file's fields: the current chunk's size, the byte-swapped byte.
const FILE_CHUNK_SIZE_AT: u32 = 0x25c;
const FILE_SWAPPED_AT: u32 = 0x299;

// The effect shader's fields.
const FLAGS_WORD: u32 = 0x8;
const FORM_ID: u32 = 0xc;
const FILE_LIST: u32 = 0x10;
const DATA: u32 = 0x18;
const DATA_SIZE: u32 = 0x134;
const DATA_FORM: u32 = 0x10c;
const TEXTURES: [u32; 3] = [0x14c, 0x158, 0x164];
const SIZE: u32 = 0x170;
/// The particle shader property's size, and its `NiPointer` at +0x118.
const PROPERTY_SIZE: u32 = 0x150;
const PROPERTY_POINTER: u32 = 0x118;

// A node: its property list (+0x24), its geometry answer and children word (read by its slots),
// its children array (+0x9c: the elements at +4, the count at +0xa). A property: its kind (read by
// slot +0x8c), its shader kind (+0x1c), its name string (+8), its texture effect data (+0xdc).
const NODE_PROPERTIES: u32 = 0x24;
const NODE_IS_GEOMETRY: u32 = 0x30;
const NODE_CHILDREN: u32 = 0x34;
const NODE_SIZE: u32 = 0xb0;
const PROPERTY_KIND: u32 = 0x30;
const PROPERTY_SHADER_KIND: u32 = 0x1c;
const PROPERTY_NAME: u32 = 0x8;
const PROPERTY_EFFECT_DATA: u32 = 0xdc;

struct Draw(u32);

impl Draw {
    fn next(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (self.0 >> 16) % n
    }
}

const fn seeds<const N: usize>() -> [u32; N] {
    let mut out = [0; N];
    let mut i = 0;
    while i < N {
        out[i] = i as u32;
        i += 1;
    }
    out
}

const SEEDS: [u32; 24] = seeds();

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

/// `n` drawn bytes.
fn drawn_block(e: &mut Engine, d: &mut Draw, n: u32) -> u32 {
    let b = e.mem.alloc(n);
    for i in 0..n {
        let byte = d.next(0x100) as u8;
        e.mem.set_u8(b + i, byte);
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

fn text(e: &mut Engine, bytes: &[u8]) -> u32 {
    let t = e.mem.alloc(bytes.len() as u32 + 1);
    e.mem.set_cstr(t, bytes);
    t
}

/// A text of up to seven drawn letters, or none.
fn drawn_text(e: &mut Engine, d: &mut Draw) -> u32 {
    if d.next(3) == 0 {
        return 0;
    }
    let n = d.next(8);
    let t = e.mem.alloc(n + 1);
    for i in 0..n {
        let letter = b'a' + d.next(26) as u8;
        e.mem.set_u8(t + i, letter);
    }
    e.mem.set_u8(t + n, 0);
    t
}

fn vtable(class: u32) -> u32 {
    VTABLES + 0x200 * class
}

/// The globals, the vtables and their RTTI records, the form map, the allocators and the
/// stand-ins.
fn world(e: &mut Engine) {
    e.map(CONTROL, 0x3000);
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_6000,
        0x0101_7000,
        0x0101_a000,
        0x0102_0000,
        0x0102_3000,
        0x0118_7000,
        0x011c_3000,
        0x011c_5000,
        0x011d_d000,
        0x011d_e000,
        0x011f_4000,
        0x011f_6000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f32(FLOAT_D8, 1.5);
    e.mem.set_f32(FLOAT_FC, -0.25);
    e.mem.set_f32(FLOAT_255, 255.0);
    e.mem.set_f64(DOUBLE_ZERO, 0.0);
    e.mem.set_f64(DOUBLE_ONE, 1.0);
    e.mem.set_f64(DOUBLE_MINUS_ONE, -1.0);
    e.mem.set_cstr(TEXT_SKIN, b"skin");
    e.mem.set_cstr(EMPTY_TEXT, b"");
    e.mem.set_f32(EMPTY_BOUND + 0xc, 0.0);
    e.mem.set_u32(FORM_COUNT, 5);
    e.mem.set_u8(FORM_TABLE_CHECKED, 1);
    e.mem.set_u32(EFSH_ENTRY + 8, 0x4853_4645);

    // The vtables and their RTTI records: the shader class finds its own type, the others none.
    Rtti::name_types(e, CAST_TYPES);
    let mut rtti = Rtti::new(e, RTTI_AREA, 0x1000);
    for class in [PLAIN, SHADER, NODE, PROPERTY] {
        let found: &[(u32, u32)] = if class == SHADER {
            &[(TYPE_TES_EFFECT_SHADER, 0)]
        } else {
            &[]
        };
        let locator = rtti.class(e, found, &[TYPE_TES_FORM]);
        Rtti::give(e, vtable(class), locator);
        let functions = if class == NODE { NODE_FN } else { VT_FN };
        for slot in SLOTS {
            e.mem.set_u32(vtable(class) + slot, functions + slot);
        }
    }
    for slot in SLOTS {
        e.register(VT_FN + slot, none);
    }
    // A texture's compare answers the case's word; a property's kind is its word at +0x30; a
    // node's geometry answer and children are its words at +0x30 and +0x34.
    e.register(VT_FN + 0xc, |e, _| ret(answer(e, A_TEXTURE_DIFFERS)));
    e.register(VT_FN + 0x8c, |e, a| ret(e.mem.u32(a[0] + PROPERTY_KIND)));
    // The name slot answers a text.
    e.register(VT_FN + 0x130, |_, _| ret(EMPTY_TEXT));
    e.register(NODE_FN + 0x18, |e, a| {
        ret(e.mem.u32(a[0] + NODE_IS_GEOMETRY))
    });
    e.register(NODE_FN + 0xc, |e, a| ret(e.mem.u32(a[0] + NODE_CHILDREN)));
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

    // The form map: `this`, then the key; 8 buckets by the key's low bits.
    e.mem.set_u32(MAP, MAP_VTABLE);
    e.mem.set_u32(MAP + 4, 8);
    e.mem.set_u32(MAP + 8, MAP_TABLE);
    e.mem.set_u32(MAP_VTABLE + 4, MAP_FN + 4);
    e.mem.set_u32(MAP_VTABLE + 8, MAP_FN + 8);
    e.register(MAP_FN + 4, |_, a| ret(a[1] & 7));
    e.register(MAP_FN + 8, |_, a| ret(u32::from(a[1] == a[2])));
    e.mem.set_u32(FORM_MAP, MAP);

    // The memory manager's allocate (failing on the call the case names), free and reallocate
    // (the record writer's resize); the Gamebryo allocator's allocate (the size at its first word).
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
    e.mem.set_u32(ALLOCATOR_REFERENCE, ALLOCATOR_WORD);
    e.mem.set_u32(ALLOCATOR_WORD, ALLOCATOR);
    e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
    e.mem.set_u32(ALLOCATOR_VTABLE + 4, ALLOCATE_FN);
    e.register(ALLOCATE_FN, |e, a| {
        let size = e.mem.u32(a[1]);
        ret(block(e, size))
    });

    // The components' constructors, destructors, loads and saves `TESForm`'s natives call, the
    // texture's constructor; the component collections' fill and copy, and their compare
    // (answering the case's word).
    for addr in [
        0x0040_2d00,
        0x0048_e270,
        0x0040_37b0,
        0x0040_37d0,
        0x0048_e2e0,
        0x0047_2f60,
        0x0047_c070,
        0x0047_c600,
    ] {
        e.register(addr, none);
    }
    e.register(0x0047_c670, |e, _| ret(answer(e, A_COMPONENTS_DIFFER)));
    // The one-byte component setter stores its byte at +4.
    e.register(0x004f_15a0, |e, a| {
        e.mem.set_u8(a[0] + 4, a[1] as u8);
        Ret::default()
    });
    // The texture's load and save log what they were handed; its name is the text at its +4.
    e.register(0x0048_e3d0, |e, a| {
        log(e, a[0]);
        log(e, a[1]);
        Ret::default()
    });
    e.register(0x0048_e370, |e, a| {
        log(e, a[0]);
        log(e, a[1]);
        Ret::default()
    });
    e.register(0x0048_cee0, |e, a| {
        let t = e.mem.u32(a[0] + 4);
        ret(if t == 0 { 0 } else { text_length(e, t) })
    });
    e.register(0x0040_8da0, |e, a| {
        let t = e.mem.u32(a[0] + 4);
        ret(if t == 0 { EMPTY_TEXT } else { t })
    });
    // The scales' count; `ParticleShader::Start` (the property the case made), `Stop` and
    // `InitParticleData` (logging what they were handed).
    e.register(0x00ba_52d0, |e, _| ret(answer(e, A_COUNT)));
    e.register(0x00ba_68d0, |e, a| {
        log(e, a[0]);
        log(e, a[1]);
        ret(answer(e, A_PARTICLE_SHADER))
    });
    e.register(0x00ba_6290, |e, a| {
        log(e, a[0]);
        log(e, a[1]);
        Ret::default()
    });
    e.register(0x00ba_6e00, |e, a| {
        log(e, a[0]);
        log(e, a[1]);
        Ret::default()
    });
}

/// An effect shader: `0x6b` bytes, the shader vtable at +0 and at each texture, type 0x4F, no
/// flags, an id, no files, the textures' names drawn.
fn shader(e: &mut Engine, d: &mut Draw) -> u32 {
    let this = block(e, SIZE);
    e.mem.set_u32(this, vtable(SHADER));
    e.mem.set_u8(this + 4, 0x4f);
    e.mem.set_u32(this + FLAGS_WORD, 0);
    e.mem.set_u32(this + FORM_ID, 0x0000_0a01);
    e.mem.set_u32(this + FILE_LIST, 0);
    e.mem.set_u32(this + FILE_LIST + 4, 0);
    for at in TEXTURES {
        e.mem.set_u32(this + at, vtable(SHADER));
        let name = drawn_text(e, d);
        e.mem.set_u32(this + at + 4, name);
    }
    this
}

/// An effect shader whose shader data is drawn (the data form at +0x10c left 0).
fn drawn_shader(e: &mut Engine, d: &mut Draw) -> u32 {
    let this = shader(e, d);
    for k in DATA..DATA + DATA_SIZE {
        let byte = d.next(0x100) as u8;
        e.mem.set_u8(this + k, byte);
    }
    e.mem.set_u32(this + DATA_FORM, 0);
    this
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

/// A particle shader property: drawn bytes, its `NiPointer` at +0x118 holding nothing or an
/// object of `held` references.
fn particle_property(e: &mut Engine, d: &mut Draw, held: u32) -> u32 {
    let p = drawn_block(e, d, PROPERTY_SIZE);
    let object = if held == 0 { 0 } else { ref_object(e, held) };
    e.mem.set_u32(p + PROPERTY_POINTER, object);
    p
}

/// What every Diff here shares: the families the unit's calls reach, the in-place bodies left out.
trait Shader {
    fn shader(self) -> Diff;
}

impl Shader for Diff {
    fn shader(self) -> Diff {
        self.family(&FORMS)
            .family(&LEAVES)
            .family(&CRT)
            .family(&DRAW_F)
            .family(&SCENE)
            .family(&DISPATCH)
            .family(&EXTRA_DATA)
            .family(&AI)
            .family(&SAVE)
            .family(&PATHING)
            .family(&SCRIPTS)
            .family(&CELL_REFS)
            .ignore_calls(IN_PLACE)
    }
}

#[test]
fn construct() {
    Diff::new(entry!(0x0050_5c40, effect_shader::construct(u32) -> u32))
        .shader()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            if case.word(0) == 1 {
                e.mem.set_u32(FLOAT_D8, 0x7f80_0001);
                e.mem.set_u32(FLOAT_255, 0xff80_0123);
            }
            vec![block(e, SIZE)]
        })
        .run()
        .assert_same();
}

#[test]
fn init_values() {
    Diff::new(entry!(0x0050_5db0, effect_shader::init_values(u32)))
        .shader()
        .inputs(&[Input::Of(&[1, 2])])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(case.word(0));
            vec![drawn_shader(e, &mut d)]
        })
        .run()
        .assert_same();
}

/// The file's chunk calls, from the script: the record's type, the chunk's type, the next chunk
/// (its size into the file's +0x25C), the chunk's bytes.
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
        if n > 0 {
            e.mem.set_u8(a[1] + n - 1, 0);
        }
        Ret::default()
    });
}

/// The `Load` scenarios: 0 not an `EFSH`; 1 every chunk; 2 every chunk but `DATA`, so the scales
/// keep the values the case set.
const LOAD_SCENARIOS: &[u32] = &[0, 1, 2];

const ALL_CHUNKS: &[(u32, u32)] = &[
    (SIG_EDID, 0x21),
    (SIG_OBND, 0xc),
    (SIG_ICON, 8),
    (SIG_ICO2, 8),
    (SIG_NAM7, 8),
    (SIG_DATA, DATA_SIZE),
    (SIG_OTHER, 4),
];

/// The scales a case sets before `Load`: in (0, 1], 1, 0, above 1, below 0, a NaN.
const SCALES: &[u32] = &[
    0x3f00_0000,
    0x3f80_0000,
    0,
    0x4000_0000,
    0xbf00_0000,
    0x7fc0_0001,
];

#[test]
fn load() {
    Diff::new(entry!(0x0050_5e70, effect_shader::load(u32, u32) -> bool))
        .shader()
        .ignore_calls(&[SWAP_WORD])
        .inputs(&[
            Input::Of(LOAD_SCENARIOS),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::Of(&[3, 0x8000_0001]),
        ])
        .setup(|e, case| {
            world(e);
            load_stand_ins(e);
            let scenario = case.word(0);
            set_answer(e, A_ENDS_BY_NEXT, case.word(2));
            set_answer(e, A_COUNT, case.word(4));
            set_answer(e, A_FORM_TYPE, if scenario == 0 { 0x0b4e } else { 0x0c4f });
            let chunks = ALL_CHUNKS
                .iter()
                .filter(|(chunk, _)| scenario != 2 || *chunk != SIG_DATA);
            for (i, (chunk, size)) in (0u32..).zip(chunks.chain(&[(0, 0)])) {
                e.mem.set_u32(SCRIPT + 8 * i, *chunk);
                e.mem.set_u32(SCRIPT + 8 * i + 4, *size);
            }
            let mut d = Draw(case.word(3));
            let this = drawn_shader(e, &mut d);
            let scale = SCALES[case.word(3) as usize];
            e.mem.set_u32(this + DATA + 0x7c, scale);
            e.mem
                .set_u32(this + DATA + 0x80, SCALES[(case.word(3) as usize + 1) % 6]);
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
fn save() {
    Diff::new(entry!(0x0050_60f0, effect_shader::save(u32)))
        .shader()
        .ignore_calls(&[SWAP_WORD])
        .inputs(&[Input::Of(&SEEDS)])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(case.word(0) + 7);
            e.mem.set_u8(BIG_ENDIAN, d.next(2) as u8);
            let this = drawn_shader(e, &mut d);
            let flags = d.next(0x1_0000) << 16 | d.next(0x1_0000);
            let temporary = if d.next(4) == 0 { 0x4000 } else { 0 };
            e.mem
                .set_u32(this + FLAGS_WORD, flags & !0x4000 | temporary);
            let form = if d.next(2) == 0 {
                0
            } else {
                form_with_id(e, 0x0700_0123)
            };
            e.mem.set_u32(this + DATA_FORM, form);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn copy() {
    // 0: the other no effect shader.
    Diff::new(entry!(0x0050_62a0, effect_shader::copy(u32, u32)))
        .shader()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(case.word(0) + 3);
            let this = drawn_shader(e, &mut d);
            let other = drawn_shader(e, &mut d);
            if case.word(0) == 0 {
                e.mem.set_u32(other, vtable(PLAIN));
            }
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn fill_texture() {
    Diff::new(entry!(0x0050_6370, effect_shader::fill_texture(u32) -> u32))
        .shader()
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

#[test]
fn particle_texture() {
    Diff::new(entry!(0x0050_6390, effect_shader::particle_texture(u32) -> u32))
        .shader()
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

#[test]
fn holes_texture() {
    Diff::new(entry!(0x0050_63b0, effect_shader::holes_texture(u32) -> u32))
        .shader()
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

/// What `compare` cases change: 0 nothing; then one difference each, in the order the compare
/// tests them (no effect shader, the components, a texture, the shader data's last byte); 5 the
/// components' and the texture's answers with only a high byte set (equal).
const COMPARE_CASES: &[u32] = &[0, 1, 2, 3, 4, 5];

#[test]
fn compare() {
    Diff::new(entry!(0x0050_63d0, effect_shader::compare(u32, u32) -> bool))
        .shader()
        .inputs(&[Input::Of(COMPARE_CASES), Input::Of(&[1, 2])])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(case.word(1));
            let this = drawn_shader(e, &mut d);
            let other = shader(e, &mut d);
            for k in DATA..DATA + DATA_SIZE {
                let byte = e.mem.u8(this + k);
                e.mem.set_u8(other + k, byte);
            }
            match case.word(0) {
                1 => e.mem.set_u32(other, vtable(PLAIN)),
                2 => set_answer(e, A_COMPONENTS_DIFFER, 0x100 | 1),
                3 => set_answer(e, A_TEXTURE_DIFFERS, 0x100 | 1),
                4 => {
                    let at = other + DATA + DATA_SIZE - 1;
                    e.mem.set_u8(at, e.mem.u8(at) ^ 1);
                }
                5 => {
                    set_answer(e, A_COMPONENTS_DIFFER, 0x100);
                    set_answer(e, A_TEXTURE_DIFFERS, 0x100);
                }
                _ => {}
            }
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn data_construct() {
    Diff::new(entry!(0x0050_64d0, effect_shader::data_construct(u32) -> u32))
        .shader()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            if case.word(0) == 1 {
                e.mem.set_u32(FLOAT_FC, 0x7f80_0001);
            }
            vec![block(e, DATA_SIZE)]
        })
        .run()
        .assert_same();
}

#[test]
fn data_defaults() {
    // The default floats plain, then signalling NaNs that come out quiet.
    Diff::new(entry!(0x0050_6510, effect_shader::data_defaults(u32)))
        .shader()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            world(e);
            match case.word(0) {
                1 => {
                    e.mem.set_u32(FLOAT_D8, 0x7f80_0001);
                    e.mem.set_u32(FLOAT_FC, 0xff80_0002);
                    e.mem.set_u32(FLOAT_255, 0x7fa0_0000);
                }
                2 => e.mem.set_u32(FLOAT_D8, 0x0000_0001),
                _ => {}
            }
            let mut d = Draw(case.word(0));
            vec![drawn_block(e, &mut d, DATA_SIZE)]
        })
        .run()
        .assert_same();
}

#[test]
fn data_swap() {
    Diff::new(entry!(0x0050_6850, effect_shader::data_swap(u32)))
        .shader()
        .inputs(&[Input::Of(&[1, 2, 3])])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(case.word(0));
            vec![drawn_block(e, &mut d, DATA_SIZE)]
        })
        .run()
        .assert_same();
}

#[test]
fn has_flag() {
    Diff::new(entry!(0x0050_7040, effect_shader::has_flag(u32, u32) -> bool))
        .shader()
        .inputs(&[
            Input::Of(&[0, 0x10, 0x20, 0x30, 0xff]),
            Input::Of(&[0x10, 0x20, 0x100, 0xffff_ffff]),
        ])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(1);
            let this = shader(e, &mut d);
            e.mem.set_u8(this + DATA, case.word(0) as u8);
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn setup_particle_shader() {
    // The shader data drawn (signalling NaNs among its floats now and then); the property's
    // `NiPointer` holding nothing, the last reference or one of two; the word none or an object.
    Diff::new(entry!(
        0x0050_7060,
        effect_shader::setup_particle_shader(u32, u32, u32)
    ))
    .shader()
    .inputs(&[Input::Of(&SEEDS), Input::Of(&[0, 1, 2]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        let mut d = Draw(case.word(0) + 11);
        let this = drawn_shader(e, &mut d);
        if case.word(0) % 4 == 1 {
            for at in [0x9c, 0xa0, 0xc4, 0xe0, 0xf8, 0x108] {
                e.mem.set_u32(this + at, 0x7f80_0001 + at);
            }
        }
        let target = particle_property(e, &mut d, case.word(1));
        let word = if case.word(2) == 0 {
            0
        } else {
            ref_object(e, 1)
        };
        vec![this, target, word]
    })
    .run()
    .assert_same();
}

#[test]
fn color_divide() {
    // The colour's four floats and the divisor drawn; 1/3 and the like round differently at 24 and
    // 53 bits.
    Diff::new(entry!(
        0x0050_74e0,
        effect_shader::color_divide(u32, u32, f32) -> u32
    ))
    .shader()
    .inputs(&[
        Input::F32,
        Input::Of(&[0x3f80_0000, 0x4120_0000, 0x7f80_0001, 0x0000_0001]),
        Input::F32,
    ])
    .setup(|e, case| {
        world(e);
        let this = e.mem.alloc(0x10);
        let words = [
            case.f32(0).to_bits(),
            case.word(1),
            0x3eaa_aaab,
            0x4479_c000,
        ];
        for (k, word) in (0u32..).zip(words) {
            e.mem.set_u32(this + 4 * k, word);
        }
        let out = block(e, 0x10);
        vec![this, out, case.f32(2).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn set_pointer_118() {
    // The held object: none, the same as the new one, or another of one or two references; the
    // new one none or an object.
    Diff::new(entry!(
        0x0050_7550,
        effect_shader::set_pointer_118(u32, u32)
    ))
    .shader()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        let mut d = Draw(5);
        let object = if case.word(1) == 0 {
            0
        } else {
            ref_object(e, 1)
        };
        let target = particle_property(e, &mut d, 0);
        let held = match case.word(0) {
            0 => 0,
            1 => object,
            n => ref_object(e, n - 1),
        };
        e.mem.set_u32(target + PROPERTY_POINTER, held);
        vec![target, object]
    })
    .run()
    .assert_same();
}

/// The property setters' Diffs: a drawn block and a float, or `n` words.
trait Setter {
    fn float_setter(self) -> Diff;
    fn words_setter(self, n: usize) -> Diff;
}

impl Setter for Diff {
    fn float_setter(self) -> Diff {
        self.shader()
            .inputs(&[Input::Of(&[0]), Input::F32])
            .setup(|e, case| {
                world(e);
                vec![block(e, PROPERTY_SIZE), case.f32(1).to_bits()]
            })
    }

    fn words_setter(self, n: usize) -> Diff {
        const WORDS: Input = Input::Of(&[0, 1, 0x7f80_0001, 0xffff_ffff]);
        let mut inputs = vec![Input::Of(&[0])];
        inputs.extend(std::iter::repeat(WORDS).take(n));
        self.shader().inputs(&inputs).setup(move |e, case| {
            world(e);
            let mut args = vec![block(e, PROPERTY_SIZE)];
            args.extend((1..=n).map(|i| case.word(i)));
            args
        })
    }
}

#[test]
fn set_float_80() {
    Diff::new(entry!(0x0050_7570, effect_shader::set_float_80(u32, f32)))
        .float_setter()
        .run()
        .assert_same();
}

#[test]
fn set_point_90() {
    Diff::new(entry!(
        0x0050_7590,
        effect_shader::set_point_90(u32, u32, u32, u32)
    ))
    .words_setter(3)
    .run()
    .assert_same();
}

#[test]
fn set_point_9c() {
    Diff::new(entry!(
        0x0050_75c0,
        effect_shader::set_point_9c(u32, u32, u32, u32)
    ))
    .words_setter(3)
    .run()
    .assert_same();
}

#[test]
fn set_color_c4() {
    Diff::new(entry!(
        0x0050_7630,
        effect_shader::set_color_c4(u32, u32, u32, u32, u32)
    ))
    .words_setter(4)
    .run()
    .assert_same();
}

#[test]
fn set_color_d4() {
    Diff::new(entry!(
        0x0050_7660,
        effect_shader::set_color_d4(u32, u32, u32, u32, u32)
    ))
    .words_setter(4)
    .run()
    .assert_same();
}

#[test]
fn set_color_e4() {
    Diff::new(entry!(
        0x0050_7690,
        effect_shader::set_color_e4(u32, u32, u32, u32, u32)
    ))
    .words_setter(4)
    .run()
    .assert_same();
}

#[test]
fn set_float_f4() {
    Diff::new(entry!(0x0050_76e0, effect_shader::set_float_f4(u32, f32)))
        .float_setter()
        .run()
        .assert_same();
}

#[test]
fn set_float_100() {
    Diff::new(entry!(0x0050_7720, effect_shader::set_float_100(u32, f32)))
        .float_setter()
        .run()
        .assert_same();
}

#[test]
fn set_word_110() {
    Diff::new(entry!(0x0050_7740, effect_shader::set_word_110(u32, u32)))
        .words_setter(1)
        .run()
        .assert_same();
}

#[test]
fn set_word_114() {
    Diff::new(entry!(0x0050_7760, effect_shader::set_word_114(u32, u32)))
        .words_setter(1)
        .run()
        .assert_same();
}

#[test]
fn start_particle_shader() {
    // The word none (nothing started) or an object; the time drawn.
    Diff::new(entry!(
        0x0050_77c0,
        effect_shader::start_particle_shader(u32, u32, u32, u32, f32) -> u32
    ))
    .shader()
    .inputs(&[
        Input::Of(&[1, 2]),
        Input::Word,
        Input::Of(&[0, 1]),
        Input::F32,
    ])
    .setup(|e, case| {
        world(e);
        let mut d = Draw(case.word(0));
        let this = drawn_shader(e, &mut d);
        let property = particle_property(e, &mut d, 0);
        set_answer(e, A_PARTICLE_SHADER, property);
        let word = if case.word(2) == 0 {
            0
        } else {
            ref_object(e, 1)
        };
        vec![this, case.word(1), 0x0102_0304, word, case.f32(3).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn stop_particle_shader() {
    Diff::new(entry!(
        0x0050_7810,
        effect_shader::stop_particle_shader(u32, u32, u32)
    ))
    .shader()
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, case| {
        world(e);
        vec![case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn texture_effect_data() {
    // The shader drawn, flag 0x10 set or not; the node with its own bound or the empty one; the
    // two objects none or held.
    Diff::new(entry!(
        0x0050_7830,
        effect_shader::texture_effect_data(u32, u32, u32, u32) -> u32
    ))
    .shader()
    .inputs(&[Input::Of(&SEEDS), Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        let mut d = Draw(case.word(0) + 21);
        let this = drawn_shader(e, &mut d);
        e.mem.set_u8(this + DATA, (case.word(0) as u8 & 1) * 0x10);
        let node = block(e, NODE_SIZE);
        let bound = if case.word(1) == 0 {
            0
        } else {
            drawn_block(e, &mut d, 0x10)
        };
        e.mem.set_u32(node + 0x20, bound);
        let (first, second) = if case.word(2) == 0 {
            (0, 0)
        } else {
            (ref_object(e, 1), ref_object(e, 2))
        };
        vec![this, node, first, second]
    })
    .run()
    .assert_same();
}

#[test]
fn float_at_4c() {
    Diff::new(entry!(0x0050_7b00, effect_shader::float_at_4c(u32) -> f64))
        .shader()
        .inputs(&[Input::F32])
        .setup(|e, case| {
            world(e);
            let this = block(e, 0x50);
            e.mem.set_u32(this + 0x4c, case.f32(0).to_bits());
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn float_at_118() {
    Diff::new(entry!(0x0050_7b20, effect_shader::float_at_118(u32) -> f64))
        .shader()
        .inputs(&[Input::F32])
        .setup(|e, case| {
            world(e);
            let this = block(e, 0x11c);
            e.mem.set_u32(this + 0x118, case.f32(0).to_bits());
            vec![this]
        })
        .run()
        .assert_same();
}

/// A property of `kind` (2 texturing, 3 shader) with its shader kind and name.
fn property(e: &mut Engine, kind: u32, shader_kind: u32, name: u32, effect_data: u32) -> u32 {
    let p = block(e, 0xe0);
    e.mem.set_u32(p, vtable(PROPERTY));
    e.mem.set_u32(p + PROPERTY_KIND, kind);
    e.mem.set_u32(p + PROPERTY_SHADER_KIND, shader_kind);
    e.mem.set_u32(p + PROPERTY_NAME, name);
    e.mem.set_u32(p + 0x38, 0x6b6b);
    e.mem.set_u32(p + PROPERTY_EFFECT_DATA, effect_data);
    p
}

/// A node: a geometry with `properties`, or a node with `children` (none for no array).
fn node(e: &mut Engine, geometry: bool, properties: &[u32], children: Option<&[u32]>) -> u32 {
    let n = block(e, NODE_SIZE);
    e.mem.set_u32(n, vtable(NODE));
    let mut list = 0;
    for &p in properties.iter().rev() {
        let entry = e.mem.alloc(0xc);
        e.mem.set_u32(entry, list);
        e.mem.set_u32(entry + 8, p);
        list = entry;
    }
    e.mem.set_u32(n + NODE_PROPERTIES, list);
    e.mem
        .set_u32(n + NODE_IS_GEOMETRY, if geometry { 0x100 } else { 0 });
    let holder = match children {
        None => 0,
        Some(children) => {
            let holder = block(e, 0xa8);
            let elements = e.mem.alloc(4 * children.len() as u32 + 4);
            for (k, &child) in (0u32..).zip(children) {
                e.mem.set_u32(elements + 4 * k, child);
            }
            e.mem.set_u32(holder + 0x9c + 4, elements);
            e.mem.set_u16(holder + 0x9c + 0xa, children.len() as u16);
            holder
        }
    };
    e.mem.set_u32(n + NODE_CHILDREN, holder);
    n
}

/// A scene graph for the texture shaders, from the case: the shape (0 no node; 1 a geometry; 2 a
/// node whose children are that geometry, a geometry without properties, no child and a node
/// without children; 3 a node without children), the shader property's kind (8 to 12 signed are
/// lighting), the shader's flag byte (0x20 asks for skin), the texturing property's name (none,
/// `"skin"`, `"Skin"`, `"hair"`), and whether the property holds this data already. Answers the
/// node, the shader and the data.
fn scene(e: &mut Engine, case: &Case) -> Vec<u32> {
    world(e);
    let mut d = Draw(3);
    let this = shader(e, &mut d);
    e.mem.set_u8(this + DATA, case.word(2) as u8);
    let data = ref_object(e, 1);
    let name = match case.word(3) {
        0 => 0,
        1 => text(e, b"skin"),
        2 => text(e, b"Skin"),
        _ => text(e, b"hair"),
    };
    let name_string = e.mem.alloc(4);
    e.mem.set_u32(name_string, name);
    let held = if case.word(4) == 0 { 0 } else { data };
    let shading = property(e, 3, case.word(1), 0, held);
    let texturing = property(e, 2, 0, name_string, 0);
    let geometry = node(e, true, &[texturing, shading], None);
    let root = match case.word(0) {
        0 => 0,
        1 => geometry,
        2 => {
            let bare = node(e, true, &[], None);
            let empty = node(e, false, &[], None);
            node(e, false, &[], Some(&[geometry, bare, 0, empty]))
        }
        _ => node(e, false, &[], None),
    };
    vec![this, root, data]
}

const SCENES: [Input; 5] = [
    Input::Of(&[0, 1, 2, 3]),
    Input::Of(&[8, 0xc, 7, 0xd, 0xffff_fff8]),
    Input::Of(&[0, 0x20]),
    Input::Of(&[0, 1, 2, 3]),
    Input::Of(&[0, 1]),
];

#[test]
fn start_texture_shader() {
    Diff::new(entry!(
        0x0050_7b40,
        effect_shader::start_texture_shader(u32, u32, u32)
    ))
    .shader()
    .inputs(&SCENES)
    .setup(scene)
    .run()
    .assert_same();
}

#[test]
fn stop_texture_shader() {
    Diff::new(entry!(
        0x0050_7c90,
        effect_shader::stop_texture_shader(u32, u32, u32)
    ))
    .shader()
    .inputs(&SCENES)
    .setup(scene)
    .run()
    .assert_same();
}
