//! The batch unplaced-a-002's functions of the extra data and cell references families: the
//! animation's and the light data's destructors, the two light setters, the fix-up of a list loaded
//! from a save (`00426020`), and the small setters and semaphore wrappers at `004410d0` to
//! `00442600`.

use super::*;

/// A block of `n` bytes of `0x6b`.
fn filled(e: &mut Engine, n: u32) -> u32 {
    let x = e.mem.alloc(n);
    for i in 0..n {
        e.mem.set_u8(x + i, 0x6b);
    }
    x
}

/// A stand-in that notes its call and answers `0x6b6b_0000` plus its first word's low half.
fn answers(_: &mut Engine, a: &[u32]) -> Ret {
    ret(0x6b6b_0000 | (a.first().copied().unwrap_or(0) & 0xffff))
}

#[test]
fn ua_anim_delete() {
    Diff::new(entry!(0x0041_8d20, extra_data::access::anim_delete(u32, u32) -> u32))
        .extra_data_case()
        .inputs(&[Input::Of(&[0, 1, 2, 3, u32::MAX])])
        .setup(|e, case| {
            e.register(0x0048_fb50, noted);
            e.register(0x0040_1030, noted);
            e.map(CONTROL, 0x1000);
            vec![filled(e, 0x20), case.word(0)]
        })
        .run()
        .assert_same();
}

/// The light data: a counted pointer at +0 to nothing, or to an object whose count is 1 (released
/// to 0: its slot 4 runs) or 2.
fn light_data(e: &mut Engine, shape: u32) -> u32 {
    let data = filled(e, 0x10);
    if shape == 0 {
        e.mem.set_u32(data, 0);
        return data;
    }
    let object = filled(e, 0x10);
    let vt = filled(e, 0x10);
    e.mem.set_u32(vt + 4, 0x00ff_d004);
    e.mem.set_u32(object, vt);
    e.mem.set_u32(object + 4, shape);
    e.mem.set_u32(data, object);
    data
}

fn light_stand_ins(e: &mut Engine) {
    e.map(CONTROL, 0x1000);
    e.register(0x00ff_d004, noted);
    e.register(0x0040_1030, noted);
    // `InterlockedDecrement` (its import slot): the count lowered and answered.
    e.register(0x00fd_f1c4, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
}

#[test]
fn ua_light_data_drop() {
    Diff::new(entry!(
        0x0041_8f40,
        extra_data::access::light_data_drop(u32)
    ))
    .extra_data_case_but(0x0045_cec0)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        light_stand_ins(e);
        vec![light_data(e, case.word(0))]
    })
    .run()
    .assert_same();
}

#[test]
fn ua_light_data_delete() {
    Diff::new(entry!(0x0041_8f10, extra_data::access::light_data_delete(u32, u32) -> u32))
        .family(&EXTRA_DATA)
        .family(&engine_typed::dispatch::DISPATCH)
        .max_cases(12)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            light_stand_ins(e);
            vec![light_data(e, case.word(0)), case.word(1)]
        })
        .run()
        .assert_same();
}

/// The light setters' world: the list with an extra data of `kind` or none, its light word null or
/// light data, a new light (null or a word).
fn light_setter(e: &mut Engine, seed: u32, old: u32, kind: u32) -> u32 {
    let w = xd_world(e, seed);
    light_stand_ins(e);
    e.register(0x004f_15a0, noted);
    let extra = place_kind(e, &w, seed, kind);
    if extra != 0 {
        let data = if old == 0 { 0 } else { light_data(e, old) };
        e.mem.set_u32(extra + 0xc, data);
    }
    w.list
}

#[test]
fn ua_set_light() {
    Diff::new(entry!(0x0041_8e30, extra_data::access::set_light(u32, u32) -> u32))
        .extra_data_case_but(0x0045_cec0)
        .max_cases(EXTRA_SEEDS.len() * 6)
        .inputs(&[
            Input::Of(EXTRA_SEEDS),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 0x6b6b_6b6b]),
        ])
        .setup(|e, case| {
            let list = light_setter(e, case.word(0), case.word(1), 0x29);
            vec![list, case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn ua_set_spell_effect_light() {
    Diff::new(entry!(
        0x0041_8f60,
        extra_data::access::set_spell_effect_light(u32, u32) -> u32
    ))
    .extra_data_case()
    .max_cases(EXTRA_SEEDS.len() * 6)
    .inputs(&[
        Input::Of(EXTRA_SEEDS),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 0x6b6b_6b6b]),
    ])
    .setup(|e, case| {
        let list = light_setter(e, case.word(0), case.word(1), 0x40);
        vec![list, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn ua_set_byte_38() {
    Diff::new(entry!(0x0044_10d0, cell_refs::queue::set_byte_38(u32, u8)))
        .ua_byte_setter()
        .run()
        .assert_same();
}

#[test]
fn ua_set_byte_39() {
    Diff::new(entry!(0x0044_10f0, cell_refs::queue::set_byte_39(u32, u8)))
        .ua_byte_setter()
        .run()
        .assert_same();
}

#[test]
fn ua_wait_first() {
    Diff::new(entry!(0x0044_24c0, cell_refs::queue::wait_first(u32) -> u32))
        .ua_semaphore()
        .run()
        .assert_same();
}

#[test]
fn ua_wait_second() {
    Diff::new(entry!(0x0044_2510, cell_refs::queue::wait_second(u32) -> u32))
        .ua_semaphore()
        .run()
        .assert_same();
}

#[test]
fn ua_release_second() {
    Diff::new(entry!(0x0044_2530, cell_refs::queue::release_second(u32) -> u32))
        .ua_semaphore()
        .run()
        .assert_same();
}

#[test]
fn ua_release_first_when_clear() {
    Diff::new(entry!(
        0x0044_2600,
        cell_refs::queue::release_first_when_clear(u32)
    ))
    .family(&CELL_REFS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 0x6b6b_6b6b])])
    .setup(|e, case| {
        e.register(0x0044_2550, answers);
        let this = filled(e, 0x40);
        e.mem.set_u32(this + 0xc, case.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

// ---- The fix-up of a list loaded from a save (`00426020`) ----

/// The save version `008df040` answers, and where the stand-ins count their calls.
const UA_VERSION: u32 = CONTROL + 0x400;
const UA_COUNTS: u32 = CONTROL + 0x404;
/// The slot every form's vtable has besides 0x100 (counts), and the vtable's size.
const UA_SLOT_FN: u32 = 0x00ff_d100;
const UA_VT_SIZE: u32 = 0x400;

/// The forms the lookup makes: an odd id is a form (an actor's reference when its bit 2 is set) of
/// the class every cast finds, with an empty extra list; an even one has none.
fn ua_form(e: &mut Engine, a: &[u32]) -> Ret {
    let id = a[0];
    if id & 1 == 0 {
        return ret(0);
    }
    ret(ua_reference(e, id))
}

fn ua_reference(e: &mut Engine, id: u32) -> u32 {
    let vt = e.mem.alloc(UA_VT_SIZE + 4) + 4;
    for slot in (0..UA_VT_SIZE).step_by(4) {
        e.mem.set_u32(vt + slot, UA_SLOT_FN);
    }
    let actor = if id & 4 != 0 { XO_FN_TRUE } else { XO_FN_FALSE };
    e.mem.set_u32(vt + 0x100, actor);
    let class = xd_class(e, false);
    rtti_records::Rtti::give(e, vt, class);
    let form = e.mem.alloc(0x80);
    e.mem.set_u32(form, vt);
    e.mem.set_u32(form + 0xc, id);
    form
}

/// A stand-in that counts its calls in its own word of [`UA_COUNTS`].
fn ua_counted<const K: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let n = e.mem.u32(UA_COUNTS + 4 * K);
    e.mem.set_u32(UA_COUNTS + 4 * K, n + 1);
    noted(e, a)
}

/// An extra data of `kind` at the head of `list`, its words from +0xc `payload`.
fn ua_extra(e: &mut Engine, list: u32, kind: u32, payload: &[u32]) -> u32 {
    let x = filled(e, 0x20);
    let vt = e.mem.u32(XD_VT);
    let head = e.mem.u32(list + 4);
    for (k, word) in [vt, kind, head].into_iter().enumerate() {
        e.mem.set_u32(x + 4 * k as u32, word);
    }
    for (k, &word) in payload.iter().enumerate() {
        e.mem.set_u32(x + 0xc + 4 * k as u32, word);
    }
    e.mem.set_u32(list + 4, x);
    let flags = e.mem.u8(list + 8 + (kind >> 3)) | (1 << (kind & 7));
    e.mem.set_u8(list + 8 + (kind >> 3), flags);
    x
}

/// `BSSimpleList::Remove` as [`xs_remove_after`] does it, the node it unlinks freed (filled with
/// `0x6b`), so a walk that reads the removed node's next instead of the list's shows.
fn ua_remove_after(e: &mut Engine, a: &[u32]) -> Ret {
    let node = e.mem.u32(a[0] + 4);
    xs_remove_after(e, a);
    if node != 0 && e.mem.u32(a[0] + 4) != node {
        e.mem.set_u32(node, 0x6b6b_6b6b);
        e.mem.set_u32(node + 4, 0x6b6b_6b6b);
    }
    Ret::default()
}

/// A chain of list nodes holding `items` (none: 0).
fn ua_nodes(e: &mut Engine, items: &[u32]) -> u32 {
    let mut next = 0;
    for &item in items.iter().rev() {
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, item);
        e.mem.set_u32(node + 4, next);
        next = node;
    }
    next
}

/// The lists the walks meet: none; all resolve; the first fails (removed until the head holds one);
/// a later one fails (removed after the node before it); the only one fails.
const UA_ITEMS: [&[u32]; 5] = [
    &[],
    &[0x13, 0x35],
    &[0x22, 0x13],
    &[0x13, 0x22, 0x35],
    &[0x22],
];

/// The item dropper (type 0x39) `ua_init_loaded` seeds: none, an id that resolves, one that
/// does not.
const UA_DROPPERS: [u32; 3] = [0, 0x0139, 0x0142];

/// `init_loaded`'s world for the words of a case (see [`ua_init_loaded`]); answers its arguments.
fn ua_init_world(e: &mut Engine, c: [u32; 6]) -> Vec<u32> {
    let w = xd_world(e, 0);
    e.map(CONTROL, 0x1000);
    // Seed 0's `operator new` fails; the backlink's new dropped item list needs a block.
    e.mem.set_u32(XD_NEW_FAILS, 0);
    e.register(XO_FORM_BY_ID, ua_form);
    // `BSSimpleList::AddHead(&item)`: the item stored in the head node, so the backlink shows.
    e.register(0x005a_e3d0, |e, a| {
        let item = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], item);
        Ret::default()
    });
    e.register(UA_SLOT_FN, noted);
    e.register(0x0067_77b0, ua_counted::<0>);
    e.register(0x0043_a9f0, ua_counted::<1>);
    e.register(0x0063_f7b0, xs_remove_head);
    e.register(0x0090_5330, ua_remove_after);
    e.mem.set_u32(UA_VERSION, 0x6b6b_6b00 | c[2]);
    e.register(0x008d_f040, |e, _| ret(e.mem.u32(UA_VERSION)));
    e.map(0x011c_3000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    e.mem.set_u32(0x011c_3f2c, 0x6b6b_6b6b);
    e.mem.set_u32(0x011d_e45c, 0x6b6b_6b6b);
    let items = UA_ITEMS[c[3] as usize];
    let id = [0, 0x0113, 0x0122][c[4] as usize];
    let reference = [0, ua_reference(e, 0x71), ua_reference(e, 0x75)][c[0] as usize];
    // The package: its object a created form's or not (by the id's bit), its target.
    let object = ua_reference(e, 0xff00_0001 ^ (c[3] << 24));
    ua_extra(e, w.list, 0x19, &[object, 0x6b6b_6b6b, id]);
    let followers = ua_nodes(e, items);
    ua_extra(e, w.list, 0x1d, &[followers]);
    ua_extra(e, w.list, 0x2b, &[0x6b6b_2b2b]);
    let head = ua_extra(e, w.list, 0x3a, &[0, 0]);
    let rest = ua_nodes(e, items.get(1..).unwrap_or(&[]));
    e.mem
        .set_u32(head + 0xc, items.first().copied().unwrap_or(0));
    e.mem.set_u32(head + 0x10, rest);
    ua_extra(e, w.list, 0x46, &[id]);
    if c[5] != 0 {
        ua_extra(e, w.list, 0x39, &[UA_DROPPERS[c[5] as usize]]);
    }
    vec![w.list, c[1], 0x6b6b_6b6b, reference, 0x6b6b_6b6b]
}

/// The first extra data of `kind` in `list`'s chain, or 0.
fn ua_find(e: &Engine, list: u32, kind: u32) -> u32 {
    let mut x = e.mem.u32(list + 4);
    while x != 0 && e.mem.u8(x + 4) as u32 != kind {
        x = e.mem.u32(x + 8);
    }
    x
}

#[test]
fn ua_init_loaded() {
    // Word 0: the reference (none, not an actor's, an actor's); 1: flag 0x20000; 2: the version
    // (below 0x46, at it); 3: the lists' shape; 4: the ids the package and the head track hold
    // (none, resolving, failing); 5: the item dropper ([`UA_DROPPERS`]).
    Diff::new(entry!(
        0x0042_6020,
        extra_data::save_game::init_loaded(u32, u32, u32, u32, u32)
    ))
    .extra_data_case()
    .family(&engine_typed::save::SAVE)
    .family(&engine_typed::interface::INTERFACE)
    .goes_by_address(&[0x0067_77b0])
    .max_cases(3 * 2 * 2 * 5 * 3 * 3)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 0x0002_0000]),
        Input::Of(&[0x45, 0x46]),
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, c| ua_init_world(e, std::array::from_fn(|k| c.word(k))))
    .run()
    .assert_same();
}

/// The Diff's dropper seeds reach `00426659` to `004266b6`: from version 0x46 a resolving dropper
/// is set and its extra list given the reference (the backlink), a failing one removes the extra
/// data, and none leaves the list without one.
#[test]
fn ua_init_loaded_reaches_the_dropper() {
    for dropper in 0..3u32 {
        let mut e = Engine::new();
        let a = ua_init_world(&mut e, [1, 0, 0x46, 0, 0, dropper]);
        let (list, reference) = (a[0], a[3]);
        e.call(0x0042_6020, &a);
        let extra = ua_find(&e, list, 0x39);
        match dropper {
            1 => {
                assert_ne!(extra, 0);
                let form = e.mem.u32(extra + 0xc);
                assert_eq!(e.mem.u32(form + 0xc), UA_DROPPERS[1]);
                let backlink = ua_find(&e, form + 0x44, 0x3a);
                assert_ne!(backlink, 0, "the dropper's dropped item list");
                assert_eq!(e.mem.u32(backlink + 0xc), reference);
            }
            _ => assert_eq!(extra, 0, "dropper seed {dropper}"),
        }
    }
}

/// A shape of the batch's Diffs.
trait ByteSetter {
    fn ua_byte_setter(self) -> Diff;
}

impl ByteSetter for Diff {
    /// The byte setters' cases: a byte with high bits above it.
    fn ua_byte_setter(self) -> Diff {
        self.family(&CELL_REFS)
            .inputs(&[Input::Of(&[0, 1, 0x6b, 0x1ff, u32::MAX])])
            .setup(|e, case| vec![filled(e, 0x40), case.word(0)])
    }
}

/// A shape of the batch's Diffs.
trait Semaphore {
    fn ua_semaphore(self) -> Diff;
}

impl Semaphore for Diff {
    /// The semaphore wrappers' world: the wait and the release answer their semaphore's address.
    fn ua_semaphore(self) -> Diff {
        self.family(&CELL_REFS).setup(|e, _| {
            e.register(0x0044_24e0, answers);
            e.register(0x0044_2550, answers);
            vec![filled(e, 0x40)]
        })
    }
}
