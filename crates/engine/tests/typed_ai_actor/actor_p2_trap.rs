//! Batch ai-004, the traps and the weapon's hit decal (`engine_typed::ai::actor_p2_trap`): the hit
//! effects of a weapon strike (`0088fb00`) with the animation's byte (`008905f0`), and
//! `Actor::DoTrap` (`00890610`), against their translations.
//!
//! One world: an actor, its process and the objects each scenario needs, every object with its
//! own vtable of stand-in slots answering a word each. Every callee outside the AI family is a
//! stand-in answering the scenario's word (the vector maths compute in `f32`, the script's
//! variables live in its locals), and so are the AI family's members `008ba470`, `008a5340`,
//! `0089f4e0`, `0087f9f0`, `0087f260` and `008a7d50`; the family's other functions (and the
//! sibling pieces' `0088e8d0`, `00891060`, `008910c0`, `00891130` and `00891150`) run as
//! translated. With those members stood in, the hit effects' and `DoTrap`'s tests leave the AI
//! family unnamed and keep its typed calls by address.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::OTHER_THREADS;
use engine_typed::ai::{actor_p2_trap, AI};

/// The stand-in slots' code and each vtable's answers (`VT_SLOTS` past its slots) and counters.
const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The stand-ins' answers, one word a tag.
const ANSWERS: u32 = 0x0300_0000;

const PLAYER: u32 = 0x011d_ea3c;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        st0: f64::from(f32::from_bits(eax)),
        ..Ret::default()
    }
}

fn ret_f(value: f32) -> Ret {
    ret(value.to_bits())
}

fn set(e: &mut Engine, tag: u32, word: u32) {
    e.mem.set_u32(ANSWERS + 4 * tag, word);
}

fn answer<const TAG: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret(e.mem.u32(ANSWERS + 4 * TAG))
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn first(_: &mut Engine, a: &[u32]) -> Ret {
    ret(a[0])
}

fn second(_: &mut Engine, a: &[u32]) -> Ret {
    ret(a[1])
}

/// A slot's stand-in: the object's vtable's answer for it.
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(a[0]);
    ret(e.mem.u32(vt + VT_SLOTS + SLOT))
}

/// Slot 0x22c (dead): its answer 0 never, 1 from the second ask on, 2 always.
fn dead_slot(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(a[0]);
    let asked = e.mem.u32(vt + 2 * VT_SLOTS);
    e.mem.set_u32(vt + 2 * VT_SLOTS, asked + 1);
    ret(match e.mem.u32(vt + VT_SLOTS + 0x22c) {
        0 => 0,
        1 => u32::from(asked >= 1),
        _ => 1,
    })
}

fn vtable(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(3 * VT_SLOTS);
    for at in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + at, VT_FN + at);
    }
    vt
}

fn object(e: &mut Engine, size: u32) -> u32 {
    let o = e.mem.alloc(size);
    let vt = vtable(e);
    e.mem.set_u32(o, vt);
    o
}

fn answer_slot(e: &mut Engine, object: u32, slot: u32, word: u32) {
    let vt = e.mem.u32(object);
    e.mem.set_u32(vt + VT_SLOTS + slot, word);
}

fn vector(e: &mut Engine, lanes: [f32; 3]) -> u32 {
    let v = e.mem.alloc(0x10);
    for (i, lane) in (0u32..).zip(lanes) {
        e.mem.set_f32(v + 4 * i, lane);
    }
    v
}

fn lanes(e: &Engine, at: u32) -> [f32; 3] {
    [e.mem.f32(at), e.mem.f32(at + 4), e.mem.f32(at + 8)]
}

fn set_lanes(e: &mut Engine, at: u32, lanes: [f32; 3]) {
    for (i, lane) in (0u32..).zip(lanes) {
        e.mem.set_f32(at + 4 * i, lane);
    }
}

fn f(word: u32) -> f32 {
    f32::from_bits(word)
}

/// `out = this - other` (this, out, other).
fn vec_sub(e: &mut Engine, a: &[u32]) -> Ret {
    let (x, y) = (lanes(e, a[0]), lanes(e, a[2]));
    set_lanes(e, a[1], [x[0] - y[0], x[1] - y[1], x[2] - y[2]]);
    ret(a[1])
}

/// `out = this + other` (this, out, other).
fn vec_add(e: &mut Engine, a: &[u32]) -> Ret {
    let (x, y) = (lanes(e, a[0]), lanes(e, a[2]));
    set_lanes(e, a[1], [x[0] + y[0], x[1] + y[1], x[2] + y[2]]);
    ret(a[1])
}

/// `out = this / value` (this, out, value).
fn vec_div(e: &mut Engine, a: &[u32]) -> Ret {
    let x = lanes(e, a[0]);
    let d = f(a[2]);
    set_lanes(e, a[1], [x[0] / d, x[1] / d, x[2] / d]);
    ret(a[1])
}

/// `out = this * value` (this, out, value).
fn vec_times(e: &mut Engine, a: &[u32]) -> Ret {
    let x = lanes(e, a[0]);
    let m = f(a[2]);
    set_lanes(e, a[1], [x[0] * m, x[1] * m, x[2] * m]);
    ret(a[1])
}

/// `out = -this` (this, out).
fn vec_neg(e: &mut Engine, a: &[u32]) -> Ret {
    let x = lanes(e, a[0]);
    set_lanes(e, a[1], [-x[0], -x[1], -x[2]]);
    ret(a[1])
}

/// `out = source` (out, source), three lanes.
fn vec_copy(e: &mut Engine, a: &[u32]) -> Ret {
    let x = lanes(e, a[1]);
    set_lanes(e, a[0], x);
    ret(a[0])
}

/// `this *= value` (this, value).
fn vec_scale(e: &mut Engine, a: &[u32]) -> Ret {
    let x = lanes(e, a[0]);
    let m = f(a[1]);
    set_lanes(e, a[0], [x[0] * m, x[1] * m, x[2] * m]);
    ret(a[0])
}

/// Four lanes of `value` (this, value).
fn vec_splat(e: &mut Engine, a: &[u32]) -> Ret {
    for lane in 0..4 {
        e.mem.set_u32(a[0] + 4 * lane, a[1]);
    }
    ret(a[0])
}

fn float_max(_: &mut Engine, a: &[u32]) -> Ret {
    ret_f(f(a[0]).max(f(a[1])))
}

fn float_min(_: &mut Engine, a: &[u32]) -> Ret {
    ret_f(f(a[0]).min(f(a[1])))
}

/// The base form (+0x20) of a reference.
fn base_of(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0] + 0x20))
}

fn map_page(e: &mut Engine, page: u32) {
    if !e.mem.is_mapped(page) {
        e.map(page, 0x1000);
    }
}

/// The pages of the exe's data both worlds read, and the answers.
fn pages(e: &mut Engine) {
    map_page(e, ANSWERS);
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_3000,
        0x0101_6000,
        0x0101_7000,
        0x0101_e000,
        0x0102_0000,
        0x0102_2000,
        0x0102_3000,
        0x011a_9000,
        0x011d_e000,
    ] {
        map_page(e, page);
    }
    e.mem.set_u64(0x0101_2060, 0f64.to_bits());
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x08 0x0c 0x58 0x148 0x180 0x190 0x1b0 0x1b8 0x1d0 0x1e8 0x1f4 0x218 0x28c 0x338 0x6ec);
    e.register(VT_FN + 0x22c, dead_slot);
}

// ---- The weapon's hit decal (0088fb00) and the animation's byte (008905f0) ---------------------

const W_CAST: u32 = 1;
const W_SETTING_BYTE: u32 = 2;
const W_MELEE_FLAG: u32 = 3;
const W_SETTING_FLOAT: u32 = 4;
const W_PLAYER_NODE: u32 = 5;
const W_WEAPON_POSITION: u32 = 6;
const W_NODE_POSITION: u32 = 7;
const W_THIRD_PERSON: u32 = 8;
const W_STEP: u32 = 9;
const W_NODE_CHILD: u32 = 10;
const W_EXTRA: u32 = 11;
const W_COLOUR: u32 = 12;

/// The weapon hit's scenarios: another actor hit on armor with its animation (0), a melee hit
/// without one (1), the player in third person with the node's extra data (2) and in first person
/// past the table (3), an actor whose slot 0x218 meets the setting byte (4), too little damage
/// (5), the attacker's melee flag (6).
const WEAPON_SCENARIOS: [u32; 7] = [0, 1, 2, 3, 4, 5, 6];

fn weapon_world(e: &mut Engine, scenario: u32) -> Vec<u32> {
    pages(e);
    e.mem.set_f32(0x0101_62c0, 2.0);
    e.mem.set_f32(0x0101_e570, 255.0);
    e.mem.set_f32(0x0101_e574, 0.5);
    e.mem.set_u64(0x0101_e568, 255f64.to_bits());
    e.mem.set_u64(0x0101_6ff0, 2f64.to_bits());
    let player = matches!(scenario, 2 | 3);
    let actor = object(e, 0x200);
    let process = object(e, 0x440);
    e.mem.set_u32(actor + 0x68, process);
    let other = e.mem.alloc(0x10);
    e.mem.set_u32(PLAYER, if player { actor } else { other });
    answer_slot(e, actor, 0x218, u32::from(scenario == 4));
    answer_slot(e, actor, 0x1e8, 0x5100);
    let weapon_node = e.mem.alloc(0x40);
    let bound = vector(e, [1.0, 2.0, 3.0]);
    e.mem.set_u32(weapon_node + 0x20, bound);
    answer_slot(e, process, 0x190, weapon_node);
    let held = e.mem.alloc(0x10);
    let held_form = e.mem.alloc(0x10);
    e.mem.set_u32(held + 8, held_form);
    answer_slot(e, process, 0x148, held);
    answer_slot(e, process, 0x1b8, if scenario == 0 { 0x5300 } else { 0 });
    let target = e.mem.alloc(0x100);
    let owner_vt = vtable(e);
    e.mem.set_u32(target + 0xa4, owner_vt);
    answer_slot(e, target + 0xa4, 0x08, if scenario == 0 { 3 } else { 0 });
    let hit = e.mem.alloc(0x60);
    e.mem.set_u32(hit, target);
    e.mem
        .set_u32(hit + 0x10, if matches!(scenario, 1 | 6) { 1 } else { 0 });
    set_lanes(e, hit + 0x44, [0.0, 1.0, -2.0]);
    let attacker = e.mem.alloc(0x100);
    let attacker_base = object(e, 0x40);
    e.mem.set_u32(attacker + 0x20, attacker_base);
    answer_slot(e, attacker_base, 0x180, 0x7000);
    let part_vt = vtable(e);
    e.mem.set_u32(attacker_base + 0x30, part_vt);
    answer_slot(e, attacker_base + 0x30, 0x58, 2);

    set(e, W_CAST, if scenario == 0 { 0x7a00 } else { 0 });
    let setting_byte = e.mem.alloc(4);
    e.mem.set_u8(setting_byte, 1);
    set(e, W_SETTING_BYTE, setting_byte);
    set(e, W_MELEE_FLAG, u32::from(scenario == 6));
    let setting_float = e.mem.alloc(4);
    e.mem.set_f32(setting_float, 50.0);
    set(e, W_SETTING_FLOAT, setting_float);
    let player_node = e.mem.alloc(0x40);
    let player_bound = vector(e, [4.0, 5.0, 6.0]);
    e.mem.set_u32(player_node + 0x20, player_bound);
    set(e, W_PLAYER_NODE, player_node);
    let weapon_position = vector(e, [20.0, 30.0, 40.0]);
    set(e, W_WEAPON_POSITION, weapon_position);
    let node_position = vector(e, [10.0, 10.0, 10.0]);
    set(e, W_NODE_POSITION, node_position);
    set(e, W_THIRD_PERSON, u32::from(scenario == 2));
    let step = e.mem.alloc(0x40);
    e.mem.set_u8(step + 0x2c, 1);
    set(e, W_STEP, step);
    set(e, W_NODE_CHILD, u32::from(scenario == 2));
    let extra = e.mem.alloc(0x40);
    let table = e.mem.alloc(0x100);
    e.mem
        .set_u16(extra + 0x10, if scenario == 2 { 2 } else { 1 });
    e.mem.set_u32(extra + 0x18, table);
    e.mem.set_u16(table, 3);
    set_lanes(e, table + 16, [1.5, 2.5, 3.5]);
    set_lanes(e, table + 0x70, [0.25, 0.5, 0.75]);
    set(e, W_EXTRA, extra);
    set(e, W_COLOUR, 0x00ff_00ff);

    e.register(0x0041_81e0, base_of);
    e.register(0x00ec_43fb, answer::<W_CAST>);
    e.register(0x005f_bf20, nothing);
    e.register(0x0040_8d60, answer::<W_SETTING_BYTE>);
    e.register(0x008b_a470, answer::<W_MELEE_FLAG>);
    e.register(0x005e_50f0, |_, _| ret(0x7100));
    e.register(0x004f_d400, |_, _| ret(0x7200));
    e.register(0x0058_e9d0, |_, _| ret(0x7300));
    e.register(0x0067_33e0, |_, _| ret(0x7400));
    e.register(0x004c_0c30, nothing);
    e.register(0x0040_3e20, answer::<W_SETTING_FLOAT>);
    e.register(0x0040_4010, float_max);
    e.register(0x0095_0b00, |_, _| ret(0x6400));
    e.register(0x004a_b230, answer::<W_PLAYER_NODE>);
    e.register(0x008a_5340, answer::<W_WEAPON_POSITION>);
    e.register(0x0045_bb80, answer::<W_NODE_POSITION>);
    e.register(0x0043_9ef0, vec_sub);
    e.register(0x0043_9e90, vec_add);
    e.register(0x0053_d280, vec_div);
    e.register(0x004a_0bd0, vec_neg);
    e.register(0x004e_af60, answer::<W_THIRD_PERSON>);
    e.register(0x0084_d030, |_, _| ret_f(8.0));
    e.register(0x008d_01e0, |_, _| ret_f(2.0));
    e.register(0x0095_0a10, |_, _| ret(0x5500));
    e.register(0x0049_1040, |_, _| ret(0x5600));
    e.register(0x0048_f7f0, answer::<W_STEP>);
    e.register(0x0045_bc00, answer::<W_NODE_CHILD>);
    e.register(0x0043_8170, first);
    e.register(0x0043_81b0, nothing);
    e.register(0x0043_b4a0, |_, _| ret(0x6600));
    e.register(0x00a5_bdd0, answer::<W_EXTRA>);
    e.register(0x004a_b220, |_, _| ret(0x6700));
    e.register(0x0094_4460, |_, _| ret(1));
    e.register(0x0047_6b70, second);
    e.register(0x0040_6cc0, |_, _| ret_f(77.0));
    e.register(0x00ec_62c0, |_, _| ret(77));
    e.register(0x004a_4240, |_, _| ret_f(1.25));
    e.register(0x004a_40c0, |_, _| ret_f(6.0));
    e.register(0x004a_40a0, |_, _| ret_f(3.0));
    e.register(0x004a_37b0, first);
    e.register(0x004a_40e0, |_, _| ret_f(0.75));
    e.register(0x0059_8040, |_, _| ret_f(0.125));
    e.register(0x009a_9350, |_, _| ret_f(0.5));
    e.register(0x004a_4180, |_, _| ret(0x11));
    e.register(0x004a_4140, |_, _| ret(0x22));
    e.register(0x004a_4220, answer::<W_COLOUR>);
    e.register(0x008d_6f30, |_, _| ret(0x8800));
    e.register(0x004a_3fe0, nothing);
    vec![actor, hit, attacker]
}

#[test]
fn actor_p2_trap_weapon_hit_decals() {
    Diff::new(entry!(0x0089_05f0, actor_p2_trap::byte_at_2c(Ptr<_>) -> u8))
        .family(&AI)
        .control_words(&[OTHER_THREADS])
        .inputs(&[Input::Of(&[0, 1, 0xff])])
        .setup(|e, case| {
            let object = e.mem.alloc(0x30);
            e.mem.set_u8(object + 0x2c, case.word(0).to_le_bytes()[0]);
            vec![object]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0088_fb00,
        actor_p2_trap::weapon_hit_effects(Ptr<_>, f32, Ptr<_>, Ptr<_>)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[
        0x0041_81e0,
        0x00ec_43fb,
        0x0040_8d60,
        0x008b_a410,
        0x0067_33e0,
        0x0040_3e20,
        0x0040_4010,
        0x0045_bb80,
        0x0043_9ef0,
        0x0053_d280,
        0x004e_af60,
        0x0084_d030,
        0x0089_05f0,
        0x0045_bc00,
        0x0043_b4a0,
        0x00a5_bdd0,
        0x008b_70d0,
        0x0043_9e90,
        0x00ec_62c0,
        0x004a_0bd0,
        0x008d_6f30,
        0x0088_53a0,
        0x008a_5340,
        0x008b_a470,
    ])
    .stack_bytes(0x80)
    .inputs(&[Input::Of(&WEAPON_SCENARIOS)])
    .setup(|e, case| {
        let scenario = case.word(0);
        let w = weapon_world(e, scenario);
        let damage: f32 = if scenario == 5 { 40.0 } else { 60.0 };
        vec![w[0], damage.to_bits(), w[1], w[2]]
    })
    .run()
    .assert_same();
}

// ---- Actor::DoTrap (00890610) ----------------------------------------------------------------

const T_LIST: u32 = 20;
const T_SCRIPT: u32 = 21;
const T_LOCALS: u32 = 22;
const T_OWNER: u32 = 23;
const T_BODY: u32 = 24;
const T_FIRST: u32 = 26;
const T_SECOND: u32 = 27;
const T_LINEAR: u32 = 28;
const T_LAYER: u32 = 29;
const T_ROOT_POSITION: u32 = 30;
const T_EFFECTS_ALLOWED: u32 = 31;
/// The vector length's and the resisted actor value's `ST0`, a double each (two words).
const T_LENGTH_ST0: u32 = 32;
const T_RESISTED: u32 = 34;
/// The owner's slot 0x0c, which answers [`T_RESISTED`].
const RESISTED_SLOT: u32 = 0x0e00_0000;

/// The script variables' names.
const TRAP_DAMAGE: u32 = 0x0108_49b4;
const LEVELLED_DAMAGE: u32 = 0x0108_49a4;
const PUSH_BACK: u32 = 0x0108_4994;
const MIN_VELOCITY: u32 = 0x0108_4980;
const CONTINUOUS: u32 = 0x0108_4970;
const DEATH_PUSH_BACK: u32 = 0x0108_495c;
const HAS_HIT: u32 = 0x0108_4950;

/// `Script::FindVariable` (script, name, out): the script holds a count and (name, index) pairs.
fn find_variable(e: &mut Engine, a: &[u32]) -> Ret {
    let count = e.mem.u32(a[0]);
    for i in 0..count {
        if e.mem.u32(a[0] + 4 + 8 * i) == a[1] {
            let index = e.mem.u32(a[0] + 8 + 8 * i);
            e.mem.set_u32(a[2], index);
            return ret(1);
        }
    }
    ret(0)
}

/// `ScriptLocals::GetVariable` (locals, index, 0): the double at `locals + 8 * index`.
fn get_variable(e: &mut Engine, a: &[u32]) -> Ret {
    Ret {
        st0: e.mem.f64(a[0] + 8 * a[1]),
        ..Ret::default()
    }
}

/// `ScriptLocals::SetVariable` (locals, index, the double's two words).
fn set_variable(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem
        .set_u64(a[0] + 8 * a[1], u64::from(a[2]) | (u64::from(a[3]) << 32));
    Ret::default()
}

/// The trap's scenarios: the player's own trap (0); no script and a trap that has hit (1); a
/// health trap with a body and a controller, levelled damage and a push (2); a continuous trap of
/// another layer that has hit, with a minimum velocity and a death push on an actor that dies (3);
/// a bodiless trap (4); a trap with a body and no controller whose collision sound plays (5); too
/// slow for the minimum velocity (6); a bodiless continuous health trap that has hit, on a dead
/// actor (7); as 3, but slow enough that the speed scale is not capped (8). The lengths and the
/// resisted value are `ST0`s with bits below a float, which the exe compares and divides as they
/// are: 6's length just under the minimum velocity, 8's and 2's quotients one float apart from
/// those of the value rounded first.
const TRAP_SCENARIOS: [u32; 9] = [0, 1, 2, 3, 4, 5, 6, 7, 8];

/// Answers the tag's double in `ST0`.
fn double<const TAG: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    Ret {
        st0: f64::from_bits(e.mem.u64(ANSWERS + 4 * TAG)),
        ..Ret::default()
    }
}

fn trap_world(e: &mut Engine, scenario: u32) -> Vec<u32> {
    let length = match scenario {
        6 => 20.0 - f64::powi(2.0, -30),
        8 => f64::from_bits(0x4008_0017_90f7_89da),
        _ => 10.0,
    };
    let scenario = if scenario == 8 { 3 } else { scenario };
    pages(e);
    for (at, value) in [
        (0x0101_1588, 0.5),
        (0x0101_1590, 2.0),
        (0x0102_0758, 4.0),
        (0x0101_7a40, 100.0),
        (0x0101_79e0, 300.0),
        (0x0101_7b70, 50.0),
    ] {
        e.mem.set_u64(at, f64::to_bits(value));
    }
    for (at, value) in [
        (0x0101_7b78, 20.0f32),
        (0x0101_62c0, 2.0),
        (0x0101_6248, 0.5),
        (0x0101_7718, 3.0),
        (0x0102_36e0, 4.0),
        (0x0102_226c, 250.0),
        (0x0101_3974, 40.0),
    ] {
        e.mem.set_f32(at, value);
    }
    set_lanes(e, 0x011a_9484, [0.0, 0.0, 1.0]);
    let actor = object(e, 0x200);
    let process = object(e, 0x440);
    e.mem.set_u32(actor + 0x68, process);
    e.mem.set_f32(process + 0x42c, 100.0);
    let owner_vt = vtable(e);
    e.mem.set_u32(actor + 0xa4, owner_vt);
    e.mem.set_u32(owner_vt + 0x0c, RESISTED_SLOT);
    e.mem
        .set_u64(ANSWERS + 4 * T_RESISTED, 0x4049_0000_70b6_8070);
    let own_position = vector(e, [8.0, 6.0, 4.0]);
    answer_slot(e, actor, 0x1f4, own_position);
    let root = e.mem.alloc(0x10);
    answer_slot(e, actor, 0x1d0, root);
    answer_slot(
        e,
        actor,
        0x22c,
        match scenario {
            3 => 1,
            7 => 2,
            _ => 0,
        },
    );
    let controller = if matches!(scenario, 2 | 3 | 6) {
        e.mem.alloc(0x20)
    } else {
        0
    };
    answer_slot(e, process, 0x28c, controller);
    let other = e.mem.alloc(0x10);
    e.mem
        .set_u32(PLAYER, if scenario == 0 { actor } else { other });

    let reference = e.mem.alloc(0x10);
    let inner = e.mem.alloc(0x10);
    e.mem.set_u32(inner + 8, inner);
    let trap = e.mem.alloc(0x20);
    e.mem.set_u32(trap + 0x10, reference);
    e.mem.set_u32(trap + 0xc, inner);
    let data = e.mem.alloc(0x60);
    e.mem
        .set_u32(data + 0x10, u32::from(matches!(scenario, 1 | 3 | 7)));
    set_lanes(e, data + 0x20, [1.0, 2.0, 3.0]);
    set_lanes(e, data + 0x30, [4.0, 5.0, 6.0]);
    set_lanes(e, inner + 0x30, [7.0, 8.0, 9.0]);
    e.mem.set_u32(data + 0x40, 0x23);

    let variables: &[(u32, f64)] = match scenario {
        2 => &[
            (TRAP_DAMAGE, 40.0),
            (LEVELLED_DAMAGE, 2.0),
            (PUSH_BACK, 100.0),
            (HAS_HIT, 0.0),
        ],
        3 => &[
            (TRAP_DAMAGE, 20.0),
            (CONTINUOUS, 1.0),
            (DEATH_PUSH_BACK, 500.0),
            (PUSH_BACK, 10.0),
            (MIN_VELOCITY, 5.0),
        ],
        6 => &[(TRAP_DAMAGE, 10.0), (MIN_VELOCITY, 40.0)],
        7 => &[(TRAP_DAMAGE, 8.0), (CONTINUOUS, 1.0), (HAS_HIT, 0.0)],
        _ => &[(TRAP_DAMAGE, 10.0)],
    };
    let script = e.mem.alloc(0x80);
    let locals = e.mem.alloc(0x80);
    e.mem.set_u32(script, variables.len() as u32);
    for (i, (name, value)) in (0u32..).zip(variables) {
        e.mem.set_u32(script + 4 + 8 * i, *name);
        e.mem.set_u32(script + 8 + 8 * i, i + 1);
        e.mem.set_u64(locals + 8 * (i + 1), value.to_bits());
    }
    set(e, T_LIST, 0x9100);
    set(e, T_SCRIPT, if scenario == 1 { 0 } else { script });
    set(e, T_LOCALS, locals);
    set(e, T_OWNER, reference);
    let body = if matches!(scenario, 2 | 3 | 5 | 6) {
        e.mem.alloc(0x10)
    } else {
        0
    };
    set(e, T_BODY, body);
    e.mem.set_u64(ANSWERS + 4 * T_LENGTH_ST0, length.to_bits());
    let body_first = vector(e, [0.5, 0.25, 0.125]);
    set(e, T_FIRST, body_first);
    let body_second = vector(e, [3.0, 2.0, 1.0]);
    set(e, T_SECOND, body_second);
    let linear = vector(e, [6.0, 0.0, -6.0]);
    set(e, T_LINEAR, linear);
    set(
        e,
        T_LAYER,
        if matches!(scenario, 2 | 7) {
            0x10
        } else {
            0x20
        },
    );
    let root_position = vector(e, [100.0, 200.0, 300.0]);
    set(e, T_ROOT_POSITION, root_position);
    set(e, T_EFFECTS_ALLOWED, 0);

    e.register(0x005d_43c0, answer::<T_LIST>);
    e.register(0x0041_8800, answer::<T_SCRIPT>);
    e.register(0x0041_8830, answer::<T_LOCALS>);
    e.register(0x0089_f4e0, answer::<T_OWNER>);
    e.register(0x005a_c6a0, find_variable);
    e.register(0x005a_9140, get_variable);
    e.register(0x005a_9290, set_variable);
    e.register(0x0087_f9f0, |_, _| ret(3));
    e.register(0x004a_3e90, |_, a| ret_f(f(a[0]) * 0.5));
    e.register(0x004b_59f0, answer::<T_BODY>);
    e.register(0x0043_6aa0, |_, a| ret(a[0] + 0x30));
    e.register(0x0056_0dc0, answer::<T_FIRST>);
    e.register(0x004b_4ec0, answer::<T_SECOND>);
    e.register(0x0063_0b40, second);
    e.register(0x0045_86d0, double::<T_LENGTH_ST0>);
    e.register(RESISTED_SLOT, double::<T_RESISTED>);
    e.register(0x0080_7080, answer::<T_LINEAR>);
    e.register(0x0096_1190, first);
    e.register(0x004a_3e00, vec_copy);
    e.register(0x0056_0d30, |_, a| ret(a[0] + 4 * a[1]));
    e.register(0x0043_b540, answer::<T_LAYER>);
    e.register(0x008c_71b0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x0043_b4d0, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x0040_ebd0, float_min);
    e.register(0x0084_d030, |_, _| ret_f(0.5));
    e.register(0x0045_bb20, vec_times);
    e.register(0x0045_bb80, answer::<T_ROOT_POSITION>);
    e.register(0x0043_9e90, vec_add);
    e.register(0x0043_9ef0, vec_sub);
    e.register(0x0045_8620, vec_copy);
    e.register(0x009b_4d90, first);
    e.register(0x0040_4eb0, nothing);
    e.register(0x0040_4ee0, nothing);
    e.register(0x0087_f260, answer::<T_EFFECTS_ALLOWED>);
    e.register(0x008d_6f30, |e, a| ret(e.mem.u32(a[0] + 0x40)));
    e.register(0x004b_5a80, |_, _| ret(0x18));
    e.register(0x0062_40d0, first);
    e.register(0x005d_bf20, vec_splat);
    e.register(0x0083_7550, nothing);
    e.register(0x008a_7d50, nothing);
    e.register(0x00c6_a350, nothing);
    e.register(0x00cb_9650, nothing);
    e.register(0x0062_aea0, nothing);
    e.register(0x0062_b660, nothing);
    e.register(0x004a_0c10, nothing);
    e.register(0x0043_9180, vec_scale);
    e.register(0x00c6_d4d0, nothing);
    vec![actor, trap, data]
}

#[test]
fn actor_p2_trap_do_trap() {
    Diff::new(entry!(
        0x0089_0610,
        actor_p2_trap::do_trap(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[
        0x0041_8800,
        0x0041_8830,
        0x005a_9140,
        0x004a_3e90,
        0x0093_06d0,
        0x0043_6aa0,
        0x0089_1170,
        0x0056_0dc0,
        0x004a_3e00,
        0x0056_0d30,
        0x0088_53a0,
        0x0043_b540,
        0x008c_71b0,
        0x0043_b4d0,
        0x0040_ebd0,
        0x0084_d030,
        0x0045_bb20,
        0x0045_bb80,
        0x0043_9e90,
        0x0043_9ef0,
        0x008d_6f30,
        0x004a_0c10,
        0x0043_9180,
        0x005a_9290,
        0x0087_f9f0,
        0x0089_1060,
        0x0089_10c0,
        0x0089_1130,
        0x0089_1150,
        0x0089_f4e0,
        0x008a_7d50,
    ])
    .stack_bytes(0x80)
    .inputs(&[Input::Of(&TRAP_SCENARIOS)])
    .setup(|e, case| trap_world(e, case.word(0)))
    .run()
    .assert_same();
}
