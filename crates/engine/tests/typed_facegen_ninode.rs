//! The differential test of `BSFaceGenNiNode` (`engine_typed::facegen::ninode`) against the
//! translations: the constructor, destructors, clone and member copy, the getters and setters, the
//! settings and camera getters, the distance switch, `UpdateMorphing` with the passes that call it,
//! `OnVisible`, the skin fix and the viewer strings.
//!
//! A node (0xf0 bytes) on a vtable whose `GetAnimationData` (+0x100) is the class's own
//! (`006629f0`) or a double, over an animation data whose virtual functions `UpdateMorphing` and the
//! viewer strings call are doubles answering the case's words; the actor's process likewise. The
//! morph pass the update runs is the real one (native on the typed side) over a node without
//! children. Doubles stand in for the scene and the engine around the node: `NiNode`'s own parts,
//! the allocator, the settings, the timer's frame time, the tests and lookups. Two of those are the
//! face family's own (the eye tracking and the coordinate cycle, [`STOOD_IN`]): the tests name the
//! family without them ([`FACE`]), so their doubles run on both sides. Three bodies are folded with
//! other classes (`00439920`, `0097ce70`, `009a0240`); their tests use a plain block.
//!
//! Floats: the distance limits and the scaled frame time run at the thread's precision (both
//! control words run); the frame time, the scale, the distances and `fLastTime` try the awkward
//! values too. NaN payloads may differ (`allow_nan_payloads`).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::{leaf, Family, Threads};
use engine_typed::facegen::{self, ninode};

/// The face family's functions of other units this test doubles: the animation data's eye
/// tracking (`0064be40`) and the actor's facegen coordinate cycle (`00652510`).
const STOOD_IN: [u32; 2] = [0x0064_be40, 0x0065_2510];

/// The face family but [`STOOD_IN`], under the family's id.
static FACE: Family = Family {
    name: "facegen",
    id: facegen::FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs: face_but_stood_in,
};

fn face_but_stood_in() -> Vec<(u32, AbiFn)> {
    let mut funcs = (facegen::FACEGEN.funcs)();
    funcs.retain(|(addr, _)| !STOOD_IN.contains(addr));
    funcs
}

const TEST: u32 = 0x0300_0000;
/// The case's words the doubles answer, one word each (`knob`).
const KNOBS: u32 = TEST;
const K_CULLED: u32 = 0;
const K_NODE_TEST: u32 = 1;
const K_DATA_D4: u32 = 2;
const K_DATA_CC: u32 = 3;
const K_CHANGED: u32 = 4;
const K_SPEAKING: u32 = 5;
const K_BIP: u32 = 6;
const K_EYES: u32 = 7;
const K_LISTS: u32 = 8;
const K_MENU: u32 = 9;
const K_PROCESS_TYPE: u32 = 10;
const K_HIGH: u32 = 11;
const K_TALKING_TO: u32 = 12;
const K_ALLOCATION_FAILS: u32 = 13;
const K_DATA_GOES: u32 = 14;
/// Counters and records: the children (count, then up to four), the strings added.
const CHILDREN: u32 = TEST + 0x100;
const STRINGS: u32 = TEST + 0x140;
const GET_DATA_CALLS: u32 = TEST + 0x340;
/// The vtables: the node's (own `GetAnimationData`, or the double's), the animation data's, the
/// process's, a child's, the root's.
const NODE_VTABLE: u32 = TEST + 0x400;
const OTHER_NODE_VTABLE: u32 = TEST + 0x600;
const DATA_VTABLE: u32 = TEST + 0x800;
const PROCESS_VTABLE: u32 = TEST + 0xa00;
const CHILD_VTABLE: u32 = TEST + 0xd00;
const ROOT_VTABLE: u32 = TEST + 0xe00;
/// The doubles' addresses.
const D: u32 = TEST + 0x1000;
const D_GET_DATA: u32 = D;
const D_ROTATION_BUFFER: u32 = D + 4;
const D_CLONE_SLOT: u32 = D + 8;
const D_DATA_D4: u32 = D + 0xc;
const D_DATA_CC: u32 = D + 0x10;
const D_DATA_C8: u32 = D + 0x14;
const D_DATA_D0: u32 = D + 0x18;
const D_DATA_128: u32 = D + 0x1c;
const D_EXPRESSION: u32 = D + 0x20;
const D_PHONEME: u32 = D + 0x24;
const D_SPEAKING: u32 = D + 0x28;
const D_HIGH: u32 = D + 0x2c;
const D_TALKING_TO: u32 = D + 0x30;
const D_GEOMETRY: u32 = D + 0x34;
const D_FIND: u32 = D + 0x38;
/// The class's own `GetAnimationData`.
const OWN_GET_DATA: u32 = 0x0066_29f0;
/// The exe's globals the node reads: -1.0, 0.0, 10.0, `FLT_MAX` (double), the default rotation,
/// the settings, the camera holder, the default position, the timer, the player, the RTTI record.
const MINUS_ONE: u32 = 0x0101_2054;
const ZERO: u32 = 0x0101_2060;
const TEN: u32 = 0x0101_7b78;
const UNSET: u32 = 0x0102_31b0;
const DEFAULT_ROTATION: u32 = 0x011a_9448;
const TIME_SCALE: u32 = 0x011c_5724;
const SETTING_FAR: u32 = 0x011d_5b28;
const SETTING_NEAR: u32 = 0x011d_5b34;
const SETTING_SWITCH: u32 = 0x011d_5a5c;
const CAMERA_HOLDER: u32 = 0x011d_59ec;
const RTTI: u32 = 0x011d_5bf8;
const PLAYER: u32 = 0x011d_ea3c;
const SETTING_NO_TRACKING: u32 = 0x011d_f6d0;
const DEFAULT_POSITION: u32 = 0x011f_426c;
const TIMER: u32 = 0x011f_6394;
/// Where the position doubles find a point: +0x40 of the object.
const POSITION: u32 = 0x40;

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

fn knob(e: &Engine, k: u32) -> u32 {
    e.mem.u32(KNOBS + 4 * k)
}

fn set_knob(e: &mut Engine, k: u32, value: u32) {
    e.mem.set_u32(KNOBS + 4 * k, value);
}

/// The world every case starts from: the exe's pages the node reads, the vtables and the doubles.
fn world(e: &mut Engine) {
    e.map(TEST, 0x2000);
    for page in [
        0x0101_2000,
        0x0101_7000,
        0x0102_3000,
        0x011a_9000,
        0x011c_5000,
        0x011d_5000,
        0x011d_e000,
        0x011d_f000,
        0x011f_4000,
        0x011f_6000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f32(MINUS_ONE, -1.0);
    e.mem.set_f64(ZERO, 0.0);
    e.mem.set_f32(TEN, 10.0);
    e.mem.set_f64(UNSET, f64::from(f32::MAX));
    for k in 0..9 {
        e.mem
            .set_u32(DEFAULT_ROTATION + 4 * k, 0x3f80_0000 + k * 0x1111);
    }
    e.mem.set_f32(TIME_SCALE, 1.5);
    e.mem.set_f32(SETTING_FAR, 100.0);
    e.mem.set_f32(SETTING_NEAR, 40.0);
    e.mem.set_u32(RTTI, 0x0106_6000);
    e.mem.set_f32(TIMER + 0xc, 0.25);
    for k in 0..3 {
        e.mem
            .set_f32(DEFAULT_POSITION + 4 * k, 3.0 * (k as f32) - 1.0);
    }

    for (vtable, get) in [(NODE_VTABLE, OWN_GET_DATA), (OTHER_NODE_VTABLE, D_GET_DATA)] {
        e.mem.set_u32(vtable + 0x100, get);
        e.mem.set_u32(vtable + 0x108, D_ROTATION_BUFFER);
        e.mem.set_u32(vtable + 0x68, D_CLONE_SLOT);
    }
    for (slot, double) in [
        (0xd4, D_DATA_D4),
        (0xcc, D_DATA_CC),
        (0xc8, D_DATA_C8),
        (0xd0, D_DATA_D0),
        (0x128, D_DATA_128),
        (0x94, D_EXPRESSION),
        (0xa4, D_PHONEME),
    ] {
        e.mem.set_u32(DATA_VTABLE + slot, double);
    }
    e.mem.set_u32(PROCESS_VTABLE + 0x678, D_SPEAKING);
    e.mem.set_u32(PROCESS_VTABLE + 0x78, D_HIGH);
    e.mem.set_u32(PROCESS_VTABLE + 0xa8, D_TALKING_TO);
    e.mem.set_u32(CHILD_VTABLE + 0x1c, D_GEOMETRY);
    e.mem.set_u32(ROOT_VTABLE + 0x9c, D_FIND);

    // The other getter: the data at +0xac, or (for the case that asks) only on the first call.
    e.register(D_GET_DATA, |e, a| {
        let calls = e.mem.u32(GET_DATA_CALLS);
        e.mem.set_u32(GET_DATA_CALLS, calls + 1);
        if knob(e, K_DATA_GOES) != 0 && calls > 0 {
            ret(0)
        } else {
            ret(e.mem.u32(a[0] + 0xac))
        }
    });
    e.register(D_ROTATION_BUFFER, |_, a| ret(a[1] + 4));
    e.register(D_CLONE_SLOT, |_, _| ret(0));
    e.register(D_DATA_D4, |e, _| ret(knob(e, K_DATA_D4)));
    e.register(D_DATA_CC, |e, _| ret(knob(e, K_DATA_CC)));
    e.register(D_DATA_C8, |e, _| ret(knob(e, K_CHANGED)));
    e.register(D_DATA_D0, |_, _| ret(0));
    e.register(D_DATA_128, |e, _| ret(knob(e, K_CHANGED)));
    // The expression and phoneme values: the data's table at +0x40 (as doubles of the floats).
    e.register(D_EXPRESSION, |e, a| {
        st0(f64::from(e.mem.f32(a[0] + 0x40 + 4 * (a[1] % 16))))
    });
    e.register(D_PHONEME, |e, a| {
        st0(f64::from(e.mem.f32(a[0] + 0x40 + 4 * ((a[1] + 5) % 16))))
    });
    e.register(D_SPEAKING, |e, _| ret(knob(e, K_SPEAKING)));
    e.register(D_HIGH, |e, _| ret(knob(e, K_HIGH)));
    e.register(D_TALKING_TO, |e, _| ret(knob(e, K_TALKING_TO)));
    e.register(D_GEOMETRY, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register(D_FIND, |_, a| {
        ret(if a[1] % 2 == 0 { a[1] + 0x100 } else { 0 })
    });

    // `NiNode`'s parts, the pointer's, the allocators.
    e.register(0x00a5_ecb0, |e, a| {
        e.mem.set_u32(a[0] + 4, 0x55);
        ret(a[0])
    });
    e.register(0x00a5_e930, |e, a| {
        e.mem.set_u32(a[0] + 4, 0x66);
        ret(0)
    });
    e.register(0x0063_3c90, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x0066_b0d0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x006e_5cc0, |e, a| {
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], value);
        ret(a[0])
    });
    e.register(0x0045_cec0, |e, a| {
        e.mem.set_u32(a[0], 0);
        ret(0)
    });
    e.register(0x00aa_13e0, |e, a| {
        if knob(e, K_ALLOCATION_FAILS) != 0 {
            ret(0)
        } else {
            ret(e.mem.alloc(a[0].max(1)))
        }
    });
    e.register(0x0040_1000, |e, a| ret(e.mem.alloc(a[0].max(1))));
    for nothing in [
        0x00aa_1460, // the sized delete
        0x0043_fa80, // the rotation's apply
        0x0065_3e50, // the distance switch's work
        0x0065_2510, // the facegen coordinate's cycle
        0x00a5_dd70, // NiNode::UpdateDownwardPass
        0x00a5_e0b0, // NiNode::UpdateTransformAndBounds
        0x00a5_dbe0, // NiNode::OnVisible
        0x00b6_3500, // StartGroupingAlphas
        0x00b6_3090, // StopGroupingAlphas
        0x004a_dda0, // the skin's bone set
        0x0043_7730, // the skin's root
        0x005b_5e40, // the debug message
        0x00a5_dc80, // NiNode::CopyMembers
        0x00a5_ea70, // NiNode::GetViewerStrings
        0x0040_6d00, // the formatted print
    ] {
        e.register(nothing, |_, _| ret(0));
    }
    // Settings: a setting's value at its own address.
    e.register(0x0045_0410, |e, a| st0(f64::from(e.mem.f32(a[0]))));
    e.register(0x0040_8d60, |_, a| ret(a[0]));
    e.register(0x0040_3e20, |_, a| ret(a[0]));
    // Positions: a point at +0x40 of the object.
    e.register(0x0045_bb80, |_, a| ret(a[0] + POSITION));
    e.register(0x008d_8660, |e, a| ret(u32::from(e.mem.u8(a[0] + 0xe0))));
    // The points' difference (`this - other` into the result) and length.
    e.register(0x0043_9ef0, |e, a| {
        for k in 0..3 {
            let v = e.mem.f32(a[0] + 4 * k) - e.mem.f32(a[2] + 4 * k);
            e.mem.set_f32(a[1] + 4 * k, v);
        }
        ret(a[1])
    });
    e.register(0x0045_7990, |e, a| {
        let [x, y, z] = [0, 4, 8].map(|k| f64::from(e.mem.f32(a[0] + k)));
        st0((x * x + y * y + z * z).sqrt())
    });
    // The cursor's constructor: its two words and byte cleared.
    e.register(0x0053_4550, |e, a| {
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        e.mem.set_u8(a[0] + 8, 0);
        ret(a[0])
    });
    // The timer's frame time (its float at +0xc).
    e.register(0x0084_d030, |e, a| st0(f64::from(e.mem.f32(a[0] + 0xc))));
    // The tests.
    e.register(0x0045_6610, |e, _| ret(knob(e, K_CULLED)));
    e.register(0x009d_7c60, |e, _| ret(knob(e, K_NODE_TEST)));
    e.register(0x004f_0140, |e, _| ret(knob(e, K_BIP)));
    e.register(0x0096_11e0, |_, a| ret(a[0] + 0x10));
    e.register(0x0064_be40, |e, _| ret(knob(e, K_EYES)));
    e.register(0x0096_e7d0, |e, _| ret(knob(e, K_LISTS)));
    // `GetCurrentProcessType`: -1 for an actor without a process (+0x68), as the exe's.
    e.register(0x0093_1850, |e, a| {
        if e.mem.u32(a[0] + 0x68) == 0 {
            ret(u32::MAX)
        } else {
            ret(knob(e, K_PROCESS_TYPE))
        }
    });
    e.register(0x0070_2360, |e, _| ret(knob(e, K_MENU)));
    // The children: the count, then the list.
    e.register(0x0043_b480, |e, _| ret(e.mem.u32(CHILDREN)));
    e.register(0x0043_b4a0, |e, a| ret(e.mem.u32(CHILDREN + 4 + 4 * a[1])));
    // The skin: the geometry's skin (+4), the skin's data (+4) and bones (+8), the data's count (+4),
    // a bone's name (its first word), the name's text.
    e.register(0x0043_fad0, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register(0x0055_85e0, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register(0x0080_41a0, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register(0x0082_5c00, |e, a| ret(e.mem.u32(a[0] + 8)));
    e.register(0x0041_3f40, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x0043_b1b0, |_, a| ret(a[0] + 1));
    // The viewer strings: the names, the lines, the array's add (recorded).
    e.register(0x00a7_d330, |_, a| ret(a[0] + 1));
    e.register(0x00a7_d550, |_, a| ret(a[0] ^ a[1]));
    e.register(0x005d_d830, |_, a| ret(0x1000 + a[0]));
    e.register(0x005d_d840, |_, a| ret(0x2000 + a[0]));
    e.register(0x005d_d850, |_, a| ret(0x3000 + a[0]));
    e.register(0x0096_a610, |e, a| {
        let n = e.mem.u32(STRINGS);
        let text = e.mem.u32(a[1]);
        e.mem.set_u32(STRINGS + 4 + 4 * (n % 120), text);
        e.mem.set_u32(STRINGS, n + 1);
        ret(0)
    });
}

/// Float words the node's floats try: ordinary ones and the awkward ones.
const FLOATS: [u32; 8] = [
    0x3f00_0000, // 0.5
    0x0000_0000, // 0.0
    0x8000_0000, // -0.0
    0xbf80_0000, // -1.0
    0x7f7f_ffff, // the largest float
    0x0000_0001, // the smallest subnormal
    0x7fc0_0000, // a quiet NaN
    0x7f80_0001, // a signalling NaN
];

/// The animation data: its vtable, the updated byte (+0x189), the value table (+0x40, 16 floats:
/// some `FLT_MAX`) and the modifier keyframe (+0xa8: its array at +0xb4, count at +0xb8).
fn animation_data(e: &mut Engine, pattern: u32) -> u32 {
    let data = e.mem.alloc(0x200);
    e.mem.set_u32(data, DATA_VTABLE);
    for i in 0..16 {
        let bits = match (i + pattern) % 5 {
            0 => f32::MAX.to_bits(),
            1 => FLOATS[(i % 8) as usize],
            _ => (i as f32 * 0.125 - 0.5).to_bits(),
        };
        e.mem.set_u32(data + 0x40 + 4 * i, bits);
    }
    let modifiers = e.mem.alloc(4 * 17);
    for i in 0..17 {
        let bits = if (i + pattern) % 4 == 0 {
            f32::MAX.to_bits()
        } else {
            (i as f32 * 0.0625).to_bits()
        };
        e.mem.set_u32(modifiers + 4 * i, bits);
    }
    e.mem.set_u32(data + 0xb4, modifiers);
    e.mem.set_u32(data + 0xb8, 17);
    data
}

/// A node: the vtable (`own` getter or the double), its animation data (or none), the base
/// rotation, flags and actor as the caller sets them later.
fn node(e: &mut Engine, own: bool, data: u32) -> u32 {
    let n = e.mem.alloc(0xf0);
    e.mem
        .set_u32(n, if own { NODE_VTABLE } else { OTHER_NODE_VTABLE });
    e.mem.set_u32(n + 0xac, data);
    for k in 0..9 {
        e.mem.set_u32(n + 0xb0 + 4 * k, 0x4000_0000 + k);
    }
    for k in 0..3 {
        e.mem.set_f32(n + POSITION + 4 * k, 2.0 * k as f32);
    }
    n
}

/// An actor: its process (+0x68, with the process's vtable) when `with_process`, its form id (+0xc).
fn actor(e: &mut Engine, with_process: bool) -> u32 {
    let a = e.mem.alloc(0x100);
    e.mem.set_u32(a + 0xc, 0x0012_3456);
    if with_process {
        let p = e.mem.alloc(0x40);
        e.mem.set_u32(p, PROCESS_VTABLE);
        e.mem.set_u32(a + 0x68, p);
    }
    a
}

trait Common {
    fn common(self) -> Self;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family(&FACE)
            .family(&engine_typed::multibound::MULTIBOUND)
            .family(&leaf::LEAVES)
            .allow_nan_payloads()
            .max_cases(200)
    }
}

#[test]
fn facegen_ninode_construct() {
    Diff::new(entry!(0x0066_28c0, ninode::construct(Ptr<_>) -> Ptr<_>))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            world(e);
            // The -1.0 as the exe has it, a signalling NaN (quieted by the copy), a negative zero.
            let bits = [0xbf80_0000, 0x7f80_0001, 0x8000_0000][case.word(0) as usize];
            e.mem.set_u32(MINUS_ONE, bits);
            let n = e.mem.alloc(0xf0);
            e.mem.write(n, &[0xa5u8; 0xf0]);
            vec![n]
        })
        .run()
        .assert_same();
}

/// Flags for the deleting destructors: none, delete, another bit, both.
const FLAGS: [u32; 4] = [0, 1, 2, 3];

#[test]
fn facegen_ninode_destructors() {
    Diff::new(entry!(0x0066_2b00, ninode::destruct(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case: &Case| {
            world(e);
            let n = node(e, true, 0x0700_0000 + case.word(0));
            e.mem.set_u32(n + 0xe8, 0x1234);
            vec![n]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0066_2ac0,
        ninode::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Of(&FLAGS)])
    .setup(|e, case: &Case| {
        world(e);
        let n = node(e, true, 0x0700_0000);
        vec![n, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_ninode_rtti() {
    Diff::new(entry!(0x0066_29e0, ninode::rtti(Ptr<_>) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 0x0300_0100])])
        .run()
        .assert_same();
}

/// Bytes the flag setters write and the getters read: 0, 1, a byte beside 1, the top bit; in words
/// with high bits set (only the low byte is the argument).
const BYTES: [u32; 5] = [0, 1, 2, 0x80, 0xffff_ff01];

/// A plain block (the folded bodies serve other classes too) with every byte set from `pattern`.
fn block(e: &mut Engine, pattern: u32) -> u32 {
    let b = e.mem.alloc(0xf0);
    for i in 0..0xf0u32 {
        e.mem.set_u8(b + i, (i * 37 + pattern * 11) as u8);
    }
    b
}

#[test]
fn facegen_ninode_flags() {
    Diff::new(entry!(
        0x0066_2a40,
        ninode::get_animation_update(Ptr<_>) -> u8
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case: &Case| {
        world(e);
        vec![block(e, case.word(0))]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0066_2a60,
        ninode::set_animation_update(Ptr<_>, u8)
    ))
    .common()
    .inputs(&[Input::Of(&BYTES)])
    .setup(|e, case: &Case| {
        world(e);
        vec![block(e, 0), case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0066_2a80,
        ninode::get_apply_rot_to_parent(Ptr<_>) -> u8
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case: &Case| {
        world(e);
        vec![block(e, case.word(0))]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_ce70,
        ninode::set_apply_rot_to_parent(Ptr<_>, u8)
    ))
    .common()
    .inputs(&[Input::Of(&BYTES)])
    .setup(|e, case: &Case| {
        world(e);
        vec![block(e, 1), case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0066_2aa0, ninode::set_fixed_normals(Ptr<_>, u8)))
        .common()
        .inputs(&[Input::Of(&BYTES)])
        .setup(|e, case: &Case| {
            world(e);
            vec![block(e, 2), case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_0240, ninode::get_fixed_normals(Ptr<_>) -> u8))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            world(e);
            vec![block(e, case.word(0))]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_39f0, ninode::data_updated(Ptr<_>) -> u8))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            world(e);
            let b = e.mem.alloc(0x200);
            e.mem.set_u8(b + 0x189, case.word(0) as u8);
            e.mem.set_u8(b + 0x188, 0x77);
            vec![b]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_3a10, ninode::set_data_updated(Ptr<_>, u8)))
        .common()
        .inputs(&[Input::Of(&BYTES)])
        .setup(|e, case: &Case| {
            world(e);
            vec![e.mem.alloc(0x200), case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_3a50, ninode::timer_paused(Ptr<_>) -> u8))
        .common()
        .inputs(&[Input::Of(&[0, 1, 0x80])])
        .setup(|e, case: &Case| {
            world(e);
            e.mem.set_u8(TIMER + 0x1d, case.word(0) as u8);
            vec![TIMER]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_3a30, ninode::distance_switch_setting() -> u8))
        .common()
        .inputs(&[Input::Of(&[0, 1, 0x80])])
        .setup(|e, case: &Case| {
            world(e);
            e.mem.set_u8(SETTING_SWITCH, case.word(0) as u8);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_ninode_pointers() {
    Diff::new(entry!(0x0043_9920, ninode::set_animation_data(Ptr<_>, u32)))
        .common()
        .inputs(&[Input::Of(&[0, 0x0300_0100])])
        .setup(|e, case: &Case| {
            world(e);
            vec![block(e, 3), case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_3b40, ninode::accumulator(Ptr<_>) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 0x0300_0100])])
        .setup(|e, case: &Case| {
            world(e);
            let b = e.mem.alloc(0x100);
            e.mem.set_u32(b + 0xc4, case.word(0));
            vec![b]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_3b60, ninode::grouping(Ptr<_>) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 1, 0xffff_ffff])])
        .setup(|e, case: &Case| {
            world(e);
            let b = e.mem.alloc(0x200);
            e.mem.set_u32(b + 0x19c, case.word(0));
            vec![b]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0066_3430,
        ninode::construct_context(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        world(e);
        let b = e.mem.alloc(0x20);
        e.mem.write(b, &[0x5au8; 0x20]);
        vec![b]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_ninode_base_rotation() {
    Diff::new(entry!(
        0x0066_2a10,
        ninode::get_base_rotation(Ptr<_>, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        world(e);
        let n = node(e, true, 0);
        let out = if case.word(0) == 0 {
            e.mem.alloc(0x24)
        } else {
            n + 0x40
        };
        vec![n, out]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0066_2b70, ninode::set_base_rotation(Ptr<_>, u32)))
        .common()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case: &Case| {
            world(e);
            let n = node(e, case.word(0) == 0, 0);
            let rotation = e.mem.alloc(0x24);
            for k in 0..9 {
                e.mem.set_u32(rotation + 4 * k, FLOATS[(k % 8) as usize]);
            }
            vec![n, rotation]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_ninode_settings() {
    Diff::new(entry!(0x0066_33d0, ninode::far_distance() -> f64))
        .common()
        .inputs(&[Input::Of(&FLOATS)])
        .setup(|e, case: &Case| {
            world(e);
            e.mem.set_u32(SETTING_FAR, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_33e0, ninode::near_distance() -> f64))
        .common()
        .inputs(&[Input::Of(&FLOATS)])
        .setup(|e, case: &Case| {
            world(e);
            e.mem.set_u32(SETTING_NEAR, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_33f0, ninode::camera_position() -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case: &Case| {
            world(e);
            if case.word(0) != 0 {
                let holder = e.mem.alloc(0x100);
                e.mem.set_u32(CAMERA_HOLDER, holder);
            }
            vec![]
        })
        .run()
        .assert_same();
}

/// The distance's cases: the node's x (the camera at the default position, or a holder at the
/// origin), around the far limit of 100 +- 10.
const DISTANCES: [u32; 9] = [
    0x4248_0000, // 50
    0x42b4_0000, // 90: the narrow limit
    0x42b2_0000, // 89
    0x42d2_0000, // 105
    0x42dc_0000, // 110: the wide limit
    0x42de_0000, // 111
    0x7f80_0000, // infinity
    0x7fc0_0000, // a NaN
    0x4b80_0001, // a large one that rounds
];

#[test]
fn facegen_ninode_distance_switch() {
    Diff::new(entry!(0x0066_3450, ninode::distance_switch(Ptr<_>, u32)))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 2, 0xffff_ffff]),
            Input::Of(&DISTANCES),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0x42c8_0000, 0x4b7f_ffff, 0x7fc0_0000]),
        ])
        .setup(|e, case: &Case| {
            world(e);
            e.mem.set_u32(SETTING_FAR, case.word(4));
            let n = node(e, true, 0);
            e.mem.set_u32(n + POSITION, case.word(1));
            e.mem.set_u8(n + 0xe0, case.word(2) as u8);
            if case.word(3) != 0 {
                let holder = e.mem.alloc(0x100);
                e.mem.set_u32(CAMERA_HOLDER, holder);
                e.mem.set_f32(holder + POSITION + 4, 2.0);
                e.mem.set_f32(holder + POSITION + 8, 4.0);
            }
            vec![n, case.word(0)]
        })
        .run()
        .assert_same();
}

/// `UpdateMorphing`'s inputs, by word: the culled test, the distance switch setting, `009d7c60`,
/// the time, the update byte, the animation data (behind the own getter, behind a double, behind a
/// double that answers it only once: the exe asks for it before it tests it),
/// the data's +0xcc, `bAnimationUpdate`, the timer's pause, what the data's update answers, the
/// actor (none, without a process, with one), the process's +0x678, the speaking gate (all open,
/// or one of its four closed), the eye tracking's answer, `bForceMorphUpdates`, the view (none, or
/// one of its ways in, or a high process talking to another), `bCycleFaceGenCoord`, the frame time.
const UPDATE_INPUTS: [Input; 18] = [
    Input::Of(&[0, 1]),
    Input::Of(&[1, 0]),
    Input::Of(&[0, 1]),
    Input::Of(&[
        0x3f00_0000,
        0,
        0x8000_0000,
        0xbf80_0000,
        0x7fc0_0000,
        0x0000_0001,
    ]),
    Input::Of(&[1, 0]),
    Input::Of(&[1, 2, 3]),
    Input::Of(&[1, 0]),
    Input::Of(&[1, 0]),
    Input::Of(&[0, 1]),
    Input::Of(&[1, 0]),
    Input::Of(&[2, 0, 1]),
    Input::Of(&[1, 0]),
    Input::Of(&[0, 1, 2, 3, 4]),
    Input::Of(&[1, 0]),
    Input::Of(&[0, 1]),
    Input::Of(&[1, 0, 2, 3, 4, 5, 6, 7]),
    Input::Of(&[0, 1]),
    Input::Of(&[
        0x3e80_0000,
        0x7f7f_ffff,
        0x0000_0001,
        0x7f80_0001,
        0x8000_0000,
    ]),
];

/// The node and the update block for `UpdateMorphing`'s case.
fn update_setup(e: &mut Engine, case: &Case) -> (u32, u32) {
    world(e);
    set_knob(e, K_CULLED, case.word(0));
    e.mem.set_u8(SETTING_SWITCH, case.word(1) as u8);
    set_knob(e, K_NODE_TEST, case.word(2));
    let update = e.mem.alloc(8);
    e.mem.set_u32(update, case.word(3));
    e.mem.set_u8(update + 4, case.word(4) as u8);
    e.mem.set_u8(update + 5, 0xcc);
    let data = animation_data(e, 0);
    let n = node(e, case.word(5) == 1, data);
    set_knob(e, K_DATA_GOES, u32::from(case.word(5) == 3));
    set_knob(e, K_DATA_CC, case.word(6));
    e.mem.set_u8(n + 0xd6, case.word(7) as u8);
    e.mem.set_u8(TIMER + 0x1d, case.word(8) as u8);
    set_knob(e, K_CHANGED, case.word(9));
    let a = match case.word(10) {
        0 => 0,
        1 => actor(e, false),
        _ => actor(e, true),
    };
    e.mem.set_u32(n + 0xe8, a);
    set_knob(e, K_SPEAKING, case.word(11));
    let gate = case.word(12);
    e.mem.set_u8(data + 0x189, u8::from(gate != 1));
    e.mem.set_u8(n + 0xd8, u8::from(gate != 2));
    e.mem.set_u8(SETTING_NO_TRACKING, u8::from(gate == 3));
    set_knob(e, K_BIP, u32::from(gate != 4));
    set_knob(e, K_EYES, case.word(13));
    e.mem.set_u8(n + 0xe4, case.word(14) as u8);
    match case.word(15) {
        1 => set_knob(e, K_DATA_D4, 1),
        2 => set_knob(e, K_LISTS, 1),
        3 => e.mem.set_u32(PLAYER, a),
        4 => set_knob(e, K_MENU, 1),
        5 | 6 => {
            set_knob(e, K_HIGH, 1);
            let player = e.mem.alloc(0x10);
            e.mem.set_u32(PLAYER, player);
            let other = e.mem.alloc(0x10);
            set_knob(
                e,
                K_TALKING_TO,
                if case.word(15) == 5 { player } else { other },
            );
        }
        7 => {
            set_knob(e, K_HIGH, 1);
            set_knob(e, K_PROCESS_TYPE, 1);
            e.mem.set_u32(PLAYER, 0x0300_0000);
            set_knob(e, K_TALKING_TO, 0x0300_0000);
        }
        _ => {}
    }
    e.mem.set_u8(n + 0xec, case.word(16) as u8);
    e.mem.set_u32(TIMER + 0xc, case.word(17));
    (n, update)
}

#[test]
fn facegen_ninode_update_morphing() {
    Diff::new(entry!(0x0066_3510, ninode::update_morphing(Ptr<_>, u32)))
        .common()
        // The morph pass's context cursor, which the typed pass builds in place.
        .ignore_calls(&[0x0053_4550])
        .inputs(&UPDATE_INPUTS)
        .max_cases(400)
        .setup(|e, case: &Case| {
            let (n, update) = update_setup(e, case);
            vec![n, update]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_ninode_update_passes() {
    Diff::new(entry!(
        0x0066_3a70,
        ninode::update_downward_pass(Ptr<_>, u32, u32)
    ))
    .common()
    .ignore_calls(&[0x0053_4550])
    .inputs(&UPDATE_INPUTS)
    .max_cases(60)
    .setup(|e, case: &Case| {
        let (n, update) = update_setup(e, case);
        vec![n, update, 0x0000_0101]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0066_3ab0,
        ninode::update_transform_and_bounds(Ptr<_>, u32)
    ))
    .common()
    .ignore_calls(&[0x0053_4550])
    .inputs(&UPDATE_INPUTS)
    .max_cases(60)
    .setup(|e, case: &Case| {
        let (n, update) = update_setup(e, case);
        vec![n, update]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_ninode_on_visible() {
    Diff::new(entry!(0x0066_3ae0, ninode::on_visible(Ptr<_>, u32)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 0x80]), Input::Of(&[0, 1])])
        .setup(|e, case: &Case| {
            world(e);
            let n = node(e, true, 0);
            if case.word(1) != 0 {
                let bound = e.mem.alloc(0x10);
                e.mem.set_u32(n + 0x20, bound);
            }
            let accumulator = e.mem.alloc(0x200);
            e.mem.set_u32(accumulator + 0x19c, case.word(0));
            let culler = e.mem.alloc(0x100);
            e.mem.set_u32(culler + 0xc4, accumulator);
            vec![n, culler]
        })
        .run()
        .assert_same();
}

/// The skin fix's children, by the case's word: none, a null child, a child without a geometry,
/// a geometry without a skin, a skin without data, a skin without bones, a skin with no bone count,
/// a skin of four bones (two found by name), and all of these at once.
fn skin_children(e: &mut Engine, shape: u32) {
    let mut children = Vec::new();
    let child = |e: &mut Engine, geometry: u32| {
        let c = e.mem.alloc(0x10);
        e.mem.set_u32(c, CHILD_VTABLE);
        e.mem.set_u32(c + 4, geometry);
        c
    };
    let geometry = |e: &mut Engine, skin: u32| {
        let g = e.mem.alloc(0x10);
        e.mem.set_u32(g + 4, skin);
        g
    };
    let skin = |e: &mut Engine, bone_count: u32, with_bones: bool| {
        let data = e.mem.alloc(0x10);
        e.mem.set_u32(data + 4, bone_count);
        let s = e.mem.alloc(0x10);
        e.mem.set_u32(s + 4, data);
        if with_bones {
            let bones = e.mem.alloc(0x10);
            for b in 0..4 {
                let bone = e.mem.alloc(4);
                e.mem.set_u32(bone, 0x40 + b);
                e.mem.set_u32(bones + 4 * b, bone);
            }
            e.mem.set_u32(s + 8, bones);
        }
        s
    };
    for kind in 0..8u32 {
        if shape != kind && shape != 8 {
            continue;
        }
        let c = match kind {
            0 => continue,
            1 => 0,
            2 => child(e, 0),
            3 => {
                let g = geometry(e, 0);
                child(e, g)
            }
            4 => {
                let s = e.mem.alloc(0x10);
                let g = geometry(e, s);
                child(e, g)
            }
            5 => {
                let s = skin(e, 4, false);
                let g = geometry(e, s);
                child(e, g)
            }
            6 => {
                let s = skin(e, 0, true);
                let g = geometry(e, s);
                child(e, g)
            }
            _ => {
                let s = skin(e, 4, true);
                let g = geometry(e, s);
                child(e, g)
            }
        };
        children.push(c);
    }
    e.mem.set_u32(CHILDREN, children.len() as u32);
    for (i, c) in children.iter().enumerate() {
        e.mem.set_u32(CHILDREN + 4 + 4 * i as u32, *c);
    }
}

#[test]
fn facegen_ninode_fix_skin_instances() {
    Diff::new(entry!(
        0x0066_42e0,
        ninode::fix_skin_instances(Ptr<_>, u32, u8)
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
        Input::Of(&[1, 0]),
        Input::Of(&[1, 0, 0x100]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        let n = node(e, true, 0);
        skin_children(e, case.word(0));
        let root = if case.word(1) != 0 {
            let r = e.mem.alloc(0x10);
            e.mem.set_u32(r, ROOT_VTABLE);
            r
        } else {
            0
        };
        vec![n, root, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_ninode_clone() {
    Diff::new(entry!(0x0066_3c30, ninode::copy_members(Ptr<_>, u32, u32)))
        .common()
        .inputs(&[Input::Of(&[1, 0]), Input::Of(&FLOATS)])
        .setup(|e, case: &Case| {
            world(e);
            let n = node(e, true, 0x0700_0000);
            for offset in 0xd4..0xe4 {
                e.mem.set_u8(n + offset, offset as u8);
            }
            e.mem.set_u32(n + 0xdc, case.word(1));
            let clone = if case.word(0) != 0 {
                let c = e.mem.alloc(0xf0);
                e.mem.write(c, &[0xeeu8; 0xf0]);
                c
            } else {
                0
            };
            vec![n, clone, 0x0300_0040]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0066_3b80,
        ninode::create_clone(Ptr<_>, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        world(e);
        set_knob(e, K_ALLOCATION_FAILS, case.word(0));
        let n = node(e, case.word(1) == 0, 0x0700_0000);
        e.mem.set_u32(n + 0xdc, 0x7f80_0001);
        vec![n, 0x0300_0040]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_ninode_viewer_strings() {
    Diff::new(entry!(0x0066_3d10, ninode::get_viewer_strings(Ptr<_>, u32)))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[1, 0]),
            Input::Of(&[1, 0]),
            Input::Of(&FLOATS),
        ])
        .setup(|e, case: &Case| {
            world(e);
            let data = if case.word(1) != 0 {
                animation_data(e, case.word(0))
            } else {
                0
            };
            let n = node(e, true, data);
            for (k, offset) in [0xd4u32, 0xd5, 0xd6, 0xd7, 0xd8, 0xe0, 0xe1, 0xe2]
                .iter()
                .enumerate()
            {
                let on = (k as u32 + case.word(0)) % 3 == 0;
                e.mem
                    .set_u8(n + offset, if on { 1 + case.word(0) as u8 } else { 0 });
            }
            if case.word(2) != 0 {
                let a = actor(e, false);
                e.mem.set_u32(n + 0xe8, a);
            }
            e.mem.set_u32(n + 0xdc, case.word(3));
            let strings = e.mem.alloc(0x10);
            vec![n, strings]
        })
        // Every float on the first pattern with data and an actor, every pattern, data and actor
        // on 0.5 (12 cases), and some mixed: the float's text does not depend on the rest.
        .max_cases(24)
        .run()
        .assert_same();
}
