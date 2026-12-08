//! `MobileObject`'s dialogue part (`engine_typed::ai::mobile_object_dialogue`) against its
//! translations: the update with the voice, the end of a conversation, `StopCurrentDialogue` and
//! the small getters, the two starts of a conversation package, the radius test, the topic infos
//! said once a day, the sound callbacks, the say-to callback's finish with the list counts, the
//! talking activator's step, `GetActualHeading` and `bhkCharacterController::GetCurrentState`.
//!
//! The world: an actor (its own vtable of stand-in slots answering the object's word for each),
//! its process (the same), the player and the exe's constants; each test adds what its functions
//! read and picks the branches with a variant word whose bits set the stand-ins' answers. Every
//! callee outside the AI, leaf, AI query and game update families is a stand-in answering the
//! variant's word; the radius test runs the points' difference and the length test by address.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf::LEAVES;
use engine_typed::ai::{mobile_object_dialogue as dialogue, AI};
use engine_typed::ai_queries::AI_QUERIES;
use engine_typed::game_update::GAME_UPDATE;

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The stand-ins' answers: a count, then address and word pairs.
const ANSWERS: u32 = 0x0300_0000;
/// Where the said-once removal's stand-in finds the record it unlinks from.
const RECORD_AT: u32 = ANSWERS + 0x1ff0;

const PLAYER: u32 = 0x011d_ea3c;
const SPEAKING_ACTOR: u32 = 0x011e_0548;
const GAME_DAY: u32 = 0x011a_39c4;
const GAME_MONTH: u32 = 0x011e_0360;
const GAME_YEAR: u32 = 0x011e_035c;
const GAME_HOUR: u32 = 0x011e_0358;
const HEADING_ROOT: u32 = 0x0126_7e64;
const SHOW_DIALOGUE: u32 = 0x011f_122d;
/// The answer keys of the heading's casts (not exe addresses).
const ROOT_KEY: u32 = 1;
const ENTRY_KEY: u32 = 2;
/// The text the heading's entry cast matches.
const MATCH_TEXT: u32 = 0x0500_0000;
const SNAN: u32 = 0x7f80_0001;

/// The other families' typed functions these call, which go by address here (each family's own
/// tests run them).
const BY_ADDRESS: &[u32] = &[
    0x0040_1000,
    0x0043_fcd0,
    0x00ec_43fb,
    0x0040_1030,
    0x0040_3550,
    0x0040_36b0,
    0x0041_8900,
    0x0041_a250,
    0x0042_26e0,
    0x0042_e130,
    0x0042_ed70,
    0x0042_edb0,
    0x0042_ef20,
    0x0042_efe0,
    0x0044_1110,
    0x0043_d4d0,
    0x0046_0140,
    0x0048_3710,
    0x0062_0b80,
    0x0065_3270,
    0x0068_38b0,
    0x0047_c850,
    0x0048_39c0,
    0x0067_0fc0,
    0x0067_1d30,
    0x0067_1e10,
    0x0067_2dd0,
    0x0067_2fc0,
    0x0067_a1b0,
    0x0067_a690,
    0x0067_efd0,
    0x0067_ff70,
    0x0068_00b0,
    0x0068_0110,
    0x004b_5470,
    0x007d_6bb0,
    0x0082_5c00,
    0x00a5_9c60,
    0x00a5_c570,
    0x006f_a820,
    0x0043_9ef0,
];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ret_f(bits: u32) -> Ret {
    Ret {
        st0: f64::from(f32::from_bits(bits)),
        ..Ret::default()
    }
}

/// The word set for the callee at `addr` (0 by default).
fn answer(e: &Engine, addr: u32) -> u32 {
    let n = e.mem.u32(ANSWERS);
    (0..n)
        .find(|i| e.mem.u32(ANSWERS + 4 + 8 * i) == addr)
        .map_or(0, |i| e.mem.u32(ANSWERS + 8 + 8 * i))
}

fn set_answer(e: &mut Engine, addr: u32, word: u32) {
    let n = e.mem.u32(ANSWERS);
    let i = (0..n)
        .find(|i| e.mem.u32(ANSWERS + 4 + 8 * i) == addr)
        .unwrap_or_else(|| {
            e.mem.set_u32(ANSWERS, n + 1);
            n
        });
    e.mem.set_u32(ANSWERS + 4 + 8 * i, addr);
    e.mem.set_u32(ANSWERS + 8 + 8 * i, word);
}

fn stand<const A: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret(answer(e, A))
}

fn stand_float<const A: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret_f(answer(e, A))
}

/// A slot's stand-in: the object's word for it.
fn slot<const S: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(a[0]);
    ret(e.mem.u32(vt + VT_SLOTS + S))
}

fn slot_float<const S: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(a[0]);
    ret_f(e.mem.u32(vt + VT_SLOTS + S))
}

/// The process's sound handle (slot 0x48c): three words written to the handle it is given.
fn sound_handle(e: &mut Engine, a: &[u32]) -> Ret {
    for i in 0..3 {
        e.mem.set_u32(a[1] + 4 * i, 0x51 + i);
    }
    ret(a[1])
}

/// `operator new`: a fresh block, or none for the size the world says fails.
fn operator_new(e: &mut Engine, a: &[u32]) -> Ret {
    if answer(e, 0x0040_1000) == a[0] {
        return ret(0);
    }
    let block = e.mem.alloc(a[0]);
    ret(block)
}

/// The cast of the heading's classes: the root's answer, or the entry's for its matching text.
fn cast_if(e: &mut Engine, a: &[u32]) -> Ret {
    if a[0] == HEADING_ROOT {
        ret(answer(e, ROOT_KEY))
    } else if a[1] == MATCH_TEXT {
        ret(answer(e, ENTRY_KEY))
    } else {
        ret(0)
    }
}

/// The said-once list's removal: the record's first node unlinked.
fn unlink(e: &mut Engine, _: &[u32]) -> Ret {
    let record = e.mem.u32(RECORD_AT);
    let head = e.mem.u32(record + 0xc);
    let next = e.mem.u32(head + 4);
    e.mem.set_u32(record + 0xc, next);
    ret(0)
}

/// An object with its own vtable of stand-in slots answering 0.
fn object(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(2 * VT_SLOTS);
    for at in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + at, VT_FN + at);
    }
    let o = e.mem.alloc(0x800);
    e.mem.set_u32(o, vt);
    o
}

/// The object's answer for a slot.
fn on(e: &mut Engine, object: u32, slot: u32, word: u32) {
    let vt = e.mem.u32(object);
    e.mem.set_u32(vt + VT_SLOTS + slot, word);
}

fn bit(v: u32, mask: u32) -> bool {
    v & mask != 0
}

/// What every test starts from.
struct Base {
    this: u32,
    process: u32,
    player: u32,
}

/// The stand-ins, the exe's pages and constants, an actor with its process and the player.
fn base(e: &mut Engine) -> Base {
    e.map(ANSWERS, 0x2000);
    for page in [
        0x0101_3000,
        0x0101_6000,
        0x0101_7000,
        0x0101_d000,
        0x0101_e000,
        0x0103_5000,
        0x011a_3000,
        0x011c_3000,
        0x011c_6000,
        0x011c_d000,
        0x011d_0000,
        0x011d_3000,
        0x011d_8000,
        0x011d_9000,
        0x011d_e000,
        0x011e_0000,
        0x011f_1000,
        0x011f_3000,
        0x011f_6000,
    ] {
        e.map(page, 0x1000);
    }
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x8 0x10 0x24 0x28 0x48 0x88 0x8c 0x9c 0xb4 0xfc 0x100 0x114 0x11c 0x128 0x12c 0x140
        0x144 0x178 0x1b8 0x1d0 0x1e0 0x1e4 0x1f4 0x214 0x22c 0x230 0x244 0x248 0x24c 0x268 0x27c 0x288
        0x2d0 0x2d8 0x2ec 0x2f4 0x2f8 0x300 0x30c 0x310 0x318 0x374 0x494 0x624 0x634 0x644 0x650
        0x674 0x710 0x714 0x744 0x748 0x74c 0x750);
    e.register(VT_FN + 0x284, slot_float::<0x284>);
    e.register(VT_FN + 0x2bc, slot_float::<0x2bc>);
    e.register(VT_FN + 0x48c, sound_handle);
    macro_rules! stands {
        ($($a:literal)*) => { $( e.register($a, stand::<$a>); )* };
    }
    stands!(0x005e_3fa0 0x00ad_73b0 0x00ad_8830 0x00ad_9060 0x00ad_bfd0 0x0040_48e0 0x0054_baf0
        0x00ad_8ce0 0x009e_f530 0x009e_e040 0x008d_80e0 0x0090_6050 0x0049_8910 0x0096_d470
        0x0085_a2e0 0x0057_bd40 0x0057_ad20 0x005d_43c0 0x0057_9200 0x0061_f170 0x005a_c750
        0x0057_4900 0x0051_6bf0 0x0083_b850 0x0083_b9a0 0x009e_dd80 0x0082_6b40
        0x0082_6b90 0x0067_f030 0x0067_f3c0 0x0067_0b30 0x007b_3fa0 0x0098_4f60
        0x0057_bd60 0x0049_bf10 0x0047_a520 0x004b_c4a0 0x005b_7470 0x0065_3cf0 0x0070_5210
        0x0083_c820 0x008d_d860 0x0061_f440 0x0083_c850 0x008c_dd90 0x0070_3150
        0x0055_d520 0x00ec_623a 0x0096_7730 0x005e_3fc0 0x0043_fcd0 0x00ec_43fb
        0x0040_1030 0x0040_3550 0x0040_36b0 0x0041_8900 0x0041_a250 0x0042_26e0 0x0042_e130
        0x0042_ed70 0x0042_edb0 0x0042_ef20 0x0042_efe0 0x0044_1110 0x0046_0140
        0x0048_3710 0x0062_0b80 0x0068_38b0 0x0047_c850 0x0048_39c0 0x0067_0fc0 0x0067_1d30
        0x0067_1e10 0x0067_2dd0 0x0067_2fc0 0x0067_a1b0 0x0067_a690 0x0067_efd0 0x0067_ff70
        0x0068_00b0 0x0068_0110 0x007d_6bb0 0x0082_5c00 0x00a5_9c60 0x00a5_c570 0x006f_a820);
    e.register(0x0057_23b0, stand_float::<0x0057_23b0>);
    // An integer setting's value: the word after the setting.
    e.register(0x0043_d4d0, |_, a| ret(a[0] + 4));
    e.register(0x004d_50e0, stand_float::<0x004d_50e0>);
    e.register(0x004b_1480, |_, a| ret_f(a[0]));
    e.register(0x0040_1000, operator_new);
    e.register(0x0065_3270, cast_if);
    e.register(0x0090_5330, unlink);
    e.register(0x0044_dee0, |e, a| {
        e.mem.set_u32(a[0], 0);
        ret(a[0])
    });
    e.register(0x0061_e760, |e, a| {
        let head = answer(e, 0x0061_e760);
        e.mem.set_u32(a[1], head);
        ret(0)
    });
    // `ProcessLists`' change list already holds the reference.
    e.register(0x005f_65d0, |_, _| ret(1));
    // The exe's constants: the radius band, its height and margin, the hours of a day, the
    // face's divisor, the milliseconds, the activator's floor, the package floats, the settings.
    e.mem.set_f64(0x0101_db88, 30.0);
    e.mem.set_f32(0x0101_e704, 128.0);
    e.mem.set_f32(0x0101_e340, 20.0);
    e.mem.set_f64(0x0103_5838, 23.0);
    e.mem.set_f64(0x0101_7a40, 100.0);
    e.mem.set_f64(0x0101_7b70, 1000.0);
    e.mem.set_f64(0x0101_6408, 0.01);
    e.mem.set_u32(0x0101_3ea4, SNAN);
    e.mem.set_f32(0x0101_7870, 1.0);
    e.mem.set_u32(0x0101_7868, SNAN);
    e.mem.set_f32(0x0101_7718, 0.25);
    e.mem.set_f32(0x0101_62c0, 0.75);
    e.mem.set_f32(0x011d_32c8, 0.3);
    e.mem.set_f32(0x011d_0af4, 6.0);
    e.mem.set_i32(0x011c_d37c, 1000);
    e.mem.set_u32(0x011f_6d98, 0x0777_0000);
    let this = object(e);
    let process = object(e);
    let player = object(e);
    e.mem.set_u32(this + 0x68, process);
    e.mem.set_u32(this + 0xc, 0x0001_2345);
    let vt = e.mem.u32(this);
    e.mem.set_u32(this + 0xa4, vt);
    e.mem.set_u32(PLAYER, player);
    Base {
        this,
        process,
        player,
    }
}

/// An actor with a process of its own.
fn actor(e: &mut Engine) -> u32 {
    let actor = object(e);
    let process = object(e);
    e.mem.set_u32(actor + 0x68, process);
    actor
}

/// A package of procedure type `kind`.
fn package(e: &mut Engine, kind: u8) -> u32 {
    let package = object(e);
    e.mem.set_u8(package + 0x20, kind);
    package
}

trait Common {
    fn common(self) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family(&AI)
            .family(&LEAVES)
            .family(&AI_QUERIES)
            .family(&GAME_UPDATE)
            .goes_by_address(BY_ADDRESS)
    }
}

/// The update's variants: 1 a save buffer, 2 speaking done, 4 the buffer's sound form, 8 a base
/// reference, 0x10 the sound file done, 0x20 the saved package a conversation's, 0x40 a parent
/// cell, 0x80 no process update, 0x100 a signalling NaN for the time.
const VOICE: &[u32] = &[
    0, 0x01, 0x03, 0x07, 0x0f, 0x13, 0x17, 0x33, 0x1bf, 0xc0, 0x3b,
];

#[test]
fn mobile_object_dialogue_voice_update() {
    Diff::new(entry!(
        0x0093_39a0,
        dialogue::voice_update(Ptr<_>, f32, Ptr<_>, u8)
    ))
    .common()
    .inputs(&[Input::Of(VOICE)])
    .setup(|e, case| {
        let v = case.word(0);
        let b = base(e);
        let acquired = package(e, if bit(v, 0x20) { 0x1c } else { 3 });
        on(e, b.process, 0x22c, acquired);
        let mut save_buffer = 0;
        if bit(v, 1) {
            save_buffer = e.mem.alloc(0x40);
            let sound_data = e.mem.alloc(0x10);
            e.mem.set_u32(sound_data, 0x5d);
            set_answer(e, 0x0046_0140, sound_data);
            e.mem.set_u32(save_buffer + 8, 0x8a);
            e.mem.set_u32(save_buffer + 0xc, 0x8c);
            e.mem.set_u32(save_buffer + 0x18, 0x98);
            if bit(v, 4) {
                let form = e.mem.alloc(0x10);
                e.mem.set_u32(form + 0xc, 0x777);
                e.mem.set_u32(save_buffer + 0x20, form);
            }
        }
        e.mem.set_u8(b.this + 0x7c, u8::from(bit(v, 2)));
        e.mem.set_u8(b.this + 0x7f, u8::from(bit(v, 0x10)));
        if bit(v, 8) {
            let reference = object(e);
            set_answer(e, 0x005e_3fa0, reference);
        }
        if bit(v, 0x40) {
            let cell = e.mem.alloc(0x10);
            e.mem.set_u32(b.this + 0x40, cell);
        }
        on(e, b.this, 0x284, 0.5f32.to_bits());
        set_answer(e, 0x00ad_9060, 0x4400);
        set_answer(e, 0x0040_48e0, 7);
        set_answer(e, 0x00ad_73b0, 0x4500);
        set_answer(e, 0x0044_1110, 0x4600);
        let seconds = if bit(v, 0x100) { SNAN } else { 0x3c88_8889 };
        vec![b.this, seconds, save_buffer, u32::from(bit(v, 0x80))]
    })
    .run()
    .assert_same();
}

/// The conversation end's variants: 1 a process, 2 a saved package, 4 it a conversation's, 8
/// its cast, 0x10 its sound playing, 0x20 the speakers characters, 0x40 the target in a
/// conversation package, 0x80 the starter's process without a saved package, 0x100 a talking
/// reference, 0x200 the data handler clearing, 0x400 the save/load game loading.
const END: &[u32] = &[
    0, 0x001, 0x003, 0x007, 0x00f, 0x01f, 0x03f, 0x07f, 0x0ff, 0x1ff, 0x3ff, 0x5ff, 0x17f, 0x0af,
];

/// The stop's variants: 1 a process, 2 its sound playing, 4 a say-to topic, 8 the topic without
/// a result, 0x10 an actor, 0x20 a 3D.
const STOP: &[u32] = &[0, 0x01, 0x03, 0x07, 0x0f, 0x13, 0x20, 0x30, 0x3f, 0x23];

#[test]
fn mobile_object_dialogue_conversation_end_and_stop() {
    Diff::new(entry!(0x0093_3d20, dialogue::end_conversation(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(END)])
        .setup(|e, case| {
            let v = case.word(0);
            let b = base(e);
            if !bit(v, 1) {
                e.mem.set_u32(b.this + 0x68, 0);
            }
            on(e, b.process, 0x674, 0x0066_0000);
            if bit(v, 2) {
                let saved = package(e, if bit(v, 4) { 0x1c } else { 5 });
                on(e, b.process, 0x22c, saved);
            }
            let conversation = object(e);
            if bit(v, 8) {
                set_answer(e, 0x00ec_43fb, conversation);
            }
            set_answer(e, 0x00ad_8ce0, u32::from(bit(v, 0x10)));
            let (starter, target) = (actor(e), actor(e));
            set_answer(e, 0x009e_e040, starter);
            set_answer(e, 0x008d_80e0, target);
            for speaker in [starter, target] {
                on(e, speaker, 0x100, u32::from(bit(v, 0x20)));
                on(e, speaker, 0x1e4, 0x0061_0000);
            }
            let starter_process = e.mem.u32(starter + 0x68);
            if !bit(v, 0x80) {
                on(e, starter_process, 0x22c, 0x0062_0000);
            }
            let target_process = e.mem.u32(target + 0x68);
            let target_package = package(e, if bit(v, 0x40) { 0x1c } else { 2 });
            on(e, target_process, 0x27c, target_package);
            if bit(v, 0x100) {
                set_answer(e, 0x0040_36b0, 0x0063_0000);
            }
            set_answer(e, 0x0042_26e0, u32::from(bit(v, 0x200)));
            set_answer(e, 0x0047_c850, u32::from(bit(v, 0x400)));
            vec![b.this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_4250, dialogue::stop_current_dialogue(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(STOP)])
        .setup(|e, case| {
            let v = case.word(0);
            let b = base(e);
            if !bit(v, 1) {
                e.mem.set_u32(b.this + 0x68, 0);
            }
            set_answer(e, 0x00ad_8ce0, u32::from(bit(v, 2)));
            if bit(v, 4) {
                set_answer(e, 0x0042_ed70, 0x0064_0000);
            }
            set_answer(e, 0x0057_9200, u32::from(bit(v, 8)));
            set_answer(e, 0x0057_4900, u32::from(bit(v, 0x10)));
            on(e, b.this, 0x1d0, if bit(v, 0x20) { 0x0065_0000 } else { 0 });
            set_answer(e, 0x0057_bd40, 0x0066_0000);
            set_answer(e, 0x005d_43c0, 0x0067_0000);
            vec![b.this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0093_4430,
        dialogue::say_to_topic_info(Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x0064_0000])])
    .setup(|e, case| {
        let b = base(e);
        set_answer(e, 0x005d_43c0, 0x0067_0000);
        set_answer(e, 0x0042_ed70, case.word(0));
        vec![b.this]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_4450,
        dialogue::process_request(Ptr<_>, Ptr<_>, u32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x0068_0000])])
    .setup(|e, case| {
        let b = base(e);
        vec![b.this, case.word(0), 0xdead, 0xbeef]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0093_58f0, dialogue::process_target(Ptr<_>) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 0x0069_0000])])
        .setup(|e, case| {
            let b = base(e);
            on(e, b.process, 0x128, case.word(0));
            vec![b.this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0093_4f90,
        dialogue::talking_activator_form(Ptr<_>, u32, Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x006a_0000])])
    .setup(|e, case| {
        let b = base(e);
        let activator = e.mem.alloc(0x40);
        e.mem.set_u32(activator + 0x20, 0x006b_0000);
        e.mem.set_u32(b.this + 0x6c, activator);
        set_answer(e, 0x0051_6bf0, case.word(0));
        let output = e.mem.alloc(4);
        vec![b.this, 0x1234, output]
    })
    .run()
    .assert_same();
}

/// The first start's variants: 1 and 2 the object's and the target's process levels not 0, 4
/// and 8 the target's movement mode (0, 4, 9 or 5), 0x10 an actor, 0x20 the target the player,
/// 0x40 the conversation valid, 0x80 a saved package, 0x100 the object's movement mode 4, 0x200
/// the mover notified, 0x400 no 0xc-byte blocks.
const START: &[u32] = &[
    0x040, 0x001, 0x002, 0x044, 0x048, 0x04c, 0x000, 0x050, 0x020, 0x0e0, 0x3d0, 0x440, 0x7c8,
];

/// The second start's variants: 1 and 2 the target (another actor, the player or the object),
/// 4 the conversation valid, 8 the source's flag 0x100000, 0x10 the source's move mode 0, 0x20
/// the target's slot 0x22c, 0x40 no 0xd0-byte block.
const PACKAGE_START: &[u32] = &[
    0, 0x04, 0x05, 0x06, 0x0c, 0x14, 0x24, 0x25, 0x26, 0x44, 0x3d,
];

#[test]
fn mobile_object_dialogue_conversation_starts() {
    Diff::new(entry!(
        0x0093_4fd0,
        dialogue::start_conversation(Ptr<_>, Ptr<_>, u32, u32, u32, u32, u8, u32, u32, u32) -> bool
    ))
    .common()
    // `MobileObject::GetCurrentProcessType` (`00931850`) reads the process's level (`0045cd60`) in
    // place.
    .ignore_calls(&[0x0045_cd60])
    .inputs(&[Input::Of(START)])
    .setup(|e, case| {
        let v = case.word(0);
        let b = base(e);
        let target = actor(e);
        e.mem.set_u32(b.process + 0x28, u32::from(bit(v, 1)));
        let target_process = e.mem.u32(target + 0x68);
        e.mem.set_u32(target_process + 0x28, u32::from(bit(v, 2)));
        on(e, target, 0x214, [0, 4, 9, 5][((v >> 2) & 3) as usize]);
        set_answer(e, 0x0057_4900, u32::from(bit(v, 0x10)));
        on(e, b.this, 0x300, 0x006c_0000);
        if bit(v, 0x20) {
            e.mem.set_u32(PLAYER, target);
        }
        set_answer(e, 0x0083_b850, 0x006d_0000);
        set_answer(e, 0x0083_b9a0, u32::from(bit(v, 0x40)));
        if bit(v, 0x80) {
            on(e, b.process, 0x22c, 0x006e_0000);
        }
        on(e, b.this, 0x214, if bit(v, 0x100) { 4 } else { 1 });
        if bit(v, 0x400) {
            set_answer(e, 0x0040_1000, 0xc);
        }
        let package = e.mem.alloc(0xd0);
        set_answer(e, 0x009e_dd80, package);
        set_answer(e, 0x0067_f030, 0x006f_0000);
        set_answer(e, 0x0067_ff70, 0x0070_0000);
        vec![
            b.this,
            target,
            1,
            2,
            3,
            4,
            u32::from(bit(v, 0x200)),
            0x0071_0000,
            5,
            6,
        ]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_5480,
        dialogue::start_package_dialogue(Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Of(PACKAGE_START)])
    .setup(|e, case| {
        let v = case.word(0);
        let b = base(e);
        let target = match v & 3 {
            1 => b.player,
            2 => b.this,
            _ => actor(e),
        };
        if target == b.player {
            let process = object(e);
            e.mem.set_u32(b.player + 0x68, process);
        }
        on(e, b.process, 0x128, target);
        set_answer(e, 0x0083_b850, 0x006d_0000);
        set_answer(e, 0x0083_b9a0, u32::from(bit(v, 4)));
        set_answer(e, 0x0067_a690, u32::from(bit(v, 8)));
        let source = package(e, 7);
        e.mem
            .set_u32(source + 0x34, if bit(v, 0x10) { 0 } else { 3 });
        e.mem.set_u32(source + 0x30, 0x0072_0000);
        on(e, target, 0x22c, u32::from(bit(v, 0x20)));
        if bit(v, 0x40) {
            set_answer(e, 0x0040_1000, 0xd0);
        }
        set_answer(e, 0x009e_dd80, 0x0073_0000);
        e.mem.set_u32(source + 0x1c, 2);
        set_answer(e, 0x0067_efd0, 1);
        set_answer(e, 0x0067_2dd0, 0x0074_0000);
        on(e, b.process, 0x27c, 0x0075_0000);
        vec![b.this, source]
    })
    .run()
    .assert_same();
}

/// The radius test's targets: the height in the band, below it, above it, on its low edge, a
/// NaN, on its high edge.
const HEIGHTS: &[u32] = &[0, 1, 2, 3, 4, 5];

#[test]
fn mobile_object_dialogue_within_radius() {
    Diff::new(entry!(
        0x0093_5820,
        dialogue::within_radius(Ptr<_>, Ptr<_>, f32, u8, u32) -> bool
    ))
    .common()
    .inputs(&[
        Input::Of(HEIGHTS),
        Input::Of(&[0x4120_0000, 0x40a0_0000, SNAN]),
        Input::Flag,
    ])
    .setup(|e, case| {
        let b = base(e);
        let position = e.mem.alloc(12);
        e.mem.set_f32(position, 100.0);
        e.mem.set_f32(position + 4, 200.0);
        e.mem.set_f32(position + 8, 50.0);
        on(e, b.this, 0x1f4, position);
        let target = e.mem.alloc(12);
        e.mem.set_f32(target, 103.0);
        e.mem.set_f32(target + 4, 204.0);
        let z = match case.word(0) {
            0 => 60.0f32.to_bits(),
            1 => 10.0f32.to_bits(),
            2 => 300.0f32.to_bits(),
            3 => 20.0f32.to_bits(),
            4 => SNAN,
            _ => 208.0f32.to_bits(),
        };
        e.mem.set_u32(target + 8, z);
        vec![b.this, target, case.word(1), case.word(2), 0x1234]
    })
    .run()
    .assert_same();
}

/// A said-once list of three records (the second of info 0x42; with `empty_first` the first
/// node's item null) with the hours `hours`, its record the answer of `0042efe0`.
fn said_once_list(e: &mut Engine, hours: [u32; 3], empty_first: bool) -> u32 {
    let record = e.mem.alloc(0x10);
    let mut next = 0;
    for (i, hour) in hours.into_iter().enumerate().rev() {
        let payload = e.mem.alloc(0xc);
        e.mem.set_u32(payload, 0x40 + i as u32);
        e.mem
            .set_u32(payload + 4, (3 + i as u32) | (2 << 9) | (5 << 13));
        e.mem.set_u32(payload + 8, hour);
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, payload);
        e.mem.set_u32(node + 4, next);
        next = node;
    }
    if empty_first {
        e.mem.set_u32(next, 0);
    }
    e.mem.set_u32(record + 0xc, next);
    e.mem.set_u32(RECORD_AT, record);
    set_answer(e, 0x0042_efe0, record);
    record
}

/// The expiry's game times: (day, month, year, hour).
const GAME_TIMES: &[[u32; 4]] = &[
    [0, 0, 0, 0],
    [0, 9, 0, 0x4120_0000],
    [9, 0, 0, 0x41a0_0000],
    [0, 0, 9, 0x4000_0000],
    [0, 0, 0, SNAN],
    [0, 0xff, 0, 0x4180_0000],
];

#[test]
fn mobile_object_dialogue_said_once() {
    Diff::new(entry!(0x0093_5920, dialogue::add_said_once(Ptr<_>, u32)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 4, 8, 0xd])])
        .setup(|e, case| {
            let v = case.word(0);
            let b = base(e);
            set_answer(e, 0x0057_4900, u32::from(bit(v, 1)));
            let reference = object(e);
            set_answer(e, 0x005e_3fa0, reference);
            if bit(v, 2) {
                set_answer(e, 0x0040_1000, 0xc);
            }
            e.mem.set_u32(GAME_DAY, 0x15);
            e.mem.set_u8(GAME_MONTH, if bit(v, 4) { 0xff } else { 3 });
            e.mem.set_u32(GAME_YEAR, 0x7d);
            e.mem
                .set_u32(GAME_HOUR, if bit(v, 8) { SNAN } else { 0x4110_0000 });
            vec![b.this, 0x0076_0000]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0093_5a10,
        dialogue::said_once_new(Ptr<_>, u32, u32, f32) -> u32
    ))
    .common()
    .inputs(&[Input::F32])
    .setup(|e, case| {
        base(e);
        let record = e.mem.alloc(0xc);
        vec![record, 0x0077_0000, 0x1234, case.f32(0).to_bits()]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_5a40,
        dialogue::said_once_holds(Ptr<_>, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Flag])
    .setup(|e, case| {
        let b = base(e);
        set_answer(e, 0x0057_4900, case.word(1));
        match case.word(0) {
            0 => {}
            1 => {
                said_once_list(e, [0; 3], false);
            }
            2 => {
                said_once_list(e, [0; 3], true);
            }
            3 => {
                let record = said_once_list(e, [0; 3], false);
                e.mem.set_u32(record + 0xc, 0);
            }
            _ => {
                let record = said_once_list(e, [0; 3], false);
                let second = e.mem.u32(e.mem.u32(record + 0xc) + 4);
                let payload = e.mem.u32(second);
                e.mem.set_u32(payload, 0x99);
            }
        }
        vec![b.this, 0x41]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0093_5ae0, dialogue::expire_said_once(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let b = base(e);
            let [day, month, year, hour] = GAME_TIMES[case.word(0) as usize];
            e.mem.set_u32(GAME_DAY, day);
            e.mem.set_u8(GAME_MONTH, month as u8);
            e.mem.set_u32(GAME_YEAR, year);
            e.mem.set_u32(GAME_HOUR, hour);
            match case.word(1) {
                0 => {
                    said_once_list(e, [0x41a0_0000, 0x40a0_0000, SNAN], false);
                }
                1 => {
                    said_once_list(e, [0x4188_0000, 0x4100_0000, 0x4170_0000], false);
                }
                _ => {
                    said_once_list(e, [0; 3], true);
                }
            }
            vec![b.this]
        })
        .run()
        .assert_same();
}

/// The callbacks' variants: 1 the form found, 2 an actor (slot 0xfc), 4 talking to the player
/// (the voice's end: a speaking actor), 8 a current package (the voice's end: an actor),
/// 0x10 the package a conversation's (the voice's end: a controller), 0x20 the talk sequence
/// on it, 0x40 the setting not restored, 0x80 the setting a signalling NaN.
const CALLBACKS: &[u32] = &[
    0, 0x01, 0x03, 0x07, 0x0f, 0x1f, 0x3b, 0x3f, 0x7f, 0xbf, 0x47,
];

/// A callback's actor, found by its form id 0x1234 when `v` says.
fn callback_world(e: &mut Engine, v: u32) -> Base {
    let b = base(e);
    if bit(v, 1) {
        set_answer(e, 0x0048_39c0, b.this);
    }
    on(e, b.this, 0xfc, u32::from(bit(v, 2)));
    b
}

#[test]
fn mobile_object_dialogue_sound_callbacks() {
    Diff::new(entry!(0x0093_5cc0, dialogue::sound_done_callback(u32)))
        .common()
        .inputs(&[Input::Of(CALLBACKS)])
        .setup(|e, case| {
            let v = case.word(0);
            let b = callback_world(e, v);
            e.mem.set_u8(b.this + 0x7d, u8::from(bit(v, 4)));
            if bit(v, 8) {
                let package = package(e, if bit(v, 0x10) { 0x1c } else { 1 });
                on(e, b.process, 0x27c, package);
            }
            vec![0x1234]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_5d90, dialogue::voice_done_callback(u32, u8)))
        .common()
        .inputs(&[Input::Of(CALLBACKS)])
        .setup(|e, case| {
            let v = case.word(0);
            callback_world(e, v);
            if bit(v, 4) {
                let speaking = e.mem.alloc(0x90);
                e.mem.set_u32(SPEAKING_ACTOR, speaking);
            }
            set_answer(e, 0x0057_4900, u32::from(bit(v, 8)));
            let reference = object(e);
            set_answer(e, 0x005e_3fa0, reference);
            on(e, reference, 0x1d0, 0x0078_0000);
            if bit(v, 0x10) {
                set_answer(e, 0x00a5_c570, 0x0079_0000);
            }
            if bit(v, 0x20) {
                let sequence = object(e);
                set_answer(e, 0x0047_a520, sequence);
            }
            e.mem.set_u32(0x011c_6268, 0x007a_0000);
            if bit(v, 0x80) {
                e.mem.set_u32(0x011d_32c8, SNAN);
            }
            vec![0x1234, u32::from(bit(v, 0x40))]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_5ef0, dialogue::talk_sequence() -> u32))
        .common()
        .setup(|e, _| {
            base(e);
            e.mem.set_u32(0x011c_6268, 0x007a_0000);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_5f00, dialogue::say_cancel_callback(u32, u32)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            callback_world(e, case.word(0));
            vec![0x1234, 0x99]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_6a20, dialogue::say_to_call_back(u32, u8)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 3, 7]), Input::Of(&[0, 0x80])])
        .setup(|e, case| {
            let v = case.word(0);
            let b = callback_world(e, v);
            e.mem.set_u8(b.this + 0x83, u8::from(bit(v, 4)));
            vec![0x1234, case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0093_6aa0,
        dialogue::set_callback_success(Ptr<_>, u8)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 0x80])])
    .setup(|e, case| {
        let b = base(e);
        vec![b.this, case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_6ac0,
        dialogue::dialogue_done_callback(u32, u8)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 0x80])])
    .setup(|e, case| {
        callback_world(e, case.word(0));
        vec![0x1234, case.word(1)]
    })
    .run()
    .assert_same();
}

/// The finish's variants: the mode (bits 0 and 1: 0, 1, 3 or 2), 4 a say-to topic, 8 a current
/// response, 0x10 the topic's list as long as it, 0x20 the topic without a result, 0x40 the
/// callback's success, 0x80 the sound file done, 0x100 the current package a conversation's,
/// 0x200 its dialogue item, 0x400 within the face's distance, 0x800 the object the player,
/// 0x1000 in third person, 0x2000 the process's dialogue test, 0x4000 its dialogue item, 0x8000
/// subtitles on, 0x10000 the response's text, 0x20000 the object speaks, 0x40000 the named
/// subtitle, 0x80000 the saved package a conversation's, 0x100000 the package the player's,
/// 0x200000 the dialogue shown, 0x400000 the package's dialogue item, 0x800000 a face node,
/// 0x1000000 the face animated.
const FINISH: &[u32] = &[
    0x000_0000, 0x000_007c, 0x000_000c, 0x000_0084, 0x000_0001, 0x000_03c1, 0x000_0101, 0x000_0141,
    0x000_0181, 0x000_0003, 0x000_0002, 0x18_5e402, 0x00_27c02, 0x000_2002, 0x000_6402, 0x07_18102,
    0x0e_b0402, 0x000_0402, 0x100_0402, 0x14_7c402,
];

#[test]
fn mobile_object_dialogue_callback_finish_and_counts() {
    Diff::new(entry!(0x0093_5f60, dialogue::sound_callback_finish(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(FINISH)])
        .setup(|e, case| {
            let v = case.word(0);
            let b = base(e);
            let mode = [0u8, 1, 3, 2][(v & 3) as usize];
            e.mem.set_u8(b.this + 0x84, mode);
            if bit(v, 4) {
                set_answer(e, 0x0042_ed70, 0x007b_0000);
            }
            if bit(v, 8) {
                set_answer(e, 0x008d_d860, 2);
            }
            let second = e.mem.alloc(0x30);
            let first = e.mem.alloc(0x30);
            if bit(v, 0x10) {
                e.mem.set_u32(first + 0x28, second);
            }
            set_answer(e, 0x0061_e760, first);
            set_answer(e, 0x0057_9200, u32::from(bit(v, 0x20)));
            e.mem.set_u8(b.this + 0x85, u8::from(bit(v, 0x40)));
            e.mem.set_u8(b.this + 0x7f, u8::from(bit(v, 0x80)));
            let current = package(e, if bit(v, 0x100) { 0x1c } else { 4 });
            let listener = e.mem.alloc(0x90);
            e.mem.set_u32(current + 0x94, listener);
            on(e, b.process, 0x27c, current);
            if bit(v, 0x200) {
                set_answer(e, 0x008c_dd90, 0x007c_0000);
            }
            // Mode 3.
            on(
                e,
                b.this,
                0x2d0,
                if bit(v, 0x80_0000) { 0x007d_0000 } else { 0 },
            );
            on(e, b.this, 0x2d8, 37);
            let distance: f32 = if bit(v, 0x400) { 10.0 } else { 5000.0 };
            set_answer(e, 0x0057_23b0, distance.to_bits());
            if bit(v, 0x800) {
                e.mem.set_u32(PLAYER, b.this);
            }
            let player = e.mem.u32(PLAYER);
            e.mem.set_u8(player + 0x64a, u8::from(bit(v, 0x1000)));
            let face = object(e);
            on(e, b.this, 0x1b8, face);
            set_answer(e, 0x005b_7470, u32::from(bit(v, 0x100_0000)));
            on(e, b.this, 0x8, 0x007e_0000);
            set_answer(e, 0x0065_3cf0, 0x007f_0000);
            on(e, b.process, 0x30c, u32::from(bit(v, 0x2000)));
            if bit(v, 0x4000) {
                on(e, b.process, 0x248, 0x0080_0000);
            }
            e.mem.set_u8(0x011d_892c, u8::from(bit(v, 0x8000)));
            let response = e.mem.alloc(8);
            if bit(v, 0x1_0000) {
                e.mem.set_u32(response, 0x0081_0000);
            }
            set_answer(e, 0x0083_c820, response);
            on(e, b.this, 0x100, u32::from(bit(v, 0x2_0000)));
            e.mem.set_u32(b.this + 0x140, 0x4000_0000);
            set_answer(e, 0x0070_3150, u32::from(bit(v, 0x4_0000)));
            set_answer(e, 0x0055_d520, 0x0082_0000);
            let position = e.mem.alloc(12);
            e.mem.set_f32(position, 1.5);
            on(e, b.this, 0x1f4, position);
            let saved = package(e, if bit(v, 0x8_0000) { 0x1c } else { 6 });
            on(e, b.process, 0x22c, saved);
            let theirs = if bit(v, 0x10_0000) { current } else { saved };
            e.mem.set_u32(player + 0x208, theirs);
            e.mem.set_u8(SHOW_DIALOGUE, u8::from(bit(v, 0x20_0000)));
            if bit(v, 0x40_0000) {
                set_answer(e, 0x005e_3fc0, 0x0083_0000);
            }
            set_answer(e, 0x008d_80e0, 0x0084_0000);
            set_answer(e, 0x009e_e040, 0x0085_0000);
            vec![b.this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_69a0, dialogue::list_count(Ptr<_>) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            base(e);
            let head = e.mem.alloc(4);
            let mut next = 0;
            for _ in 0..case.word(0) {
                let node = e.mem.alloc(0x30);
                e.mem.set_u32(node + 0x28, next);
                next = node;
            }
            e.mem.set_u32(head, next);
            vec![head]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_69d0, dialogue::node_count(Ptr<_>) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            base(e);
            let mut next = 0;
            for _ in 0..case.word(0) {
                let node = e.mem.alloc(0x30);
                e.mem.set_u32(node + 0x28, next);
                next = node;
            }
            vec![next]
        })
        .run()
        .assert_same();
}

/// The activator's variants: 1 an actor, 2 the activator's 3D, 4 its controller, 8 the talk
/// sequence on it, 0x10 the clock past the process's start, 0x20 a response, 0x40 the
/// response's value below the floor, 0x80 the response shorter than the steps.
const ACTIVATOR: &[u32] = &[
    0, 0x01, 0x03, 0x07, 0x0f, 0x1f, 0x3f, 0x7f, 0xff, 0xbf, 0x2f,
];

/// The heading's variants: 1 a character, 2 the turret behaviour, 4 a 3D, 8 its animation, 0x10
/// the root cast, 0x20 a first item, 0x40 its text, 0x80 the second item's text the matching
/// one, 0x100 a NaN heading.
const HEADING: &[u32] = &[
    0, 0x01, 0x03, 0x07, 0x0f, 0x1f, 0x3f, 0x7f, 0xff, 0x1ff, 0x5f,
];

#[test]
fn mobile_object_dialogue_activator_heading_and_state() {
    Diff::new(entry!(
        0x0093_6b20,
        dialogue::talking_activator_update(Ptr<_>, u32)
    ))
    .common()
    .inputs(&[Input::Of(ACTIVATOR)])
    .setup(|e, case| {
        let v = case.word(0);
        let b = base(e);
        set_answer(e, 0x0057_4900, u32::from(bit(v, 1)));
        let activator = object(e);
        e.mem.set_u32(b.this + 0x6c, activator);
        on(e, activator, 0x1d0, if bit(v, 2) { 0x0086_0000 } else { 0 });
        if bit(v, 4) {
            set_answer(e, 0x00a5_c570, 0x0087_0000);
        }
        if bit(v, 8) {
            let sequence = object(e);
            set_answer(e, 0x0047_a520, sequence);
        }
        e.mem.set_u32(0x011c_6268, 0x007a_0000);
        set_answer(e, 0x0082_5c00, 1000);
        on(e, b.process, 0x750, if bit(v, 0x10) { 100 } else { 2000 });
        let response = e.mem.alloc(4);
        e.mem.set_u32(response, if bit(v, 0x80) { 1 } else { 1000 });
        if bit(v, 0x20) {
            on(e, b.process, 0x748, response);
        }
        let value: f32 = if bit(v, 0x40) { 0.001 } else { 0.5 };
        set_answer(e, 0x004d_50e0, value.to_bits());
        vec![b.this, 0x1234]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0093_6da0, dialogue::actual_heading(Ptr<_>) -> f32))
        .common()
        .inputs(&[Input::Of(HEADING)])
        .setup(|e, case| {
            let v = case.word(0);
            let b = base(e);
            let heading = if bit(v, 0x100) { SNAN } else { 0x3fc0_0000 };
            on(e, b.this, 0x2bc, heading);
            on(e, b.this, 0x100, u32::from(bit(v, 1)));
            e.mem.set_u8(b.this + 0x1b0, u8::from(bit(v, 2)));
            let node = object(e);
            if bit(v, 4) {
                on(e, b.this, 0x1d0, node);
            }
            e.mem.set_u32(0x011c_625c, 0x0088_0000);
            if bit(v, 8) {
                on(e, node, 0x9c, 0x0089_0000);
            }
            set_answer(e, 0x0068_38b0, 0x008a_0000);
            if bit(v, 0x10) {
                set_answer(e, ROOT_KEY, 0x008b_0000);
            }
            let second = e.mem.alloc(8);
            let first = e.mem.alloc(8);
            e.mem.set_u32(first + 4, second);
            e.mem
                .set_u32(first, if bit(v, 0x40) { 0x008c_0000 } else { 0 });
            e.mem.set_u32(
                second,
                if bit(v, 0x80) {
                    MATCH_TEXT
                } else {
                    0x008d_0000
                },
            );
            set_answer(e, 0x006f_a820, 0x008e_0000);
            if bit(v, 0x20) {
                set_answer(e, 0x007d_6bb0, first);
            }
            let entry = e.mem.alloc(0x60);
            e.mem.set_f32(entry + 0x58, 0.25);
            set_answer(e, ENTRY_KEY, 0x008f_0000);
            set_answer(e, 0x0062_0b80, entry);
            vec![b.this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cb_c510,
        dialogue::controller_current_state(Ptr<_>, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 3])])
    .setup(|e, case| {
        let controller = e.mem.alloc(0x20);
        for i in 0..6 {
            e.mem.set_u32(controller + 4 * i, 0x10 + i);
        }
        vec![controller, case.word(0)]
    })
    .run()
    .assert_same();
}
