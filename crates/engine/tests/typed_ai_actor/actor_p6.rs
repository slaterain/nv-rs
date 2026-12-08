//! The differential test of `Actor`'s sixth part (batch ai-011, `engine_typed::ai::actor_p6`)
//! against its translations: the faction change and the controller's contacts, the condition,
//! mobility, health, endurance and stat callbacks, the cached values' owners and setters, the
//! replacement locomotion, the process's flag getters and idles, the rotate requests and the flee,
//! the iron sights, the constraint template, the use-weapon package, the action value, the karma
//! callback and its registration and the greeting.
//!
//! The world of a seed: an actor (its own vtable of stand-in slots answering a word each; its
//! process, actor value owner, mover, floats and words), its process (a vtable of stand-ins; its
//! cached values, level and words), the player (the actor itself for some seeds), a character
//! controller with two contacts, an animation, a constraint template's extra data, another actor
//! and the exe's constants. Every callee that is not a member of the AI family or a leaf is a
//! stand-in answering the seed's word for it (floats among them zeros of both signs and a quiet
//! NaN). The AI family's members run as themselves on what the world gives them: the player's
//! word +0x638, a null hit (so `Actor::HitMe` stops at its test), the pain refused by the actor's
//! slot 0x230, the process's cached values and its package (slot 0x22c), the player's actor value
//! owner and the karma object. The bodies that hand on to the mover, the replacement locomotion
//! and the iron sights leave the family out: the members they call (the mover's requests,
//! `Actor::CanMove`, the locomotion's reload, the sights' tests and `Actor::GetAnimGroup`) are
//! stand-ins there.

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input, MAIN_THREAD};
use engine_core::typed::leaf;
use engine_typed::ai::{actor_p6, AI};

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The stand-ins' answers (a word a callee, in [`CALLEES`]' order) and the word `0042e760` makes
/// `0042e800` answer.
const ANSWERS: u32 = 0x0300_0000;
const ADDED_CHANGES: u32 = ANSWERS + 0xff0;

const PLAYER: u32 = 0x011d_ea3c;
const HUD_MAIN_MENU: u32 = 0x011d_96c0;
const HUD_MODE_OBJECT: u32 = 0x011f_2250;
const KIND_TABLE: u32 = 0x0119_77e4;
const WOBBLE_TABLE: u32 = 0x0118_a838;
const RESET_FLOAT: u32 = 0x0101_2054;

/// Seeds 1 to 12: the player is the actor itself for 5 and 10, the owner is null for 7, the
/// endurance sum's 24-bit case is 3 and 11, the sights' group answer is the step's for 3, 6, 9 and
/// 12, and each of the three callback sources comes four times.
const SEEDS: [u32; 12] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];

/// The callees that answer the seed's word: the exe's functions called by address, the other
/// families' typed functions and the [`ACTOR_PARTS`].
const CALLEES: [u32; 109] = [
    0x0046_4f30,
    0x0057_15d0,
    0x0040_6d30,
    0x0040_ab30,
    0x005d_43c0,
    0x0043_6e10,
    0x004b_5a20,
    0x009b_4bf0,
    0x004b_5400,
    0x0062_be90,
    0x009b_4d90,
    0x009b_58d0,
    0x007e_5810,
    0x0077_eaf0,
    0x004d_5c60,
    0x0040_46f0,
    0x005e_5130,
    0x0064_95d0,
    0x0055_d520,
    0x0040_6d00,
    0x0077_5380,
    0x0064_6800,
    0x0064_9530,
    0x0064_9580,
    0x0064_36c0,
    0x008b_7360,
    0x005c_1ae0,
    0x0095_26b0,
    0x004c_69f0,
    0x0070_52f0,
    0x0049_85b0,
    0x0088_43a0,
    0x009d_ce20,
    0x009d_ce80,
    0x009d_ba30,
    0x004a_ae30,
    0x0049_1040,
    0x0048_f7f0,
    0x0077_1700,
    0x0050_4e60,
    0x0048_cee0,
    0x0057_37e0,
    0x0052_4d10,
    0x004b_d8d0,
    0x0044_6390,
    0x008d_6a80,
    0x0095_0460,
    0x008b_2c10,
    0x008b_2bf0,
    0x0089_7910,
    0x0049_94f0,
    0x004b_da70,
    0x0043_8170,
    0x0043_81b0,
    0x0056_7400,
    0x00cb_a6f0,
    0x0098_4f60,
    0x0082_6b40,
    0x0067_f030,
    0x0067_f3c0,
    0x0067_0b30,
    0x007b_3fa0,
    0x0067_d470,
    0x00c7_4820,
    0x00c7_4870,
    0x004b_05d0,
    0x00a4_1520,
    0x005d_8a70,
    0x0057_bd60,
    0x0042_e800,
    0x0041_81e0,
    0x0041_3f40,
    0x004a_e750,
    0x0068_38b0,
    0x0043_fcd0,
    0x0043_b230,
    0x0065_3270,
    0x0048_3710,
    0x0056_f930,
    0x0082_5c00,
    0x0045_0f90,
    0x00a5_bdd0,
    0x0045_7990,
    0x006a_7ad0,
    0x0040_1000,
    0x005f_0b00,
    0x0047_d3b0,
    0x0067_0b90,
    0x0067_0fc0,
    0x0067_1d30,
    0x0067_ff70,
    0x0068_00b0,
    0x0068_0140,
    0x0067_2fc0,
    0x0068_0110,
    0x0067_a1b0,
    0x0067_1e10,
    0x0067_2d10,
    0x0047_c860,
    0x0040_8d60,
    0x0095_0a60,
    0x004a_d030,
    0x0040_3e20,
    0x0045_7fe0,
    0x005f_2420,
    0x0040_6d70,
    0x005e_58f0,
    0x0067_8610,
    0x0041_cb10,
];

/// The typed callees by address in these tests (stand-ins): the other families' and, in the tests
/// that leave the AI family unnamed, its own.
const BY_ADDRESS: &[u32] = &[
    0x0040_3df0,
    0x0042_e800,
    0x0042_e760,
    0x0041_81e0,
    0x0041_3f40,
    0x004a_e750,
    0x0068_38b0,
    0x0043_fcd0,
    0x0043_b230,
    0x0065_3270,
    0x0048_3710,
    0x0056_f930,
    0x0082_5c00,
    0x0045_0f90,
    0x00a5_bdd0,
    0x0045_7990,
    0x006a_7ad0,
    0x0040_1000,
    0x005f_0b00,
    0x0047_d3b0,
    0x0067_0b90,
    0x0067_0fc0,
    0x0067_1d30,
    0x0067_ff70,
    0x0068_00b0,
    0x0068_0140,
    0x0067_2fc0,
    0x0068_0110,
    0x0067_a1b0,
    0x0067_1e10,
    0x0067_2d10,
    0x0047_c860,
    0x0040_8d60,
    0x0095_0a60,
    0x004a_d030,
    0x0040_3e20,
    0x0045_7fe0,
    0x005f_2420,
    0x005f_2750,
    0x005f_2440,
    0x0044_edb0,
    0x0070_ec90,
    0x0067_8610,
    0x0041_cb10,
    0x008b_7360,
];

/// The AI family's members the bodies handing on to the mover, the replacement locomotion and the
/// iron sights call: stand-ins in their Diffs, which leave the family out ([`Common::apart`]).
const ACTOR_PARTS: [u32; 8] = [
    0x008b_7360,
    0x0088_43a0,
    0x009d_ce20,
    0x009d_ce80,
    0x009d_ba30,
    0x008b_2c10,
    0x008b_2bf0,
    0x0089_7910,
];

/// The AI family's typed callees of those bodies, by address in their Diffs.
const AI_BY_ADDRESS: &[u32] = &[
    0x0088_43a0,
    0x008b_b5a0,
    0x008b_bc10,
    0x008b_bbf0,
    0x008b_bbd0,
    0x008b_70d0,
    0x0080_41a0,
    0x0095_0bb0,
    0x009d_ce20,
    0x009d_ce80,
    0x009d_ba30,
    0x0089_7910,
    0x008b_2bf0,
    0x008b_2c10,
];

/// The slots the stand-in vtables answer.
const SLOTS: [u32; 43] = [
    0x8, 0xc, 0x10, 0x14, 0x18, 0x20, 0x28, 0x48, 0x68, 0x6c, 0x9c, 0x148, 0x180, 0x1b8, 0x1d0,
    0x1dc, 0x1e4, 0x21c, 0x224, 0x22c, 0x230, 0x238, 0x28c, 0x2a4, 0x2f4, 0x304, 0x30c, 0x310,
    0x358, 0x360, 0x394, 0x3ac, 0x3c4, 0x400, 0x404, 0x428, 0x454, 0x4bc, 0x618, 0x628, 0x6e8,
    0x6f0, 0x778,
];

/// Floats: ordinary ones, zeros of both signs and a quiet NaN (-1.0 first: the plain case falls).
const FLOATS: [u32; 9] = [
    0xbf80_0000,
    0,
    0x8000_0000,
    0x3f00_0000,
    0x4000_0000,
    0x7fc0_0000,
    0x42c8_0000,
    0xc0c0_0000,
    0x3a83_126f,
];

/// A word as a stand-in answers it: in `EAX`, and as a float in `ST0`.
fn word_ret(word: u32) -> Ret {
    Ret {
        eax: word,
        st0: f64::from(f32::from_bits(word)),
        ..Ret::default()
    }
}

fn tag(callee: u32) -> u32 {
    let at = CALLEES.iter().position(|c| *c == callee).unwrap();
    u32::try_from(at).unwrap()
}

fn set(e: &mut Engine, callee: u32, word: u32) {
    e.mem.set_u32(ANSWERS + 4 * tag(callee), word);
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

/// The stand-ins (the [`ACTOR_PARTS`] among them only `apart`), the exe's pages and its constants.
fn stand_ins(e: &mut Engine, apart: bool) {
    e.map(ANSWERS, 0x1000);
    for page in [
        0,
        0x0101_1000,
        0x0101_2000,
        0x0101_6000,
        0x0118_a000,
        0x0119_7000,
        0x011c_d000,
        0x011d_9000,
        0x011d_e000,
        0x011f_2000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u64(0x0101_2060, 0);
    e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
    e.mem.set_u64(0x0101_1590, 2.0f64.to_bits());
    e.mem.set_u32(0x0101_62c0, 3.0f32.to_bits());
    e.mem.set_u32(0x0101_6410, 100.0f32.to_bits());
    e.mem.set_u32(KIND_TABLE, 1);
    e.mem.set_u32(KIND_TABLE + 0x24, 5);
    e.mem.set_u32(KIND_TABLE + 0x48, 1);
    e.mem.set_u32(WOBBLE_TABLE, 0x11);
    e.mem.set_u32(WOBBLE_TABLE + 4, 0x22);
    for (tag, callee) in (0u32..).zip(CALLEES) {
        if apart || !ACTOR_PARTS.contains(&callee) {
            e.register_double(callee, move |e, _| word_ret(e.mem.u32(ANSWERS + 4 * tag)));
        }
    }
    for slot in SLOTS {
        e.register_double(VT_FN + slot, move |e, a| {
            let vt = e.mem.u32(a[0]);
            word_ret(e.mem.u32(vt + VT_SLOTS + slot))
        });
    }
    // The faction changes added: `0042e800` answers them from then on.
    e.register_double(0x0042_e760, |e, _| {
        let added = e.mem.u32(ADDED_CHANGES);
        set(e, 0x0042_e800, added);
        word_ret(0)
    });
    // A group's type is the group (so the picked group can match the step's).
    e.register_double(0x005f_2440, |_, a| word_ret(a[0] & 0xffff));
    // Whether a group is an iron sights one (groups 3 and up).
    e.register_double(0x005f_2750, |_, a| word_ret(u32::from(a[0] & 0xffff >= 3)));
    e.register_double(0x0044_edb0, |e, a| word_ret(e.mem.u32(a[0] + 0x10)));
    e.register_double(0x0070_ec90, |_, a| word_ret(a[0] ^ 0x40));
}

/// The objects of a seed's world.
struct World {
    actor: u32,
    process: u32,
    player: u32,
    controller: u32,
    extra: u32,
    other: u32,
}

/// A world of `seed`, for a Diff that leaves the AI family out when `apart`.
fn world(e: &mut Engine, seed: u32, apart: bool) -> World {
    stand_ins(e, apart);
    let mut r = Rng(0x9e37_79b9_7f4a_7c15 ^ u64::from(seed).wrapping_mul(0x2545_f491));
    let actor = object(e, 0xf00);
    let process = object(e, 0x800);
    let owner = object(e, 0x10);
    let player = if seed % 5 == 0 {
        actor
    } else {
        object(e, 0xf00)
    };
    e.mem.set_u32(PLAYER, player);
    let hud = e.mem.alloc(0x10);
    let v = r.pick(&[hud, hud, 0]);
    e.mem.set_u32(HUD_MAIN_MENU, v);
    let v = r.pick(&[0, 4, 1]);
    e.mem.set_u32(HUD_MODE_OBJECT + 8, v);
    let v = r.pick(&FLOATS);
    e.mem.set_u32(RESET_FLOAT, v);

    // The actor: its process, actor value owner, mover, floats and slots.
    let v = r.pick(&[process, process, process, 0]);
    e.mem.set_u32(actor + 0x68, v);
    let vt = e.mem.u32(owner);
    e.mem.set_u32(actor + 0xa4, vt);
    e.mem.set_u32(player + 0xa4, vt);
    e.mem.set_u32(actor + 0x190, 0x0600_0190);
    let v = r.pick(&FLOATS);
    e.mem.set_u32(actor + 0x188, v);
    for slot in [0x360, 0x22c, 0x21c] {
        let v = r.pick(&[0, 1, 0]);
        answer(e, actor, slot, v);
    }
    let v = r.pick(&[0, 0x0700_0000]);
    answer(e, actor, 0x428, v);
    answer(e, actor, 0x238, 0x0123_4567);
    // Pain refused (`Actor::TriggerPain` stops at the slot 0x230).
    answer(e, actor, 0x230, 1);
    for slot in [0xc, 0x10, 0x14, 0x18, 0x20] {
        let v = r.pick(&FLOATS);
        answer(e, owner, slot, v);
    }
    let v = r.pick(&[0, 0, 1]);
    answer(e, owner, 8, v);

    // The process: its cached values, level, words and slots.
    let cached = e.mem.alloc(0x50);
    let v = r.pick(&[0, 0xffff_ffff, 0x180]);
    e.mem.set_u32(cached + 0x44, v);
    let v = r.pick(&[cached, cached, 0]);
    e.mem.set_u32(process + 0x2c, v);
    let v = r.pick(&[0, 0, 1]);
    e.mem.set_u32(process + 0x28, v);
    let v = r.pick(&[0, 1]);
    e.mem.set_u32(process + 0x2ac, v);
    for slot in [0x6e8, 0x6f0, 0x404, 0x454, 0x30c] {
        let v = r.pick(&[0, 1]);
        answer(e, process, slot, v);
    }
    let v = r.pick(&[0, 4, 0x20, 0x2000, 0x22]);
    answer(e, process, 0x618, v);
    let v = r.pick(&[0, 0, 1]);
    answer(e, process, 0x4bc, v);

    // The character controller's contacts: two, the list ended by an empty node or a null.
    let controller = e.mem.alloc(0x700);
    let v = r.pick(&[controller, controller, 0]);
    answer(e, process, 0x28c, v);
    let end = e.mem.alloc(8);
    let second = e.mem.alloc(8);
    let mut contacts = [0; 2];
    for (i, contact) in contacts.iter_mut().enumerate() {
        *contact = e.mem.alloc(0x30);
        let proxy = if i == 0 {
            0x0400_0000
        } else {
            r.pick(&[0x0400_0000, 0])
        };
        e.mem.set_u32(*contact, proxy);
        for at in (4..0x28).step_by(4) {
            let v = r.pick(&FLOATS);
            e.mem.set_u32(*contact + at, v);
        }
    }
    e.mem.set_u32(controller + 0x648, contacts[0]);
    e.mem.set_u32(controller + 0x64c, second);
    e.mem.set_u32(second, contacts[1]);
    let v = r.pick(&[end, 0]);
    e.mem.set_u32(second + 4, v);
    set(e, 0x004a_e750, 0x0400_0100);
    let body = e.mem.alloc(0x10);
    let v = r.pick(&[0x0400_0800, 0x0400_0800, 0]);
    e.mem.set_u32(body + 8, v);
    let v = r.pick(&[body, body, 0]);
    set(e, 0x004b_5a20, v);
    let reference = object(e, 0x10);
    let v = r.pick(&[0, 1]);
    answer(e, reference, 0x224, v);
    let v = r.pick(&[3, 1]);
    answer(e, reference, 0x304, v);
    let v = r.pick(&[reference, reference, 0]);
    set(e, 0x0056_f930, v);
    let v = r.pick(&[0, reference, 0]);
    e.mem.set_u32(player + 0x638, v);
    for callee in [0x0045_7990, 0x004b_5400, 0x0062_be90] {
        let v = r.pick(&FLOATS);
        set(e, callee, v);
    }
    // The hit data's constructor (`009b4d90`) answers null: `Actor::HitMe` stops at its test.
    let block = e.mem.alloc(0x70);
    let v = r.pick(&[block, block, 0]);
    set(e, 0x0040_1000, v);

    // The faction changes, on an empty extra data list (the model lookup the locomotion's reload
    // reaches reads its presence bits).
    let extra_list = e.mem.alloc(0x20);
    set(e, 0x005d_43c0, extra_list);
    let v = r.pick(&[0, 0x0400_0300]);
    set(e, 0x0042_e800, v);
    let v = r.pick(&[0, 0x0400_0300]);
    e.mem.set_u32(ADDED_CHANGES, v);

    // The condition callbacks: the base form's body parts, the legs' conditions.
    let base = object(e, 0x10);
    let part = e.mem.alloc(0x10);
    let v = r.pick(&[0x0400_0400, 0]);
    answer(e, base, 0x180, v);
    set(e, 0x0041_81e0, base);
    let v = r.pick(&[part, 0]);
    set(e, 0x005e_5130, v);
    set(e, 0x0068_38b0, 0x0400_0500);
    set(e, 0x0055_d520, 0x0400_0600);
    for callee in [0x0064_6800, 0x0064_36c0, 0x0064_9530, 0x0064_9580] {
        let v = r.pick(&FLOATS);
        set(e, callee, v);
    }
    let v = r.pick(&[0, 1]);
    set(e, 0x0040_6d70, v);
    let v = r.pick(&[100, 0, 0x0100_0001]);
    set(e, 0x005f_0b00, v);
    if seed % 8 == 3 {
        // The endurance sum rounds differently at 24 bits: 16777217 + (-1) + (-16777300).
        answer(e, owner, 0x14, 0xbf80_0000);
        answer(e, owner, 0x18, 0);
        answer(e, owner, 0x10, 0);
        set(e, 0x005f_0b00, 0x0100_0001);
        set(e, 0x0064_36c0, 0xcb80_002a);
    }

    // The surprised message.
    let v = r.pick(&[0, 1]);
    answer(e, player, 0x358, v);
    let v = r.pick(&[0, 0, 1]);
    set(e, 0x0095_26b0, v);
    set(e, 0x004c_69f0, 0x0400_0700);
    answer(e, process, 0x22c, 0x0400_0800);

    // The idles: the animation's two groups and their types.
    let animation = e.mem.alloc(0x200);
    for at in [0x124, 0x128] {
        let v = r.pick(&[0x0400_0900, 0]);
        e.mem.set_u32(animation + at, v);
    }
    let v = r.pick(&[animation, animation, 0]);
    answer(e, actor, 0x1e4, v);
    let v = r.pick(&[0, 1]);
    set(e, 0x0049_85b0, v);
    let v = r.pick(&[1, 7, 0x14, 2]);
    set(e, 0x0082_5c00, v);

    // The rotate requests.
    let v = r.pick(&[1, 1, 0]);
    set(e, 0x0088_43a0, v);
    for callee in [0x009d_ce20, 0x009d_ce80, 0x009d_ba30] {
        let v = r.pick(&[0, 1]);
        set(e, callee, v);
    }

    // The iron sights: the setting, the first person's node, the animation's step and its kind,
    // the held item, the player's view and the groups.
    let setting = e.mem.alloc(4);
    let v = r.pick(&[0, 1]);
    e.mem.set_u8(setting, v as u8);
    set(e, 0x0040_8d60, setting);
    e.mem.set_u32(player + 0x694, 0x0400_0a00);
    e.mem.set_u32(player + 0xe34, 0x5555);
    let v = r.pick(&[0, 1]);
    e.mem.set_u8(player + 0x650, v as u8);
    set(e, 0x004a_ae30, 0x0400_0b00);
    let v = r.pick(&[0x0400_0c00, 0x0400_0c00, 0]);
    answer(e, process, 0x1b8, v);
    let step = e.mem.alloc(0x50);
    let v = r.pick(&[0, 3, 0]);
    e.mem.set_u32(step + 0x44, v);
    let v = r.pick(&[step, step, 0]);
    set(e, 0x0049_1040, v);
    set(e, 0x0048_f7f0, 0x0400_0d00);
    let v = r.pick(&[0, 1, 2, 4]);
    set(e, 0x005f_2420, v);
    for callee in [
        0x008b_2c10,
        0x008b_2bf0,
        0x0057_37e0,
        0x0052_4d10,
        0x004a_d030,
        0x004b_d8d0,
        0x0044_6390,
        0x0095_0460,
        0x004b_da70,
    ] {
        let v = r.pick(&[0, 1]);
        set(e, callee, v);
    }
    if apart && seed % 3 == 0 {
        e.register_double(0x0089_7910, |_, a| word_ret(a[1]));
    } else {
        let v = r.pick(&[1, 4]);
        set(e, 0x0089_7910, v);
    }
    let v = r.pick(&[0, 1, 4]);
    set(e, 0x0047_d3b0, v);
    let held = e.mem.alloc(0x10);
    e.mem.set_u32(held + 8, 0x0400_0e00);
    let v = r.pick(&[held, held, 0]);
    answer(e, process, 0x148, v);
    set(e, 0x0050_4e60, 0x0400_0f00);
    let v = r.pick(&[1, 1, 0]);
    set(e, 0x0048_cee0, v);
    let v = r.pick(&[0x0400_1000, 0]);
    set(e, 0x0095_0a60, v);

    // The constraint template: the 3D's object, the extra data and its elements.
    let object3d = object(e, 0x10);
    let v = r.pick(&[0x0400_1100, 0]);
    answer(e, object3d, 0x9c, v);
    let v = r.pick(&[object3d, object3d, 0]);
    answer(e, actor, 0x1d0, v);
    let extra = e.mem.alloc(0x20);
    let v = r.pick(&[0, 1, 2]);
    e.mem.set_u32(extra + 0x14, v);
    let v = r.pick(&[extra, extra, 0]);
    set(e, 0x00a5_bdd0, v);
    set(e, 0x0043_8170, 0x0400_1200);
    let element = e.mem.alloc(8);
    e.mem.set_u32(element, 0x0400_1300);
    set(e, 0x006a_7ad0, element);
    set(e, 0x0041_3f40, 0x0400_1400);
    let v = r.pick(&FLOATS);
    set(e, 0x0056_7400, v);

    // The use-weapon package.
    set(e, 0x0067_0b90, 0x0400_1500);
    let v = r.pick(&[0x0400_1600, 0]);
    set(e, 0x0067_f030, v);
    let v = r.pick(&[0x0400_1700, 0]);
    set(e, 0x0067_ff70, v);
    // The editor package: the process's (slot 0x22c) unless an interrupt one, else the extra
    // data's.
    let v = r.pick(&[0, 1]);
    set(e, 0x0067_8610, v);
    let v = r.pick(&[0, 0x0400_1800]);
    set(e, 0x0041_cb10, v);
    let data = e.mem.alloc(0x20);
    set(e, 0x0067_2d10, data);

    // The karma, the action value and the greeting.
    let other = e.mem.alloc(0x40);
    let v = r.pick(&[1, 2, 0]);
    e.mem.set_u32(other + 0x18, v);
    e.mem.set_u32(other + 0x10, 2);
    let karma = e.mem.alloc(0x240);
    let v = r.pick(&[karma, 0]);
    e.mem.set_u32(actor + 0xac, v);
    let v = r.pick(&[5, 0xffff_fffb]);
    set(e, 0x0047_c860, v);
    set(e, 0x0043_fcd0, 0x0400_1b00);
    set(e, 0x0043_b230, 0x0400_1c00);
    let v = r.pick(&[0x0400_1d00, 0]);
    set(e, 0x0065_3270, v);
    let time = e.mem.alloc(4);
    let v = r.pick(&FLOATS);
    e.mem.set_u32(time, v);
    set(e, 0x0040_3e20, time);
    let owner_block = e.mem.alloc(8);
    let v = r.pick(&[0, 1]);
    e.mem.set_u32(owner_block, v);
    let v = r.pick(&[owner_block, owner_block, 0]);
    set(e, 0x005d_8a70, v);
    let v = r.pick(&FLOATS);
    e.mem.set_u32(player + 0xe24, v);
    let v = r.pick(&[0, 1000, 0x8000_0001]);
    set(e, 0x0045_7fe0, v);

    World {
        actor,
        process,
        player,
        controller,
        extra,
        other,
    }
}

/// The actor value owner of the seed's actor, null for one seed in seven.
fn owner(w: &World, case: &Case) -> u32 {
    if case.word(0) % 7 == 0 {
        0
    } else {
        w.actor + 0xa4
    }
}

/// The callbacks' source: the player's owner, none, or the actor's own.
fn source(w: &World, case: &Case) -> u32 {
    match case.word(0) % 3 {
        0 => w.player + 0xa4,
        1 => 0,
        _ => w.actor + 0xa4,
    }
}

/// The common part of every test here, and the world every Diff runs over.
trait Common {
    fn on_world(self, extra: &[Input], words: fn(&World, &Case) -> Vec<u32>) -> Diff;
    /// [`Common::on_world`] with the actor's process always there (for the bodies that, as the
    /// exe's, call its slots without a test).
    fn on_world_with_process(self, extra: &[Input], words: fn(&World, &Case) -> Vec<u32>) -> Diff;
    /// [`Common::on_world`] with the AI family left out, for the bodies whose members
    /// ([`ACTOR_PARTS`]) are stand-ins.
    fn apart(self, extra: &[Input], words: fn(&World, &Case) -> Vec<u32>) -> Diff;
    /// Under the main thread's control word only: the body moves and compares its floats but does
    /// no arithmetic with them, so the precision can't change what it does.
    fn moves_floats(self) -> Diff;
    /// [`Common::on_world`] with the actor value owner as the only word, under one control word.
    fn on_owner(self) -> Diff;
    /// [`Common::on_world`] with the actor as the only word, under one control word.
    fn on_actor(self) -> Diff;
    /// The cached values' owner as the only word, under one control word.
    fn on_cached_owner(self) -> Diff;
    /// The process and a float of [`FLOATS`], under one control word.
    fn on_cached_setter(self) -> Diff;
    /// The player as the only word, under one control word.
    fn on_player(self) -> Diff;
}

/// The world `words` picks from, over the seeds and `extra`.
fn over_world(
    diff: Diff,
    extra: &[Input],
    words: fn(&World, &Case) -> Vec<u32>,
    apart: bool,
) -> Diff {
    let mut inputs = vec![Input::Of(&SEEDS)];
    inputs.extend_from_slice(extra);
    diff.family(&leaf::LEAVES)
        .goes_by_address(BY_ADDRESS)
        .inputs(&inputs)
        .max_cases(40)
        .setup(move |e, case| {
            let w = world(e, case.word(0), apart);
            words(&w, case)
        })
}

impl Common for Diff {
    fn on_world(self, extra: &[Input], words: fn(&World, &Case) -> Vec<u32>) -> Diff {
        over_world(self.family(&AI), extra, words, false)
    }

    fn apart(self, extra: &[Input], words: fn(&World, &Case) -> Vec<u32>) -> Diff {
        over_world(self.goes_by_address(AI_BY_ADDRESS), extra, words, true)
    }

    fn on_world_with_process(self, extra: &[Input], words: fn(&World, &Case) -> Vec<u32>) -> Diff {
        self.on_world(extra, words).setup(move |e, case| {
            let w = world(e, case.word(0), false);
            e.mem.set_u32(w.actor + 0x68, w.process);
            words(&w, case)
        })
    }

    fn moves_floats(self) -> Diff {
        self.control_words(&[MAIN_THREAD])
    }

    fn on_owner(self) -> Diff {
        self.on_world(&[], |w, case| vec![owner(w, case)])
            .moves_floats()
    }

    fn on_actor(self) -> Diff {
        self.on_world(&[], |w, _| vec![w.actor]).moves_floats()
    }

    fn on_cached_owner(self) -> Diff {
        self.on_world(&[], |w, _| vec![w.actor + 0xa8])
            .moves_floats()
    }

    fn on_cached_setter(self) -> Diff {
        self.on_world(&[Input::Of(&FLOATS)], |w, case| {
            vec![w.process, case.word(1)]
        })
        .moves_floats()
    }

    fn on_player(self) -> Diff {
        self.on_world(&[], |w, _| vec![w.player]).moves_floats()
    }
}

const INDICES: [u32; 8] = [0x19, 0x1d, 0x1e, 0x1f, 0x48, 0x10, 0x1a, 0x2f];
const LOCOMOTION: [u32; 7] = [
    0x3f80_0000,
    0,
    0x4000_0000,
    0x8000_0000,
    0x3f00_0000,
    0x7fc0_0000,
    0xbf80_0000,
];

#[test]
fn actor_p6_faction_and_contacts() {
    Diff::new(entry!(0x008b_8f20, actor_p6::add_faction_change(Ptr, u32)))
        .on_world(&[Input::Of(&[7, 0])], |w, case| vec![w.actor, case.word(1)])
        .moves_floats()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_8f90, actor_p6::controller_contacts(Ptr)))
        .on_actor()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_9220, actor_p6::contact_list(Ptr) -> Ptr))
        .on_world(&[], |w, _| vec![w.controller])
        .moves_floats()
        .run()
        .assert_same();
}

/// The callbacks' inputs: an index, the previous value and the change.
const CONDITION_INPUTS: [Input; 3] = [Input::Of(&INDICES), Input::Of(&FLOATS), Input::Of(&FLOATS)];

fn condition_words(w: &World, case: &Case) -> Vec<u32> {
    vec![
        owner(w, case),
        case.word(1),
        case.word(2),
        case.word(3),
        source(w, case),
    ]
}

#[test]
fn actor_p6_condition_callbacks() {
    Diff::new(entry!(
        0x008b_9240,
        actor_p6::condition_modified(Ptr, i32, f32, f32, Ptr)
    ))
    .on_world(&CONDITION_INPUTS, condition_words)
    .moves_floats()
    .max_cases(96)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_9830,
        actor_p6::mobility_condition_modified(Ptr, i32, f32, f32, Ptr)
    ))
    .on_world(&CONDITION_INPUTS, condition_words)
    .max_cases(64)
    .run()
    .assert_same();
}

#[test]
fn actor_p6_health_endurance_and_locomotion() {
    Diff::new(entry!(
        0x008b_9960,
        actor_p6::health_or_fatigue_modified(Ptr, i32, f32, f32)
    ))
    .on_world(
        &[
            Input::Of(&[0x10, 0x16, 0x19]),
            Input::Of(&FLOATS),
            Input::Of(&FLOATS),
        ],
        |w, case| vec![owner(w, case), case.word(1), case.word(2), case.word(3)],
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_9ea0,
        actor_p6::endurance_modified(Ptr, u32, f32, f32)
    ))
    .on_world(&[Input::Of(&FLOATS), Input::Of(&FLOATS)], |w, case| {
        vec![owner(w, case), 0x16, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_a090,
        actor_p6::queue_replacement_locomotion(Ptr, f32, f32, f32)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(BY_ADDRESS)
    .inputs(&[
        Input::Of(&LOCOMOTION),
        Input::Of(&LOCOMOTION),
        Input::Of(&LOCOMOTION),
    ])
    .max_cases(64)
    .setup(|e, case| {
        let w = world(e, 1, true);
        vec![w.actor, case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn actor_p6_stat_and_other_callbacks() {
    Diff::new(entry!(0x008b_9ab0, actor_p6::medicine_modified(Ptr)))
        .on_owner()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_9b10, actor_p6::survival_modified(Ptr)))
        .on_owner()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_9cc0, actor_p6::paralysis_modified(Ptr)))
        .on_owner()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_9db0, actor_p6::healing_rate_modified(Ptr)))
        .on_owner()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_a210, actor_p6::value_39_modified(Ptr)))
        .on_owner()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_a140, actor_p6::combat_value_modified(Ptr)))
        .on_owner()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_a270, actor_p6::slot_3c4_callback(Ptr)))
        .on_owner()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_a2b0, actor_p6::callback_8c4400(Ptr)))
        .on_owner()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008b_a2f0,
        actor_p6::surprised_message(Ptr, u32, f32)
    ))
    .on_world(&[Input::Of(&FLOATS)], |w, case| {
        vec![owner(w, case), 0x10, case.word(1)]
    })
    .moves_floats()
    .run()
    .assert_same();
}

/// The cached values' owner of the actor, or of a null actor.
fn actor_or_null(w: &World, case: &Case) -> Vec<u32> {
    vec![if case.word(1) == 0 {
        0xa8
    } else {
        w.actor + 0xa8
    }]
}

#[test]
fn actor_p6_cached_values() {
    Diff::new(entry!(0x008b_9790, actor_p6::cached_perception(Ptr) -> f32))
        .on_cached_owner()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_9d20, actor_p6::cached_paralysis(Ptr) -> f32))
        .on_cached_owner()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_9e10, actor_p6::cached_healing_rate(Ptr) -> f32))
        .on_cached_owner()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_9ff0, actor_p6::cached_endurance(Ptr) -> f32))
        .on_cached_owner()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_be20, actor_p6::cached_word_30(Ptr) -> u32))
        .on_cached_owner()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_beb0, actor_p6::cached_word_34(Ptr) -> u32))
        .on_cached_owner()
        .run()
        .assert_same();
    // These two hand on a null owner for a null actor.
    Diff::new(entry!(0x008b_9b70, actor_p6::cached_medicine(Ptr) -> f32))
        .on_world(&[Input::Of(&[1, 0])], actor_or_null)
        .moves_floats()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_9c10, actor_p6::cached_survival(Ptr) -> f32))
        .on_world(&[Input::Of(&[1, 0])], actor_or_null)
        .moves_floats()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008b_97f0,
        actor_p6::set_cached_perception(Ptr, f32)
    ))
    .on_cached_setter()
    .run()
    .assert_same();
    Diff::new(entry!(0x008b_9be0, actor_p6::set_cached_medicine(Ptr, f32)))
        .on_cached_setter()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_9c80, actor_p6::set_cached_survival(Ptr, f32)))
        .on_cached_setter()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008b_9d80,
        actor_p6::set_cached_paralysis(Ptr, f32)
    ))
    .on_cached_setter()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_9e70,
        actor_p6::set_cached_healing_rate(Ptr, f32)
    ))
    .on_cached_setter()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_a050,
        actor_p6::set_cached_endurance(Ptr, f32)
    ))
    .on_cached_setter()
    .run()
    .assert_same();
    Diff::new(entry!(0x008b_be70, actor_p6::set_cached_word_30(Ptr, u32)))
        .on_cached_setter()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_bf00, actor_p6::set_cached_word_34(Ptr, u32)))
        .on_cached_setter()
        .run()
        .assert_same();
}

#[test]
fn actor_p6_process_flags_and_idles() {
    Diff::new(entry!(0x008b_a440, actor_p6::heavy_armor_worn(Ptr) -> u8))
        .on_actor()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_a470, actor_p6::process_slot_6f0(Ptr) -> u8))
        .on_actor()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_bc10, actor_p6::iron_sights(Ptr) -> u8))
        .on_actor()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_a4a0, actor_p6::anim_idle_queued(Ptr) -> bool))
        .on_world_with_process(&[], |w, _| vec![w.actor])
        .moves_floats()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008b_a530,
        actor_p6::playing_lower_body_special_idle(Ptr) -> bool
    ))
    .on_world_with_process(&[], |w, _| vec![w.actor])
    .moves_floats()
    .run()
    .assert_same();
    Diff::new(entry!(0x008b_b5a0, actor_p6::process_word_2ac(Ptr) -> u32))
        .on_world(&[], |w, _| vec![w.process])
        .moves_floats()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_bbd0, actor_p6::byte_650(Ptr) -> u8))
        .on_player()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_bbf0, actor_p6::set_sighting_node(Ptr, u32)))
        .on_world(&[Input::Of(&[0x0400_0b00, 0])], |w, case| {
            vec![w.player, case.word(1)]
        })
        .moves_floats()
        .run()
        .assert_same();
}

#[test]
fn actor_p6_rotate_and_flee() {
    Diff::new(entry!(
        0x008b_b520,
        actor_p6::rotate_towards(Ptr, f32, f32, f32, u8) -> bool
    ))
    .apart(&[Input::Of(&FLOATS), Input::Flag], |w, case| {
        vec![
            w.actor,
            case.word(1),
            0x3f00_0000,
            0xc0c0_0000,
            case.word(2),
        ]
    })
    .moves_floats()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_b5c0,
        actor_p6::rotate_by_angle(Ptr, f32, u8) -> bool
    ))
    .apart(&[Input::Of(&FLOATS), Input::Flag], |w, case| {
        vec![w.actor, case.word(1), case.word(2)]
    })
    .moves_floats()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_b630,
        actor_p6::set_pathfinding_flee(Ptr, u32) -> u8
    ))
    .apart(&[Input::Flag], |w, case| vec![w.actor, case.word(1)])
    .moves_floats()
    .run()
    .assert_same();
}

#[test]
fn actor_p6_iron_sights() {
    Diff::new(entry!(
        0x008b_b650,
        actor_p6::set_iron_sights(Ptr, u8, u8, u8)
    ))
    .apart(&[Input::Flag, Input::Flag, Input::Flag], |w, case| {
        vec![w.actor, case.word(1), case.word(2), case.word(3)]
    })
    .moves_floats()
    .max_cases(96)
    .run()
    .assert_same();
}

#[test]
fn actor_p6_constr_template() {
    Diff::new(entry!(
        0x008b_bc40,
        actor_p6::apply_constr_template(Ptr, u32) -> bool
    ))
    .on_world(&[], |w, _| vec![w.actor, 0x0400_2000])
    .moves_floats()
    .run()
    .assert_same();
    Diff::new(entry!(0x008b_bd60, actor_p6::element_at(Ptr, u32) -> u32))
        .on_world(&[Input::Of(&[0, 1])], |w, case| vec![w.extra, case.word(1)])
        .moves_floats()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_bd90, actor_p6::element_count(Ptr) -> u32))
        .on_world(&[], |w, _| vec![w.extra])
        .moves_floats()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_be00, actor_p6::reset_float_188(Ptr)))
        .on_actor()
        .run()
        .assert_same();
}

#[test]
fn actor_p6_use_weapon_package() {
    Diff::new(entry!(
        0x008b_bf40,
        actor_p6::start_use_weapon_package(Ptr, u32, u32, u32, u16, u32, u8, u8, u8, u8)
    ))
    .on_world(&[Input::Of(&[0x0400_2100, 0]), Input::Flag], |w, case| {
        let flag = case.word(2);
        vec![
            w.actor,
            0x0400_2200,
            0x0400_2300,
            0x0400_2400,
            0x0123,
            case.word(1),
            flag,
            1 - flag,
            flag,
            1,
        ]
    })
    .moves_floats()
    .run()
    .assert_same();
}

#[test]
fn actor_p6_karma_and_greeting() {
    Diff::new(entry!(0x008b_c240, actor_p6::set_action_value(Ptr, u32)))
        .on_world(&[], |w, _| vec![w.actor, 0x2a])
        .moves_floats()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_c270, actor_p6::karma_callback(Ptr, Ptr)))
        .on_world(&[], |w, _| vec![w.actor, w.other])
        .moves_floats()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_c300, actor_p6::register_karma_callback(Ptr)))
        .on_actor()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008b_c3d0,
        actor_p6::start_greeting_player(Ptr, u32)
    ))
    .on_world(&[Input::Of(&[1, 0])], |w, case| {
        vec![w.actor, if case.word(1) == 0 { 0 } else { w.other }]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_c520,
        actor_p6::greeting_timer_below_zero(Ptr) -> bool
    ))
    .on_player()
    .run()
    .assert_same();
    Diff::new(entry!(0x008b_c560, actor_p6::restart_greeting_timer(Ptr)))
        .on_world(&[], |w, _| vec![w.player])
        .run()
        .assert_same();
}
