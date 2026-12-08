//! The differential test of `Actor`'s `008a78f0` to `008a8e50` (`engine_typed::ai::actor_ammo`)
//! against their translations: the fall-out behaviour test, the combat style's getter and setter,
//! the type 0x1b package, `SetHasBeenEaten`, the animation groups' clears and `StopAttack`, the slot
//! 0x3e8 after its test, the reload actions and the queued group, `TriggerPain` with the pain
//! timer, `IsCloseToGround`, the reload, `QueueReload`, the clip's count and share, the shots
//! used, `ShouldUseAmmo` and the weapon's flag.
//!
//! The world of a seed: an actor (its own vtable of stand-in slots that log and answer a word
//! each; its process, pain clock and forced update byte), its process (a vtable of stand-ins; its
//! level and pain timer), the player (the actor itself for some seeds), a weapon and its
//! ammunition with an inventory item and the two item changes, four animations (their slot values
//! and groups), a base form, and the globals the bodies read (the settings, the image space's
//! state, the AI task manager's flags and object, the exe's doubles). Every callee that is not a
//! member is a stand-in that logs its words and answers the seed's word: the slot values, groups
//! and types read the animations, a clear empties its slot, the count's setter and the item
//! change's constructor store what they are given, the extra data appears once it is added, and
//! the controller's position is written into the caller's local. `Actor::SetAnimAction`,
//! `Actor::GetAnimGroup` (its best animation the group asked for, with the seed's high bit),
//! `IsWeaponDrawn`, `GetIronSights`, `QueueUnEquipObject`, the weapon-out state's setter, the
//! thread test and the AI's getters run as the members they are.
//!
//! Each function's last input is a path where it has branches worth forcing: its first value sets
//! the words that take the deepest branches (the player in pain, a reload with its group, an
//! emptied clip), the others leave the seed's world as it is.

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_core::typed::OTHER_THREADS;
use engine_typed::ai::{actor_ammo, AI};

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The log (a count, then tag and word pairs) and the stand-ins' answers (one word a tag).
const LOG: u32 = 0x0300_0000;
const LOG_MAX: u32 = 0xdc0;
const ANSWERS: u32 = LOG + 0x7000;
/// The flag the extra data's adder sets (its getter then finds it).
const ADDED: u32 = LOG + 0x7800;
const PLAYER: u32 = 0x011d_ea3c;

/// Words only the stand-ins see (never read as memory).
const CONTROLLER: u32 = 0x0700_0000;
const CHAR_CONTROLLER: u32 = 0x0710_0000;
const CURRENT_OBJECT: u32 = 0x0720_0000;
const STYLE_EXTRA: u32 = 0x0730_0001;
const STYLE_PACKAGE: u32 = 0x0730_0002;
const STYLE_BASE: u32 = 0x0730_0003;
const LIST: u32 = 0x0750_0000;
const MODEL: u32 = 0x0760_0000;
const NODE: u32 = 0x0770_0000;
const NEW_PACKAGE: u32 = 0x0780_0000;
const CHANGES: u32 = 0x0790_0000;
const DEVICES: u32 = 0x07a0_0000;
const DIALOGUE: u32 = 0x07b0_0000;
const BIPED: u32 = 0x07c0_0000;
const DRAIN: u32 = 0x07d0_0000;
const MODIFIER: u32 = 0x07e0_0000;
const CONTROLS: u32 = 0x07f0_0000;
/// Two slot values an animation holds (and the process's slot 0x3e8 may name).
const VALUE_A: u32 = 0x0500_0010;
const VALUE_B: u32 = 0x0500_0020;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG);
    if n >= LOG_MAX {
        return;
    }
    e.mem.set_u32(LOG + 4 + 8 * n, tag);
    e.mem.set_u32(LOG + 8 + 8 * n, word);
    e.mem.set_u32(LOG, n + 1);
}

fn log_words(e: &mut Engine, tag: u32, a: &[u32]) {
    for (i, w) in (0u32..).zip(a) {
        log(e, tag | (i << 16), *w);
    }
    if a.is_empty() {
        log(e, tag, 0);
    }
}

fn answer_of(e: &Engine, tag: u32) -> u32 {
    e.mem.u32(ANSWERS + 4 * (tag & 0xff))
}

fn set_answer(e: &mut Engine, tag: u32, word: u32) {
    e.mem.set_u32(ANSWERS + 4 * tag, word);
}

fn logged<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    ret(answer_of(e, TAG))
}

/// A slot's stand-in: logs the slot and its words, answers the object's word for it (as a word and
/// as a float in `ST0`, the caller takes the one it reads).
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, 0x8000 | SLOT, a);
    let vt = e.mem.u32(a[0]);
    let word = e.mem.u32(vt + VT_SLOTS + SLOT);
    Ret {
        eax: word,
        st0: f64::from(f32::from_bits(word)),
        ..Ret::default()
    }
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as u32
    }
    fn pick(&mut self, from: &[u32]) -> u32 {
        from[(self.next() as usize) % from.len()]
    }
}

/// An object of `size` bytes with its own vtable of stand-in slots answering 0.
fn object(e: &mut Engine, size: u32) -> u32 {
    let vt = e.mem.alloc(2 * VT_SLOTS);
    for at in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + at, VT_FN + at);
    }
    let o = e.mem.alloc(size);
    e.mem.set_u32(o, vt);
    o
}

fn answer(e: &mut Engine, object: u32, slot: u32, word: u32) {
    let vt = e.mem.u32(object);
    e.mem.set_u32(vt + VT_SLOTS + slot, word);
}

/// An animation: its slot values (+0, a word a slot) and groups (+0x40, a `u16` a slot).
fn animation(e: &mut Engine, r: &mut Rng) -> u32 {
    let anim = e.mem.alloc(0x60);
    for slot in 0..8 {
        let value = r.pick(&[0, VALUE_A, VALUE_B]);
        e.mem.set_u32(anim + 4 * slot, value);
        e.mem
            .set_u16(anim + 0x40 + 2 * slot, r.pick(&[0x20, 0]) as u16);
    }
    e.mem
        .set_u16(anim + 0x40, r.pick(&[0, 0x8000, 0x10]) as u16);
    e.mem.set_u16(
        anim + 0x44,
        r.pick(&[0xe6, 0xeb, 0xaa, 0xe5, 0xec, 0x8001]) as u16,
    );
    anim
}

/// Floats the pain clock, timer and the heights are picked from: ordinary ones, a zero, a quiet
/// and a signalling NaN.
const CLOCKS: [u32; 6] = [
    0x4120_0000,
    0x40a0_0000,
    0,
    0x41a0_0000,
    0x7fc0_0000,
    0x7f80_0001,
];
const TIMERS: [u32; 5] = [
    0x4120_0000,
    0x40a0_0000,
    0x4170_0000,
    0x41a0_0000,
    0x7fc0_0000,
];
const HEIGHTS: [u32; 5] = [0x3f80_0000, 0x3f00_0000, 0x42c8_0000, 0, 0x7fc0_0000];

/// The animation's stand-ins: the slot value (`00491040`), the slot's group (`004301b0`), the
/// group made of the selectors (`005f2370`: the group number itself), the best animation for a
/// group (`00495740`: the group with the seed's high bit), a group's type (`005f2440`: the group
/// itself, 0x7f with its high bit), the clear (`00496080`: empties the slot's value) and the
/// player's animations (`00950a60`).
fn animation_stand_ins(e: &mut Engine) {
    e.register(0x0049_1040, |e, a| {
        log_words(e, 0x33, a);
        ret(if a[1] < 8 {
            e.mem.u32(a[0] + 4 * a[1])
        } else {
            0
        })
    });
    e.register(0x0043_01b0, |e, a| {
        log_words(e, 0x34, a);
        ret(if a[1] < 8 {
            u32::from(e.mem.u16(a[0] + 0x40 + 2 * a[1]))
        } else {
            0
        })
    });
    e.register(0x005f_2370, |e, a| {
        log_words(e, 0x4e, a);
        ret(a[2] & 0xffff)
    });
    e.register(0x0049_5740, |e, a| {
        log_words(e, 0x35, a);
        ret((a[1] | answer_of(e, 0x35)) & 0xffff)
    });
    e.register(0x005f_2440, |e, a| {
        log_words(e, 0x37, a);
        let group = a[0] & 0xffff;
        ret(if group & 0x8000 != 0 { 0x7f } else { group })
    });
    e.register(0x0049_6080, |e, a| {
        log_words(e, 0x36, a);
        if a[1] < 8 {
            e.mem.set_u32(a[0] + 4 * a[1], 0);
        }
        ret(0)
    });
    e.register(0x0095_0a60, |e, a| {
        log_words(e, 0x39, a);
        ret(answer_of(e, if a[1] & 0xff == 1 { 0x5a } else { 0x59 }))
    });
}

/// The stand-ins (tags answer their word; slots log 0x8000 | slot) and the exe's pages.
fn stand_ins(e: &mut Engine) {
    e.map(LOG, 0x8000);
    e.map(0, 0x1000);
    for page in [
        0x0101_2000,
        0x0101_7000,
        0x0118_a000,
        0x0119_7000,
        0x011c_f000,
        0x011d_0000,
        0x011d_e000,
        0x011d_f000,
        0x011f_1000,
        0x011f_2000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u64(0x0101_2060, 0);
    e.mem.set_u64(0x0101_7b70, 1000.0f64.to_bits());
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x48 0x148 0x14c 0x160 0x168 0x178 0x17c 0x188 0x1b8 0x1e4 0x1e8 0x214 0x22c 0x230
        0x28c 0x2f4 0x340 0x390 0x3e4 0x3e8 0x3ec 0x404 0x428 0x440 0x44c 0x450 0x454 0x614 0x6b8
        0x6ec 0x6f4);
    macro_rules! logged_at {
        ($($a:literal => $t:literal),* $(,)?) => { $( e.register($a, logged::<$t>); )* };
    }
    logged_at!(
        0x0067_a380 => 0x01, 0x0067_a850 => 0x02, 0x0067_a8d0 => 0x03, 0x0067_a950 => 0x04,
        0x0067_aa50 => 0x05, 0x0067_aad0 => 0x06, 0x0067_ab50 => 0x07, 0x0067_abd0 => 0x08,
        0x0067_ac50 => 0x09, 0x0060_8d80 => 0x0a, 0x0087_b7c0 => 0x0b, 0x005d_2860 => 0x0c,
        0x0052_99a0 => 0x0d, 0x0070_2360 => 0x0e, 0x0087_7720 => 0x0f, 0x00a2_55b0 => 0x11,
        0x0098_39b0 => 0x12, 0x005d_43c0 => 0x13, 0x0042_ea20 => 0x14, 0x0067_33e0 => 0x15,
        0x0041_81e0 => 0x16, 0x0042_ea50 => 0x17, 0x0097_f3f0 => 0x18, 0x0067_0b90 => 0x19,
        0x0082_6b90 => 0x1a, 0x0067_77b0 => 0x1b, 0x008a_8150 => 0x1e, 0x0043_fcd0 => 0x1f,
        0x004a_ae30 => 0x20, 0x0045_bb80 => 0x21, 0x0049_38c0 => 0x23, 0x0052_5980 => 0x24,
        0x0044_6390 => 0x25, 0x004b_f220 => 0x26, 0x004d_0650 => 0x27, 0x0040_1000 => 0x28,
        0x004b_da70 => 0x2a, 0x004f_e160 => 0x2b, 0x0051_e2a0 => 0x2c, 0x0097_f7a0 => 0x2d,
        0x004c_0bf0 => 0x2e, 0x0052_4b40 => 0x30, 0x0049_94f0 => 0x31, 0x0044_59e0 => 0x32,
        0x0049_4740 => 0x38, 0x0047_bcf0 => 0x3a, 0x0052_4b60 => 0x3b, 0x0056_0cf0 => 0x3c,
        0x0095_0b00 => 0x3f, 0x004a_b5b0 => 0x40,
        0x0097_f6d0 => 0x42, 0x008d_5cb0 => 0x43, 0x0043_d4d0 => 0x44, 0x0087_a730 => 0x45,
        0x0040_fc90 => 0x46, 0x0044_edb0 => 0x47,
        // `Actor::SetAnimAction`'s and the weapon-out state's callees.
        0x0048_f7f0 => 0x49, 0x005f_2420 => 0x4a, 0x0064_50c0 => 0x4b, 0x009c_8950 => 0x4d,
        0x0049_4710 => 0x4f, 0x0057_15d0 => 0x50,
        0x0044_7330 => 0x51, 0x0049_0400 => 0x52,
    );
    animation_stand_ins(e);
    // A float setting's value (`00403e20`): the setting's address +4.
    e.register(0x0040_3e20, |e, a| {
        log_words(e, 0x48, a);
        ret(a[0] + 4)
    });
    // `_ftol2`: the double truncated (`EDX:EAX`).
    e.register(0x00ec_62c0, |e, a| {
        log_words(e, 0x10, a);
        let value = f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32));
        let whole = value.trunc() as i64;
        Ret {
            eax: whole as u32,
            edx: (whole >> 32) as u32,
            ..Ret::default()
        }
    });
    // The extra data of type 0x5f: the seed's, or once added the world's.
    e.register(0x0041_0220, |e, a| {
        log_words(e, 0x1c, a);
        ret(answer_of(
            e,
            if e.mem.u32(ADDED) != 0 { 0x53 } else { 0x1c },
        ))
    });
    e.register(0x0042_e820, |e, a| {
        log_words(e, 0x1d, a);
        e.mem.set_u32(ADDED, 1);
        ret(0)
    });
    // The controller's position written into the caller's local (its z, +8).
    e.register(0x0081_2b00, |e, a| {
        log_words(e, 0x22, a);
        let z = answer_of(e, 0x22);
        e.mem.set_u32(a[1] + 8, z);
        ret(a[1])
    });
    // The item change's constructor and the count's setter store what they are given.
    e.register(0x004b_c550, |e, a| {
        log_words(e, 0x29, a);
        e.mem.set_u32(a[0] + 4, a[2]);
        e.mem.set_u32(a[0] + 8, a[1]);
        ret(a[0])
    });
    e.register(0x006e_cd40, |e, a| {
        log_words(e, 0x2f, a);
        e.mem.set_u32(a[0] + 4, a[1]);
        ret(0)
    });
    // The weapon's regeneration rate (`ST0`).
    e.register(0x0070_9430, |e, a| {
        log_words(e, 0x3d, a);
        Ret {
            st0: f64::from(f32::from_bits(answer_of(e, 0x3d))),
            ..Ret::default()
        }
    });
}

/// The objects of a seed's world.
struct World {
    actor: u32,
    process: u32,
    weapon: u32,
    ammo: u32,
    item: u32,
    change: u32,
    held: u32,
    block: u32,
    package: u32,
    act: u32,
    anim: u32,
    first_person: u32,
    gate: u32,
}

/// A world of `seed`.
fn world(e: &mut Engine, seed: u32) -> World {
    stand_ins(e);
    let mut r = Rng(0x9e37_79b9_7f4a_7c15 ^ u64::from(seed).wrapping_mul(0x2545_f491));
    let actor = object(e, 0x700);
    let process = object(e, 0x400);
    let player = if seed % 4 == 0 {
        actor
    } else {
        object(e, 0x40)
    };
    e.mem.set_u32(PLAYER, player);
    // The actor: its process, pain clock and forced update byte (no mover).
    e.mem
        .set_u32(actor + 0x68, r.pick(&[process, process, process, 0]));
    e.mem.set_u32(actor + 0x114, r.pick(&CLOCKS));
    e.mem.set_u8(actor + 0x18d, r.pick(&[0, 1]) as u8);
    // The weapon (its flags +0x12c), its ammunition, the inventory item and the item changes.
    let weapon = e.mem.alloc(0x140);
    e.mem
        .set_u32(weapon + 0x12c, r.pick(&[0, 2, 3, 0xffff_fffd]));
    let ammo = e.mem.alloc(0x20);
    let item = e.mem.alloc(0x10);
    e.mem.set_u32(item + 4, r.pick(&[0, 5, 30]));
    e.mem.set_u32(item + 8, ammo);
    let change = e.mem.alloc(0x10);
    e.mem.set_u32(change + 4, r.pick(&[0, 1, 7, 30]));
    e.mem.set_u32(change + 8, r.pick(&[ammo, ammo, weapon]));
    let held = e.mem.alloc(0x10);
    e.mem.set_u32(held + 8, r.pick(&[weapon, weapon, 0]));
    let block = e.mem.alloc(0x10);
    let extra = e.mem.alloc(0x20);
    let package = e.mem.alloc(0x40);
    // The animations: the actor's slot 0x1e4, the process's slot 0x1b8, the player's two.
    let act = animation(e, &mut r);
    let anim = animation(e, &mut r);
    let first_person = animation(e, &mut r);
    let third_person = animation(e, &mut r);
    // The actor's slots.
    answer(e, actor, 0x214, r.pick(&[0, 0, 0, 1]));
    answer(e, actor, 0x22c, r.pick(&[0, 0, 1]));
    answer(e, actor, 0x230, r.pick(&[0, 0, 0, 1]));
    answer(e, actor, 0x1e4, act);
    answer(e, actor, 0x428, r.pick(&[0, CONTROLLER]));
    answer(e, actor, 0x3e8, r.pick(&[0, 1, 0x100]));
    answer(e, actor, 0x3ec, r.pick(&[0, 1]));
    answer(e, actor, 0x1e8, r.pick(&[0, BIPED]));
    // The process's slots, level and pain timer.
    answer(e, process, 0x3e8, r.pick(&[0, VALUE_A, VALUE_B]));
    answer(e, process, 0x22c, r.pick(&[package, package, 0]));
    answer(e, process, 0x1b8, r.pick(&[anim, anim, 0]));
    answer(e, process, 0x14c, r.pick(&[change, change, change, 0]));
    answer(e, process, 0x148, r.pick(&[held, held, 0]));
    answer(
        e,
        process,
        0x3e4,
        r.pick(&[2, 4, 9, 0xe, 0xf, 0x11, 0x12, 0xffff_ffff]),
    );
    answer(e, process, 0x440, r.pick(&[1, 3]));
    answer(e, process, 0x6b8, r.pick(&[0, DRAIN]));
    answer(e, process, 0x44c, r.pick(&[0, 1]));
    answer(e, process, 0x454, r.pick(&[0, 1]));
    answer(e, process, 0x404, r.pick(&[0, 1]));
    answer(
        e,
        process,
        0x28c,
        r.pick(&[0, CHAR_CONTROLLER, CHAR_CONTROLLER]),
    );
    e.mem.set_u32(process + 0x28, r.pick(&[0, 0, 0, 1, 3]));
    e.mem.set_u32(process + 0x344, r.pick(&TIMERS));
    let base = object(e, 0x200);
    answer(e, base, 0x188, r.pick(&[0, STYLE_BASE]));
    // The globals: the settings, the image space's state, the devices, the dialogue manager and
    // the AI task manager's flags, gate and object.
    e.mem
        .set_u32(0x011d_0694 + 4, r.pick(&[0x3f00_0000, 0x4120_0000, 0]));
    e.mem
        .set_u32(0x011d_0508 + 4, r.pick(&[0x3f00_0000, 0x3fc0_0000]));
    e.mem
        .set_u32(0x011d_0f48 + 4, r.pick(&[0x3e80_0000, 0x3f80_0000]));
    e.mem
        .set_u32(0x011c_f834 + 4, r.pick(&[0x3f00_0000, 0x4000_0000]));
    e.mem.set_u32(0x011f_2250 + 8, r.pick(&[0, 0, 1]));
    e.mem.set_u32(0x011d_ea0c, DEVICES);
    e.mem.set_u32(0x011f_1708, DIALOGUE);
    e.mem.set_u32(0x011d_f1a8, CURRENT_OBJECT);
    e.mem.set_u8(0x011d_fa18, 1);
    e.mem.set_u8(0x011d_fa19, 1);
    let gate = e.mem.alloc(4);
    e.mem.set_u32(gate, r.pick(&[0, 1, 2]));
    // The stand-ins' answers.
    for tag in 0x01..=0x09 {
        let flag = r.pick(&[0, 1, 1]);
        set_answer(e, tag, flag);
    }
    set_answer(e, 0x0a, r.pick(&[0, 0, 0, 1]));
    set_answer(e, 0x0c, MODIFIER);
    set_answer(e, 0x0e, r.pick(&[0, 1]));
    set_answer(e, 0x0f, CONTROLS);
    set_answer(e, 0x13, LIST);
    set_answer(e, 0x14, r.pick(&[0, STYLE_EXTRA]));
    set_answer(e, 0x15, r.pick(&[0, STYLE_PACKAGE]));
    set_answer(e, 0x16, base);
    set_answer(e, 0x19, NEW_PACKAGE);
    set_answer(e, 0x1c, r.pick(&[0, extra]));
    set_answer(e, 0x53, extra);
    set_answer(e, 0x1f, r.pick(&[0, MODEL, MODEL]));
    set_answer(e, 0x20, r.pick(&[0, NODE, NODE]));
    let vector = e.mem.alloc(0x10);
    e.mem.set_u32(vector + 8, r.pick(&HEIGHTS));
    set_answer(e, 0x21, vector);
    set_answer(e, 0x22, r.pick(&HEIGHTS));
    set_answer(e, 0x23, r.pick(&[0, 1]));
    set_answer(e, 0x24, r.pick(&[0, ammo, ammo]));
    set_answer(e, 0x25, r.pick(&[10, 0xb, 0xd, 0x28]));
    set_answer(e, 0x26, CHANGES);
    set_answer(e, 0x27, r.pick(&[item, item, 0]));
    set_answer(e, 0x28, r.pick(&[block, block, 0]));
    set_answer(e, 0x2a, r.pick(&[0, 1]));
    set_answer(e, 0x2b, r.pick(&[30, 5, 0, 0xffff_fff6]));
    set_answer(e, 0x2c, r.pick(&[0x30, 0x40, 0x1a]));
    set_answer(e, 0x2e, r.pick(&[0, 1]));
    set_answer(e, 0x30, r.pick(&[0, 1]));
    set_answer(e, 0x35, r.pick(&[0, 0, 0x8000]));
    set_answer(e, 0x3a, r.pick(&[0, 1]));
    set_answer(e, 0x3b, r.pick(&[1, 2, 0]));
    set_answer(e, 0x3d, r.pick(&[0, 0x3f80_0000, 0xbf80_0000, 0x7fc0_0000]));
    set_answer(e, 0x3f, BIPED);
    set_answer(e, 0x44, gate);
    set_answer(e, 0x45, r.pick(&[0, 1]));
    set_answer(e, 0x46, 1);
    set_answer(e, 0x47, 2);
    set_answer(e, 0x4b, r.pick(&[0, 1]));
    set_answer(e, 0x4f, r.pick(&[0, 1]));
    set_answer(e, 0x59, third_person);
    set_answer(e, 0x5a, r.pick(&[first_person, first_person, 0]));
    World {
        actor,
        process,
        weapon,
        ammo,
        item,
        change,
        held,
        block,
        package,
        act,
        anim,
        first_person,
        gate,
    }
}

/// The other families' typed callees, by address in these tests (stand-ins, and the translation of
/// the actor's byte +0x104).
const BY_ADDRESS: &[u32] = &[
    // The forms: the package flags, the package's creation and procedure type.
    0x0067_a380,
    0x0067_a850,
    0x0067_a8d0,
    0x0067_a950,
    0x0067_aa50,
    0x0067_aad0,
    0x0067_ab50,
    0x0067_abd0,
    0x0067_ac50,
    0x0067_0b90,
    0x0067_77b0,
    // The extra data: the slot's group, the combat style, the dismemberment, the base form.
    0x0043_01b0,
    0x0042_ea20,
    0x0042_ea50,
    0x0042_e820,
    0x0041_81e0,
    // The actor's byte +0x104 (its translation).
    0x0049_3bb0,
    // The animation groups.
    0x005f_2440,
    0x005f_2420,
    0x005f_2370,
    // The game update's readers and the player's animations.
    0x0095_0a60,
    0x0040_3e20,
    0x0087_7720,
    0x0052_4b60,
    0x0064_50c0,
    // The C runtime, the multibound getters, the dispatch, the draw packet and the facegen.
    0x00ec_62c0,
    0x0040_1000,
    0x0067_33e0,
    0x0043_d4d0,
    0x0041_0220,
    0x0043_fcd0,
    0x0040_fc90,
    0x0045_bb80,
    0x0044_edb0,
];

/// The actor's process always there (for the bodies that, as the exe's, call its slots without a
/// test).
fn with_process(e: &mut Engine, w: &World) {
    e.mem.set_u32(w.actor + 0x68, w.process);
}

/// One function's comparison: the seeds whose worlds reach its paths, the inputs after the seed,
/// the case count, whether it computes floats (compared under both control words, otherwise under
/// the AI threads' only) and the call's words from the world and the case (forcing what the case's
/// path says).
struct Check {
    seeds: &'static [u32],
    extra: &'static [Input],
    max_cases: usize,
    floats: bool,
    words: fn(&mut Engine, &World, &Case) -> Vec<u32>,
}

/// A Diff over the seeds' worlds as a [`Check`] says.
trait Checked {
    fn check(self, check: Check) -> Diff;
}

impl Checked for Diff {
    fn check(self, check: Check) -> Diff {
        let words = check.words;
        let mut inputs = vec![Input::Of(check.seeds)];
        inputs.extend_from_slice(check.extra);
        let diff = self
            .family(&AI)
            .family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            .max_calls(4000)
            .stack_bytes(0x40)
            .inputs(&inputs)
            .max_cases(check.max_cases)
            .setup(move |e, case| {
                let w = world(e, case.word(0));
                words(e, &w, case)
            });
        if check.floats {
            diff
        } else {
            diff.control_words(&[OTHER_THREADS])
        }
    }
}

const BOOLS: [u32; 3] = [0, 1, 0x100];
const KINDS: [u32; 11] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0x8000_0000];
const FLOATS: [u32; 6] = [
    0x3f80_0000,
    0,
    0x8000_0000,
    0xc2c8_0000,
    0x7fc0_0000,
    0x7f80_0001,
];

// ---- The package and the extra data ------------------------------------------------------------

/// Path 0: the process's package has the flag 0x1000.
fn skip_check() -> Check {
    Check {
        seeds: &[1],
        extra: &[Input::Of(&KINDS), Input::Of(&[0, 1])],
        max_cases: 128,
        floats: false,
        words: |e, w, case| {
            with_process(e, w);
            if case.word(2) == 0 {
                answer(e, w.process, 0x22c, w.package);
                set_answer(e, 0x01, 1);
            }
            vec![w.actor, case.word(1)]
        },
    }
}

/// Path 0: the package's style; path 1: the base form's.
fn style_check() -> Check {
    Check {
        seeds: &[1, 2, 5],
        extra: &[Input::Of(&[0, 1, 2])],
        max_cases: 96,
        floats: false,
        words: |e, w, case| {
            if case.word(1) < 2 {
                set_answer(e, 0x14, 0);
                with_process(e, w);
                let package = [w.package, 0][case.word(1) as usize];
                answer(e, w.process, 0x22c, package);
                set_answer(e, 0x15, STYLE_PACKAGE);
            }
            vec![w.actor]
        },
    }
}

fn set_style_check() -> Check {
    Check {
        seeds: &[1, 2],
        extra: &[Input::Of(&[STYLE_EXTRA, 0])],
        max_cases: 64,
        floats: false,
        words: |_, w, case| vec![w.actor, case.word(1)],
    }
}

fn package_check() -> Check {
    Check {
        seeds: &[1, 3],
        extra: &[],
        max_cases: 32,
        floats: false,
        words: |_, w, _| vec![w.actor],
    }
}

/// Path 0: the actor's slot 0x22c holds and the extra data is added.
fn eaten_check() -> Check {
    Check {
        seeds: &[1, 12],
        extra: &[Input::Of(&BOOLS), Input::Of(&[0, 1])],
        max_cases: 128,
        floats: false,
        words: |e, w, case| {
            if case.word(2) == 0 {
                answer(e, w.actor, 0x22c, 1);
                set_answer(e, 0x1c, 0);
            }
            vec![w.actor, case.word(1)]
        },
    }
}

#[test]
fn actor_p4_ammo_package_and_extra_data() {
    Diff::new(entry!(
        0x008a_78f0,
        actor_ammo::should_skip_fall_out_behavior(Ptr<_>, u32) -> bool
    ))
    .check(skip_check())
    .run()
    .assert_same();
    Diff::new(entry!(0x008a_7f80, actor_ammo::combat_style(Ptr<_>) -> u32))
        .check(style_check())
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008a_8010,
        actor_ammo::set_combat_style(Ptr<_>, u32)
    ))
    .check(set_style_check())
    .run()
    .assert_same();
    Diff::new(entry!(0x008a_8060, actor_ammo::start_package_1b(Ptr<_>)))
        .check(package_check())
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008a_80c0,
        actor_ammo::set_has_been_eaten(Ptr<_>, u8)
    ))
    .check(eaten_check())
    .run()
    .assert_same();
}

// ---- The animation groups ----------------------------------------------------------------------

/// Path 0: the player, its slot 1 holding the process's current value and slot 0 empty.
fn reset_check() -> Check {
    Check {
        seeds: &[1, 2, 4, 7, 10, 13, 15, 24, 28],
        extra: &[Input::Of(&[0, 1])],
        max_cases: 64,
        floats: false,
        words: |e, w, case| {
            with_process(e, w);
            if case.word(1) == 0 {
                answer(e, w.actor, 0x214, 0);
                e.mem.set_u32(PLAYER, w.actor);
                answer(e, w.process, 0x1b8, w.anim);
                answer(e, w.process, 0x3e8, VALUE_A);
                e.mem.set_u32(w.anim, 0);
                e.mem.set_u32(w.anim + 4, VALUE_A);
                set_answer(e, 0x5a, w.first_person);
            }
            vec![w.actor]
        },
    }
}

/// Path 0: the player attacking; path 1: another actor attacking.
fn stop_check() -> Check {
    Check {
        seeds: &[1, 3],
        extra: &[Input::Of(&[0, 1, 2])],
        max_cases: 96,
        floats: false,
        words: |e, w, case| {
            if case.word(1) < 2 {
                with_process(e, w);
                answer(e, w.process, 0x3e4, [2, 4][case.word(1) as usize]);
                let player = [w.actor, w.process][case.word(1) as usize];
                e.mem.set_u32(PLAYER, player);
            }
            vec![w.actor]
        },
    }
}

fn slot_3e8_check() -> Check {
    Check {
        seeds: &[1, 4],
        extra: &[Input::Of(&BOOLS)],
        max_cases: 96,
        floats: false,
        words: |_, w, case| vec![w.actor, w.weapon, 0x1234, case.word(1), 0xdead],
    }
}

fn action_check() -> Check {
    Check {
        seeds: &[1, 2],
        extra: &[],
        max_cases: 32,
        floats: false,
        words: |e, w, _| {
            with_process(e, w);
            vec![w.actor]
        },
    }
}

fn word_122_check() -> Check {
    Check {
        seeds: &[1],
        extra: &[Input::Of(&[0x1234, 0, 0xffff_ffff])],
        max_cases: 32,
        floats: false,
        words: |_, w, case| vec![w.act, case.word(1)],
    }
}

#[test]
fn actor_p4_ammo_animation_groups() {
    Diff::new(entry!(
        0x008a_7a90,
        actor_ammo::reset_animation_groups(Ptr<_>)
    ))
    .check(reset_check())
    .run()
    .assert_same();
    Diff::new(entry!(0x008a_8e50, actor_ammo::stop_attack(Ptr<_>)))
        .check(stop_check())
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008a_83c0,
        actor_ammo::slot_3e8_after_test(Ptr<_>, u32, u32, u8, u32) -> bool
    ))
    .check(slot_3e8_check())
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_8870,
        actor_ammo::is_reload_action(Ptr<_>) -> bool
    ))
    .check(action_check())
    .run()
    .assert_same();
    Diff::new(entry!(0x008a_8820, actor_ammo::set_word_122(Ptr<_>, u16)))
        .check(word_122_check())
        .run()
        .assert_same();
}

// ---- The pain and the ground -------------------------------------------------------------------

/// The guards `TriggerPain` passes: the actor's slots 0x22c and 0x230 and `00608d80` say no, the
/// process is there at level 0, and the thread is not treated specially.
fn pass_pain_guards(e: &mut Engine, w: &World) {
    answer(e, w.actor, 0x22c, 0);
    answer(e, w.actor, 0x230, 0);
    set_answer(e, 0x0a, 0);
    with_process(e, w);
    e.mem.set_u32(w.process + 0x28, 0);
    e.mem.set_u32(w.gate, 0);
}

/// Path 0: the player in pain (its clock past the timer, out of the menu mode, the image space
/// free); 1: queued (the thread treated specially); 2: the clock below the timer (the second test);
/// 3: the world as it is.
fn pain_check() -> Check {
    Check {
        seeds: &[1, 5, 8, 10, 19, 32],
        extra: &[
            Input::Of(&[1, 0]),
            Input::Of(&[1, 0]),
            Input::Of(&[0, 1, 2, 3]),
        ],
        max_cases: 128,
        floats: true,
        words: |e, w, case| {
            match case.word(3) {
                0 => {
                    pass_pain_guards(e, w);
                    e.mem.set_u32(PLAYER, w.actor);
                    set_answer(e, 0x0e, 0);
                    e.mem.set_u32(0x011f_2250 + 8, 0);
                    e.mem.set_u32(w.actor + 0x114, 0x41a0_0000);
                    e.mem.set_u32(w.process + 0x344, 0x4120_0000);
                }
                1 => {
                    pass_pain_guards(e, w);
                    e.mem.set_u32(w.gate, 2);
                }
                2 => {
                    pass_pain_guards(e, w);
                    e.mem.set_u32(w.actor + 0x114, 0x40a0_0000);
                    e.mem.set_u32(w.process + 0x344, 0x4120_0000);
                }
                _ => {}
            }
            vec![w.actor, case.word(1), case.word(2)]
        },
    }
}

fn set_timer_check() -> Check {
    Check {
        seeds: &[1],
        extra: &[Input::Of(&FLOATS)],
        max_cases: 48,
        floats: true,
        words: |_, w, case| vec![w.process, case.word(1)],
    }
}

fn timer_check() -> Check {
    Check {
        seeds: &[1],
        extra: &[],
        max_cases: 32,
        floats: true,
        words: |_, w, _| vec![w.process],
    }
}

/// Path 0: the controller, the model and its node are there.
fn ground_check() -> Check {
    Check {
        seeds: &[1, 3, 5, 7],
        extra: &[Input::Of(&FLOATS), Input::Of(&[0, 1])],
        max_cases: 128,
        floats: true,
        words: |e, w, case| {
            if case.word(2) == 0 {
                with_process(e, w);
                answer(e, w.process, 0x28c, CHAR_CONTROLLER);
                set_answer(e, 0x1f, MODEL);
                set_answer(e, 0x20, NODE);
            }
            vec![w.actor, case.word(1)]
        },
    }
}

#[test]
fn actor_p4_ammo_pain_and_ground() {
    Diff::new(entry!(
        0x008a_7d50,
        actor_ammo::trigger_pain(Ptr<_>, u8, u8)
    ))
    .check(pain_check())
    .run()
    .assert_same();
    Diff::new(entry!(0x008a_7f40, actor_ammo::set_pain_timer(Ptr<_>, f32)))
        .check(set_timer_check())
        .run()
        .assert_same();
    Diff::new(entry!(0x008a_7f60, actor_ammo::pain_timer(Ptr<_>) -> f32))
        .check(timer_check())
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008a_8300,
        actor_ammo::is_close_to_ground(Ptr<_>, f32) -> bool
    ))
    .check(ground_check())
    .run()
    .assert_same();
}

// ---- The reload and the clip -------------------------------------------------------------------

/// The reload's paths: their mode and what they force.
const RELOAD_MODES: [u32; 7] = [2, 1, 1, 1, 0, 0xffff_ffff, 2];

/// Paths 0 to 2: a reload of 5 rounds in the inventory into the existing item change of 7, the
/// clip 30, the group the type it asks for, the combat controller there, the actor not the player
/// and using ammunition only by `004c0bf0`; 1 then blends (`00524b40`), 2 keeps the group; 3: the
/// item change made; 4 to 6: the world as it is.
fn reload_check() -> Check {
    Check {
        seeds: &[1, 3, 7, 8, 11, 15, 16, 20, 21],
        extra: &[
            Input::Of(&[1, 0]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
            Input::Of(&[0, 1]),
        ],
        max_cases: 160,
        floats: false,
        words: |e, w, case| {
            with_process(e, w);
            let path = case.word(2);
            if path < 4 {
                set_answer(e, 0x24, w.ammo);
                set_answer(e, 0x27, w.item);
                e.mem.set_u32(w.item + 4, 5);
            }
            if path < 3 {
                answer(e, w.process, 0x14c, w.change);
                e.mem.set_u32(w.change + 4, 7);
                set_answer(e, 0x2b, 30);
                set_answer(e, 0x35, 0);
                answer(e, w.actor, 0x428, CONTROLLER);
                e.mem.set_u32(PLAYER, w.process);
                e.mem.set_u32(w.weapon + 0x12c, 0);
                set_answer(e, 0x3a, 0);
                set_answer(e, 0x23, 0);
                set_answer(e, 0x30, u32::from(path == 1));
            }
            if path == 3 {
                answer(e, w.process, 0x14c, 0);
                set_answer(e, 0x28, w.block);
            }
            vec![
                w.actor,
                [0, w.weapon][case.word(1) as usize],
                RELOAD_MODES[path as usize],
                case.word(3),
            ]
        },
    }
}

fn queue_check() -> Check {
    Check {
        seeds: &[1, 3],
        extra: &[],
        max_cases: 32,
        floats: false,
        words: |_, w, _| vec![w.actor],
    }
}

fn count_check() -> Check {
    Check {
        seeds: &[1, 2, 3, 5, 14],
        extra: &[],
        max_cases: 32,
        floats: false,
        words: |e, w, _| {
            with_process(e, w);
            vec![w.actor]
        },
    }
}

fn percent_check() -> Check {
    Check {
        seeds: &[1, 3, 4],
        extra: &[],
        max_cases: 32,
        floats: true,
        words: |e, w, _| {
            with_process(e, w);
            vec![w.actor]
        },
    }
}

#[test]
fn actor_p4_ammo_reload_and_clip() {
    Diff::new(entry!(
        0x008a_8420,
        actor_ammo::reload(Ptr<_>, u32, i32, u8) -> bool
    ))
    .check(reload_check())
    .run()
    .assert_same();
    Diff::new(entry!(0x008a_8840, actor_ammo::queue_reload(Ptr<_>)))
        .check(queue_check())
        .run()
        .assert_same();
    Diff::new(entry!(0x008a_88b0, actor_ammo::clip_count(Ptr<_>) -> u32))
        .check(count_check())
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008a_88f0,
        actor_ammo::ammo_clip_percent(Ptr<_>) -> f32
    ))
    .check(percent_check())
    .run()
    .assert_same();
}

// ---- The shots used ----------------------------------------------------------------------------

/// Paths 0 and 1: the player empties a clip of 1 whose ammunition is its weapon's form, one shot
/// a shot, the drain there and the forced update set; 0 does not regenerate (rate 1.0), 1 does
/// (rate -1.0, the actor's slot 0x3ec agreeing); 2: the world as it is.
fn use_check() -> Check {
    Check {
        seeds: &[3, 7, 9, 17, 21, 30],
        extra: &[Input::Of(&[0xffff_ffff, 1, 0, 50]), Input::Of(&[0, 1, 2])],
        max_cases: 128,
        floats: false,
        words: |e, w, case| {
            let path = case.word(2);
            if path < 2 {
                with_process(e, w);
                answer(e, w.process, 0x148, w.held);
                e.mem.set_u32(w.held + 8, w.weapon);
                answer(e, w.process, 0x14c, w.change);
                e.mem.set_u32(w.change + 4, 1);
                e.mem.set_u32(w.change + 8, w.weapon);
                answer(e, w.process, 0x440, 1);
                set_answer(e, 0x3b, 1);
                e.mem.set_u32(PLAYER, w.actor);
                answer(e, w.process, 0x6b8, DRAIN);
                e.mem.set_u8(w.actor + 0x18d, 1);
                set_answer(e, 0x3d, [0x3f80_0000, 0xbf80_0000][path as usize]);
                answer(e, w.actor, 0x3ec, 1);
            }
            vec![w.actor, case.word(1)]
        },
    }
}

fn flag_check() -> Check {
    Check {
        seeds: &[1, 3],
        extra: &[],
        max_cases: 32,
        floats: false,
        words: |_, w, _| vec![w.weapon],
    }
}

#[test]
fn actor_p4_ammo_use_and_weapon_flag() {
    Diff::new(entry!(
        0x008a_89a0,
        actor_ammo::use_ammo(Ptr<_>, u32) -> u32
    ))
    .check(use_check())
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_8e30,
        actor_ammo::weapon_flag_2(Ptr<_>) -> bool
    ))
    .check(flag_check())
    .run()
    .assert_same();
}
