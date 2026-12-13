//! The telekinesis listener, the contact handler, the Havok array headers and the memory router
//! allocation (`magic::telekinesis`) against their translations.
//!
//! Every callee the group reaches by address is a stand-in; the list node helpers are the
//! leaves family's, so it is named where they run. The contact world is the translation's own
//! test world, with the case choosing the branches.

use super::ret;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::magic::{self, telekinesis, telekinesis_effect as tk};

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
        .family_with_doubles(&magic::MAGIC)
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

// ---- TelekinesisEffect (`magic::telekinesis_effect`) ----

const REFERENCE: u32 = 0x58;
const THROW: u32 = 0x5c;
const FIRST_UPDATE: u32 = 0x5d;
const PLAYER: u32 = 0x011d_ea3c;
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const CONTROLS: u32 = 0x011d_ea0c;
const SLOT_POSITION: u32 = 0x1f4;
const POSITION_FN: u32 = 0x0ef5_0000;
const SLOT_44: u32 = 0x44;
const COPY_DATA_FN: u32 = 0x0ef5_0010;
const ACTOR_SLOT_2C_FN: u32 = 0x0ef5_0020;
const PROCESS_SLOT_FN: u32 = 0x0ef5_0030;
const HIT_C4_FN: u32 = 0x0ef5_0050;
const HIT_DELETE_FN: u32 = 0x0ef5_0060;
const NODE_FN: u32 = 0x0ef5_0070;

fn quiet(e: &mut Engine, callees: &[u32]) {
    for &callee in callees {
        e.register(callee, |_, _| Ret::default());
    }
}

/// The globals mapped, the player (0x700 bytes) in place, its grab object, the settings with
/// values at +4, and every non-family callee a stand-in.
fn world(e: &mut Engine) {
    super::base_effect(e);
    // The listener constructor now runs for real: its proxy lookup answers nothing.
    e.register_double(0x004a_e750, |_, _| 0u32.into_ret());
    for page in [
        0x011d_e000,
        0x011d_1000,
        0x0101_f000,
        0x0101_2000,
        0x0102_2000,
        0x011f_4000,
    ] {
        e.map(page, 0x1000);
    }
    let player = e.mem.alloc(0x700);
    e.set_global(PLAYER, player);
    e.set_global(SAVE_LOAD_GAME, 0x4444u32);
    e.set_global(CONTROLS, 0x4500u32);
    let grab = e.mem.alloc(0x20);
    e.mem.set_u32(player + 0x634, grab);
    e.mem.set_u32(grab + 0x18, 0x4600);
    e.mem.set_u32(player + 0x644, 12.0f32.to_bits());
    for setting in [
        0x011d_17e8u32,
        0x011d_1cf4,
        0x011d_1a3c,
        0x011d_1cac,
        0x011d_1d24,
        0x011d_15e0,
        0x011d_18fc,
    ] {
        e.mem.set_f32(setting + 4, 2.0);
    }
    e.set_global::<f32>(0x0101_ffa0, 0.5);
    e.set_global::<f32>(0x0102_2958, 64.0);
    e.set_global::<f32>(0x0101_2054, -1.0);
    e.register(0x0040_3e20, |_, a| (a[0] + 4).into_ret());
    e.register(0x0070_3390, |_, _| 0u32.into_ret());
    e.register(0x0082_5c00, |_, _| 0x6800u32.into_ret());
    e.register(0x0040_3e80, |_, _| 0u32.into_ret());
    e.register(0x0058_6150, |_, _| 0u32.into_ret());
    e.register(0x0040_3ea0, |_, _| 0x21u32.into_ret());
    e.register(0x0040_3e60, |_, _| 0u32.into_ret());
    e.register(0x004a_e750, |_, a| (a[0] + 0x10).into_ret());
    e.register(0x00c9_c540, |_, _| Ret::default());
    e.register(0x006c_1da0, |_, _| Ret::default());
    e.register(0x006c_1dd0, |_, _| Ret::default());
    // The sound handle the effect destructor checks and destroys: always invalid.
    e.register(0x00ad_8ce0, |_, _| 0u32.into_ret());
    e.register(0x0048_3710, |_, _| Ret::default());
    e.register(0x0096_11e0, |e, a| e.mem.u32(a[0] + 0x18).into_ret());
    e.register(0x004b_5a80, |_, a| a[0].into_ret());
    e.register(0x0087_7720, |_, _| 0x4700u32.into_ret());
    e.register(0x00a2_4660, |_, a| u32::from(a[1] == 4).into_ret());
    e.register(0x008d_6f30, |_, a| (a[0] + 0x40).into_ret());
    e.register(0x0045_43c0, |_, a| (a[0] + 0x80).into_ret());
    e.register(0x0049_5460, |_, _| 4.0f64.into_ret());
    e.register(0x0040_1170, |_, _| 0x10u32.into_ret());
    e.register(0x004b_5260, |_, _| 0x4800u32.into_ret());
    e.register(0x006f_a820, |_, _| 0x4900u32.into_ret());
    e.register(0x0043_b4f0, |_, a| (a[1] + 1).into_ret());
    e.register(0x0043_b4d0, |e, a| e.mem.u32(a[0]).into_ret());
    e.register(0x0065_3270, |_, _| 0x5500u32.into_ret());
    e.register(0x0089_f4e0, |_, a| (a[0] + 0x100).into_ret());
    e.register(0x0045_43c0, |_, a| (a[0] + 0x80).into_ret());
    e.register(0x00ec_6f20, |_, _| Ret::default());
    quiet(
        e,
        &[
            POSITION_FN,
            COPY_DATA_FN,
            ACTOR_SLOT_2C_FN,
            PROCESS_SLOT_FN,
            0x0082_bbe0,
            0x0082_c000,
            0x0082_c660,
            0x0082_c810,
            0x0080_2d90,
            0x0080_2db0,
            0x0080_2dd0,
            0x0082_cd10,
            0x0063_3c90,
            0x0066_b0d0,
            0x0045_cec0,
            0x0040_1000,
            0x0040_1030,
            0x0080_4210,
            0x007d_f1d0,
            0x0040_7820,
            0x0070_3390,
            0x0097_3fd0,
            0x0097_4a50,
            0x008d_f040,
            0x0085_7a10,
            0x0085_7aa0,
            0x0085_79b0,
            0x0085_79e0,
            0x0048_39c0,
            0x00ec_43fb,
            0x0080_7ac0,
            0x00b4_dec0,
            0x0096_1280,
            0x0095_f930,
            0x008a_ff80,
            0x0045_8620,
            0x0043_9ef0,
            0x0043_9180,
            0x00a5_9660,
            0x0043_9f50,
            0x0045_bb20,
            0x004a_3e00,
            0x005d_bf20,
            0x0062_7920,
            0x0081_82d0,
            0x0043_0830,
            0x00aa_13e0,
            0x0081_f580,
            0x0096_0520,
        ],
    );
    let hit = e.mem.alloc(0x6c);
    let hit_vtable = e.mem.alloc(0x100);
    e.mem.set_u32(hit_vtable, HIT_DELETE_FN);
    e.mem.set_u32(hit_vtable + 0xc4, HIT_C4_FN);
    e.mem.set_u32(hit, hit_vtable);
    e.register_double(0x00aa_13e0, move |_, _| hit.into_ret());
    e.register(HIT_C4_FN, |_, _| 1u32.into_ret());
    e.register(HIT_DELETE_FN, |_, _| Ret::default());
    e.call_log = Some(vec![]);
}

/// A telekinesis effect at a fresh block, with the world's reference at +0x58.
fn effect(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0x60);
    let reference = e.mem.alloc(0x100);
    let vtable = e.mem.alloc(0x200);
    e.mem.set_u32(vtable + SLOT_POSITION, POSITION_FN);
    e.mem.set_u32(vtable + 0x1d0, NODE_FN);
    e.register(NODE_FN, |_, _| 0x5300u32.into_ret());
    e.mem.set_u32(reference, vtable);
    e.mem.set_u32(reference + 0x20, 0x5000);
    e.mem.set_u32(this + REFERENCE, reference);
    e.mem.set_u32(this + 0x28, 0x5100);
    this
}

#[test]
fn copy_data_forwards() {
    Diff::new(entry!(0x0082_a650, tk::tk_copy_data(Ptr, Ptr)))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[])
        .setup(|e, _| {
            world(e);
            vec![e.mem.alloc(0x60), e.mem.alloc(0x60)]
        })
        .run()
        .assert_same();
}

#[test]
fn object_word_getters() {
    Diff::new(entry!(0x0082_aee0, tk::tk_object_word_18(Ptr) -> u32))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            let object = e.mem.alloc(0x20);
            e.mem.set_u32(object + 0x18, 0x4600);
            if c.word(0) != 0 {
                e.register(0x004a_e750, |_, _| 0u32.into_ret());
            }
            vec![object]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_aeb0, tk::tk_object_word_18_passed(Ptr) -> u32))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[])
        .setup(|e, _| {
            world(e);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
}

#[test]
fn constructor_destructors_and_factory() {
    Diff::new(entry!(
        0x0082_a460,
        tk::tk_construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .family_with_doubles(&magic::MAGIC)
    .goes_by_address(&[0x0068_15c0, 0x0082_56d0])
    .inputs(&[
        Input::Word,
        Input::Of(&[super::BASE_SPELL]),
        Input::Of(&[super::BASE_EFFECT]),
    ])
    .setup(|e, c| {
        world(e);
        let this = e.mem.alloc(0x60);
        for i in 0..24 {
            e.mem.set_u32(this + 4 * i, 0xcccc_cccc);
        }
        let effect = e.mem.alloc(0x4c);
        vec![this, c.word(0), c.word(1), effect]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0082_a540, tk::tk_destroy(Ptr)))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[])
        .setup(|e, _| {
            world(e);
            vec![e.mem.alloc(0x60)]
        })
        .run()
        .assert_same();
    for words in [&[0u32][..], &[1], &[3]] {
        Diff::new(entry!(0x0082_a510, tk::tk_deleting_destructor(Ptr, u32) -> Ptr))
            .family_with_doubles(&magic::MAGIC)
            .inputs(&[Input::Of(words)])
            .setup(|e, c| {
                world(e);
                vec![e.mem.alloc(0x60), c.word(0)]
            })
            .run()
            .assert_same();
    }
    Diff::new(entry!(0x0082_b110, tk::tk_make(u32, u32, u32) -> u32))
        .family_with_doubles(&magic::MAGIC)
        .goes_by_address(&[0x0068_15c0, 0x0082_56d0])
        .inputs(&[
            Input::Word,
            Input::Of(&[super::BASE_SPELL]),
            Input::Of(&[super::BASE_EFFECT]),
        ])
        .setup(|e, c| {
            world(e);
            e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
            vec![c.word(0), c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_makes_a_new_effect_and_fills_it() {
    Diff::new(entry!(0x0082_a5a0, tk::tk_copy(Ptr) -> u32))
        .family_with_doubles(&magic::MAGIC)
        .goes_by_address(&[0x0068_15c0, 0x0082_56d0])
        .inputs(&[])
        .setup(|e, _| {
            world(e);
            e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
            let this = e.mem.alloc(0x60);
            let vtable = e.mem.alloc(0x50);
            e.mem.set_u32(vtable + SLOT_44, COPY_DATA_FN);
            e.mem.set_u32(this, vtable);
            e.mem.set_u32(this + 0x28, 0xa);
            e.mem.set_u32(this + 8, super::BASE_SPELL);
            e.mem.set_u32(this + 0xc, super::BASE_EFFECT);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn start_takes_the_interface_reference() {
    for reference in [true, false] {
        Diff::new(entry!(0x0082_a670, tk::tk_start(Ptr)))
            .family_with_doubles(&magic::MAGIC)
            .family(&leaf::LEAVES)
            .inputs(&[])
            .setup(move |e, _| {
                world(e);
                let real = e.mem.alloc(0x100);
                let real_vtable = e.mem.alloc(0x200);
                e.mem.set_u32(real_vtable + SLOT_POSITION, POSITION_FN);
                e.mem.set_u32(real_vtable + 0x1d0, 0x0ef5_0040);
                e.register(0x0ef5_0040, |_, _| 0u32.into_ret());
                e.mem.set_u32(real, real_vtable);
                if reference {
                    e.register_double(0x0070_3390, move |_, _| real.into_ret());
                }
                let this = effect(e);
                e.mem.set_u8(this + FIRST_UPDATE, 1);
                e.mem.set_u32(this + REFERENCE, 0x99);
                vec![this]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn create_spring_with_and_without_an_object() {
    // One bit per branch: 1 no reference, 2 no caster, 4 form type 0x1b, 8 no node,
    // 16 no collision object, 32 the kind is 5, 64 the kind is 3, 128 0047c850 true,
    // 256 a hit shader (its slot +0xc4 false: deleted), 512 that slot true (added).
    let words: &'static [u32] = &[0, 1, 2, 4, 8, 16, 32, 64, 128, 256, 768, 896, 928];
    Diff::new(entry!(0x0082_a6a0, tk::tk_create_spring(Ptr)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(words)])
        .setup(|e, c| {
            world(e);
            let word = c.word(0);
            let this = effect(e);
            if word & 1 != 0 {
                e.mem.set_u32(this + REFERENCE, 0);
            }
            if word & 2 != 0 {
                e.mem.set_u32(this + 0x28, 0);
            }
            e.register_double(0x0040_1170, move |_, _| {
                (if word & 4 != 0 { 0x1b } else { 0x10 }).into_ret()
            });
            e.register_double(NODE_FN, move |_, _| {
                (if word & 8 != 0 { 0 } else { 0x5300 }).into_ret()
            });
            e.register_double(0x004b_5260, move |_, _| {
                (if word & 16 != 0 { 0 } else { 0x4800 }).into_ret()
            });
            // 0043b4f0 hands out a model word whose 0043b4d0 is 4 or 5: 4 passes on the
            // first check, 5 only on the second, 3 on neither.
            let kind = if word & 64 != 0 {
                3
            } else if word & 32 != 0 {
                5
            } else {
                4
            };
            let kind_word = e.mem.alloc(4);
            e.mem.set_u32(kind_word, kind);
            e.register_double(0x0043_b4f0, move |_, _| kind_word.into_ret());
            e.register_double(0x0047_c850, move |_, _| {
                u32::from(word & 128 != 0).into_ret()
            });
            e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
            if word & 256 != 0 {
                e.register(0x007d_f1d0, |_, _| 0x4600u32.into_ret());
                e.register(0x0040_7820, |_, _| 0x4700u32.into_ret());
                e.register(0x0081_f580, |_, a| a[0].into_ret());
                e.register_double(HIT_C4_FN, move |_, _| u32::from(word & 512 != 0).into_ret());
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn small_helpers() {
    Diff::new(entry!(0x0082_aa90, tk::tk_player_slot_634(Ptr) -> u32))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[])
        .setup(|e, _| {
            world(e);
            let object = e.mem.alloc(0x700);
            vec![object]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_aa50, tk::tk_offset_to_object(Ptr, u32)))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[])
        .setup(|e, _| {
            world(e);
            vec![e.mem.alloc(0x20), e.mem.alloc(0xc)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_aab0, tk::tk_store_player_float(Ptr, f32)))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Word, Input::F32])
        .setup(|e, c| {
            world(e);
            let object = e.mem.alloc(0x700);
            vec![object, c.f32(1).to_bits()]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_af20, tk::tk_word_63c(Ptr) -> u32))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            let object = e.mem.alloc(0x700);
            e.mem.set_u32(object + 0x63c, c.word(0));
            vec![object]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_af40, tk::tk_float_644(Ptr) -> f32))
        .family_with_doubles(&magic::MAGIC)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            let object = e.mem.alloc(0x700);
            e.mem.set_u32(object + 0x644, c.word(0));
            vec![object]
        })
        .run()
        .assert_same();
}

#[test]
fn update_follows_the_controls_and_the_countdown() {
    // Bits: 1 the process type is 3, 2 the caster's and player's process words agree (both
    // 0x1234), 4 control 4 is down, 8 control 6 is down, 16 the velocity starts at 10.
    let words: &'static [u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 23, 31];
    Diff::new(entry!(0x0082_aad0, tk::tk_update(Ptr, f32)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(words), Input::F32])
        .setup(|e, c| {
            world(e);
            let word = c.word(0);
            let this = effect(e);
            let player: u32 = e.global(PLAYER);
            e.mem
                .set_u32(player + 0x63c, if word & 1 != 0 { 3 } else { 0 });
            e.mem.set_u32(this + REFERENCE, player + 0x100);
            // The word-18 chain reads grab+0x28: 004ae750 answers grab+0x10 and 009611e0
            // +0x18, so the grab object gets one there.
            let grab = e.mem.alloc(0x40);
            e.mem.set_u32(grab + 0x28, 0x4600);
            e.mem.set_u32(player + 0x634, grab);
            // The caster's slot +0x2c answers the player, so the two process words agree
            // when 004543c0 is the test's one answer, and the process type (+0x63c) decides
            // whether the effect is dispelled.
            let caster = e.mem.alloc(0x40);
            let caster_vtable = e.mem.alloc(0x40);
            e.mem.set_u32(caster, caster_vtable);
            e.mem.set_u32(caster_vtable + 0x2c, ACTOR_SLOT_2C_FN);
            e.register(ACTOR_SLOT_2C_FN, |e, _| e.global::<u32>(PLAYER).into_ret());
            e.mem.set_u32(this + 0x28, caster);
            if word & 2 != 0 {
                e.register(0x0045_43c0, |_, _| 0x1234u32.into_ret());
            }
            // Controls 4 and 6 follow the case word, so every branch of the move velocity runs.
            e.register_double(0x00a2_4660, move |_, a| {
                let down = match a[1] {
                    4 => word & 4 != 0,
                    6 => word & 8 != 0,
                    _ => false,
                };
                u32::from(down).into_ret()
            });
            e.mem.set_u32(
                this + 0x54,
                if word & 16 != 0 { 10.0f32.to_bits() } else { 0 },
            );
            vec![this, c.f32(1).to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn finish_lets_go_and_ends_the_hit_effect() {
    let words: &'static [u32] = &[0, 1, 2, 3];
    Diff::new(entry!(0x0082_af60, tk::tk_finish(Ptr)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(words)])
        .setup(|e, c| {
            world(e);
            let this = effect(e);
            e.mem.set_u8(this + THROW, u8::from(c.word(0) & 1 != 0));
            if c.word(0) & 2 != 0 {
                e.register(0x004a_e750, |_, _| 0u32.into_ret());
            }
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_afa0, tk::tk_let_go(Ptr)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(words)])
        .setup(|e, c| {
            world(e);
            let this = effect(e);
            e.mem.set_u8(this + THROW, u8::from(c.word(0) & 1 != 0));
            if c.word(0) & 2 != 0 {
                e.register(0x004a_e750, |_, _| 0u32.into_ret());
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn save_load_and_finish_init() {
    let setup = |e: &mut Engine, _c: &engine_core::typed::diff::Case| {
        world(e);
        let this = effect(e);
        e.mem.set_u32(this + 0x50, 0x1111_2222);
        vec![this, 9]
    };
    Diff::new(entry!(0x0082_b190, tk::tk_get_save_size(Ptr, u32) -> u16))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[])
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_b200, tk::tk_save_game(Ptr, u32)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[])
        .setup(setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_b290, tk::tk_load_game(Ptr, u32)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[])
        .setup(setup)
        .run()
        .assert_same();
    for id in [0u32, 1] {
        Diff::new(entry!(0x0082_b300, tk::tk_finish_init_load_game(Ptr, u32)))
            .family_with_doubles(&magic::MAGIC)
            .inputs(&[])
            .setup(move |e, _| {
                world(e);
                let this = effect(e);
                e.mem.set_u32(this + REFERENCE, id);
                vec![this, 9]
            })
            .run()
            .assert_same();
    }
}
