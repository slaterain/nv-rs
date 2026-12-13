//! The differential test of the animation family's `BSAnimGroupSequence::PlaySounds`
//! (`engine_typed::animation::play_sounds`) against its translation.
//!
//! The world: a sequence whose state, window and text keys the case scripts; text keys whose
//! strings are `Sound: ...`, `Enum: StopSounds ...`, `Enum: HitShader` or neither, read by a
//! real `_strnicmp`, `strchr` and string copy over guest memory; an actor whose vtable answers a
//! node object; and stand-ins for the window, the key list, the sound tables, the sound handle
//! and the position test. The two natives the code reaches (`004ef970`, `004ef990`) run their
//! translations on both sides.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation;

const VTABLE: u32 = 0x7000_0000;
const SLOT_1D0: u32 = 0x7100_01d0;
const SLOT_9C: u32 = 0x7100_009c;
const LOG: u32 = 0x0300_0000;
const FLT_MAX: u32 = 0x0102_3850;

/// The `typed_call!` addresses that go by address here: their direct branches run in other tests.
const BY_ADDRESS: &[u32] = &[0x0084_e3a0]; // leaf: the sound's form id

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

fn world(e: &mut Engine) {
    for page in [
        0x011c_3000,
        0x011c_6000,
        0x011d_e000,
        0x011f_4000,
        0x0102_3000,
        0x0400_0000,
        0x0300_1000,
        0x7000,
        LOG,
        VTABLE,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f32(FLT_MAX, f32::MAX);
    e.mem.set_u32(0x011d_ea3c, 0x5000);
    e.mem.set_u32(0x011c_3f2c, 0x6000);
    let mut slots = vec![0u32; 0x1d4 / 4];
    slots[0x1d0 / 4] = SLOT_1D0;
    slots[0x9c / 4] = SLOT_9C;
    e.put_vtable(VTABLE, &slots);
    // The actor's node object and the node it answers.
    e.register(SLOT_1D0, |_, _| ret(0x9000));
    e.register(SLOT_9C, |_, a| ret(if a[0] != 0 { 0xa000 } else { 0 }));
    e.register(0x0050_7b00, |_, _| st0(0.0));
    e.register(0x0059_8040, |_, _| st0(10.0));
    e.register(0x0070_0300, |_, _| ret(0x7000));
    e.register(0x0049_5f30, |e, a| {
        e.mem.set_u32(a[1], e.mem.u32(0x0400_0000));
        ret(0x7100)
    });
    e.register(0x0071_7e50, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x0043_b1b0, |_, a| ret(a[0]));
    e.register(0x006a_7f50, |e, a| {
        st0(f64::from(f32::from_bits(e.mem.u32(a[0] + 4))))
    });
    // _strnicmp, strchr and the copy, over guest memory.
    e.register(0x00ec_7ec0, |e, a| {
        let (x, y, n) = (a[0], a[1], a[2]);
        let mut result = 0i32;
        for i in 0..n {
            let (c, d) = (e.mem.u8(x + i), e.mem.u8(y + i));
            let (c, d) = (to_lower(c), to_lower(d));
            if c != d || c == 0 {
                result = i32::from(c) - i32::from(d);
                break;
            }
        }
        ret(result as u32)
    });
    e.register(0x0043_b9d0, |e, a| {
        let mut at = a[0];
        loop {
            let c = e.mem.u8(at);
            if c == a[1] as u8 {
                return ret(at);
            }
            if c == 0 {
                return ret(0);
            }
            at += 1;
        }
    });
    e.register(0x0040_46f0, |e, a| {
        let mut i = 0u32;
        loop {
            let c = e.mem.u8(a[1] + i);
            e.mem.set_u8(a[0] + i, c);
            if c == 0 {
                break;
            }
            i += 1;
        }
        Ret::default()
    });
    e.register(0x0043_8170, |_, a| ret(a[0]));
    e.register(0x0043_81b0, |_, _| Ret::default());
    e.register(0x0045_3a70, |_, _| ret(0xb000));
    e.register(0x00ad_8570, |e, a| {
        e.mem.set_u32(LOG, a[0]);
        e.mem.set_u32(LOG + 4, a[1]);
        e.mem.set_u32(LOG + 8, a[2]);
        e.mem.set_u32(LOG + 0xc, a[3]);
        Ret::default()
    });
    e.register(0x0096_2290, |e, a| {
        e.mem.set_u32(LOG + 0x10, a[0]);
        e.mem.set_u32(LOG + 0x14, a[1]);
        Ret::default()
    });
    e.register(0x0046_16c0, |e, a| {
        e.mem.set_u32(LOG + 0x18, a[0]);
        ret(0x8000)
    });
    e.register(0x004e_75d0, |e, a| {
        e.mem.set_u32(a[1] + 4, e.mem.u32(0x0300_1000));
        ret(a[1])
    });
    e.register(0x005e_39b0, |_, a| ret(a[0] & 0xff));
    e.register(0x0082_eca0, |_, _| ret(1));
    e.register(0x00ad_73b0, |_, _| ret(0x1234));
    e.register(0x0041_8900, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register(0x0041_a250, |e, a| {
        e.mem.set_u32(a[0], 0x7777);
        Ret::default()
    });
    e.register(0x0045_bb80, |_, a| ret(a[0]));
    e.register(0x00ad_8f20, |e, a| {
        e.mem.set_u32(LOG + 0x20, a[0]);
        e.mem.set_u32(LOG + 0x24, a[1]);
        Ret::default()
    });
    e.register(0x00ad_8b60, |e, a| {
        for k in 0..4 {
            e.mem.set_u32(LOG + 0x28 + 4 * k, a[k as usize]);
        }
        Ret::default()
    });
    e.register(0x00ad_8830, |e, a| {
        e.mem.set_u32(LOG + 0x38, a[1]);
        Ret::default()
    });
    e.register(0x0048_3710, |_, _| Ret::default());
}

fn to_lower(c: u8) -> u8 {
    c.to_ascii_lowercase()
}

/// A string in guest memory.
fn text(e: &mut Engine, s: &str) -> u32 {
    let a = e.mem.alloc(s.len() as u32 + 4);
    e.mem.write(a, s.as_bytes());
    e.mem.set_u8(a + s.len() as u32, 0);
    a
}

#[test]
fn play_sounds() {
    Diff::new(entry!(0x004e_ef00, animation::play_sounds::play_sounds(Ptr, Ptr) -> bool))
        .translation_calls_plainly(&[0x004e_f970, 0x004e_f990])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            world(e);
            let script = case.word(0);
            // The texts of the key list, by the script.
            let texts: Vec<&str> = match script {
                0 => vec!["Sound: Foo [Node]\r", "Enum: StopSounds [Node]"],
                1 => vec!["Enum: HitShader", "Other"],
                2 => vec!["Sound: Bar [Node]\r", "Sound: Baz"],
                3 => vec!["Enum: StopSounds", "Sound: Qux [Node]"],
                _ => vec!["Sound: Foo [Node]\r"],
            };
            let texts: Vec<u32> = texts.iter().map(|t| text(e, t)).collect();
            e.mem.set_u32(0x0400_0000, texts.len() as u32);
            for (i, t) in texts.iter().enumerate() {
                e.mem.set_u32(0x7100 + 4 * i as u32, *t);
                // Key times, in the window.
                e.mem
                    .set_u32(0x7104 + 8 * i as u32, 1.0f32.to_bits() + i as u32);
            }
            // The sound's flags and 2D data words.
            e.mem.set_u32(0x0300_1000, 0x10);
            let sequence = e.mem.alloc(0x80);
            e.mem.set_u32(sequence + 0x44, 1);
            e.register_double(0x0080_41a0, |e, a| ret(e.mem.u32(a[0] + 0x44)));
            let actor = e.mem.alloc(0x10);
            e.mem.set_u32(actor, VTABLE);
            // The sequence's word after the keys and the two tail times.
            e.register(0x0059_bb30, |_, _| ret(1));
            e.register(0x0063_9aa0, |_, _| st0(-f64::from(f32::MAX)));
            e.register(0x0050_8100, |_, _| st0(5.0));
            vec![sequence, if case.word(0) & 1 != 0 { actor } else { 0 }]
        })
        .family_with_doubles(&animation::ANIMATION)
        .goes_by_address(BY_ADDRESS)
        .run()
        .assert_same();
}
