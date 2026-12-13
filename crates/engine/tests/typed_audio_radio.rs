//! The differential tests of the radio family (`engine_typed::audio::radio`): the functions of
//! `fallout/audio/falloutradio.cpp` against their translations. Each test builds the statics and
//! objects it needs in the engine's memory and stubs the game functions outside the family.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::audio;

const STATICS: u32 = 0x011d_d000;
const STATION_LIST: u32 = 0x011d_d554;
const RECEIVER_LIST: u32 = 0x011d_d58c;
const DISCOVERED_LIST: u32 = 0x011d_d59c;
const CURRENT_PIPBOY_STATION: u32 = 0x011d_d42c;
const LOST_PIPBOY_STATION: u32 = 0x011d_d430;
const PIPBOY_RADIO_ON: u32 = 0x011d_d434;
const SHUTTING_DOWN: u32 = 0x011d_d436;
const QUEUED_STATE: u32 = 0x011d_d438;
const RADIO_STATE: u32 = 0x011d_d43c;
const PIPBOY_HANDLE_5BC: u32 = 0x011d_d5bc;
const PIPBOY_HANDLE_638: u32 = 0x011d_d638;

/// The `StationState` fields, at their offsets in a station's state.
const STATE_CONVO: u32 = 0x00;
const STATE_NEXT_CONVO: u32 = 0x04;
const STATE_ITEM_START: u32 = 0x08;
const STATE_ITEM_DURATION: u32 = 0x0c;
const STATE_POWER: u32 = 0x10;
const STATE_FLAGS: u32 = 0x14;
const STATE_USERS: u32 = 0x18;

/// The external functions the file calls, each with a benign default.
const PLAIN: &[u32] = &[
    0x0040_1000, // operator new
    0x0040_1030, // operator delete
    0x0040_1170, // form type
    0x0040_37b0, // string construct
    0x0040_37d0, // string destroy
    0x0040_3df0, // setting text
    0x0040_3e20, // setting float address
    0x0040_6d00, // format
    0x0040_6d30, // copy bounded
    0x0040_6d50, // append bounded
    0x0040_7840, // sound source cast
    0x0041_81e0, // actor voice type
    0x0041_8900, // sound handle assign
    0x0041_a250, // sound handle construct
    0x0043_9ef0, // vector subtract
    0x0043_b9d0, // string find last
    0x0043_d4d0, // setting value address
    0x0044_1110, // response location
    0x0044_a670, // list count
    0x0045_38a0, // enter critical section
    0x0045_38c0, // leave critical section
    0x0045_3a70, // audio instance
    0x0045_7990, // vector length
    0x0046_0140, // response list
    0x0046_ffb0, // list destructor
    0x0047_0470, // list clear
    0x0048_12f0, // string find
    0x0048_39c0, // form lookup
    0x0048_3710, // sound handle destructor
    0x004c_69f0, // setting string
    0x004d_d150, // volume curve
    0x004f_15a0, // sound set flag
    0x004f_d3c0, // radio station form
    0x004f_f1a0, // stations in range
    0x0051_1370, // form set broadcast
    0x0051_1840, // sound file name
    0x0055_3b90, // sound form byte
    0x0055_d520, // reference name
    0x0056_b190, // station value
    0x0056_b1d0, // station value
    0x0056_b210, // reference value
    0x0057_5d70, // reference worldspace
    0x0057_9200, // topic info test
    0x005a_a680, // pending enabled
    0x005a_e3d0, // list add head
    0x005f_65d0, // list contains
    0x0061_a2d0, // get topic
    0x0061_f170, // run result
    0x0063_2d20, // state call
    0x0063_d040, // audio time
    0x0063_9b40, // topic info speaker
    0x0063_f7b0, // list remove head
    0x0070_0270, // response list test
    0x0070_5210, // show subtitle
    0x0070_52f0, // show message
    0x0070_5e80, // loading menu visible
    0x0072_6c60, // node set item
    0x0077_5380, // hud show
    0x0079_8450, // conversation delete
    0x0082_4060, // state value
    0x0082_5c00, // timer time
    0x0083_b830, // conversation constructor
    0x0083_b850, // conversation construct
    0x0083_b9a0, // first item
    0x0083_b9f0, // next item
    0x0083_c270, // conversation save
    0x0083_c330, // conversation load
    0x0083_c420, // conversation call
    0x0083_c470, // precache sounds
    0x0083_c7b0, // first response
    0x0083_c7e0, // next response
    0x0083_c820, // current response
    0x0086_48a0, // buffer read form
    0x0086_48e0, // buffer read form id
    0x0086_4980, // buffer read
    0x0086_49a0, // buffer read string
    0x0086_4a60, // buffer count
    0x0086_5df0, // save form id
    0x0086_5e50, // save data
    0x0086_5e70, // save string
    0x0086_5f20, // save start sized
    0x0086_5ff0, // save sized
    0x0090_5330, // list remove
    0x0096_11e0, // response parent
    0x0096_a2d0, // list constructor
    0x00ad_7480, // audio sound by file
    0x00ad_7550, // audio sound by name
    0x00ad_78e0, // audio listener position
    0x00ad_8830, // sound handle play
    0x00ad_8930, // sound is playing
    0x00ad_88b0, // sound pause
    0x00ad_88f0, // sound handle stop
    0x00ad_89e0, // sound set volume
    0x00ad_8b30, // sound duration
    0x00ad_8b60, // sound set position
    0x00ad_8be0, // sound set min max
    0x00ad_8ce0, // sound is valid
    0x00ad_8d10, // sound handle release
    0x00ad_8e60, // sound set completion
    0x00ad_8fd0, // sound set synch start
    0x00c3_ce60, // task base construct
    0x00c3_cea0, // task destructor call
    0x00ec_43fb, // RTTI cast
    0x00ec_62c0, // _ftol2_sse
    0x00ec_7750, // strstr
    0x00ec_782f, // vector constructor
    0x00ec_bc80, // double to float
    0x00fd_f0c8, // import
    0x00fd_f0d0, // set event
    0x00fd_f1c8, // wait for single object
    0x00fd_f458, // co initialize
    0x00fd_f46c, // co create instance
    0x005b_5e40, // log
    0x00af_df20, // file open
    0x00af_f240, // file close
    0x00af_fc60, // file exists
    0x00b0_0260, // file find
    0x0089_05f0, // file usable
    0x00c8_0130, // thread sync
    0x00c8_0240, // thread sync
    0x009f_9c60, // media type
    0x009f_9c70, // media type
    0x009f_9d30, // media type
    0x009f_ddf0, // stream base
    0x0040_4d30, // stream valid
    0x00aa_6430, // thread setup
    0x00aa_6550, // thread setup
    0x00aa_6560, // thread setup
    0x00aa_63c0, // free
    0x00ec_5fce, // vector deleting destructor
    0x0040_fca0, // sleep
    0x0082_f760, // thread start
    0x00ad_79f0, // master volume
    0x00ad_7ab0, // audio volume
    0x00ad_7ae0, // audio volume
    0x004d_d130, // power
    0x0096_98a0, // player object
    0x0059_5600, // combat test
    0x0067_33e0, // process location
    0x0099_2d90, // combat manager
    0x0070_27b0, // pause test
    0x0059_7990, // media object play
    0x0059_5cb0, // media object start
    0x004f_35b0, // region list lookup
    0x0059_1a40, // reference file name
    0x0044_fae0, // file name buffer
];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn quiet(e: &mut Engine, addrs: &[u32]) {
    for &a in addrs {
        e.register(a, |_, _| Ret::default());
    }
}

fn answer(e: &mut Engine, address: u32, eax: u32) {
    e.register_double(address, move |_, _| Ret {
        eax,
        ..Ret::default()
    });
}

/// Every page of the radio's statics and of the constants the file reads.
fn globals(e: &mut Engine) {
    for page in [
        0x0101_2000u32,
        0x0101_6000,
        0x0101_7000,
        0x0101_f000,
        0x0102_9000,
        0x0102_d000,
        0x0103_2000,
        0x0103_c000,
        0x0104_f000,
        0x0106_e000,
        0x0107_c000,
        0x0118_3000,
        0x0118_6000,
        0x011a_1000,
        0x011c_3000,
        0x011d_2000,
        0x011d_4000,
        0x011d_9000,
        0x011d_c000,
        0x011d_d000,
        0x011d_e000,
        0x011f_4000,
        0x011f_6000,
        0x0120_2000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_f64(0x0101_7a40, 100.0);
}

/// The statics, the pages and the file's external callees as no-ops.
fn world(e: &mut Engine) {
    globals(e);
    for &address in PLAIN {
        e.register(address, |_, _| Ret::default());
    }
    e.register(0x0096_a2d0, |e, a| {
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        Ret::default()
    });
    e.register(0x004f_f1a0, |e, a| {
        if a[1] != 0 {
            e.mem.set_u32(a[1], 0);
            e.mem.set_u32(a[1] + 4, 0);
        }
        Ret::default()
    });
}

/// A list at `head` (item +0, next +4) holding `items`.
fn node_words(e: &mut Engine, head: u32, items: &[u32]) {
    let mut node = head;
    for (i, &item) in items.iter().enumerate() {
        e.mem.set_u32(node, item);
        if i + 1 < items.len() {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        } else {
            e.mem.set_u32(node + 4, 0);
        }
    }
}

/// A `StationState` object (0x20 bytes, alone) with the given flags.
fn state(e: &mut Engine, flags: u32) -> u32 {
    let at = e.mem.alloc(0x20);
    e.mem.set_u32(at + STATE_FLAGS, flags);
    at
}

/// A station (0x24 bytes) whose reference is `reference` and whose state flags are `flags`.
fn station(e: &mut Engine, reference: u32, flags: u32) -> u32 {
    let at = e.mem.alloc(0x24);
    e.mem.set_u32(at, reference);
    e.mem.set_u32(at + 4 + STATE_FLAGS, flags);
    at
}

#[test]
fn radio_00832010() {
    Diff::new(entry!(0x00832010, audio::radio::fallout_radio_shutdown()))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00832160() {
    Diff::new(entry!(0x00832160, audio::radio::fn_00832160(Ptr, u32) -> Ptr))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            let this = e.mem.alloc(0x30);
            e.mem.set_u32(this + 4, 0);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00832190() {
    Diff::new(entry!(0x00832190, audio::radio::fn_00832190(Ptr, u32) -> Ptr))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            let this = e.mem.alloc(0x20);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_008321c0() {
    Diff::new(entry!(0x008321c0, audio::radio::fn_008321c0(Ptr)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            let this = e.mem.alloc(0x30);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_008321e0() {
    Diff::new(entry!(0x008321e0, audio::radio::fn_008321e0(Ptr)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            let this = e.mem.alloc(0x20);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00832240() {
    Diff::new(entry!(0x00832240, audio::radio::fn_00832240(u32, u32) -> bool))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x5000]), Input::Flag])
        .setup(|e, c| {
            world(e);
            // The Pip-Boy radio off, or shutting down, returns at once.
            e.mem.set_u8(PIPBOY_RADIO_ON, 0);
            e.mem.set_u8(SHUTTING_DOWN, u8::from(c.word(1) != 0));
            vec![c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00832420() {
    Diff::new(entry!(0x00832420, audio::radio::fn_00832420(Ptr) -> bool))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 0x100, 0x101, 0xffff_ffff])])
        .setup(|e, c| {
            world(e);
            vec![state(e, c.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00832440() {
    Diff::new(entry!(0x00832440, audio::radio::fn_00832440(Ptr, u8)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 0xffff_ffff]), Input::Flag])
        .setup(|e, c| {
            world(e);
            vec![state(e, c.word(0)), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00832490() {
    Diff::new(entry!(0x00832490, audio::radio::fn_00832490(Ptr, u8)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x100, 0xffff_ffff]), Input::Flag])
        .setup(|e, c| {
            world(e);
            vec![state(e, c.word(0)), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_008324e0() {
    Diff::new(entry!(
        0x008324e0,
        audio::radio::fallout_radio_pipboy_radio_enable(u32) -> u8
    ))
    .family_with_doubles(&audio::AUDIO)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .ignore_calls(&[0x0083_0ad0])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(PIPBOY_RADIO_ON, 0);
        e.mem.set_u8(0x011d_d437, 0);
        e.mem.set_u8(SHUTTING_DOWN, u8::from(c.word(0) == 0));
        vec![c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn radio_008325a0() {
    Diff::new(entry!(0x008325a0, audio::radio::fn_008325a0(u8)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 0x1234_5678])])
        .setup(|e, c| {
            world(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_008325b0() {
    Diff::new(entry!(0x008325b0, audio::radio::fn_008325b0(u32, u8)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1]), Input::Flag])
        .setup(|e, c| {
            world(e);
            e.mem.set_u8(SHUTTING_DOWN, u8::from(c.word(1) != 0));
            let radio = e.mem.alloc(0x30);
            if c.word(0) != 0 {
                e.mem.set_u32(radio + 0x20, 0x6000);
            }
            vec![radio, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_008327d0() {
    Diff::new(entry!(0x008327d0, audio::radio::fn_008327d0(Ptr) -> Ptr))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            let this = e.mem.alloc(0x20);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00832830() {
    Diff::new(entry!(0x00832830, audio::radio::fn_00832830(u32) -> u32))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x6000, 0x6001])])
        .setup(|e, c| {
            world(e);
            let reference = e.mem.alloc(0x30);
            e.mem.set_u32(reference + 0x20, 0x6000);
            let first = station(e, reference, 0);
            let second = station(e, reference, 0);
            node_words(e, STATION_LIST, &[first, second]);
            e.mem.set_u8(SHUTTING_DOWN, u8::from(c.word(0) == 0));
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00832930() {
    Diff::new(entry!(
        0x00832930,
        audio::radio::fallout_radio_get_active_receiver(u32) -> u32
    ))
    .family_with_doubles(&audio::AUDIO)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 0x5001, 0x5002])])
    .setup(|e, c| {
        world(e);
        let first = e.mem.alloc(0x20);
        let second = e.mem.alloc(0x20);
        e.mem.set_u32(first, 0x5001);
        e.mem.set_u32(second, 0x5002);
        node_words(e, RECEIVER_LIST, &[first, second]);
        vec![c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn radio_008329a0() {
    Diff::new(entry!(
        0x008329a0,
        audio::radio::fallout_radio_clear_inactive_receivers(u8)
    ))
    .family_with_doubles(&audio::AUDIO)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        let silent = e.mem.alloc(0x20);
        let playing = e.mem.alloc(0x20);
        e.mem.set_u8(playing + 0x1c, 1);
        node_words(e, RECEIVER_LIST, &[playing, silent]);
        let st = station(e, 0, 0);
        node_words(e, STATION_LIST, &[st]);
        // The receiver list's removal drops the item it is given.
        e.register(0x0090_5330, |e, a| {
            if a[0] == RECEIVER_LIST {
                let node = e.mem.u32(a[0] + 4);
                if node != 0 {
                    e.mem.set_u32(node, 0);
                    e.mem.set_u32(a[0] + 4, 0);
                } else {
                    e.mem.set_u32(a[0], 0);
                }
            }
            Ret::default()
        });
        vec![c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn radio_00832ad0() {
    Diff::new(entry!(0x00832ad0, audio::radio::fallout_radio_update(u8) -> bool))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            e.mem.set_u8(SHUTTING_DOWN, 1);
            e.mem.set_u32(QUEUED_STATE, 2);
            e.mem.set_u32(RADIO_STATE, 1);
            e.mem.set_u32(0x011d_d424, 100);
            answer(e, 0x0082_5c00, 400);
            let interval = e.mem.alloc(4);
            e.mem.set_u32(interval, 200);
            answer(e, 0x0043_d4d0, interval);
            answer(e, 0x0070_5e80, 0);
            answer(e, 0x0046_16c0, 0x7700);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00832c40() {
    Diff::new(entry!(0x00832c40, audio::radio::fn_00832c40()))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(QUEUED_STATE, 0x12);
            if c.word(0) != 0 {
                let st = station(e, 0, 0);
                e.mem.set_u32(CURRENT_PIPBOY_STATION, st);
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00832c80() {
    Diff::new(entry!(0x00832c80, audio::radio::fn_00832c80()))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            e.mem.set_u32(QUEUED_STATE, 0x12);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00832cb0() {
    Diff::new(entry!(0x00832cb0, audio::radio::fn_00832cb0(u32, u32) -> u32))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            world(e);
            if c.word(0) == 0 {
                return vec![0, 0];
            }
            let block = e.mem.alloc(0x24);
            answer(e, 0x0040_1000, block);
            answer(e, 0x0040_1170, 0x16);
            answer(e, 0x0045_3a70, 0x900);
            answer(e, 0x0063_d040, 50_000);
            answer(e, 0x0094_4460, 1000);
            let form = object_with_vtable(e, 0x10, 0x00c1_0000);
            quiet(e, &[0x00c1_00b4]);
            let reference = e.mem.alloc(0x30);
            e.mem.set_u32(reference + 0x20, form);
            vec![reference, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00833040() {
    Diff::new(entry!(0x00833040, audio::radio::fn_00833040(Ptr) -> bool))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x20, 0x21, 0xffff_ffff])])
        .setup(|e, c| {
            world(e);
            vec![state(e, c.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00833060() {
    Diff::new(entry!(0x00833060, audio::radio::fn_00833060(Ptr, u8)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 2, 0xffff_ffff]), Input::Flag])
        .setup(|e, c| {
            world(e);
            vec![state(e, c.word(0)), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_008330b0() {
    Diff::new(entry!(0x008330b0, audio::radio::fn_008330b0(Ptr, u8)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x10, 0xffff_ffff]), Input::Flag])
        .setup(|e, c| {
            world(e);
            vec![state(e, c.word(0)), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00833100() {
    Diff::new(entry!(0x00833100, audio::radio::fn_00833100(Ptr, u8)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x20, 0xffff_ffff]), Input::Flag])
        .setup(|e, c| {
            world(e);
            vec![state(e, c.word(0)), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00833150() {
    Diff::new(entry!(0x00833150, audio::radio::fn_00833150(Ptr) -> Ptr))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            let this = e.mem.alloc(0x24);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00833170() {
    Diff::new(entry!(0x00833170, audio::radio::fn_00833170(Ptr) -> Ptr))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            let this = e.mem.alloc(0x24);
            e.mem.write(this, &[0xcd; 0x24]);
            vec![this]
        })
        .run()
        .assert_same();
}

// The station's power and the flag setters' words.
const STATE_TARGET_POWER: u32 = 0x11;

#[test]
fn radio_008331c0() {
    Diff::new(entry!(
        0x008331c0,
        audio::radio::fallout_radio_pipboy_update(u32)
    ))
    .family_with_doubles(&audio::AUDIO)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        let st = station(e, 0x4000, 0);
        e.mem.set_u32(CURRENT_PIPBOY_STATION, st);
        e.mem
            .set_u32(st + 4, if c.word(0) != 0 { 0x7000 } else { 0 });
        e.mem.set_u8(st + 4 + STATE_POWER, 50);
        vec![c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn radio_00833bc0() {
    Diff::new(entry!(0x00833bc0, audio::radio::fn_00833bc0(Ptr) -> bool))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 4, 0x14, 0xffff_ffff])])
        .setup(|e, c| {
            world(e);
            vec![state(e, c.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00833be0() {
    Diff::new(entry!(0x00833be0, audio::radio::fn_00833be0(Ptr) -> bool))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x10, 0x14, 0xffff_ffff])])
        .setup(|e, c| {
            world(e);
            vec![state(e, c.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00833c00() {
    Diff::new(entry!(0x00833c00, audio::radio::fn_00833c00(Ptr) -> bool))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x80, 0x84, 0xffff_ffff])])
        .setup(|e, c| {
            world(e);
            vec![state(e, c.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00833c20() {
    Diff::new(entry!(0x00833c20, audio::radio::fn_00833c20(Ptr) -> u32))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x42, 0xff])])
        .setup(|e, c| {
            world(e);
            let at = state(e, 0);
            e.mem.set_u8(at + STATE_POWER, c.word(0) as u8);
            vec![at]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00833c40() {
    Diff::new(entry!(0x00833c40, audio::radio::fn_00833c40(Ptr, u8)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 8, 0xffff_ffff]), Input::Flag])
        .setup(|e, c| {
            world(e);
            vec![state(e, c.word(0)), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00833c90() {
    Diff::new(entry!(0x00833c90, audio::radio::fn_00833c90(Ptr, u8)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x40, 0xffff_ffff]), Input::Flag])
        .setup(|e, c| {
            world(e);
            vec![state(e, c.word(0)), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00833ce0() {
    Diff::new(entry!(0x00833ce0, audio::radio::fn_00833ce0() -> u8))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x5a, 0x1ff])])
        .setup(|e, c| {
            world(e);
            e.mem.set_u8(0x011d_d437, c.word(0) as u8);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00833cf0() {
    Diff::new(entry!(0x00833cf0, audio::radio::fn_00833cf0() -> u8))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x207, 0xffff_ffff])])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(0x011d_cfa4, c.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00833d00() {
    Diff::new(entry!(
        0x00833d00,
        audio::radio::fallout_radio_update_stations(u8)
    ))
    .family_with_doubles(&audio::AUDIO)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(SHUTTING_DOWN, u8::from(c.word(0) == 0));
        e.mem.set_u8(0x011a_179c, 1);
        let signal = e.mem.alloc(4);
        e.mem.set_f32(signal, 0.5);
        answer(e, 0x0040_3e20, signal);
        if c.word(0) != 0 {
            // One station, whose reference is in range at 150 with a station
            // range of 200: ratio 0.75 over the falloff 0.5 loses 50 power.
            let reference = e.mem.alloc(0x30);
            let st = station(e, reference, 0);
            node_words(e, STATION_LIST, &[st]);
            e.register_double(0x004f_f1a0, move |e, a| {
                if a[1] != 0 {
                    e.mem.set_u32(a[1], reference);
                    e.mem.set_u32(a[1] + 4, 0);
                }
                if a[2] != 0 {
                    e.mem.set_u32(a[2], 150.0f32.to_bits());
                    e.mem.set_u32(a[2] + 4, 0);
                }
                Ret::default()
            });
            e.register(0x0056_b190, |_, _| Ret {
                st0: 200.0,
                ..Ret::default()
            });
        }
        vec![c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn radio_00834210() {
    Diff::new(entry!(0x00834210, audio::radio::fn_00834210(Ptr, u8)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 4, 0xffff_ffff]), Input::Flag])
        .setup(|e, c| {
            world(e);
            vec![state(e, c.word(0)), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00834260() {
    Diff::new(entry!(0x00834260, audio::radio::fn_00834260(u32)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let st = if c.word(0) == 0 {
                0
            } else {
                let reference = e.mem.alloc(0x30);
                let st = station(e, reference, 0);
                if c.word(0) == 2 {
                    e.mem.set_u32(CURRENT_PIPBOY_STATION, st);
                }
                st
            };
            vec![st]
        })
        .run()
        .assert_same();
}

/// An object whose vtable slots are `base + slot`.
fn object_with_vtable(e: &mut Engine, size: u32, base: u32) -> u32 {
    let object = e.mem.alloc(size);
    let vtable = e.mem.alloc(0x400);
    e.mem.set_u32(object, vtable);
    for slot in (0..0x400).step_by(4) {
        e.mem.set_u32(vtable + slot, base + slot);
    }
    object
}

#[test]
fn radio_00835650() {
    Diff::new(entry!(0x00835650, audio::radio::fn_00835650(Ptr) -> bool))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, c| {
            world(e);
            vec![state(e, c.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00835670() {
    Diff::new(entry!(0x00835670, audio::radio::fn_00835670(Ptr) -> bool))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 8, 0x12, 0xffff_ffff])])
        .setup(|e, c| {
            world(e);
            vec![state(e, c.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00835690() {
    Diff::new(entry!(0x00835690, audio::radio::fn_00835690(Ptr, u8)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x80, 0xffff_ffff]), Input::Flag])
        .setup(|e, c| {
            world(e);
            vec![state(e, c.word(0)), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_008356e0() {
    Diff::new(entry!(0x008356e0, audio::radio::fn_008356e0(u32, u32) -> u32))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x6000]), Input::Of(&[0, 0x4000])])
        .setup(|e, c| {
            world(e);
            let reference = e.mem.alloc(0x30);
            e.mem.set_u32(reference + 0x20, c.word(1));
            vec![c.word(0), reference]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_008357e0() {
    Diff::new(entry!(0x008357e0, audio::radio::fn_008357e0(u32, u8)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1]), Input::Flag])
        .setup(|e, c| {
            world(e);
            let object = if c.word(0) == 0 { 0 } else { e.mem.alloc(0x20) };
            vec![object, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00835810() {
    Diff::new(entry!(
        0x00835810,
        audio::radio::fallout_radio_enable_npc_radio(u32, u32)
    ))
    .family_with_doubles(&audio::AUDIO)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1]), Input::Flag])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(SHUTTING_DOWN, c.word(1) as u8);
        let radio = e.mem.alloc(0x30);
        if c.word(0) != 0 {
            e.mem.set_u32(radio + 0x20, 0x6000);
        }
        let reference = e.mem.alloc(0x30);
        e.mem.set_u32(reference + 0x20, 0x6000);
        vec![radio, reference]
    })
    .run()
    .assert_same();
}

#[test]
fn radio_00835980() {
    Diff::new(entry!(
        0x00835980,
        audio::radio::fallout_radio_disable_npc_radio(u32)
    ))
    .family_with_doubles(&audio::AUDIO)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        let actor = object_with_vtable(e, 0x10, 0x00c1_0000);
        answer(e, 0x00c1_0100, c.word(0));
        if c.word(0) != 0 {
            let receiver = e.mem.alloc(0x20);
            e.mem.set_u32(receiver, actor);
            e.mem.set_u8(receiver + 0x1c, 1);
            node_words(e, RECEIVER_LIST, &[receiver]);
        }
        vec![actor]
    })
    .run()
    .assert_same();
}

#[test]
fn radio_008359e0() {
    Diff::new(entry!(0x008359e0, audio::radio::fn_008359e0(u32, u32)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            world(e);
            e.mem.set_u8(SHUTTING_DOWN, c.word(0) as u8);
            let reference = e.mem.alloc(0x30);
            e.mem.set_u32(reference + 0x20, 0x6000);
            vec![reference, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00835b90() {
    Diff::new(entry!(0x00835b90, audio::radio::fn_00835b90(u32) -> u8))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let reference = e.mem.alloc(0x30);
            e.mem.set_u32(reference + 0x20, 0x6000);
            if c.word(0) != 0 {
                let st = station(e, reference, 0x20);
                node_words(e, STATION_LIST, &[st]);
            }
            e.mem.set_u8(SHUTTING_DOWN, u8::from(c.word(0) == 0));
            vec![reference]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00835be0() {
    Diff::new(entry!(
        0x00835be0,
        audio::radio::fallout_radio_start_radio_conversation(u32, u32)
    ))
    .family_with_doubles(&audio::AUDIO)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 0x8080])])
    .setup(|e, c| {
        world(e);
        let reference = e.mem.alloc(0x30);
        e.mem.set_u32(reference + 0x20, 0x6000);
        e.mem.set_u8(SHUTTING_DOWN, u8::from(c.word(0) == 0));
        if c.word(0) == 2 {
            let st = station(e, reference, 0);
            node_words(e, STATION_LIST, &[st]);
        }
        vec![reference, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn radio_00835f10() {
    Diff::new(entry!(0x00835f10, audio::radio::fn_00835f10(Ptr, u32)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            let receiver = e.mem.alloc(0x20);
            e.mem.set_u32(receiver, 0x5100);
            e.mem.set_u32(receiver + 0x1c, 0x0101_0101);
            vec![receiver, 0x8000]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00835f80() {
    Diff::new(entry!(0x00835f80, audio::radio::fn_00835f80(Ptr, u32)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            let receiver = e.mem.alloc(0x20);
            vec![receiver, 0x8000]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00835fe0() {
    Diff::new(entry!(0x00835fe0, audio::radio::fn_00835fe0(Ptr, u32)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x500])])
        .setup(|e, c| {
            world(e);
            let receiver = e.mem.alloc(0x20);
            e.mem.set_u32(receiver, c.word(0));
            vec![receiver, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00836030() {
    Diff::new(entry!(0x00836030, audio::radio::fn_00836030(Ptr)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let st = e.mem.alloc(0x20);
            match c.word(0) {
                1 => {
                    e.mem.set_u32(st + STATE_CONVO, 0x7000);
                    e.mem.set_u32(st + STATE_NEXT_CONVO, 0x7100);
                }
                2 => {
                    e.mem.set_u32(st + STATE_CONVO, 0x7000);
                    e.mem.set_u32(st + STATE_NEXT_CONVO, 0x7000);
                }
                _ => {}
            }
            vec![st]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00836110() {
    Diff::new(entry!(0x00836110, audio::radio::fn_00836110(Ptr, u32)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            world(e);
            let st = e.mem.alloc(0x20);
            e.mem.set_u32(st + STATE_ITEM_START, 100);
            e.mem.set_i32(st + STATE_ITEM_DURATION, c.word(0) as i32);
            if c.word(0) != 0 {
                e.mem.set_u32(st + STATE_CONVO, 0x7000);
            }
            let receiver = e.mem.alloc(0x20);
            e.mem.set_u32(receiver, 0x5100);
            e.mem.set_u32(st + STATE_USERS, receiver);
            e.mem.set_u32(st + STATE_USERS + 4, 0);
            vec![st, 0x8000]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00836240() {
    Diff::new(entry!(0x00836240, audio::radio::fn_00836240(Ptr, u32)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let st = e.mem.alloc(0x20);
            let n = c.word(0);
            answer(e, 0x0086_4a60, n);
            e.register_double(0x0086_4980, move |e, a| {
                if n == 2 && a[2] == 1 {
                    e.mem.set_u8(a[1], 1);
                }
                Ret::default()
            });
            e.register(0x0086_48e0, |e, a| {
                e.mem.set_u32(a[1], 0x1234);
                Ret::default()
            });
            answer(e, 0x0040_1000, 0x9000);
            answer(e, 0x0083_b830, 0x9004);
            vec![st, 0x8000]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_008363a0() {
    Diff::new(entry!(0x008363a0, audio::radio::fn_008363a0(Ptr, u32)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            let st = e.mem.alloc(0x20);
            e.mem.set_u32(st, 0x0c0c);
            let kept = e.mem.alloc(0x20);
            e.mem.set_u32(kept, 0x77);
            let lost = e.mem.alloc(0x20);
            let head = st + STATE_USERS;
            node_words(e, head, &[kept, lost]);
            e.register(0x0090_5330, |e, a| {
                let after = e.mem.u32(a[1] + 4);
                e.mem.set_u32(a[0] + 4, after);
                Ret::default()
            });
            vec![st, 9]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00836470() {
    Diff::new(entry!(0x00836470, audio::radio::fn_00836470(Ptr, u32)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let st = e.mem.alloc(0x20);
            e.mem.set_u32(st + STATE_ITEM_START, 200);
            e.mem.set_i32(st + STATE_ITEM_DURATION, c.word(0) as i32);
            answer(e, 0x0063_d040, 500);
            if c.word(0) == 2 {
                let radio = e.mem.alloc(0x30);
                let form = e.mem.alloc(8);
                e.mem.set_u32(radio + 0x20, form);
                let receiver = e.mem.alloc(0x20);
                e.mem.set_u32(receiver, radio);
                e.mem.set_u32(st + STATE_USERS, receiver);
                e.mem.set_u32(st + STATE_USERS + 4, 0);
            }
            vec![st, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00836600() {
    Diff::new(entry!(0x00836600, audio::radio::fn_00836600(Ptr, u32)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            let st = station(e, 0x5000, 0);
            vec![st, 0x8000]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00836630() {
    Diff::new(entry!(0x00836630, audio::radio::fn_00836630(Ptr, u32)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            let st = station(e, 0x5000, 0);
            vec![st, 0x8000]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00836660() {
    Diff::new(entry!(0x00836660, audio::radio::fn_00836660(Ptr, u32)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            let st = station(e, 0x5000, 0);
            vec![st, 9]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_008366c0() {
    Diff::new(entry!(0x008366c0, audio::radio::fn_008366c0(Ptr, u32)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            let st = station(e, 0x5000, 0);
            answer(e, 0x0063_d040, 500);
            vec![st, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_008366e0() {
    Diff::new(entry!(0x008366e0, audio::radio::fn_008366e0(u32)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            let pipboy_station = e.mem.alloc(0x30);
            let form = e.mem.alloc(0x30);
            e.mem.set_u32(pipboy_station, form);
            e.set_global(CURRENT_PIPBOY_STATION, pipboy_station);
            vec![0x8000]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_008368b0() {
    Diff::new(entry!(
        0x008368b0,
        audio::radio::fallout_radio_load_game(u32)
    ))
    .family_with_doubles(&audio::AUDIO)
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        world(e);
        let buffer = object_with_vtable(e, 0x10, 0x00c2_0000);
        answer(e, 0x00c2_0000, 9);
        vec![buffer]
    })
    .run()
    .assert_same();
}

#[test]
fn radio_00836af0() {
    Diff::new(entry!(
        0x00836af0,
        audio::radio::fallout_radio_init_load_game(u32)
    ))
    .family_with_doubles(&audio::AUDIO)
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        world(e);
        let buffer = object_with_vtable(e, 0x10, 0x00c2_0000);
        answer(e, 0x00c2_0000, 9);
        vec![buffer]
    })
    .run()
    .assert_same();
}

#[test]
fn radio_00836e20() {
    Diff::new(entry!(
        0x00836e20,
        audio::radio::fallout_radio_finish_load_game(u32)
    ))
    .family_with_doubles(&audio::AUDIO)
    .family(&leaf::LEAVES)
    .ignore_calls(&[0x0083_0ad0])
    .setup(|e, _| {
        world(e);
        vec![0]
    })
    .run()
    .assert_same();
}

#[test]
fn radio_00836ef0() {
    Diff::new(entry!(0x00836ef0, audio::radio::fallout_radio_revert()))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00837060() {
    Diff::new(entry!(0x00837060, audio::radio::fn_00837060(u32, u32) -> bool))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 0x8080])])
        .setup(|e, c| {
            world(e);
            let reference = e.mem.alloc(0x30);
            let st = station(e, reference, 0);
            if c.word(0) != 0 {
                let old = e.mem.alloc(0xc);
                let next = e.mem.alloc(0xc);
                e.mem.set_u32(st + 4, old);
                e.mem.set_u32(st + 8, next);
            }
            if c.word(0) != 0 {
                let queue = object_with_vtable(e, 0x10, 0x00c1_0000);
                e.mem.set_u32(0x0120_2d98, queue);
                quiet(e, &[0x00c1_0048]);
            }
            vec![st, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00837250() {
    Diff::new(entry!(0x00837250, audio::radio::fn_00837250(Ptr, u32) -> Ptr))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            let task = e.mem.alloc(0x38);
            vec![task, 0x5150]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_00837280() {
    Diff::new(entry!(0x00837280, audio::radio::fn_00837280(Ptr) -> u8))
        .family(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .setup(|_, _| vec![0])
        .run()
        .assert_same();
}

#[test]
fn radio_00837290() {
    Diff::new(entry!(
        0x00837290,
        audio::radio::radio_conv_task_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family_with_doubles(&audio::AUDIO)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        let task = e.mem.alloc(0x38);
        vec![task, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn radio_008372c0() {
    Diff::new(entry!(0x008372c0, audio::radio::fn_008372c0(Ptr)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            let task = e.mem.alloc(0x38);
            vec![task]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_008372e0() {
    Diff::new(entry!(0x008372e0, audio::radio::radio_conv_task_run(Ptr)))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let task = e.mem.alloc(0x38);
            match c.word(0) {
                0 => {}
                1 => {
                    let st = station(e, 0x4000, 0);
                    e.mem.set_u32(task + 0x30, st);
                }
                _ => {
                    let st = station(e, 0x4000, 0);
                    e.mem.set_u32(st + 8, 0x7100);
                    e.mem.set_u32(task + 0x30, st);
                }
            }
            vec![task]
        })
        .run()
        .assert_same();
}

#[test]
fn radio_008373a0() {
    Diff::new(entry!(
        0x008373a0,
        audio::radio::radio_conv_task_get_description(Ptr, u32, u32) -> bool
    ))
    .setup(|e, _| {
        world(e);
        vec![0, 0x500, 0x40]
    })
    .run()
    .assert_same();
}

#[test]
fn radio_008373d0() {
    Diff::new(entry!(0x008373d0, audio::radio::fn_008373d0(Ptr) -> Ptr))
        .family_with_doubles(&audio::AUDIO)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            let list = e.mem.alloc(8);
            e.mem.write(list, &[0xcd; 8]);
            vec![list]
        })
        .run()
        .assert_same();
}
