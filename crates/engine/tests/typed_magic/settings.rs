//! The effect settings (`magic::effect_setting`) and their collection
//! (`magic::effect_setting_collection`) against their translations.
//!
//! What stands in, each logging its words where the log matters: the `TESForm` record writer and
//! reader and the form lookups (the forms family's, so their `typed_call!`s go by address to these),
//! the plugin file's chunk reader over a script of chunks, `__RTDynamicCast` (by the form type byte
//! at +4) where the crt family is left out, the formatted warning, the list helpers, the component
//! savers and loaders, the full name's copy and the string helpers, the allocator and the
//! constructor, and the virtual slots. The getters and setters of the effect's fields, the byte
//! swaps, `__sptype` and the rest run translated. Where the crt family is named, the cast is its
//! own, over RTTI records that make each form type a class with a vtable of its own.

use super::{link, ret};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::magic::{
    self, effect_setting as setting, effect_setting_collection as collection,
};
use engine_typed::{animation, crt, dispatch, multibound, pathing};

use crate::rtti_records::Rtti;

/// The scene family's functions these tests reach through `typed_call!`: their own tests run them,
/// so here they go by address.
const NATIVES_BY_ADDRESS: &[u32] = &[0x0046_ffb0, 0x0047_0470];

/// The stand-ins' log: a count, then `(tag, word)` pairs.
const LOG: u32 = 0x0300_0000;
/// Strings, tables and the stand-ins' state.
const PAGE: u32 = 0x0500_0000;
/// The forms' RTTI records, then their vtables: one for each of [`CAST_TYPES`] after one for every
/// other type, slot `k` holding `SLOTS + k` in each.
const RECORDS: u32 = 0x0510_0000;
const VTABLES: u32 = 0x0510_0800;
const VTABLE_STRIDE: u32 = 0x200;
const SLOTS: u32 = 0x0900_0000;
/// The thread data block `__getptd_noexit` and `_getptd` hand back.
const PTD: u32 = 0x0520_0000;
/// The FLS getter `TlsGetValue` answers.
const FLS_GETTER: u32 = 0x0e7f_0000;

/// The form-id table [`form_by_id`] reads: `(id, form)` pairs, ended by a zero id.
const FORM_TABLE: u32 = PAGE + 0x800;
/// The list stand-ins' item count; the form-id table ends below it.
const LIST_COUNT: u32 = PAGE + 0xf00;
/// What `00485270` answers.
const COMPONENTS_DIFFER: u32 = PAGE + 0xf04;
/// Whether the allocator fails.
const ALLOCATION_FAILS: u32 = PAGE + 0xf08;
/// The text the full name's copy holds.
const FULL_NAME_TEXT: u32 = PAGE + 0xf0c;
/// Strings.
const TEXT_FIRE: u32 = PAGE + 0x100;
const TEXT_FIRE_LOWER: u32 = PAGE + 0x110;
const TEXT_FROST: u32 = PAGE + 0x120;
const TEXT_WATER: u32 = PAGE + 0x130;

/// The exe's globals the code reads: the big-endian byte, the effect setting list and the usage
/// monitor effect, the archetype table, the double 1.0 and SSE2's switch.
const BIG_ENDIAN: u32 = 0x011c_54ba;
const EFFECT_SETTINGS: u32 = 0x011c_3400;
const USAGE_MONITOR_EFFECT: u32 = 0x011c_33f4;
const ARCHETYPES: u32 = 0x0118_3320;
const SSE2_AVAILABLE: u32 = 0x0127_0a6c;
const MATHERR_SKIP: u32 = 0x011c_2b60;

/// Form types the casts check (the byte at +4).
const TYPE_EFFECT: u8 = 0x10;
const TYPE_LIGHT: u8 = 0x1e;
const TYPE_SOUND: u8 = 0x0d;
const TYPE_SHADER: u8 = 0x55;
const TYPE_OTHER: u8 = 0x77;
/// The type descriptor every cast comes from (`TESForm`), and the form types the casts go to with
/// the type descriptor of each.
const TYPE_FORM: u32 = 0x0118_3028;
const CAST_TYPES: [(u8, u32); 4] = [
    (TYPE_EFFECT, 0x0118_37c4),
    (TYPE_LIGHT, 0x0118_3938),
    (TYPE_SOUND, 0x0118_32fc),
    (TYPE_SHADER, 0x0118_3918),
];

/// The forms family's functions these reach, by address to the stand-ins.
const FORMS_BY_ADDRESS: &[u32] = &[
    0x0048_55a0,
    0x0048_5680,
    0x0048_5990,
    0x0048_5910,
    0x0048_5110,
    0x0048_5d50,
    0x0048_4e60,
    0x0048_39c0,
    0x0048_5270,
    0x0048_4ab0,
];

/// The counts the counters start from: zero, small, the ends of the range, and one past 2^24 (the
/// absolute value's float rounds it).
const COUNTS: &[u32] = &[
    0,
    1,
    5,
    0xffff_ffff,
    0xffff_fffb,
    0x7fff_ffff,
    0x8000_0000,
    0x0100_0001,
    0xfeff_ffff,
];

fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG);
    e.mem.set_u32(LOG + 4 + 8 * n, tag);
    e.mem.set_u32(LOG + 8 + 8 * n, word);
    e.mem.set_u32(LOG, n + 1);
}

/// A stand-in that logs its words under `tag` and answers 0.
fn logged(e: &mut Engine, tag: u32, a: &[u32]) -> Ret {
    for w in a {
        log(e, tag, *w);
    }
    ret(0)
}

/// The type a target type descriptor of `__RTDynamicCast` names.
fn cast_type(target: u32) -> u8 {
    CAST_TYPES
        .iter()
        .find(|&&(_, descriptor)| descriptor == target)
        .map_or(0, |&(kind, _)| kind)
}

/// The vtable of a form of `kind`.
fn vtable(kind: u8) -> u32 {
    let class = CAST_TYPES
        .iter()
        .position(|&(k, _)| k == kind)
        .map_or(0, |i| i as u32 + 1);
    VTABLES + VTABLE_STRIDE * class
}

/// Gives the form at `at` the type `kind` (+4) and that type's vtable.
fn set_kind(e: &mut Engine, at: u32, kind: u8) {
    e.mem.set_u32(at, vtable(kind));
    e.mem.set_u8(at + 4, kind);
}

/// `__RTDynamicCast` for the comparisons that leave the crt family out: the form when its type is
/// the one the target names, else null.
fn cast(e: &mut Engine) {
    e.register(0x00ec_43fb, |e, a| {
        logged(e, 0x43fb, a);
        let object = a[0];
        if object != 0 && e.mem.u8(object + 4) == cast_type(a[3]) {
            ret(object)
        } else {
            ret(0)
        }
    });
}

/// The most nodes [`list_items`] walks: a list left circular fails the test instead of hanging it.
const WALK_LIMIT: usize = 0x1000;

/// `BSSimpleList::AddHead` (`005ae3d0`, `thiscall(list, &item)`, here given the item): nothing for a
/// null item; into the embedded node when it is empty; else the embedded node's item moves to a new
/// node (`00470440`'s copy, its next cleared) linked after the embedded node, ahead of the rest, and
/// the item takes the embedded node.
fn add_head(e: &mut Engine, list: u32, item: u32) {
    if item == 0 {
        return;
    }
    if e.mem.u32(list) != 0 {
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, e.mem.u32(list));
        e.mem.set_u32(node + 4, e.mem.u32(list + 4));
        e.mem.set_u32(list + 4, node);
    }
    e.mem.set_u32(list, item);
}

/// The items of the list at `head`, in order, its empty embedded node giving none.
fn list_items(e: &Engine, head: u32) -> Vec<u32> {
    let mut items = Vec::new();
    let mut node = head;
    for _ in 0..WALK_LIMIT {
        if node == 0 {
            return items;
        }
        let item = e.mem.u32(node);
        if item != 0 {
            items.push(item);
        }
        node = e.mem.u32(node + 4);
    }
    panic!("the list at {head:08x} has no end in {WALK_LIMIT:#x} nodes");
}

/// The form table's form for `id`, or 0.
fn form_by_id(e: &mut Engine, id: u32) -> u32 {
    for at in (FORM_TABLE..LIST_COUNT).step_by(8) {
        let key = e.mem.u32(at);
        if key == 0 {
            return 0;
        }
        if key == id {
            return e.mem.u32(at + 4);
        }
    }
    panic!("the form-id table at {FORM_TABLE:08x} has no zero id before {LIST_COUNT:08x}");
}

/// Adds `(id, form)` to the form table.
fn add_form(e: &mut Engine, id: u32, form: u32) {
    let at = (FORM_TABLE..LIST_COUNT - 8)
        .step_by(8)
        .find(|at| e.mem.u32(*at) == 0)
        .expect("the form-id table is full");
    e.mem.set_u32(at, id);
    e.mem.set_u32(at + 4, form);
}

/// A string's byte compare (`fold`: A-Z as a-z), the sign of the first difference.
fn compare_strings(e: &mut Engine, a: u32, b: u32, fold: bool) -> i32 {
    let (x, y) = (e.mem.cstr(a), e.mem.cstr(b));
    let f = |c: &u8| if fold { c.to_ascii_lowercase() } else { *c };
    let x: Vec<u8> = x.iter().map(f).collect();
    let y: Vec<u8> = y.iter().map(f).collect();
    match x.cmp(&y) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    }
}

/// The world every test starts from: the pages, the globals, the vtable and the stand-ins.
fn world(e: &mut Engine) {
    e.map(LOG, 0x2000);
    e.map(PAGE, 0x1000);
    e.map(PTD, 0x1000);
    for page in [
        0x0101_2000,
        0x0118_3000,
        0x011c_1000,
        0x011c_2000,
        0x011c_3000,
        0x011c_5000,
        0x0126_f000,
        0x0127_0000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
    e.mem.set_u64(0x0101_2060, 0);
    e.mem.set_u32(SSE2_AVAILABLE, 1);
    for (at, text) in [
        (TEXT_FIRE, &b"Fire"[..]),
        (TEXT_FIRE_LOWER, b"fire"),
        (TEXT_FROST, b"Frost"),
        (TEXT_WATER, b"Water"),
    ] {
        e.mem.set_cstr(at, text);
    }
    // The archetypes: each entry's name and flags (+8); entry 1 has the associated item's bit.
    for k in 0..8u32 {
        e.mem.set_u32(ARCHETYPES + 16 * k, PAGE + 0x400 + 0x10 * k);
        e.mem
            .set_u32(ARCHETYPES + 16 * k + 8, if k == 1 { 0x04 } else { 0 });
    }
    // The vtables, each with the records of its class: every other type finds nothing, each of
    // `CAST_TYPES` finds its own type.
    e.map(RECORDS, 0x2000);
    let slots: Vec<u32> = (0..0x50).map(|k| SLOTS + 4 * k).collect();
    let mut types = vec![TYPE_FORM];
    types.extend(CAST_TYPES.map(|(_, descriptor)| descriptor));
    Rtti::name_types(e, &types);
    let mut rtti = Rtti::new(e, RECORDS, 0x700);
    let finds_nothing = rtti.class(e, &[], &[TYPE_FORM]);
    e.put_vtable(vtable(TYPE_OTHER), &slots);
    Rtti::give(e, vtable(TYPE_OTHER), finds_nothing);
    for (kind, descriptor) in CAST_TYPES {
        let class = rtti.class(e, &[(descriptor, 0)], &[TYPE_FORM]);
        e.put_vtable(vtable(kind), &slots);
        Rtti::give(e, vtable(kind), class);
    }
    e.register(SLOTS + 0x10, |e, a| logged(e, 0x10, a));
    e.register(SLOTS + 0x88, |e, a| logged(e, 0x88, a));
    e.register(SLOTS + 0xe0, |e, a| logged(e, 0xe0, a));
    e.register(SLOTS + 0x128, |e, a| {
        logged(e, 0x128, a);
        e.mem.set_u32(a[0] + 0xc, a[1]);
        ret(0)
    });
    e.register(SLOTS + 0x130, |_, a| ret(a[0] ^ 0x00ab_0000));
    e.register(SLOTS + 0x134, |e, a| {
        log(e, 0x134, a[0]);
        let first = e.mem.u32(a[1]);
        log(e, 0x134, first);
        ret(0)
    });
    // The forms family's record writer and reader, and the lookups.
    for addr in [
        0x0048_55a0u32,
        0x0048_5680,
        0x0048_5910,
        0x0048_5110,
        0x0048_4ab0,
    ] {
        e.register(addr, |e, a| logged(e, 0x48, a));
    }
    e.register(0x0048_5990, |e, a| {
        logged(e, 0x5990, a);
        for k in 0..a[2] / 4 {
            let w = e.mem.u32(a[1] + 4 * k);
            log(e, 0x5991, w);
        }
        ret(0)
    });
    e.register(0x0048_5d50, |e, a| {
        logged(e, 0x5d50, a);
        let id = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], id | 0x0100_0000);
        ret(0)
    });
    e.register(0x0048_4e60, |e, a| {
        logged(e, 0x4e60, a);
        ret(0x0abc_0000)
    });
    e.register(0x0048_39c0, |e, a| {
        log(e, 0x39c0, a[0]);
        let form = form_by_id(e, a[0]);
        ret(form)
    });
    e.register(0x0048_5270, |e, a| {
        logged(e, 0x5270, a);
        ret(e.mem.u32(COMPONENTS_DIFFER))
    });
    // The warning, the list helpers, the component savers and loaders.
    e.register(0x005b_5e40, |e, a| logged(e, 0x5e40, a));
    e.register(0x0047_0470, |e, a| {
        logged(e, 0x0470, a);
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        e.mem.set_u32(LIST_COUNT, 0);
        ret(0)
    });
    e.register(0x005a_e3d0, |e, a| {
        log(e, 0xe3d0, a[0]);
        let item = e.mem.u32(a[1]);
        log(e, 0xe3d1, item);
        add_head(e, a[0], item);
        let n = e.mem.u32(LIST_COUNT);
        e.mem.set_u32(LIST_COUNT, n + 1);
        ret(0)
    });
    e.register(0x005a_e380, |e, a| {
        log(e, 0xe380, a[0]);
        ret(e.mem.u32(LIST_COUNT) | 0x0003_0000)
    });
    for addr in [
        0x0048_7010u32,
        0x0048_2cb0,
        0x0048_e370,
        0x0048_91d0,
        0x0048_7050,
        0x0048_2d50,
        0x0048_e3d0,
        0x0048_92d0,
    ] {
        e.register(addr, |e, a| logged(e, 0x0480, a));
    }
    // The full name's copy (the text from `FULL_NAME_TEXT`), the string's destructor and setter,
    // and the two compares.
    e.register(0x0040_46b0, |e, a| {
        logged(e, 0x46b0, a);
        let text = e.mem.u32(FULL_NAME_TEXT);
        e.mem.set_u32(a[1], text);
        e.mem.set_u32(a[1] + 4, 0x0005_0005);
        ret(a[1])
    });
    e.register(0x0040_37d0, |e, a| logged(e, 0x37d0, a));
    e.register(0x0048_9100, |e, a| logged(e, 0x9100, a));
    e.register(0x0040_4dc0, |e, a| {
        logged(e, 0x4dc0, a);
        let r = compare_strings(e, a[0], a[1], true);
        ret(r as u32)
    });
    e.register(0x0040_8b20, |e, a| {
        logged(e, 0x8b20, a);
        let r = compare_strings(e, a[0], a[1], false);
        ret(r as u32)
    });
    // The memory manager's allocation behind `operator new` (or its failure), the constructor and
    // the list's add and destructor.
    e.register(0x00aa_3e40, |e, a| {
        log(e, 0x1000, a[1]);
        if e.mem.u32(ALLOCATION_FAILS) != 0 {
            ret(0)
        } else {
            ret(e.mem.alloc(a[1]))
        }
    });
    e.register(0x0040_7020, |e, a| {
        log(e, 0x7020, a[0]);
        set_kind(e, a[0], TYPE_EFFECT);
        ret(a[0])
    });
    e.register(0x0040_9060, |e, a| logged(e, 0x9060, a));
    e.register(0x0046_ffb0, |e, a| logged(e, 0xffb0, a));
    // The C runtime's thread data, as `__getptd_noexit` (the crt family's) finds it: the FLS getter
    // in the TLS slot (`TlsGetValue`) hands it back, and `GetLastError` and `SetLastError` keep the
    // last error.
    e.register(0x00fd_f094, |_, _| ret(0));
    e.register(0x00fd_f1dc, |_, _| ret(0));
    e.register(0x00fd_f044, |_, _| ret(FLS_GETTER));
    e.register_double(FLS_GETTER, |_, _| ret(PTD));
}

/// A form of `kind` with form id `id` (+0xc).
fn form(e: &mut Engine, kind: u8, id: u32) -> u32 {
    let at = e.mem.alloc(0x20);
    set_kind(e, at, kind);
    e.mem.set_u32(at + 0xc, id);
    at
}

/// An effect setting with form id `id`, its fields from `seed`.
fn effect(e: &mut Engine, id: u32, seed: u32) -> u32 {
    let this = e.mem.alloc(0xb0);
    for k in 1..0x2c {
        e.mem
            .set_u32(this + 4 * k, seed.wrapping_mul(0x0101_0101) ^ (k * 0x1111));
    }
    set_kind(e, this, TYPE_EFFECT);
    e.mem.set_u32(this + 8, 0);
    e.mem.set_u32(this + 0xc, id);
    e.mem.set_u32(this + 0xa0, 0);
    e.mem.set_u32(this + 0xa4, 0);
    this
}

/// The list whose first node is at `head`, by `shape`: 0 empty, 1 one item, 2 two, 3 two items
/// with a node without one between them (the walks stop there), 4 three.
fn list(e: &mut Engine, head: u32, shape: u32) {
    let items: &[u32] = match shape {
        0 => &[],
        1 => &[1],
        2 => &[1, 2],
        3 => &[1, 0, 3],
        _ => &[1, 2, 3],
    };
    e.mem.set_u32(head, 0);
    e.mem.set_u32(head + 4, 0);
    let items: Vec<u32> = items
        .iter()
        .map(|&item| match item {
            0 => 0,
            _ => effect(e, 0x0200_0000 + item, item),
        })
        .collect();
    link(e, head, &items, false);
}

/// The families every comparison here names, and the forms family's stand-ins.
trait Settings {
    fn settings(self) -> Diff;
    /// A counter's comparison: the effect with `count` at `at` (+0xa8 the effect's, +0xac the
    /// associated item's; the other counter a different value).
    fn counter(self, at: u32) -> Diff;
    /// The absolute value's comparison: through the animation and pathing families' float helpers,
    /// the crt family's `fabs` and `_ftol2_sse` (with SSE2 or the x87 body).
    fn settle(self, at: u32) -> Diff;
}

impl Settings for Diff {
    fn settings(self) -> Diff {
        self.family(&magic::MAGIC)
            .family(&leaf::LEAVES)
            .family(&dispatch::DISPATCH)
            .goes_by_address(FORMS_BY_ADDRESS)
            .max_calls(2_000)
    }
    fn counter(self, at: u32) -> Diff {
        self.settings()
            .inputs(&[Input::Of(COUNTS)])
            .setup(move |e, c| {
                world(e);
                let this = effect(e, 1, 1);
                e.mem.set_u32(this + 0xa8, 0x5555_5555);
                e.mem.set_u32(this + 0xac, 0x6666_6666);
                e.mem.set_u32(this + at, c.word(0));
                vec![this]
            })
    }
    fn settle(self, at: u32) -> Diff {
        self.settings()
            .family(&animation::ANIMATION)
            .family(&pathing::PATHING)
            .family(&crt::CRT)
            .inputs(&[Input::Of(COUNTS), Input::Flag])
            .setup(move |e, c| {
                world(e);
                e.mem.set_u32(SSE2_AVAILABLE, c.word(1));
                let this = effect(e, 1, 1);
                e.mem.set_u32(this + 0xa8, 0x5555_5555);
                e.mem.set_u32(this + 0xac, 0x6666_6666);
                e.mem.set_u32(this + at, c.word(0));
                vec![this]
            })
    }
}

// ---- The record ----

#[test]
fn magic_save() {
    // Big-endian or not; which of the eight pointers are set; the counter effects' list.
    Diff::new(entry!(0x0040_7300, setting::save(Ptr<_>)))
        .settings()
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 0x55, 0xaa, 0xff]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, c| {
            world(e);
            e.mem.set_u8(BIG_ENDIAN, c.word(0) as u8);
            let this = effect(e, 0x0001_2345, 7);
            for (k, at) in [0x80u32, 0x84, 0x88, 0x8c, 0x78, 0x7c, 0x70, 0x60]
                .into_iter()
                .enumerate()
            {
                let value = if c.word(1) >> k & 1 != 0 {
                    form(e, TYPE_OTHER, 0x0700_0000 + k as u32)
                } else {
                    0
                };
                e.mem.set_u32(this + at, value);
            }
            list(e, this + 0xa0, c.word(2));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_swap_data() {
    Diff::new(entry!(0x0040_78c0, setting::swap_data(Ptr)))
        .settings()
        .inputs(&[Input::Of(&[0, 1, 0x9e37_79b9])])
        .setup(|e, c| {
            world(e);
            let data = e.mem.alloc(0x50);
            for k in 0..0x50 {
                e.mem.set_u8(data + k, (k * 13 + c.word(0)) as u8);
            }
            vec![data]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_swap_half() {
    Diff::new(entry!(0x0040_7a90, setting::swap_half(Ptr, u32)))
        .settings()
        .inputs(&[Input::Of(&[0, 0x1234, 0xff00, 0xffff]), Input::Flag])
        .setup(|e, c| {
            world(e);
            let at = e.mem.alloc(8);
            e.mem.set_u32(at, 0xa5a5_a5a5);
            e.mem.set_u32(at + 4, 0x5a5a_5a5a);
            e.mem.set_u16(at + 2, c.word(0) as u16);
            vec![at + 2, c.word(1)]
        })
        .run()
        .assert_same();
}

/// The chunk scripts [`magic_load`] reads: `(signature, value)` pairs, the value the counter effect's
/// form id or the chunk's size. A zero signature ends the walk where it stands.
const SCRIPTS: &[&[(u32, u32)]] = &[
    &[(0x4543_5345, 1)],
    &[(0x4543_5345, 9)],
    &[(0x4543_5345, 3)],
    &[(0x4449_4445, 0x10), (0x4154_4144, 0x48)],
    &[
        (0x4353_4544, 0),
        (0x444e_424f, 0),
        (0x4e4f_4349, 0),
        (0x4c44_4f4d, 0),
        (0x5444_4f4d, 0),
        (0x4c4c_5546, 0),
        (0x1234_5678, 0),
    ],
    &[(0, 0), (0x4154_4144, 0x48)],
    &[
        (0x4154_4144, 0x48),
        (0x4543_5345, 1),
        (0x4543_5345, 2),
        (0x4449_4445, 0x30),
    ],
];

/// The plugin file the chunk stand-ins read: the script at +0x400, its length at +0x308, the cursor
/// at +0x300, the form type at +0x30c, the chunk's size at +0x25c (`00401660`) and the swap byte at
/// +0x299 (`00401680`).
fn plugin_file(e: &mut Engine, form_type: u32, swap: bool, script: &[(u32, u32)]) -> u32 {
    let file = e.mem.alloc(0x500);
    e.mem.set_u8(file + 0x299, u8::from(swap));
    e.mem.set_u32(file + 0x308, script.len() as u32);
    e.mem.set_u32(file + 0x30c, form_type);
    for (k, (sig, value)) in script.iter().enumerate() {
        e.mem.set_u32(file + 0x400 + 8 * k as u32, *sig);
        e.mem.set_u32(file + 0x404 + 8 * k as u32, *value);
    }
    e.register(0x0047_2660, |e, a| ret(e.mem.u32(a[0] + 0x30c)));
    e.register(0x0047_26b0, |e, a| {
        let cursor = e.mem.u32(a[0] + 0x300);
        let sig = e.mem.u32(a[0] + 0x400 + 8 * cursor);
        let value = e.mem.u32(a[0] + 0x404 + 8 * cursor);
        e.mem.set_u32(a[0] + 0x25c, value);
        ret(sig)
    });
    e.register(0x0047_26f0, |e, a| {
        let cursor = e.mem.u32(a[0] + 0x300) + 1;
        e.mem.set_u32(a[0] + 0x300, cursor);
        ret(u32::from(cursor < e.mem.u32(a[0] + 0x308)))
    });
    e.register(0x0047_27f0, |e, a| {
        logged(e, 0x27f0, a);
        let value = e.mem.u32(a[0] + 0x25c);
        e.mem.set_u32(a[1], value);
        ret(1)
    });
    e.register(0x0047_2890, |e, a| {
        logged(e, 0x2890, a);
        let size = a[2].min(e.mem.u32(a[0] + 0x25c));
        let cursor = e.mem.u32(a[0] + 0x300);
        for k in 0..size {
            e.mem.set_u8(a[1] + k, (k * 7 + cursor * 31 + 1) as u8);
        }
        ret(1)
    });
    file
}

#[test]
fn magic_load() {
    // The form type (0x10 or not), the file's swap, the script.
    Diff::new(entry!(0x0040_7ac0, setting::load(Ptr<_>, Ptr) -> bool))
        .settings()
        .family(&crt::CRT)
        .inputs(&[
            Input::Of(&[0x10, 0x11]),
            Input::Flag,
            Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
        ])
        .setup(|e, c| {
            world(e);
            let this = effect(e, 0x0001_2345, 3);
            e.mem.set_u16(this + 0x6c, 0x7777);
            let first = effect(e, 0x0100_0001, 11);
            add_form(e, 0x0100_0001, first);
            let second = effect(e, 0x0100_0002, 12);
            add_form(e, 0x0100_0002, second);
            let light = form(e, TYPE_LIGHT, 0x0100_0003);
            add_form(e, 0x0100_0003, light);
            let file = plugin_file(e, c.word(0), c.word(1) != 0, SCRIPTS[c.word(2) as usize]);
            vec![this, file]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_set_flags() {
    Diff::new(entry!(0x0040_7e00, setting::set_flags(Ptr<_>, u32, bool)))
        .settings()
        .inputs(&[
            Input::Of(&[0, 0x0020_0000, 0xffff_ffff, 0x1234_5678]),
            Input::Of(&[0, 0x0020_0000, 0x8000_0001, 0xffff_ffff]),
            Input::Flag,
        ])
        .setup(|e, c| {
            world(e);
            let this = effect(e, 1, 1);
            e.mem.set_u32(this + 0x58, c.word(0));
            vec![this, c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
}

/// The fields `InitItem` resolves, in its order (light, cast, bolt, hit and area sounds, the effect
/// and enchant shaders), with the type each casts to.
const REFERENCES: [(u32, u8); 7] = [
    (0x70, TYPE_LIGHT),
    (0x80, TYPE_SOUND),
    (0x84, TYPE_SOUND),
    (0x88, TYPE_SOUND),
    (0x8c, TYPE_SOUND),
    (0x78, TYPE_SHADER),
    (0x7c, TYPE_SHADER),
];

#[test]
fn magic_init_item() {
    // Skipped (form flag 8) or not; the archetype (1 keeps the associated item) with the flags that
    // drop it; which references hold a form id; the lookups found, missing, or of the wrong type.
    Diff::new(entry!(0x0040_7e50, setting::init_item(Ptr<_>)))
        .settings()
        .family(&multibound::MULTIBOUND)
        .inputs(&[
            Input::Of(&[0, 8]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0xff, 0, 0x55, 0x2a]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, c| {
            world(e);
            cast(e);
            let this = effect(e, 0x0001_2345, 5);
            e.mem.set_u32(this + 8, c.word(0));
            let (archetype, flags) = match c.word(1) {
                0 => (1, 0),
                1 => (1, 0x0008_0000),
                _ => (2, 0),
            };
            e.mem.set_u32(this + 0x98, archetype);
            e.mem.set_u32(this + 0x58, flags);
            let found = c.word(3) != 1;
            let wrong = c.word(3) == 2;
            e.mem.set_u32(this + 0x60, 0x99);
            if found {
                let item = form(e, TYPE_OTHER, 0x0100_0099);
                add_form(e, 0x0100_0099, item);
            }
            for (k, (at, kind)) in REFERENCES.into_iter().enumerate() {
                let id = 0x40 + k as u32;
                let set = c.word(2) >> k & 1 != 0;
                e.mem.set_u32(this + at, if set { id } else { 0 });
                if found {
                    let kind = if wrong { TYPE_OTHER } else { kind };
                    let target = form(e, kind, 0x0100_0000 | id);
                    add_form(e, 0x0100_0000 | id, target);
                }
            }
            vec![this]
        })
        .run()
        .assert_same();
}

/// The fields the comparison's getters read, in its order, as (offset, width in bytes).
const COMPARED: [(u32, u32); 16] = [
    (0x58, 4),
    (0x5c, 4),
    (0x9c, 4),
    (0x60, 4),
    (0x64, 4),
    (0x68, 4),
    (0x70, 4),
    (0x78, 4),
    (0x7c, 4),
    (0x74, 4),
    (0x80, 4),
    (0x84, 4),
    (0x88, 4),
    (0x8c, 4),
    (0x6c, 2),
    (0x98, 4),
];

#[test]
fn magic_differs() {
    // 0 the same; 1 to 16 one getter's field differs; 17 a counter effect differs; 18 and 19 one
    // list longer; 20 both floats NaN; 21 the floats +0 against -0; 22 a count differing only in
    // its sign bit. Then: as given, `other` not an effect, the components differing, and an answer
    // of the components' compare whose low byte (the one read) is zero.
    Diff::new(entry!(0x0040_82f0, setting::differs(Ptr<_>, Ptr) -> bool))
        .settings()
        .family(&multibound::MULTIBOUND)
        .inputs(&[
            Input::Of(&[
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22,
            ]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, c| {
            world(e);
            cast(e);
            let this = effect(e, 0x0001_0001, 4);
            let other = effect(e, 0x0001_0002, 4);
            for (at, _) in COMPARED {
                let w = e.mem.u32(this + at);
                e.mem.set_u32(other + at, w);
            }
            e.mem.set_f32(this + 0x5c, 1.5);
            e.mem.set_f32(other + 0x5c, 1.5);
            e.mem.set_f32(this + 0x74, 0.25);
            e.mem.set_f32(other + 0x74, 0.25);
            e.mem.set_u16(this + 0x6c, 2);
            e.mem.set_u16(other + 0x6c, 2);
            let a = effect(e, 0x0300_0001, 21);
            let b = effect(e, 0x0300_0002, 22);
            let d = effect(e, 0x0300_0003, 23);
            let chain = |e: &mut Engine, head: u32, items: &[u32]| {
                let mut node = head;
                for (k, item) in items.iter().enumerate() {
                    e.mem.set_u32(node, *item);
                    let next = if k + 1 < items.len() {
                        e.mem.alloc(8)
                    } else {
                        0
                    };
                    e.mem.set_u32(node + 4, next);
                    node = next;
                }
            };
            let variant = c.word(0);
            let mine = if variant == 19 {
                vec![a, b, d]
            } else {
                vec![a, b]
            };
            chain(e, this + 0xa0, &mine);
            let theirs = match variant {
                17 => vec![a, d],
                18 => vec![a, b, d],
                _ => vec![a, b],
            };
            chain(e, other + 0xa0, &theirs);
            match variant {
                1..=16 => {
                    let (at, width) = COMPARED[variant as usize - 1];
                    if width == 2 {
                        let v = e.mem.u16(other + at);
                        e.mem.set_u16(other + at, v ^ 1);
                    } else {
                        let v = e.mem.u32(other + at);
                        e.mem.set_u32(other + at, v ^ 0x10);
                    }
                }
                20 => {
                    e.mem.set_u32(this + 0x5c, 0x7fc0_0000);
                    e.mem.set_u32(other + 0x5c, 0x7fc0_0000);
                }
                21 => {
                    e.mem.set_u32(this + 0x74, 0);
                    e.mem.set_u32(other + 0x74, 0x8000_0000);
                }
                22 => {
                    e.mem.set_u16(this + 0x6c, 0x8002);
                }
                _ => {}
            }
            match c.word(1) {
                1 => set_kind(e, other, TYPE_OTHER),
                2 => e.mem.set_u32(COMPONENTS_DIFFER, 1),
                3 => e.mem.set_u32(COMPONENTS_DIFFER, 0x0100),
                _ => {}
            }
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_counter_effect_count() {
    Diff::new(entry!(
        0x0040_8550,
        setting::counter_effect_count(Ptr<_>) -> i32
    ))
    .settings()
    .inputs(&[Input::Of(&[0, 1, 0x7fff, 0x8000, 0xffff])])
    .setup(|e, c| {
        world(e);
        let this = effect(e, 1, 1);
        e.mem.set_u16(this + 0x6c, c.word(0) as u16);
        vec![this]
    })
    .run()
    .assert_same();
}

/// A text by index: none, "Fire", "fire", "Frost", "Water".
fn text(n: u32) -> u32 {
    [0, TEXT_FIRE, TEXT_FIRE_LOWER, TEXT_FROST, TEXT_WATER][n as usize]
}

#[test]
fn magic_set_full_name() {
    // The current name (none, "Fire", "fire", "Frost") against the new one (none, "Fire", "Water").
    Diff::new(entry!(0x0040_8570, setting::set_full_name(Ptr<_>, Ptr)))
        .settings()
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 4])])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(FULL_NAME_TEXT, text(c.word(0)));
            let this = effect(e, 1, 1);
            vec![this, text(c.word(1))]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_str_cmp() {
    // The string's text and the other (none, "Fire", "fire", "Frost"), case-insensitive or not.
    Diff::new(entry!(0x0040_8a80, setting::str_cmp(Ptr, Ptr, bool) -> i32))
        .settings()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Flag,
        ])
        .setup(|e, c| {
            world(e);
            let string = e.mem.alloc(8);
            e.mem.set_u32(string, text(c.word(0)));
            e.mem.set_u32(string + 4, 0x0004_0004);
            vec![string, text(c.word(1)), c.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_set_counter_effects() {
    // The list given (none, then each shape), and the count before.
    Diff::new(entry!(
        0x0040_8600,
        setting::set_counter_effects(Ptr<_>, Ptr)
    ))
    .settings()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&[0, 0x7fff, 0xffff]),
    ])
    .setup(|e, c| {
        world(e);
        let this = effect(e, 1, 1);
        e.mem.set_u16(this + 0x6c, c.word(1) as u16);
        list(e, this + 0xa0, 2);
        let node = if c.word(0) == 0 {
            0
        } else {
            let head = e.mem.alloc(8);
            list(e, head, c.word(0) - 1);
            head
        };
        vec![this, node]
    })
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

/// What the native `SetCounterEffects` leaves in the effect's list, run directly: each item of the
/// given list up to the first null one, each added at the head (so last first), and their count.
#[test]
fn magic_set_counter_effects_fills_the_list() {
    for (shape, expected) in [
        (0, vec![]),
        (1, vec![0]),
        (2, vec![1, 0]),
        (3, vec![0]),
        (4, vec![2, 1, 0]),
    ] {
        let mut e = Engine::new();
        world(&mut e);
        let this = effect(&mut e, 1, 1);
        e.mem.set_u16(this + 0x6c, 0x7fff);
        list(&mut e, this + 0xa0, 2);
        let head = e.mem.alloc(8);
        list(&mut e, head, shape);
        let given = list_items(&e, head);
        setting::set_counter_effects(&mut e, Ptr::new(this), Ptr::new(head));
        let added: Vec<u32> = expected.iter().map(|k| given[*k]).collect();
        assert_eq!(list_items(&e, this + 0xa0), added, "shape {shape}");
        assert_eq!(
            usize::from(e.mem.u16(this + 0x6c)),
            added.len(),
            "shape {shape}"
        );
    }
}

#[test]
fn magic_has_flags() {
    Diff::new(entry!(0x0040_8680, setting::has_flags(Ptr<_>, u32) -> bool))
        .settings()
        .inputs(&[
            Input::Of(&[0, 0x0600_0000, 0xffff_ffff, 0x0200_0001]),
            Input::Of(&[0, 0x0200_0000, 0x0600_0000, 0xffff_ffff]),
        ])
        .setup(|e, c| {
            world(e);
            let this = effect(e, 1, 1);
            e.mem.set_u32(this + 0x58, c.word(0));
            vec![this, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_flag_pair() {
    Diff::new(entry!(0x0040_86a0, setting::flag_pair(Ptr<_>) -> u32))
        .settings()
        .inputs(&[Input::Of(&[
            0,
            0x0200_0000,
            0x0400_0000,
            0x0600_0000,
            0xffff_ffff,
        ])])
        .setup(|e, c| {
            world(e);
            let this = effect(e, 1, 1);
            e.mem.set_u32(this + 0x58, c.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_add_associated_item_load() {
    Diff::new(entry!(
        0x0040_86e0,
        setting::add_associated_item_load(Ptr<_>) -> i32
    ))
    .counter(0xac)
    .run()
    .assert_same();
}

#[test]
fn magic_remove_associated_item_load() {
    Diff::new(entry!(
        0x0040_8730,
        setting::remove_associated_item_load(Ptr<_>) -> i32
    ))
    .counter(0xac)
    .run()
    .assert_same();
}

#[test]
fn magic_queue_associated_item() {
    Diff::new(entry!(
        0x0040_8790,
        setting::queue_associated_item(Ptr<_>) -> i32
    ))
    .counter(0xac)
    .run()
    .assert_same();
}

#[test]
fn magic_is_associated_item_loaded() {
    Diff::new(entry!(
        0x0040_8880,
        setting::is_associated_item_loaded(Ptr<_>) -> bool
    ))
    .counter(0xac)
    .run()
    .assert_same();
}

#[test]
fn magic_is_associated_item_queued() {
    Diff::new(entry!(
        0x0040_88a0,
        setting::is_associated_item_queued(Ptr<_>) -> bool
    ))
    .counter(0xac)
    .run()
    .assert_same();
}

#[test]
fn magic_add_effect_load() {
    Diff::new(entry!(0x0040_88c0, setting::add_effect_load(Ptr<_>) -> i32))
        .counter(0xa8)
        .run()
        .assert_same();
}

#[test]
fn magic_remove_effect_load() {
    Diff::new(entry!(
        0x0040_8910,
        setting::remove_effect_load(Ptr<_>) -> i32
    ))
    .counter(0xa8)
    .run()
    .assert_same();
}

#[test]
fn magic_queue_effect() {
    Diff::new(entry!(0x0040_8970, setting::queue_effect(Ptr<_>) -> i32))
        .counter(0xa8)
        .run()
        .assert_same();
}

#[test]
fn magic_is_effect_loaded() {
    Diff::new(entry!(
        0x0040_8a00,
        setting::is_effect_loaded(Ptr<_>) -> bool
    ))
    .counter(0xa8)
    .run()
    .assert_same();
}

#[test]
fn magic_is_effect_queued() {
    Diff::new(entry!(
        0x0040_8a20,
        setting::is_effect_queued(Ptr<_>) -> bool
    ))
    .counter(0xa8)
    .run()
    .assert_same();
}

#[test]
fn magic_settle_associated_item_count() {
    Diff::new(entry!(
        0x0040_87e0,
        setting::settle_associated_item_count(Ptr<_>) -> i32
    ))
    .settle(0xac)
    .run()
    .assert_same();
}

#[test]
fn magic_settle_effect_count() {
    Diff::new(entry!(
        0x0040_89c0,
        setting::settle_effect_count(Ptr<_>) -> i32
    ))
    .settle(0xa8)
    .run()
    .assert_same();
}

#[test]
fn magic_float_abs() {
    // Every float: the NaNs and infinities take `fabs`'s `__sptype` path, with `_matherr` asked or
    // skipped.
    Diff::new(entry!(0x0040_8860, setting::float_abs(f32) -> f32))
        .settings()
        .family(&crt::CRT)
        .inputs(&[Input::F32, Input::Flag])
        .float_sweep(48)
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(MATHERR_SKIP, c.word(1));
            vec![c.f32(0).to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_archetype_name() {
    Diff::new(entry!(0x0040_8a40, setting::archetype_name(Ptr<_>) -> Ptr))
        .settings()
        .inputs(&[Input::Of(&[0, 1, 7, 0x10])])
        .setup(|e, c| {
            world(e);
            let this = effect(e, 1, 1);
            e.mem.set_u32(this + 0x98, c.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_archetype_name_of() {
    Diff::new(entry!(0x0040_8a60, setting::archetype_name_of(u32) -> Ptr))
        .settings()
        // In the table, past it, and an index whose shift wraps to the table's start.
        .inputs(&[Input::Of(&[0, 1, 7, 0x1000, 0x1000_0000])])
        .setup(|e, c| {
            world(e);
            e.map(0x0119_3000, 0x1000);
            e.mem.set_u32(0x0119_3320, 0x0abc_def0);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

// ---- The collection ----

#[test]
fn magic_usage_monitor_effect() {
    Diff::new(entry!(0x0040_8b50, collection::usage_monitor_effect() -> u32))
        .settings()
        .inputs(&[Input::Of(&[0, 0x0abc_1230])])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(USAGE_MONITOR_EFFECT, c.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_clear_data() {
    Diff::new(entry!(0x0040_8bc0, collection::clear_data(Ptr)))
        .settings()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            world(e);
            let head = e.mem.alloc(8);
            list(e, head, c.word(0));
            vec![head]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn magic_destroy() {
    Diff::new(entry!(0x0040_8b60, collection::destroy(Ptr)))
        .settings()
        .inputs(&[Input::Of(&[0, 2, 3])])
        .setup(|e, c| {
            world(e);
            let head = e.mem.alloc(8);
            list(e, head, c.word(0));
            vec![head]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn magic_reset() {
    Diff::new(entry!(0x0040_8de0, collection::reset()))
        .settings()
        .inputs(&[Input::Of(&[0, 2, 3, 4])])
        .setup(|e, c| {
            world(e);
            list(e, EFFECT_SETTINGS, c.word(0));
            vec![]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn magic_for_each_slot_88() {
    Diff::new(entry!(0x0040_8df0, collection::for_each_slot_88()))
        .settings()
        .inputs(&[Input::Of(&[0, 1, 3, 4])])
        .setup(|e, c| {
            world(e);
            list(e, EFFECT_SETTINGS, c.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_create_effect() {
    // The form id taken or free; the allocation failing (the code then calls through null, a stop on
    // both sides); the value (a signalling NaN is quieted on its way to the setter); the name.
    Diff::new(entry!(
        0x0040_8e40,
        collection::create_effect(u32, u32, Ptr, u32, f32, u32, u32, u32, u32) -> u32
    ))
    .settings()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Of(&[0x3f80_0000, 0, 0x7f80_0001, 0xffc0_0000]),
        Input::Of(&[0, 1, 4]),
    ])
    .expect_stops(|c| c.word(0) == 0 && c.word(1) == 1)
    .setup(|e, c| {
        world(e);
        e.mem.set_u32(FULL_NAME_TEXT, TEXT_FIRE);
        if c.word(0) == 1 {
            let taken = form(e, TYPE_OTHER, 0x14a);
            add_form(e, 0x14a, taken);
        }
        e.mem.set_u32(ALLOCATION_FAILS, c.word(1));
        vec![
            0x14a,
            PAGE + 0x200,
            text(c.word(3)),
            0x11,
            c.word(2),
            0x66,
            0x77,
            0x88,
            0x99,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn magic_create_default_effects() {
    // Which of the six form ids are taken already.
    Diff::new(entry!(0x0040_8f60, collection::create_default_effects()))
        .settings()
        .inputs(&[Input::Of(&[0, 1, 0x20, 0x15, 0x3f])])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(FULL_NAME_TEXT, TEXT_FROST);
            e.mem.set_u32(USAGE_MONITOR_EFFECT, 0x1234_5678);
            for k in 0..6 {
                if c.word(0) >> k & 1 != 0 {
                    let taken = form(e, TYPE_OTHER, 0x14a + k);
                    add_form(e, 0x14a + k, taken);
                }
            }
            vec![]
        })
        .run()
        .assert_same();
}

/// Where the save size's tests count `00403e60`'s calls.
const FLAG_TESTS: u32 = PAGE + 0xf10;

#[test]
fn magic_save_size() {
    // Save-game blocks or none; each list shape (the walk stops at a null item); the debug switch's
    // byte clear or set; no record being saved, or one whose form is in the table.
    Diff::new(entry!(0x0040_8c30, collection::save_size() -> u32))
        .settings()
        .family(&engine_typed::game_update::GAME_UPDATE)
        .family(&multibound::MULTIBOUND)
        .max_cases(2 * 5 * 2 * 2)
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, c| {
            world(e);
            e.map(0x011d_e000, 0x1000);
            e.map(0x0120_2000, 0x1000);
            let save = block_of_6b(e, 0x100);
            e.mem.set_u32(0x011d_e45c, save);
            let blocks = c.word(0);
            e.register_double(0x0086_2110, move |_, _| ret(0x6b6b_6b00 | blocks));
            e.register(0x0040_3e60, |e, a| {
                let n = e.mem.u32(FLAG_TESTS);
                e.mem.set_u32(FLAG_TESTS, n + 1);
                logged(e, 0x3e60, a);
                ret(0x6b6b_6b00 | (e.mem.u32(a[0] + 0x10) & 1))
            });
            list(e, EFFECT_SETTINGS, c.word(1));
            e.mem.set_u8(0x011d_e4e8 + 4, c.word(2) as u8 * 0x6b);
            if c.word(3) != 0 {
                let form = effect(e, 0x0200_0abc, 5);
                add_form(e, 0x0200_0abc, form);
                let record = block_of_6b(e, 0x10);
                e.mem.set_u32(record, 0x0200_0abc);
                e.mem.set_u32(save + 0x88, record);
            } else {
                e.mem.set_u32(save + 0x88, 0);
            }
            vec![]
        })
        .run()
        .assert_same();
}

/// `n` bytes of `0x6b`.
fn block_of_6b(e: &mut Engine, n: u32) -> u32 {
    let at = e.mem.alloc(n);
    for i in 0..n {
        e.mem.set_u8(at + i, 0x6b);
    }
    at
}
