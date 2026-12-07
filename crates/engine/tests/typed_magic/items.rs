//! The alchemy and ingredient items and the effect archetypes (`magic::alchemy_item`,
//! `magic::ingredient_item`, `magic::effect_archetype`) against their translations.
//!
//! One world serves the group: items with the real layout (the `MagicItem` subobject at +0x30,
//! its effect list at +0x3c, the data block at +0xb8), one vtable whose slots are stand-ins (the
//! chunk tag, the data block, the editor id), forms with their ids, a file with its form version
//! and chunk size, an effect list whose items and settings the effect list's own cost walks, the
//! archetype table and the globals read (the save's byte order, the zero double). The callees by
//! address are doubles doing what the code around them needs: the getters read their words, the
//! stores store, the chunk readers fill what they are given, the lookups answer from the case. The
//! casts are the crt family's own, over RTTI records whose classes the case picks. The forms
//! family's functions (the form's save, load, file, compile index and lookup, the bound object's
//! constructor) are doubles too and go by address here; their direct runs are `typed_forms`'.

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::magic::{self, alchemy_item, effect_archetype, ingredient_item};
use engine_typed::{cell_refs, crt, scene, scripts, setup};

use alchemy_item::{AlchemyItem, TESFile};

use crate::rtti_records::Rtti;

/// The words the doubles answer from: the file `GetFile` gives, the chunk's one word, the water
/// list, the item the water list holds, the archetype of a null setting and the effect the creation
/// makes.
const ANSWERS: u32 = 0x0300_0000;
const FILE: u32 = ANSWERS + 4;
const CHUNK_WORD: u32 = ANSWERS + 8;
const WATER_LIST: u32 = ANSWERS + 0xc;
const WATER_ITEM: u32 = ANSWERS + 0x10;
const NULL_ARCHETYPE: u32 = ANSWERS + 0x14;
const CREATED: u32 = ANSWERS + 0x18;
/// Where the doubles put what they were handed: the chunk written (its tag, then its bytes), the
/// texture swap data unpacked.
const SEEN: u32 = 0x0300_1000;
const SEEN_CHUNK: u32 = SEEN;
const SEEN_UNPACKED: u32 = SEEN + 0x100;
/// The one vtable, and its stand-in slots: the chunk tag (0x24), the data block (0x28), the editor
/// id (0x130); and the archetype row's creation function.
const VTABLE: u32 = 0x0300_2000;
const SLOT_CHUNK_ID: u32 = 0x00ff_4024;
const SLOT_DATA: u32 = 0x00ff_4028;
const SLOT_EDITOR_ID: u32 = 0x00ff_4130;
/// The vtable of an item that does not cast to an `AlchemyItem`: the same slots as [`VTABLE`].
const NOT_ALCHEMY_VTABLE: u32 = VTABLE + 0x800;
/// The RTTI records, and the vtables of the forms the lookup finds: a `SpellItem`, a `TESSound`,
/// and a form that is neither.
const RECORDS: u32 = 0x0300_3000;
const SPELL_VTABLE: u32 = RECORDS + 0x10;
const SOUND_VTABLE: u32 = RECORDS + 0x20;
const FORM_VTABLE: u32 = RECORDS + 0x30;
/// The pages of the forms the lookup finds (at the id with its top bit flipped): the ids without a
/// compile index (`01`) and with a file's (`05`), the addiction items at `0aaa` and the consumption
/// sounds at `0bbb`.
const FOUND_PAGES: [u32; 2] = [0x8100_0000, 0x8500_0000];
const CREATE: u32 = 0x00ff_4400;
/// The save's byte order, the archetype table and the zero double the effect list's cost reads.
const SAVE_SWAPS: u32 = 0x011c_54ba;
const ARCHETYPES: u32 = 0x0118_3324;
/// The type descriptors the casts get.
const TYPE_SPELL_ITEM: u32 = 0x0118_3060;
const TYPE_SOUND: u32 = 0x0118_32fc;
const TYPE_ALCHEMY_ITEM: u32 = 0x0118_30cc;
const TYPE_FORM: u32 = 0x0118_3028;
const TYPE_MAGIC_ITEM: u32 = 0x0118_3140;

/// The forms family's functions the group calls, doubled here.
const FORMS_BY_ADDRESS: [u32; 7] = [
    0x0050_e820, // TESBoundObject::TESBoundObject
    0x0048_5e00, // TESForm::SaveData
    0x0048_5990, // TESForm::__AddChunkData
    0x0048_4e60, // TESForm::GetFile
    0x0048_5d50, // TESForm::AddCompileIndex
    0x0048_39c0, // the form of an id
    0x0048_61f0, // TESForm::LoadData
];

/// The chunk tags of the alchemy item's load, and one it ignores.
const TAGS: &[u32] = &[
    0x4c44_4f4d, // MODL
    0x5444_4f4d, // MODT
    0x5344_4f4d, // MODS
    0x4444_4f4d, // MODD
    0x4453_4f4d, // MOSD
    0x4e4f_4349, // ICON
    0x4f43_494d, // MICO
    0x4952_4353, // SCRI
    0x5453_4544, // DEST
    0x4454_5344, // DSTD
    0x5059_5445, // ETYP
    0x4d41_4e59, // YNAM
    0x4d41_4e5a, // ZNAM
    0x4154_4144, // DATA
    0x1234_5678,
];

fn ret(word: u32) -> Ret {
    Ret {
        eax: word,
        ..Ret::default()
    }
}

fn st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// The world: the answers, the vtable, the globals and every double.
fn world(e: &mut Engine) {
    e.mem.map(ANSWERS, 0x1000);
    e.mem.map(SEEN, 0x1000);
    e.mem.map(VTABLE, 0x1000);
    e.mem.map(RECORDS, 0x1000);
    e.mem.map(0x011c_5000, 0x1000);
    e.mem.map(0x0118_3000, 0x1000);
    e.mem.map(0x0101_2000, 0x1000);
    e.mem.set_u32(VTABLE + 0x24, SLOT_CHUNK_ID);
    e.mem.set_u32(VTABLE + 0x28, SLOT_DATA);
    e.mem.set_u32(VTABLE + 0x130, SLOT_EDITOR_ID);
    e.register(SLOT_CHUNK_ID, |_, a| ret(0x4d41_4c41 ^ (a[0] & 0xf0)));
    e.register(SLOT_DATA, |_, a| ret(a[0] + 0x88));
    e.register(SLOT_EDITOR_ID, |_, _| ret(0x0300_0f00));
    // The bound object's and the `MagicItem` base's constructors: a mark each, `this` back.
    e.register(0x0050_e820, |e, a| {
        e.mem.set_u32(a[0] + 4, 0xb0b0_0001);
        ret(a[0])
    });
    e.register(0x0040_2d00, |e, a| {
        e.mem.set_u32(a[0] + 4, 0x2d00_0001);
        ret(a[0])
    });
    // The components' saves, inits and chunk loads, the form's save and load, the log line.
    for callee in [
        0x0048_a520,
        0x0048_e370,
        0x0047_a240,
        0x0048_cca0,
        0x0047_7f20,
        0x0047_b560,
        0x0047_9350,
        0x0048_5e00,
        0x0048_cd90,
        0x0047_8be0,
        0x0048_aa80,
        0x0040_c9d0,
        0x0047_b6a0,
        0x0048_92d0,
        0x0048_e3d0,
        0x0047_a290,
        0x0047_81e0,
        0x0048_61f0,
        0x005b_5e40,
    ] {
        e.register(callee, nothing);
    }
    // The consumption sound's getter, the form's flag 8, the data's flags byte.
    e.register(0x009a_cce0, |e, a| ret(e.mem.u32(a[0] + 0xc8)));
    e.register(0x0040_13e0, |e, a| {
        ret(u32::from(e.mem.u32(a[0] + 8) & 8 != 0))
    });
    e.register(0x0040_29d0, |e, a| {
        ret(u32::from(u32::from(e.mem.u8(a[0] + 0xbc)) & a[1] != 0))
    });
    // The byte order and the swaps (the data block's words, one word).
    e.register(0x0040_1500, |e, _| ret(u32::from(e.mem.u8(SAVE_SWAPS))));
    e.register(0x0040_3720, |e, a| {
        for offset in [0, 8, 0xc, 0x10] {
            let word = e.mem.u32(a[0] + offset);
            e.mem.set_u32(a[0] + offset, word.swap_bytes());
        }
        nothing(e, a)
    });
    e.register(0x0050_3210, |e, a| {
        let word = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], word.swap_bytes());
        nothing(e, a)
    });
    // The chunk written: its tag and bytes kept.
    e.register(0x0048_5990, |e, a| {
        e.mem.set_u32(SEEN_CHUNK, a[0]);
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(SEEN_CHUNK + 4, &bytes);
        nothing(e, a)
    });
    // The reference's resolution: the file, the compile index (top byte 5 with a file), the
    // form (none for an id whose bits 8-11 are all set), the cast.
    e.register(0x0048_4e60, |e, _| ret(e.mem.u32(FILE)));
    e.register(0x0048_5d50, |e, a| {
        if a[1] != 0 {
            let id = e.mem.u32(a[0]);
            e.mem.set_u32(a[0], id & 0x00ff_ffff | 0x0500_0000);
        }
        nothing(e, a)
    });
    e.register(0x0048_39c0, |_, a| {
        ret(if a[0] & 0xf00 == 0xf00 {
            0
        } else {
            a[0] ^ 0x8000_0000
        })
    });
    // The file's chunk: its size, its bytes (1, 2, 3, ...), its one word; the texture swap's
    // unpack keeps the bytes; a component's form id store (the word at +4).
    e.register(0x0040_1660, |e, a| ret(e.mem.u32(a[0] + 0x25c)));
    e.register(0x0047_2890, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[1] + i, (i + 1).to_le_bytes()[0]);
        }
        ret(1)
    });
    e.register(0x0047_27f0, |e, a| {
        let word = e.mem.u32(CHUNK_WORD);
        e.mem.set_u32(a[1], word);
        ret(1)
    });
    e.register(0x0048_a7b0, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(SEEN_UNPACKED, &bytes);
        e.mem.set_u32(SEEN_UNPACKED - 4, a[3]);
        nothing(e, a)
    });
    e.register(0x006e_cd40, |e, a| {
        e.mem.set_u32(a[0] + 4, a[1]);
        nothing(e, a)
    });
    // The effect list's cost: a setting's flags (its word at +4), an item's cost (its float at
    // +8), the rounding of the total (plus a quarter).
    e.register(0x0040_3e60, |e, a| {
        ret(u32::from(e.mem.u32(a[0] + 4) & a[1] != 0))
    });
    e.register(0x0040_3f80, |e, a| {
        st0(f64::from(f32::from_bits(e.mem.u32(a[0] + 8))))
    });
    e.register(0x0040_4040, |_, a| {
        st0(f64::from(f32::from_bits(a[0])) + 0.25)
    });
    // The water list and its `contains`.
    e.register(0x0048_3a00, |e, _| ret(e.mem.u32(WATER_LIST)));
    e.register(0x005f_65d0, |e, a| {
        let item = e.mem.u32(a[1]);
        ret(u32::from(item == e.mem.u32(WATER_ITEM)))
    });
    // The archetypes: a setting's (its word at +0x98, the case's for none), the creation and the
    // new effect's source (its word at +4).
    e.register(0x0081_0fd0, |e, a| {
        ret(if a[0] == 0 {
            e.mem.u32(NULL_ARCHETYPE)
        } else {
            e.mem.u32(a[0] + 0x98)
        })
    });
    e.register(CREATE, |e, a| {
        e.mem.set_u32(SEEN + 0x200, a[0] ^ a[1] ^ a[2]);
        ret(e.mem.u32(CREATED))
    });
    e.register(0x0080_41c0, |e, a| {
        e.mem.set_u32(a[0] + 4, a[1]);
        nothing(e, a)
    });
    e.mem.set_u32(ARCHETYPES + 2 * 0x10, CREATE);
    records(e);
}

/// The RTTI records: an item's `MagicItem` subobject (at +0x30) casts to the `AlchemyItem` 0x30
/// before it, unless its vtable is [`NOT_ALCHEMY_VTABLE`]; the forms the lookup finds cast from
/// `TESForm` to their own type.
fn records(e: &mut Engine) {
    Rtti::name_types(
        e,
        &[
            TYPE_FORM,
            TYPE_SPELL_ITEM,
            TYPE_SOUND,
            TYPE_MAGIC_ITEM,
            TYPE_ALCHEMY_ITEM,
        ],
    );
    let mut rtti = Rtti::new(e, RECORDS + 0x100, 0xf00);
    let alchemy = rtti.class(
        e,
        &[(TYPE_ALCHEMY_ITEM, 0x30u32.wrapping_neg())],
        &[TYPE_MAGIC_ITEM],
    );
    Rtti::give(e, VTABLE, alchemy);
    let not_alchemy = rtti.class(e, &[], &[TYPE_MAGIC_ITEM]);
    for slot in (0..=0x130).step_by(4) {
        let at = e.mem.u32(VTABLE + slot);
        e.mem.set_u32(NOT_ALCHEMY_VTABLE + slot, at);
    }
    Rtti::give(e, NOT_ALCHEMY_VTABLE, not_alchemy);
    for (vtable, finds) in [
        (SPELL_VTABLE, &[(TYPE_SPELL_ITEM, 0)][..]),
        (SOUND_VTABLE, &[(TYPE_SOUND, 0)]),
        (FORM_VTABLE, &[]),
    ] {
        let class = rtti.class(e, finds, &[TYPE_FORM]);
        Rtti::give(e, vtable, class);
    }
}

/// The forms the lookup finds, by `fails`: the addiction items a `SpellItem` unless bit 0 is set,
/// the consumption sounds a `TESSound` unless bit 1 is.
fn found_forms(e: &mut Engine, fails: u32) {
    for page in FOUND_PAGES {
        e.map(page, 0x1000);
        let spell = if fails & 1 != 0 {
            FORM_VTABLE
        } else {
            SPELL_VTABLE
        };
        let sound = if fails & 2 != 0 {
            FORM_VTABLE
        } else {
            SOUND_VTABLE
        };
        e.mem.set_u32(page + 0xaaa, spell);
        e.mem.set_u32(page + 0xbbb, sound);
    }
}

/// The families the group's typed calls reach, and the forms family's functions by address.
trait Items {
    fn items(self) -> Diff;
}

impl Items for Diff {
    fn items(self) -> Diff {
        self.family(&magic::MAGIC)
            .family(&leaf::LEAVES)
            .family(&setup::SETUP)
            .family(&cell_refs::CELL_REFS)
            .family(&crt::CRT)
            .family(&scripts::SCRIPTS)
            .family(&scene::SCENE)
            .goes_by_address(&FORMS_BY_ADDRESS)
    }
}

/// A form with id `id`.
fn form(e: &mut Engine, id: u32) -> u32 {
    let form = e.mem.alloc(0x20);
    e.mem.set_u32(form, VTABLE);
    e.mem.set_u32(form + 0xc, id);
    form
}

/// An alchemy item: the vtable at +0 and +0x30, id 0x0100_0123, and its data block (cost
/// override, flags byte, addiction item, addiction chance, consumption sound).
fn alchemy(e: &mut Engine, cost: i32, flags: u8, addiction: u32, sound: u32) -> u32 {
    let object = e.mem.alloc(0xd8);
    e.mem.set_u32(object, VTABLE);
    e.mem.set_u32(object + 0xc, 0x0100_0123);
    e.mem.set_u32(object + 0x30, VTABLE);
    e.mem.set_i32(object + 0xb8, cost);
    e.mem.set_u8(object + 0xbc, flags);
    e.mem.set_u32(object + 0xc0, addiction);
    e.mem.set_u32(object + 0xc4, 0x3f80_0000);
    e.mem.set_u32(object + 0xc8, sound);
    object
}

/// A file whose current record has form version `version` and whose chunk is `size` bytes.
fn file(e: &mut Engine, version: u16, size: u32) -> u32 {
    let file = e.mem.alloc(0x42c);
    e.mem.set_u16(file + 0x254, version);
    e.mem.set_u32(file + 0x25c, size);
    file
}

#[test]
fn magic_alchemy_item_new() {
    // Two blocks at different places.
    Diff::new(entry!(0x0040_2b40, alchemy_item::new(u32) -> u32))
        .items()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            world(e);
            let first = e.mem.alloc(0xd8);
            let second = e.mem.alloc(0xd8);
            vec![if c.word(0) == 0 { first } else { second }]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_alchemy_item_save_components() {
    Diff::new(entry!(0x0040_2f10, alchemy_item::save_components(u32)))
        .items()
        .inputs(&[Input::Of(&[0, 0x100])])
        .setup(|e, c| {
            world(e);
            let object = alchemy(e, 3, 0, 0, 0);
            vec![object + 0x30 + c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_alchemy_item_save_data() {
    // An addiction item or none, a consumption sound or none, the save byte-swapped or not.
    Diff::new(entry!(0x0040_2f90, alchemy_item::save_data(u32)))
        .items()
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, c| {
            world(e);
            let spell = if c.word(0) != 0 {
                form(e, 0x0100_0aaa)
            } else {
                0
            };
            let sound = if c.word(1) != 0 {
                form(e, 0x0100_0bbb)
            } else {
                0
            };
            e.mem.set_u8(SAVE_SWAPS, c.word(2).to_le_bytes()[0]);
            let object = alchemy(e, 5, 3, spell, sound);
            vec![object + 0x30]
        })
        .run()
        .assert_same();
}

/// An item whose words at +0xb8 and +0xc0 come from the case.
fn accessor_item(e: &mut Engine, c: &Case) -> Vec<u32> {
    world(e);
    let object = alchemy(e, 0, 0, 0, 0);
    e.mem.set_u32(object + 0xb8, c.word(0));
    e.mem.set_u32(object + 0xc0, c.word(0) ^ 0x55);
    vec![object]
}

/// Words of either sign and the extremes.
const ACCESSOR_WORDS: &[u32] = &[0, 0x8000_0000, 0xffff_ffff, 0x0123_4567];

#[test]
fn magic_alchemy_item_addiction_item() {
    Diff::new(entry!(
        0x0040_30b0,
        alchemy_item::addiction_item(Ptr<AlchemyItem>) -> u32
    ))
    .items()
    .inputs(&[Input::Of(ACCESSOR_WORDS)])
    .setup(accessor_item)
    .run()
    .assert_same();
}

#[test]
fn magic_alchemy_item_cost_override() {
    Diff::new(entry!(
        0x0040_36b0,
        alchemy_item::cost_override(Ptr<AlchemyItem>) -> i32
    ))
    .items()
    .inputs(&[Input::Of(ACCESSOR_WORDS)])
    .setup(accessor_item)
    .run()
    .assert_same();
}

#[test]
fn magic_alchemy_item_set_consumption_sound() {
    Diff::new(entry!(
        0x0040_30d0,
        alchemy_item::set_consumption_sound(Ptr<AlchemyItem>, u32)
    ))
    .items()
    .inputs(&[Input::Of(&[0, 0x8000_0000, 0x0123_4567])])
    .setup(|e, c| {
        world(e);
        let object = alchemy(e, 0, 0, 0x77, 0x99);
        vec![object, c.word(0)]
    })
    .run()
    .assert_same();
}

/// An id `InitItem` resolves (`1`), one whose form is missing (`2`) or none (`0`).
fn reference_id(word: u32, base: u32) -> u32 {
    match word {
        1 => base,
        2 => base | 0xf00,
        _ => 0,
    }
}

#[test]
fn magic_alchemy_item_init_item() {
    // Flag 8 set or not; the addiction item and the consumption sound each none, resolved or
    // missing; which casts fail; a file or none.
    Diff::new(entry!(
        0x0040_30f0,
        alchemy_item::init_item(Ptr<AlchemyItem>)
    ))
    .items()
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
    ])
    .setup(|e, c| {
        world(e);
        let object = alchemy(
            e,
            0,
            0,
            reference_id(c.word(1), 0x0100_0aaa),
            reference_id(c.word(2), 0x0100_0bbb),
        );
        e.mem.set_u32(object + 8, c.word(0) * 8);
        found_forms(e, c.word(3));
        e.mem.set_u32(FILE, c.word(4) * 0x0300_0800);
        vec![object]
    })
    .run()
    .assert_same();
}

#[test]
fn magic_alchemy_item_load_chunk() {
    // Every tag and one ignored; the texture swap chunk empty, odd-sized or of 0x40 bytes.
    Diff::new(entry!(
        0x0040_3280,
        alchemy_item::load_chunk(u32, Ptr<TESFile>, u32)
    ))
    .items()
    .inputs(&[Input::Of(TAGS), Input::Of(&[0, 0x21, 0x40])])
    .setup(|e, c| {
        world(e);
        e.mem.set_u32(CHUNK_WORD, 0x0100_0042);
        let object = alchemy(e, 0, 0, 0, 0);
        let file = file(e, 4, c.word(1));
        vec![object + 0x30, file, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn magic_alchemy_item_load_chunk_of_a_null_object() {
    // The subobject of a null object: the components' addresses are 0 where the exe tests it.
    const COMPONENT_TAGS: &[u32] = &[
        0x4c44_4f4d,
        0x5444_4f4d,
        0x5344_4f4d,
        0x4444_4f4d,
        0x4453_4f4d,
        0x4e4f_4349,
        0x4f43_494d,
        0x5453_4544,
        0x4454_5344,
        0x4154_4144,
    ];
    Diff::new(entry!(
        0x0040_3280,
        alchemy_item::load_chunk(u32, Ptr<TESFile>, u32)
    ))
    .items()
    .inputs(&[Input::Of(COMPONENT_TAGS)])
    .setup(|e, c| {
        world(e);
        let file = file(e, 0xbeef, 3);
        vec![0x30, file, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn magic_alchemy_item_form_version() {
    Diff::new(entry!(
        0x0040_3570,
        alchemy_item::form_version(Ptr<TESFile>) -> u16
    ))
    .items()
    .inputs(&[Input::Of(&[0, 0xf, 0xbeef, 0xffff])])
    .setup(|e, c| {
        world(e);
        let version = u16::try_from(c.word(0)).unwrap();
        vec![file(e, version, 0x1_0000)]
    })
    .run()
    .assert_same();
}

/// Two alchemy items whose data blocks are the same but for byte `differ` (none past 0x13), and
/// whether the other casts to an `AlchemyItem` (not when the case's first word is set): the two
/// subobjects.
fn two_items(e: &mut Engine, c: &Case) -> Vec<u32> {
    world(e);
    let this = alchemy(e, 9, 1, 0x1111, 0x2222);
    let other = alchemy(e, 9, 1, 0x1111, 0x2222);
    let differ = c.word(1);
    if differ < 0x14 {
        let byte = e.mem.u8(other + 0xb8 + differ);
        e.mem.set_u8(other + 0xb8 + differ, byte ^ 0x40);
    }
    if c.word(0) != 0 {
        e.mem.set_u32(other + 0x30, NOT_ALCHEMY_VTABLE);
    }
    vec![this + 0x30, other + 0x30]
}

#[test]
fn magic_alchemy_item_compare_data() {
    // The cast fails or not; the blocks equal, differing in the first byte or the last.
    Diff::new(entry!(0x0040_3590, alchemy_item::compare_data(u32, u32) -> bool))
        .items()
        .inputs(&[Input::Flag, Input::Of(&[0x14, 0, 0x13])])
        .setup(two_items)
        .run()
        .assert_same();
}

#[test]
fn magic_alchemy_item_copy_data() {
    Diff::new(entry!(0x0040_3600, alchemy_item::copy_data(u32, u32)))
        .items()
        .inputs(&[Input::Flag, Input::Of(&[0x14, 0, 0x13])])
        .setup(two_items)
        .run()
        .assert_same();
}

/// The effect items of a list's shape: 0 none, 1 one, 2 two with the second flagged `0x400000`,
/// 3 two whose costs sum below zero. Each item's cost float at +8 and setting at +0x14, each
/// setting's flags at +4.
fn effect_list(e: &mut Engine, list: u32, shape: u32) {
    let item = |e: &mut Engine, cost: f32, flags: u32| {
        let setting = e.mem.alloc(0x10);
        e.mem.set_u32(setting + 4, flags);
        let item = e.mem.alloc(0x20);
        e.mem.set_f32(item + 8, cost);
        e.mem.set_u32(item + 0x14, setting);
        item
    };
    e.mem.set_u32(list, 0x0101_2508);
    let items: Vec<u32> = match shape {
        1 => vec![item(e, 12.3, 0)],
        2 => vec![item(e, 1.1, 0), item(e, 7.0, 0x0040_0000)],
        3 => vec![item(e, 0.1, 0), item(e, -2.7, 0)],
        _ => vec![],
    };
    if let Some((first, rest)) = items.split_first() {
        e.mem.set_u32(list + 4, *first);
        let mut tail = list + 8;
        for next in rest {
            let node = e.mem.alloc(8);
            e.mem.set_u32(node, *next);
            e.mem.set_u32(tail, node);
            tail = node + 4;
        }
    }
}

#[test]
fn magic_alchemy_item_cost() {
    // The flag set or not (another bit beside it); overrides of either sign and the extremes;
    // the effect list's shapes.
    Diff::new(entry!(0x0040_3660, alchemy_item::cost(u32, u32) -> f64))
        .items()
        .inputs(&[
            Input::Of(&[1, 0, 2, 3]),
            Input::Of(&[0, 0xffff_fff9, 0x7fff_ffff, 0x8000_0000, 0x0100_0001]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, c| {
            world(e);
            let flags = c.word(0).to_le_bytes()[0];
            let object = alchemy(e, i32::from_le_bytes(c.word(1).to_le_bytes()), flags, 0, 0);
            effect_list(e, object + 0x3c, c.word(2));
            vec![object + 0x3c, 0x5a5a]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_alchemy_item_is_water() {
    // The water list there or not; the item in it or not.
    Diff::new(entry!(
        0x0040_36d0,
        alchemy_item::is_water(Ptr<AlchemyItem>) -> bool
    ))
    .items()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        world(e);
        let object = alchemy(e, 0, 0, 0, 0);
        let list = form(e, 0x0001_8f0b);
        e.mem.set_u32(WATER_LIST, c.word(0) * list);
        e.mem
            .set_u32(WATER_ITEM, if c.word(1) != 0 { object } else { list });
        vec![object]
    })
    .run()
    .assert_same();
}

/// An ingredient item: the vtable at +0 and +0x30, its data at +0x9c (the subobject's +0x6c).
fn ingredient(e: &mut Engine) -> u32 {
    let object = e.mem.alloc(0xb0);
    e.mem.set_u32(object, VTABLE);
    e.mem.set_u32(object + 0x30, VTABLE);
    e.mem.set_u32(object + 0x9c, 0x0000_0019);
    e.mem.set_u32(object + 0xa0, 0x0000_0003);
    object
}

#[test]
fn magic_ingredient_item_save_components() {
    Diff::new(entry!(0x0040_9c70, ingredient_item::save_components(u32)))
        .items()
        .inputs(&[Input::Of(&[0, 0x100])])
        .setup(|e, c| {
            world(e);
            vec![ingredient(e) + 0x30 + c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_ingredient_item_save_data() {
    // The save byte-swapped or not.
    Diff::new(entry!(0x0040_9ce0, ingredient_item::save_data(u32)))
        .items()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            e.mem.set_u8(SAVE_SWAPS, c.word(0).to_le_bytes()[0]);
            vec![ingredient(e) + 0x30]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_ingredient_item_init_item() {
    // Flag 8 set or not.
    Diff::new(entry!(0x0040_9d40, ingredient_item::init_item(u32)))
        .items()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            let object = ingredient(e);
            e.mem.set_u32(object + 8, (c.word(0) * 8) | 0x20);
            vec![object]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_effect_archetypes_activate() {
    // An effect item or none; its archetype's row with a creation function (2) or without (3);
    // an effect made or none.
    Diff::new(entry!(
        0x0040_3ab0,
        effect_archetype::activate(u32, u32, u32, u32) -> u32
    ))
    .items()
    .inputs(&[Input::Flag, Input::Of(&[2, 3]), Input::Flag])
    .setup(|e, c| {
        world(e);
        let setting = e.mem.alloc(0x100);
        e.mem.set_u32(setting + 0x98, c.word(1));
        e.mem.set_u32(NULL_ARCHETYPE, c.word(1));
        let effect = e.mem.alloc(0x20);
        e.mem.set_u32(effect + 0x14, setting);
        let made = e.mem.alloc(0x20);
        e.mem.set_u32(CREATED, c.word(2) * made);
        vec![0x0700_0001, 0x0700_0002, c.word(0) * effect, 0x0700_0004]
    })
    .run()
    .assert_same();
}
