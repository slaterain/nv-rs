//! The telekinesis listener, the contact handler, the Havok array headers and the memory router
//! allocation (`magic::telekinesis`) against their translations.
//!
//! Every callee the group reaches by address is a stand-in; the list node helpers are the
//! leaves family's, so it is named where they run. The contact world is the translation's own
//! test world, with the case choosing the branches.

use super::ret;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::magic::{self, telekinesis};

const BLOCK: u32 = 0x0340_0000;
const SEEN: u32 = 0x0340_1000;
const VTABLE: u32 = 0x0340_2000;

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// A heap whose allocator's slots 4 and 8 answer fixed words, and the router pointing at it.
fn heap_world(e: &mut Engine) -> u32 {
    e.mem.map(BLOCK, 0x1000);
    e.mem.map(SEEN, 0x1000);
    let heap = BLOCK + 0x800;
    let vtable = BLOCK + 0x900;
    e.mem.set_u32(heap, vtable);
    e.mem.set_u32(vtable + 4, 0x00ff_4004);
    e.mem.set_u32(vtable + 8, 0x00ff_4008);
    e.register_double(0x00ff_4004, |_, a| ret(a[0] + 0x10));
    e.register_double(0x00ff_4008, |e, a| {
        e.mem.set_u32(SEEN, a[0]);
        e.mem.set_u32(SEEN + 4, a[1]);
        Ret::default()
    });
    e.register_double(0x00c8_5750, move |_, _| ret(BLOCK + 0x700));
    e.register_double(0x0044_edb0, move |_, _| ret(heap));
    heap
}

#[test]
fn element_at() {
    Diff::new(entry!(0x0080_7770, telekinesis::element_at(Ptr, u32) -> u32))
        .inputs(&[Input::Flag, Input::Of(&[0, 3, 0xffff_ffff])])
        .setup(|e, c| {
            e.mem.map(BLOCK, 0x1000);
            let this = BLOCK + c.word(0) * 0x100;
            e.mem.set_u32(this, 0x0010_0000);
            vec![this, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn reference_of_body_entry() {
    Diff::new(entry!(
        0x0080_7730,
        telekinesis::reference_of_body_entry(Ptr, u32) -> u32
    ))
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        let gives_object = c.word(1) != 0;
        e.register_double(0x00c7_fa90, move |_, a| {
            ret(if gives_object { a[0] + 1 } else { 0 })
        });
        e.register_double(0x0056_f930, |_, a| ret(a[0] + 2));
        vec![BLOCK, c.word(0)]
    })
    .run()
    .assert_same();
}

/// The listener world: bases and listeners are stand-ins that mark what they get.
fn listener_world(e: &mut Engine, proxy: bool) {
    e.mem.map(BLOCK, 0x1000);
    e.mem.map(SEEN, 0x1000);
    for addr in [
        0x0062_34b0,
        0x0061_f580,
        0x006c_0100,
        0x008c_71b0,
        0x006c_1da0,
        0x006c_1dd0,
        0x00c9_c540,
        0x0062_34d0,
        0x0055_4650,
        0x006c_0150,
        0x0040_1030,
    ] {
        e.register_double(addr, nothing);
    }
    e.register_double(0x004a_e750, move |_, a| {
        ret(if proxy { a[0].wrapping_add(0x40) } else { 0 })
    });
}

#[test]
fn telekinesis_listener_constructs() {
    Diff::new(entry!(
        0x0080_7790,
        telekinesis::telekinesis_listener_construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .family(&magic::MAGIC)
    .inputs(&[
        Input::Flag,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Flag,
    ])
    .setup(|e, c| {
        listener_world(e, c.word(4) != 0);
        let this = BLOCK + c.word(0) * 0x100;
        e.mem.set_u8(this + 0x18, 9);
        vec![this, c.word(1), c.word(2), c.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn listener_proxy_add() {
    Diff::new(entry!(
        0x0080_78b0,
        telekinesis::listener_proxy_add(Ptr, u32)
    ))
    .inputs(&[Input::Flag, Input::Word, Input::Flag])
    .setup(|e, c| {
        listener_world(e, c.word(2) != 0);
        vec![BLOCK + c.word(0) * 0x100, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn listener_delete() {
    Diff::new(entry!(
        0x0080_78e0,
        telekinesis::listener_delete(Ptr, u32) -> Ptr
    ))
    .family(&magic::MAGIC)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        listener_world(e, false);
        vec![BLOCK + c.word(0) * 0x100, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn listener_destruct_entry() {
    Diff::new(entry!(
        0x0080_7910,
        telekinesis::listener_destruct_entry(Ptr)
    ))
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        listener_world(e, false);
        vec![BLOCK + c.word(0) * 0x100]
    })
    .run()
    .assert_same();
}

#[test]
fn base_4_callback() {
    Diff::new(entry!(0x0080_7980, telekinesis::base_4_callback(Ptr, u32)))
        .inputs(&[Input::Flag, Input::Word, Input::Flag])
        .setup(|e, c| {
            e.mem.map(BLOCK, 0x1000);
            e.mem.map(VTABLE, 0x1000);
            e.register_double(0x0080_7cb0, nothing);
            e.mem.set_u32(VTABLE + 0xc, 0x00ff_500c);
            e.register_double(0x00ff_500c, nothing);
            let object = if c.word(2) != 0 { BLOCK } else { 0 };
            if object != 0 {
                e.mem.set_u32(object, VTABLE);
            }
            vec![object.wrapping_add(4), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn base_8_finish() {
    Diff::new(entry!(0x0080_79e0, telekinesis::base_8_finish(Ptr, u32)))
        .inputs(&[Input::Flag, Input::Word])
        .setup(|e, c| {
            e.mem.map(BLOCK, 0x1000);
            e.register_double(0x0080_7a10, nothing);
            let this = BLOCK + 8;
            e.mem.set_u8(this + 0x10, c.word(0).to_le_bytes()[0] & 1);
            vec![this, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_allocate() {
    Diff::new(entry!(0x0080_7bf0, telekinesis::havok_allocate(u32) -> u32))
        .inputs(&[Input::Word])
        .setup(|e, c| {
            heap_world(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn havok_free() {
    Diff::new(entry!(0x0080_7c20, telekinesis::havok_free(u32)))
        .inputs(&[Input::Flag, Input::Word])
        .setup(|e, c| {
            heap_world(e);
            vec![if c.word(0) != 0 { c.word(1) } else { 0 }]
        })
        .run()
        .assert_same();
}

#[test]
fn two_array_headers_init() {
    Diff::new(entry!(
        0x0080_7c50,
        telekinesis::two_array_headers_init(Ptr) -> Ptr
    ))
    .family(&magic::MAGIC)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        let this = BLOCK + c.word(0) * 0x100;
        for i in 0..4 {
            e.mem.set_u32(this + 4 * i, 0xffff_ffff);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn entity_steps() {
    Diff::new(entry!(0x0080_7cb0, telekinesis::entity_steps(u32, u32)))
        .inputs(&[Input::Flag, Input::Word])
        .setup(|e, c| {
            e.mem.map(BLOCK, 0x1000);
            for addr in [0x00c9_c140, 0x00c9_c670, 0x00c9_c0f0] {
                e.register_double(addr, nothing);
            }
            let object = if c.word(0) != 0 {
                BLOCK + c.word(1) % 0x100
            } else {
                0
            };
            vec![object, 0x900]
        })
        .run()
        .assert_same();
}

#[test]
fn array_header_init() {
    Diff::new(entry!(
        0x0080_7d10,
        telekinesis::array_header_init(Ptr) -> Ptr
    ))
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        let this = BLOCK + c.word(0) * 0x100;
        e.mem.set_u32(this, 0x1234);
        e.mem.set_u16(this + 4, 7);
        e.mem.set_u16(this + 6, 0xc005);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn array_capacity() {
    Diff::new(entry!(0x0080_7da0, telekinesis::array_capacity(Ptr) -> u32))
        .inputs(&[Input::Flag, Input::Word])
        .setup(|e, c| {
            e.mem.map(BLOCK, 0x1000);
            let this = BLOCK + c.word(0) * 0x100;
            e.mem
                .set_u16(this + 6, c.word(1).to_le_bytes()[0] as u16 | 0xc000);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn array_header_release() {
    Diff::new(entry!(0x0080_7d60, telekinesis::array_header_release(Ptr)))
        .family(&magic::MAGIC)
        .inputs(&[Input::Flag, Input::Word])
        .setup(|e, c| {
            heap_world(e);
            let this = BLOCK + 0x100;
            e.mem.set_u32(this, c.word(1));
            e.mem
                .set_u16(this + 6, if c.word(0) != 0 { 0x4003 } else { 0x8003 });
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn array_free_words() {
    Diff::new(entry!(
        0x0080_7dc0,
        telekinesis::array_free_words(u32, u32, u32)
    ))
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        heap_world(e);
        vec![c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn array_header_release_forward() {
    Diff::new(entry!(
        0x0080_7d40,
        telekinesis::array_header_release_forward(Ptr)
    ))
    .goes_by_address(&[0x0080_7d60])
    .inputs(&[Input::Word])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        e.register_double(0x0080_7d60, nothing);
        vec![BLOCK + c.word(0) % 0x800]
    })
    .run()
    .assert_same();
}

#[test]
fn listener_delete_thunk_4() {
    Diff::new(entry!(
        0x0080_7df0,
        telekinesis::listener_delete_thunk_4(Ptr, u32) -> u32
    ))
    .goes_by_address(&[0x0080_78e0])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        e.register_double(0x0080_78e0, |_, _| ret(0xdead_beef));
        vec![BLOCK + c.word(0) * 0x100, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn listener_delete_thunk_8() {
    Diff::new(entry!(
        0x0080_7e00,
        telekinesis::listener_delete_thunk_8(Ptr, u32) -> u32
    ))
    .goes_by_address(&[0x0080_78e0])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        e.mem.map(BLOCK, 0x1000);
        e.register_double(0x0080_78e0, |_, _| ret(0xdead_beef));
        vec![BLOCK + c.word(0) * 0x100, c.word(1)]
    })
    .run()
    .assert_same();
}

/// The contact world's pages: the objects, the vtables and the contact record.
const CONTACT_BLOCK: u32 = 0x0340_3000;
const CASTER: u32 = 0x0340_0000;
const HIT: u32 = 0x0340_0100;
const ACQUIRED: u32 = 0x0340_0200;
const CASTER_VTABLE: u32 = 0x0340_1000;
const HIT_VTABLE: u32 = 0x0340_1100;
const ACQUIRED_VTABLE: u32 = 0x0340_1200;
const CONTACT: u32 = 0x0340_3000;
const SETTING: u32 = 0x0340_3010;
const PLAYER_ADDR: u32 = 0x011d_ea3c;
const TES_ADDR: u32 = 0x011d_ea10;
const MARKER_SIZE: u32 = 0x0101_712c;
const MARKER_TIME: u32 = 0x0101_b268;

#[test]
fn contact() {
    const MASKS: &[u32] = &[
        0,
        1,
        2,
        0x104,
        0x200,
        0x610,
        0x620,
        0x611,
        0x404,
        0x800,
        0xffff_ffff,
    ];
    Diff::new(entry!(0x0080_70d0, telekinesis::contact(Ptr, u32)))
        .family(&leaf::LEAVES)
        .family(&magic::MAGIC)
        .inputs(&[Input::Flag, Input::Of(MASKS)])
        .setup(|e, c| {
            let bits = c.word(1);
            let cast = bits & 1 != 0;
            let slot22c = bits & 2 != 0;
            let acquired = bits & 4 != 0;
            let acquired_six = bits & 8 != 0;
            let state4 = bits & 0x10 != 0;
            let state9 = bits & 0x20 != 0;
            let is_player = bits & 0x40 != 0;
            let actor_test = bits & 0x80 != 0;
            let draw = bits & 0x100 != 0;
            let contact_test = bits & 0x200 != 0;
            let hit_actor = bits & 0x400 != 0;
            let caster_says_no = bits & 0x800 != 0;
            e.mem.map(BLOCK, 0x1000);
            e.mem.map(CONTACT_BLOCK, 0x1000);
            e.mem.map(CASTER_VTABLE, 0x1000);
            e.mem.map(0x011d_e000, 0x1000);
            e.mem.map(0x0101_7000, 0x5000);
            e.mem.map(0x00ff_9000, 0x1000);
            e.mem.map(0x00c1_0000, 0x1000);
            e.mem.set_u32(PLAYER_ADDR, 0x4000);
            e.mem.set_u32(TES_ADDR, 0x7e5);
            e.mem.set_u32(MARKER_SIZE, 5.0f32.to_bits());
            e.mem.set_u32(MARKER_TIME, 50.0f32.to_bits());
            e.mem.set_u8(SETTING, u8::from(draw));
            // The caster: slot +0x30C answers, +0x304 is recorded.
            e.mem.set_u32(CASTER_VTABLE + 0x30c, 0x00ff_9000);
            e.mem.set_u32(CASTER_VTABLE + 0x304, 0x00ff_9004);
            e.register_double(0x00ff_9000, move |_, _| ret(u32::from(!caster_says_no)));
            e.register_double(0x00ff_9004, nothing);
            e.mem.set_u32(CASTER, CASTER_VTABLE);
            // The hit: an actor, slot +0x22C, a state, a player word, a process.
            e.mem.set_u32(HIT_VTABLE + 0x100, 0x00ff_9008);
            e.mem.set_u32(HIT_VTABLE + 0x22c, 0x00ff_900c);
            e.mem.set_u32(HIT_VTABLE + 0x214, 0x00ff_9010);
            e.mem.set_u32(HIT_VTABLE + 0x40c, 0x00ff_9014);
            e.register_double(0x00ff_9008, move |_, _| ret(u32::from(hit_actor)));
            e.register_double(0x00ff_900c, move |_, _| ret(u32::from(slot22c)));
            e.register_double(0x00ff_9010, move |_, _| {
                ret(if state4 {
                    4
                } else if state9 {
                    9
                } else {
                    2
                })
            });
            e.register_double(0x00ff_9014, move |_, _| {
                ret(if acquired_six { 6 } else { 5 })
            });
            e.mem.set_u32(HIT, HIT_VTABLE);
            e.mem.set_u32(ACQUIRED, ACQUIRED_VTABLE);
            e.mem
                .set_u32(HIT + 0x68, if acquired { ACQUIRED } else { 0 });
            // The contact record: the point, the two bodies.
            e.mem.set_u32(CONTACT, 1.0f32.to_bits());
            e.mem.set_u32(CONTACT + 4, 2.0f32.to_bits());
            e.mem.set_u32(CONTACT + 8, 3.0f32.to_bits());
            e.mem.set_u32(CONTACT + 0x20, HIT);
            e.mem.set_u32(CONTACT + 0x48, HIT);
            // The bodies' object cast and the references.
            e.register_double(0x00c7_fa90, |_, a| ret(a[0]));
            e.register_double(0x0056_f930, |_, a| ret(a[0]));
            e.register_double(0x00ec_43fb, move |_, _| ret(if cast { CASTER } else { 0 }));
            e.register_double(0x004b_5950, move |_, _| ret(u32::from(contact_test)));
            e.register_double(0x004b_59f0, |_, _| ret(0x55));
            e.register_double(0x004b_5a80, |_, a| ret(a[0] + 1));
            let player_word = if is_player { HIT } else { 0x1234 };
            e.register_double(0x0089_f4e0, move |_, _| ret(player_word));
            e.register_double(0x008a_ce90, move |_, _| ret(u32::from(actor_test)));
            e.register_double(0x0040_8d60, |_, _| ret(SETTING));
            e.register_double(0x0063_2d40, |e, a| {
                for i in 0..0x1c {
                    let word = e.mem.u32(CONTACT + 4 * i);
                    e.mem.set_u32(a[0] + 4 * i, word);
                }
                Ret::default()
            });
            e.mem.set_u32(0x00ff_9100, 0x00ff_9200);
            e.mem.set_u32(0x00ff_9200 + 0xd4, 0x00ff_9104);
            e.register_double(0x00ff_9104, nothing);
            e.register_double(0x004a_3a40, |_, _| ret(0x00ff_9100));
            e.register_double(0x00aa_13e0, |_, _| ret(BLOCK + 0x500));
            e.register_double(0x00a5_ecb0, |_, a| ret(a[0] + 0x10));
            e.register_double(0x0062_4b10, nothing);
            e.register_double(0x0043_fa80, nothing);
            e.register_double(0x0043_6aa0, |_, a| ret(a[0] + 0x30));
            e.register_double(0x0045_8620, nothing);
            e.register_double(0x0044_0460, nothing);
            e.register_double(0x0041_4430, |_, a| ret(a[0]));
            e.register_double(0x004b_29b0, |_, _| ret(0x3a3a));
            e.register_double(0x0045_8e20, nothing);
            e.register_double(0x0091_85e0, |_, _| ret(0x99));
            e.register_double(0x0081_5410, nothing);
            let listener = BLOCK + 0x700;
            e.mem.set_u32(listener + 0x650, CASTER);
            vec![listener, CONTACT]
        })
        .run()
        .assert_same();
}
