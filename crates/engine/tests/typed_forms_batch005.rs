//! The differential tests of the forms family's batch forms-005 units against their
//! translations: `BGSClipRoundsForm`, `BGSIdleCollection` and `BGSIdleMarker`, `BGSEquipType`,
//! `BGSDefaultObjectManager`, `BGSDebris`, `BGSEntryPoint`, `BGSConstructibleObject`,
//! `BGSEncounterZone`, `BGSExplosion`, `BGSHeadPart` and `BGSCameraShot`.
//!
//! One world serves each unit: the objects it reads, the globals and vtables it reaches, and
//! doubles for the callees by address that do real work. A callee the exe calls as a one-line body
//! that the typed code does in place is left out of the translation's calls with `ignore_calls`.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::forms::{
    bgs_camera_shot, bgs_clip_rounds_form, bgs_constructible_object, bgs_debris,
    bgs_default_object_manager, bgs_encounter_zone, bgs_entry_point, bgs_equip_type, bgs_explosion,
    bgs_head_part, bgs_idle_collection, bgs_idle_marker, FORMS,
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
    .family(&FORMS)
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
        self.family(&FORMS)
            .ignore_calls(&[BYTE_AT_4])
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
    0x0047_9e20,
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
    .family(&FORMS)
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
        // The first value of each input is the plain case, so the IDLA case with an even size
        // and the fix-up byte set always runs; the larger target keeps more of the others.
        .max_cases(1024)
        .inputs(&[
            // The first value of each is the plain case: an IDLA chunk of exactly the count's
            // bytes, with the fix-up byte set, so the ids are swapped.
            Input::Of(&[
                0x414c_4449,
                0x464c_4449,
                0x434c_4449,
                0x544c_4449,
                0x424c_4449,
                0x1234_5678,
            ]),
            Input::Of(&[1, 0, 2]),
            Input::Of(&[2, 0, 3]),
            Input::Of(&[4, 0, 1, 5]),
            Input::Of(&[1, 0, 0xff]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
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
            // The fix-up byte is its own word, so the swap runs even when the chunk size is
            // even (the IDLA path needs size == count * 4).
            e.mem.set_u8(file + 8, case.word(4) as u8);
            e.mem.set_u32(file + 0x10, 0x0102_0304);
            vec![this, file]
        })
        .run()
        .assert_same();
}

/// The load of an `IDLT` chunk with the forms family named: `is_own_chunk` is a `typed_call!`
/// into it, so its direct branch runs against the translation's call by address.
#[test]
fn idle_collection_load_timer_goes_direct() {
    Diff::new(entry!(0x0047_9c40, bgs_idle_collection::load(u32, u32)))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0x544c_4449]), Input::Of(&[0])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x20);
            let file = e.mem.alloc(0x20);
            e.mem.set_u32(file, case.word(0));
            e.mem.set_u32(file + 4, 4);
            e.mem.set_u32(file + 0x10, 0x3f80_0000);
            e.register(0x0047_26b0, |e, a| ret(e.mem.u32(a[0])));
            e.register(0x0047_27f0, |e, a| {
                for i in 0..4 {
                    let b = e.mem.u8(a[0] + 0x10 + i);
                    e.mem.set_u8(a[1] + i, b);
                }
                Ret::default()
            });
            vec![this, file]
        })
        .run()
        .assert_same();
}

#[test]
fn idle_collection_is_own_chunk() {
    Diff::new(entry!(0x0047_9e20, bgs_idle_collection::is_own_chunk(u32) -> bool))
        .family(&FORMS)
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
        .family(&FORMS)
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
        // One slot past the count, a usable idle in it: a walk that runs past the count
        // finds a difference.
        let array = e.mem.u32(this + IC_ARRAY);
        let count = u32::from(e.mem.u8(this + IC_COUNT));
        let bigger = e.mem.alloc((count + 1) * 4);
        for i in 0..count {
            let word = e.mem.u32(array + 4 * i);
            e.mem.set_u32(bigger + 4 * i, word);
        }
        let idle = idle_form(e, 0x30);
        e.mem.set_u8(idle + HAS_FILE, 1);
        e.mem.set_u32(idle + CAST_ANSWER, idle);
        e.mem.set_u32(bigger + 4 * count, idle);
        e.mem.set_u32(this + IC_ARRAY, bigger);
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

// ---- bgs_debris ---------------------------------------------------------------------------

/// The debris world: a debris form with the vtable slots `Load` uses, a file, and the chunk
/// reader over `chunks` (a `DATA` chunk's first byte a percentage, then a model name and a flag
/// byte).
fn debris_world(e: &mut Engine, record_type: u32, chunks: Vec<(u32, Vec<u8>)>) -> (u32, u32) {
    use std::cell::Cell;
    use std::rc::Rc;
    let this = e.mem.alloc(0x30);
    let vtable = e.mem.alloc(0x140);
    for (slot, target) in [
        (0x18u32, 0x0090_0000u32),
        (0x134, 0x0090_0010),
        (0xe0, 0x0090_0020),
        (0x130, 0x0090_0030),
    ] {
        e.mem.set_u32(vtable + slot, target);
    }
    e.mem.set_u32(this, vtable);
    for target in [0x0090_0000, 0x0090_0010, 0x0090_0020] {
        e.register(target, |_, _| Ret::default());
    }
    e.register(0x0090_0030, |_, _| 0x6000u32.into_ret());
    let file = e.mem.alloc(8);
    let list = Rc::new(chunks);
    let current = Rc::new(Cell::new(0usize));
    e.register_double(0x0047_2660, move |_, _| record_type.into_ret());
    let (l, c) = (list.clone(), current.clone());
    e.register_double(0x0047_26b0, move |_, _| {
        l.get(c.get()).map_or(0, |chunk| chunk.0).into_ret()
    });
    let (l, c) = (list.clone(), current.clone());
    e.register_double(0x0047_26f0, move |_, _| {
        c.set(c.get() + 1);
        u32::from(c.get() < l.len()).into_ret()
    });
    let (l, c) = (list.clone(), current.clone());
    e.register_double(0x0040_1660, move |_, _| {
        (l[c.get()].1.len() as u32).into_ret()
    });
    let (l, c) = (list, current);
    e.register_double(0x0047_2890, move |e, a| {
        let data = &l[c.get()].1;
        let n = (a[2] as usize).min(data.len());
        e.mem.write(a[1], &data[..n]);
        Ret::default()
    });
    e.register(0x0040_1000, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(0x0040_1030, |_, _| Ret::default());
    e.register(0x0044_a670, |e, a| {
        (e.mem.cstr(a[0]).len() as u32).into_ret()
    });
    let entry = e.mem.alloc(0x10);
    e.mem.set_u32(entry + 4, 0x5555);
    e.register_double(0x004f_a500, move |_, _| entry.into_ret());
    e.register(0x0048_9940, |_, _| Ret::default());
    e.register(0x005b_5e40, |_, _| Ret::default());
    e.register(0x0048_8fd0, |_, _| Ret::default());
    e.register(0x0048_8ff0, |_, _| Ret::default());
    e.register(0x0048_5110, |_, _| Ret::default());
    e.register(0x0048_4ab0, |_, _| Ret::default());
    e.register(0x0084_e3a0, |_, _| 0x0001_2345u32.into_ret());
    (this, file)
}

#[test]
fn debris_load() {
    Diff::new(entry!(0x004f_9f10, bgs_debris::load(Ptr, Ptr) -> bool))
        .goes_by_address(&[
            0x0048_5110,
            0x0048_4ab0,
            0x0044_a670,
            0x0040_1000,
            0x0040_1030,
            0x0084_e3a0,
        ])
        .inputs(&[Input::Of(&[0x51, 0x52])])
        .setup(|e, case| {
            let chunks = if case.word(0) == 0x52 {
                vec![
                    (0x4449_4445, b"Debris\0".to_vec()),
                    (0x444e_424f, vec![0; 12]),
                    (0x4154_4144, b"\x32a.nif\0\x07".to_vec()),
                    (0x5444_4f4d, vec![1, 2]),
                    (0x4154_4144, b"\x10b.nif\0".to_vec()),
                    (0x4154_4144, vec![]),
                ]
            } else {
                vec![]
            };
            let (this, file) = debris_world(e, case.word(0), chunks);
            vec![this, file]
        })
        .run()
        .assert_same();
}

#[test]
fn debris_load_warns_without_last_data() {
    Diff::new(entry!(0x004f_9f10, bgs_debris::load(Ptr, Ptr) -> bool))
        .goes_by_address(&[
            0x0048_5110,
            0x0048_4ab0,
            0x0044_a670,
            0x0040_1000,
            0x0040_1030,
            0x0084_e3a0,
        ])
        .inputs(&[Input::Of(&[0x52])])
        .setup(|e, _| {
            let (this, file) = debris_world(
                e,
                0x52,
                vec![(0x5444_4f4d, vec![1]), (0x4449_4445, b"Zone\0".to_vec())],
            );
            vec![this, file]
        })
        .run()
        .assert_same();
}

// ---- bgs_equip_type: GenerateDefaultMenuIcons ---------------------------------------------

/// The menu icon world: the globals the function reads and writes, and the doubles of
/// everything it calls. Ids below `found_below` already have an icon.
fn menu_icon_world(e: &mut Engine, found_below: u32, guard: u32) {
    e.map(0x011c_4000, 0x1000);
    e.map(0x0118_6000, 0x1000);
    e.map(0x011c_3000, 0x1000);
    e.set_global(0x011c_4ba0, guard);
    for equip_type in 0..14u32 {
        e.mem
            .set_u32(0x0118_69bc + equip_type * 4, 0x0a00_0000 + equip_type);
    }
    e.set_global(0x011c_3f2c, 0x0555_0000u32);
    e.register(0x0044_a670, |_, _| 17u32.into_ret());
    e.register_double(0x0048_39c0, move |_, a| {
        if a[0] < found_below {
            (0x0900_0000 + a[0]).into_ret()
        } else {
            0u32.into_ret()
        }
    });
    e.register(0x00ec_43fb, |_, a| a[0].into_ret());
    e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(0x0059_0210, |e, a| {
        e.mem.set_u32(a[0], 0x0f01_2000);
        a[0].into_ret()
    });
    e.put_vtable(0x0f01_2000, &[0; 0x4e]);
    e.mem.set_u32(0x0f01_2128, 0x0f01_2228);
    e.mem.set_u32(0x0f01_2134, 0x0f01_2234);
    for addr in [
        0x0f01_2228,
        0x0f01_2234,
        0x0040_6d30,
        0x0040_6d50,
        0x0048_9100,
        0x0046_03b0,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
}

#[test]
fn equip_type_generate_default_menu_icons() {
    Diff::new(entry!(
        0x0047_9570,
        bgs_equip_type::generate_default_menu_icons()
    ))
    .goes_by_address(&[0x0044_a670, 0x0048_39c0, 0x0040_1000])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        menu_icon_world(e, 0x258 + 13, case.word(0));
        vec![]
    })
    .run()
    .assert_same();
}

// ---- bgs_entry_point ----------------------------------------------------------------------

/// The entry point table's word at entry 5, the function argument counts and the function
/// table, as the translation's tests lay them out.
const ENTRY_POINT_TABLE: u32 = 0x0119_6ee0;
const FUNCTION_ARGUMENT_COUNTS: u32 = 0x0119_7400;
const FUNCTION_TABLE: u32 = 0x0119_7390;

#[test]
fn entry_point_function_argument_count() {
    Diff::new(entry!(
        0x005e_5b30,
        bgs_entry_point::function_argument_count(u32) -> u8
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, case| {
        e.map(FUNCTION_ARGUMENT_COUNTS, 0x10);
        e.mem.set_u8(FUNCTION_ARGUMENT_COUNTS, 4);
        e.mem.set_u8(FUNCTION_ARGUMENT_COUNTS + 4, 1);
        e.mem.set_u8(FUNCTION_ARGUMENT_COUNTS + 8, 0xff);
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn entry_point_run_function() {
    Diff::new(entry!(
        0x005e_5b40,
        bgs_entry_point::run_function(u32, u32, u32, u32, u32, u32)
    ))
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0x10]),
        Input::Of(&[0x20]),
        Input::Of(&[0x1ff]),
        Input::Of(&[0x40]),
        Input::Of(&[0x50]),
    ])
    .setup(|e, case| {
        e.map(FUNCTION_TABLE, 0x30);
        e.mem.set_u32(FUNCTION_TABLE + 0xc, 0x0650_0000);
        e.register(0x0650_0000, |_, _| Ret::default());
        case.words()
    })
    .run()
    .assert_same();
}

thread_local! {
    static ENTRY_SITE_ASKED: std::cell::RefCell<Vec<Vec<u32>>> =
        const { std::cell::RefCell::new(Vec::new()) };
    static ENTRY_SITE_ANSWER: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) };
}

fn entry_site_handler(_: &mut Engine, a: &[u32]) -> Option<u32> {
    ENTRY_SITE_ASKED.with(|s| s.borrow_mut().push(a.to_vec()));
    ENTRY_SITE_ANSWER.with(std::cell::Cell::get)
}

/// The world of `HandleEntryPoint`: entry point 5 with 2 filters and function type 1 of 1
/// argument, a perk entry list for the actor, and the vtable slots' stand-ins.
fn entry_point_world(e: &mut Engine, conditions: bool) -> u32 {
    e.map(0x011d_ea3c, 4);
    e.map(ENTRY_POINT_TABLE, 0x100);
    e.mem.set_u32(ENTRY_POINT_TABLE + 0x50, 0x0105_0000);
    e.mem.set_u8(ENTRY_POINT_TABLE + 0x54, 2);
    e.mem.set_u8(ENTRY_POINT_TABLE + 0x5c, 1);
    e.map(FUNCTION_ARGUMENT_COUNTS, 0x10);
    e.mem.set_u8(FUNCTION_ARGUMENT_COUNTS + 4, 1);
    e.map(FUNCTION_TABLE, 0x30);
    e.mem.set_u32(FUNCTION_TABLE + 0x18, 0x0650_0000);
    e.register_double(0x0650_0000, |e, a| {
        assert_eq!(e.mem.u32(a[3]), 0x77);
        Ret::default()
    });
    e.register(0x0068_15c0, |_, a| a[0].into_ret());
    e.register(0x0072_6070, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register(0x0056_6950, |_, _| false.into_ret());
    e.register(0x005b_5e40, |_, _| Ret::default());
    let perk_vtable = e.mem.alloc(12);
    for (slot, target) in [(0u32, 0x0650_0100u32), (4, 0x0650_0104), (8, 0x0650_0108)] {
        e.mem.set_u32(perk_vtable + slot, target);
    }
    e.register_double(0x0650_0100, move |e, a| {
        assert_eq!(a[1], 2);
        assert_eq!(e.mem.u32(a[2] + 4), 0x66);
        conditions.into_ret()
    });
    e.register(0x0650_0104, |_, _| 2u32.into_ret());
    e.register(0x0650_0108, |_, _| 0x99u32.into_ret());
    let perk = e.mem.alloc(4);
    e.mem.set_u32(perk, perk_vtable);
    let list = e.mem.alloc(8);
    e.mem.set_u32(list, perk);
    let actor_vtable = e.mem.alloc(0x4b0);
    e.mem.set_u32(actor_vtable + 0x4ac, 0x0650_0200);
    e.register_double(0x0650_0200, move |_, _| list.into_ret());
    let actor = e.mem.alloc(4);
    e.mem.set_u32(actor, actor_vtable);
    actor
}

#[test]
fn entry_point_handle_entry_point() {
    use engine_core::abi::AbiFn;
    Diff::new((
        0x005e_58f0,
        bgs_entry_point::handle_entry_point_words as AbiFn,
    ))
    .goes_by_address(&[0x0068_15c0, 0x0072_6070, 0x005e_5b30, 0x005e_5b40])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0x77, 0])])
    .setup(|e, case| {
        let conditions = case.word(0) % 2 == 0;
        let actor = entry_point_world(e, conditions);
        match case.word(0) {
            3 | 4 => {
                // A teammate: the actor test passes. Case 4 has JIP's switch on with an
                // answer, so the teammate's own entries are asked; case 3 has no answer.
                e.register(0x0056_6950, |_, _| true.into_ret());
                let player = e.mem.alloc(4);
                let vtable = e.mem.u32(actor);
                e.mem.set_u32(player, vtable);
                e.set_global(0x011d_ea3c, player);
                if case.word(0) == 4 {
                    e.on_site_for_test(0x005e_592f, entry_site_handler);
                    ENTRY_SITE_ASKED.with(|s| s.borrow_mut().clear());
                    ENTRY_SITE_ANSWER.with(|c| c.set(Some(1)));
                    e.set_jip_patches(engine_core::extend::jip_patches::NPC_PERKS);
                }
            }
            _ => {}
        }
        vec![5, actor, 0x66, case.word(1)]
    })
    .run()
    .assert_same();
}

// ---- bgs_constructible_object --------------------------------------------------------------

/// An object of 0xc0 bytes with a vtable whose every slot is the name stand-in `0x7777`.
fn co_object(e: &mut Engine) -> u32 {
    e.put_vtable(0x0170_0000, &[0x0000_3000; 0x50]);
    e.register(0x0000_3000, |_, _| 0x7777u32.into_ret());
    let this = e.mem.alloc(0xc0);
    e.mem.set_u32(this, 0x0170_0000);
    this
}

/// The world of `InitItem`: the form id resolution's doubles. `skip` makes the form skip it,
/// `found` is what the cast adds to a found form (0: nothing is found).
fn co_init_world(e: &mut Engine, skip: bool, found: u32) {
    e.register_double(0x0040_13e0, move |_, _| u32::from(skip).into_ret());
    e.register(0x0051_a9a0, |_, _| Ret::default());
    e.register(0x0048_4e60, |_, _| 0x55u32.into_ret());
    e.register(0x0048_5d50, |e, a| {
        let id = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], id | 0x0200_0000);
        Ret::default()
    });
    e.register(0x0048_39c0, |_, a| (a[0] ^ 0x0200_0000).into_ret());
    e.register_double(0x00ec_43fb, move |_, a| {
        if found != 0 { a[0] + found } else { 0 }.into_ret()
    });
    e.register(0x0084_e3a0, |_, _| 0x1234u32.into_ret());
    e.register(0x005b_5e40, |_, _| Ret::default());
    e.register(0x0048_4ab0, |_, _| Ret::default());
}

#[test]
fn constructible_object_init_item() {
    Diff::new(entry!(
        0x004f_95a0,
        bgs_constructible_object::init_item(Ptr)
    ))
    .goes_by_address(&[
        0x0048_4e60,
        0x0048_5d50,
        0x0048_39c0,
        0x0084_e3a0,
        0x0048_4ab0,
    ])
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 0x10]),
        Input::Of(&[0, 0x41]),
        Input::Of(&[0, 0x42]),
    ])
    .setup(|e, case| {
        co_init_world(e, case.word(0) != 0, case.word(1));
        let this = co_object(e);
        e.mem.set_u32(this + 0xac, case.word(2));
        e.mem.set_u32(this + 0xb0, case.word(3));
        vec![this]
    })
    .run()
    .assert_same();
}

/// The record world of `Load`: a file whose chunks are read in order, and an object with the
/// vtable slots `Load` calls.
fn co_load_world(e: &mut Engine, chunks: &[(u32, &[u8])]) -> (u32, u32) {
    use std::cell::Cell;
    use std::rc::Rc;
    let this = co_object(e);
    let file = e.mem.alloc(0x40);
    let list: Vec<(u32, Vec<u8>)> = chunks.iter().map(|(s, d)| (*s, d.to_vec())).collect();
    let list = Rc::new(list);
    let position = Rc::new(Cell::new(0usize));
    let (l, p) = (list.clone(), position.clone());
    e.register_double(0x0047_26b0, move |_, _| {
        l.get(p.get()).map_or(0, |c| c.0).into_ret()
    });
    let (l, p) = (list.clone(), position.clone());
    e.register_double(0x0047_26f0, move |_, _| {
        p.set(p.get() + 1);
        u32::from(p.get() < l.len()).into_ret()
    });
    let (l, p) = (list.clone(), position.clone());
    e.register_double(0x0040_1660, move |_, _| {
        (l[p.get()].1.len() as u32).into_ret()
    });
    let (l, p) = (list.clone(), position.clone());
    e.register_double(0x0047_2890, move |e, a| {
        let data = &l[p.get()].1;
        let n = (a[2] as usize).min(data.len());
        e.mem.write(a[1], &data[..n]);
        Ret::default()
    });
    let (l, p) = (list, position);
    e.register_double(0x0047_27f0, move |e, a| {
        let data = &l[p.get()].1;
        let n = 4.min(data.len());
        e.mem.write(a[1], &data[..n]);
        Ret::default()
    });
    e.register(0x0040_3570, |_, _| 0x1_0005u32.into_ret());
    for addr in [
        0x0048_7050,
        0x0048_92d0,
        0x0048_a7b0,
        0x0048_e3d0,
        0x0047_a290,
        0x006e_cd40,
        0x0048_cd90,
        0x0047_81e0,
        0x0048_61f0,
        0x0048_5110,
        0x0048_4ab0,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    (this, file)
}

#[test]
fn constructible_object_load() {
    let chunks: &[(u32, &[u8])] = &[
        (0x4449_4445, b"Editor\0"),
        (0x4154_4144, &[0; 4]),
        (0x444e_424f, &[0; 12]),
        (0x4c4c_5546, b"Name\0"),
        (0x4c44_4f4d, b"m\0"),
        (0x5444_4f4d, &[0; 4]),
        (0x5344_4f4d, &[1, 2, 3]),
        (0x4e4f_4349, &[0; 4]),
        (0x4f43_494d, &[0; 4]),
        (0x4952_4353, &[0x34, 0x12, 0, 0]),
        (0x5453_4544, &[0; 4]),
        (0x4454_5344, &[0; 4]),
        (0x4d41_4e52, &[0x11, 0, 0, 0]),
        (0x4d41_4e43, &[0x22, 0, 0, 0]),
        (0x5858_5858, &[0; 4]),
    ];
    Diff::new(entry!(
        0x004f_96f0,
        bgs_constructible_object::load(Ptr, Ptr) -> bool
    ))
    .goes_by_address(&[0x0048_5110, 0x0048_4ab0])
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        let (this, file) = co_load_world(e, chunks);
        vec![this, file]
    })
    .run()
    .assert_same();
}

#[test]
fn constructible_object_load_of_a_null_object() {
    Diff::new(entry!(
        0x004f_96f0,
        bgs_constructible_object::load(Ptr, Ptr) -> bool
    ))
    .goes_by_address(&[0x0048_5110, 0x0048_4ab0])
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        let (_, file) = co_load_world(
            e,
            &[
                (0x4c4c_5546, &[0]),
                (0x4c44_4f4d, &[0]),
                (0x5453_4544, &[0]),
            ],
        );
        vec![0, file]
    })
    .run()
    .assert_same();
}

#[test]
fn constructible_object_save() {
    Diff::new(entry!(0x004f_9a90, bgs_constructible_object::save(Ptr)))
        .goes_by_address(&[0x0048_55a0, 0x0048_5680, 0x0048_5910, 0x0084_e3a0])
        .inputs(&[Input::Of(&[0]), Input::Flag])
        .setup(|e, case| {
            for addr in [
                0x0048_55a0,
                0x0048_5680,
                0x0048_5910,
                0x0048_7010,
                0x0048_a520,
                0x0048_e370,
                0x0047_a240,
                0x0048_cca0,
                0x0047_7f20,
                0x0048_5e00,
            ] {
                e.register(addr, |_, _| Ret::default());
            }
            e.register(0x0084_e3a0, |e, a| e.mem.u32(a[0] + 0xc).into_ret());
            let this = co_object(e);
            if case.word(1) != 0 {
                for offset in [0xacu32, 0xb0] {
                    let form = e.mem.alloc(0x10);
                    e.mem.set_u32(form + 0xc, 0x9000 + offset);
                    e.mem.set_u32(this + offset, form);
                }
            }
            vec![this]
        })
        .run()
        .assert_same();
}

// ---- bgs_head_part ------------------------------------------------------------------------

const HP_VTABLE: u32 = 0x0200_0000;
const HP_SET_EDITOR_ID: u32 = 0x0300_0000;
const HP_LOAD_BOUNDS: u32 = 0x0300_0010;
const HP_NAME: u32 = 0x0300_0020;

/// A head part of 0x50 bytes whose vtable answers the editor id, bounds and name slots.
fn hp_part(e: &mut Engine) -> u32 {
    e.map(HP_VTABLE, 0x200);
    e.mem.set_u32(HP_VTABLE + 0x134, HP_SET_EDITOR_ID);
    e.mem.set_u32(HP_VTABLE + 0xe0, HP_LOAD_BOUNDS);
    e.mem.set_u32(HP_VTABLE + 0x130, HP_NAME);
    e.register(HP_SET_EDITOR_ID, |_, _| Ret::default());
    e.register(HP_LOAD_BOUNDS, |_, _| Ret::default());
    e.register(HP_NAME, |_, _| 0x0aaeu32.into_ret());
    let part = e.mem.alloc(0x50);
    e.mem.set_u32(part, HP_VTABLE);
    part
}

#[test]
fn head_part_add_extra_part() {
    use std::cell::RefCell;
    use std::rc::Rc;
    let added: Rc<RefCell<Vec<(u32, u32)>>> = Rc::new(RefCell::new(vec![]));
    let seen = added.clone();
    Diff::new(entry!(0x005e_7790, bgs_head_part::add_extra_part(Ptr, u32)))
        .inputs(&[Input::Of(&[0x1000]), Input::Of(&[0, 0x77])])
        .setup(move |e, case| {
            let sink = seen.clone();
            e.register_double(0x005a_e3d0, move |e, a| {
                sink.borrow_mut().push((a[0], e.mem.u32(a[1])));
                Ret::default()
            });
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// The load world: a head part, a file, and the chunk reader over `chunks`.
fn hp_load_world(e: &mut Engine, form_type: u32, chunks: &[(u32, &[u8])]) -> (u32, u32) {
    use std::cell::Cell;
    use std::rc::Rc;
    let part = hp_part(e);
    let file = e.mem.alloc(0x300);
    let list: Vec<(u32, Vec<u8>)> = chunks.iter().map(|(s, d)| (*s, d.to_vec())).collect();
    let list = Rc::new(list);
    let position = Rc::new(Cell::new(0usize));
    e.register_double(0x0047_2660, move |_, _| form_type.into_ret());
    let (l, p) = (list.clone(), position.clone());
    e.register_double(0x0047_26b0, move |_, _| {
        l.get(p.get()).map_or(0, |c| c.0).into_ret()
    });
    let (l, p) = (list.clone(), position.clone());
    e.register_double(0x0040_1660, move |_, _| {
        (l[p.get()].1.len() as u32).into_ret()
    });
    let (l, p) = (list.clone(), position.clone());
    e.register_double(0x0047_2890, move |e, a| {
        let data = &l[p.get()].1;
        let n = (a[2] as usize).min(data.len());
        e.mem.write(a[1], &data[..n]);
        Ret::default()
    });
    let (l, p) = (list.clone(), position.clone());
    e.register_double(0x0047_27f0, move |e, a| {
        let data = &l[p.get()].1;
        let n = 4.min(data.len());
        e.mem.write(a[1], &data[..n]);
        Ret::default()
    });
    let (_, p) = (list, position);
    e.register_double(0x0047_26f0, move |_, _| {
        p.set(p.get() + 1);
        u32::from(p.get() < 0x100).into_ret()
    });
    e.register(0x0040_3570, |_, _| 0x1_0005u32.into_ret());
    for addr in [
        0x0048_5110,
        0x0048_92d0,
        0x0048_a7b0,
        0x0048_7050,
        0x005a_e3d0,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    (part, file)
}

#[test]
fn head_part_load() {
    let chunks: &[(u32, &[u8])] = &[
        (0x4449_4445, b"HairA\0"),
        (0x444e_424f, &[0; 12]),
        (0x4c4c_5546, b"x\0"),
        (0x4c44_4f4d, b"m\0"),
        (0x4444_4f4d, &[0; 4]),
        (0x4453_4f4d, &[0; 4]),
        (0x5444_4f4d, &[0; 4]),
        (0x5344_4f4d, &[1, 2, 3]),
        (0x4154_4144, &[9]),
        (0x4d41_4e48, &[0x34, 0x12, 0, 0]),
    ];
    Diff::new(entry!(0x005e_7530, bgs_head_part::load(Ptr, Ptr) -> bool))
        .goes_by_address(&[0x0048_5110, 0x005e_7790])
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[8, 9])])
        .setup(move |e, case| {
            let chunks = if case.word(1) == 9 && case.word(0) == 0 {
                chunks
            } else if case.word(1) == 9 {
                &[(0x4c4c_5546u32, &[0u8][..]), (0x4c44_4f4d, &[0])][..]
            } else {
                &[]
            };
            let (part, file) = hp_load_world(e, case.word(1), chunks);
            vec![if case.word(0) == 0 { part } else { 0 }, file]
        })
        .run()
        .assert_same();
}

/// The world of `InitItem`: a head part and the list of extra-part ids.
fn hp_init_world(e: &mut Engine, ids: &[u32]) -> (u32, Vec<u32>) {
    let part = hp_part(e);
    let mut nodes = vec![];
    let mut next = 0;
    for &id in ids.iter().rev() {
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, id);
        e.mem.set_u32(node + 4, next);
        next = node;
        nodes.insert(0, node);
    }
    e.register(0x0040_13e0, |_, _| 0u32.into_ret());
    e.register(0x0048_aa80, |_, _| Ret::default());
    e.register_double(0x0062_4700, move |_, _| next.into_ret());
    e.register(0x0082_56d0, |_, _| 0u32.into_ret());
    e.register(0x0068_15c0, |_, a| a[0].into_ret());
    e.register(0x0072_6070, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register(0x0048_4e60, |_, _| 0x0f11eu32.into_ret());
    e.register(0x0048_5d50, |e, a| {
        let id = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], id | 0x0100_0000);
        Ret::default()
    });
    e.register(0x0048_39c0, |_, a| a[0].into_ret());
    // Ids with bit 0x10 set are missing.
    e.register(0x00ec_43fb, |_, a| {
        if a[0] & 0x10 != 0 { 0 } else { a[0] + 1 }.into_ret()
    });
    e.register(0x0084_e3a0, |_, _| 0x0abcu32.into_ret());
    e.register(0x0090_5330, |e, a| {
        let next = e.mem.u32(a[0] + 4);
        let after = e.mem.u32(next + 4);
        e.mem.set_u32(a[0] + 4, after);
        Ret::default()
    });
    e.register(0x0072_6c60, |e, a| {
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], value);
        Ret::default()
    });
    for addr in [0x005b_5e40, 0x0063_f7b0, 0x0048_4ab0] {
        e.register(addr, |_, _| Ret::default());
    }
    (part, nodes)
}

#[test]
fn head_part_init_item() {
    Diff::new(entry!(0x005e_77b0, bgs_head_part::init_item(Ptr)))
        .goes_by_address(&[
            0x0082_56d0,
            0x0068_15c0,
            0x0048_4e60,
            0x0048_5d50,
            0x0048_39c0,
            0x0084_e3a0,
            0x0072_6070,
            0x0048_4ab0,
        ])
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            let (part, _) = hp_init_world(e, &[0x1, 0x12, 0x3]);
            vec![part]
        })
        .run()
        .assert_same();
}

#[test]
fn head_part_save() {
    Diff::new(entry!(0x005e_7480, bgs_head_part::save(Ptr)))
        .goes_by_address(&[
            0x0048_55a0,
            0x0048_58f0,
            0x0048_5910,
            0x0048_5680,
            0x0082_56d0,
            0x0068_15c0,
            0x0072_6070,
            0x0084_e3a0,
        ])
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            for addr in [
                0x0048_55a0,
                0x0048_7010,
                0x0048_a520,
                0x0048_58f0,
                0x0048_5910,
                0x0048_5680,
            ] {
                e.register(addr, |_, _| Ret::default());
            }
            e.register(0x0062_4700, |_, a| (a[0] + 0x48).into_ret());
            e.register(0x0082_56d0, |e, a| (e.mem.u32(a[0]) == 0).into_ret());
            e.register(0x0068_15c0, |_, a| a[0].into_ret());
            e.register(0x0072_6070, |e, a| e.mem.u32(a[0] + 4).into_ret());
            e.register(0x0084_e3a0, |_, a| (a[0] | 0x0100_0000).into_ret());
            let this = e.mem.alloc(0x60);
            e.mem.set_u8(this + 0x44, 0x83);
            let next = e.mem.alloc(8);
            e.mem.set_u32(next, 0x22);
            e.mem.set_u32(this + 0x48, 0x11);
            e.mem.set_u32(this + 0x4c, next);
            vec![this]
        })
        .run()
        .assert_same();
}

// ---- bgs_explosion ------------------------------------------------------------------------

const EX_SLOT_CLEAR_DATA: u32 = 0x0400_0018;
const EX_SLOT_LOAD_BOUND: u32 = 0x0400_00e0;
const EX_SLOT_EDITOR_ID: u32 = 0x0400_0130;
const EX_SLOT_SET_EDITOR_ID: u32 = 0x0400_0134;
const EX_EDITOR_ID: u32 = 0x00ab_cdef;

/// An explosion of 0xa8 bytes with a vtable answering the slots it uses.
fn explosion(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0xa8);
    let vtable = e.mem.alloc(0x140);
    for (slot, target) in [
        (0x18, EX_SLOT_CLEAR_DATA),
        (0xe0, EX_SLOT_LOAD_BOUND),
        (0x130, EX_SLOT_EDITOR_ID),
        (0x134, EX_SLOT_SET_EDITOR_ID),
    ] {
        e.mem.set_u32(vtable + slot, target);
    }
    e.mem.set_u32(this, vtable);
    for addr in [
        EX_SLOT_CLEAR_DATA,
        EX_SLOT_LOAD_BOUND,
        EX_SLOT_SET_EDITOR_ID,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(EX_SLOT_EDITOR_ID, |_, _| EX_EDITOR_ID.into_ret());
    this
}

/// The shared accessors of the explosion's fields, like the game.
fn ex_accessors(e: &mut Engine) {
    for (addr, offset) in [
        (0x004f_d3c0u32, 0x84u32),
        (0x0091_85e0, 0x94),
        (0x0051_6bf0, 0x90),
        (0x004f_d380, 0x70),
    ] {
        e.register_double(addr, move |e, a| ret(e.mem.u32(a[0] + offset)));
    }
    for (addr, offset) in [
        (0x008a_c890u32, 0x80u32),
        (0x004f_ebf0, 0x94),
        (0x0057_bd60, 0x70),
    ] {
        e.register_double(addr, move |e, a| {
            e.mem.set_u32(a[0] + offset, a[1]);
            Ret::default()
        });
    }
}

/// The addresses the explosion natives reach by address.
const EX_BY_ADDRESS: &[u32] = &[
    0x0048_4e60,
    0x0048_5d50,
    0x0048_39c0,
    0x0084_e3a0,
    0x0048_4ab0,
    0x004f_adc0,
    0x004f_b070,
    0x004f_b090,
    0x004f_b0b0,
    0x004f_b7a0,
    0x004f_ad20,
];

/// The world every explosion Diff shares: the vtables' slots, the accessors and the doubles of
/// the cast, the file functions and the component loaders.
fn ex_world(e: &mut Engine) {
    ex_accessors(e);
    e.register(0x00ec_43fb, |_, a| {
        if a[0] == 0x1234 { 0 } else { a[0] }.into_ret()
    });
    e.register(0x0048_4e60, |_, _| 0x7000u32.into_ret());
    e.register(0x0048_5d50, |e, a| {
        let id = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], id | 0x0200_0000);
        Ret::default()
    });
    e.register(0x0048_39c0, |_, a| (a[0] ^ 0x0200_0000).into_ret());
    e.register(0x0084_e3a0, |_, a| (a[0] | 0x0100_0000).into_ret());
    e.register(0x0048_4ab0, |e, a| {
        let flags = e.mem.u8(a[0] + 8);
        let flags = if a[1] != 0 { flags | 8 } else { flags & !8 };
        e.mem.set_u8(a[0] + 8, flags);
        Ret::default()
    });
    for addr in [
        0x005b_5e40,
        0x0048_7490,
        0x0048_3210,
        0x006e_cd40,
        0x0048_7010,
        0x0048_91d0,
        0x0048_92d0,
        0x0048_a7b0,
        0x0047_bd70,
        0x0048_7450,
        0x0048_5110,
        0x0048_61f0,
        0x0048_5e20,
        0x0048_55a0,
        0x0048_5680,
        0x0048_5910,
        0x0048_51b0,
        0x0048_5270,
        0x0040_1460,
        0x0040_1030,
        0x0050_e820,
        0x0040_2d00,
        0x0048_8f50,
        0x0048_30a0,
        0x004f_9d90,
        0x0048_7420,
        0x004f_aa00,
        0x004f_15a0,
        0x0041_fd00,
        0x0048_9070,
        0x0059_1300,
        0x0050_e9f0,
        0x004f_aa20,
        0x004f_aaa0,
        0x0058_e8f0,
        0x0058_e9d0,
        0x0043_d4d0,
        0x0045_c6b0,
        0x0044_3d30,
        0x0044_7080,
        0x004a_d050,
        0x004a_d270,
        0x00a5_d2c0,
        0x004f_b970,
        0x0050_ee50,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(0x0040_1500, |_, _| 0u32.into_ret());
}

#[test]
fn explosion_get_data() {
    Diff::new(entry!(0x0047_7950, bgs_explosion::get_data(Ptr, u32) -> u32))
        .goes_by_address(&[0x004f_adc0])
        .inputs(&[Input::Of(&[0]), Input::Of(&[0, 1, 2, 0x100, 0xffff_ffff])])
        .setup(|e, case| {
            ex_world(e);
            let this = explosion(e);
            e.mem.set_u32(this + 0x74 + 0x14, case.word(0));
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn explosion_data_block() {
    Diff::new(entry!(0x004f_adc0, bgs_explosion::data_block(Ptr) -> Ptr))
        .inputs(&[Input::Of(&[0, 0x1000])])
        .setup(|_e, case| vec![case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn explosion_word_accessors() {
    Diff::new(entry!(0x004f_b070, bgs_explosion::word_at_80(Ptr) -> u32))
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            let this = e.mem.alloc(0x100);
            e.mem.set_u32(this + 0x80, 0x1234);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_b090, bgs_explosion::set_word_84(Ptr, u32)))
        .inputs(&[Input::Word])
        .setup(|e, case| vec![e.mem.alloc(0x100), case.word(0)])
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_b0b0, bgs_explosion::set_word_90(Ptr, u32)))
        .inputs(&[Input::Word])
        .setup(|e, case| vec![e.mem.alloc(0x100), case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn explosion_construct() {
    Diff::new(entry!(0x004f_abf0, bgs_explosion::construct(Ptr) -> Ptr))
        .goes_by_address(&[0x004f_ade0, 0x004f_adc0])
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            ex_world(e);
            vec![e.mem.alloc(0xa8)]
        })
        .run()
        .assert_same();
}

#[test]
fn explosion_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x004f_acf0,
        bgs_explosion::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .goes_by_address(&[0x004f_ad20])
    .inputs(&[Input::Of(&[0]), Input::Flag])
    .setup(|e, case| {
        ex_world(e);
        vec![explosion(e), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn explosion_destructor_body() {
    Diff::new(entry!(0x004f_ad20, bgs_explosion::destructor_body(Ptr)))
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            ex_world(e);
            vec![explosion(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn explosion_initialize_data() {
    Diff::new(entry!(0x004f_ade0, bgs_explosion::initialize_data(Ptr)))
        .goes_by_address(&[0x004f_adc0])
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            ex_world(e);
            let this = explosion(e);
            e.mem.set_u32(this + 0x70, 0x1234);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn explosion_init_item() {
    Diff::new(entry!(0x004f_ae10, bgs_explosion::init_item(Ptr)))
        .goes_by_address(EX_BY_ADDRESS)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            ex_world(e);
            let this = explosion(e);
            e.mem
                .set_u8(this + 8, if case.word(0) == 0 { 0 } else { 8 });
            if case.word(1) != 0 {
                e.mem.set_u32(this + 0x80, 0x10);
                e.mem.set_u32(this + 0x84, 0x20);
                e.mem.set_u32(this + 0x94, 0);
                e.mem.set_u32(this + 0x90, 0x3ff);
                e.mem.set_u32(this + 0x70, 0x40);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

/// The file world of `Load`: a file whose chunks are read in order.
fn ex_load_world(
    e: &mut Engine,
    form_type: u32,
    chunks: &[(u32, &[u8])],
    swaps: bool,
) -> (u32, u32) {
    use std::cell::Cell;
    use std::rc::Rc;
    ex_world(e);
    let this = explosion(e);
    let file = e.mem.alloc(0x40);
    let list: Vec<(u32, Vec<u8>)> = chunks.iter().map(|(s, d)| (*s, d.to_vec())).collect();
    let list = Rc::new(list);
    let position = Rc::new(Cell::new(0usize));
    e.register_double(0x0047_2660, move |_, _| form_type.into_ret());
    let (l, p) = (list.clone(), position.clone());
    e.register_double(0x0047_26b0, move |_, _| {
        l.get(p.get()).map_or(0, |c| c.0).into_ret()
    });
    let (l, p) = (list.clone(), position.clone());
    e.register_double(0x0047_26f0, move |_, _| {
        p.set(p.get() + 1);
        u32::from(p.get() < l.len()).into_ret()
    });
    let (l, p) = (list.clone(), position.clone());
    e.register_double(0x0040_1660, move |_, _| {
        (l[p.get()].1.len() as u32).into_ret()
    });
    let (l, p) = (list.clone(), position.clone());
    e.register_double(0x0047_2890, move |e, a| {
        let data = &l[p.get()].1;
        let n = (a[2] as usize).min(data.len());
        e.mem.write(a[1], &data[..n]);
        Ret::default()
    });
    let (l, p) = (list.clone(), position.clone());
    e.register_double(0x0047_27f0, move |e, a| {
        let data = &l[p.get()].1;
        let n = 4.min(data.len());
        e.mem.write(a[1], &data[..n]);
        Ret::default()
    });
    let (l, p) = (list, position);
    e.register_double(0x0047_2840, move |e, a| {
        let data = &l[p.get()].1;
        let n = 2.min(data.len());
        e.mem.write(a[1], &data[..n]);
        Ret::default()
    });
    e.register_double(0x0040_1680, move |_, _| u32::from(swaps).into_ret());
    (this, file)
}

#[test]
fn explosion_load() {
    let chunks: &[(u32, &[u8])] = &[
        (0x4449_4445, b"Boom\0"),
        (0x444e_424f, &[0; 12]),
        (0x4c4c_5546, b"x\0"),
        (0x4c44_4f4d, b"m\0"),
        (0x5444_4f4d, &[0; 4]),
        (0x4d41_4e45, &[1, 0, 0, 0]),
        (0x4d54_4945, &[2, 0, 0, 0]),
        (0x4d41_4e41, &[3, 0]),
        (0x4541_4d54, &[4, 0]),
        (0x4d41_4e4d, &[5, 0, 0, 0]),
        (0x4d41_4e49, &[6, 0, 0, 0]),
        (0x4154_4144, &[7; 0x34]),
        (0x5858_5858, &[0; 4]),
    ];
    Diff::new(entry!(0x004f_b0d0, bgs_explosion::load(Ptr, Ptr) -> bool))
        .goes_by_address(&[0x0048_5110, 0x0048_4ab0])
        .inputs(&[Input::Of(&[0x51, 0x50]), Input::Flag])
        .setup(move |e, case| {
            let chunks = if case.word(0) == 0x51 { chunks } else { &[] };
            let (this, file) = ex_load_world(e, case.word(0), chunks, case.word(1) != 0);
            vec![this, file]
        })
        .run()
        .assert_same();
}

#[test]
fn explosion_save() {
    Diff::new(entry!(0x004f_b3b0, bgs_explosion::save(Ptr)))
        .goes_by_address(&[
            0x0048_55a0,
            0x0048_5680,
            0x0048_5910,
            0x0084_e3a0,
            0x004f_adc0,
            0x004f_b070,
            0x004f_b090,
            0x004f_b0b0,
        ])
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            ex_world(e);
            let this = explosion(e);
            e.mem.set_u32(this + 0x80, 0x10);
            e.mem.set_u32(this + 0x84, 0x20);
            e.mem.set_u32(this + 0x94, 0x30);
            e.mem.set_u32(this + 0x90, 0x40);
            e.mem.set_u32(this + 0x70, 0x50);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn explosion_copy() {
    Diff::new(entry!(0x004f_b5a0, bgs_explosion::copy(Ptr, u32)))
        .goes_by_address(&[0x004f_adc0])
        .inputs(&[Input::Of(&[0]), Input::Flag])
        .setup(|e, case| {
            ex_world(e);
            let this = explosion(e);
            let other = explosion(e);
            e.mem.set_u32(other + 0x70, 0x88);
            for i in 0..0x34 {
                e.mem.set_u8(other + 0x74 + i, i as u8);
            }
            let other = if case.word(1) == 0 { 0x1234 } else { other };
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn explosion_compare() {
    Diff::new(entry!(0x004f_b610, bgs_explosion::compare(Ptr, u32) -> bool))
        .goes_by_address(&[0x004f_adc0])
        .inputs(&[Input::Of(&[0]), Input::Flag])
        .setup(|e, case| {
            ex_world(e);
            let this = explosion(e);
            let other = explosion(e);
            e.mem.set_u32(other + 0x70, 0x88);
            e.mem.set_u32(this + 0x74, 1);
            let other = if case.word(1) == 0 { 0x1234 } else { other };
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn explosion_queue_files() {
    Diff::new(entry!(
        0x004f_b6a0,
        bgs_explosion::queue_files(Ptr, u32, u32)
    ))
    .inputs(&[Input::Of(&[0]), Input::Of(&[7]), Input::Of(&[8])])
    .setup(|e, case| {
        e.map(0x011c_3000, 0x1000);
        e.map(0x011c_a000, 0x1000);
        e.set_global(0x011c_3b3c, 0x4444u32);
        let shared = e.mem.alloc(0x100);
        e.set_global(0x011c_a284, shared);
        e.register_double(0x0048_cee0, |_, a| u32::from(a[0] != 0xdead).into_ret());
        e.register(0x0045_c6b0, |_, _| 2u32.into_ret());
        e.register(0x0044_3d30, |_, _| Ret::default());
        let set = e.mem.alloc(0x100);
        let set_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(set_vtable + 0x10, 0x00dd_0010);
        e.mem.set_u32(set + 0x18, set_vtable);
        e.register(0x00dd_0010, |_, _| Ret::default());
        let this = e.mem.alloc(0x100);
        e.mem.set_u32(this + 0x64 + 0x2c, set);
        vec![this + 0x64, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn explosion_impact_entry() {
    Diff::new(entry!(0x004f_b7a0, bgs_explosion::impact_entry(Ptr, u32) -> u32))
        .inputs(&[Input::Of(&[0x3000]), Input::Of(&[0x13])])
        .setup(|e, case| {
            e.register(0x0058_e8f0, |_, a| (a[0] & 7).into_ret());
            e.register(0x0058_e9d0, |e, a| (e.mem.u32(a[0]) + a[1]).into_ret());
            let set = e.mem.alloc(0x10);
            e.mem.set_u32(set, 0x99);
            vec![set, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn explosion_impact_entry_of_explosion() {
    Diff::new(entry!(
        0x004f_b7d0,
        bgs_explosion::impact_entry_of_explosion(Ptr, u32) -> u32
    ))
    .goes_by_address(&[0x004f_b7a0])
    .inputs(&[Input::Flag, Input::Of(&[0x13])])
    .setup(|e, case| {
        ex_accessors(e);
        e.register(0x0058_e8f0, |_, a| (a[0] & 7).into_ret());
        e.register(0x0058_e9d0, |e, a| (e.mem.u32(a[0]) + a[1]).into_ret());
        let this = explosion(e);
        let set = e.mem.alloc(0x10);
        e.mem.set_u32(set, 0x99);
        if case.word(0) != 0 {
            e.mem.set_u32(this + 0x90, set);
        }
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn explosion_get_sound_level_value() {
    Diff::new(entry!(
        0x004f_b810,
        bgs_explosion::get_sound_level_value(Ptr) -> u32
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let values = e.mem.alloc(0x10);
        e.mem.set_u32(values, 10);
        e.mem.set_u32(values + 4, 11);
        e.mem.set_u32(values + 8, 12);
        e.register_double(0x0043_d4d0, move |_, a| {
            ret(match a[0] {
                0x011c_dde0 => values,
                0x011c_d538 => values + 4,
                0x011c_d3b4 => values + 8,
                _ => 0,
            })
        });
        let this = e.mem.alloc(0xa8);
        e.mem.set_u32(this + 0xa4, case.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn explosion_clone3d() {
    Diff::new(entry!(
        0x004f_b880,
        bgs_explosion::clone3d(Ptr, u32, u8) -> u32
    ))
    .inputs(&[Input::Of(&[0]), Input::Flag, Input::Flag])
    .setup(|e, case| {
        e.map(0x011c_3000, 0x1000);
        e.map(0x011c_a000, 0x1000);
        e.set_global(0x011c_3b3c, 0x4444u32);
        let shared = e.mem.alloc(0x100);
        e.set_global(0x011c_a284, shared);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x14, 0x00dd_0014);
        e.mem.set_u32(shared + 0x3c, vtable);
        e.register(0x00dd_0014, |_, _| 0x88u32.into_ret());
        let (d9, model) = (case.word(1), case.word(2) & 0x8000_0000);
        e.register_double(0x004f_b970, move |_, _| d9.into_ret());
        e.register_double(0x0044_7080, move |_, _| model.into_ret());
        e.register(0x0050_ee50, |_, _| 0x1234u32.into_ret());
        for addr in [0x004a_d050, 0x004a_d270, 0x00a5_d2c0] {
            e.register(addr, |_, _| Ret::default());
        }
        vec![explosion(e), 0x5000, 1]
    })
    .run()
    .assert_same();
}

// ---- bgs_encounter_zone -------------------------------------------------------------------

/// The zone's fields.
const EZ_OWNER: u32 = 0x18;
const EZ_MIN_LEVEL: u32 = 0x1d;
const EZ_FLAGS: u32 = 0x1e;
const EZ_DETACH: u32 = 0x20;
const EZ_RESET: u32 = 0x28;
const EZ_LEVEL: u32 = 0x2c;
/// The vtable the zone's constructor installs, and the slots its calls use.
const EZ_VTABLE: u32 = 0x0102_cbbc;
const EZ_SLOT_ADD_CHANGE: u32 = 0x48;
const EZ_SLOT_LOAD_BOUND: u32 = 0xe0;
const EZ_SLOT_SET_FORM_ID: u32 = 0x128;
const EZ_SLOT_NAME: u32 = 0x130;
const EZ_SLOT_SET_EDITOR_ID: u32 = 0x134;
const EZ_ADD_CHANGE: u32 = 0x00dd_0048;
const EZ_LOAD_BOUND: u32 = 0x00dd_00e0;
const EZ_SET_FORM_ID: u32 = 0x00dd_0128;
const EZ_NAME: u32 = 0x00dd_0130;
const EZ_SET_EDITOR_ID: u32 = 0x00dd_0134;

/// A zone of 0x30 bytes whose vtable answers the slots its calls use.
fn ez_zone(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0x30);
    let vtable = e.mem.alloc(0x140);
    for (slot, target) in [
        (EZ_SLOT_ADD_CHANGE, EZ_ADD_CHANGE),
        (EZ_SLOT_LOAD_BOUND, EZ_LOAD_BOUND),
        (EZ_SLOT_SET_FORM_ID, EZ_SET_FORM_ID),
        (EZ_SLOT_NAME, EZ_NAME),
        (EZ_SLOT_SET_EDITOR_ID, EZ_SET_EDITOR_ID),
    ] {
        e.mem.set_u32(vtable + slot, target);
    }
    e.mem.set_u32(this, vtable);
    for addr in [
        EZ_ADD_CHANGE,
        EZ_LOAD_BOUND,
        EZ_SET_FORM_ID,
        EZ_SET_EDITOR_ID,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(EZ_NAME, |_, _| 0x0aaeu32.into_ret());
    this
}

/// The pages the zone's globals lie on.
fn ez_map_globals(e: &mut Engine) {
    for addr in [
        0x011c_3000u32,
        0x011d_e000,
        0x011c_9000,
        0x011c_a000,
        0x011c_5000,
    ] {
        e.map(addr, 0x1000);
    }
    e.map(0x6000, 0x1000);
}

#[test]
fn encounter_zone_construct() {
    Diff::new(entry!(
        0x0052_5c40,
        bgs_encounter_zone::construct(Ptr) -> Ptr
    ))
    .goes_by_address(&[0x0048_3370, 0x004f_15a0, 0x0052_5d00, 0x0040_3d30])
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        e.register(0x0048_3370, |_, _| Ret::default());
        e.register(0x004f_15a0, |e, a| {
            e.mem.set_u8(a[0] + 4, a[1] as u8);
            Ret::default()
        });
        e.register(0x0040_3d30, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[0] + i, a[1] as u8);
            }
            ret(a[0])
        });
        let this = e.mem.alloc(0x30);
        e.mem.set_u32(this + 0x18, 0xffff_ffff);
        e.mem.set_u32(this + 0x2c, 0xffff_ffff);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn encounter_zone_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x0052_5cb0,
        bgs_encounter_zone::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .goes_by_address(&[0x0052_5ce0, 0x0048_3630, 0x0040_1030])
    .inputs(&[Input::Of(&[0]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.register(0x0048_3630, |_, _| Ret::default());
        e.register(0x0040_1030, |_, _| Ret::default());
        vec![ez_zone(e), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn encounter_zone_destructor_body() {
    Diff::new(entry!(
        0x0052_5ce0,
        bgs_encounter_zone::destructor_body(Ptr)
    ))
    .goes_by_address(&[0x0048_3630])
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        e.register(0x0048_3630, |_, _| Ret::default());
        vec![ez_zone(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn encounter_zone_initialize_data() {
    Diff::new(entry!(
        0x0052_5d00,
        bgs_encounter_zone::initialize_data(Ptr)
    ))
    .goes_by_address(&[0x0040_3d30])
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        e.register(0x0040_3d30, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[0] + i, a[1] as u8);
            }
            ret(a[0])
        });
        let this = e.mem.alloc(0x30);
        for i in 0..0x18 {
            e.mem.set_u8(this + 0x18 + i, 0xff);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

/// The file world of the zone's `Load`: chunks read in order.
fn ez_load_world(
    e: &mut Engine,
    form_type: u32,
    chunks: &[(u32, &[u8])],
    swaps: bool,
) -> (u32, u32) {
    use std::cell::Cell;
    use std::rc::Rc;
    let this = ez_zone(e);
    let file = e.mem.alloc(0x40);
    let list: Vec<(u32, Vec<u8>)> = chunks.iter().map(|(s, d)| (*s, d.to_vec())).collect();
    let list = Rc::new(list);
    let position = Rc::new(Cell::new(0usize));
    e.register_double(0x0047_2660, move |_, _| form_type.into_ret());
    let (l, p) = (list.clone(), position.clone());
    e.register_double(0x0047_26b0, move |_, _| {
        l.get(p.get()).map_or(0, |c| c.0).into_ret()
    });
    let (l, p) = (list.clone(), position.clone());
    e.register_double(0x0047_26f0, move |_, _| {
        p.set(p.get() + 1);
        u32::from(p.get() < l.len()).into_ret()
    });
    let (l, p) = (list.clone(), position.clone());
    e.register_double(0x0040_1660, move |_, _| {
        (l[p.get()].1.len() as u32).into_ret()
    });
    let (l, p) = (list, position);
    e.register_double(0x0047_2890, move |e, a| {
        let data = &l[p.get()].1;
        let n = (a[2] as usize).min(data.len());
        e.mem.write(a[1], &data[..n]);
        Ret::default()
    });
    e.register_double(0x0040_1680, move |_, _| u32::from(swaps).into_ret());
    e.register(0x0050_3210, |e, a| {
        let w = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], w.swap_bytes());
        Ret::default()
    });
    e.register(0x0048_5110, |_, _| Ret::default());
    e.register(0x0048_4ab0, |e, a| {
        let flags = e.mem.u8(a[0] + 8);
        let flags = if a[1] != 0 { flags | 8 } else { flags & !8 };
        e.mem.set_u8(a[0] + 8, flags);
        Ret::default()
    });
    (this, file)
}

#[test]
fn encounter_zone_load() {
    let chunks: &[(u32, &[u8])] = &[
        (0x4154_4144, &[1, 2, 3, 4, 5, 6, 7, 8]),
        (0x4449_4445, b"MyZone\0"),
        (0x444e_424f, &[]),
        (0x5858_5858, &[9]),
    ];
    Diff::new(entry!(
        0x0052_5d40,
        bgs_encounter_zone::load(Ptr, Ptr) -> bool
    ))
    .goes_by_address(&[0x0048_5110, 0x0048_4ab0])
    .inputs(&[Input::Of(&[0x61, 0x60]), Input::Flag])
    .setup(move |e, case| {
        let chunks = if case.word(0) == 0x61 { chunks } else { &[] };
        let (this, file) = ez_load_world(e, case.word(0), chunks, case.word(1) != 0);
        vec![this, file]
    })
    .run()
    .assert_same();
}

#[test]
fn encounter_zone_save() {
    Diff::new(entry!(0x0052_5e70, bgs_encounter_zone::save(Ptr)))
        .goes_by_address(&[
            0x0048_55a0,
            0x0048_5680,
            0x0048_5990,
            0x0084_e3a0,
            0x0040_1500,
            0x0050_3210,
        ])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            ez_map_globals(e);
            e.set_global(0x011c_54ba, if case.word(0) != 0 { 1u8 } else { 0 });
            for addr in [0x0048_55a0, 0x0048_5680, 0x0048_5990] {
                e.register(addr, |_, _| Ret::default());
            }
            e.register(0x0084_e3a0, |_, a| (a[0] + 0x100).into_ret());
            e.register(0x0040_1500, |e, _| {
                u32::from(e.mem.u8(0x011c_54ba) != 0).into_ret()
            });
            e.register(0x0050_3210, |e, a| {
                let w = e.mem.u32(a[0]);
                e.mem.set_u32(a[0], w.swap_bytes());
                Ret::default()
            });
            let this = ez_zone(e);
            if case.word(1) != 0 {
                e.mem.set_u32(this + EZ_OWNER, 0x7000);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn encounter_zone_init_item() {
    Diff::new(entry!(0x0052_5f00, bgs_encounter_zone::init_item(Ptr)))
        .goes_by_address(&[
            0x0040_13e0,
            0x0048_4e60,
            0x0048_5d50,
            0x0048_39c0,
            0x0084_e3a0,
            0x0048_4ab0,
        ])
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let initialized = case.word(0);
            e.register_double(0x0040_13e0, move |_, _| initialized.into_ret());
            e.register(0x0048_4e60, |_, _| 0x7000u32.into_ret());
            e.register(0x0048_5d50, |e, a| {
                let id = e.mem.u32(a[0]);
                e.mem.set_u32(a[0], id | 0x0100_0000);
                Ret::default()
            });
            e.register(0x0048_39c0, |_, a| {
                if a[0] & 0xff == 0xff {
                    0
                } else {
                    a[0] + 0x1000
                }
                .into_ret()
            });
            e.register(0x0084_e3a0, |e, a| e.mem.u32(a[0] + 0xc).into_ret());
            e.register(0x005b_5e40, |_, _| Ret::default());
            e.register(0x0048_4ab0, |e, a| {
                let flags = e.mem.u8(a[0] + 8);
                let flags = if a[1] != 0 { flags | 8 } else { flags & !8 };
                e.mem.set_u8(a[0] + 8, flags);
                Ret::default()
            });
            let this = ez_zone(e);
            e.mem.set_u32(this + 0xc, 0x1234);
            // No owner, an owner the lookup doesn't find (0xff), or one it does.
            let owner = match case.word(1) {
                0 => 0,
                1 => 0xff,
                _ => 0x1234,
            };
            e.mem.set_u32(this + EZ_OWNER, owner);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn encounter_zone_copy() {
    Diff::new(entry!(0x0052_5fa0, bgs_encounter_zone::copy(Ptr, u32)))
        .goes_by_address(&[0x00ec_43fb, 0x0048_51b0, 0x0040_1460])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.register(0x00ec_43fb, |_, a| {
                if a[0] == 0x1234 { 0 } else { a[0] }.into_ret()
            });
            e.register(0x0048_51b0, |_, _| Ret::default());
            e.register(0x0040_1460, |e, a| {
                for i in 0..a[2] {
                    let b = e.mem.u8(a[1] + i);
                    e.mem.set_u8(a[0] + i, b);
                }
                ret(a[0])
            });
            let this = ez_zone(e);
            let other = ez_zone(e);
            for i in 0..8 {
                e.mem.set_u8(other + EZ_OWNER + i, 0x10 + i as u8);
            }
            vec![this, if case.word(0) == 0 { 0x1234 } else { other }]
        })
        .run()
        .assert_same();
}

#[test]
fn encounter_zone_compare() {
    Diff::new(entry!(
        0x0052_6000,
        bgs_encounter_zone::compare(Ptr, u32) -> bool
    ))
    .goes_by_address(&[0x00ec_43fb, 0x0048_5270, 0x00ec_4835])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.register(0x00ec_43fb, |_, a| a[0].into_ret());
        e.register(0x0048_5270, |_, _| 0u32.into_ret());
        e.register(0x00ec_4835, |e, a| {
            let mut answer = 0;
            for i in 0..a[2] {
                if e.mem.u8(a[0] + i) != e.mem.u8(a[1] + i) {
                    answer = 1;
                    break;
                }
            }
            answer.into_ret()
        });
        let this = ez_zone(e);
        let other = ez_zone(e);
        if case.word(0) != 0 {
            e.mem.set_u8(other + EZ_OWNER, 9);
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn encounter_zone_set_times() {
    Diff::new(entry!(
        0x0052_6070,
        bgs_encounter_zone::set_detach_time(Ptr, u32)
    ))
    .inputs(&[Input::Word])
    .setup(|e, case| vec![ez_zone(e), case.word(0)])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0052_60a0,
        bgs_encounter_zone::set_attach_time(Ptr, u32)
    ))
    .goes_by_address(&[0x0052_6100, 0x0043_d4d0])
    .inputs(&[Input::Of(&[0, 450, 400, 399]), Input::Of(&[500])])
    .setup(|e, case| {
        ez_map_globals(e);
        e.mem.set_u32(0x011c_a160, 0x6000);
        e.mem.set_u32(0x6000, 100);
        e.register(0x0043_d4d0, |_, _| 0x6000u32.into_ret());
        let this = ez_zone(e);
        e.mem.set_u32(this + EZ_DETACH, case.word(0));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn encounter_zone_reset_time_setting() {
    Diff::new(entry!(
        0x0052_6100,
        bgs_encounter_zone::reset_time_setting() -> u32
    ))
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        ez_map_globals(e);
        e.mem.set_u32(0x011c_a160, 0x6000);
        e.mem.set_u32(0x6000, 77);
        e.register(0x0043_d4d0, |_, _| 0x6000u32.into_ret());
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn encounter_zone_reset_due() {
    Diff::new(entry!(
        0x0052_6120,
        bgs_encounter_zone::reset_due(Ptr, u32) -> bool
    ))
    .inputs(&[Input::Of(&[0, 10, 11])])
    .setup(|e, case| {
        e.register_double(0x0054_6af0, move |_, _| 10u32.into_ret());
        let this = ez_zone(e);
        e.mem.set_u32(this + EZ_RESET, case.word(0));
        vec![this, 0x8000]
    })
    .run()
    .assert_same();
}

#[test]
fn encounter_zone_set_zone_level() {
    Diff::new(entry!(
        0x0052_6160,
        bgs_encounter_zone::set_zone_level(Ptr, u16)
    ))
    .inputs(&[Input::Of(&[0, 7, 0xffff])])
    .setup(|e, case| vec![ez_zone(e), case.word(0)])
    .run()
    .assert_same();
}

#[test]
fn encounter_zone_zone_level() {
    Diff::new(entry!(
        0x0052_6190,
        bgs_encounter_zone::zone_level(Ptr) -> u16
    ))
    .goes_by_address(&[0x0087_f9f0, 0x0052_6250, 0x0040_3e20])
    .inputs(&[
        Input::Of(&[0, 3, 10, 20, 0xffff]),
        Input::Of(&[10]),
        Input::Flag,
        Input::Of(&[
            0x3f00_0000,
            0x3f80_0000,
            0x4000_0000,
            0x0000_0000,
            0xc000_0000,
            0x4100_0000,
        ]),
    ])
    .setup(|e, case| {
        ez_map_globals(e);
        e.mem.set_u32(0x011d_ea3c, 0x4444);
        let player_level = case.word(0);
        e.register_double(0x0087_f9f0, move |_, _| player_level.into_ret());
        e.mem.set_u32(0x6004, case.word(3));
        e.register(0x0040_3e20, |_, _| 0x6004u32.into_ret());
        let this = ez_zone(e);
        e.mem.set_u8(this + EZ_MIN_LEVEL, case.word(1) as u8);
        e.mem
            .set_u8(this + EZ_FLAGS, if case.word(2) != 0 { 2 } else { 0 });
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn encounter_zone_flag_tests() {
    Diff::new(entry!(0x0052_6250, bgs_encounter_zone::flag_bit_1(Ptr) -> bool))
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            let this = e.mem.alloc(0x30);
            e.mem.set_u8(this + EZ_FLAGS, 3);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_6320, bgs_encounter_zone::flag_bit_0(Ptr) -> bool))
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            let this = e.mem.alloc(0x30);
            e.mem.set_u8(this + EZ_FLAGS, 3);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_6250, bgs_encounter_zone::flag_bit_1(Ptr) -> bool))
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            let this = e.mem.alloc(0x30);
            e.mem.set_u8(this + EZ_FLAGS, 0x80);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn encounter_zone_set_level_once() {
    Diff::new(entry!(0x0052_6270, bgs_encounter_zone::set_level_once(Ptr)))
        .goes_by_address(&[
            0x0052_6190,
            0x0052_6160,
            0x0052_6250,
            0x0087_f9f0,
            0x0040_3e20,
        ])
        .inputs(&[Input::Of(&[0, 5]), Input::Of(&[20]), Input::Flag])
        .setup(|e, case| {
            ez_map_globals(e);
            e.mem.set_u32(0x011d_ea3c, 0x4444);
            let player_level = case.word(1);
            e.register_double(0x0087_f9f0, move |_, _| player_level.into_ret());
            e.mem.set_u32(0x6004, 0x3f00_0000);
            e.register(0x0040_3e20, |_, _| 0x6004u32.into_ret());
            let this = ez_zone(e);
            e.mem.set_u8(this + EZ_MIN_LEVEL, 10);
            e.mem
                .set_u8(this + EZ_FLAGS, if case.word(2) != 0 { 2 } else { 0 });
            e.mem.set_u16(this + EZ_LEVEL, case.word(0) as u16);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn encounter_zone_is_ready() {
    Diff::new(entry!(
        0x0052_62a0,
        bgs_encounter_zone::is_ready(Ptr) -> bool
    ))
    .goes_by_address(&[0x0052_6320, 0x0052_6100, 0x0086_7e30, 0x0043_d4d0])
    .inputs(&[
        Input::Of(&[0, 900, 899]),
        Input::Of(&[0, 5]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        ez_map_globals(e);
        e.mem.set_u32(0x011c_9520, 0);
        e.mem.set_u32(0x011c_a160, 0x6000);
        e.mem.set_u32(0x6000, 100);
        e.register(0x0043_d4d0, |_, _| 0x6000u32.into_ret());
        e.register_double(0x0086_7e30, |_, _| 1000u32.into_ret());
        let this = ez_zone(e);
        e.mem.set_u32(this + EZ_DETACH, case.word(0));
        e.mem.set_u16(this + EZ_LEVEL, case.word(1) as u16);
        e.mem.set_u8(this + EZ_FLAGS, case.word(2) as u8);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn encounter_zone_create_no_zone() {
    Diff::new(entry!(0x0052_6340, bgs_encounter_zone::create_no_zone()))
        .goes_by_address(&[
            0x0040_1000,
            0x0052_5c40,
            0x0048_3370,
            0x004f_15a0,
            0x0052_5d00,
            0x0040_3d30,
            0x0046_03b0,
        ])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            ez_map_globals(e);
            if case.word(0) != 0 {
                e.set_global(0x011c_9520, 0x9999u32);
            } else {
                e.set_global(0x011c_9520, 0u32);
                e.set_global(0x011c_3f2c, 0x7777u32);
                e.map(EZ_VTABLE & !0xfff, 0x1000);
                e.mem
                    .set_u32(EZ_VTABLE + EZ_SLOT_SET_FORM_ID, EZ_SET_FORM_ID);
                e.mem
                    .set_u32(EZ_VTABLE + EZ_SLOT_SET_EDITOR_ID, EZ_SET_EDITOR_ID);
            }
            e.register(0x0040_1000, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
            e.register(0x0048_3370, |_, _| Ret::default());
            e.register(0x004f_15a0, |_, _| Ret::default());
            e.register(0x0040_3d30, |_, _| Ret::default());
            e.register(0x0046_03b0, |_, _| Ret::default());
            e.register(EZ_SET_FORM_ID, |_, _| Ret::default());
            e.register(EZ_SET_EDITOR_ID, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();
}

// ---- bgs_camera_shot ----------------------------------------------------------------------

/// The shot's fields and the slots its calls use.
const CS_MODEL: u32 = 0x18;
const CS_DATA: u32 = 0x38;
const CS_ACTION: u32 = 0x38;
const CS_FLAGS: u32 = 0x44;
const CS_GLOBAL_TIME_MULT: u32 = 0x50;
const CS_TARGET_NODE: u32 = 0x64;
const CS_LOCATION_NODE: u32 = 0x60;
const CS_CAMERA_NODE: u32 = 0x6c;
const CS_SLOT_LOAD_BOUND: u32 = 0xe0;
const CS_SLOT_NAME: u32 = 0x130;
const CS_SLOT_SET_EDITOR_ID: u32 = 0x134;
const CS_MODEL_PATH_SLOT: u32 = 0x14;
const CS_LOAD_BOUND: u32 = 0x00cc_00e0;
const CS_NAME: u32 = 0x00cc_0130;
const CS_SET_EDITOR_ID: u32 = 0x00cc_0134;
const CS_MODEL_PATH: u32 = 0x00cc_0014;

/// A camera shot of 0x78 bytes whose vtable and model vtable answer the slots it uses.
fn camera_shot(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0x78);
    let vtable = e.mem.alloc(0x140);
    for (slot, target) in [
        (CS_SLOT_LOAD_BOUND, CS_LOAD_BOUND),
        (CS_SLOT_NAME, CS_NAME),
        (CS_SLOT_SET_EDITOR_ID, CS_SET_EDITOR_ID),
    ] {
        e.mem.set_u32(vtable + slot, target);
    }
    e.mem.set_u32(this, vtable);
    let model_vtable = e.mem.alloc(0x20);
    e.mem
        .set_u32(model_vtable + CS_MODEL_PATH_SLOT, CS_MODEL_PATH);
    e.mem.set_u32(this + CS_MODEL, model_vtable);
    for addr in [CS_LOAD_BOUND, CS_SET_EDITOR_ID] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(CS_NAME, |_, _| 0x0aaeu32.into_ret());
    e.register(CS_MODEL_PATH, |_, _| 0x8800u32.into_ret());
    this
}

#[test]
fn camera_shot_destructor() {
    Diff::new(entry!(0x0058_be90, bgs_camera_shot::destructor(Ptr)))
        .goes_by_address(&[0x0058_ce50, 0x0048_3630])
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            e.register(0x0058_ce50, |_, _| Ret::default());
            e.register(0x0048_3630, |_, _| Ret::default());
            e.register(0x0045_cec0, |_, _| Ret::default());
            e.register(0x0048_9070, |_, _| Ret::default());
            vec![camera_shot(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn camera_shot_data_defaults() {
    Diff::new(entry!(0x0058_bf50, bgs_camera_shot::data_defaults(Ptr)))
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            let this = e.mem.alloc(0x78);
            for i in 0x38..0x60 {
                e.mem.set_u8(this + i, 0xff);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

/// The record world of the shot's `Load`: chunks read in order.
fn cs_load_world(
    e: &mut Engine,
    form_type: u32,
    chunks: &[(u32, &[u8])],
    swaps: bool,
) -> (u32, u32) {
    use std::cell::Cell;
    use std::rc::Rc;
    let this = camera_shot(e);
    let file = e.mem.alloc(0x40);
    let list: Vec<(u32, Vec<u8>)> = chunks.iter().map(|(s, d)| (*s, d.to_vec())).collect();
    let list = Rc::new(list);
    let position = Rc::new(Cell::new(0usize));
    e.register_double(0x0047_2660, move |_, _| form_type.into_ret());
    let (l, p) = (list.clone(), position.clone());
    e.register_double(0x0047_26b0, move |_, _| {
        l.get(p.get()).map_or(0, |c| c.0).into_ret()
    });
    let (l, p) = (list.clone(), position.clone());
    e.register_double(0x0047_26f0, move |_, _| {
        p.set(p.get() + 1);
        u32::from(p.get() < l.len()).into_ret()
    });
    let (l, p) = (list.clone(), position.clone());
    e.register_double(0x0040_1660, move |_, _| {
        (l[p.get()].1.len() as u32).into_ret()
    });
    let (l, p) = (list.clone(), position.clone());
    e.register_double(0x0047_2890, move |e, a| {
        let data = &l[p.get()].1;
        let n = (a[2] as usize).min(data.len());
        e.mem.write(a[1], &data[..n]);
        Ret::default()
    });
    let (l, p) = (list, position);
    e.register_double(0x0047_27f0, move |e, a| {
        let data = &l[p.get()].1;
        let n = 4.min(data.len());
        e.mem.write(a[1], &data[..n]);
        Ret::default()
    });
    e.register_double(0x0040_1680, move |_, _| u32::from(swaps).into_ret());
    e.register(0x0040_1080, |e, a| {
        let w = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], w.swap_bytes());
        Ret::default()
    });
    e.register(0x0048_5110, |_, _| Ret::default());
    e.register(0x0048_92d0, |_, _| Ret::default());
    e.register(0x0048_61f0, |e, a| {
        let n = a[3].min(0x20);
        for i in 0..n {
            let b = e.mem.u8(a[1] + 0x10 + i);
            e.mem.set_u8(a[2] + i, b);
        }
        Ret::default()
    });
    e.register(0x0040_3d30, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        Ret::default()
    });
    (this, file)
}

#[test]
fn camera_shot_load() {
    let chunks: &[(u32, &[u8])] = &[
        (0x4c44_4f4d, b"m\0"),
        (0x5444_4f4d, &[0; 4]),
        (0x4449_4445, b"Shot\0"),
        (0x444e_424f, &[]),
        (0x4d41_4e4d, &[1, 0, 0, 0]),
        // The older 0x20-byte data.
        (0x4154_4144, &[0x11; 0x20]),
        // The 0x28-byte data read in place.
        (0x4154_4144, &[0x22; 0x28]),
        (0x5858_5858, &[0]),
    ];
    Diff::new(entry!(0x0058_c090, bgs_camera_shot::load(Ptr, Ptr) -> bool))
        .goes_by_address(&[0x0048_5110, 0x0058_c2e0, 0x0058_c3c0, 0x0040_3d30])
        .inputs(&[Input::Of(&[0x5b, 0x5a]), Input::Flag])
        .setup(move |e, case| {
            let chunks = if case.word(0) == 0x5b { chunks } else { &[] };
            let (this, file) = cs_load_world(e, case.word(0), chunks, case.word(1) != 0);
            vec![this, file]
        })
        .run()
        .assert_same();
}

#[test]
fn camera_shot_init_item() {
    Diff::new(entry!(0x0058_c550, bgs_camera_shot::init_item(Ptr)))
        .goes_by_address(&[0x0048_4ab0])
        .inputs(&[Input::F32, Input::Flag])
        .setup(|e, case| {
            e.map(0x0103_2000, 0x1000);
            e.map(0x0101_e000, 0x2000);
            e.set_global(0x0103_2980, 0.5f64);
            e.set_global(0x0101_e2bc, 1.0f32);
            let this = e.mem.alloc(0x78);
            let vtable = e.mem.alloc(0x140);
            e.mem.set_u32(vtable + CS_SLOT_NAME, CS_NAME);
            e.mem.set_u32(this, vtable);
            e.mem.set_f32(this + CS_GLOBAL_TIME_MULT, case.f32(0));
            e.mem.set_u8(this + 8, 0);
            let skip = case.word(1);
            e.register_double(0x0040_13e0, move |_, _| skip.into_ret());
            e.register(0x0048_7490, |_, _| Ret::default());
            e.register(0x005b_5e40, |_, _| Ret::default());
            e.register(0x0048_4ab0, |_, _| Ret::default());
            e.register(CS_NAME, |_, _| 0x0aaeu32.into_ret());
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn camera_shot_free_camera() {
    Diff::new(entry!(0x0058_ce50, bgs_camera_shot::free_camera(Ptr)))
        .goes_by_address(&[0x0055_9450])
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x011c_3000, 0x1000);
            e.map(0x011c_a000, 0x1000);
            e.map(0x011f_2000, 0x1000);
            e.set_global(0x011c_3b3c, 0x4444u32);
            e.set_global(0x011c_a729, case.word(1) as u8);
            let list_count = case.word(2);
            e.register_double(0x005a_e380, move |_, _| list_count.into_ret());
            e.register(0x0066_b0d0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            e.register(0x0055_9450, |e, a| e.mem.u32(a[0]).into_ret());
            e.register(0x0045_a5e0, |_, _| Ret::default());
            for addr in [0x0045_3a70, 0x00ad_7550, 0x00ad_8830, 0x0048_3710] {
                e.register(addr, |_, _| Ret::default());
            }
            let this = camera_shot(e);
            if case.word(0) != 0 {
                e.mem.set_u32(this + CS_CAMERA_NODE, 0x5000);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn camera_shot_is_initialized() {
    Diff::new(entry!(
        0x0058_d630,
        bgs_camera_shot::is_initialized(Ptr) -> bool
    ))
    .goes_by_address(&[0x0055_9450])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        let path_length = case.word(1);
        e.register_double(0x0048_cee0, move |_, _| path_length.into_ret());
        e.register(0x0055_9450, |e, a| e.mem.u32(a[0]).into_ret());
        let this = camera_shot(e);
        e.mem.set_u32(this + CS_ACTION, case.word(0));
        if case.word(2) != 0 {
            e.mem.set_u32(this + CS_CAMERA_NODE, 0x5000);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn camera_shot_copy_and_compare() {
    Diff::new(entry!(0x0058_bfc0, bgs_camera_shot::copy(Ptr, u32)))
        .goes_by_address(&[0x0048_51b0, 0x0040_1460])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.register(0x00ec_43fb, |_, a| {
                if a[0] == 0x1234 { 0 } else { a[0] }.into_ret()
            });
            e.register(0x0048_51b0, |_, _| Ret::default());
            e.register(0x0040_1460, |e, a| {
                for i in 0..a[2] {
                    let b = e.mem.u8(a[1] + i);
                    e.mem.set_u8(a[0] + i, b);
                }
                ret(a[0])
            });
            let this = camera_shot(e);
            let other = camera_shot(e);
            for i in 0..0x28 {
                e.mem.set_u8(other + CS_DATA + i, i as u8);
            }
            vec![this, if case.word(0) == 0 { 0x1234 } else { other }]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0058_c020,
        bgs_camera_shot::compare(Ptr, u32) -> bool
    ))
    .goes_by_address(&[0x0048_5270, 0x00ec_4835])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.register(0x00ec_43fb, |_, a| {
            if a[0] == 0x1234 { 0 } else { a[0] }.into_ret()
        });
        e.register(0x0048_5270, |_, _| 0u32.into_ret());
        e.register(0x00ec_4835, |e, a| {
            let mut answer = 0;
            for i in 0..a[2] {
                if e.mem.u8(a[0] + i) != e.mem.u8(a[1] + i) {
                    answer = 1;
                    break;
                }
            }
            answer.into_ret()
        });
        let this = camera_shot(e);
        let other = camera_shot(e);
        if case.word(0) != 0 {
            e.mem.set_u8(other + CS_DATA + 3, 9);
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn camera_shot_byte_swaps() {
    Diff::new(entry!(0x0058_c2e0, bgs_camera_shot::swap_old_data(Ptr)))
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            e.register(0x0040_1080, |e, a| {
                let w = e.mem.u32(a[0]);
                e.mem.set_u32(a[0], w.swap_bytes());
                Ret::default()
            });
            let data = e.mem.alloc(0x20);
            for i in 0..8 {
                e.mem.set_u32(data + 4 * i, 0x0101_0101 * (i + 1));
            }
            vec![data]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_c3c0, bgs_camera_shot::swap_data(Ptr)))
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            e.register(0x0040_1080, |e, a| {
                let w = e.mem.u32(a[0]);
                e.mem.set_u32(a[0], w.swap_bytes());
                Ret::default()
            });
            let data = e.mem.alloc(0x28);
            for i in 0..10 {
                e.mem.set_u32(data + 4 * i, 0x0303_0303 * (i + 1));
            }
            vec![data]
        })
        .run()
        .assert_same();
}

#[test]
fn camera_shot_save() {
    Diff::new(entry!(0x0058_c4d0, bgs_camera_shot::save(Ptr)))
        .goes_by_address(&[0x0058_c3c0, 0x0048_55a0, 0x0048_5680])
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            e.map(0x011c_5000, 0x1000);
            e.set_global(0x011c_54ba, 1u8);
            e.register(0x0040_1080, |e, a| {
                let w = e.mem.u32(a[0]);
                e.mem.set_u32(a[0], w.swap_bytes());
                Ret::default()
            });
            for addr in [
                0x0048_55a0,
                0x0048_91d0,
                0x0048_5e20,
                0x0048_7450,
                0x0048_5680,
            ] {
                e.register(addr, |_, _| Ret::default());
            }
            e.register(0x0040_1500, |e, _| {
                u32::from(e.mem.u8(0x011c_54ba)).into_ret()
            });
            let this = camera_shot(e);
            for i in 0..0x28 {
                e.mem.set_u8(this + CS_DATA + i, (i as u8).wrapping_mul(7));
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn camera_shot_flag_helpers() {
    Diff::new(entry!(0x0058_cac0, bgs_camera_shot::flag_20(Ptr) -> bool))
        .inputs(&[Input::Of(&[0, 0x20, 0x40])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x78);
            e.mem.set_u32(this + CS_FLAGS, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_d4f0, bgs_camera_shot::flag_4_clear(Ptr) -> bool))
        .inputs(&[Input::Of(&[0, 4, 8])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x78);
            e.mem.set_u32(this + CS_FLAGS, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_cae0, bgs_camera_shot::flag_test_20(Ptr) -> u32))
        .inputs(&[Input::Of(&[0x5000])])
        .setup(|e, case| {
            e.register_double(0x0047_b4d0, move |_, a| (a[1] & 0x20).into_ret());
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn camera_shot_point() {
    Diff::new(entry!(0x0058_d510, bgs_camera_shot::shot_point(Ptr, Ptr) -> Ptr))
        .goes_by_address(&[0x0055_9450])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            for addr in [0x011f_4000u32, 0x011c_a000, 0x011f_2000, 0x0101_2000] {
                e.map(addr, 0x1000);
            }
            for i in 0..3 {
                e.mem.set_u32(0x011f_426c + 4 * i, 0x1111_0000 + i);
            }
            let distance: f64 = match case.word(0) {
                0 => 0.0,
                1 => 1.5,
                2 => -1.0,
                _ => f64::NAN,
            };
            e.register_double(0x0063_9b20, move |_, _| Ret {
                st0: distance,
                ..Ret::default()
            });
            e.register(0x009c_9fe0, |e, a| {
                for i in 0..3 {
                    e.mem.set_u32(a[1] + 4 * i, 0x2222_0000 + i);
                }
                ret(a[1])
            });
            let target_at = e.mem.alloc(0x10);
            for i in 0..3 {
                e.mem.set_u32(target_at + 4 * i, 0x3333_0000 + i);
            }
            e.register_double(0x0045_bb80, move |_, _| ret(target_at));
            e.register(0x006a_9540, |_, _| ret(0x4444));
            e.register(0x00a5_92c0, |e, a| {
                for i in 0..3 {
                    e.mem.set_u32(a[1] + 4 * i, 0x5555_0000 + i);
                }
                Ret::default()
            });
            e.register(0x0055_9450, |e, a| e.mem.u32(a[0]).into_ret());
            let this = camera_shot(e);
            if case.word(1) != 0 {
                e.mem.set_u32(this + CS_TARGET_NODE, 0x7000);
            }
            if case.word(2) != 0 {
                e.mem.set_u8(this + 0x74, 1);
            }
            if case.word(3) != 0 {
                e.mem.set_u32(this + CS_CAMERA_NODE, 0x7004);
            }
            let out = e.mem.alloc(0x10);
            vec![this, out]
        })
        .run()
        .assert_same();
}

#[test]
fn camera_shot_init_camera() {
    Diff::new(entry!(
        0x0058_c5d0,
        bgs_camera_shot::init_camera(Ptr, u32, u32)
    ))
    .goes_by_address(&[0x0058_cac0, 0x0058_cae0, 0x0055_9450, 0x0047_b4d0])
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        for addr in [
            0x011c_a000u32,
            0x011c_3000,
            0x011e_0000,
            0x011f_2000,
            0x011f_4000,
            0x0103_2000,
            0x0101_2000,
            0x011d_e000,
        ] {
            e.map(addr, 0x1000);
        }
        e.set_global(0x0103_2980, 0.74f64);
        e.set_global(0x0103_2a00, 0.74f64);
        e.set_global(0x0101_2070, 1.0f64);
        e.set_global(0x0101_2060, 0.0f64);
        e.set_global(0x011f_21d4, 0.25f32.to_bits());
        e.set_global(0x011d_ea3c, 0x4321u32);
        e.set_global(0x011c_3b3c, 0x1234u32);
        let model_name = case.word(0);
        e.register_double(0x0048_cee0, move |_, _| model_name.into_ret());
        e.register(0x0044_7080, |_, _| 0x8800u32.into_ret());
        e.register(0x0066_b0d0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        e.register_double(0x0055_9450, |e, a| e.mem.u32(a[0]).into_ret());
        e.register(0x0045_bc00, |_, a| (a[0] + 0x10).into_ret());
        let has_camera = case.word(1);
        // The interpolator the controller answers, for the cases that ask for one.
        let interpolator = e.mem.alloc(0x10);
        e.register_double(0x0065_3270, move |_, a| {
            let answer = (has_camera != 0 && a[0] == 0x011f_4a18)
                || (a[0] == 0x011f_3e48 && a[1] == interpolator);
            u32::from(answer).into_ret()
        });
        let frustum = e.mem.alloc(0x1c);
        for (i, v) in [0.0f32, 1.0, 0.5, 0.0, 0.0, 0.0, 0.0].iter().enumerate() {
            e.mem.set_f32(frustum + 4 * i as u32, *v);
        }
        e.register_double(0x0045_bbe0, move |_, _| frustum.into_ret());
        e.register(0x0043_c490, |_, _| 0x0aaau32.into_ret());
        e.register(0x0043_90c0, |_, _| 0u32.into_ret());
        // A controller once: the interpolator above, through its vtable, when the case asks.
        let controller = e.mem.alloc(0x20);
        let controller_vtable = e.mem.alloc(0x100);
        e.mem.set_u32(controller, controller_vtable);
        e.mem.set_u32(controller_vtable + 0xc4, 0x00a5_9300);
        let answer_controller = case.word(2) != 0;
        e.register_double(0x00a5_9300, move |_, _| interpolator.into_ret());
        e.register_double(0x00a5_c570, move |_, _| {
            if answer_controller {
                controller.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        let setting = e.mem.alloc(4);
        e.mem.set_u32(setting, 0.75f32.to_bits());
        e.register_double(0x0040_3e20, move |_, _| setting.into_ret());
        let action = e.mem.alloc(0x18);
        e.mem.set_u32(action + 0x14, 0x77);
        let action_list = if case.word(2) != 0 { action } else { 0 };
        e.register_double(0x009c_71c0, move |_, _| action_list.into_ret());
        for addr in [
            0x005b_5e40,
            0x0045_a5e0,
            0x0043_d410,
            0x00a5_9c60,
            0x004b_70f0,
            0x0045_3a70,
            0x00ad_7550,
            0x00ad_8830,
            0x0048_3710,
            0x0095_edf0,
        ] {
            e.register(addr, |_, _| Ret::default());
        }
        e.register(0x0058_cba0, |_, a| u32::from(a[1] == 8).into_ret());
        e.register(0x0047_b4d0, |_, a| (a[1] & 0x20).into_ret());
        let this = camera_shot(e);
        if case.word(3) != 0 {
            e.mem.set_u32(this + CS_CAMERA_NODE, 0x7000);
            e.mem.set_u8(this + 0x74, 0xff);
        }
        e.mem.set_u32(this + CS_ACTION, case.word(4) + 2);
        e.mem.set_u32(this + 0x58, 2.0f32.to_bits());
        e.mem.set_u32(this + CS_FLAGS, 0x20);
        let target = 0x5150;
        let mode = case.word(3);
        vec![this, target, mode]
    })
    .run()
    .assert_same();
}

#[test]
fn camera_shot_update() {
    Diff::new(entry!(0x0058_cf60, bgs_camera_shot::update(Ptr, u32)))
        .goes_by_address(&[0x0058_d510, 0x0058_d4f0, 0x0055_9450])
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::F32,
        ])
        .setup(|e, case| {
            for addr in [
                0x011f_4000u32,
                0x011c_a000,
                0x011e_0000,
                0x011f_2000,
                0x0101_2000,
                0x011d_e000,
            ] {
                e.map(addr, 0x1000);
            }
            e.set_global(0x011d_ea3c, 0x4321u32);
            e.set_global(0x0101_2070, 1.0f64);
            e.set_global(0x0101_2060, 0.0f64);
            let this = camera_shot(e);
            if case.word(0) != 0 {
                e.mem.set_u32(this + CS_CAMERA_NODE, 0x7000);
            }
            e.mem.set_u32(this + CS_LOCATION_NODE, 0x7008);
            e.mem.set_u32(this + 0x34, 0);
            e.mem.set_u32(this + 0x3c, 0);
            e.mem.set_u32(this + CS_ACTION, 1);
            e.mem.set_u32(this + 0x68, 0);
            e.mem.set_u32(this + 0x74, 0);
            e.mem.set_u8(this + 0x75, case.word(1) as u8);
            let flags = if case.word(2) != 0 { 2 } else { 0 };
            e.mem.set_u32(this + CS_FLAGS, flags);
            // The blend runs: active, with a start and a length, so its fraction is computed.
            e.set_global(0x011c_a728, 1u8);
            e.set_global(0x011c_a72c, 0x3f80_0000u32);
            e.set_global(0x011c_a734, 0x4000_0000u32);
            // The aspect the frustum is scaled by.
            e.map(0x0102_1000, 0x1000);
            e.set_global(0x0102_1790, 4.0f64 / 3.0);
            e.register(0x0055_9450, |e, a| e.mem.u32(a[0]).into_ret());
            e.register(0x0043_9ef0, |_, _| 0x0102_1100u32.into_ret());
            e.register(0x0045_7990, |_, _| Ret {
                st0: 1.0,
                ..Ret::default()
            });
            let setting = e.mem.alloc(4);
            e.mem.set_u32(setting, 0.5f32.to_bits());
            e.register_double(0x0040_3e20, move |_, _| setting.into_ret());
            let translated = e.mem.alloc(0xc);
            e.register_double(0x0043_c490, move |_, _| translated.into_ret());
            let player_vtable = e.mem.alloc(0x240);
            e.mem.set_u32(player_vtable + 0x22c, 0x00dd_022c);
            let player = e.mem.alloc(4);
            e.mem.set_u32(player, player_vtable);
            e.mem.set_u32(0x011d_ea3c, player);
            e.register(0x00dd_022c, |_, _| 0u32.into_ret());
            e.register(0x0095_0110, |_, _| Ret::default());
            e.register(0x00a5_9c60, |_, _| Ret::default());
            e.register(0x0043_d410, |_, _| Ret::default());
            e.register(0x0058_ccd0, |_, _| 0u32.into_ret());
            e.register(0x0043_90c0, |_, _| 0u32.into_ret());
            e.register(0x0045_bb80, |_, _| 0x0102_1110u32.into_ret());
            e.register(0x006a_9540, |_, _| 0x6400u32.into_ret());
            e.register(0x00a5_92c0, |_, _| Ret::default());
            e.register(0x00a5_82f0, |_, _| Ret::default());
            e.register(0x0045_bc00, |_, a| (a[0] + 0x10).into_ret());
            e.register(0x0063_c8a0, |_, _| Ret::default());
            e.register(0x0094_a0c0, |_, _| Ret::default());
            e.register(0x0045_c670, |_, _| 0x6500u32.into_ret());
            e.register(0x0066_29f0, |_, _| 0x6600u32.into_ret());
            e.register(0x0043_c4b0, |_, _| 0x6700u32.into_ret());
            e.register(0x004d_ee10, |_, _| 1920u32.into_ret());
            e.register(0x004d_ee70, |_, _| 1080u32.into_ret());
            e.register(0x00a6_faf0, |_, _| Ret::default());
            let frustum = e.mem.alloc(0x1c);
            for i in 0..7 {
                e.mem.set_u32(frustum + 4 * i, 0x3f80_0000 + i);
            }
            e.register_double(0x0045_bbe0, move |_, _| frustum.into_ret());
            e.register(0x0043_9e90, |_, _| 0x0102_1120u32.into_ret());
            e.register(0x0045_bb20, |_, _| 0x0102_1130u32.into_ret());
            e.register(0x0058_d510, |e, a| {
                e.mem.set_u32(a[1], 0x1111_0000);
                e.mem.set_u32(a[1] + 4, 0x1111_0004);
                e.mem.set_u32(a[1] + 8, 0x1111_0008);
                a[1].into_ret()
            });
            e.register(0x0058_d4f0, |_, _| 0u32.into_ret());
            e.register(0x0058_cac0, |_, _| 0u32.into_ret());
            e.register(0x0045_3a70, |_, _| Ret::default());
            e.register(0x00ad_7550, |_, _| Ret::default());
            e.register(0x00ad_8830, |_, _| Ret::default());
            e.register(0x0048_3710, |_, _| Ret::default());
            let time = case.f32(3).to_bits();
            vec![this, time]
        })
        .run()
        .assert_same();
}
