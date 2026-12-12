//! The differential test of an actor's dismembered limbs (`engine_typed::ai::actor_limbs`) against
//! their translations: the loose piece a body part becomes, the body part data's getters, the
//! limb's hide and show, its velocity, the dismembered limbs' clear and rebuild, a limb's removal
//! from the world, the skin test against the limb bone table and the table's fill.
//!
//! The world of a seed, at fixed addresses: an actor (its process, sibling and sound word; slots
//! for the creature test, the inventory and the 3D), its process (the limb slot and the
//! controller), the base form (the body part data slot and the sound selector), the 3D's root and
//! node list, a limb, two child nodes, the new node, the clone, a world node, an owner, the havok
//! world, a sound, the body part data, the dismemberment record with its entries, the transforms
//! and angles, a skin with its bones, an inventory list and the exe's globals. Every object has its
//! own vtable of stand-in slots that answer the object's word for the slot. Every callee that is
//! not of the AI family or a leaf is a stand-in answering the seed's pick from its list; the
//! scene graph's, the names' and the record's stand-ins answer from the world's memory. The body
//! part's one-load getters the part's model asks (its path owner, explosion and tracked damage)
//! run as themselves.

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input, OTHER_THREADS};
use engine_typed::ai::{actor_limbs, AI};

const REGION: u32 = 0x0300_0000;
const OBJECT_SIZE: u32 = 0x2000;
const OBJECTS: u32 = 22;
/// An object's vtable (+0x1000) and the answers of its slots (the vtable +0x800).
const VTABLE: u32 = 0x1000;
const SLOT_ANSWERS: u32 = 0x800;
const VT_FN: u32 = 0x00ff_4000;
/// A node's children: their number (+0x100) and their array (+0x104).
const CHILD_COUNT: u32 = 0x100;
const CHILDREN: u32 = 0x104;
/// The stand-ins' picks, a word each in the order of [`DOUBLES`].
const PICKS: u32 = REGION + OBJECTS * OBJECT_SIZE;

const fn object(k: u32) -> u32 {
    REGION + k * OBJECT_SIZE
}

const ACTOR: u32 = object(0);
const PROCESS: u32 = object(1);
const FORM: u32 = object(2);
const SELECTOR: u32 = object(3);
const ROOT: u32 = object(4);
const NODES: u32 = object(5);
const LIMB: u32 = object(6);
const CHILD_A: u32 = object(7);
const CHILD_B: u32 = object(8);
const GROUP: u32 = object(9);
const CLONE: u32 = object(10);
const WORLD: u32 = object(11);
const OWNER: u32 = object(12);
const HAVOK: u32 = object(13);
const SOUND: u32 = object(14);
const OTHER: u32 = object(15);
/// The objects with a vtable come first.
const WITH_VTABLE: u32 = 16;
const PART: u32 = object(16);
const RECORD: u32 = object(17);
const FLOATS: u32 = object(18);
const TRANSFORM: u32 = FLOATS;
const DEGREES: u32 = FLOATS + 0x100;
const BOUND: u32 = FLOATS + 0x200;
const FACTOR: u32 = FLOATS + 0x300;
const SKIN: u32 = object(19);
const ITEMS: u32 = object(20);
const MISC: u32 = object(21);
const STR_A: u32 = MISC;
const STR_B: u32 = MISC + 0x40;
const ACTION: u32 = MISC + 0x100;
const FOUND: u32 = MISC + 0x200;
const HANDLE_SOURCE: u32 = MISC + 0x300;
const BLOCK_BYTE: u32 = MISC + 0x400;
const CONTROLLER: u32 = MISC + 0x500;
const BODY_PARTS: u32 = MISC + 0x600;
const CELL: u32 = MISC + 0x800;
const NEW_BLOCK: u32 = MISC + 0x900;

/// The exe's globals: the limb name table, `pi / 180`, the block setting's page and the bone
/// table, the VATS instance, the empty bound, the model loader and the player.
const LIMB_NAME_TABLE: u32 = 0x0119_6d6c;
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const LIMB_BONES: u32 = 0x011d_f270;
const LIMB_BONE_COUNT: u32 = 0x011d_f268;
const VATS_INSTANCE: u32 = 0x011f_2250;
/// The node key the weapon condition effects look up (`00891350` reads it).
const NODE_KEY: u32 = 0x011c_61ec;
const GLOBAL_PAGES: [u32; 8] = [
    0x0119_6000,
    0x0102_3000,
    0x011d_f000,
    0x011f_2000,
    0x011f_4000,
    0x011c_3000,
    0x011c_6000,
    0x011d_e000,
];

const SEEDS: [u32; 12] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];

/// The stand-ins by address and the words they answer (a pick per seed).
const DOUBLES: &[(u32, &[u32])] = &[
    (0x0041_81e0, &[FORM]),
    (0x00ec_43fb, &[0, MISC + 0x700]),
    (0x005f_bf20, &[0, 1]),
    (0x0040_8d60, &[BLOCK_BYTE]),
    (0x0043_fcd0, &[ROOT, ROOT, 0]),
    (0x008d_6f30, &[CELL, CELL, 2, 0]),
    (0x0045_43c0, &[HAVOK, HAVOK, 0]),
    (0x0043_8170, &[0]),
    (0x0043_81b0, &[0]),
    (0x005e_50f0, &[PART, PART, 0]),
    (0x00aa_13e0, &[NEW_BLOCK, NEW_BLOCK, 0]),
    (0x00a5_ecb0, &[GROUP]),
    (0x00a5_b950, &[0]),
    (0x0043_d410, &[0]),
    (0x0047_6a80, &[0]),
    (0x009f_8300, &[DEGREES]),
    (0x00a5_9540, &[0]),
    (0x0046_1130, &[TRANSFORM]),
    (0x0062_c250, &[TRANSFORM, TRANSFORM + 0x80]),
    (0x004a_d050, &[0]),
    (0x004a_d240, &[0]),
    (0x004a_d270, &[0]),
    (0x00a5_d2c0, &[CLONE, CLONE, 0]),
    (0x004a_de00, &[0, OTHER, OTHER, CLONE]),
    (0x0040_7840, &[0, ITEMS]),
    (0x0050_0940, &[ITEMS + 0x218]),
    (0x004a_af30, &[0, FOUND]),
    (0x004b_46a0, &[0]),
    (0x004a_0bd0, &[TRANSFORM]),
    (0x004b_4500, &[TRANSFORM]),
    (0x004a_3760, &[TRANSFORM + 0x24]),
    (0x0044_0460, &[0]),
    (0x0043_fa80, &[0]),
    (0x0044_0490, &[0]),
    (0x004f_b070, &[0, 0x55]),
    (0x009a_c9c0, &[0]),
    (0x004f_a6f0, &[0]),
    (0x0044_7080, &[0, MISC + 0xf00]),
    (0x0068_38b0, &[0, 1, 1]),
    (0x0045_3470, &[0, 1, 1]),
    (0x00c6_9ee0, &[0]),
    (0x00c6_a200, &[0]),
    (0x004b_5260, &[0, MISC + 0xa00]),
    (0x006f_a820, &[0, MISC + 0xa40]),
    (0x00c8_ec60, &[0]),
    (0x00c6_bd00, &[0]),
    (0x00a5_9c60, &[0]),
    (0x00c6_a350, &[0]),
    (0x0045_bb80, &[TRANSFORM + 0x24]),
    (0x0043_9ef0, &[0]),
    (0x004a_0c10, &[0]),
    (0x0040_3e20, &[FACTOR]),
    (0x0045_bb20, &[0]),
    (0x0062_b8d0, &[0]),
    (0x005e_3fc0, &[0, 9]),
    (0x004f_d400, &[0, 9]),
    (0x0058_e9d0, &[0, SOUND, SOUND]),
    (0x0048_cee0, &[0, 1, 1]),
    (0x004b_45b0, &[TRANSFORM + 0x40]),
    (0x0068_9210, &[0xc4c4]),
    (0x0067_33e0, &[0, 1]),
    (0x0068_a8d0, &[0]),
    (0x0040_1000, &[0, MISC + 0xb00, MISC + 0xb00]),
    (0x004a_2c70, &[0x0b1e]),
    (0x004a_1a50, &[0]),
    (0x0045_0f90, &[0]),
    (0x009c_71c0, &[0, ACTION, ACTION]),
    (0x0044_edb0, &[0, MISC + 0xc00]),
    (0x0063_9b40, &[2, 0]),
    (0x0058_cbc0, &[0]),
    (0x0058_ccf0, &[0]),
    (0x00a5_a040, &[0]),
    (0x0070_c440, &[HANDLE_SOURCE]),
    (0x004a_3a20, &[0x4d]),
    (0x00ca_2ad0, &[0]),
    (0x0049_10d0, &[1, 1, 0]),
    (0x005e_4730, &[0]),
    (0x005e_4890, &[0]),
    (0x005e_4970, &[0]),
    (0x005e_55e0, &[0]),
    (0x005e_5750, &[0]),
    (0x004a_de40, &[0]),
    (0x005d_43c0, &[MISC + 0xd00]),
    (0x0042_e8c0, &[RECORD, RECORD, 0]),
    (0x0042_e8e0, &[0]),
    (0x00c6_a270, &[0]),
    (0x0049_9240, &[0]),
    (0x005e_5190, &[3, 0xfe]),
    (0x0057_3050, &[0]),
    (0x0097_4290, &[0]),
    (0x0042_f570, &[0]),
    (0x0042_ff80, &[0]),
    (0x0060_5fc0, &[0]),
    (0x0060_5e70, &[0]),
    (0x0043_87b0, &[0, 1]),
    (0x0043_fad0, &[0, SKIN, SKIN]),
    (0x0055_85e0, &[SKIN + 0x100]),
    (0x0082_5c00, &[SKIN + 0x200]),
    (0x0055_d520, &[0x4e4e]),
    (0x005b_5e40, &[0]),
    (0x0040_3d30, &[0]),
];

/// The scales `00567400` and `006447b0` answer in `ST0` (their products are exact).
const ACTOR_SCALES: [f32; 3] = [1.5, 0.75, 2.0];
const PART_SCALES: [f32; 3] = [2.0, 0.5, 3.0];
/// Floats of the transforms and the bound, and the angles in degrees.
const FLOAT_WORDS: [u32; 6] = [
    0x3f80_0000,
    0,
    0x8000_0000,
    0xc120_0000,
    0x4248_0000,
    0x3e80_0000,
];
const ANGLES: [f32; 5] = [90.0, -45.0, 30.0, 0.0, 12.5];

/// The other families' typed callees, by address in these tests (stand-ins, the C runtime's
/// `memset`, the scene's transform inverse, which runs as its translation, and the dispatch
/// family's store a missing controller asks).
const BY_ADDRESS: &[u32] = &[
    0x00ec_43fb,
    0x0040_1000,
    0x0040_3d30,
    0x00ec_a6d3,
    0x0040_8d60,
    0x0045_43c0,
    0x0043_d410,
    0x0040_3e20,
    0x0041_81e0,
    0x0041_3f40,
    0x0042_e8c0,
    0x0042_e8e0,
    0x0042_f570,
    0x0042_ff80,
    0x0043_fcd0,
    0x0043_b480,
    0x0043_b4a0,
    0x0068_38b0,
    0x0045_3470,
    0x0047_6a80,
    0x0062_c250,
    0x004a_0c10,
    0x0045_bb20,
    0x008d_6f30,
    0x0045_0f90,
    0x00a5_ecb0,
    0x008b_42e0,
    0x00a5_9c60,
    0x00a5_a040,
    0x0055_85e0,
    0x0082_5c00,
    0x0045_bb80,
    0x0043_9ef0,
    0x006f_a820,
    0x0044_0460,
    0x0044_0490,
    0x0044_edb0,
    0x0067_33e0,
    0x0050_0940,
    0x008c_71b0,
];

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

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// A slot's stand-in: the object's word for the slot (as a word and as a float in `ST0`).
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(a[0]);
    let word = e.mem.u32(vt + SLOT_ANSWERS + SLOT);
    Ret {
        eax: word,
        st0: f64::from(f32::from_bits(word)),
        ..Ret::default()
    }
}

fn answer(e: &mut Engine, object: u32, slot: u32, word: u32) {
    e.mem.set_u32(object + VTABLE + SLOT_ANSWERS + slot, word);
}

/// The node's children.
fn children(e: &mut Engine, node: u32, kids: &[u32]) {
    let array = node + 0x180;
    for (i, kid) in (0u32..).zip(kids) {
        e.mem.set_u32(array + 4 * i, *kid);
    }
    e.mem.set_u32(node + CHILD_COUNT, kids.len() as u32);
    e.mem.set_u32(node + CHILDREN, array);
}

/// The stand-ins: the slots, the doubles by address with their picks, and those that answer from
/// the world's memory.
fn stand_ins(e: &mut Engine, r: &mut Rng) {
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0xc 0x10 0x14 0x18 0x58 0x9c 0xb8 0xd0 0xdc 0xe8 0xf0 0x180 0x1b8 0x1d0 0x1e8 0x218
        0x28c 0x468 0x6c8 0x6cc 0x6d0 0x73c);
    for (k, (addr, answers)) in (0u32..).zip(DOUBLES) {
        let pick = r.pick(answers);
        e.mem.set_u32(PICKS + 4 * k, pick);
        e.register_double(*addr, move |e, _| ret(e.mem.u32(PICKS + 4 * k)));
    }
    let actor_scale = ACTOR_SCALES[(r.next() % 3) as usize];
    let part_scale = PART_SCALES[(r.next() % 3) as usize];
    e.register_double(0x0056_7400, move |_, _| Ret {
        st0: f64::from(actor_scale),
        ..Ret::default()
    });
    e.register_double(0x0064_47b0, move |_, _| Ret {
        st0: f64::from(part_scale),
        ..Ret::default()
    });
    e.register_double(0x0045_a5e0, |_, _| Ret::default());
    e.register(0x0043_b480, |e, a| {
        ret(e.mem.u32(a[0].wrapping_add(CHILD_COUNT)))
    });
    e.register(0x0043_b4a0, |e, a| {
        let array = e.mem.u32(a[0].wrapping_add(CHILDREN));
        ret(e.mem.u32(array.wrapping_add(4 * a[1])))
    });
    e.register(0x0041_3f40, |_, a| ret(a[0].wrapping_add(8)));
    e.register(0x009a_3830, |e, a| ret(u32::from(e.mem.u8(a[0]))));
    e.register(0x0043_b1b0, |e, a| ret(e.mem.u32(a[0].wrapping_add(4))));
    e.register(0x0045_64f0, |e, a| ret(u32::from(e.mem.u8(a[0]))));
    e.register(0x00ec_a6d3, |e, a| ret(u32::from(e.mem.u8(a[0]))));
    e.register(0x0044_1420, |_, a| ret(RECORD + 0x100 + 8 * a[1]));
}

/// The pick of the double at `addr` replaced by `word`.
fn force(e: &mut Engine, addr: u32, word: u32) {
    let k = DOUBLES.iter().position(|d| d.0 == addr).unwrap() as u32;
    e.mem.set_u32(PICKS + 4 * k, word);
}

/// A world of `seed`; with `whole`, the actor has a process, 3D, a havok world and the new nodes
/// their memory, as the piece and the limb's removal take for granted.
fn world(e: &mut Engine, seed: u32, whole: bool) {
    let mut r = Rng(0x9e37_79b9_7f4a_7c15 ^ u64::from(seed).wrapping_mul(0x2545_f491));
    e.map(0, 0x1000);
    e.map(REGION, OBJECTS * OBJECT_SIZE + 0x1000);
    for page in GLOBAL_PAGES {
        e.map(page, 0x1000);
    }
    for k in 0..WITH_VTABLE {
        let o = object(k);
        for at in (0..SLOT_ANSWERS).step_by(4) {
            e.mem.set_u32(o + VTABLE + at, VT_FN + at);
        }
        e.mem.set_u32(o, o + VTABLE);
    }
    stand_ins(e, &mut r);
    e.mem.set_u32(NODE_KEY, 0x77);
    // The actor and its process.
    e.mem
        .set_u32(ACTOR + 0x68, r.pick(&[PROCESS, PROCESS, PROCESS, 0]));
    e.mem.set_u32(ACTOR + 0xb0, r.pick(&[0, 0x51b]));
    e.mem.set_u32(ACTOR + 0x10c, r.pick(&[0, 0, 1]));
    answer(e, ACTOR, 0x218, r.pick(&[0, 0, 1]));
    answer(e, ACTOR, 0x1e8, r.pick(&[0, 0x1e8e]));
    answer(e, ACTOR, 0x1d0, r.pick(&[ROOT, ROOT, 0]));
    answer(e, PROCESS, 0x6d0, r.pick(&[LIMB, LIMB, 0]));
    answer(e, PROCESS, 0x28c, CONTROLLER);
    answer(e, PROCESS, 0x1b8, MISC + 0xf40);
    // The base form: its body part data and the sound selector behind +0x30.
    e.mem.set_u32(FORM + 0x30, SELECTOR + VTABLE);
    answer(e, FORM, 0x180, r.pick(&[BODY_PARTS, BODY_PARTS, 0]));
    answer(e, SELECTOR, 0x58, 0x5e1);
    // The 3D: the root (its bound, parent node, node list), the nodes, the limb and its children.
    e.mem.set_u32(ROOT + 0x20, BOUND);
    let first = r.pick(&[3, 1]);
    children(e, ROOT, &[CHILD_A, 0, CHILD_B][..first as usize]);
    answer(e, ROOT, 0x9c, r.pick(&[0, CHILD_A]));
    answer(e, ROOT, 0xc, r.pick(&[NODES, NODES, 0]));
    let listed = r.pick(&[2, 0]) as usize;
    children(e, NODES, &[CHILD_B, CHILD_A][..listed]);
    e.mem.set_u32(LIMB + 0x18, r.pick(&[0, WORLD]));
    children(e, LIMB, &[CHILD_B, 0]);
    answer(e, LIMB, 0xc, r.pick(&[1, 1, 0]));
    for (node, name, kids) in [(CHILD_A, STR_A, 1), (CHILD_B, STR_B, 0)] {
        e.mem.set_u8(node + 8, r.pick(&[0, 1]) as u8);
        e.mem.set_u32(node + 0xc, r.pick(&[name, name, 0]));
        children(e, node, &[CHILD_B][..kids]);
        answer(e, node, 0x18, r.pick(&[0, 1]));
        answer(e, node, 0x10, r.pick(&[0, 0, 1]));
        e.mem.set_u8(name, r.pick(&[0, 1]) as u8);
        e.mem.set_u8(name + 0xf, r.pick(&[1, 3, 0x11]) as u8);
    }
    answer(e, CHILD_A, 0xc, r.pick(&[0, CHILD_A]));
    answer(e, CHILD_B, 0xc, r.pick(&[0, GROUP]));
    // The new node, the clone, the owner and the other object: their world node.
    for o in [GROUP, CLONE, OWNER] {
        e.mem.set_u32(o + 0x18, WORLD);
    }
    e.mem.set_u32(OTHER + 0x18, r.pick(&[0, WORLD]));
    e.mem.set_u8(WORLD + 8, r.pick(&[0, 1]) as u8);
    answer(e, CLONE, 0xc, 0xc1);
    answer(e, OWNER, 0xc, 0x5e1e);
    e.mem.set_u32(SOUND + 0x18, SOUND + VTABLE);
    answer(e, SOUND, 0x14, 0x50);
    // The body part data: its path, its model's path owner (+0x2c), the severable flag, debris
    // count, extra byte and offset.
    e.mem.set_u32(PART + 0x24, 0x2a7);
    e.mem.set_u32(PART + 0x2c, SELECTOR + VTABLE);
    e.mem.set_u8(PART + 0x60, 0x08);
    e.mem.set_u8(PART + 0x78, r.pick(&[0, 2]) as u8);
    e.mem.set_u8(PART + 0xa8, r.pick(&[0, 7]) as u8);
    for at in [0x88, 0x8c, 0x90] {
        let word = r.pick(&FLOAT_WORDS);
        e.mem.set_u32(PART + at, word);
    }
    // The record: its entries' flag, count and entries (part, hide only, skip, removal).
    e.mem.set_u16(RECORD + 0xc, r.pick(&[1, 1, 0]) as u16);
    e.mem.set_u32(RECORD + 0x28, r.pick(&[1, 2, 0]));
    for entry in [RECORD + 0x100, RECORD + 0x108] {
        e.mem.set_u8(entry, r.pick(&[1, 0, 3]) as u8);
        for at in 1..4 {
            e.mem.set_u8(entry + at, r.pick(&[0, 1]) as u8);
        }
    }
    // The transforms, the angles, the bound and the speed.
    for at in (0..0x100).step_by(4) {
        let word = r.pick(&FLOAT_WORDS);
        e.mem.set_u32(FLOATS + at, word);
    }
    for at in [0, 4, 8] {
        let angle = ANGLES[(r.next() % 5) as usize];
        e.mem.set_f32(DEGREES + at, angle);
    }
    for at in (0..0x10).step_by(4) {
        let word = r.pick(&FLOAT_WORDS);
        e.mem.set_u32(BOUND + at, word);
    }
    e.mem.set_f32(FACTOR, 250.0);
    e.mem
        .set_u64(DEGREES_TO_RADIANS, (std::f64::consts::PI / 180.0).to_bits());
    // The skin's bones and the bone table.
    e.mem.set_u32(SKIN + 0x144, r.pick(&[0, 1, 2]));
    e.mem.set_u32(SKIN + 0x200, CHILD_B);
    e.mem.set_u32(SKIN + 0x204, CHILD_A);
    e.mem.set_u32(LIMB_BONE_COUNT, r.pick(&[0, 2, 0x100]));
    e.mem.set_u32(LIMB_BONES, LIMB);
    e.mem.set_u32(LIMB_BONES + 4, r.pick(&[CHILD_A, GROUP]));
    // The inventory's list (head +0xe4, two items), the found item's byte, the VATS action.
    e.mem.set_u32(ITEMS + 0xe4, ITEMS + 0x200);
    e.mem.set_u32(ITEMS + 0x218, r.pick(&[0x17, 0]));
    e.mem.set_u32(ITEMS + 0x21c, ITEMS + 0x220);
    e.mem.set_u32(ITEMS + 0x220, 0x18);
    e.mem.set_u8(FOUND + 0xc, r.pick(&[0, 1]) as u8);
    e.mem.set_u32(ACTION + 0x10, r.pick(&[3, 9]));
    e.mem.set_u32(VATS_INSTANCE + 8, r.pick(&[4, 4, 0]));
    e.mem.set_u32(HANDLE_SOURCE, 0x4a4a);
    e.mem.set_u8(BLOCK_BYTE, r.pick(&[0, 0, 1]) as u8);
    for part in 0..4 {
        e.mem
            .set_u32(LIMB_NAME_TABLE + 4 * part, 0x7000_0000 + part);
    }
    if whole {
        e.mem.set_u32(ACTOR + 0x68, PROCESS);
        force(e, 0x0043_fcd0, ROOT);
        force(e, 0x0045_43c0, HAVOK);
        force(e, 0x00aa_13e0, NEW_BLOCK);
    }
}

type Words = fn(&Case) -> Vec<u32>;

/// The common part of every test here: the world of the case's first word, then `words`. Only the
/// loose piece computes floats (its angles and its effects' scale), so the functions that never
/// reach it run under one control word.
trait OnWorld {
    fn on_world(self, extra: &[Input], whole: bool, words: Words) -> Diff;
}

impl OnWorld for Diff {
    fn on_world(self, extra: &[Input], whole: bool, words: Words) -> Diff {
        let mut inputs = vec![Input::Of(&SEEDS)];
        inputs.extend_from_slice(extra);
        self.family(&AI)
            .family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            .translation_calls_plainly(&[0x008b_42e0])
            .max_calls(20_000)
            .inputs(&inputs)
            .max_cases(48)
            .setup(move |e, case| {
                world(e, case.word(0), whole);
                words(case)
            })
    }
}

#[test]
fn actor_p5_limbs_part_data() {
    Diff::new(entry!(0x008b_6200, actor_limbs::part_path(Ptr<_>) -> u32))
        .on_world(&[], false, |_| vec![PART])
        .control_words(&[OTHER_THREADS])
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_6220, actor_limbs::part_byte_78(Ptr<_>) -> u8))
        .on_world(&[], false, |_| vec![PART])
        .control_words(&[OTHER_THREADS])
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_6240, actor_limbs::part_byte_a8(Ptr<_>) -> u8))
        .on_world(&[], false, |_| vec![PART])
        .control_words(&[OTHER_THREADS])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008b_6260,
        actor_limbs::part_offset(Ptr<_>, Ptr<_>) -> Ptr
    ))
    .on_world(&[], false, |_| vec![PART, MISC + 0xe00])
    .control_words(&[OTHER_THREADS])
    .run()
    .assert_same();
}

#[test]
fn actor_p5_limbs_bones() {
    Diff::new(entry!(
        0x008b_6ff0,
        actor_limbs::fill_bone_array(Ptr<_>, u32, u8)
    ))
    .on_world(
        &[Input::Of(&[LIMB, CHILD_A, 0]), Input::Of(&[0, 1])],
        false,
        |case| vec![ACTOR, case.word(1), case.word(2)],
    )
    .control_words(&[OTHER_THREADS])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_6e80,
        actor_limbs::is_skinned_to_limb(Ptr<_>, u32, u32) -> bool
    ))
    .on_world(&[Input::Of(&[CHILD_A, CHILD_B, 0])], false, |case| {
        vec![ACTOR, case.word(1), LIMB]
    })
    .control_words(&[OTHER_THREADS])
    .run()
    .assert_same();
}

#[test]
fn actor_p5_limbs_hide_show_and_remove() {
    Diff::new(entry!(
        0x008b_6290,
        actor_limbs::hide_dismembered_limb(Ptr<_>, u32, u32, u32, u8)
    ))
    .on_world(
        &[
            Input::Of(&[0, 2]),
            Input::Of(&[LIMB, 0]),
            Input::Of(&[0, 1]),
        ],
        false,
        |case| vec![ACTOR, case.word(1), case.word(2), OWNER, case.word(3)],
    )
    .control_words(&[OTHER_THREADS])
    .max_cases(32)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_64e0,
        actor_limbs::unhide_dismembered_limb(Ptr<_>, u32, u32)
    ))
    .on_world(
        &[Input::Of(&[0, 2]), Input::Of(&[LIMB, 0])],
        false,
        |case| vec![ACTOR, case.word(1), case.word(2)],
    )
    .control_words(&[OTHER_THREADS])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_6df0,
        actor_limbs::remove_limb(Ptr<_>, u32) -> bool
    ))
    .on_world(&[Input::Of(&[1, 3])], true, |case| {
        vec![ACTOR, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn actor_p5_limbs_velocity_and_clear() {
    Diff::new(entry!(
        0x008b_65f0,
        actor_limbs::update_dismembered_limb_vel(Ptr<_>)
    ))
    .on_world(&[], false, |_| vec![ACTOR])
    .control_words(&[OTHER_THREADS])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_6820,
        actor_limbs::clear_dismembered_limbs(Ptr<_>)
    ))
    .on_world(&[], false, |_| vec![ACTOR])
    .control_words(&[OTHER_THREADS])
    .run()
    .assert_same();
}

#[test]
fn actor_p5_limbs_create() {
    Diff::new(entry!(
        0x008b_6ae0,
        actor_limbs::create_dismembered_limbs(Ptr<_>)
    ))
    .on_world(&[], true, |_| vec![ACTOR])
    .run()
    .assert_same();
}

#[test]
fn actor_p5_limbs_piece() {
    Diff::new(entry!(
        0x008b_52a0,
        actor_limbs::limb_piece(Ptr<_>, i32, u32, u8, u8, u8, u8)
    ))
    .on_world(
        &[
            Input::Of(&[3, 9]),
            Input::Of(&[1, 0]),
            Input::Of(&[0, 1]),
            Input::Of(&[1, 0]),
            Input::Of(&[1, 0]),
            Input::Of(&[0, 1]),
        ],
        true,
        |case| {
            let mut words = vec![ACTOR];
            words.extend((1..7).map(|i| case.word(i)));
            words
        },
    )
    .max_cases(24)
    .run()
    .assert_same();
}
