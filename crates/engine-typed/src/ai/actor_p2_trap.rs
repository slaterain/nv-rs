//! The `Actor` source unit's part 2 (batch ai-004), the traps and the weapon's own hit decal: what
//! an actor's hits by a weapon and by a trap leave behind.
//!
//! - The hit effects of a weapon strike (`0088fb00`): when the damage is above the larger of 1.0
//!   and the setting `011df748` and the attacker holds a weapon with a node, the decal of the hit
//!   body part's sound set entry is put at the weapon twice (on the weapon node and on the second
//!   node: the player's biped node in first person). The player's start and direction come from
//!   the weapon node's extra data table at the animation's index (`008905f0`, the byte +0x2c);
//!   another actor's start is the weapon node plus a share of the way to the weapon's position.
//! - `Actor::DoTrap` (`00890610`): the trap reference's script variables (`fTrapDamage`,
//!   `fLevelledDamage` times the actor's level, `fTrapPushBack`, `fTrapMinVelocity`,
//!   `bTrapContinuous`, `fTrapDeathPushBack`) give the damage and the pushes; the speed against the
//!   minimum velocity scales the damage, the damage resistance (actor value 0x13) reduces a
//!   health trap's (layer 0x10), the actor's slot 0x338 applies it, any other trap sends a hit
//!   record on (`0088e8d0`) and plays its collision sound, pain is triggered and the actor is
//!   pushed (blown apart when it has just died); the script's `bTrapHasHit` is set and the trap
//!   record marked (`00891130`).
//!
//! **Native.** The AI family's functions and the other families' typed functions (the leaves, the
//! extra data, the settings' readers, the float helpers, the pathing points, the vector maths, the
//! scene's extra data and children, the havok layer, the scripts' variables, the C runtime's
//! `__RTDynamicCast` and `_ftol2`) are typed calls; every slot is called through the slot and every
//! other callee by address, as the exe calls it (`0058e9d0` is overridable). The frames are the
//! translation's, so every local the callees get by address is where they look for it.
//!
//! **Threads and floats.** Both run on main and on the AI threads (the family's row). Every computed
//! float is the exe's x87 step at the running thread's precision (`engine_core::x87`: the levelled
//! damage, the speed scale, the resistance's factor, the damage and push products, the colour
//! bytes over 255, the armor's decal scale), compared as the exe compares it (an `ST0` result
//! before any store); a moved float is loaded as `FLD` loads it (a signalling NaN quieted).

use super::{
    actor_alert, actor_ammo, actor_core_values, actor_frame, actor_p2_items, actor_p3, actor_p6,
    actor_step, actor_update, mobile_object, word_as, FAMILY,
};
use crate::{
    ai_queries, collision, crt, dispatch, draw, draw_f, extra_data, game_update, havok, multibound,
    pathing, scene, scripts,
};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// The player.
const PLAYER: u32 = 0x011d_ea3c;
/// The exe's doubles: 0.0 (`01012060`), 0.5 (`01011588`) and 2.0 (`01011590`).
const ZERO_DOUBLE: u32 = 0x0101_2060;
const HALF_DOUBLE: u32 = 0x0101_1588;
const TWO_DOUBLE: u32 = 0x0101_1590;
/// The actor's process (+0x68) and its actor value owner (+0xa4).
const PROCESS: u32 = 0x68;
const VALUE_OWNER: u32 = 0xa4;

/// A double constant of the exe (a memory operand of an x87 instruction).
fn double_at(e: &Engine, at: u32) -> f64 {
    e.mem.f64(at)
}

/// A float moved by `FLD`/`FSTP` (a signalling NaN quieted).
fn quiet(bits: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(bits))
}

/// The three words of a vector.
fn vector_words(e: &Engine, at: u32) -> [u32; 3] {
    [e.mem.u32(at), e.mem.u32(at + 4), e.mem.u32(at + 8)]
}

/// Stores three words of a vector.
fn set_vector_words(e: &mut Engine, at: u32, words: [u32; 3]) {
    for (i, word) in (0u32..).zip(words) {
        e.mem.set_u32(at + 4 * i, word);
    }
}

/// A vector's constructor (`006815c0`, which only answers its object).
fn new_vector(e: &mut Engine, at: u32) {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, at));
}

/// The base form of a reference (`004181e0`).
fn base_form(e: &mut Engine, reference: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, reference)
    )
}

/// A node's world translation (`0045bb80`).
fn translation_of(e: &mut Engine, node: u32) -> u32 {
    typed_call!(
        draw::FAMILY,
        0x0045_bb80,
        draw::packet::world_translate(e, node)
    )
}

/// `out = this - other` (`00439ef0`), answering `out`.
fn subtract(e: &mut Engine, this: u32, out: u32, other: u32) -> u32 {
    typed_call!(
        pathing::FAMILY,
        0x0043_9ef0,
        pathing::point::subtract(e, Ptr::new(this), Ptr::new(out), Ptr::new(other))
    )
    .addr()
}

/// `out = this + other` (`00439e90`), answering `out`.
fn add(e: &mut Engine, this: u32, out: u32, other: u32) -> u32 {
    typed_call!(
        pathing::FAMILY,
        0x0043_9e90,
        pathing::point::add(e, Ptr::new(this), Ptr::new(out), Ptr::new(other))
    )
    .addr()
}

/// `out = this / length` (`0053d280`), answering `out`.
fn divided(e: &mut Engine, this: u32, out: u32, length: f32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0053_d280,
        dispatch::math::divided(e, Ptr::new(this), Ptr::new(out), length)
    )
    .addr()
}

/// The parent cell of a reference (`008d6f30`, its word +0x40).
fn parent_cell(e: &mut Engine, reference: u32) -> u32 {
    typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, reference)
    )
}

// ---- The animation's byte and the weapon's hit decal -------------------------------------------

// Typed from 008905f0
/// The byte +0x2c of the object (the weapon hit code's index into the weapon node's table).
pub fn byte_at_2c(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x2c))
}

/// The run-time type descriptors the base form is cast between (`TESBoundObject` to
/// `TESCreature`).
const CREATURE_CAST_SOURCE: u32 = 0x0118_46e8;
const CREATURE_CAST_TARGET: u32 = 0x0118_3a00;
/// The setting object whose byte stops the effect for humanoid creatures and the slot-0x218
/// actors, and the one whose float the damage has to exceed.
const CREATURE_HIT_SETTING: u32 = 0x011d_f7f8;
const DAMAGE_SETTING: u32 = 0x011d_f748;
/// The exe's floats: the divisor of the way to the weapon (`010162c0`), the random byte's maximum
/// (`0101e570`) and the decal record's float +0x40 (`0101e574`); its doubles: the colour bytes'
/// divisor (`0101e568`) and the armor hit's scale factor (`01016ff0`).
const WEAPON_DIVISOR: u32 = 0x0101_62c0;
const RANDOM_MAX: u32 = 0x0101_e570;
const RECORD_FLOAT: u32 = 0x0101_e574;
const COLOUR_DIVISOR: u32 = 0x0101_e568;
const ARMOR_SCALE: u32 = 0x0101_6ff0;
/// The extra data's name (`01020504`).
const EXTRA_DATA_NAME: u32 = 0x0102_0504;

// Typed from 0088fb00
/// The hit effects of a weapon strike on the actor (`thiscall(actor, damage, hit, attacker)`,
/// `RET 0xc`; `hit`: target +0, kind +0x10, direction +0x44). Nothing for a humanoid creature or
/// an actor whose slot 0x218 answers true while the setting `011df7f8`'s byte is set. The material
/// is 4 when the attacker's flag (`008ba470` for kinds 1 and 2, else `008ba410`) is set, else its
/// base form's part +0x30 slot 0x58; the attacker's body part data (slot 0x180) gives the part of
/// the hit's kind, its sound source, the set's entry for the material and the entry's sound.
/// Without a hit, an attacker or a sound, with the flag set, with the process's slot 0x1b0 true,
/// without the weapon node (the process's slot 0x190 of the biped, slot 0x1e8) or a held form (the
/// process's slot 0x148, asked twice), with the held form's flag (`004c0c30`) or with the damage
/// not above the larger of 1.0 and the setting, nothing more. The player's start and direction are
/// a random row of the weapon node's extra data table at the animation's index (`008905f0`), its
/// second node the biped's node 1 or the weapon node (`004eaf60` swaps them); another actor's
/// start is the weapon node plus the way to its weapon position over the divisor. The decal record
/// (`004a37b0` at -0xfc) gets the start, the direction (the player's, or the hit's negated), the
/// nodes, a random byte, angle and scale, the entry's fields and colour (each byte over 255.0), the
/// scale enlarged on armor (the target's owner slot 8 of 0x37 above 0), and goes to the cell twice:
/// once with the weapon node and once with the second.
#[allow(clippy::too_many_lines, clippy::neg_cmp_op_on_partial_ord)]
pub fn weapon_hit_effects(e: &mut Engine, this: Ptr, damage: f32, hit: Ptr, attacker: Ptr) {
    e.with_stack(0x240, |e, frame| {
        let at = |distance: u32| frame.addr() + 0x228 - distance;
        let actor = this.addr();
        let hit = hit.addr();
        let attacker = attacker.addr();
        let player = e.mem.u32(PLAYER);
        let base = base_form(e, actor);
        let creature = typed_call!(
            crt::FAMILY,
            0x00ec_43fb,
            crt::rtti::rt_dyn_cast(e, base, 0, CREATURE_CAST_SOURCE, CREATURE_CAST_TARGET, 0)
        );
        let guarded = (creature != 0 && e.call(0x005f_bf20, &args![creature]).bool())
            || e.vcall(actor, 0x218, &args![]).bool();
        if guarded {
            let setting = typed_call!(
                game_update::FAMILY,
                0x0040_8d60,
                game_update::readers::setting_byte(e, CREATURE_HIT_SETTING)
            );
            if e.mem.u8(setting) != 0 {
                return;
            }
        }
        let target = e.mem.u32(hit);
        let armor_hit = target != 0
            && e.vcall(target.wrapping_add(VALUE_OWNER), 0x08, &args![0x37u32])
                .i32()
                > 0;
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        let melee = hit != 0 && matches!(e.mem.u32(hit + 0x10), 1 | 2);
        let flagged = if melee {
            typed_call!(
                FAMILY,
                0x008b_a470,
                actor_p6::process_slot_6f0(e, Ptr::new(attacker))
            )
        } else {
            typed_call!(
                FAMILY,
                0x008b_a410,
                actor_step::power_armor_test(e, Ptr::new(attacker))
            )
        } != 0;
        let material = if flagged {
            4
        } else {
            let part = base_form(e, attacker).wrapping_add(0x30);
            e.vcall(part, 0x58, &args![]).u32()
        };
        let body_data = if attacker != 0 {
            let base = base_form(e, attacker);
            e.vcall(base, 0x180, &args![]).u32()
        } else {
            0
        };
        let part = if body_data != 0 {
            let kind = e.mem.u32(hit + 0x10);
            e.call(0x005e_50f0, &args![body_data, kind]).u32()
        } else {
            0
        };
        let source = if part != 0 {
            e.call(0x004f_d400, &args![part]).u32()
        } else {
            0
        };
        let entry = if source != 0 {
            e.call(0x0058_e9d0, &args![source, material]).u32()
        } else {
            0
        };
        let sound = if entry != 0 {
            typed_call!(
                multibound::FAMILY,
                0x0067_33e0,
                multibound::getters::word_at_48(e, Ptr::new(entry))
            )
        } else {
            0
        };
        if hit == 0 || attacker == 0 || sound == 0 || flagged {
            return;
        }
        if e.vcall(process, 0x1b0, &args![]).bool() {
            return;
        }
        let mut weapon_node = if process != 0 {
            let biped = e.vcall(actor, 0x1e8, &args![]).u32();
            e.vcall(process, 0x190, &args![biped]).u32()
        } else {
            0
        };
        let held_form = if e.vcall(e.mem.u32(actor + PROCESS), 0x148, &args![]).u32() != 0 {
            let held = e.vcall(e.mem.u32(actor + PROCESS), 0x148, &args![]).u32();
            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, held))
        } else {
            0
        };
        if weapon_node == 0 || held_form == 0 {
            return;
        }
        if e.call(0x004c_0c30, &args![held_form]).bool() {
            return;
        }
        let setting = typed_call!(
            game_update::FAMILY,
            0x0040_3e20,
            game_update::readers::setting_float(e, DAMAGE_SETTING)
        );
        let setting = quiet(e.mem.u32(setting));
        let limit = typed_call!(
            draw_f::FAMILY,
            0x0040_4010,
            draw_f::helpers::float_max(e, 1.0, setting)
        );
        // `FCOMPP`, `TEST AH, 0x41`: only a damage above the limit goes on (a NaN stops).
        if !(f64::from(damage) > f64::from(limit)) {
            return;
        }
        let start = at(0x58);
        let player_direction = at(0x78);
        let direction = at(0x4c);
        let mut second_node = 0u32;
        new_vector(e, start);
        new_vector(e, player_direction);
        new_vector(e, at(0x6c));
        if actor == player {
            let biped = e.call(0x0095_0b00, &args![player, 1u32]).u32();
            let player_node = e.call(0x004a_b230, &args![biped, 1u32]).u32();
            let divisor = quiet(e.mem.u32(WEAPON_DIVISOR));
            let weapon_position = typed_call!(
                FAMILY,
                0x008a_5340,
                actor_alert::weapon_position(e, Ptr::new(actor), word_as(at(0x150)), 1u8)
            )
            .addr();
            let node_position = translation_of(e, weapon_node);
            let offset = subtract(e, node_position, at(0x15c), weapon_position);
            let share = divided(e, offset, at(0x168), divisor);
            set_vector_words(e, start, vector_words(e, share));
            let third_person = |e: &mut Engine| {
                typed_call!(
                    game_update::FAMILY,
                    0x004e_af60,
                    game_update::readers::third_person(e, player)
                ) != 0
            };
            second_node = if third_person(e) {
                player_node
            } else {
                weapon_node
            };
            weapon_node = if third_person(e) {
                weapon_node
            } else {
                player_node
            };
            let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, weapon_node));
            let bound_copy = at(0x12c);
            for word in 0..4 {
                let value = e.mem.u32(bound + 4 * word);
                e.mem.set_u32(bound_copy + 4 * word, value);
            }
            // The bound's radius over the node's float, stored in a local nothing reads.
            typed_call!(
                scripts::FAMILY,
                0x0084_d030,
                scripts::run::float_at_c(e, Ptr::new(bound_copy))
            );
            e.call(0x008d_01e0, &args![weapon_node]);
            let node_position = translation_of(e, weapon_node);
            new_vector(e, bound_copy);
            subtract(e, bound_copy, at(0x114), node_position);
            let mut index = 0u32;
            let owner = e.call(0x0095_0a10, &args![player]).u32();
            if owner != 0 {
                let animation = e.call(0x0049_1040, &args![owner, 4u32]).u32();
                if animation != 0 {
                    let step = e.call(0x0048_f7f0, &args![animation]).u32();
                    if step != 0 {
                        index = u32::from(typed_call!(
                            FAMILY,
                            0x0089_05f0,
                            byte_at_2c(e, Ptr::new(step))
                        ));
                    }
                }
            }
            let mut extra = 0u32;
            if typed_call!(
                multibound::FAMILY,
                0x0045_bc00,
                multibound::getters::node_child(e, Ptr::new(weapon_node), 0)
            ) != 0
            {
                let name = e
                    .call(0x0043_8170, &args![at(0x16c), EXTRA_DATA_NAME])
                    .u32();
                let child = typed_call!(
                    dispatch::FAMILY,
                    0x0043_b4a0,
                    dispatch::scene::child(e, Ptr::new(weapon_node), 0)
                );
                extra = typed_call!(
                    scene::FAMILY,
                    0x00a5_bdd0,
                    scene::extra::get_extra_data(e, child, Ptr::new(name))
                )
                .addr();
                e.call(0x0043_81b0, &args![at(0x16c)]);
            }
            if extra == 0 {
                let name = e.call(0x004a_b220, &args![]).u32();
                extra = typed_call!(
                    scene::FAMILY,
                    0x00a5_bdd0,
                    scene::extra::get_extra_data(e, Ptr::new(weapon_node), Ptr::new(name))
                )
                .addr();
            }
            if extra == 0 || index as i32 >= i32::from(e.mem.u16(extra + 0x10)) {
                return;
            }
            let row_at = |e: &Engine| e.mem.u32(extra + 0x14 + 4 * index);
            let count = u32::from(e.mem.u16(row_at(e)));
            let pick = e
                .call(0x0094_4460, &args![0u32, count.wrapping_sub(1)])
                .u32();
            let row = row_at(e).wrapping_add(pick.wrapping_mul(12));
            set_vector_words(e, start, vector_words(e, row.wrapping_add(4)));
            let row = row_at(e).wrapping_add(pick.wrapping_mul(12));
            set_vector_words(e, player_direction, vector_words(e, row.wrapping_add(0x64)));
        } else {
            let animation = typed_call!(FAMILY, 0x008b_70d0, actor_frame::actor_animation(e, this));
            if animation != 0 && e.call(0x0049_1040, &args![animation, 4u32]).u32() != 0 {
                let lookup = e.call(0x0049_1040, &args![animation, 4u32]).u32();
                let step = e.call(0x0048_f7f0, &args![lookup]).u32();
                typed_call!(FAMILY, 0x0089_05f0, byte_at_2c(e, Ptr::new(step)));
                let divisor = quiet(e.mem.u32(WEAPON_DIVISOR));
                let node_position = translation_of(e, weapon_node);
                let weapon_position = typed_call!(
                    FAMILY,
                    0x008a_5340,
                    actor_alert::weapon_position(e, Ptr::new(actor), word_as(at(0x178)), 0u8)
                )
                .addr();
                let offset = subtract(e, weapon_position, at(0x184), node_position);
                let share = divided(e, offset, at(0x190), divisor);
                let node_position = translation_of(e, weapon_node);
                let sum = add(e, node_position, at(0x19c), share);
                set_vector_words(e, start, vector_words(e, sum));
            }
        }
        // The random byte, the angle and the decal's scale.
        let random_max = quiet(e.mem.u32(RANDOM_MAX));
        let random = e.call(0x0047_6b70, &args![0.0f32, random_max]).f64();
        let random = f32::from_bits(x87_store32(random));
        let value = e.call(0x0040_6cc0, &args![random]).f64();
        let whole = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, value));
        let random_byte = crt::low_word(whole).to_le_bytes()[0];
        let angle = x87_store32(e.call(0x004a_4240, &args![]).f64());
        let largest = f32::from_bits(x87_store32(e.call(0x004a_40c0, &args![entry]).f64()));
        let smallest = f32::from_bits(x87_store32(e.call(0x004a_40a0, &args![entry]).f64()));
        let scale = x87_store32(e.call(0x0047_6b70, &args![smallest, largest]).f64());
        new_vector(e, direction);
        if actor == player {
            set_vector_words(e, direction, vector_words(e, player_direction));
        } else {
            let negated = typed_call!(
                pathing::FAMILY,
                0x004a_0bd0,
                pathing::point::negated(e, Ptr::new(hit + 0x44), Ptr::new(at(0x1a8)))
            )
            .addr();
            set_vector_words(e, direction, vector_words(e, negated));
        }
        let record = at(0xfc);
        e.call(0x004a_37b0, &args![record]);
        set_vector_words(e, record, vector_words(e, start));
        set_vector_words(e, record + 0xc, vector_words(e, direction));
        e.mem.set_u32(record + 0x28, weapon_node);
        e.mem.set_u32(record + 0x34, 0xffff_ffff);
        e.mem.set_u32(record + 0x2c, second_node);
        e.mem.set_u32(record + 0x44, x87_quiet_bits(angle));
        e.mem.set_u8(record + 0x70, random_byte);
        e.mem.set_u32(record + 0x30, sound);
        e.mem.set_u32(record + 0x38, x87_quiet_bits(scale));
        e.mem.set_u32(record + 0x3c, x87_quiet_bits(scale));
        let record_float = x87_quiet_bits(e.mem.u32(RECORD_FLOAT));
        e.mem.set_u32(record + 0x40, record_float);
        let value = x87_store32(e.call(0x004a_40e0, &args![entry]).f64());
        e.mem.set_u32(record + 0x54, value);
        e.mem.set_u8(record + 0x72, 0);
        let value = x87_store32(e.call(0x0059_8040, &args![entry]).f64());
        e.mem.set_u32(record + 0x5c, value);
        let value = x87_store32(e.call(0x009a_9350, &args![entry]).f64());
        e.mem.set_u32(record + 0x58, value);
        e.mem.set_u8(record + 0x77, 1);
        let byte = e.call(0x004a_4180, &args![entry]).u8();
        e.mem.set_u8(record + 0x74, byte);
        let byte = e.call(0x004a_4140, &args![entry]).u8();
        e.mem.set_u8(record + 0x75, byte);
        // Each colour byte `FILD`ed and divided by the double (`FDIV qword`), stored as a float.
        let colour_divisor = double_at(e, COLOUR_DIVISOR);
        let channel = |e: &mut Engine, shift: u32| {
            let colour = e.call(0x004a_4220, &args![entry]).u32();
            let byte = (colour >> shift) & 0xff;
            quiet(x87_store32(x87_div(f64::from(byte), colour_divisor)))
        };
        let red = channel(e, 16);
        let green = channel(e, 8);
        let blue = channel(e, 0);
        let colour = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, at(0x1b4), blue, green, red)
        );
        set_vector_words(e, record + 0x60, vector_words(e, colour));
        e.mem.set_u8(record + 0x78, 1);
        if armor_hit {
            let factor = double_at(e, ARMOR_SCALE);
            for offset in [0x38u32, 0x3c] {
                let value = x87_load32(e.mem.u32(record + offset));
                e.mem
                    .set_u32(record + offset, x87_store32(x87_mul(value, factor)));
            }
        }
        let cell = parent_cell(e, actor);
        e.call(0x004a_3fe0, &args![cell, record, 1u32, 0u32]);
        e.mem.set_u32(record + 0x28, second_node);
        let cell = parent_cell(e, actor);
        e.call(0x004a_3fe0, &args![cell, record, 1u32, 0u32]);
    });
}

// ---- Actor::DoTrap ---------------------------------------------------------------------------------

/// The script variables' names: `fTrapDamage`, `fLevelledDamage`, `fTrapPushBack`,
/// `fTrapMinVelocity`, `bTrapContinuous`, `fTrapDeathPushBack` and `bTrapHasHit`.
const TRAP_DAMAGE: u32 = 0x0108_49b4;
const LEVELLED_DAMAGE: u32 = 0x0108_49a4;
const PUSH_BACK: u32 = 0x0108_4994;
const MIN_VELOCITY: u32 = 0x0108_4980;
const CONTINUOUS: u32 = 0x0108_4970;
const DEATH_PUSH_BACK: u32 = 0x0108_495c;
const HAS_HIT: u32 = 0x0108_4950;
/// The exe's doubles: the push's divisor into the death impulse (`01020758`), the resistance's
/// divisor (`01017a40`), the impulse's limit (`010179e0`) and the push's (`01017b70`).
const IMPULSE_DIVISOR: u32 = 0x0102_0758;
const RESISTANCE_DIVISOR: u32 = 0x0101_7a40;
const IMPULSE_LIMIT: u32 = 0x0101_79e0;
const PUSH_LIMIT: u32 = 0x0101_7b70;
/// The exe's floats: the range without a minimum velocity (`01017b78`), the capped speed scale
/// (`010162c0`), the collision record's and velocity modifier's float (`01016248`), the collision
/// speed's vector scalar (`01017718`), the death push's spread (`010236e0`), the capped impulse
/// (`0102226c`) and the capped push (`01013974`).
const DEFAULT_RANGE: u32 = 0x0101_7b78;
const CAPPED_SPEED_SCALE: u32 = 0x0101_62c0;
const FIXED_FLOAT: u32 = 0x0101_6248;
const SPEED_SCALAR: u32 = 0x0101_7718;
const SPREAD: u32 = 0x0102_36e0;
const CAPPED_IMPULSE: u32 = 0x0102_226c;
const CAPPED_PUSH: u32 = 0x0101_3974;
/// The direction the hit height goes along (`011a9484`) and the process clock (`011f6394`).
const UP: u32 = 0x011a_9484;
const CLOCK: u32 = 0x011f_6394;
/// The layer of a trap that hurts through the health (and is reduced by the resistance), the actor
/// value of that resistance, and the collision record's kind (also the cell word that stops it).
const HEALTH_LAYER: u32 = 0x10;
const RESISTANCE: u32 = 0x13;
const COLLISION_KIND: u32 = 0x24;

/// `Script::FindVariable` (`005ac6a0`) of `name`: its index when the script has it (`MOVSX` of `AL`
/// tested), through a local the translation keeps in a frame of its own.
fn find_variable(e: &mut Engine, script: u32, name: u32) -> Option<u32> {
    e.with_stack(4, |e, out| {
        e.mem.set_u32(out.addr(), 0);
        let found = e.call(0x005a_c6a0, &args![script, name, out]).u8() != 0;
        found.then(|| e.mem.u32(out.addr()))
    })
}

/// `ScriptLocals::GetVariable` (`005a9140`) of the index, as `ST0`.
fn variable(e: &mut Engine, locals: u32, index: u32) -> f64 {
    typed_call!(
        scripts::FAMILY,
        0x005a_9140,
        scripts::value::get_variable(e, Ptr::new(locals), index, Ptr::new(0))
    )
}

/// `ScriptLocals::GetVariable` stored as a float (`FSTP dword`), its bits.
fn float_variable(e: &mut Engine, locals: u32, index: u32) -> u32 {
    x87_store32(variable(e, locals, index))
}

/// `this = source` for a four-lane vector (`004a3f10`).
fn assign(e: &mut Engine, this: u32, source: u32) {
    e.call(0x004a_3f10, &args![this, source]);
}

/// The length of the vector's root (`00630b40` into `out`, then `004586d0`), as `ST0`.
fn root_length(e: &mut Engine, vector: u32, out: u32) -> f64 {
    let root = e.call(0x0063_0b40, &args![vector, out]).u32();
    e.call(0x0045_86d0, &args![root]).f64()
}

/// The process clock's step (`0084d030` of `011f6394`) times `scale` times `value`, each an x87
/// product at the running precision, stored as a float (its bits).
fn per_step(e: &mut Engine, scale: u32, value: u32) -> u32 {
    let step = typed_call!(
        scripts::FAMILY,
        0x0084_d030,
        scripts::run::float_at_c(e, Ptr::new(CLOCK))
    );
    x87_store32(x87_mul(x87_mul(step, x87_m32(scale)), x87_m32(value)))
}

/// `1.0 - float_min(value, 1.0)` (`0040ebd0`; `FLD1`, `FSUBRP`), stored as a float (its bits).
fn one_less_capped(e: &mut Engine, value: f32) -> u32 {
    let capped = typed_call!(
        draw_f::FAMILY,
        0x0040_ebd0,
        draw_f::helpers::float_min(e, value, 1.0)
    );
    x87_store32(x87_sub(1.0, f64::from(capped)))
}

/// The actor's height (`008853a0`).
fn height(e: &mut Engine, this: Ptr) -> f64 {
    f64::from(typed_call!(
        FAMILY,
        0x0088_53a0,
        actor_update::height(e, this)
    ))
}

// Typed from 00890610
/// `Actor::DoTrap` (Xbox PDB; `thiscall(actor, trap, trap_data)`, `RET 8`): the trap reference is
/// the form id holder +0xc of `trap + 4`; the player's own trap (`0089f4e0`) does nothing to the
/// player. The trap reference's script variables give the damage (plus the levelled damage times
/// the level, `0087f9f0`), the push, the minimum velocity (below 0.0 none, else `004a3e90` of it),
/// whether it is continuous (any value but 0.0) and the death impulse (else the push over the
/// divisor). A trap that is not continuous and has hit (`00891150`) stops. With the trap form's
/// collision body the velocity and position come from the trap record (or the body once it has
/// hit); a speed below a minimum velocity cancels the damage, and with a character controller the
/// speed against the trap over the range (the minimum velocity or the default) is the scale,
/// capped. Without a body the velocity is the actor's position from the trap's, raised by half its
/// height. The damage is reduced through `float_min` (by the resistance over its divisor for a
/// health trap) and nothing more happens to an actor it does not hurt but the mark. Otherwise the
/// damage (times the clock and the scale when continuous) goes through the actor's slot 0x338;
/// a trap of another layer sends a hit record (twice the damage) on to `0088e8d0` and, unless
/// continuous, bodiless or the cell word is 0x24, plays its collision sound; pain is triggered
/// (`008a7d50`). A push above 0.0 blows an actor that has just died (not the player) apart with the
/// capped impulse, or pushes a living one with a controller by the capped push. The script's
/// `bTrapHasHit` is set to 1.0 and the trap record marked (`00891130`).
#[allow(clippy::too_many_lines, clippy::neg_cmp_op_on_partial_ord)]
pub fn do_trap(e: &mut Engine, this: Ptr, trap: Ptr, trap_data: Ptr) {
    e.with_stack(0x270, |e, frame| {
        let at = |distance: u32| frame.addr() + 0x250 - distance;
        let actor = this.addr();
        let trap = trap.addr();
        let data = trap_data.addr();
        let player = e.mem.u32(PLAYER);
        let zero = double_at(e, ZERO_DOUBLE);
        let mut damage = 0u32;
        let mut push = 0u32;
        let mut impulse = 0u32;
        let mut min_velocity = 0u32;
        let mut continuous = false;
        let mut speed_scale = 1.0f32.to_bits();
        let reference = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, trap + 4));
        let list = e.call(0x005d_43c0, &args![reference]).u32();
        let script = typed_call!(
            extra_data::FAMILY,
            0x0041_8800,
            extra_data::access::script(e, list)
        );
        if actor == player
            && reference != 0
            && reference
                == typed_call!(
                    FAMILY,
                    0x0089_f4e0,
                    actor_p3::fn_0089f4e0(e, Ptr::new(player))
                )
        {
            return;
        }
        if script != 0 {
            let locals = typed_call!(
                extra_data::FAMILY,
                0x0041_8830,
                extra_data::access::script_locals(e, list)
            );
            if locals != 0 {
                if let Some(index) = find_variable(e, script, TRAP_DAMAGE) {
                    damage = float_variable(e, locals, index);
                }
                if let Some(index) = find_variable(e, script, LEVELLED_DAMAGE) {
                    let level = f64::from(
                        typed_call!(
                            FAMILY,
                            0x0087_f9f0,
                            actor_core_values::base_calculated_level(e, Ptr::new(actor))
                        ) & 0xffff,
                    );
                    let value = x87_load32(float_variable(e, locals, index));
                    damage = x87_store32(x87_add(x87_mul(value, level), x87_m32(damage)));
                }
                if let Some(index) = find_variable(e, script, PUSH_BACK) {
                    push = float_variable(e, locals, index);
                }
                if let Some(index) = find_variable(e, script, MIN_VELOCITY) {
                    min_velocity = float_variable(e, locals, index);
                    // `TEST AH, 5`, `JP`: below 0.0 is none; a NaN is scaled.
                    min_velocity = if x87_load32(min_velocity) < zero {
                        0
                    } else {
                        typed_call!(
                            dispatch::FAMILY,
                            0x004a_3e90,
                            dispatch::math::havok_scale(e, quiet(min_velocity))
                        )
                        .to_bits()
                    };
                }
                if let Some(index) = find_variable(e, script, CONTINUOUS) {
                    // `ST0` against 0.0 as it is (`TEST AH, 0x44`, `JNP`): a NaN is continuous.
                    continuous = variable(e, locals, index) != zero;
                }
                impulse = if let Some(index) = find_variable(e, script, DEATH_PUSH_BACK) {
                    float_variable(e, locals, index)
                } else {
                    let divisor = double_at(e, IMPULSE_DIVISOR);
                    x87_store32(x87_div(x87_load32(push), divisor))
                };
            }
        }
        let has_hit = |e: &mut Engine| {
            typed_call!(
                FAMILY,
                0x0089_1150,
                actor_p2_items::flag_1(e, Ptr::new(data))
            )
        };
        if !continuous && has_hit(e) {
            return;
        }
        let controller = typed_call!(FAMILY, 0x0093_06d0, mobile_object::char_controller(e, this));
        let trap_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, trap + 4));
        let body = e.call(0x004b_59f0, &args![trap_form]).u32();
        let velocity = at(0x80);
        let position = at(0x90);
        let direction = at(0xa0);
        new_vector(e, velocity);
        new_vector(e, position);
        let member = |e: &mut Engine| {
            typed_call!(
                scene::FAMILY,
                0x0089_1170,
                scene::frame::member_at_20(e, trap_data)
            )
        };
        if body != 0 {
            if !has_hit(e) {
                let source = typed_call!(
                    dispatch::FAMILY,
                    0x0043_6aa0,
                    dispatch::refs::position(e, trap_data)
                )
                .addr();
                assign(e, velocity, source);
                let member = member(e);
                assign(e, position, member);
            } else {
                let first = typed_call!(
                    collision::FAMILY,
                    0x0056_0dc0,
                    collision::body::linear_velocity_of(e, Ptr::new(body))
                )
                .addr();
                assign(e, velocity, first);
                let second = e.call(0x004b_4ec0, &args![body]).u32();
                assign(e, position, second);
            }
            new_vector(e, direction);
            // `TEST AH, 0x44`, `JNP`: a minimum velocity other than 0.0 (or a NaN) is checked.
            let too_slow = x87_load32(min_velocity) != zero
                && !(x87_load32(min_velocity) <= root_length(e, velocity, at(0xb0)));
            if too_slow {
                damage = 0;
            } else if controller != 0 {
                let linear = e.call(0x0080_7080, &args![controller]).u32();
                assign(e, direction, linear);
                e.call(0x0096_1190, &args![direction, velocity]);
                let range = if x87_load32(min_velocity) != zero {
                    x87_quiet_bits(min_velocity)
                } else {
                    x87_quiet_bits(e.mem.u32(DEFAULT_RANGE))
                };
                let length = root_length(e, direction, at(0xd0));
                speed_scale = x87_store32(x87_div(length, x87_m32(range)));
                if x87_load32(speed_scale) > double_at(e, TWO_DOUBLE) {
                    speed_scale = x87_quiet_bits(e.mem.u32(CAPPED_SPEED_SCALE));
                }
            }
        } else {
            if !has_hit(e) {
                let member = member(e);
                assign(e, position, member);
            } else {
                let inner = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, trap + 4));
                let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, inner));
                let source = typed_call!(
                    dispatch::FAMILY,
                    0x0043_6aa0,
                    dispatch::refs::position(e, Ptr::new(form))
                )
                .addr();
                assign(e, position, source);
            }
            let own = e.vcall(actor, 0x1f4, &args![]).u32();
            typed_call!(
                dispatch::FAMILY,
                0x004a_3e00,
                dispatch::math::havok_vector(e, Ptr::new(velocity), Ptr::new(own))
            );
            e.call(0x0096_1190, &args![velocity, position]);
            let lane = typed_call!(
                dispatch::FAMILY,
                0x0056_0d30,
                dispatch::math::lane(e, Ptr::new(velocity), 2)
            )
            .addr();
            let half = x87_store32(x87_div(height(e, this), double_at(e, TWO_DOUBLE)));
            let raised = typed_call!(
                dispatch::FAMILY,
                0x004a_3e90,
                dispatch::math::havok_scale(e, quiet(half))
            );
            let z = x87_add(f64::from(raised), x87_m32(e.mem.u32(lane)));
            e.mem.set_u32(lane, x87_store32(z));
        }
        let was_alive = !e.vcall(actor, 0x22c, &args![0u32]).bool();
        let trap_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, trap + 4));
        let handle = typed_call!(
            dispatch::FAMILY,
            0x0043_b540,
            dispatch::scene::handle_3d(e, Ptr::new(trap_form))
        );
        let layer_word = at(0xe4);
        typed_call!(
            dispatch::FAMILY,
            0x008c_71b0,
            dispatch::refs::store_word(e, Ptr::new(layer_word), handle)
        );
        let layer = |e: &mut Engine| {
            typed_call!(
                havok::FAMILY,
                0x0043_b4d0,
                havok::filter::layer_of(e, Ptr::new(layer_word))
            )
        };
        let factor = if layer(e) == HEALTH_LAYER {
            let resisted = e.vcall(actor + VALUE_OWNER, 0x0c, &args![RESISTANCE]).f64();
            let share = x87_store32(x87_div(resisted, double_at(e, RESISTANCE_DIVISOR)));
            one_less_capped(e, quiet(share))
        } else {
            one_less_capped(e, 0.0)
        };
        damage = x87_store32(x87_mul(x87_load32(damage), x87_m32(factor)));
        // `TEST AH, 0x41`: only a damage above 0.0 hurts (a NaN does not).
        if !(x87_load32(damage) > zero) {
            typed_call!(
                FAMILY,
                0x0089_1130,
                actor_p2_items::set_flag_1(e, Ptr::new(data), 1u8)
            );
            return;
        }
        if continuous {
            damage = per_step(e, speed_scale, damage);
        }
        e.vcall(actor, 0x338, &args![quiet(damage), 0.0f32, 0u32]);
        let half = x87_store32(x87_mul(height(e, this), double_at(e, HALF_DOUBLE)));
        let rise = typed_call!(
            dispatch::FAMILY,
            0x0045_bb20,
            dispatch::math::times(e, Ptr::new(UP), Ptr::new(at(0xfc)), quiet(half))
        )
        .addr();
        let root = e.vcall(actor, 0x1d0, &args![]).u32();
        let root_position = translation_of(e, root);
        let hit_position = at(0x108);
        add(e, root_position, hit_position, rise);
        let derived = at(0x114);
        new_vector(e, derived);
        e.call(0x0045_8620, &args![derived, position]);
        if layer(e) != HEALTH_LAYER {
            let hit = at(0x180);
            e.call(0x009b_4d90, &args![hit]);
            e.mem.set_u32(hit + 8, 0);
            set_vector_words(e, hit + 0x38, vector_words(e, hit_position));
            let way = subtract(e, hit_position, at(0x18c), derived);
            set_vector_words(e, hit + 0x44, vector_words(e, way));
            e.mem.set_u32(hit, 0);
            e.mem.set_u32(hit + 0x10, 0xffff_ffff);
            let doubled = x87_load32(damage);
            let doubled = quiet(x87_store32(x87_add(doubled, doubled)));
            e.call(0x0088_e8d0, &args![actor, doubled, hit]);
            if !continuous && body != 0 && parent_cell(e, data) != COLLISION_KIND {
                let reach = e.call(0x0045_8620, &args![at(0x19c), position]).u32();
                let reach = vector_words(e, reach);
                set_vector_words(e, at(0x19c), reach);
                let number = e.call(0x004b_5a80, &args![body]).u32();
                let record = at(0x1c4);
                e.call(0x0062_40d0, &args![record]);
                e.mem
                    .set_u32(record + 0x10, x87_quiet_bits(e.mem.u32(FIXED_FLOAT)));
                e.mem.set_u32(record + 0x1c, 0);
                e.mem.set_u32(record + 0x20, number);
                e.mem.set_u8(record + 0x14, COLLISION_KIND.to_le_bytes()[0]);
                let cell = parent_cell(e, data).to_le_bytes()[0];
                e.mem.set_u8(record + 0x15, cell);
                let reach = vector_words(e, at(0x19c));
                set_vector_words(e, record, reach);
                let scalar = quiet(e.mem.u32(SPEED_SCALAR));
                let scalar = e.call(0x005d_bf20, &args![at(0x1e0), scalar]).u32();
                let root = e.call(0x0063_0b40, &args![velocity, at(0x1f0)]).u32();
                let scaled = typed_call!(
                    FAMILY,
                    0x0089_1060,
                    actor_p2_items::first_lane_product(
                        e,
                        word_as(at(0x200)),
                        Ptr::new(root),
                        Ptr::new(scalar)
                    )
                )
                .addr();
                let speed = e.call(0x0045_86d0, &args![scaled]).f64();
                e.mem.set_u32(record + 0xc, x87_store32(speed));
                e.mem.set_u32(record + 0x18, actor.wrapping_add(number));
                e.call(0x0083_7550, &args![record]);
            }
        }
        typed_call!(
            FAMILY,
            0x008a_7d50,
            actor_ammo::trigger_pain(e, Ptr::new(actor), 1u8, 1u8)
        );
        let died = was_alive && e.vcall(actor, 0x22c, &args![0u32]).bool();
        if x87_load32(push) > zero {
            if x87_load32(impulse) > double_at(e, IMPULSE_LIMIT) {
                impulse = x87_quiet_bits(e.mem.u32(CAPPED_IMPULSE));
            }
            if died && actor != player {
                let root = e.vcall(actor, 0x1d0, &args![]).u32();
                e.call(0x00c6_a350, &args![root, 1u32, 1u32, 0u32, 1u32]);
                let root = e.vcall(actor, 0x1d0, &args![]).u32();
                e.call(0x00cb_9650, &args![root]);
                e.call(0x0062_aea0, &args![velocity]);
                let spread = quiet(e.mem.u32(SPREAD));
                e.call(0x005d_bf20, &args![at(0x220), spread]);
                typed_call!(
                    FAMILY,
                    0x0089_10c0,
                    actor_p2_items::subtract_spread_product(
                        e,
                        word_as(position),
                        word_as(at(0x220)),
                        word_as(velocity)
                    )
                );
                let root = e.vcall(actor, 0x1d0, &args![]).u32();
                e.call(0x0062_b660, &args![root, position, quiet(impulse), 0u32]);
            } else if controller != 0 {
                if x87_load32(push) > double_at(e, PUSH_LIMIT) {
                    push = x87_quiet_bits(e.mem.u32(CAPPED_PUSH));
                }
                if continuous {
                    push = per_step(e, speed_scale, push);
                }
                if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, trap + 4)) != 0 {
                    let pushed = at(0x230);
                    new_vector(e, pushed);
                    e.call(0x0045_8620, &args![pushed, velocity]);
                    typed_call!(
                        dispatch::FAMILY,
                        0x004a_0c10,
                        dispatch::math::normalize(e, Ptr::new(pushed))
                    );
                    typed_call!(
                        pathing::FAMILY,
                        0x0043_9180,
                        pathing::point::scale_by(e, Ptr::new(pushed), quiet(push))
                    );
                    let modifier = quiet(e.mem.u32(FIXED_FLOAT));
                    e.call(0x00c6_d4d0, &args![controller, pushed, modifier]);
                }
            }
        }
        if script != 0 {
            let locals = typed_call!(
                extra_data::FAMILY,
                0x0041_8830,
                extra_data::access::script_locals(e, list)
            );
            if locals != 0 {
                if let Some(index) = find_variable(e, script, HAS_HIT) {
                    typed_call!(
                        scripts::FAMILY,
                        0x005a_9290,
                        scripts::run::set_variable(e, Ptr::new(locals), index, 1.0)
                    );
                }
            }
        }
        typed_call!(
            FAMILY,
            0x0089_1130,
            actor_p2_items::set_flag_1(e, Ptr::new(data), 1u8)
        );
    });
}
