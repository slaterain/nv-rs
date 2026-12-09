//! The differential tests of the forms family's batch forms-005 units against their
//! translations: `BGSClipRoundsForm`'s clip rounds (`bgs_clip_rounds_form`).
//!
//! One world serves each unit: the objects it reads, the globals and vtables it reaches, and
//! doubles for the callees by address that do real work. A callee the exe calls as a one-line body
//! that the typed code does in place is left out of the translation's calls ([`IN_PLACE`]).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::forms::{
    bgs_clip_rounds_form, bgs_default_object_manager, bgs_equip_type, bgs_idle_collection,
    bgs_idle_marker,
};

/// `__RTDynamicCast`, stood in by every world that casts.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The one-byte component getter, done in place by the typed code.
const BYTE_AT_4: u32 = 0x0040_1170;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

#[test]
fn clip_rounds_initialize_data_component() {
    Diff::new(entry!(
        0x0047_5100,
        bgs_clip_rounds_form::initialize_data_component(u32)
    ))
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        let this = e.mem.alloc(8);
        e.mem.set_u32(this + 4, 0xffff_ffff);
        vec![this]
    })
    .run()
    .assert_same();
}

/// The clip rounds' cases, as a step of the `Diff` chain.
trait ClipCases {
    fn clip(self) -> Diff;
}

impl ClipCases for Diff {
    /// The clip rounds' copy and compare: this and other rounds, whether the cast finds a form
    /// (and which one), over the same block.
    fn clip(self) -> Diff {
        self.ignore_calls(&[BYTE_AT_4])
            .inputs(&[
                Input::Of(&[0, 6, 0xff]),
                Input::Of(&[6, 7, 0]),
                Input::Of(&[0xff, 0xff, 1]),
            ])
            .goes_by_address(&[RT_DYNAMIC_CAST])
            .setup(|e, case| {
                let this = e.mem.alloc(8);
                let other = e.mem.alloc(8);
                e.mem.set_u8(this + 4, case.word(0) as u8);
                e.mem.set_u8(other + 4, case.word(1) as u8);
                let found = if case.word(2) == 0 { 0 } else { other };
                e.register_double(RT_DYNAMIC_CAST, move |_, _| ret(found));
                vec![this, other]
            })
    }
}

#[test]
fn clip_rounds_copy_component() {
    Diff::new(entry!(
        0x0047_5120,
        bgs_clip_rounds_form::copy_component(u32, u32)
    ))
    .clip()
    .run()
    .assert_same();
}

#[test]
fn clip_rounds_compare_component() {
    Diff::new(entry!(
        0x0047_5170,
        bgs_clip_rounds_form::compare_component(u32, u32) -> bool
    ))
    .clip()
    .run()
    .assert_same();
}

// ---- bgs_idle_collection, bgs_idle_marker --------------------------------------------------

/// The idle collection's fields.
const IC_FLAGS: u32 = 4;
const IC_COUNT: u32 = 5;
const IC_ARRAY: u32 = 8;
const IC_TIMER: u32 = 0xc;
/// A stand-in object: the word at +0x10 a cast's answer, +0x20 whether an idle has a file.
const CAST_ANSWER: u32 = 0x10;
const HAS_FILE: u32 = 0x20;
/// The control block the stand-in slots answer from.
const CONTROL: u32 = 0x0350_0000;
const C_NAME: u32 = 1;
const C_SET_EDITOR_ID: u32 = 2;
const C_LOAD_BOUND: u32 = 3;
const C_ADD_CHANGE: u32 = 4;
const C_OWNER_PERKS: u32 = 5;
const C_SET_FORM_ID: u32 = 6;

fn control<const K: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret(e.mem.u32(CONTROL + 4 * K))
}

/// The stand-in addresses of the form vtable's slots.
const SLOT_NAME: u32 = 0x00aa_0100;
const SLOT_SET_EDITOR_ID: u32 = 0x00aa_0104;
const SLOT_LOAD_BOUND: u32 = 0x00aa_0108;
const SLOT_ADD_CHANGE: u32 = 0x00aa_010c;
const SLOT_OWNER_PERKS: u32 = 0x00aa_0110;
const SLOT_SET_FORM_ID: u32 = 0x00aa_0114;

/// A form of `size` bytes (0x10 for encounter zones and other plain objects) with a vtable that
/// answers the slots `BGSIdleCollection`'s and `BGSIdleMarker`'s callers use.
fn idle_form(e: &mut Engine, size: u32) -> u32 {
    let form = e.mem.alloc(size.max(0x20));
    let vtable = e.mem.alloc(0x140);
    for (slot, answer) in [
        (0x130, SLOT_NAME),
        (0x134, SLOT_SET_EDITOR_ID),
        (0xe0, SLOT_LOAD_BOUND),
        (0x48, SLOT_ADD_CHANGE),
        (0x4ac, SLOT_OWNER_PERKS),
        (0x128, SLOT_SET_FORM_ID),
    ] {
        e.mem.set_u32(vtable + slot, answer);
    }
    e.mem.set_u32(form, vtable);
    form
}

/// The world of the idle collection tests: the control block and the doubles of every callee.
fn idle_world(e: &mut Engine) {
    e.map(CONTROL, 0x1000);
    for (slot, value) in [
        (C_NAME, 0x1111_0000u32),
        (C_SET_EDITOR_ID, 0),
        (C_LOAD_BOUND, 0),
        (C_ADD_CHANGE, 0),
        (C_OWNER_PERKS, 0),
        (C_SET_FORM_ID, 0),
    ] {
        e.mem.set_u32(CONTROL + 4 * slot, value);
    }
    for (slot, f) in [
        (SLOT_NAME, control::<C_NAME> as AbiFn),
        (SLOT_SET_EDITOR_ID, control::<C_SET_EDITOR_ID>),
        (SLOT_LOAD_BOUND, control::<C_LOAD_BOUND>),
        (SLOT_ADD_CHANGE, control::<C_ADD_CHANGE>),
        (SLOT_OWNER_PERKS, control::<C_OWNER_PERKS>),
        (SLOT_SET_FORM_ID, control::<C_SET_FORM_ID>),
    ] {
        e.register(slot, f);
    }
    // The cast: the object's word at +0x10.
    e.register(0x00ec_43fb, |e, a| {
        ret(if a[0] == 0 {
            0
        } else {
            e.mem.u32(a[0] + CAST_ANSWER)
        })
    });
    e.register(0x0040_1030, |_, _| Ret::default());
    e.register(0x0040_1000, |e, a| ret(e.mem.alloc(a[0])));
    e.register(0x0040_1460, |e, a| {
        for i in 0..a[2] {
            let b = e.mem.u8(a[1] + i);
            e.mem.set_u8(a[0] + i, b);
        }
        ret(a[0])
    });
    e.register(0x0040_3d30, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        ret(a[0])
    });
    e.register(0x00ec_4835, |e, a| {
        let mut answer = 0;
        for i in 0..a[2] {
            if e.mem.u8(a[0] + i) != e.mem.u8(a[1] + i) {
                answer = 1;
                break;
            }
        }
        ret(answer)
    });
    for addr in [0x0048_58f0, 0x0048_5910, 0x0048_5710] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(0x0084_e3a0, |e, a| ret(e.mem.u32(a[0] + 0xc)));
    e.register(0x0048_4e60, |_, _| ret(0x1234));
    e.register(0x0048_5d50, |_, _| Ret::default());
    e.register(0x0048_39c0, |_, a| ret(a[0]));
    e.register(0x005f_f280, |e, a| {
        u32::from(e.mem.u8(a[0] + HAS_FILE) != 0).into_ret()
    });
    e.register(0x005b_5e40, |_, _| Ret::default());
    e.register(0x008b_2010, |e, a| {
        u32::from(e.mem.u8(a[1] + HAS_FILE) != 0).into_ret()
    });
    e.register(0x005f_f430, |e, a| {
        u32::from(e.mem.u8(a[0] + HAS_FILE) != 0).into_ret()
    });
    e.register(0x0047_a110, |e, a| {
        let value = e.mem.u32(a[2]);
        e.mem.set_u32(a[0] + 4 * a[1], value);
        Ret::default()
    });
    // The file the load reads: its tag at +0, chunk size at +4, fix-up byte at +8, data at +0x10.
    e.register(0x0047_26b0, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x0047_27f0, |e, a| {
        for i in 0..4 {
            let b = e.mem.u8(a[0] + 0x10 + i);
            e.mem.set_u8(a[1] + i, b);
        }
        Ret::default()
    });
    e.register(0x0047_2890, |e, a| {
        let size = e.mem.u32(a[0] + 4).min(a[2]);
        for i in 0..size {
            let b = e.mem.u8(a[0] + 0x10 + i);
            e.mem.set_u8(a[1] + i, b);
        }
        Ret::default()
    });
    e.register(0x0040_1660, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register(0x0040_1680, |e, a| ret(u32::from(e.mem.u8(a[0] + 8) != 0)));
    e.register(0x007c_b2e0, |e, a| {
        let capacity = e.mem.u32(a[0] + 0xc);
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(a[0] + 4 * capacity, value);
        e.mem.set_u32(a[0] + 0xc, capacity + 1);
        Ret::default()
    });
}

/// The addresses the idle collection natives reach: every one goes by address here, its own test
/// covering its direct branch.
const IDLE_BY_ADDRESS: &[u32] = &[
    0x00ec_43fb,
    0x0040_1030,
    0x0040_1000,
    0x0040_1460,
    0x00ec_4835,
    0x0040_3d30,
    0x0048_58f0,
    0x0048_5910,
    0x0048_5710,
    0x0084_e3a0,
    0x0048_4e60,
    0x0048_5d50,
    0x0048_39c0,
    0x005f_f280,
    0x0047_9ea0,
    0x005b_5e40,
    0x008b_2010,
    0x005f_f430,
    0x0047_a110,
    0x007c_b2e0,
    0x0047_26b0,
    0x0047_27f0,
    0x0047_2890,
    0x0040_1660,
    0x0040_1680,
];

/// A collection of `count` idles, its array holding the idles given, its flags, timer and the
/// cast's answer from the case's words (`flags, count, timer, cast, has file, ...`).
fn idle_collection(e: &mut Engine, case: &Case) -> u32 {
    let this = e.mem.alloc(0x20);
    let count = (case.word(1) % 4) as u8;
    e.mem.set_u8(this + IC_FLAGS, case.word(0) as u8);
    e.mem.set_u8(this + IC_COUNT, count);
    e.mem.set_u32(this + IC_TIMER, case.word(2));
    let array = e.mem.alloc(u32::from(count).max(1) * 4);
    e.mem.set_u32(this + IC_ARRAY, array);
    for i in 0..u32::from(count) {
        let idle = idle_form(e, 0x30);
        let bits = case.word(4 + i as usize);
        e.mem.set_u8(idle + HAS_FILE, (bits & 1) as u8);
        e.mem
            .set_u32(idle + CAST_ANSWER, if bits & 2 != 0 { idle } else { 0 });
        e.mem.set_u32(array + 4 * i, idle);
    }
    let cast = idle_form(e, 0x20);
    e.mem
        .set_u32(cast + CAST_ANSWER, if case.word(3) == 0 { 0 } else { cast });
    e.mem.set_u32(this + CAST_ANSWER, cast);
    this
}

/// The collection cases' arguments: flags, count, timer bits, cast flag and four has-file bits.
fn idle_inputs() -> [Input; 8] {
    [
        Input::Of(&[0, 3, 0xff]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 0x3f80_0000, 0x7fc0_0001]),
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ]
}

#[test]
fn idle_collection_initialize_data_component() {
    Diff::new(entry!(
        0x0047_97e0,
        bgs_idle_collection::initialize_data_component(u32)
    ))
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        let this = e.mem.alloc(0x10);
        for i in 0..0x10 {
            e.mem.set_u8(this + i, 0x5a);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn idle_collection_clear_data_component() {
    Diff::new(entry!(
        0x0047_9810,
        bgs_idle_collection::clear_data_component(u32)
    ))
    .goes_by_address(&[0x0040_1030])
    .inputs(&[Input::Of(&[0]), Input::Flag])
    .setup(|e, case| {
        idle_world(e);
        let this = e.mem.alloc(0x10);
        let array = if case.word(1) == 0 { 0 } else { e.mem.alloc(8) };
        e.mem.set_u32(this + IC_ARRAY, array);
        e.mem.set_u8(this + IC_COUNT, 2);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn idle_collection_copy_component() {
    Diff::new(entry!(
        0x0047_9850,
        bgs_idle_collection::copy_component(u32, u32)
    ))
    .goes_by_address(IDLE_BY_ADDRESS)
    .inputs(&idle_inputs())
    .setup(|e, case| {
        idle_world(e);
        let this = idle_collection(e, case);
        let other = idle_collection(e, case);
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn idle_collection_compare_component() {
    Diff::new(entry!(
        0x0047_9930,
        bgs_idle_collection::compare_component(u32, u32) -> bool
    ))
    .goes_by_address(IDLE_BY_ADDRESS)
    .inputs(&idle_inputs())
    .setup(|e, case| {
        idle_world(e);
        let this = idle_collection(e, case);
        let other = idle_collection(e, case);
        if case.word(4) & 1 != 0 {
            e.mem.set_u32(other + IC_ARRAY, 0);
        }
        if case.word(5) & 2 != 0 {
            e.mem.set_u32(this + IC_ARRAY, 0);
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn idle_collection_save() {
    Diff::new(entry!(0x0047_99f0, bgs_idle_collection::save(u32)))
        .goes_by_address(IDLE_BY_ADDRESS)
        .inputs(&idle_inputs())
        .setup(|e, case| {
            idle_world(e);
            vec![idle_collection(e, case)]
        })
        .run()
        .assert_same();
}

#[test]
fn idle_collection_init_item() {
    Diff::new(entry!(
        0x0047_9b00,
        bgs_idle_collection::init_item(u32, u32)
    ))
    .goes_by_address(IDLE_BY_ADDRESS)
    .inputs(&idle_inputs())
    .setup(|e, case| {
        idle_world(e);
        let this = idle_collection(e, case);
        let owner = idle_form(e, 0x20);
        vec![this, owner]
    })
    .run()
    .assert_same();
}

#[test]
fn idle_collection_load() {
    Diff::new(entry!(0x0047_9c40, bgs_idle_collection::load(u32, u32)))
        .goes_by_address(IDLE_BY_ADDRESS)
        .ignore_calls(&[0x0040_1080])
        .inputs(&[
            Input::Of(&[0x464c_4449, 1, 2, 0]),
            Input::Of(&[0x434c_4449, 0, 3, 1]),
            Input::Of(&[0x414c_4449, 1, 2, 0]),
            Input::Of(&[0x544c_4449, 0, 0, 0]),
            Input::Of(&[0x424c_4449, 0, 0, 0]),
            Input::Of(&[0x1234_5678, 0, 0, 0]),
        ])
        .setup(|e, case| {
            idle_world(e);
            let this = e.mem.alloc(0x20);
            e.mem.set_u8(this + IC_COUNT, case.word(1) as u8);
            let array = if case.word(2) == 0 { 0 } else { e.mem.alloc(8) };
            e.mem.set_u32(this + IC_ARRAY, array);
            e.mem.set_u32(this + IC_TIMER, 0x1111_1111);
            let file = e.mem.alloc(0x20);
            e.mem.set_u32(file, case.word(0));
            e.mem.set_u32(file + 4, case.word(3));
            e.mem.set_u8(file + 8, (case.word(3) & 1) as u8);
            vec![this, file]
        })
        .run()
        .assert_same();
}

#[test]
fn idle_collection_is_own_chunk() {
    Diff::new(entry!(0x0047_9e20, bgs_idle_collection::is_own_chunk(u32) -> bool))
        .inputs(&[Input::Of(&[
            0x464c_4449,
            0x414c_4449,
            0x424c_4449,
            0x434c_4449,
            0x4e4c_4449,
            0x544c_4449,
            0x444c_4449,
            0,
        ])])
        .run()
        .assert_same();
}

#[test]
fn idle_collection_flags_bit_0() {
    Diff::new(entry!(0x0047_9e80, bgs_idle_collection::flags_bit_0(u32) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0xff])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x10);
            e.mem.set_u8(this + IC_FLAGS, case.word(0) as u8);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn idle_collection_remove_at() {
    Diff::new(entry!(
        0x0047_9ea0,
        bgs_idle_collection::remove_at(u32, u32)
    ))
    .goes_by_address(IDLE_BY_ADDRESS)
    .inputs(&[Input::Of(&[1, 2, 3, 4]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        idle_world(e);
        let this = e.mem.alloc(0x20);
        let count = (case.word(0) % 4) as u8;
        e.mem.set_u8(this + IC_COUNT, count);
        let array = e.mem.alloc(0x10);
        for i in 0..4 {
            e.mem.set_u32(array + 4 * i, 0x1000 + i);
        }
        e.mem.set_u32(this + IC_ARRAY, array);
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn idle_collection_any_idle_usable() {
    Diff::new(entry!(
        0x0047_9fb0,
        bgs_idle_collection::any_idle_usable(u32, u32, u32) -> bool
    ))
    .goes_by_address(IDLE_BY_ADDRESS)
    .inputs(&idle_inputs())
    .setup(|e, case| {
        idle_world(e);
        let this = idle_collection(e, case);
        let actor = if case.word(5) == 0 {
            0
        } else {
            idle_form(e, 0x20)
        };
        vec![this, actor, 0x66]
    })
    .run()
    .assert_same();
}

#[test]
fn idle_collection_get_idles_for_actor() {
    Diff::new(entry!(
        0x0047_a030,
        bgs_idle_collection::get_idles_for_actor(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(IDLE_BY_ADDRESS)
    .inputs(&idle_inputs())
    .setup(|e, case| {
        idle_world(e);
        let this = idle_collection(e, case);
        let actor = idle_form(e, 0x20);
        let array = if case.word(5) == 0 {
            0
        } else {
            let array = e.mem.alloc(0x20);
            e.mem.set_u32(array + 0xc, case.word(1) % 3);
            array
        };
        vec![this, actor, 0x66, array]
    })
    .run()
    .assert_same();
}

#[test]
fn idle_marker_save() {
    Diff::new(entry!(0x005e_7ed0, bgs_idle_marker::save(u32)))
        .goes_by_address(&[0x0048_55a0, 0x0047_99f0, 0x0048_5680])
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            idle_world(e);
            e.register(0x0048_55a0, |_, _| Ret::default());
            e.register(0x0048_5680, |_, _| Ret::default());
            let this = e.mem.alloc(0x40);
            vec![this]
        })
        .run()
        .assert_same();
}

// ---- bgs_equip_type -----------------------------------------------------------------------

/// The equip type's word and the default menu icon table.
const EQUIP_TYPE: u32 = 4;
const DEFAULT_MENU_ICONS: u32 = 0x011c_4b54;
/// `__RTDynamicCast`, the leaf word getter, the word setter, the chunk writer and the string
/// text, all by address here.
const EQUIP_BY_ADDRESS: &[u32] = &[
    0x00ec_43fb,
    0x0072_6070,
    0x006e_cd40,
    0x0048_5910,
    0x0040_8da0,
    0x0047_9510,
];

/// A component of 0x10 bytes whose +4 is the equip type and whose cast answer is at +0x10.
fn equip_component(e: &mut Engine, equip_type: u32, cast: u32) -> u32 {
    let this = e.mem.alloc(0x20);
    e.mem.set_u32(this + EQUIP_TYPE, equip_type);
    e.mem.set_u32(this + CAST_ANSWER, cast);
    this
}

fn equip_world(e: &mut Engine) {
    e.map(DEFAULT_MENU_ICONS, 0x40);
    e.register(0x00ec_43fb, |e, a| {
        ret(if a[0] == 0 {
            0
        } else {
            e.mem.u32(a[0] + CAST_ANSWER)
        })
    });
    e.register(0x0072_6070, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register(0x006e_cd40, |e, a| {
        e.mem.set_u32(a[0] + 4, a[1]);
        Ret::default()
    });
    e.register(0x0048_5910, |_, _| Ret::default());
    e.register(0x0040_8da0, |e, a| ret(e.mem.u32(a[0])));
}

#[test]
fn equip_type_save() {
    Diff::new(entry!(0x0047_9350, bgs_equip_type::save(u32)))
        .goes_by_address(EQUIP_BY_ADDRESS)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, case| {
            equip_world(e);
            vec![equip_component(e, case.word(0), 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn equip_type_copy_component() {
    Diff::new(entry!(
        0x0047_9380,
        bgs_equip_type::copy_component(u32, u32)
    ))
    .goes_by_address(EQUIP_BY_ADDRESS)
    .inputs(&[Input::Of(&[0, 5]), Input::Flag])
    .setup(|e, case| {
        equip_world(e);
        let this = equip_component(e, 9, 0);
        let other = equip_component(e, case.word(0), if case.word(1) == 0 { 0 } else { this });
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn equip_type_compare_component() {
    Diff::new(entry!(
        0x0047_93d0,
        bgs_equip_type::compare_component(u32, u32) -> bool
    ))
    .goes_by_address(EQUIP_BY_ADDRESS)
    .inputs(&[Input::Of(&[0, 5]), Input::Flag])
    .setup(|e, case| {
        equip_world(e);
        let this = equip_component(e, 9, 0);
        let other = equip_component(e, case.word(0), if case.word(1) == 0 { 0 } else { this });
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn equip_type_get_equip_type() {
    Diff::new(entry!(0x0047_9430, bgs_equip_type::get_equip_type(u32) -> u32))
        .goes_by_address(EQUIP_BY_ADDRESS)
        .ignore_calls(&[0x0040_1170])
        .inputs(&[Input::Of(&[
            0x18,
            0x1a,
            0x1d,
            0x28,
            0x2f,
            0x19,
            0,
            0xffff_ff18,
        ])])
        .setup(|e, case| {
            equip_world(e);
            let form = e.mem.alloc(0x160);
            e.mem.set_u8(form + 4, case.word(0) as u8);
            for (offset, value) in [
                (0x154u32, 1u32),
                (0x14c, 2),
                (0x8c, 3),
                (0xc4, 4),
                (0x9c, 5),
            ] {
                e.mem.set_u32(form + offset, value);
            }
            vec![form]
        })
        .run()
        .assert_same();
}

#[test]
fn equip_type_default_menu_icon() {
    Diff::new(entry!(0x0047_9510, bgs_equip_type::default_menu_icon(i32) -> u32))
        .inputs(&[Input::Of(&[
            u32::MAX,
            0,
            5,
            13,
            14,
            0x7fff_ffff,
            0x8000_0000,
        ])])
        .setup(|e, case| {
            equip_world(e);
            for i in 0..14 {
                e.mem.set_u32(DEFAULT_MENU_ICONS + 4 * i, 0x7000 + i);
            }
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn equip_type_get_equip_type_icon_filename() {
    Diff::new(entry!(
        0x0047_9540,
        bgs_equip_type::get_equip_type_icon_filename(i32) -> u32
    ))
    .goes_by_address(EQUIP_BY_ADDRESS)
    .inputs(&[Input::Of(&[0, 3, 13, 14])])
    .setup(|e, case| {
        equip_world(e);
        for i in 0..14 {
            let icon = if i == 3 {
                0
            } else {
                let icon = e.mem.alloc(0x20);
                e.mem.set_u32(icon + 0x18, 0x8800 + i);
                icon
            };
            e.mem.set_u32(DEFAULT_MENU_ICONS + 4 * i, icon);
        }
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

// ---- bgs_default_object_manager -----------------------------------------------------------

const DOM_INSTANCE: u32 = 0x011c_a80c;
const DOM_OBJECTS: u32 = 0x18;
const DOM_OBJECT_COUNT: u32 = 0x22;
const DOM_OBJECT_TABLE: u32 = 0x0118_c360;
/// The addresses the default object manager natives reach, each by address here.
const DOM_BY_ADDRESS: &[u32] = &[
    0x0040_1000,
    0x0040_1030,
    0x0040_3d30,
    0x004f_15a0,
    0x0048_3370,
    0x0048_5c10,
    0x0040_1290,
    0x0048_4e60,
    0x0048_5d50,
    0x0048_39c0,
    0x0047_2660,
    0x0047_26b0,
    0x0047_2890,
    0x0047_26f0,
    0x0040_1680,
    0x005b_5e40,
    0x0040_13e0,
    0x0058_d760,
    0x0058_d840,
    0x0058_d820,
    0x0058_d680,
    0x0048_3630,
    0x0084_e3a0,
    0x0048_5110,
    0x0048_4ab0,
    0x0048_55a0,
    0x0048_5680,
    0x0048_5710,
];
/// The vtable slot `dispose` calls, and its stand-in.
const SLOT_DELETING_DTOR: u32 = 0x10;
const DOM_SLOT_DELETING_DTOR: u32 = 0x00ab_0200;

/// A manager of 0xa0 bytes: its vtable (the deleting destructor slot a stand-in), the 0x22
/// object words from +0x18, each the id `0x6000 + index` or 0 (every third).
fn manager(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0xa0);
    let vtable = e.mem.alloc(0x20);
    e.mem
        .set_u32(vtable + SLOT_DELETING_DTOR, DOM_SLOT_DELETING_DTOR);
    e.mem.set_u32(this, vtable);
    for index in 0..DOM_OBJECT_COUNT {
        let id = if index % 3 == 0 { 0 } else { 0x6000 + index };
        e.mem.set_u32(this + DOM_OBJECTS + 4 * index, id);
    }
    this
}

fn dom_world(e: &mut Engine) {
    e.map(DOM_INSTANCE, 0x1000);
    e.map(DOM_OBJECT_TABLE, 0x1000);
    e.map(CONTROL, 0x1000);
    e.mem.set_u32(DOM_INSTANCE, 0);
    for index in 0..DOM_OBJECT_COUNT {
        e.mem.set_u32(DOM_OBJECT_TABLE + index * 8, 0x9000 + index);
        e.mem
            .set_u8(DOM_OBJECT_TABLE + index * 8 + 4, (index % 5) as u8);
    }
    e.register(0x0040_1000, |e, a| ret(e.mem.alloc(a[0])));
    e.register(0x0040_1030, |_, _| Ret::default());
    e.register(0x0040_3d30, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        ret(a[0])
    });
    e.register(0x004f_15a0, |e, a| {
        e.mem.set_u8(a[0] + 4, a[1] as u8);
        Ret::default()
    });
    e.register(0x0048_3370, |e, a| {
        e.mem.set_u32(a[0] + 8, 0);
        ret(a[0])
    });
    e.register(0x0048_5c10, |e, a| {
        e.mem.set_u32(a[0] + 0xc, a[1]);
        Ret::default()
    });
    e.register(0x0040_1290, |e, a| {
        e.mem.set_u32(a[0] + 0x10, a[1]);
        ret(1)
    });
    e.register(0x0048_4e60, |_, _| ret(0x1234));
    e.register(0x0048_5d50, |_, _| Ret::default());
    e.register(0x0048_39c0, |_, a| ret(a[0]));
    // The file: form type at +0, chunk size at +4, current and next chunk at +8/+0xc, data at
    // +0x10, the needs-swap word at +0x14.
    e.register(0x0047_2660, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x0047_26b0, |e, a| ret(e.mem.u32(a[0] + 8)));
    e.register(0x0047_2890, |e, a| {
        let size = e.mem.u32(a[0] + 4).min(a[2]);
        for i in 0..size {
            let b = e.mem.u8(a[0] + 0x10 + i);
            e.mem.set_u8(a[1] + i, b);
        }
        Ret::default()
    });
    e.register(0x0047_26f0, |e, a| {
        let next = e.mem.u32(a[0] + 0xc);
        e.mem.set_u32(a[0] + 8, next);
        u32::from(next != 0).into_ret()
    });
    e.register(0x0040_1680, |e, a| ret(e.mem.u32(a[0] + 0x14)));
    e.register(0x005b_5e40, |_, _| Ret::default());
    e.register(0x0040_13e0, |e, a| {
        ret(u32::from(e.mem.u8(a[0] + 8) & 8 != 0))
    });
    e.register(DOM_SLOT_DELETING_DTOR, |_, _| Ret::default());
    e.register(0x0048_3630, |_, _| Ret::default());
    e.register(0x0084_e3a0, |e, a| ret(e.mem.u32(a[0] + 0xc)));
    e.register(0x0048_5110, |_, _| Ret::default());
    e.register(0x0048_4ab0, |e, a| {
        let flags = e.mem.u8(a[0] + 8);
        let flags = if a[1] != 0 { flags | 8 } else { flags & !8 };
        e.mem.set_u8(a[0] + 8, flags);
        Ret::default()
    });
    e.register(0x0048_55a0, |_, _| Ret::default());
    e.register(0x0048_5680, |_, _| Ret::default());
    e.register(0x0048_5710, |_, _| Ret::default());
}

#[test]
fn dom_instance() {
    Diff::new(entry!(0x0058_d680, bgs_default_object_manager::instance() -> u32))
        .goes_by_address(DOM_BY_ADDRESS)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            dom_world(e);
            if case.word(0) != 0 {
                e.mem.set_u32(DOM_INSTANCE, 0x5000);
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn dom_dispose() {
    Diff::new(entry!(0x0058_d710, bgs_default_object_manager::dispose()))
        .goes_by_address(DOM_BY_ADDRESS)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            dom_world(e);
            if case.word(0) != 0 {
                let instance = manager(e);
                e.mem.set_u32(DOM_INSTANCE, instance);
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn dom_constructor() {
    Diff::new(entry!(0x0058_d760, bgs_default_object_manager::constructor(Ptr) -> Ptr))
        .goes_by_address(DOM_BY_ADDRESS)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            dom_world(e);
            vec![e.mem.alloc(0xa0)]
        })
        .run()
        .assert_same();
}

#[test]
fn dom_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x0058_d7f0,
        bgs_default_object_manager::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .goes_by_address(DOM_BY_ADDRESS)
    .inputs(&[Input::Of(&[0]), Input::Flag])
    .setup(|e, case| {
        dom_world(e);
        vec![e.mem.alloc(0xa0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn dom_destructor_body() {
    Diff::new(entry!(
        0x0058_d820,
        bgs_default_object_manager::destructor_body(Ptr)
    ))
    .goes_by_address(DOM_BY_ADDRESS)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        dom_world(e);
        vec![e.mem.alloc(0xa0)]
    })
    .run()
    .assert_same();
}

#[test]
fn dom_clear() {
    Diff::new(entry!(0x0058_d840, bgs_default_object_manager::clear(Ptr)))
        .goes_by_address(DOM_BY_ADDRESS)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            dom_world(e);
            vec![e.mem.alloc(0xa0)]
        })
        .run()
        .assert_same();
}

#[test]
fn dom_save() {
    Diff::new(entry!(0x0058_d870, bgs_default_object_manager::save(Ptr)))
        .goes_by_address(DOM_BY_ADDRESS)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            dom_world(e);
            let this = manager(e);
            for index in 0..DOM_OBJECT_COUNT {
                let object = e.mem.u32(this + DOM_OBJECTS + 4 * index);
                if object != 0 {
                    let form = e.mem.alloc(0x10);
                    e.mem.set_u32(form + 0xc, 0x0a00 + index);
                    e.mem.set_u32(this + DOM_OBJECTS + 4 * index, form);
                }
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn dom_load() {
    Diff::new(entry!(0x0058_d920, bgs_default_object_manager::load(Ptr, Ptr) -> bool))
        .goes_by_address(DOM_BY_ADDRESS)
        .ignore_calls(&[0x0040_1080])
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0x64, 0x65]), Input::Flag])
        .setup(|e, case| {
            dom_world(e);
            let this = e.mem.alloc(0xa0);
            let file = e.mem.alloc(0x20);
            e.mem.set_u32(file, case.word(1));
            e.mem.set_u32(file + 4, 0x88);
            e.mem.set_u32(
                file + 8,
                if case.word(0) == 0 {
                    0x1234
                } else {
                    0x4154_4144
                },
            );
            e.mem.set_u32(file + 0xc, 0);
            e.mem.set_u32(file + 0x14, case.word(2));
            for i in 0..0x88 {
                e.mem.set_u8(file + 0x10 + i, (i as u8).wrapping_mul(3));
            }
            vec![this, file]
        })
        .run()
        .assert_same();
}

#[test]
fn dom_init_item() {
    Diff::new(entry!(
        0x0058_da10,
        bgs_default_object_manager::init_item(Ptr)
    ))
    .goes_by_address(DOM_BY_ADDRESS)
    .ignore_calls(&[0x0040_1170])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        dom_world(e);
        let this = manager(e);
        e.mem
            .set_u8(this + 8, if case.word(0) == 0 { 0 } else { 8 });
        for index in 0..DOM_OBJECT_COUNT {
            let object = e.mem.u32(this + DOM_OBJECTS + 4 * index);
            if object != 0 {
                let form = e.mem.alloc(0x20);
                let expected = e.mem.u8(DOM_OBJECT_TABLE + index * 8 + 4);
                e.mem.set_u8(
                    form + 4,
                    if index % 2 == 0 {
                        expected
                    } else {
                        expected ^ 1
                    },
                );
                e.mem.set_u32(this + DOM_OBJECTS + 4 * index, form);
            }
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn dom_get_default_object() {
    Diff::new(entry!(
        0x0058_db10,
        bgs_default_object_manager::get_default_object(u32) -> u32
    ))
    .goes_by_address(DOM_BY_ADDRESS)
    .inputs(&[Input::Of(&[0, 1, 0x21, 0x30])])
    .setup(|e, case| {
        dom_world(e);
        e.register(0x0058_d680, |e, _| ret(e.mem.u32(DOM_INSTANCE)));
        let this = manager(e);
        e.mem.set_u32(DOM_INSTANCE, this);
        e.mem
            .set_u8(this + 8, if case.word(0) % 2 == 0 { 0 } else { 8 });
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}
