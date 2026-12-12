//! The differential tests of `engine_typed::ai::actor_save_buffer` against the translations:
//! `Actor::SaveGame` into a save buffer (`008aaf40`), the buffer format's load (`008ab3a0`), finish
//! of the initial load (`008abc40`) with the player's list append (`008abfa0`), last load step
//! (`008abfe0`) and revert (`008ac1e0`), the package's services test (`008ac680`) and
//! `Actor::IsInCombatantFaction` (`008ac6f0`).
//!
//! One world of a seed: an actor (its own vtable of stand-in slots answering a word each; its base
//! form, loaded 3D, process, form ids, ragdoll and controller, the counted list at +0xfc, state,
//! critical stage, clock stamp, the two objects at +0x12c and +0x130 and its mover), its process,
//! mover and face data (vtables of stand-ins), a buffer (its save kind at +0x17, flag words at
//! +0x28 and +0x2c, its version in slot 0), the player (the actor itself for some seeds), an
//! equipment and inventory of 19 slots with one mismatch or none, and the base form's and the extra
//! data's faction lists. The buffer's reads copy the bytes a saved image of the actor holds at the
//! same offsets (other places take a stream of bytes). Every other callee that is not a member is
//! a stand-in answering the seed's word; the buffer's flag tests, the state word, the base form,
//! the 3D, the faction flag, the empty bodies, the list append and `operator new` run as the
//! translations on both sides. The AI members the bodies reach run as themselves, but for two: the
//! initial load's finish keeps its animation's group 3 loaded, so the animation is not made again
//! (`00887d00`), and the last load step, whose members update the actor's 3D, position, alpha,
//! critical stage, combat links and limbs, runs without the AI family (its typed calls by address)
//! against stand-ins for those members.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::ai::{actor_save_buffer, AI};

/// The stand-in slots: the actor's own (`ACTOR_FN + slot`) and every other object's (`VT_FN +
/// slot`); each answers the object's word for it (the vtable's second half).
const VT_FN: u32 = 0x00ff_4000;
const ACTOR_FN: u32 = 0x00ff_5000;
const VT_SLOTS: u32 = 0x800;
/// The stand-ins' answers (one word a tag).
const ANSWERS: u32 = 0x0300_0000;
/// The globals the bodies read: the player, the exe's float the four floats are reset to and its
/// double 0.0.
const PLAYER: u32 = 0x011d_ea3c;
const RESET_FLOAT: u32 = 0x0101_2054;
const ZERO_DOUBLE: u32 = 0x0101_2060;

/// The save kind and flag words' bits the bodies test.
const FLAG_BITS: u32 = 0x0400 | 0x8_0000 | 0x80_0000 | 0x40_0000 | 4 | 0x800_0020 | 0x2_0000;

/// Form ids: none, one whose form casts and one whose form does not.
const IDS: [u32; 3] = [0, 0x1234, 0x0005_6789];
/// The clock and the stamps (ordinary floats).
const CLOCKS: [u32; 4] = [0x42c9_0000, 0x4050_0000, 0, 0x4974_2400];
const STAMPS: [u32; 4] = [0x3f00_0000, 0x4000_0000, 0xbfa0_0000, 0x42c6_0000];

/// The answers' tags.
const T_ACTOR: u32 = 1;
const T_SAVED: u32 = 2;
const T_CURSOR: u32 = 3;
const T_CLOCK: u32 = 4;
const T_PLACE: u32 = 5;
const T_NEXT_ID: u32 = 6;
const T_COUNT: u32 = 7;
const T_LOAD_ID: u32 = 8;
const T_CHANGES: u32 = 9;
const T_NAME: u32 = 10;
const T_LILY: u32 = 11;
const T_GROUP_LOADED: u32 = 12;
const T_CONTROLLER_VALUE: u32 = 13;
const T_VALUE: u32 = 14;
const T_RAGDOLL_DATA: u32 = 15;
const T_TALKING: u32 = 16;
const T_HEALTH: u32 = 18;
const T_SHOULD_RAGDOLL: u32 = 19;
const T_INTERRUPT: u32 = 20;
const T_EXTRA_PACKAGE: u32 = 21;
const T_FACTIONS: u32 = 23;
const T_FACTION_CHANGES: u32 = 24;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn answer_of(e: &Engine, tag: u32) -> u32 {
    e.mem.u32(ANSWERS + 4 * tag)
}

fn set_answer(e: &mut Engine, tag: u32, word: u32) {
    e.mem.set_u32(ANSWERS + 4 * tag, word);
}

/// Answers the tag's word.
fn answered<const TAG: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret(answer_of(e, TAG))
}

/// A slot's stand-in: the object's word for it.
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(a[0]);
    ret(e.mem.u32(vt + VT_SLOTS + SLOT))
}

/// The actor's slot 0x22c: bit `a[1]` (0 or 1) of the actor's word for it.
fn actor_slot_22c(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(a[0]);
    ret((e.mem.u32(vt + VT_SLOTS + 0x22c) >> (a[1] & 1)) & 1)
}

/// The load buffer's read of `(address, size)`: the saved image's bytes at the same offsets of the
/// actor, the stream's next bytes elsewhere.
fn buffer_read(e: &mut Engine, a: &[u32]) -> Ret {
    let actor = answer_of(e, T_ACTOR);
    let saved = answer_of(e, T_SAVED);
    for i in 0..a[2] {
        let at = a[1].wrapping_add(i);
        let byte = if at.wrapping_sub(actor) < 0x200 {
            e.mem.u8(saved + (at - actor))
        } else {
            let cursor = answer_of(e, T_CURSOR);
            set_answer(e, T_CURSOR, cursor + 1);
            e.mem.u8(saved + 0x200 + (cursor & 0xff))
        };
        e.mem.set_u8(at, byte);
    }
    ret(0)
}

/// The seed's word stream.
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

/// An object of `size` bytes with its own vtable of stand-in slots at `base`, answering 0.
fn object(e: &mut Engine, base: u32, size: u32) -> u32 {
    let vt = e.mem.alloc(2 * VT_SLOTS);
    for at in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + at, base + at);
    }
    let o = e.mem.alloc(size);
    e.mem.set_u32(o, vt);
    o
}

fn answer(e: &mut Engine, object: u32, slot: u32, word: u32) {
    let vt = e.mem.u32(object);
    e.mem.set_u32(vt + VT_SLOTS + slot, word);
}

/// A list node (its item, then the next node).
fn node(e: &mut Engine, item: u32, next: u32) -> u32 {
    let n = e.mem.alloc(8);
    e.mem.set_u32(n, item);
    e.mem.set_u32(n + 4, next);
    n
}

/// A faction entry (a node whose item is a faction: flag 4 at +0x34, expelled by bit 0 of +0x38).
fn faction_entry(e: &mut Engine, r: &mut Rng) -> u32 {
    let faction = e.mem.alloc(0x40);
    e.mem.set_u32(faction + 0x34, r.pick(&[0, 4]));
    e.mem.set_u32(faction + 0x38, r.pick(&[0, 1]));
    node(e, faction, 0)
}

/// The stand-ins and the exe's pages.
fn stand_ins(e: &mut Engine) {
    e.map(ANSWERS, 0x1000);
    e.map(0x0101_2000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    e.mem.set_u32(RESET_FLOAT, 0xbf80_0000);
    e.mem.set_u64(ZERO_DOUBLE, 0);
    macro_rules! slots {
        ($base:expr; $($s:literal)*) => { $( e.register($base + $s, slot::<$s>); )* };
    }
    slots!(VT_FN; 0x0 0x28 0x2c 0x30 0x34 0x38 0x144 0x148 0x180 0x1b8 0x22c 0x28c 0x464 0x468
        0x478 0x54c 0x568 0xd8 0xf4);
    slots!(ACTOR_FN; 0x1d0 0x1e8 0x214 0x21c 0x2a0 0x2e8 0x360);
    e.register(ACTOR_FN + 0x22c, actor_slot_22c);
    macro_rules! answered_at {
        ($($a:literal => $t:expr),* $(,)?) => { $( e.register($a, answered::<{ $t }>); )* };
    }
    answered_at!(
        0x0093_2a00 => 0, 0x0093_2b70 => 0, 0x0086_5e50 => 0, 0x0086_5df0 => 0,
        0x0086_5ff0 => 0, 0x0093_7b50 => 0, 0x0093_7c60 => 0, 0x0093_7d50 => 0,
        0x0044_59e0 => 0, 0x005f_9e00 => 0, 0x0060_47c0 => 0, 0x00c7_c150 => 0,
        0x00ca_0cd0 => 0, 0x00ca_2ad0 => 0, 0x00c9_b670 => 0, 0x00a5_9c60 => 0,
        0x0057_b520 => 0, 0x0057_1b50 => 0, 0x00c7_b6a0 => 0, 0x0057_7330 => 0,
        0x0056_2230 => 0, 0x0056_29a0 => 0, 0x0062_9670 => 0, 0x0047_0470 => 0,
        0x0040_1030 => 0, 0x0042_e8e0 => 0, 0x0095_0a60 => 0, 0x0049_7280 => 0,
        0x0086_5f20 => T_PLACE, 0x0086_48a0 => T_NEXT_ID, 0x0086_4a60 => T_COUNT,
        0x004b_f220 => T_CHANGES, 0x0055_d520 => T_NAME, 0x00ec_7750 => T_LILY,
        0x0049_4710 => T_GROUP_LOADED, 0x004a_3a20 => T_VALUE,
        0x0041_d6d0 => T_RAGDOLL_DATA, 0x0043_7bd0 => T_TALKING,
        0x005f_0b00 => T_HEALTH, 0x0062_c3c0 => T_SHOULD_RAGDOLL,
        0x0067_8610 => T_INTERRUPT, 0x0041_cb10 => T_EXTRA_PACKAGE,
        0x005d_8a70 => T_FACTIONS, 0x0042_e800 => T_FACTION_CHANGES,
    );
    // The clock, a float in `ST0`.
    e.register(0x0096_d490, |e, _| Ret {
        st0: f64::from(f32::from_bits(answer_of(e, T_CLOCK))),
        ..Ret::default()
    });
    e.register(0x0086_4980, buffer_read);
    // `LoadFormID_ov2`: the seed's id stored at the address.
    e.register(0x0086_48e0, |e, a| {
        let id = answer_of(e, T_LOAD_ID);
        e.mem.set_u32(a[1], id);
        ret(1)
    });
    // The lookup (a form for each id but 0) and the cast (none for an odd form).
    e.register(0x0048_39c0, |_, a| {
        ret(if a[0] == 0 { 0 } else { a[0] ^ 0x5a5a_0000 })
    });
    e.register(0x00ec_43fb, |_, a| {
        ret(if a[0] & 1 == 0 { a[0] ^ a[3] } else { 0 })
    });
    // The inventory's slot `a[1]`: its array's word.
    e.register(0x004c_8c10, |e, a| ret(e.mem.u32(a[0] + 4 * a[1])));
    // A form's type (its word +4 here) and a package's (`MOVSX` of its byte +0x20).
    e.register(0x0040_1170, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register(0x0041_ca90, |e, a| {
        ret(e.mem.u8(a[0] + 0x20) as i8 as i32 as u32)
    });
    // The reference's extra list (+0x44), the update data's constructor (its `this`), the
    // controller's value (the seed's word in the temporary) and the expelled test (bit 0 of the
    // faction's word +0x38).
    e.register(0x005d_43c0, |_, a| ret(a[0] + 0x44));
    e.register(0x0043_d410, |_, a| ret(a[0]));
    e.register(0x0070_c440, |e, a| {
        let value = answer_of(e, T_CONTROLLER_VALUE);
        e.mem.set_u32(a[1], value);
        ret(a[1])
    });
    e.register(0x0043_7080, |e, a| ret(e.mem.u32(a[1] + 0x38) & 1));
}

/// The members the last load step (`008abfe0`) reaches, stand-ins there: `MobileObject`'s last load
/// step, `Actor::UpdateActor3DPosition`, `UpdateAlpha`, `ApplyCriticalStage`, the combat links and
/// `UpdateDismemberedLimbVel`.
const LAST_STEP_MEMBERS: [u32; 6] = [
    0x0093_2d60,
    0x0088_b150,
    0x008c_4640,
    0x008a_1a70,
    0x008c_1470,
    0x008b_65f0,
];

/// The objects of a seed's world.
struct World {
    actor: u32,
    process: u32,
    buffer: u32,
    player: u32,
}

/// A world of `seed`.
fn world(e: &mut Engine, seed: u32) -> World {
    stand_ins(e);
    let mut r = Rng(0x9e37_79b9_7f4a_7c15 ^ u64::from(seed).wrapping_mul(0x2545_f491));
    let actor = object(e, ACTOR_FN, 0xe00);
    let process = object(e, VT_FN, 0x40);
    let mover = object(e, VT_FN, 0x10);
    let buffer = object(e, VT_FN, 0x40);
    let face = object(e, VT_FN, 0x10);
    let node_3d = e.mem.alloc(0x20);
    // The actor: base form, loaded 3D, process, form ids, ragdoll, list, state and the rest.
    let base = object(e, VT_FN, 0x40);
    e.mem.set_u32(actor + 0x20, base);
    let loaded = e.mem.alloc(0x20);
    e.mem.set_u32(loaded + 0x14, node_3d);
    e.mem.set_u32(actor + 0x64, r.pick(&[loaded, loaded, 0]));
    e.mem
        .set_u32(actor + 0x68, r.pick(&[process, process, process, 0]));
    for offset in [0x70, 0xc0, 0x148] {
        e.mem.set_u32(actor + offset, r.pick(&IDS));
    }
    let ragdoll = e.mem.alloc(0x290);
    let ragdoll_controller = e.mem.alloc(0x10);
    e.mem.set_u32(actor + 0xac, r.pick(&[ragdoll, 0]));
    e.mem
        .set_u32(actor + 0xb0, r.pick(&[ragdoll_controller, 0]));
    let item_a = node(e, 0x0000_0101, 0x1234);
    let item_b = node(e, 0x0000_0202, 0x0005_6789);
    let item = r.pick(&[item_b, 0]);
    let second = node(e, item, 0);
    e.mem.set_u32(actor + 0xfc, r.pick(&[item_a, item_a, 0]));
    e.mem.set_u32(actor + 0x100, r.pick(&[second, second, 0]));
    e.mem.set_u32(actor + 0x108, r.pick(&[0, 1, 2, 5]));
    e.mem.set_u32(actor + 0x10c, r.pick(&[0, 3]));
    e.mem.set_u32(actor + 0x114, r.pick(&STAMPS));
    for offset in [0x12c, 0x130] {
        let o = object(e, VT_FN, 0x10);
        e.mem.set_u32(actor + offset, r.pick(&[o, 0]));
    }
    e.mem.set_u8(actor + 0x18d, r.pick(&[0, 1]) as u8);
    e.mem.set_u32(actor + 0x190, mover);
    // The saved image the load reads: random bytes, an ordinary stamp, the force-update byte and
    // the critical stage picked; then the stream.
    let saved = e.mem.alloc(0x300);
    for at in (0..0x300).step_by(4) {
        let word = r.next();
        e.mem.set_u32(saved + at, word);
    }
    e.mem.set_u32(saved + 0x114, r.pick(&STAMPS));
    e.mem.set_u8(saved + 0x18d, r.pick(&[0, 1]) as u8);
    e.mem.set_u32(saved + 0x10c, r.pick(&[0, 0, 3]));
    set_answer(e, T_ACTOR, actor);
    set_answer(e, T_SAVED, saved);
    // The equipment (its slots' entries at +0x2c, 16 bytes each) and the inventory: 19 slots, every
    // third empty, the rest the same form, but for one slot (or none): a form of type 0xc, a form
    // slot 0xf4 accepts, or a form not worn.
    let plain = object(e, VT_FN, 0x10);
    e.mem.set_u32(plain + 4, 1);
    let typed_c = object(e, VT_FN, 0x10);
    e.mem.set_u32(typed_c + 4, 0xc);
    let refused = object(e, VT_FN, 0x10);
    e.mem.set_u32(refused + 4, 1);
    answer(e, refused, 0xf4, 1);
    let equipment = e.mem.alloc(0x2c + 0x10 * 0x13);
    let changes = e.mem.alloc(0x50);
    let odd = r.pick(&[0x13, 0, 5, 0x12]);
    let mismatch = r.pick(&[0, 1, 2]);
    for index in 0..0x13u32 {
        let (item, form) = if index == odd {
            match mismatch {
                0 => (typed_c, typed_c),
                1 => (refused, refused),
                _ => (plain, 0),
            }
        } else if index % 3 == 0 {
            (0, 0)
        } else {
            (plain, plain)
        };
        e.mem.set_u32(equipment + 0x2c + 0x10 * index, item);
        if form != 0 {
            let entry = e.mem.alloc(0xc);
            e.mem.set_u32(entry + 8, form);
            e.mem.set_u32(changes + 4 * index, entry);
        }
    }
    let weapon = e.mem.alloc(0x10);
    e.mem.set_u32(weapon + 8, r.pick(&[plain, typed_c]));
    // The actor's slots: 3D, equipment, mode, the creature test, the two bits of slot 0x22c and the
    // ragdoll test.
    answer(e, actor, 0x1d0, r.pick(&[node_3d, node_3d, 0]));
    answer(e, actor, 0x1e8, r.pick(&[equipment, equipment, 0]));
    answer(e, actor, 0x214, r.pick(&[0, 9, 4]));
    answer(e, actor, 0x21c, r.pick(&[0, 1]));
    answer(e, actor, 0x22c, r.pick(&[0, 1, 2, 3]));
    answer(e, actor, 0x2e8, r.pick(&[0, 1]));
    // The process: its package (type 0x12 or another), weapon, the two tests, face data, animation
    // and character controller.
    let combat = e.mem.alloc(0x40);
    e.mem.set_u8(combat + 0x20, 0x12);
    let other = e.mem.alloc(0x40);
    e.mem.set_u8(other + 0x20, 3);
    answer(e, process, 0x22c, r.pick(&[combat, other, 0]));
    answer(e, process, 0x148, r.pick(&[weapon, weapon, 0]));
    answer(e, process, 0x478, r.pick(&[0, 1]));
    answer(e, process, 0x144, r.pick(&[face, 0]));
    answer(e, process, 0x1b8, r.pick(&[0x0600_0000, 0]));
    let controller = e.mem.alloc(0x10);
    answer(e, process, 0x28c, r.pick(&[controller, 0]));
    // The buffer: its save kind (unaligned at +0x17), the flag at +0x28, the flag word at +0x2c and
    // its version.
    let kind = r.next() & FLAG_BITS;
    e.mem.set_u32(buffer + 0x17, kind);
    e.mem.set_u32(buffer + 0x28, r.pick(&[0, 8]));
    let flags = r.next() & FLAG_BITS;
    e.mem.set_u32(buffer + 0x2c, flags);
    answer(e, buffer, 0, r.pick(&[7, 8, 9, 0xd, 0x10]));
    // The player: another actor or this one.
    let other_player = e.mem.alloc(0xe00);
    e.mem
        .set_u32(other_player + 0x5fc, r.pick(&[0, 0x0700_0000]));
    let player = r.pick(&[other_player, other_player, actor]);
    e.mem.set_u32(PLAYER, player);
    // The factions: the base form's list and the extra data's changes.
    let entry_a = faction_entry(e, &mut r);
    let entry_b = faction_entry(e, &mut r);
    let tail = node(e, entry_b, 0);
    let item = r.pick(&[entry_a, entry_a, 0]);
    let next = r.pick(&[tail, 0]);
    let factions = node(e, item, next);
    let changes_tail = node(e, entry_a, 0);
    let item = r.pick(&[entry_b, entry_b, 0]);
    let next = r.pick(&[changes_tail, 0]);
    let changes_head = node(e, item, next);
    let faction_changes = e.mem.alloc(0x10);
    e.mem.set_u32(
        faction_changes + 0xc,
        r.pick(&[changes_head, changes_head, 0]),
    );
    // The stand-ins' answers.
    set_answer(e, T_CLOCK, r.pick(&CLOCKS));
    set_answer(e, T_PLACE, 0x0123_4567);
    set_answer(e, T_NEXT_ID, r.pick(&IDS));
    set_answer(e, T_COUNT, r.pick(&[0, 1, 2]));
    set_answer(e, T_LOAD_ID, r.pick(&IDS));
    set_answer(e, T_CHANGES, r.pick(&[changes, changes, 0]));
    set_answer(e, T_NAME, 0x0700_0100);
    set_answer(e, T_LILY, r.pick(&[0, 1, 1]));
    set_answer(e, T_GROUP_LOADED, r.pick(&[0, 1]));
    set_answer(e, T_CONTROLLER_VALUE, r.next());
    set_answer(e, T_VALUE, 0x0700_0200);
    set_answer(e, T_RAGDOLL_DATA, r.pick(&[0, 1]));
    set_answer(e, T_TALKING, r.pick(&[0, 0, 1]));
    e.mem.set_u8(ragdoll + 0x28e, r.pick(&[0, 1]) as u8);
    set_answer(e, T_HEALTH, r.pick(&[0, 5, 0xffff_fffd]));
    set_answer(e, T_SHOULD_RAGDOLL, r.pick(&[0, 1]));
    set_answer(e, T_INTERRUPT, r.pick(&[0, 1]));
    set_answer(e, T_EXTRA_PACKAGE, r.pick(&[other, 0]));
    let services = r.pick(&[0, 1]);
    e.mem.set_u32(combat + 0x1c, services);
    e.mem.set_u32(other + 0x1c, services);
    set_answer(e, T_FACTIONS, r.pick(&[factions, factions, 0]));
    set_answer(e, T_FACTION_CHANGES, r.pick(&[faction_changes, 0]));
    World {
        actor,
        process,
        buffer,
        player,
    }
}

/// The other families' typed callees, by address in these tests (the translations or stand-ins):
/// the clock, the form id save, the buffer's flag tests, the base form, the extra list's ragdoll
/// data, package and faction changes, the state word, the 3D, the empty bodies, the lookup, the
/// health, the interrupt package and faction flag tests, the package type, the update data, the
/// scene walk's update, the stored word of the controller word's body, the dismemberment's removal,
/// `operator delete` and the player's animations.
const BY_ADDRESS: &[u32] = &[
    0x0042_e8e0,
    0x0040_1030,
    0x0095_0a60,
    0x0096_d490,
    0x0086_5df0,
    0x0042_8110,
    0x0042_80f0,
    0x0042_ce30,
    0x0042_ce90,
    0x0041_81e0,
    0x0041_d6d0,
    0x0041_cb10,
    0x0042_e800,
    0x004f_8960,
    0x0043_fcd0,
    0x0045_34f0,
    0x0048_3710,
    0x0048_39c0,
    0x005f_0b00,
    0x0067_8610,
    0x0047_d7e0,
    0x0041_ca90,
    0x0043_d410,
    0x00a5_9c60,
    0x008c_71b0,
];

type Words = fn(&mut Engine, &World) -> Vec<u32>;

/// The common part of every Diff here (its `seeds` those whose worlds take the function's
/// different paths): the world of each of `seeds` and the call's words from
/// `words`, which may change the world first.
trait OnWorld {
    fn on_world(self, seeds: &'static [u32], words: Words) -> Diff;
    /// The last load step's Diff, without the AI family: its members' typed calls go by address,
    /// to the stand-ins of `LAST_STEP_MEMBERS` and the translations of `MobileObject`'s and
    /// `Actor`'s steps between them.
    fn on_world_by_address(self, seeds: &'static [u32]) -> Diff;
}

impl OnWorld for Diff {
    fn on_world(self, seeds: &'static [u32], words: Words) -> Diff {
        self.family(&AI)
            .family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            .inputs(&[Input::Of(seeds)])
            .max_cases(seeds.len())
            .setup(move |e, case| {
                let w = world(e, case.word(0));
                words(e, &w)
            })
    }

    fn on_world_by_address(self, seeds: &'static [u32]) -> Diff {
        let mut by_address = BY_ADDRESS.to_vec();
        by_address.extend(LAST_STEP_MEMBERS);
        by_address.extend([0x0093_1ed0, 0x008a_dcb0]);
        self.family(&leaf::LEAVES)
            .goes_by_address(&by_address)
            .inputs(&[Input::Of(seeds)])
            .max_cases(seeds.len())
            .setup(|e, case| {
                let w = world(e, case.word(0));
                for at in LAST_STEP_MEMBERS {
                    e.register(at, |_, _| ret(0));
                }
                vec![w.actor, w.buffer]
            })
    }
}

#[test]
fn actor_p4_save_buffer_save_and_load() {
    Diff::new(entry!(0x008a_af40, actor_save_buffer::save_game(Ptr, u32)))
        .on_world(&[13, 22], |_, w| vec![w.actor, w.buffer])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008a_b3a0,
        actor_save_buffer::load_game_buffer(Ptr, u32)
    ))
    .on_world(&[2, 3, 4, 6, 8, 13, 17, 27], |_, w| vec![w.actor, w.buffer])
    .run()
    .assert_same();
}

#[test]
fn actor_p4_save_buffer_finish_load_steps() {
    // With the animation's group 3 loaded, so the animation is not made again (`00887d00`).
    Diff::new(entry!(
        0x008a_bc40,
        actor_save_buffer::finish_init_load(Ptr, u32)
    ))
    .on_world(&[2, 3, 4, 5, 6, 8, 12, 15, 17, 22, 23, 32], |e, w| {
        set_answer(e, T_GROUP_LOADED, 1);
        vec![w.actor, w.buffer]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_bfa0,
        actor_save_buffer::add_to_player_list(Ptr, u32)
    ))
    .on_world(&[1, 12], |_, w| vec![w.player, w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_bfe0,
        actor_save_buffer::finish_load_game(Ptr, u32)
    ))
    .on_world_by_address(&[1, 2, 3, 4, 6, 11, 16, 20, 22, 27])
    .run()
    .assert_same();
}

#[test]
fn actor_p4_save_buffer_revert() {
    // Without loaded 3D, so the life state's refresh (`008acc80`) ends at its 3D test.
    Diff::new(entry!(0x008a_c1e0, actor_save_buffer::revert(Ptr, u32)))
        .on_world(&[2, 3, 5, 7, 10, 20], |e, w| {
            e.mem.set_u32(w.actor + 0x64, 0);
            vec![w.actor, w.buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn actor_p4_save_buffer_package_and_factions() {
    // With a process: the exe asks its slot 0x22c unchecked.
    Diff::new(entry!(
        0x008a_c680,
        actor_save_buffer::package_offers_services(Ptr) -> bool
    ))
    .on_world(&[4, 5, 11, 15], |e, w| {
        e.mem.set_u32(w.actor + 0x68, w.process);
        vec![w.actor]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_c6f0,
        actor_save_buffer::is_in_combatant_faction(Ptr) -> bool
    ))
    .on_world(&[2, 7, 19, 26], |_, w| vec![w.actor])
    .run()
    .assert_same();
}
