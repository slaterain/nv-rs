//! The differential test of every typed function of the set-up family (`engine_typed::setup`)
//! against its translation. The world: the shadow scene node (entry 0 of the table at `011f91c8`)
//! with its shadow-light list (real `NiTListItem`s, the fences, the iterator), its lights (each with
//! its `NiLight`, shadow scene and the fade, weight and count members), the player and the high
//! process list's actors (each with its own vtable whose process and kind slots answer from the
//! actor's own words), the camera root, the settings, the render flags and the globals the exe's
//! small getters read; and for the frame's target, the texture manager's target with its size slots.
//!
//! What stands in: the depth-pass test (its answers from the case, one bit a call), the renderer's
//! and the scene node's own passes, the rendering system's stages, the lock, the actor tests, the
//! lights' updates, the list's add, move and empty, the allocation, the interlocked words, the
//! menu-mode test `Main::UpdateOffscreenInterface` asks first, the lights family's object add and
//! the scene family's update (both by address here: their own tests cover them).
//!
//! The getters the typed code reads in place are left out of the translation's calls
//! ([`Diff::ignore_calls`]); what they read and write still compares, as all memory does.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::setup::{self, frame, lists, overlay, pass, shadows, world};

/// The scene family's maths and shared helpers this file's code calls typed (scene lane batch 10): by
/// address to their translations here (`typed_dispatch`'s `scene_helpers` Diffs run them).
const SCENE_HELPERS: &[u32] = &[
    0x004b_46a0,
    0x004b_3ae0,
    0x004b_3ab0,
    0x0076_b610,
    0x004f_9bf0,
    0x0056_c7f0,
    0x0055_9a40,
    0x0066_b0d0,
    0x00a7_b850,
    0x0049_5d50,
    0x00a8_9af0,
    0x0076_1540,
    0x0040_4eb0,
    0x0040_4ee0,
    0x0040_4f70,
    0x004b_c320,
    0x0056_f930,
    0x00a5_bdd0,
    0x00b0_8af0,
];

const LOG: u32 = 0x0300_0000;
/// Where the stand-in slot functions live, one per slot.
const SLOT_FN: u32 = 0x00ff_4000;
const MAX_CALLS: usize = 50_000;

const ONE: u32 = 0x3f80_0000;
const HALF: u32 = 0x3f00_0000;
const TWO: u32 = 0x4000_0000;
const TENTH: u32 = 0x3dcc_cccd;
const NAN: u32 = 0x7fc0_0000;

/// The globals and settings the code reads (see `engine_typed::setup::shadows`).
const SCENE_NODE_TABLE: u32 = 0x011f_91c8;
const RENDERER: u32 = 0x011f_4748;
const TEXTURE_MANAGER: u32 = 0x011f_91a8;
const RENDER_FLAGS: u32 = 0x011f_91d8;
const DEPTH_STATE: u32 = 0x011d_ef08;
const DEPTH_REQUEST: u32 = 0x011d_ea2a;
const SETTING_SHADOWS: u32 = 0x011c_74d4;
const SETTING_KEEP_SAVED: u32 = 0x011c_71dc;
const SETTING_ADD_OBJECTS: u32 = 0x011c_7664;
const SETTING_LIMIT_INTERIOR: u32 = 0x011c_72d8;
const SETTING_LIMIT_EXTERIOR: u32 = 0x011c_72e4;
const WORLD: u32 = 0x011d_ea10;
const PLAYER: u32 = 0x011d_ea3c;
const VANITY_ACTIVE: u32 = 0x011e_07b8;
const HIGH_PROCESS_LIST: u32 = 0x011e_0e80;
const EXTRA_KEY: u32 = 0x0120_31e4;
const RANGE_SCALE: u32 = 0x0102_1928;
const CAMERA_ROOT: u32 = 0x011d_eb7c;
const SAVED_OBJECT: u32 = 0x011c_a438;
const WEIGHT_CUTOFF: u32 = 0x0108_2cb0;
const FADE_TIME: u32 = 0x011a_d834;
const FADE_LOW: u32 = 0x0101_ffa0;
const FADE_HIGH: u32 = 0x0106_b9e8;
const INTERFACE_OFFSCREEN: u32 = 0x011f_91a4;
const RATIO_SCALE: u32 = 0x0108_2d20;

/// The getters the typed code reads in place.
const READ_IN_PLACE: &[u32] = &[
    0x0052_5420,
    0x005b_f770,
    0x0045_0b80,
    0x0043_c4b0,
    0x004a_0ea0,
    0x0043_d4d0,
    0x0040_8d60,
    0x005f_36f0,
    0x0095_0090,
    0x004e_af60,
    0x0096_11e0,
    0x0047_2380,
    0x0050_ea90,
    0x0050_0940,
    0x0084_d030,
    0x0040_4010,
    0x0045_bbe0,
    0x0041_fd00,
    0x0054_f4c0,
    0x004e_20b0,
    0x004e_6560,
    0x0097_9260,
    0x0045_0f90,
    0x0045_6610,
    0x004e_a970,
    0x004e_6540,
    0x005b_f820,
    0x0045_c670,
    0x0066_29f0,
    0x008d_80e0,
    0x004e_6580,
    0x0045_bb80,
    0x0052_4c90,
    0x004e_3270,
    0x004a_0e90,
    0x0043_6aa0,
];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG);
    if n >= 0x700 {
        return;
    }
    e.mem.set_u32(LOG + 4 + 8 * n, tag);
    e.mem.set_u32(LOG + 8 + 8 * n, word);
    e.mem.set_u32(LOG, n + 1);
}

/// A stand-in that logs its words under `TAG` and answers the word at `LOG + 0x3c00 + 4 * (TAG &
/// 0xff)`.
fn logged<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, TAG, a.first().copied().unwrap_or(0));
    for w in a.iter().skip(1) {
        log(e, TAG | 0x1000_0000, *w);
    }
    ret(e.mem.u32(LOG + 0x3c00 + 4 * (TAG & 0xff)))
}

/// [`logged`] that first logs the frame's pass it runs in (port-added, PR 3.2: the margins'
/// scissor, its end and the side bars' clears are passes of the frame's own calls,
/// `engine_core::native_draw::pass_now`; 1 + its number, 0 for none), so a side that runs one
/// outside its pass differs.
fn pass_logged<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let pass = engine_core::native_draw::pass_now().map_or(0, |p| p.index() as u32 + 1);
    log(e, TAG | 0x2_0000, pass);
    logged::<TAG>(e, a)
}

fn set_logged(e: &mut Engine, tag: u32, value: u32) {
    e.mem.set_u32(LOG + 0x3c00 + 4 * (tag & 0xff), value);
}

/// A `thiscall` stand-in that logs its words under `TAG` and answers its object's word at `OFF`.
fn own_word<const TAG: u32, const OFF: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, TAG, a[0]);
    for w in &a[1..] {
        log(e, TAG | 0x1000_0000, *w);
    }
    ret(e.mem.u32(a[0].wrapping_add(OFF)))
}

/// A slot stand-in: logs `this` and its words under the slot, answers the object's word at
/// `+0x100 + slot / 4 % 64 * 4`.
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let this = a[0];
    log(e, 0x1_0000 | SLOT, this);
    for w in &a[1..] {
        log(e, 0x2_0000 | SLOT, *w);
    }
    ret(e.mem.u32(this + 0x100 + (SLOT / 4 % 64) * 4))
}

/// The slots the code calls: the deleting destructor (+0) and the other destructor and the reference's
/// node (+4), a node's object (+0xc), the water pass's temporary (+0x48), the accumulator's camera
/// (+0x8c), the target's sizes (+0x94, +0x98), the renderer's state set (+0xac) and the decal's colour
/// push and pop (+0xac, +0xb0, +0xb4), the renderer's group (+0xc8), the actor's process (+0x1d0) and
/// kind (+0x214).
const SLOTS: [u32; 13] = [
    0x0, 0x4, 0xc, 0x48, 0x8c, 0x94, 0x98, 0xac, 0xb0, 0xb4, 0xc8, 0x1d0, 0x214,
];

/// An object (0x300 bytes, slots answer from +0x100) with its own vtable.
fn object(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(0x300);
    for s in SLOTS {
        e.mem.set_u32(vt + s, SLOT_FN + s);
    }
    let o = e.mem.alloc(0x300);
    e.mem.set_u32(o, vt);
    o
}

/// Sets what `slot` of `o` answers.
fn answer(e: &mut Engine, o: u32, slot: u32, value: u32) {
    e.mem.set_u32(o + 0x100 + (slot / 4 % 64) * 4, value);
}

/// The depth-pass test: answers bit `n` of the word at `LOG + 0x3a00` on its `n`th call.
fn depth_passes(e: &mut Engine, _a: &[u32]) -> Ret {
    let n = e.mem.u32(LOG + 0x3a04);
    e.mem.set_u32(LOG + 0x3a04, n + 1);
    log(e, 0x7f, n);
    ret((e.mem.u32(LOG + 0x3a00) >> n) & 1)
}

fn stand_ins(e: &mut Engine) {
    e.map(LOG, 0x4000);
    for page in [
        0x0101_f000,
        0x0102_1000,
        0x0106_b000,
        0x0108_2000,
        0x011a_d000,
        0x011c_7000,
        0x011c_a000,
        0x011d_e000,
        0x011e_0000,
        0x011f_1000,
        0x011f_4000,
        0x011f_9000,
        0x0120_2000,
        0x0120_3000,
        0x0101_1000,
        0x0101_2000,
        0x0102_6000,
        0x0103_4000,
        0x0107_1000,
        0x011a_9000,
        0x011d_9000,
        0x011f_2000,
        0x011f_f000,
        0x011c_3000,
        0x0103_1000,
        0x0120_0000,
    ] {
        e.map(page, 0x1000);
    }
    macro_rules! each_slot {
        ($($s:literal)*) => { $( e.register(SLOT_FN + $s, slot::<$s>); )* };
    }
    each_slot!(0x0 0x4 0xc 0x48 0x8c 0x94 0x98 0xac 0xb0 0xb4 0xc8 0x1d0 0x214);
    // The reference counts' interlocked imports.
    e.register(0x00fd_f1c0, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        log(e, 0x100, a[0]);
        ret(n)
    });
    e.register(0x00fd_f1c4, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        log(e, 0x101, a[0]);
        ret(n)
    });
    // The allocation over the test heap (0 when the answer word says so) and the light's
    // constructor, which answers its memory.
    e.register(0x00aa_13e0, |e, a| {
        log(e, 0x102, a[0]);
        if e.mem.u32(LOG + 0x3a08) != 0 {
            return ret(0);
        }
        let o = object(e);
        ret(o)
    });
    e.register(0x00b9_fda0, |e, a| {
        log(e, 0x103, a[0]);
        ret(a[0])
    });
    e.register(0x005b_f7b0, depth_passes);
    // The menu-mode test: never in menu mode.
    e.register(0x0070_2360, |e, _| {
        log(e, 0x104, 0);
        ret(0)
    });
    // The player's 3D: its word +0x1e0 (third person) or +0x1e4 (first person).
    e.register(0x0095_0bb0, |e, a| {
        log(e, 0x105, a[0]);
        log(e, 0x105, a[1]);
        ret(e.mem.u32(a[0] + 0x1e0 + 4 * (a[1] & 1)))
    });
    for (addr, f) in [
        (
            0x00b5_b1f0u32,
            logged::<0x01> as fn(&mut Engine, &[u32]) -> Ret,
        ),
        (0x00b6_ee70, logged::<0x02>),
        (0x00b4_f570, logged::<0x03>),
        (0x00b5_b880, logged::<0x04>),
        (0x00ba_30f0, logged::<0x05>),
        (0x00ba_3130, logged::<0x06>),
        (0x0040_fbf0, logged::<0x07>),
        (0x0040_fba0, logged::<0x08>),
        (0x00a6_94a0, logged::<0x09>),
        (0x00b9_bb10, logged::<0x0a>),
        (0x00b9_d150, logged::<0x0b>),
        (0x00b9_e970, logged::<0x0c>),
        (0x00b9_dfc0, logged::<0x0d>),
        (0x00b9_fba0, logged::<0x0e>),
        (0x00ba_02b0, logged::<0x0f>),
        (0x0045_4b30, logged::<0x10>),
        (0x00b5_d300, logged::<0x11>),
        (0x00ba_0110, logged::<0x12>),
        (0x00a5_9c60, logged::<0x13>),
        (0x00b9_dcb0, logged::<0x14>),
        (0x00a5_a310, logged::<0x15>),
        (0x00c1_b4a0, logged::<0x16>),
        (0x00b7_02e0, logged::<0x17>),
        (0x00e7_4d40, logged::<0x18>),
        (0x00b6_d4c0, logged::<0x19>),
        (0x00b9_e770, logged::<0x1a>),
        (0x00b6_e110, logged::<0x1b>),
        (0x0087_31d0, logged::<0x1c>),
        (0x004d_ee10, logged::<0x1d>),
        (0x004d_ee70, logged::<0x1e>),
        (0x0071_2e60, logged::<0x20>),
        (0x00b6_b260, logged::<0x21>),
        (0x00b6_b8d0, logged::<0x22>),
        (0x00b6_b890, logged::<0x23>),
        (0x0040_4eb0, logged::<0x24>),
        (0x0040_4ee0, logged::<0x25>),
    ] {
        e.register(addr, f);
    }
    // The world frame's calls (answers set per test with `set_logged`).
    for (addr, f) in [
        (
            0x004d_c310u32,
            logged::<0x26> as fn(&mut Engine, &[u32]) -> Ret,
        ),
        (0x0068_3a60, logged::<0x27>),
        (0x0071_4a00, logged::<0x28>),
        (0x00a8_1a80, logged::<0x29>),
        (0x0071_4960, logged::<0x2a>),
        (0x0071_0ab0, logged::<0x2b>),
        (0x00c5_2020, logged::<0x2c>),
        (0x00b5_4000, logged::<0x2d>),
        (0x008d_6f50, logged::<0x2e>),
        (0x005d_8b10, logged::<0x2f>),
        (0x00a6_9400, logged::<0x33>),
        (0x0063_3c90, logged::<0x34>),
        (0x00ec_658f, logged::<0x35>),
        (0x0055_8310, logged::<0x36>),
        (0x0044_0460, logged::<0x37>),
        (0x0047_6c90, logged::<0x38>),
        (0x0054_68f0, logged::<0x39>),
        (0x0045_18e0, logged::<0x3a>),
        (0x005f_9ad0, logged::<0x3b>),
        (0x005f_9af0, logged::<0x3c>),
        (0x0070_ec90, logged::<0x3d>),
        (0x004e_1bc0, logged::<0x3e>),
        (0x004e_2190, logged::<0x3f>),
    ] {
        e.register(addr, f);
    }
    for (addr, f) in [
        (
            0x004e_2120u32,
            logged::<0x40> as fn(&mut Engine, &[u32]) -> Ret,
        ),
        (0x0070_5910, logged::<0x44>),
        (0x0055_85e0, logged::<0x45>),
        (0x0070_6e70, logged::<0x46>),
        (0x00b4_f540, pass_logged::<0x47>),
        (0x004e_bbc0, logged::<0x49>),
        (0x00b8_b390, logged::<0x4a>),
        (0x005b_9b00, logged::<0x4c>),
        (0x00b6_3a90, logged::<0x4d>),
        (0x0087_4c10, logged::<0x4f>),
        (0x0087_5110, logged::<0x50>),
        (0x00a6_fdb0, logged::<0x52>),
        (0x00b8_b1e0, logged::<0x53>),
        (0x0087_5fd0, logged::<0x54>),
        (0x0045_3470, logged::<0x55>),
        (0x005b_ac20, logged::<0x56>),
        (0x0070_5a00, logged::<0x57>),
        (0x00b5_40d0, pass_logged::<0x5a>),
        (0x0071_48c0, pass_logged::<0x5b>),
        (0x0087_6850, logged::<0x5c>),
    ] {
        e.register(addr, f);
    }
    // The world pass's and the smaller passes' callees.
    for (addr, f) in [
        (
            0x0066_b0d0u32,
            logged::<0x5d> as fn(&mut Engine, &[u32]) -> Ret,
        ),
        (0x0080_0f30, logged::<0x5e>),
        (0x00b6_b790, logged::<0x5f>),
        (0x00b9_8380, logged::<0x60>),
        (0x004e_ced0, logged::<0x61>),
        (0x004e_9510, logged::<0x62>),
        (0x008b_bc10, logged::<0x63>),
        (0x00ba_3840, logged::<0x64>),
        (0x00ba_3770, logged::<0x65>),
        (0x004a_0fd0, logged::<0x66>),
        (0x00b6_bee0, logged::<0x67>),
        (0x00b6_c0d0, logged::<0x68>),
        (0x00b6_4570, logged::<0x69>),
        (0x004a_d0c0, logged::<0x6a>),
        (0x004a_d1d0, logged::<0x6b>),
        (0x00b6_5550, logged::<0x6c>),
        (0x00b6_51e0, logged::<0x6d>),
        (0x00ba_39a0, logged::<0x6e>),
        (0x004e_9bb0, logged::<0x6f>),
        (0x00b6_5ec0, logged::<0x70>),
        (0x0064_2860, logged::<0x71>),
        (0x0040_4f70, logged::<0x72>),
        (0x00b6_ba20, logged::<0x73>),
        (0x00b6_b930, logged::<0x74>),
        (0x00a8_9af0, logged::<0x75>),
        (0x004f_b0b0, logged::<0x76>),
        (0x00b8_03b0, logged::<0x77>),
        (0x005b_ac50, logged::<0x78>),
        (0x008c_80e0, logged::<0x79>),
        (0x0064_26a0, logged::<0x7a>),
        (0x00b6_bfc0, logged::<0x7b>),
        (0x0048_f200, logged::<0x7c>),
        (0x004e_d900, logged::<0x7e>),
        (0x004a_1a30, logged::<0x80>),
        (0x00ba_3390, logged::<0x81>),
        (0x0045_c4c0, own_word::<0x82, 0x40>),
        (0x00c4_9850, logged::<0x83>),
        (0x00b5_4ac0, logged::<0x84>),
        (0x004d_c540, logged::<0x85>),
        (0x004a_0eb0, logged::<0x86>),
        (0x004a_0f60, logged::<0x87>),
        (0x00b5_e870, logged::<0x88>),
        (0x009b_4440, own_word::<0x89, 0x44>),
        (0x00b5_ba80, logged::<0x8a>),
        (0x006a_b360, own_word::<0x8c, 0x48>),
        (0x0076_b610, own_word::<0x8d, 0x4c>),
        (0x007d_6bb0, own_word::<0x8e, 0x50>),
        (0x0045_7070, own_word::<0x8f, 0x54>),
        (0x009d_9f20, own_word::<0x90, 0x58>),
    ] {
        e.register(addr, f);
    }
    // The list's `AddTail` (the value is in the cell) and the list iterator's step (`0057cbe0`:
    // the item's data slot, the iterator moved to the item's next; items are `[next, data]`).
    e.register(0x004e_d8c0, |e, a| {
        log(e, 0x7d, a[0]);
        let value = e.mem.u32(a[1]);
        log(e, 0x7d, value);
        ret(0)
    });
    // The culling process's shared add: logged, answers the geometry's word +0x5c.
    e.register(0x00c4_f320, |e, a| {
        log(e, 0x91, a[0]);
        log(e, 0x91, a[1]);
        ret(e.mem.u32(a[1].wrapping_add(0x5c)))
    });
    e.register(0x0057_cbe0, |e, a| {
        let item = e.mem.u32(a[1]);
        log(e, 0x8b, item);
        let next = e.mem.u32(item);
        e.mem.set_u32(a[1], next);
        ret(item + 4)
    });
    // The actor tests and the process's node answer from the object's own words.
    e.register(0x008c_51c0, own_word::<0x30, 0x2f0>);
    e.register(0x0087_f200, own_word::<0x31, 0x2f4>);
    e.register(0x00a5_bdd0, own_word::<0x32, 0x2f8>);
    // The constants the getters and the code read.
    e.mem.set_u32(FADE_TIME, ONE);
    e.mem.set_u64(FADE_LOW, 0.1f64.to_bits());
    e.mem.set_u64(FADE_HIGH, 0.9f64.to_bits());
    e.mem.set_u64(WEIGHT_CUTOFF, 0.25f64.to_bits());
    e.mem.set_u64(RANGE_SCALE, 2.0f64.to_bits());
    e.mem.set_u64(RATIO_SCALE, 1.0f64.to_bits());
    e.mem.set_u32(RENDERER, 0x0123_4560);
    e.mem.set_u32(TEXTURE_MANAGER, 0x0123_4570);
    e.mem.set_u32(EXTRA_KEY, 0x77);
    e.mem.set_u32(0x011f_4288, 0);
}

/// The families every test of this file runs with.
trait Common {
    fn common(self) -> Self;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family(&setup::SETUP)
            .goes_by_address(crate::SCENE_HELPERS)
            .family(&leaf::LEAVES)
            .ignore_calls(READ_IN_PLACE)
            .goes_by_address(&[0x00ba_0110, 0x00a5_9c60])
            // The lights family's shadow-light calls (the fade restart, the position, the camera, the
            // slot, the fence, the light update, the end of the update), the shader family's shadow
            // maps and the scene node family's list add at the head and move (batch 5).
            .goes_by_address(&[
                0x00b9_bb10,
                0x00b9_d150,
                0x00b9_e970,
                0x00b9_dfc0,
                0x00b9_fba0,
                0x00b5_d300,
                0x00ba_02b0,
                0x00b6_d4c0,
                0x00c1_b4a0,
                0x00b7_02e0,
            ])
            // The other families' members the world pass calls typed: the culling process's frustum,
            // the shared add and the always-rendered objects (culling), the shadow scene node's
            // `PreOnVisible` (scene node), the node's children (multibound, dispatch), the camera's
            // rotation column (draw) and the point difference (pathing).
            .goes_by_address(&[
                0x00a6_94a0,
                0x00c4_f320,
                0x00c5_b5a0,
                0x00c5_b5d0,
                0x00b5_e870,
                0x0045_bc00,
                0x0043_b480,
                0x0043_b4a0,
                0x0045_bba0,
                0x0043_9ef0,
            ])
            // The culling and shader families' members the set-up calls typed: the scene graph's field of
            // view, the shader manager's field of view, accumulator and counters, the accumulator's count,
            // the rendering system's task and its threads' stages (their own tests).
            .goes_by_address(&[
                0x00c5_2020,
                0x00b5_4000,
                0x00b5_4ac0,
                0x00b5_40d0,
                0x00b6_3a90,
                0x00ba_3390,
                0x00ba_30f0,
                0x00ba_3130,
            ])
            // The scene node family's members the set-up calls typed: its passes, the counted list's
            // `RemoveAll`, the list move and the shadow scene set.
            .goes_by_address(&[
                0x00b5_b1f0,
                0x00b5_ba80,
                0x00b5_b880,
                0x00e7_4d40,
                0x00b5_a8d0,
                0x00b5_af30,
            ])
            .max_calls(MAX_CALLS)
    }
}

/// A light's `NiLight` (or geometry): an object with its flags word.
fn flagged(e: &mut Engine, culled: bool) -> u32 {
    let o = object(e);
    e.mem.set_u32(o + 0x30, u32::from(culled) | 0x40);
    o
}

/// A shadow light from pattern `k`: its geometry (`spLight`) and source (`spShadowScene`), each
/// missing, culled or not; its target, elapsed time, weight and count; a dynamic shadow map (with its
/// reference count) or none.
fn light(e: &mut Engine, k: u32, floats: &[u32; 3]) -> u32 {
    let l = object(e);
    let geometry = match k % 3 {
        0 => 0,
        1 => flagged(e, false),
        _ => flagged(e, true),
    };
    let source = match (k / 3) % 3 {
        0 => 0,
        1 => flagged(e, false),
        _ => flagged(e, true),
    };
    if source != 0 {
        // The source's position and a bound.
        for (i, w) in [ONE, TWO, HALF].iter().enumerate() {
            e.mem.set_u32(source + 0x8c + 4 * i as u32, *w);
        }
        let bound = e.mem.alloc(0x10);
        e.mem.set_u32(bound + 0xc, ONE);
        e.mem.set_u32(source + 0x20, bound);
    }
    e.mem.set_u32(l + 0xf8, geometry);
    e.mem.set_u32(l + 0x128, source);
    e.mem.set_u32(l + 0xd8, floats[0]);
    e.mem.set_u32(l + 0xdc, floats[1]);
    e.mem.set_u32(l + 0xd4, floats[2]);
    e.mem
        .set_u16(l + 0x110, if (k / 9) % 4 == 3 { 0xff } else { 2 });
    if (k / 9) % 2 == 1 {
        let map = object(e);
        e.mem.set_u32(map + 4, (k / 18) % 2 + 1);
        e.mem.set_u32(l + 0x10c, map);
    }
    l
}

/// The float triples the lights take in turn (target, elapsed, weight).
const LIGHT_FLOATS: [[u32; 3]; 6] = [
    [0, HALF, ONE],
    [ONE, HALF, HALF],
    [TENTH, ONE, 0x3e00_0000],
    [0xbf80_0000, 0x3e80_0000, NAN],
    [0x3f66_6666, TWO, TWO],
    [NAN, NAN, 0x3e80_0000],
];

/// The shadow scene node holding `lights` in its shadow-light list (null elements where a light is
/// 0), the fences at items `active` and `fading` (none past the end), set as entry 0 of the table.
fn scene_node(e: &mut Engine, lights: &[u32], active: usize, fading: usize) -> u32 {
    let node = object(e);
    let mut items = Vec::new();
    for &l in lights {
        items.push(e.mem.alloc(0xc));
        let item = *items.last().unwrap();
        e.mem.set_u32(item + 8, l);
    }
    for (i, &item) in items.iter().enumerate() {
        let next = items.get(i + 1).copied().unwrap_or(0);
        let previous = if i == 0 { 0 } else { items[i - 1] };
        e.mem.set_u32(item, next);
        e.mem.set_u32(item + 4, previous);
    }
    e.mem
        .set_u32(node + 0xc0, items.first().copied().unwrap_or(0));
    e.mem
        .set_u32(node + 0xc4, items.last().copied().unwrap_or(0));
    e.mem.set_u32(node + 0xc8, items.len() as u32);
    e.mem
        .set_u32(node + 0xd0, items.get(active).copied().unwrap_or(0));
    e.mem
        .set_u32(node + 0xd4, items.get(fading).copied().unwrap_or(0));
    e.mem.set_u32(SCENE_NODE_TABLE, node);
    node
}

/// `n` lights from pattern `k`, every fifth one null.
fn lights(e: &mut Engine, n: u32, k: u32) -> Vec<u32> {
    (0..n)
        .map(|i| {
            if (i + k) % 5 == 4 {
                0
            } else {
                light(e, i * 7 + k, &LIGHT_FLOATS[((i + k) % 6) as usize])
            }
        })
        .collect()
}

#[test]
fn setup_first_and_next_shadow_light() {
    // The list's length; the pattern of its lights (some null, some without an `NiLight`). The walk:
    // the first call, then the next until it answers 0 or eight calls.
    Diff::new(entry!(
        0x00b5_afc0,
        lists::first_shadow_light(Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 5]), Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case: &Case| {
        stand_ins(e);
        let l = lights(e, case.word(0), case.word(1));
        vec![scene_node(e, &l, 9, 9)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00b5_b010, lists::next_shadow_light(Ptr<_>) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 2, 5]),
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 1, 2, 9]),
        ])
        .setup(|e, case: &Case| {
            stand_ins(e);
            let l = lights(e, case.word(0), case.word(1));
            let node = scene_node(e, &l, 9, 9);
            // The iterator on item `case.word(2)` (none past the end).
            let mut item = e.mem.u32(node + 0xc0);
            for _ in 0..case.word(2) {
                if item != 0 {
                    item = e.mem.u32(item);
                }
            }
            e.mem.set_u32(node + 0xcc, item);
            vec![node]
        })
        .run()
        .assert_same();
}

#[test]
fn setup_drop_shadow_maps() {
    // The list's length and its lights' pattern (maps held once or twice, none, no `NiLight`).
    Diff::new(entry!(0x00b5_b060, lists::drop_lit_shadow_maps(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 3, 6]), Input::Of(&[0, 1, 2, 3, 4, 9])])
        .setup(|e, case: &Case| {
            stand_ins(e);
            let l = lights(e, case.word(0), case.word(1));
            vec![scene_node(e, &l, 1, 0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_c3c0, lists::drop_shadow_maps(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 3, 6]), Input::Of(&[0, 1, 2, 3, 4, 9])])
        .setup(|e, case: &Case| {
            stand_ins(e);
            let l = lights(e, case.word(0), case.word(1));
            vec![scene_node(e, &l, 1, 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn setup_shadow_light_of() {
    // The list (empty, or lights some of which have the object as their shadow scene); which object
    // is asked for (one in the list, the null object, a new one); the object's reference count.
    Diff::new(entry!(
        0x00b5_cbd0,
        lists::shadow_light_of(Ptr<_>, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 3, 6]),
        Input::Of(&[0, 1, 2]),
        // The allocation succeeds (a failed one makes the exe and both versions read the null
        // light's members: a stop, nothing to compare).
        Input::Of(&[1]),
        Input::Of(&[1, 2]),
    ])
    .setup(|e, case: &Case| {
        stand_ins(e);
        let l = lights(e, case.word(0), 1);
        // Every light in the shadow list has its `NiLight` (a found one has its flags changed).
        for &x in l.iter().filter(|&&x| x != 0) {
            if e.mem.u32(x + 0xf8) == 0 {
                let ni = flagged(e, false);
                e.mem.set_u32(x + 0xf8, ni);
            }
        }
        let node = scene_node(e, &l, 9, 9);
        let object = match case.word(1) {
            0 => l
                .iter()
                .rev()
                .find(|&&x| x != 0)
                .map(|&x| e.mem.u32(x + 0x128))
                .unwrap_or(0),
            1 => 0,
            _ => {
                let o = object(e);
                e.mem.set_u32(o + 4, case.word(3));
                o
            }
        };
        e.mem.set_u32(LOG + 0x3a08, case.word(2) ^ 1);
        e.mem.set_u32(0x011f_9ea4, 1);
        vec![node, object]
    })
    .run()
    .assert_same();
}

#[test]
fn setup_sort_shadow_lights() {
    // The list's length and lights; the fences (both, neither, only one); the light given (one of the
    // list or none); the fade time; floats for the lights' targets and elapsed times.
    Diff::new(entry!(0x00b5_cde0, lists::sort_shadow_lights(Ptr<_>, u32)))
        .common()
        .inputs(&[
            Input::Of(&[0, 2, 6, 9]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[ONE, HALF, 0, NAN]),
            Input::F32,
            Input::F32Swept(HALF),
        ])
        .max_cases(400)
        .float_sweep(64)
        .setup(|e, case: &Case| {
            stand_ins(e);
            let mut l = lights(e, case.word(0), case.word(1));
            // Every light in the shadow list has its `NiLight` (the sort reads its flags).
            for &x in l.iter().filter(|&&x| x != 0) {
                if e.mem.u32(x + 0xf8) == 0 {
                    let ni = flagged(e, false);
                    e.mem.set_u32(x + 0xf8, ni);
                }
            }
            // The case's floats on the second light.
            if let Some(&x) = l.iter().skip(1).find(|&&x| x != 0) {
                e.mem.set_u32(x + 0xd8, case.f32(4).to_bits());
                e.mem.set_u32(x + 0xdc, case.f32(5).to_bits());
            }
            let (active, fading) = match case.word(1) {
                0 => (2, 1),
                1 => (9, 9),
                2 => (9, 0),
                _ => (1, 9),
            };
            let node = scene_node(e, &l, active, fading);
            e.mem.set_u32(FADE_TIME, case.word(3));
            let given = match case.word(2) {
                0 => 0,
                1 => l.iter().copied().find(|&x| x != 0).unwrap_or(0),
                _ => l.pop().unwrap_or(0),
            };
            vec![node, given]
        })
        .run()
        .assert_same();
}

#[test]
fn setup_sort_share_at_the_low_limit() {
    // A fading light whose share of the fade lands exactly on `low` (0.25, a float), just below
    // and just above it: only a share ABOVE `low` moves the light after the active fence. The
    // target at least `high` (1.0) and the elapsed time below the fade time (1.0), so the share is
    // the elapsed time.
    Diff::new(entry!(0x00b5_cde0, lists::sort_shadow_lights(Ptr<_>, u32)))
        .common()
        .inputs(&[
            Input::Of(&[0x3e80_0000, 0x3e7f_ffff, 0x3e80_0001, 0x3f40_0000]),
            Input::Of(&[ONE]),
        ])
        .setup(|e, case: &Case| {
            stand_ins(e);
            e.mem.set_u64(FADE_LOW, 0.25f64.to_bits());
            let l: Vec<u32> = (0..4)
                .map(|i| {
                    let ni = flagged(e, false);
                    let x = object(e);
                    e.mem.set_u32(x + 0xf8, ni);
                    e.mem
                        .set_u32(x + 0xd8, if i == 2 { case.word(1) } else { HALF });
                    e.mem
                        .set_u32(x + 0xdc, if i == 2 { case.word(0) } else { TWO });
                    x
                })
                .collect();
            // The active fence on the last light, so a light moved after it changes the order.
            vec![scene_node(e, &l, 3, 0), 0]
        })
        .run()
        .assert_same();
}

/// The world `prepare` runs in, from the case: the depth-pass answers, the request and the state;
/// the shadows setting and the caster limit (interior or exterior); the player's tests; the actors;
/// the lights; the saved object and its setting; the add-objects setting.
fn prepare_world(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    let k = case.word(5);
    e.mem.set_u32(LOG + 0x3a00, case.word(0));
    e.mem.set_u8(DEPTH_REQUEST, (case.word(1) & 1) as u8);
    e.mem.set_u8(DEPTH_STATE, (case.word(1) >> 1) as u8);
    e.mem.set_u8(SETTING_SHADOWS + 4, (case.word(2) & 1) as u8);
    let world = e.mem.alloc(0x40);
    e.mem.set_u32(world + 0x34, case.word(3) & 1);
    e.mem.set_u32(WORLD, world);
    let limit = case.word(3) >> 1;
    e.mem.set_u32(SETTING_LIMIT_INTERIOR + 4, limit);
    e.mem.set_u32(SETTING_LIMIT_EXTERIOR + 4, limit + (k & 1));
    e.mem.set_u32(RENDER_FLAGS, 0x31);
    // The player: seen (+0x64a) or in vanity mode, refractive or not, its two models (the first-person
    // one missing in some cases).
    let player = object(e);
    e.mem.set_u8(player + 0x64a, (case.word(4) & 1) as u8);
    e.mem.set_u8(VANITY_ACTIVE, ((case.word(4) >> 1) & 1) as u8);
    e.mem.set_u32(player + 0x2f0, (case.word(4) >> 2) & 1);
    let third = flagged(e, false);
    let first = if k % 3 == 2 {
        0
    } else {
        flagged(e, k % 2 == 1)
    };
    e.mem.set_u32(player + 0x1e0, third);
    e.mem.set_u32(player + 0x1e4, first);
    e.mem.set_u32(PLAYER, player);
    // The actors: each with a process (or none), the process's +0x18, the tests, the kind, a node
    // (or none: the zero point) and a bound of the process.
    let n = 6 + k % 3;
    for i in 0..n {
        let actor = object(e);
        let bits = (i * 5 + k) % 32;
        let process = if bits % 7 == 6 { 0 } else { object(e) };
        answer(e, actor, 0x1d0, process);
        answer(e, actor, 0x214, if bits % 5 == 4 { 4 } else { 1 });
        e.mem.set_u32(actor + 0x2f0, u32::from(bits % 9 == 8));
        e.mem.set_u32(actor + 0x2f4, u32::from(bits % 6 != 5));
        if process != 0 {
            e.mem.set_u32(process + 0x18, u32::from(bits % 8 != 7));
            let node = if bits % 4 == 3 { 0 } else { e.mem.alloc(0x30) };
            if node != 0 {
                let f = [ONE, 0x4120_0000, HALF, NAN, 0xc0a0_0000][(bits % 5) as usize];
                e.mem.set_u32(node + 0x18, f);
                e.mem.set_u32(node + 0x1c, TWO);
                e.mem.set_u32(node + 0x20, HALF);
            }
            e.mem.set_u32(process + 0x2f8, node);
            let bound = e.mem.alloc(0x10);
            let radius = [HALF, 0x4180_0000, 0x4120_0000, NAN][(bits % 4) as usize];
            e.mem.set_u32(bound + 0xc, radius);
            e.mem.set_u32(process + 0x20, bound);
        }
        e.mem.set_u32(HIGH_PROCESS_LIST + 0x88 + 4 * i, actor);
    }
    e.mem.set_u32(HIGH_PROCESS_LIST + 0x150, n);
    // The camera root with its conversation target and sky.
    let root = object(e);
    let target = object(e);
    let sky = object(e);
    e.mem.set_u32(root + 0xb4, target);
    e.mem.set_u32(root + 0xac, sky);
    e.mem.set_u32(CAMERA_ROOT, root);
    // The saved object (or none) and its setting; the add-objects setting.
    let saved = if case.word(6) & 1 == 1 {
        flagged(e, case.word(6) & 2 != 0)
    } else {
        0
    };
    e.mem.set_u32(SAVED_OBJECT, saved);
    e.mem
        .set_u8(SETTING_KEEP_SAVED + 4, ((case.word(6) >> 2) & 1) as u8);
    e.mem.set_u8(SETTING_ADD_OBJECTS + 4, (k & 1) as u8);
    let l = lights(e, 3 + k % 5, k);
    scene_node(e, &l, 1, 0);
    e.mem.set_u32(0x011f_9ea4, 1);
    vec![object(e)]
}

#[test]
fn setup_prepare() {
    // The depth-pass answers (one bit a call); the request and remembered state; the shadows setting;
    // the world's interior word and the limit (0 to 3); the player's tests; the pattern of the
    // actors, lights and models; the saved object.
    Diff::new(entry!(0x0087_1290, shadows::prepare(Ptr<_>)))
        .common()
        .inputs(&[
            Input::Of(&[7, 0, 1, 2, 3, 5, 6]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Flag,
            Input::Of(&[2, 0, 1, 3, 4, 5, 6, 7]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
            Input::Of(&[0, 1, 3, 5, 7]),
        ])
        .max_cases(600)
        .setup(prepare_world)
        .run()
        .assert_same();
}

#[test]
fn setup_frame_target() {
    // The interface's offscreen flag; `skip_new_target`; the screen (none or one); the renderer's own
    // group; the target's sizes against the renderer's (the same, the width or the height apart, no
    // size object); floats in the ratio's scale.
    Diff::new(entry!(
        0x0087_2f50,
        frame::frame_target(Ptr<_>, u32, u32, u8, u8) -> u32
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0x3ff0_0000, 0x3fe0_0000, 0x4000_0000]),
    ])
    .setup(|e, case: &Case| {
        stand_ins(e);
        e.mem.set_u8(INTERFACE_OFFSCREEN, case.word(0) as u8);
        e.mem.set_u64(RATIO_SCALE, u64::from(case.word(5)) << 32);
        let renderer = object(e);
        answer(e, renderer, 0xc8, 0x55);
        // The target from the manager, its first `NiPointer` holding the object with the sizes.
        let target = object(e);
        let sizes = object(e);
        let (w, h) = match case.word(4) {
            0 => (640, 480),
            1 => (320, 480),
            _ => (640, 240),
        };
        answer(e, sizes, 0x94, w);
        answer(e, sizes, 0x98, h);
        if case.word(4) != 3 {
            e.mem.set_u32(target + 0x30, sizes);
        }
        set_logged(e, 0x1b, target);
        set_logged(e, 0x1d, 640);
        set_logged(e, 0x1e, 480);
        let root = object(e);
        let v = object(e);
        e.mem.set_u32(root + 0xac, v);
        e.mem.set_u32(CAMERA_ROOT, root);
        set_logged(e, 0x21, 0x66);
        let screen = if case.word(2) == 1 { object(e) } else { 0 };
        vec![object(e), renderer, screen, case.word(1), case.word(3)]
    })
    .run()
    .assert_same();
}

/// The world frame's world, from the case (on top of `stand_ins`): the player's first-person model
/// culled or not; the world's object +0x68 for the accumulator and its mode; the camera root and
/// the two `NiPointer` globals; the water reflections' setting and answers; the HUD's margins and
/// the Eyefinity bytes; the water group's level; the image-space bit 9 and its setting; the
/// interface's offscreen flag and the held object; the picked reference.
fn world_world(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    let k = case.word(1);
    let main = object(e);
    e.mem.set_u8(main + 0x9c, (k & 1) as u8);
    // The player and its first-person model (culled from bit 1).
    let player = object(e);
    let model = flagged(e, k & 2 != 0);
    e.mem.set_u32(player + 0x1e4, model);
    let v = flagged(e, false);
    e.mem.set_u32(player + 0x1e0, v);
    e.mem.set_u32(PLAYER, player);
    // The world: +0x34 from bit 2, +0x68 an object whose +0x28 is the accumulator (from bit 3).
    let world = object(e);
    e.mem.set_u32(world + 0x34, (k >> 2) & 1);
    let highest = object(e);
    let accumulator = if k & 8 != 0 { flagged(e, false) } else { 0 };
    if accumulator != 0 {
        // The accumulator's owner through its `NiPointer` +0xc.
        let v = flagged(e, k & 0x10 != 0);
        e.mem.set_u32(accumulator + 0xc, v);
    }
    e.mem.set_u32(highest + 0x28, accumulator);
    e.mem.set_u32(world + 0x68, highest);
    e.mem.set_u32(WORLD, world);
    set_logged(e, 0x38, 2 + (k >> 5) % 2);
    // The camera root, its child, and the two `NiPointer` globals' objects.
    let root = object(e);
    let v = object(e);
    e.mem.set_u32(root + 0xac, v);
    let v = object(e);
    e.mem.set_u32(root + 0xb4, v);
    e.mem.set_u32(CAMERA_ROOT, root);
    for slot in [0x011d_eb34u32, 0x011d_eda4] {
        let o = object(e);
        e.mem.set_u32(slot, o);
    }
    let v = object(e);
    set_logged(e, 0x36, v);
    e.mem.set_u8(0x011d_ed80 + 4, ((k >> 6) & 1) as u8);
    // The water reflections.
    e.mem.set_u8(0x011c_7adc + 4, (case.word(2) & 1) as u8);
    set_logged(e, 0x39, (case.word(2) >> 1) & 1);
    set_logged(e, 0x3a, (case.word(2) >> 2) & 1);
    let water = e.mem.alloc(0x10);
    e.mem.set_u32(water, case.word(2) % 5 * 4);
    set_logged(e, 0x3d, water);
    let scene = object(e);
    e.mem.set_u32(SCENE_NODE_TABLE, scene);
    // The margins and the Eyefinity bytes.
    let hud = if case.word(3) & 1 != 0 {
        let h = e.mem.alloc(0x200);
        e.mem.set_u8(h + 0x1fc, ((case.word(3) >> 1) & 1) as u8);
        h
    } else {
        0
    };
    e.mem.set_u32(0x011d_96c0, hud);
    e.mem.set_u8(0x011c_70ed, ((case.word(3) >> 2) & 1) as u8);
    e.mem.set_u8(0x011c_70ee, 1);
    e.mem.set_u32(0x011d_ea90, 0x3faa_aaab);
    e.mem.set_u64(0x0101_1588, 0.75f64.to_bits());
    set_logged(e, 0x1d, 1280);
    set_logged(e, 0x1e, 720);
    // The water group, bit 9 and its setting, the refraction answers.
    let group = e.mem.alloc(0x80);
    e.mem.set_u32(
        group + 0x70,
        [0, ONE, NAN, 0xbf80_0000][(case.word(4) % 4) as usize],
    );
    set_logged(e, 0x49, group);
    set_logged(e, 0x4a, (case.word(4) >> 2) & 1);
    e.mem
        .set_u8(0x011d_eadc + 4, ((case.word(4) >> 3) & 1) as u8);
    set_logged(e, 0x4c, (case.word(4) >> 1) & 1);
    set_logged(e, 0x4d, case.word(4) & 1);
    let v = object(e);
    e.mem.set_u32(main + 0x88, v);
    // The first-person, overlay and second accumulators the passes hold.
    for at in [0x8c, 0x90, 0x94] {
        let v = object(e);
        e.mem.set_u32(main + at, v);
    }
    // The interface object and its pointer test (bit 6 of word 5), its own pointer empty.
    let interface = e.mem.alloc(0x200);
    e.mem.set_u8(interface + 0x118, 1);
    set_logged(e, 0x44, interface);
    set_logged(e, 0x45, (case.word(5) >> 6) & 1);
    // The interface: offscreen flag, the held object and its answer, the pipboy.
    e.mem.set_u8(INTERFACE_OFFSCREEN, (case.word(5) & 1) as u8);
    let held = if case.word(5) & 2 != 0 { object(e) } else { 0 };
    e.mem.set_u32(0x011c_7810, held);
    set_logged(e, 0x55, (case.word(5) >> 2) & 1);
    set_logged(e, 0x57, (case.word(5) >> 3) & 1);
    // The picked reference: none, or one whose +0x28 is a reference with a node.
    let picked = if case.word(6) != 0 {
        let p = object(e);
        let reference = if case.word(6) == 2 { object(e) } else { 0 };
        if reference != 0 {
            let node = object(e);
            words_at(e, node + 0x8c, &[ONE, TWO, HALF]);
            answer(e, reference, 0x4, node);
        }
        e.mem.set_u32(p + 0x28, reference);
        p
    } else {
        0
    };
    e.mem.set_u32(0x011d_ea20, picked);
    let renderer = object(e);
    e.mem.set_u32(RENDERER, renderer);
    let v = object(e);
    e.mem.set_u32(0x011f_91ac, v);
    // The offscreen target the texture manager hands out (its sizes object missing: size 0).
    let v = object(e);
    set_logged(e, 0x1b, v);
    set_logged(e, 0x26, case.word(1) >> 7);
    let target = if case.word(5) & 0x10 != 0 {
        object(e)
    } else {
        0
    };
    vec![main, target, case.word(0)]
}

fn words_at(e: &mut Engine, at: u32, w: &[u32]) {
    for (i, v) in (0u32..).zip(w) {
        e.mem.set_u32(at + 4 * i, *v);
    }
}

#[test]
fn setup_world_frame() {
    // `skip_world`; the pattern of the player, world, accumulator and camera; the water
    // reflections; the margins; the water group and refraction; the interface; the picked reference.
    Diff::new(entry!(0x0087_0bd0, world::world_frame(Ptr<_>, u32, u8)))
        .common()
        .ignore_calls(&[
            0x004e_3270,
            0x0040_3e20,
            0x0043_c490,
            0x0070_5100,
            0x0070_9cb0,
            0x004d_e080,
        ])
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 8, 0x18, 0x1f, 0x48, 0x2a, 0x7f, 0xc5]),
            Input::Of(&[0, 1, 3, 5, 7]),
            Input::Of(&[0, 1, 3, 7]),
            Input::Of(&[0, 1, 5, 0xe, 0xf, 6]),
            Input::Of(&[0, 1, 3, 7, 0xf, 0x10, 0x15, 0x40, 0x55]),
            Input::Of(&[0, 1, 2]),
        ])
        .max_cases(500)
        .setup(world_world)
        .run()
        .assert_same();
}

#[test]
fn setup_world_parts() {
    // The three set-up calls on their own, over the same world.
    let inputs = [
        Input::Flag,
        Input::Of(&[0, 8, 0x18, 0x1f, 0x48, 0x2a, 0x7f, 0xc5]),
        Input::Of(&[0, 1, 3, 5, 7]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
    ];
    let first_only = |e: &mut Engine, case: &Case| {
        let mut v = world_world(e, case);
        v.truncate(1);
        set_logged(e, 0x27, case.word(0));
        set_logged(e, 0x28, case.word(2) & 1);
        v
    };
    Diff::new(entry!(0x0087_2ad0, world::frame_begin(Ptr<_>)))
        .common()
        .inputs(&inputs)
        .setup(first_only)
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_2b00, world::camera_setup(Ptr<_>) -> u32))
        .common()
        .ignore_calls(&[0x0043_c490])
        .inputs(&inputs)
        .setup(first_only)
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_27d0, world::water_stages(Ptr<_>)))
        .common()
        .inputs(&inputs)
        .setup(first_only)
        .run()
        .assert_same();
}

// ---- The world pass (`00873200`), its getters and the world frame's smaller passes ----

/// A scene graph leaf: an object whose object slot (+0xc) answers 0, culled when `culled`.
fn leaf_object(e: &mut Engine, culled: bool) -> u32 {
    let o = flagged(e, culled);
    answer(e, o, 0xc, 0);
    o
}

/// A node with `children` (its object slot answers itself; the children array at +0x9c), culled when
/// `culled`.
fn node_object(e: &mut Engine, children: &[u32], culled: bool) -> u32 {
    let n = flagged(e, culled);
    answer(e, n, 0xc, n);
    let count = children.len() as u32;
    let slots = e.mem.alloc(4 * count.max(1));
    words_at(e, slots, children);
    e.mem.set_u32(n + 0xa0, slots);
    for at in [0xa4, 0xa6, 0xa8] {
        e.mem.set_u16(n + at, count as u16);
    }
    n
}

/// `n` leaves, leaf `i` culled when bit `i` of `culled` is set and missing when bit `i` of `missing`.
fn leaves(e: &mut Engine, n: u32, culled: u32, missing: u32) -> Vec<u32> {
    (0..n)
        .map(|i| {
            if (missing >> i) & 1 != 0 {
                0
            } else {
                leaf_object(e, (culled >> i) & 1 != 0)
            }
        })
        .collect()
}

/// A list of `[next, data]` items holding `data`, as its head word's address.
fn item_list(e: &mut Engine, data: &[u32]) -> u32 {
    let head = e.mem.alloc(4);
    let mut next = 0;
    for d in data.iter().rev() {
        let item = e.mem.alloc(8);
        e.mem.set_u32(item, next);
        e.mem.set_u32(item + 4, *d);
        next = item;
    }
    e.mem.set_u32(head, next);
    head
}

/// A reference the interior's lists hold: its geometry (+0x40, shared when bit 0 of `k`), its +0xfc
/// word (bit 1) and `009b4440`'s answer (+0x44, bit 2).
fn listed_reference(e: &mut Engine, k: u32) -> u32 {
    let r = object(e);
    let geometry = leaf_object(e, false);
    e.mem.set_u32(geometry + 0x5c, k & 1);
    e.mem.set_u32(r + 0x40, geometry);
    e.mem.set_u32(r + 0xfc, (k >> 1) & 1);
    e.mem.set_u32(r + 0x44, (k >> 2) & 1);
    r
}

/// The shadow scene node for the sorted accumulation, from `shape`: its fixed children (0, 1, 4, 5,
/// 6), the group at 2 with three children, the group at 3 the exterior or interior spread walks, and
/// children 7 to 9; the portal graph's owner with its lists of holders and references; the byte
/// +0x1dc from `byte_1dc`. Shape 1 culls the exterior's middle node, 3 the interior's room group
/// (node 2 of group 3), 4 group 3 itself (otherwise as 0), so each spread's group test is reached.
fn sorted_scene_node(e: &mut Engine, shape: u32, byte_1dc: bool) -> u32 {
    let culled = [0, 0b0101, 0b1010, 0b0110][(shape % 4) as usize];
    let missing = [0, 0b1000, 0b0001, 0][(shape % 4) as usize];
    let fixed = leaves(e, 7, culled, missing);
    let g2_children = leaves(e, 3, culled >> 1, missing >> 1);
    let g2 = node_object(e, &g2_children, shape == 3);
    // The exterior's walk: an outer node whose seventh item is a node (its children from the second).
    let mut items = leaves(e, 6, culled, missing);
    let inner_children = leaves(e, 3, culled >> 2, 0);
    items.push(node_object(e, &inner_children, false));
    let middle = node_object(e, &items, shape == 1);
    let other_leaf = leaf_object(e, false);
    // The interior's walk: node 2's children from 1 to 6 are nodes with children; node 7 too.
    let mut rooms = vec![leaf_object(e, false)];
    for i in 1..8u32 {
        let children = leaves(e, 3, culled >> (i % 3), missing >> (i % 2));
        rooms.push(node_object(e, &children, i == 5 && shape == 2));
    }
    let n2 = node_object(e, &rooms, shape == 3);
    let first = leaf_object(e, culled & 1 != 0);
    let second = leaf_object(e, false);
    let g3 = node_object(e, &[first, second, n2, middle, other_leaf], shape == 4);
    let tail = leaves(e, 3, culled >> 1, missing >> 2);
    let children = [
        fixed[0], fixed[1], g2, g3, fixed[4], fixed[5], fixed[6], tail[0], tail[1], tail[2],
    ];
    let node = node_object(e, &children, false);
    e.mem.set_u8(node + 0x1dc, u8::from(byte_1dc));
    // The portal graph's owner: holders (each with members) at +0x30, references at `007d6bb0`'s
    // answer (+0x50).
    let owner = object(e);
    let mut holders = Vec::new();
    for h in 0..3u32 {
        let holder = object(e);
        let refs: Vec<u32> = (0..3).map(|i| listed_reference(e, i + h + shape)).collect();
        let members = item_list(e, &refs);
        let members_holder = e.mem.alloc(0x60);
        e.mem.set_u32(members_holder, e.mem.u32(members));
        e.mem.set_u32(members_holder + 0x4c, u32::from(h == 1));
        e.mem.set_u32(holder + 0x48, members_holder);
        holders.push(if h == 2 && shape == 1 { 0 } else { holder });
    }
    let list = item_list(e, &holders);
    e.mem.set_u32(owner + 0x30, e.mem.u32(list));
    let refs: Vec<u32> = (0..4).map(|i| listed_reference(e, 7 - i)).collect();
    let list = item_list(e, &refs);
    e.mem.set_u32(owner + 0x50, list);
    // No portal graph only where the exe never asks its references (`007d6bb0` on a null owner).
    let graph_owner = if shape == 3 && !byte_1dc { 0 } else { owner };
    e.mem.set_u32(node + 0x1e0, graph_owner);
    node
}

/// The world pass's world. `k`: bit 0 the sorted accumulation, 1 an interior, 2 the scene node's byte
/// +0x1dc, 3 the camera motion test, 4 two threads, 5 the held objects, 6 the player's node culled; the
/// water group's level; the scene node's shape. Answers the `Main` object.
fn pass_world(e: &mut Engine, k: u32, level: u32, shape: u32) -> u32 {
    stand_ins(e);
    // The portal graph getter answers the node's +0x1e0 as the exe's does.
    e.register(0x0045_4b30, |e, a| ret(e.mem.u32(a[0] + 0x1e0)));
    let main = object(e);
    for at in [0x88, 0x8c, 0x90, 0x94] {
        let v = object(e);
        e.mem.set_u32(main + at, v);
    }
    let player = object(e);
    let model = flagged(e, k & 0x40 != 0);
    e.mem.set_u32(player + 0x1e4, model);
    e.mem.set_u32(player + 0x674, 0x42aa_0000);
    e.mem.set_u32(PLAYER, player);
    // The camera root, its child (the camera: position +0x8c, rotation from +0x68) and the target.
    let root = object(e);
    let camera = object(e);
    words_at(e, camera + 0x68, &[ONE, 0, 0, 0, ONE, 0, 0, 0, ONE]);
    words_at(e, camera + 0x8c, &[TWO, HALF, 0xc120_0000]);
    e.mem.set_u32(root + 0xac, camera);
    let target = object(e);
    e.mem.set_u32(root + 0xb4, target);
    e.mem.set_u32(CAMERA_ROOT, root);
    let v = object(e);
    e.mem.set_u32(0x011f_91ac, v);
    let group = e.mem.alloc(0x80);
    e.mem.set_u32(
        group + 0x70,
        [0, ONE, NAN, 0xbf80_0000][(level % 4) as usize],
    );
    set_logged(e, 0x49, group);
    e.mem.set_u8(0x011f_94b4, (k & 1) as u8);
    e.mem.set_u8(0x011f_94a9, ((k >> 3) & 1) as u8);
    e.mem.set_u32(0x011c_3ea4 + 4, 1 + ((k >> 4) & 1));
    // The camera's last position and direction, and the motion limit.
    words_at(e, 0x0120_03e0, &[ONE, ONE, 0xc120_0000]);
    words_at(e, 0x0120_03d4, &[ONE, 0, HALF]);
    e.mem.set_u64(0x0103_1148, 0.01f64.to_bits());
    for slot in [0x011c_7840u32, 0x011c_7810, 0x011c_781c] {
        let v = if k & 0x20 != 0 { object(e) } else { 0 };
        e.mem.set_u32(slot, v);
    }
    let node = sorted_scene_node(e, shape, k & 4 != 0);
    e.mem.set_u32(SCENE_NODE_TABLE, node);
    // The world: interior from bit 1, its current cell (`00457070`: +0x54) and that cell's portal
    // graph (`009d9f20`: +0x58) with two always-rendered objects, one missing.
    let world = object(e);
    e.mem.set_u32(world + 0x34, (k >> 1) & 1);
    let cell = object(e);
    let graph = e.mem.alloc(0x60);
    let always = e.mem.alloc(8);
    let v = leaf_object(e, false);
    words_at(e, always, &[v, 0]);
    e.mem.set_u32(graph + 0x40, always);
    e.mem.set_u16(graph + 0x48, 2);
    e.mem
        .set_u32(cell + 0x58, if shape == 2 { 0 } else { graph });
    e.mem.set_u32(world + 0x54, cell);
    e.mem.set_u32(WORLD, world);
    main
}

#[test]
fn setup_world_pass() {
    // The sun's object; `skip_pass`; the overlay; the pass's switches; the water level; the shape.
    Diff::new(entry!(
        0x0087_3200,
        pass::world_pass(Ptr<_>, u32, u32, u8, u8)
    ))
    .common()
    .ignore_calls(&[0x0045_4b30])
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Of(&[0, 1, 3, 5, 7, 8, 0x10, 0x20, 0x40, 0x7f, 0x2d, 0x13]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3, 4]),
    ])
    .max_cases(400)
    .setup(|e, case| {
        let main = pass_world(e, case.word(3), case.word(4), case.word(5));
        let object = if case.word(0) != 0 { object(e) } else { 0 };
        vec![main, object, 0x5a5a, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

/// A float as play has a camera's: its magnitude in 2^-7 to 2^4 (sign and mantissa kept), a NaN the quiet
/// NaN, zeros and infinities as they come: no quotient leaves the normal range, where the main
/// thread's 24-bit x87 division is a float division.
fn sane(bits: u32) -> u32 {
    let exponent = (bits >> 23) & 0xff;
    if exponent == 0xff && bits & 0x007f_ffff != 0 {
        return NAN;
    }
    if exponent == 0xff || bits & 0x7fff_ffff == 0 {
        return bits;
    }
    (bits & 0x807f_ffff) | ((120 + exponent % 12) << 23)
}

#[test]
fn setup_camera_motion() {
    // No camera, or one at the swept position and rotation, against last values with zeros.
    let inputs = [
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::F32Swept(TWO),
        Input::F32Swept(HALF),
        Input::F32Swept(ONE),
        Input::F32Swept(TENTH),
        Input::F32Swept(0xc120_0000),
    ];
    Diff::new(entry!(0x0087_44a0, pass::camera_motion(u32)))
        .common()
        .float_sweep(64)
        .allow_nan_payloads()
        .inputs(&inputs)
        .setup(|e, case| {
            stand_ins(e);
            words_at(e, 0x011a_9490, &[HALF, ONE, TWO]);
            let last = [[ONE, ONE, ONE], [TWO, 0, HALF], [TENTH, 0xbf80_0000, NAN]];
            words_at(e, 0x0120_03e0, &last[case.word(1) as usize]);
            words_at(e, 0x0120_03d4, &last[(case.word(1) as usize + 1) % 3]);
            e.mem.set_u64(0x0103_1148, 0.01f64.to_bits());
            e.mem.set_u8(0x0120_03cc, 7);
            if case.word(0) == 0 {
                return vec![0];
            }
            let camera = object(e);
            let f: Vec<u32> = (2..7).map(|i| sane(case.f32(i).to_bits())).collect();
            words_at(
                e,
                camera + 0x68,
                &[f[3], f[0], f[1], f[4], ONE, 0, f[2], 0, ONE],
            );
            words_at(e, camera + 0x8c, &[f[0], f[1], f[2]]);
            vec![camera]
        })
        .run()
        .assert_same();
}

#[test]
fn setup_pass_getters() {
    let words = [Input::Of(&[0, 1, 0x80, 0xff, 0x1234_5678])];
    let at = |n: usize| {
        move |e: &mut Engine, case: &Case| {
            stand_ins(e);
            let o = object(e);
            for off in [0xc0, 0xfc, 0x1dc] {
                e.mem.set_u32(o + off, case.word(0).rotate_left(off));
            }
            let mut v = vec![o, case.word(0)];
            v.truncate(n);
            v
        }
    };
    Diff::new(entry!(0x0087_4460, pass::set_operations(Ptr<_>, u32)))
        .common()
        .inputs(&words)
        .setup(at(2))
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_4480, pass::word_fc(Ptr<_>) -> u32))
        .common()
        .inputs(&words)
        .setup(at(1))
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_4650, pass::byte_1dc(Ptr<_>) -> u8))
        .common()
        .inputs(&words)
        .setup(at(1))
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0087_4670,
        pass::compound_frustum(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .inputs(&words)
    .setup(at(1))
    .run()
    .assert_same();
    // The held objects: none or one, for each of the three globals; the word to clear.
    let held = |e: &mut Engine, case: &Case| {
        stand_ins(e);
        for (i, slot) in [0x011c_7840u32, 0x011c_7810, 0x011c_781c, 0x011f_f0f0]
            .into_iter()
            .enumerate()
        {
            let v = if (case.word(0) >> i) & 1 != 0 {
                object(e)
            } else {
                0
            };
            e.mem.set_u32(slot, v);
        }
        set_logged(e, 0x55, case.word(0) >> 4);
        Vec::new()
    };
    let patterns = [Input::Of(&[0, 1, 2, 4, 7, 8, 0xf, 0x12, 0x1f])];
    Diff::new(entry!(0x0087_4690, pass::held_7840() -> u32))
        .common()
        .inputs(&patterns)
        .setup(held)
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_46a0, pass::held_7810() -> u32))
        .common()
        .inputs(&patterns)
        .setup(held)
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_46b0, pass::held_781c() -> u32))
        .common()
        .inputs(&patterns)
        .setup(held)
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_46c0, pass::clear_f0f0()))
        .common()
        .inputs(&patterns)
        .setup(held)
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_1260, pass::held_7810_set() -> bool))
        .common()
        .inputs(&patterns)
        .setup(held)
        .run()
        .assert_same();
    // The water group's level against the double zero (NaN, zeros of both signs, denormals).
    Diff::new(entry!(0x0087_1220, pass::group_active(Ptr<_>) -> bool))
        .common()
        .inputs(&[Input::F32])
        .setup(|e, case| {
            stand_ins(e);
            let group = e.mem.alloc(0x80);
            e.mem.set_u32(group + 0x70, case.f32(0).to_bits());
            vec![group]
        })
        .run()
        .assert_same();
    // The pass bytes.
    let bytes = [Input::Of(&[0, 1, 0xff]), Input::Of(&[0, 1, 0x80])];
    let none = |e: &mut Engine, case: &Case| {
        stand_ins(e);
        vec![case.word(0), case.word(1)]
    };
    Diff::new(entry!(0x0087_2dd0, pass::set_fc3_fc4(u8, u8)))
        .common()
        .inputs(&bytes)
        .setup(none)
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_2df0, pass::set_fc5(u8)))
        .common()
        .inputs(&bytes)
        .setup(none)
        .run()
        .assert_same();
}

/// The smaller passes' world: the `Main` object with its accumulators, the player (aiming from bit 0
/// of `k`, its node culled from bit 1, its fields of view), the camera root with its child (slot +0x48
/// answering a made object from bit 2) and target, the image-space manager and decal object, the
/// interface object (its pointer test from bit 3, its own pointer from bit 4, its byte +0x118 from bit
/// 5), the offscreen target (bit 6), `004e9510`'s answer (bit 7), the interface mode (4 from bit 8), the
/// player's field of view a signalling NaN (bit 9: the exe's `FLD`/`FSTP` pass it on quiet).
fn overlay_world(e: &mut Engine, k: u32) -> u32 {
    stand_ins(e);
    let main = object(e);
    for at in [0x88, 0x8c, 0x90, 0x94] {
        let v = object(e);
        e.mem.set_u32(main + at, v);
    }
    let player = object(e);
    let model = flagged(e, k & 2 != 0);
    e.mem.set_u32(player + 0x1e4, model);
    let fov = if k & 0x200 != 0 {
        0x7fa0_0000
    } else {
        0x42aa_0000
    };
    e.mem.set_u32(player + 0x674, fov);
    e.mem.set_u32(PLAYER, player);
    set_logged(e, 0x63, k & 1);
    set_logged(e, 0x2b, 0x4282_0000);
    let root = object(e);
    let child = object(e);
    let made = if k & 4 != 0 { object(e) } else { 0 };
    answer(e, child, 0x48, made);
    e.mem.set_u32(root + 0xac, child);
    let v = object(e);
    e.mem.set_u32(root + 0xb4, v);
    e.mem.set_u32(CAMERA_ROOT, root);
    for slot in [0x011f_91ac, 0x011f_9508] {
        let v = object(e);
        e.mem.set_u32(slot, v);
    }
    let v = object(e);
    set_logged(e, 0x49, v);
    set_logged(e, 0x65, 0x7e57);
    let interface = e.mem.alloc(0x200);
    let own = if k & 0x10 != 0 { object(e) } else { 0 };
    e.mem.set_u32(interface, own);
    e.mem.set_u8(interface + 0x118, ((k >> 5) & 1) as u8);
    set_logged(e, 0x44, interface);
    set_logged(e, 0x45, (k >> 3) & 1);
    let target = if k & 0x40 != 0 { object(e) } else { 0 };
    e.mem.set_u32(0x011d_eb38, target);
    let v = object(e);
    set_logged(e, 0x1b, v);
    set_logged(e, 0x62, (k >> 7) & 1);
    e.mem
        .set_u32(0x011f_2250 + 8, if k & 0x100 != 0 { 4 } else { 3 });
    let first = if k & 0x10 != 0 { object(e) } else { 0 };
    e.mem.set_u32(0x011c_7840, first);
    e.mem.set_u8(0x011a_9604, 0x5c);
    main
}

#[test]
fn setup_overlay_passes() {
    let inputs = [
        Input::Of(&[
            0, 1, 2, 3, 4, 7, 8, 0x18, 0x28, 0x48, 0x68, 0x78, 0x58, 0x80, 0x100, 0x105, 0x1ff,
            0xe9, 0x200, 0x2c0, 0x3ff,
        ]),
        Input::Of(&[0, 0x1234, 5]),
    ];
    let main_and = |n: usize| {
        move |e: &mut Engine, case: &Case| {
            let main = overlay_world(e, case.word(0));
            let mut v = vec![main, 0x0040_1230, case.word(1), 3];
            v.truncate(n);
            v
        }
    };
    Diff::new(entry!(0x0087_46d0, overlay::first_person_node(Ptr<_>, u32)))
        .common()
        .inputs(&inputs)
        .setup(main_and(2))
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0087_4920,
        overlay::refraction_normals(Ptr<_>, u32, u32)
    ))
    .common()
    .inputs(&inputs)
    .setup(main_and(3))
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_49b0, overlay::overlay_target(Ptr<_>) -> u8))
        .common()
        .inputs(&inputs)
        .setup(main_and(1))
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_4ac0, overlay::overlay_draws(Ptr<_>, u32)))
        .common()
        .inputs(&inputs)
        .setup(main_and(2))
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0087_4b50,
        overlay::texture_group(Ptr<_>, u32, u32, u32)
    ))
    .common()
    .inputs(&inputs)
    .setup(main_and(4))
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_5e40, overlay::water_pass(Ptr<_>, u32, u32)))
        .common()
        .inputs(&inputs)
        .setup(main_and(3))
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0087_5fa0,
        overlay::water_accumulate(Ptr<_>, u32, u32)
    ))
    .common()
    .inputs(&inputs)
    .setup(main_and(3))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_6830,
        overlay::interface_target(Ptr<_>, u32, u32)
    ))
    .common()
    .inputs(&inputs)
    .setup(main_and(3))
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_6a20, overlay::interface_end(Ptr<_>, u32)))
        .common()
        .inputs(&inputs)
        .setup(main_and(2))
        .run()
        .assert_same();
    // The getters on an object with words at +0x118 and +0x674 and an image-space texture at +0x7c.
    let getter = |e: &mut Engine, case: &Case| {
        stand_ins(e);
        let o = object(e);
        e.mem.set_u32(o + 0x118, case.word(0));
        e.mem.set_u32(o + 0x674, case.f32(1).to_bits());
        set_logged(e, 0x65, case.word(0) ^ 0x55);
        vec![o]
    };
    let getter_inputs = [Input::Of(&[0, 1, 0x100, 0xff]), Input::F32];
    Diff::new(entry!(0x0087_48d0, overlay::borrow_texture(Ptr<_>) -> u32))
        .common()
        .inputs(&getter_inputs)
        .setup(getter)
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_4900, overlay::fov(Ptr<_>) -> f32))
        .common()
        .inputs(&getter_inputs)
        .setup(getter)
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_4aa0, overlay::byte_118(Ptr<_>) -> u8))
        .common()
        .inputs(&getter_inputs)
        .setup(getter)
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_6a00, overlay::return_texture(Ptr<_>)))
        .common()
        .inputs(&getter_inputs)
        .setup(getter)
        .run()
        .assert_same();
}
